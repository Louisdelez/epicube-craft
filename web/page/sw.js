// Application installable : le jeu est garde en memoire par le navigateur, il redemarre sans le retelecharger.
// Chaque version du jeu a sa memoire ; l'ancienne est effacee quand la nouvelle arrive.
const VERSION = "epicube-craft-__VERSION__";
const COEUR = ["./", "epicube_craft_web.js", "epicube_craft_web_bg.wasm", "page.js", "page.css", "lua.js", "fengari-web.js", "manifest.webmanifest", "icone-192.png", "icone-512.png"];

self.addEventListener("install", (e) => {
  self.skipWaiting();
  e.waitUntil(caches.open(VERSION).then((c) => c.addAll(COEUR)));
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
