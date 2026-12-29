# 06 — L'informatique (étape S6)

Aucun bloc « ordinateur ». On écrit le dessin d'une puce, l'atelier la grave dans du silicium, et elle calcule parce que ses
transistors commutent. L'ordinateur de la vitrine est fait de huit cartes ; chacune se lit, se change et se refait à l'atelier.

## Où c'est

| Quoi | Fichier |
|---|---|
| Le langage des circuits, et leur traduction en portes | `science/src/informatique/masque.rs`, `portes.rs` |
| Ce que la finesse du trait donne : vitesse, tension, aire, défauts | `science/src/informatique/procede.rs` |
| Ce qui fait tourner une puce, battement par battement | `science/src/informatique/moteur.rs`, `moteur/vite.rs` |
| L'assembleur, réglé par un jeu d'instructions écrit à part | `science/src/informatique/assembleur.rs`, `textes/processeur.jeu` |
| Le langage Plume, traduit en instructions | `science/src/informatique/plume.rs` |
| La puce dans sa pièce : ses broches, sa vitre | `science/src/informatique/montage.rs` |
| Les puces d'une machine entière, reliées par ses fils | `science/src/machine/logique.rs` |
| Les textes : processeur, mémoires, écran, clavier, BASIC | `science/src/informatique/textes/` |
| Les cartes et l'ordinateur posés | `science/src/exemples/informatique.rs` |
| L'éditeur de l'atelier | `client/src/editeur.rs` |
| L'écran et le clavier dans le monde, les mains dessus | `client/src/ecrans.rs` |

## Les lois

- **Tout devient des portes.** `s = a + b` se traduit en portes NON-ET, NON-OU et OU exclusif, puis en transistors. Leur nombre
  donne l'aire, donc combien de puces sortent d'une plaquette et combien sont bonnes.
- **Le trait fait la puce.** De 1 à 40 µm. Plus fin : plus rapide, plus petit, mais il supporte moins de volts et les poussières
  tuent plus de puces.
- **La vitesse vient de la tension.** Le signal le plus lent doit arriver avant le battement suivant. Sinon la puce se trompe
  vraiment : le calcul est faux, et le multimètre le dit. Trop de volts percent l'isolant des grilles.
- **La mémoire vive s'oublie** sans courant, et se réveille avec un bit sur deux à un, au hasard. La mémoire morte et la cartouche
  gardent tout.
- **Le courant est celui des portes** qui changent, C·V²·f. Il se paie sur la pile, comme pour une lampe.
- **Une puce ne crée rien.** Elle lit la tension de ses broches et en impose une, à travers la résistance de ses transistors de
  sortie. Pour un moteur ou une grosse lampe, il faut un transistor de puissance derrière.

## Les langages

**Le circuit** dit ce que vaut chaque fil, et ce que chaque registre retiendra au prochain battement :

```text
puce Compteur
plus @ 1
moins @ 2
entrée coup @ 3
sortie n[4] @ 4

oscillateur h 1 kHz
registre avant, c[4] à h
avant <- coup
c <- c + 1 si coup & ~avant
n = c
```

Il a aussi `mémoire`, `rom`, `durable`, `écran`, `touches`, `bus`, `selon`, et des blocs que l'on réutilise. Les broches portent
le numéro des conducteurs qui touchent la puce ; l'atelier les compte.

**L'assembleur** n'est pas fixe : il lit une liste d'instructions (`processeur.jeu`). Un joueur qui dessine un autre processeur
écrit la sienne, ou remplit sa mémoire mot à mot avec `mot`.

**Plume** est un petit langage avec des variables, des tableaux, des fonctions, `si`, `tant que`, `pour`, `boucle` et `mem[…]`, qui
touche la mémoire et donc les cartes :

