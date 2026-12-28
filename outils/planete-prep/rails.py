#!/usr/bin/env python3
"""Met au net les chemins de fer (docs/plan-terre/10-trains.md) : lit brut/rails et brut/lieux, ecrit lignes.tsv et
gares.tsv dans travail/rails, que lit `planete-prep rails`. Lancer avec : python3 -I rails.py [brut] [sortie]

- Etats-Unis : les lignes de voyageurs du North American Rail Network, les gares d'Amtrak et de l'IPCD (domaine public) ;
- Japon : N02 (ministere du Territoire, CC BY 4.0), sans metros ni tramways ; le nom latin des gares vient de GeoNames ;
- Suisse : le reseau ferre et les arrets de l'Office federal des transports (usage libre, source a citer), sans tramways.
"""
import csv, io, json, math, re, sqlite3, struct, sys, unicodedata, zipfile
from collections import defaultdict

BRUT = sys.argv[1] if len(sys.argv) > 1 else '/Volumes/Dev/PlaneteArchive/brut'
SORTIE = sys.argv[2] if len(sys.argv) > 2 else '/Volumes/Gdisk 500to/planete/travail/rails'
lignes, gares = [], []


def ligne(pays, rang, allure, pente, nom, pts):
    """rang : qui passe d'abord quand deux lignes se superposent ; allure : 0 lente, 1 ordinaire, 2 grande vitesse."""
    if len(pts) > 1:
        lignes.append((pays, rang, allure, pente, nom.replace('\t', ' '), pts))


def lv95(e, n):
    """Les coordonnees suisses en degres (formules approchees de swisstopo, a un metre pres)."""
    y, x = (e - 2600000) / 1e6, (n - 1200000) / 1e6
    lo = 2.6779094 + 4.728982 * y + 0.791484 * y * x + 0.1306 * y * x * x - 0.0436 * y ** 3
    la = 16.9023892 + 3.238272 * x - 0.270978 * y * y - 0.002528 * x * x - 0.0447 * y * y * x - 0.0140 * x ** 3
    return la * 100 / 36, lo * 100 / 36


def arc(a, b, c):
    """Un arc de cercle par trois points, en cordes de cinq metres."""
    d = 2 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]))
    if abs(d) < 1e-6:
        return [a, b, c]
    q = [p[0] ** 2 + p[1] ** 2 for p in (a, b, c)]
    ux = (q[0] * (b[1] - c[1]) + q[1] * (c[1] - a[1]) + q[2] * (a[1] - b[1])) / d
    uy = (q[0] * (c[0] - b[0]) + q[1] * (a[0] - c[0]) + q[2] * (b[0] - a[0])) / d
    r = math.hypot(a[0] - ux, a[1] - uy)
    t = [math.atan2(p[1] - uy, p[0] - ux) for p in (a, b, c)]
    tour = (t[2] - t[0]) % math.tau
    if (t[1] - t[0]) % math.tau > tour:
        tour -= math.tau
    n = max(2, int(abs(tour) * r / 5))
    return [(ux + r * math.cos(t[0] + tour * k / n), uy + r * math.sin(t[0] + tour * k / n)) for k in range(n + 1)]


