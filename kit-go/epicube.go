// Package epicube est le noyau du kit Go d'Epicube Craft : les échanges avec le jeu.
//
// Un mod, un plugin ou une extension écrit en Go se compile en WebAssembly :
//
//	GOOS=wasip1 GOARCH=wasm go build -buildmode=c-shared -trimpath -ldflags="-s -w" -o mod.wasm .
//
// On n'utilise ce paquet directement que pour ce qui est rare (une fonction du jeu par son numéro) : les
// paquets server (mods et plugins) et client (mods et extensions) offrent tout le reste.
//
// Le script tourne dans un bac à sable : ni fichiers, ni réseau, ni système. Ce qu'il écrit avec fmt.Println ou print
// va dans le journal du jeu. Une panique arrête l'appel en cours, pas le jeu.
package epicube

import (
	"encoding/binary"
	"math"
	"runtime"
	"unsafe"
)

// Kind dit ce qu'est une valeur échangée avec le jeu.
type Kind byte

const (
	Nil Kind = iota
	Bool
	Num
	Str
)

// Val est une valeur échangée avec le jeu : rien, un booléen, un nombre ou un texte.
type Val struct {
	Kind Kind
	B    bool
	N    float64
	S    string
}

// V fait une valeur d'une valeur Go : nil, bool, un nombre (int, float64...), string, ou une Val.
func V(x any) Val {
	switch v := x.(type) {
	case nil:
		return Val{}
	case Val:
		return v
	case bool:
		return Val{Kind: Bool, B: v}
	case string:
		return Val{Kind: Str, S: v}
	case int:
		return Val{Kind: Num, N: float64(v)}
	case int32:
		return Val{Kind: Num, N: float64(v)}
	case int64:
		return Val{Kind: Num, N: float64(v)}
	case uint8:
		return Val{Kind: Num, N: float64(v)}
	case uint16:
		return Val{Kind: Num, N: float64(v)}
	case uint32:
		return Val{Kind: Num, N: float64(v)}
	case float32:
		return Val{Kind: Num, N: float64(v)}
	case float64:
		return Val{Kind: Num, N: v}
	case interface{ String() string }:
		return Val{Kind: Str, S: v.String()}
	case error:
		return Val{Kind: Str, S: v.Error()}
	default:
		return Val{Kind: Str, S: "?"}
	}
}

// IsNil : la valeur est absente.
func (v Val) IsNil() bool { return v.Kind == Nil }

// Float rend le nombre (0 si ce n'en est pas un).
func (v Val) Float() float64 {
	if v.Kind == Num {
		return v.N
	}
	return 0
}

// Int rend le nombre, arrondi vers le bas.
func (v Val) Int() int { return int(math.Floor(v.Float())) }

// Text rend le texte (vide si ce n'en est pas un).
func (v Val) Text() string {
	if v.Kind == Str {
		return v.S
	}
	return ""
}

// Truth rend le booléen (faux si ce n'en est pas un).
func (v Val) Truth() bool { return v.Kind == Bool && v.B }

// At rend la valeur numéro i d'une liste, ou une valeur vide.
func At(vals []Val, i int) Val {
	if i >= 0 && i < len(vals) {
		return vals[i]
	}
	return Val{}
}

func encode(vals []Val) []byte {
	out := make([]byte, 0, 16*len(vals))
	for _, v := range vals {
		switch v.Kind {
		case Nil:
			out = append(out, 0)
		case Bool:
			b := byte(0)
			if v.B {
				b = 1
			}
			out = append(out, 1, b)
		case Num:
			out = append(out, 2)
			out = binary.LittleEndian.AppendUint64(out, math.Float64bits(v.N))
		case Str:
			out = append(out, 3)
			out = binary.LittleEndian.AppendUint32(out, uint32(len(v.S)))
			out = append(out, v.S...)
		}
	}
	return out
}

func decode(data []byte) []Val {
	var out []Val
	for len(data) > 0 {
		tag := data[0]
		data = data[1:]
		switch tag {
		case 0:
			out = append(out, Val{})
		case 1:
			if len(data) < 1 {
				return out
			}
			out = append(out, Val{Kind: Bool, B: data[0] != 0})
			data = data[1:]
		case 2:
			if len(data) < 8 {
				return out
			}
			out = append(out, Val{Kind: Num, N: math.Float64frombits(binary.LittleEndian.Uint64(data))})
			data = data[8:]
		case 3:
			if len(data) < 4 {
				return out
			}
			n := int(binary.LittleEndian.Uint32(data))
			data = data[4:]
			if len(data) < n {
				return out
			}
			out = append(out, Val{Kind: Str, S: string(data[:n])})
			data = data[n:]
		default:
			return out
		}
	}
	return out
}

// ------------------------------------------------------------------------------------------------ mémoire

// Les octets réservés pour que le jeu y écrive, gardés jusqu'à ce qu'on les reprenne.
var pending = map[uint32][]byte{}

func addr(b []byte) uint32 { return uint32(uintptr(unsafe.Pointer(unsafe.SliceData(b)))) }

