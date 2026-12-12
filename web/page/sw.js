// Application installable : le jeu est garde en memoire par le navigateur, il redemarre sans le retelecharger.
// Chaque version du jeu a sa memoire ; l'ancienne est effacee quand la nouvelle arrive.
const VERSION = "epicube-craft-__VERSION__";
const COEUR = ["./", "epicube_craft_web.js", "epicube_craft_web_bg.wasm", "page.js", "maillage.js", "page.css", "lua.js", "fengari-web.js", "manifest.webmanifest", "icone-192.png", "icone-512.png"];

self.addEventListener("install", (e) => {
  self.skipWaiting();
  // Toujours depuis le serveur, jamais depuis la memoire du navigateur : sinon une version neuve pourrait
  // garder le code d'une autre (les fichiers du jeu portent le meme nom d'une version a l'autre).
  e.waitUntil(caches.open(VERSION).then((c) => c.addAll(COEUR.map((u) => new Request(u, { cache: "reload" })))));
});

self.addEventListener("activate", (e) => {
  e.waitUntil(caches.keys().then((keys) => Promise.all(keys.filter((k) => k.startsWith("epicube-craft-") && k !== VERSION).map((k) => caches.delete(k)))).then(() => self.clients.claim()));
});

self.addEventListener("fetch", (e) => {
  const url = new URL(e.request.url);
  // Seuls les fichiers du jeu : comptes, annuaire et parties (/api/) passent toujours par le reseau.
  if (e.request.method !== "GET" || url.origin !== location.origin || url.pathname.startsWith("/api/")) return;
  e.respondWith(
    caches.open(VERSION).then(async (cache) => {
      const kept = await cache.match(e.request, { ignoreSearch: true });
      if (kept) return kept;
      const res = await fetch(e.request);
      if (res.ok && res.status === 200) cache.put(e.request, res.clone());
      return res;
    })
  );
});