```text
plume
const PORTE = 0xFF10
const COMPTE = 0xFF12       // des millisecondes, qui descendent toutes seules
fonction attends(ms) {
  mem[COMPTE] = ms
  tant que mem[COMPTE] { }
}
fonction debut() {
  boucle {
    mem[PORTE] = 1
    attends(500)
    mem[PORTE] = 0
    attends(500)
  }
}
```

**CUBE BASIC** est écrit en Plume et vit dans la mémoire morte. Ses mots : `AFFICHE SI ALORS VA APPELLE RETOUR POUR JUSQUE PAS
SUIVANT DEMANDE POINT LIGNE LIEU SORTIE ATTENDS SON FIN METS HASARD TOUCHE ENTREE TAB ABS LETTRE MEM REM ET OU` ; et, pour le
programme lui-même, `LANCE LISTE NEUF AIDE SAUVE CHARGE EFFACE` : `SAUVE` l'écrit sur la cartouche, qui le garde sans courant.

## Comparé à la réalité (`science/tests/informatique.rs`)

Un inverseur gravé, calculé deux fois : par la formule qui donne sa vitesse à une puce, et par le circuit complet de l'étape 5.

| Trait et tension | Circuit complet | Formule |
|---|---|---|
| 10 µm, 5 V | 43,7 ns | 28,7 ns |
| 10 µm, 10 V | 14,2 ns | 10,5 ns |
| 5 µm, 10 V | 3,00 ns | 2,78 ns |
| 3 µm, 5 V | 2,41 ns | 2,19 ns |

Le processeur du jeu (6 268 transistors), gravé comme de vraies puces d'autrefois. Ce n'est pas le même dessin : seul l'ordre de
grandeur se compare.

| Gravé comme | Le nôtre | La vraie puce |
|---|---|---|
| le 4004 (10 µm, 15 V) | 41,6 mm², 1,74 MHz | 12 mm², 0,74 MHz |
| le 6502 (8 µm, 5 V) | 26,7 mm², 0,71 MHz | 21 mm², 1 MHz |
| le CDP1802 (6 µm, 10 V) | 15,2 mm², 3,06 MHz | 27 mm², 6,4 MHz |
| le Z80 (4 µm, 5 V) | 7,1 mm², 3,11 MHz | 18 mm², 2,5 MHz |
| le 8086 (3,2 µm, 5 V) | 4,8 mm², 4,79 MHz | 33 mm², 5 MHz |

| Essai | Le noyau | La réalité |
|---|---|---|
| Une mémoire vive de 1K × 4 (2114) | 276 ns | 200 à 450 ns |
| Une de 2K × 8 (6116) | 174 ns | 120 à 200 ns |
| Une de 8K × 8 (6264) | 154 ns, 35,4 mm² | 100 à 150 ns, 34 mm² |
| La mémoire vive au réveil | 49,9 % de uns | une moitié, au hasard |
| De 5 à 10 V, une porte va plus vite | 2,39 fois | 1,83 fois (CD4069) |
| De 5 à 15 V | 3,47 fois | 2,2 fois |
| La puissance | suit la fréquence et le carré de la tension | pareil |
| Le crible, 1 899 nombres premiers | 6,0 s à 500 kHz | 1,4 s pour un 6502 à 1 MHz, en assembleur |

Les puces de 10 µm sous forte tension sont donc un peu trop optimistes.

L'ordinateur entier, en pièces, sous 12 V : 500 kHz, 1,15 µs pour le signal le plus lent, 14 mW. Sous 5 V il se trompe. Sous 24 V
ses huit puces sont percées. Une coupure efface sa mémoire vive, pas sa cartouche. Deux ordinateurs reliés par un fil, à 500 et
507 kHz, se sont dit « BONJOUR » à 300 bauds.

## En jeu

1. **Deux formes de plus à l'atelier.** « Gravé » : une plaquette de silicium ou une vitre, avec la finesse du trait. « Imprimé » :
   une plaque de porcelaine et ses pistes de cuivre, pour les cartes.
