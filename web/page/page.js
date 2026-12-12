// Lance Epicube Craft dans la page.
const etat = document.getElementById("etat");
// Pour les essais automatiques (?essai) : une page en arriere-plan ne recoit presque plus d'images a dessiner.
if (new URLSearchParams(location.search).has("essai")) window.requestAnimationFrame = (f) => setTimeout(() => f(performance.now()), 16);
// Le compte du site d'Epicube Hub, s'il y en a un : on rafraichit sa session avant de lancer le jeu.
async function session() {
  const refresh = localStorage.getItem("epicube_hub_refresh");
  const expiry = Number(localStorage.getItem("epicube_hub_expiry") || 0) * 1000;
  if (!refresh || expiry > Date.now() + 60000) return;
  try {
    const r = await fetch("/api/auth/refresh", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ refresh_token: refresh }) });
    if (!r.ok) return;
    const s = await r.json();
    if (s.token) localStorage.setItem("epicube_hub_token", s.token);
    if (s.refresh_token) localStorage.setItem("epicube_hub_refresh", s.refresh_token);
    if (s.expires_at) localStorage.setItem("epicube_hub_expiry", String(s.expires_at));
  } catch (e) { /* hors ligne : le jeu demarre sans compte */ }
}
try {
  await session();
  const { default: init, start } = await import("./epicube_craft_web.js");
  await init();
  start();
  document.getElementById("attente").remove();
  document.getElementById("jeu").focus();
} catch (e) {
  console.error(e);
  etat.textContent = "Le jeu n'a pas pu démarrer : ce navigateur ne sait pas afficher la 3D (WebGL 2), ou la connexion a été coupée.";
}
if ("serviceWorker" in navigator) navigator.serviceWorker.register("sw.js", { scope: "/" }).catch(() => {});
