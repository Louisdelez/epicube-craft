// Compteur d'omamori : combien d'omamori d'immortalité porte le joueur, à gauche de la barre rapide, et combien
// en ont été consumés depuis le début de la partie et dans ce monde ; un message quand l'un d'eux sauve le joueur
// (TotemCounter).
package main

import (
	"math"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	frame  = client.RGBA(0.07, 0.06, 0.13, 0.8)
	golden = client.RGBA(1, 0.82, 0.3, 1)
	dim    = client.RGBA(0.75, 0.75, 0.8, 1)
	alarm  = client.RGBA(1, 0.3, 0.25, 1)
)

var (
	totem   = -1 // le numéro de l'omamori ; -1 : pas encore trouvé
	looked  int  // ticks depuis la dernière recherche
	session int  // consumés depuis le début de la partie
	world   int  // consumés dans ce monde (gardé par Store)
	place   string
	flash   int // ticks qui restent au message
	flashN  int // combien il en restait au moment du message
)

// fold : minuscules, sans accents, pour chercher un nom.
func fold(s string) string {
	r := strings.NewReplacer("à", "a", "â", "a", "é", "e", "è", "e", "ê", "e", "ë", "e", "î", "i", "ï", "i", "ô", "o", "ō", "o", "ù", "u", "û", "u", "ū", "u", "ç", "c")
	return r.Replace(strings.ToLower(s))
}

// find cherche l'omamori d'immortalité parmi les objets du jeu.
func find() {
	fallback := -1
	for _, it := range client.Items(-1) {
		n := fold(it.Name + " " + it.Word)
		if !strings.Contains(n, "omamori") {
			continue
		}
		if strings.Contains(n, "immortal") {
			totem = it.ID
			return
		}
		if fallback < 0 {
			fallback = it.ID
		}
	}
	totem = fallback
}

// say écrit avec une ombre.
func say(x, y float64, t string, c client.Color) {
	client.Text(x+1, y+1, t, client.Black.Alpha(0.7))
	client.Text(x, y, t, c)
}

func sayBig(x, y, k float64, t string, c client.Color) {
	client.TextSize(x+k, y+k, k, t, client.Black.Alpha(0.7*c.A))
	client.TextSize(x, y, k, t, c)
}

func init() {
	client.Start(func() {
		client.OnTick(func() {
			if totem < 0 {
				if looked%100 == 0 {
					find()
				}
				looked++
			}
			// Un autre monde : son propre compte.
			if p := client.Place(); p != place {
				place = p
				world = 0
				if v, ok := client.Load("consumes"); ok {
					world, _ = strconv.Atoi(v)
				}
			}
			if flash > 0 {
				flash--
			}
		})
		client.OnTotem(func() {
			session++
			world++
			client.Store("consumes", strconv.Itoa(world))
			if client.Flag("message") {
				flash = int(math.Max(1, client.Setting("duree")) * 20)
				// Le jeu retire l'omamori consumé au même moment : on compte ce qui reste un peu après, à l'image.
				flashN = -1
			}
		})
		client.OnHUD(func() {
			if totem < 0 {
				return
			}
			if g := client.GameMode(); g == 1 || g == 3 {
				return
			}
			n := client.CountOf(totem)
			w, h := client.Screen()
			client.Above()
			if n > 0 || client.Flag("sans") {
				// La barre rapide fait 180 points de large, centrée, à 3 points du bas ; la case de la main gauche
				// occupe 30 points à sa gauche quand elle tient quelque chose.
				right := math.Floor((w-180)/2) - 6
				if _, ok := client.Offhand(); ok {
					right -= 30
				}
				label := "x" + strconv.Itoa(n)
				col := client.White
				if n == 0 {
					label, col = "0", alarm
				}
				bw := 16 + 4 + client.TextWidth(label) + 6
				bx, by := right-bw, h-22
				client.Rect(bx, by, bw, 20, frame)
				if n == 0 {
					client.Rect(bx, by, bw, 1, alarm)
					client.Rect(bx, by+19, bw, 1, alarm)
				}
				client.IconID(bx+2, by+2, 16, totem)
				if n == 0 {
					client.Rect(bx+2, by+2, 16, 16, client.Black.Alpha(0.55))
				}
				say(bx+20, by+6, label, col)
				if client.Flag("consumes") && (session > 0 || world > 0) {
					t := "Consumés : " + strconv.Itoa(session) + " (partie) - " + strconv.Itoa(world) + " (monde)"
					tw := client.TextWidth(t) * 0.75
					client.Rect(right-tw-4, by-10, tw+4, 9, client.Shadow)
					client.TextSize(right-tw-2, by-9, 0.75, t, dim)
				}
			}
			if flash > 0 {
				if flashN < 0 {
					flashN = n
				}
				a := math.Min(1, float64(flash)/15)
				title := "Omamori consumé !"
				k := 1.5
				tw := client.TextWidth(title) * k
				y := math.Floor(h * 0.28)
				sayBig(math.Floor((w-tw)/2), y, k, title, golden.Alpha(a))
				sub := "Il en reste " + strconv.Itoa(flashN)
				c := client.White.Alpha(a)
				if flashN == 0 {
					sub = "Il n'en reste plus aucun"
					c = alarm.Alpha(a)
				} else if flashN == 1 {
					sub = "Il en reste un"
				}
				sw := client.TextWidth(sub)
				client.IconID(math.Floor((w-sw)/2)-12, y+15, 10, totem)
				client.Text(math.Floor((w-sw)/2)+1, y+17, sub, client.Black.Alpha(0.7*a))
				client.Text(math.Floor((w-sw)/2), y+16, sub, c)
			}
		})
	})
}