def wkb(g):
    """Les traces d'une geometrie de GeoPackage, courbes comprises."""
    i = 8 + {0: 0, 1: 32, 2: 48, 3: 48, 4: 64}[(g[3] >> 1) & 7]

    def lire(i):
        t = struct.unpack_from('<I', g, i + 1)[0]
        dims, t = {0: 2, 1: 3, 2: 3, 3: 4}[t // 1000], t % 1000
        n = struct.unpack_from('<I', g, i + 5)[0]
        i += 9
        if t in (2, 8):
            p = [struct.unpack_from('<2d', g, i + k * 8 * dims) for k in range(n)]
            i += n * 8 * dims
            if t == 8:
                q = [p[0]]
                for k in range(0, n - 2, 2):
                    q += arc(p[k], p[k + 1], p[k + 2])[1:]
                p = q
            return [p], i
        morceaux = []
        for _ in range(n):
            m, i = lire(i)
            morceaux += m
        if t == 9:
            morceaux = [[p for k, m in enumerate(morceaux) for p in (m if k == 0 else m[1:])]]
        return morceaux, i

    return lire(i)[0]


def suisse():
    tramways = {'VBZ', 'BVB', 'BLT', 'TPG', 'SVB', 'TL', 'VBG', 'KWO'}
    c = sqlite3.connect(f'file:{BRUT}/rails/suisse/schienennetz_2056_fr.gpkg?mode=ro', uri=True)
    noms = dict(c.execute('select interlis_oid, Nom from LigneKm'))
    noeuds = set()
    for geom, qui, ecart, km, a, b in c.execute('select geom, AbreviationET, Ecartement, rLigneKm, rNoeudDebut, rNoeudFin from Segment'):
        if qui in tramways:
            continue
        noeuds |= {a, b}
        raide = ecart in ('mm800', 'mm600') or qui in ('GGB', 'JB', 'RB', 'BRB', 'PB', 'WAB', 'MGB', 'BOB', 'zb', 'AB', 'TPC', 'MVR', 'DFB', 'TMR', 'SPB')
        for m in wkb(geom):
            ligne('CH', 0 if ecart == 'mm1435' else 1, 0 if raide else 1, 0.5 if raide else 0.09, noms.get(km, ''), [lv95(*p) for p in m])
    numeros = {n for o, n in c.execute('select interlis_oid, Numero from NoeudReseau') if o in noeuds}
    with open(f'{BRUT}/rails/suisse/arrets/PointExploitation.csv', encoding='utf-8-sig') as f:
        for r in csv.DictReader(f):
            if re.search('train|crémaillère', r['MoyenTransport_Designation'], re.I):
                if int(r['Numero']) in numeros:
                    la, lo = lv95(float(r['E']), float(r['N']))
                    gares.append(('CH', la, lo, re.sub(r' (GGB|SBB|CFF|DFB|RBS|FLP|BRB|PB|AMP|BLM|LEB|FART|SZU|MC|RB|SOB|HB|Ferienhaus legendär)$', '', r['Nom'])))


def geonames_gares():
    out = defaultdict(list)
    with zipfile.ZipFile(f'{BRUT}/lieux/geonames/JP.zip') as z, io.TextIOWrapper(z.open('JP.txt'), 'utf-8') as f:
        for l in f:
            c = l.split('\t')
            if c[7] in ('RSTN', 'RSTP', 'RSTNQ'):
                la, lo = float(c[4]), float(c[5])
                out[(int(la * 50), int(lo * 50))].append((la, lo, c[2] or c[1], c[3]))
    return out


def latin(n):
    n = unicodedata.normalize('NFKD', n)
    n = ''.join(ch for ch in n if not unicodedata.combining(ch))
    n = re.sub(r"[ -]*(eki|station|teishajo|railway)$", '', n.strip(), flags=re.I).strip()
    return n[:1].upper() + n[1:]


def japon():
    metro = re.compile('号線|地下鉄|高速電気軌道')
    j = json.load(open(f'{BRUT}/rails/japon/n02/UTF-8/N02-24_RailroadSection.geojson', encoding='utf-8'))
    bon = lambda p: p['N02_001'] in ('11', '12') and not metro.search(p['N02_003'] + p['N02_004'])
    for f in j['features']:
        p = f['properties']
        if bon(p):
            vite = p['N02_002'] == '1'
            ligne('JP', 0 if vite else 1 if p['N02_001'] == '11' else 2, 2 if vite else 1, 0.05 if vite else 0.09, p['N02_004'] + ' ' + p['N02_003'], [(y, x) for x, y in f['geometry']['coordinates']])
    g = geonames_gares()
    sans = 0
    for f in json.load(open(f'{BRUT}/rails/japon/n02/UTF-8/N02-24_Station.geojson', encoding='utf-8'))['features']:
        p = f['properties']
        if not bon(p):
            continue
        c = f['geometry']['coordinates']
        lo, la = sum(q[0] for q in c) / len(c), sum(q[1] for q in c) / len(c)
        pres = [x for a in (-1, 0, 1) for b in (-1, 0, 1) for x in g.get((int(la * 50) + a, int(lo * 50) + b), [])]
        k = math.cos(math.radians(la))
        loin = lambda x: math.hypot(x[0] - la, (x[1] - lo) * k) * 111195
        kanji = [x for x in pres if p['N02_005'] + '駅' in x[3].split(',') and loin(x) < 2500]
        proche = [x for x in pres if loin(x) < 250]
        choix = min(kanji or proche, key=loin, default=None)
        sans += choix is None
        gares.append(('JP', la, lo, latin(choix[2]) if choix else ''))
    print('gares du Japon sans nom latin :', sans)


def usa():
    for f in json.load(open(f'{BRUT}/rails/usa/lignes_voyageurs.geojson'))['features']:
        p, g = f['properties'], f['geometry']
        if p['COUNTRY'] != 'US' or p['PASSNGR'] not in ('A', 'B', 'C', 'T') or p['NET'] in ('Y', 'S', 'I', 'R'):
            continue
        for m in [g['coordinates']] if g['type'] == 'LineString' else g['coordinates']:
            # Les lignes de montagne : la cremaillere de Pikes Peak, White Pass, Cumbres, Silverton, Georgetown.
            raide = {'MPP': 0.28, 'WPY': 0.05, 'CTSR': 0.05, 'DSNG': 0.05, 'GLRX': 0.06}.get(p['RROWNER1'])
            ligne('US', {'A': 0, 'B': 0, 'C': 1, 'T': 2}[p['PASSNGR']], 0 if raide else 1, raide or 0.09, f"{p['RROWNER1']} {p['SUBDIV']}", [(q[1], q[0]) for q in m])
    for f in json.load(open(f'{BRUT}/rails/usa/gares_amtrak.geojson'))['features']:
        p, (lo, la) = f['properties'], f['geometry']['coordinates']
        if p['StnType'] == 'TRAIN':
            gares.append(('US', la, lo, p['City'] or p['StationName'].split(',')[0]))
    for f in json.load(open(f'{BRUT}/rails/usa/gares_ipcd.geojson'))['features']:
        p, (lo, la) = f['properties'], f['geometry']['coordinates']
        if (p['RAIL_I'] == 1 or p['RAIL_C'] == 1) and p['FAC_TYPE'] in (2, 9, 10, 11, 12):
            n = re.sub(r'\b(amtrak|metra|caltrain|metrolink|station|commuter rail|transit center|metro-north|lirr|septa|njt|nj transit|rail)\b|/|\([^)]*\)', ' ', p['FAC_NAME'] or '', flags=re.I)
            n = re.sub(r'\s+', ' ', n).strip(' -,')
            n = re.sub(r'^(long island railroad |tri- )| sta$', '', n, flags=re.I)
            n = re.sub(r' (regional )?(transportation )?(intermodal|multitransit|transportation).*$| (metro )?((blue|yellow|green|orange|brown|red|pink|purple)( line)?( and )?)+.*$| metro .*$| chamber of.*$| passenger terminal$', '', n, flags=re.I).replace('LEnfant', "L'Enfant").replace('OHare', "O'Hare")
            if '&' in n or '@' in n or ' at ' in n or 'bus' in n.lower():
                n = ''
            # Le nom d'une compagnie n'est pas celui d'une gare : la ville, alors.
            if re.search(r'greyhound|\b(railroad|railway|road|bus|transit|marc|vre|mbta|tre|authority at|travel service|ace|metro north|tri|shore line east|union|penn|south|transportation center|sunrail|trinity|frontrunner)\s*$', n, re.I):
                n = ''
            gares.append(('US', la, lo, n if len(n) > 2 else (p['CITY'] or '').title()))


suisse()
japon()
usa()
with open(f'{SORTIE}/lignes.tsv', 'w', encoding='utf-8') as f:
    for pays, rang, allure, pente, nom, pts in lignes:
        f.write(f'{pays}\t{rang}\t{allure}\t{pente}\t{nom}\t' + ' '.join(f'{a:.7f},{b:.7f}' for a, b in pts) + '\n')
with open(f'{SORTIE}/gares.tsv', 'w', encoding='utf-8') as f:
    for pays, la, lo, nom in gares:
        f.write(f'{pays}\t{la:.6f}\t{lo:.6f}\t{nom}\n')
for p in ('US', 'JP', 'CH'):
    print(p, sum(l[0] == p for l in lignes), 'traces', sum(len(l[5]) for l in lignes if l[0] == p), 'points,', sum(g[0] == p for g in gares), 'arrets')