2. **« Écrire le circuit »** ouvre un éditeur : couleurs, numéros de ligne, annuler, copier et coller avec le reste de l'ordinateur,
   treize circuits et quatre programmes pour commencer. Une faute se dit en clair, avec sa ligne ; un clic y mène. À côté, ce que
   donne la gravure : transistors, surface, vitesse au plus, tensions supportées, exemplaires bons par plaquette.
3. **Un écran d'ambre** de 256 points sur 192, sur la vitre de sa carte. Chaque point luit et éclaire autour de lui.
4. **Un clavier de soixante-quatre touches.** Clic droit sur le clavier ou sur l'écran, et l'on tape ; Tab fait la touche Esc de
   l'ordinateur, Échap rend les mains. Tout le monde voit l'écran changer.
5. **Une carte ne tourne qu'accroupi** : un clic de trop couperait tout l'ordinateur.
6. **Les plans se trouvent au clavier** : la liste ouverte, quelques lettres y mènent (« proc », « mémoire »).
7. **Le multimètre** donne l'horloge d'une puce, son signal le plus lent, et si elle arrive à temps.
8. **L'ordinateur agit sur le monde** par ses broches : une lampe, un haut-parleur, un relais, un autre ordinateur au bout d'un fil.
   Il lit deux entrées. Rien d'autre : aucune ressource ne sort d'un programme.
9. **Tout se garde** avec le monde : registres, mémoires, phrase à moitié tapée. Sans courant, seule la cartouche se souvient.

`EPICUBE_VITRINE=16 EPICUBE_VITRINE_INFO=1` bâtit devant le joueur l'ordinateur en huit cartes, sa pile, sa lampe et son
haut-parleur ; une puce qui fait clignoter une ampoule ; un atelier. À essayer : `AFFICHE 6*7`, `SORTIE 1`, `SON 440,500`.

## Le coût

Au repos, l'ordinateur coûte une milliseconde puis s'endort. Quand il calcule, il prend 30 à 60 ms de calcul par dixième de
seconde, sur un fil à part : le serveur ne l'attend jamais. S'il ne suit pas, l'ordinateur ralentit, et le multimètre le dit. Les
réseaux de portes déjà vérifiés sont condensés en opérations sur des mots ; un essai compare les deux sur toutes les instructions.

## Corrigé en passant

Deux machines pouvaient occuper les mêmes cases : quand des blocs étaient reposés tels quels pendant qu'un autre circuit naissait,
l'ancienne restait et une neuve s'y ajoutait. Chaque case n'a plus qu'une machine, et un essai du serveur le garde.

## Approximations, dites franchement

- La vitesse d'une puce vient de son chemin le plus long et de la vitesse moyenne d'une porte. La charge des longs fils entre les
  cartes et leur influence les uns sur les autres sont ignorées.
- Le circuit ordinaire voit la moyenne d'une broche qui bat très vite, pas chaque front. Les entrées se lisent dix fois par seconde.
- Le cuivre des pistes d'une carte ne se compte pas dans son prix. Les fuites par le sol ne troublent pas les signaux.
- L'écran est une couche lumineuse sous une tension que la vitre fabrique elle-même ; ce convertisseur n'est pas simulé.
- L'horloge d'une puce vient d'un oscillateur juste ; un vrai, gravé seul, dériverait de quelques pour cent.
- Le silicium du jeu n'est pas assez pur pour de vraies puces (voir la fiche 05).
- Avec une horloge de 500 kHz, une note de 3 000 Hz sort à 3 125.

## Ce qui manque encore

Les interruptions, les bandes et les disques, un système à plusieurs programmes, un vrai réseau et ses protocoles, le chiffrement.
Tout cela peut s'écrire avec ce qui est là : deux ordinateurs se parlent déjà par un fil. L'intelligence artificielle et le calcul
quantique demandent leurs propres modèles.
