// Un fil de maillage de la version web : une seconde instance du module du jeu, qui ne fait que construire les
// maillages des chunks (le jeu, lui, ne s'y lance pas). Il recoit un travail en octets et rend son maillage.
// En cas de panne, il le dit (un message qui n'est pas un maillage) : la page reprend alors le maillage elle-meme.
import init, { maille } from "./epicube_craft_web.js";
const pret = init();
onmessage = async (e) => {
  try {
    await pret;
    const fait = maille(new Uint8Array(e.data));
    postMessage(fait.buffer, [fait.buffer]);
  } catch (err) {
    postMessage("panne : " + err);
  }
};
