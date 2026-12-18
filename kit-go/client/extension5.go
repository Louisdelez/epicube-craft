package client

import "github.com/Louisdelez/epicube-craft/kit-go"

// La vague 4 du plan des extensions (docs/plan-extensions.md) : la caméra. Ce qu'une extension en demande vaut
// pour une image : elle le redemande à chaque OnHUD, et la caméra du jeu revient dès qu'elle cesse.

// Zoom multiplie le champ de vision (0,1 : dix fois plus près) ; la souris ralentit d'autant. Deux extensions qui
// zooment : le plus fort l'emporte.
func Zoom(factor float64) { call(epicube.OpEZoom, factor) }

// Orbit place la caméra autour du joueur : à dist blocs derrière lui (sans traverser les murs), tournée de yaw et
// penchée de pitch degrés de plus que son regard, décalée de side blocs sur le côté (vue d'épaule).
func Orbit(dist, yaw, pitch, side float64) { call(epicube.OpEOrbit, dist, yaw, pitch, side) }

// FreeCam détache la caméra du joueur : en x, y, z, avec un cap (degrés, comme Look) et une inclinaison.
func FreeCam(x, y, z, heading, pitch float64) { call(epicube.OpEFreeCam, x, y, z, heading, pitch) }

// Roll penche l'image de deg degrés (le roulis d'un vol).
func Roll(deg float64) { call(epicube.OpERoll, deg) }

// Freeze arrête le joueur pour cette image : ses touches de déplacement et la souris ne le bougent plus (elles
// restent lisibles par KeyDown et MouseLook, pour mener une caméra libre).
func Freeze() { call(epicube.OpEFreeze, true) }

// LockLook garde le regard du joueur pour cette image : la souris ne le tourne plus (regard libre).
func LockLook() { call(epicube.OpELockLook, true) }

// MouseLook rend ce que la souris a tourné à cette image, en degrés (cap vers la droite, inclinaison vers le
// haut), réglages de sensibilité compris.
func MouseLook() (heading, pitch float64) {
	v := call(epicube.OpEMouseLook)
	return epicube.At(v, 0).Float(), epicube.At(v, 1).Float()
}