//go:wasmexport ec_alloc
func ecAlloc(n uint32) uint32 {
	buf := make([]byte, max(n, 1))
	p := addr(buf)
	pending[p] = buf
	return p
}

func take(p, n uint32) []byte {
	buf, ok := pending[p]
	if !ok {
		return nil
	}
	delete(pending, p)
	return buf[:n]
}

// La dernière réponse rendue au jeu : elle vit jusqu'à la suivante.
var reply []byte

func answer(vals []Val) uint64 {
	if len(vals) == 0 {
		return 0
	}
	reply = encode(vals)
	return uint64(addr(reply))<<32 | uint64(len(reply))
}

// ------------------------------------------------------------------------------------------------ appels au jeu

//go:wasmimport epicube call
func hostCall(op, ptr, n uint32) uint64

// Call appelle une fonction du jeu par son numéro (voir op.go). Si le jeu répond par une erreur, l'appel en
// cours du script s'arrête avec son message (comme une panique).
func Call(op uint32, args ...any) []Val {
	vals := make([]Val, len(args))
	for i, a := range args {
		vals[i] = V(a)
	}
	data := encode(vals)
	if cap(data) == 0 {
		data = make([]byte, 0, 1)
	}
	packed := hostCall(op, addr(data[:cap(data)]), uint32(len(data)))
	runtime.KeepAlive(data)
	p, n := uint32(packed>>32), uint32(packed)
	if n == 0 {
		return nil
	}
	r := take(p, n)
	if len(r) == 0 {
		return nil
	}
	if r[0] != 0 {
		panic(Failure(string(r[1:])))
	}
	return decode(r[1:])
}

// Failure est l'erreur rendue par une fonction du jeu.
type Failure string

func (f Failure) Error() string { return string(f) }

// Side dit où tourne le script : "serveur", "plugin", "client" ou "extension".
func Side() string {
	return At(Call(OpSide), 0).Text()
}

// Log écrit dans le journal du jeu.
func Log(text string) {
	switch Side() {
	case "client", "extension":
		Call(OpCLog, text)
	default:
		Call(OpLog, text)
	}
}

// ------------------------------------------------------------------------------------------------ démarrage

var starts = map[string]func(){}

// OnStart déclare ce que fait le script quand il démarre de ce côté : "serveur" (le côté monde d'un mod, ou un
// plugin), "client" (le côté écran d'un mod, ou une extension). Les paquets server et client l'appellent.
func OnStart(side string, f func()) { starts[side] = f }

//go:wasmexport ec_init
func ecInit() {
	defer recovered()
	side := Side()
	f := starts[side]
	switch side {
	case "plugin":
		f = starts["serveur"]
	case "extension":
		f = starts["client"]
	}
	if f != nil {
		f()
	}
}

// recovered transforme une panique en erreur rendue au jeu : l'appel s'arrête, le script reste en vie.
func recovered() {
	if r := recover(); r != nil {
		fail(r)
	}
}

func fail(r any) {
	{
		var msg string
		switch e := r.(type) {
		case Failure:
			msg = string(e)
		case error:
			msg = e.Error()
		case string:
			msg = e
		case interface{ String() string }:
			msg = e.String()
		default:
			msg = "panique (valeur non textuelle)"
		}
		Call(OpFail, msg)
	}
}

// ------------------------------------------------------------------------------------------------ événements

type handler func(args []Val) bool

var handlers = map[string][]handler{}
var commands = map[string]func(args []Val) string{}

// On écoute un événement du jeu par son nom. La fonction reçoit ses valeurs (pour un événement de joueur : son
// numéro, son nom, puis le reste) et renvoie false pour refuser l'action.
func On(event string, f func(args []Val) bool) {
	if _, ok := handlers[event]; !ok {
		Call(OpListen, event)
	}
	handlers[event] = append(handlers[event], f)
}

// AddCommand range la fonction d'une commande déclarée au jeu (voir server.Command).
func AddCommand(name string, f func(args []Val) string) { commands[name] = f }

const (
	kindEvent   = 0
	kindCommand = 1
)

//go:wasmexport ec_handle
func ecHandle(kind, ptr, n uint32) (out uint64) {
	defer func() {
		if r := recover(); r != nil {
			out = 0
			fail(r)
		}
	}()
	vals := decode(take(ptr, n))
	if len(vals) == 0 {
		return 0
	}
	name := vals[0].Text()
	rest := vals[1:]
	if kind == kindCommand {
		if f, ok := commands[name]; ok {
			if text := f(rest); text != "" {
				return answer([]Val{V(text)})
			}
		}
		return 0
	}
	// Un événement sans joueur arrive avec deux cases vides à la place du joueur.
	if len(rest) >= 2 && rest[0].IsNil() && rest[1].IsNil() {
		rest = rest[2:]
	}
	ok := true
	for _, f := range handlers[name] {
		if !f(rest) {
			ok = false
		}
	}
	return answer([]Val{V(ok)})
}
