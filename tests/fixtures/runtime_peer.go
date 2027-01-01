// The workloads of runtime_peer.fwp, with the same results.
package main

import (
	"cmp"
	"fmt"
	"math"
	"os"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"time"
)

func mix(check, x uint64) uint64 { return (check ^ x) * 0x100000001b3 }

func scatter(k uint64) uint64 {
	x := k * 0x9e3779b97f4a7c15
	return x ^ x>>32
}

// ------------------------------------------------------------ Search tree

type tree struct {
	left, right *tree
	at          uint64
}

func insert(place **tree, key uint64) {
	for *place != nil {
		if key < (*place).at {
			place = &(*place).left
		} else {
			place = &(*place).right
		}
	}
	*place = &tree{at: key}
}

func (t *tree) raise() {
	if t != nil {
		t.left.raise()
		t.at++
		t.right.raise()
	}
}

func (t *tree) visit(check uint64) uint64 {
	if t == nil {
		return check
	}
	return t.right.visit(mix(t.left.visit(check), t.at))
}

func treeStep(size, i, check uint64) uint64 {
	var found *tree
	for k := i; k < i+size; k++ {
		insert(&found, scatter(k))
	}
	found.raise()
	return found.visit(check)
}

// ------------------------------------------------------------ Text

func sample(text string, check uint64) uint64 {
	check = mix(check, uint64(len(text)))
	for k := range 16 {
		var x uint64
		if place := k * len(text) / 16; place < len(text) {
			x = uint64(text[place])
		}
		check = mix(check, x)
	}
	return check
}

func textStep(size, i, check uint64) uint64 {
	var text []byte
	for k := range size {
		if k > 0 {
			text = append(text, '\n')
		}
		text = strconv.AppendUint(text, i+k, 10)
		text = append(text, ',')
		text = strconv.AppendUint(text, k*3, 10)
	}
	return sample(string(text), check)
}

// ------------------------------------------------------------ JSON

type kind uint8

const (
	null kind = iota
	no
	yes
	numeral
	quoted
	array
	object
)

// Numbers keep their text, and objects the order of their fields. Strings have
// no escapes here; one would be an error.
type value struct {
	kind   kind
	text   string
	items  []value
	fields []field
}

type field struct {
	name  string
	value value
}

type reader struct {
	data string
	at   int
}

func (r *reader) peek() byte {
	if r.at < len(r.data) {
		return r.data[r.at]
	}
	return 0
}

func (r *reader) blank() {
	for c := r.peek(); c == ' ' || c == '\t' || c == '\r' || c == '\n'; c = r.peek() {
		r.at++
	}
}

func (r *reader) expect(c byte) {
	r.blank()
	if r.peek() != c {
		panic("invalid JSON")
	}
	r.at++
}

func (r *reader) quoted() string {
	r.expect('"')
	start := r.at
	for r.peek() != '"' {
		if r.peek() == '\\' || r.peek() < 32 {
			panic("unexpected escape")
		}
		r.at++
	}
	r.at++
	// A copy, so that a value does not keep the whole document.
	return strings.Clone(r.data[start : r.at-1])
}

func (r *reader) word(name string, found kind) value {
	if !strings.HasPrefix(r.data[r.at:], name) {
		panic("invalid JSON")
	}
	r.at += len(name)
	return value{kind: found}
}

func (r *reader) digits() int {
	start := r.at
	for r.peek() >= '0' && r.peek() <= '9' {
		r.at++
	}
	if r.at == start {
		panic("invalid JSON")
	}
	return r.at - start
}

func (r *reader) number() value {
	start := r.at
	if r.peek() == '-' {
		r.at++
	}
	zero := r.peek() == '0'
	if r.digits() > 1 && zero {
		panic("invalid JSON")
	}
	if r.peek() == '.' {
		r.at++
		r.digits()
	}
	if r.peek() == 'e' || r.peek() == 'E' {
		r.at++
		if r.peek() == '+' || r.peek() == '-' {
			r.at++
		}
		r.digits()
	}
	return value{kind: numeral, text: strings.Clone(r.data[start:r.at])}
}

func (r *reader) more(end byte) bool {
	r.blank()
	if r.peek() == ',' {
		r.at++
		return true
	}
	r.expect(end)
	return false
}

func (r *reader) value() value {
	r.blank()
	switch r.peek() {
	case '"':
		return value{kind: quoted, text: r.quoted()}
	case 'n':
		return r.word("null", null)
	case 't':
		return r.word("true", yes)
	case 'f':
		return r.word("false", no)
	case '[':
		r.at++
		found := value{kind: array}
		if r.blank(); r.peek() == ']' {
			r.at++
			return found
		}
		for again := true; again; again = r.more(']') {
			found.items = append(found.items, r.value())
		}
		return found
	case '{':
		r.at++
		found := value{kind: object}
		if r.blank(); r.peek() == '}' {
			r.at++
			return found
		}
		for again := true; again; again = r.more('}') {
			name := r.quoted()
			r.expect(':')
			found.fields = append(found.fields, field{name, r.value()})
		}
		return found
	}
	return r.number()
}

func (v *value) nodes() uint64 {
	total := uint64(1)
	for i := range v.items {
		total += v.items[i].nodes()
	}
	for i := range v.fields {
		total += v.fields[i].value.nodes()
	}
	return total
}

func writeString(text []byte, s string) []byte {
	for i := range len(s) {
		if s[i] == '"' || s[i] == '\\' || s[i] < 32 {
			panic("unexpected escape")
		}
	}
	text = append(text, '"')
	text = append(text, s...)
	return append(text, '"')
}

func (v *value) write(text []byte) []byte {
	switch v.kind {
	case null:
		return append(text, "null"...)
	case yes:
		return append(text, "true"...)
	case no:
		return append(text, "false"...)
	case numeral:
		return append(text, v.text...)
	case quoted:
		return writeString(text, v.text)
	case array:
		text = append(text, '[')
		for i := range v.items {
			if i > 0 {
				text = append(text, ',')
			}
			text = v.items[i].write(text)
		}
		return append(text, ']')
	}
	text = append(text, '{')
	for i := range v.fields {
		if i > 0 {
			text = append(text, ',')
		}
		text = append(writeString(text, v.fields[i].name), ':')
		text = v.fields[i].value.write(text)
	}
	return append(text, '}')
}

func document(size uint64) string {
	var text strings.Builder
	text.WriteByte('[')
	for k := range size {
		if k > 0 {
			text.WriteByte(',')
		}
		fmt.Fprintf(&text, `{"id":%d,"name":"item %d","tags":["new","blue"],"price":%d}`, k, k, k*3)
	}
	text.WriteByte(']')
	return text.String()
}

func jsonStep(source string, check uint64) uint64 {
	r := reader{data: source}
	found := r.value()
	if r.blank(); r.at != len(source) {
		panic("invalid JSON")
	}
	return sample(string(found.write(nil)), mix(check, found.nodes()))
}

// ------------------------------------------------------------ Parser

type expression struct {
	kind        byte // '+', '*' or 0 for a number
	number      int64
	left, right *expression
}

func formula(at int64, size uint64) string {
	if size == 1 {
		return strconv.FormatInt(at%17-8, 10)
	}
	name, half := "+ ", size/2
	if size == 2 {
		name = "* "
	}
	return name + formula(at, half) + " " + formula(at+int64(half), size-half)
}

func parse(words []string) (*expression, []string) {
	word, rest := words[0], words[1:]
	if word == "+" || word == "*" {
		left, rest := parse(rest)
		right, rest := parse(rest)
		return &expression{kind: word[0], left: left, right: right}, rest
	}
	n, err := strconv.ParseInt(word, 10, 64)
	if err != nil {
		panic(err)
	}
	return &expression{number: n}, rest
}

func (e *expression) evaluate() int64 {
	if e.kind == 0 {
		return e.number
	}
	left, right := e.left.evaluate(), e.right.evaluate()
	if e.kind == '+' {
		sum := left + right
		if (left^sum)&(right^sum) < 0 {
			panic("addition overflow")
		}
		return sum
	}
	product := left * right
	if left != 0 && (product/left != right || left == -1 && right == math.MinInt64) {
		panic("multiplication overflow")
	}
	return product
}

func parseStep(source string, check uint64) uint64 {
	found, rest := parse(strings.Fields(source))
	if len(rest) > 0 {
		panic("trailing input")
	}
	return mix(check, uint64(found.evaluate()+1_000_000_000))
}

// ------------------------------------------------------------ Words

func prose(size uint64) string {
	words := make([]string, size)
	for k := range size {
		words[k] = fmt.Sprintf("Word%d,", k*k%1009)
	}
	return strings.Join(words, " ")
}

type entry struct {
	word  string
	count uint64
}

func wordsStep(source string, check uint64) uint64 {
	counts := map[string]uint64{}
	for _, word := range strings.Fields(source) {
		counts[strings.ReplaceAll(strings.ToLower(word), ",", "")]++
	}
	found := make([]entry, 0, len(counts))
	for word, count := range counts {
		found = append(found, entry{word, count})
	}
	slices.SortFunc(found, func(a, b entry) int {
		return cmp.Or(cmp.Compare(b.count, a.count), strings.Compare(a.word, b.word))
	})
	for _, e := range found[:min(5, len(found))] {
		check = sample(e.word, mix(check, e.count))
	}
	return check
}

// ------------------------------------------------------------ Program

func timed(repeats uint64, step func(i, check uint64) uint64) {
	start := time.Now()
	var check uint64
	for i := range repeats {
		check = step(i, check)
	}
	fmt.Println(check, time.Since(start).Nanoseconds())
}

func number(text string) uint64 {
	n, err := strconv.ParseUint(text, 10, 64)
	if err != nil {
		panic(err)
	}
	return n
}

func main() {
	if len(os.Args) != 4 {
		panic("expected a workload, a size and a number of repeats")
	}
	size, repeats := number(os.Args[2]), number(os.Args[3])
	switch os.Args[1] {
	case "tree":
		timed(repeats, func(i, check uint64) uint64 { return treeStep(size, i, check) })
	case "text":
		timed(repeats, func(i, check uint64) uint64 { return textStep(size, i, check) })
	case "json":
		source := document(size)
		timed(repeats, func(_, check uint64) uint64 { return jsonStep(source, check) })
	case "parse":
		source := formula(0, size)
		timed(repeats, func(_, check uint64) uint64 { return parseStep(source, check) })
	case "words":
		source := prose(size)
		timed(repeats, func(_, check uint64) uint64 { return wordsStep(source, check) })
	case "start":
		timed(repeats, func(_, check uint64) uint64 { return check })
	default:
		panic("unknown workload")
	}
	// Go's allocator does not use malloc, so it reports for itself.
	if os.Getenv("GO_ALLOCATIONS") == "1" {
		var m runtime.MemStats
		runtime.ReadMemStats(&m)
		fmt.Fprintln(os.Stderr, "allocations", m.Mallocs, m.TotalAlloc, m.HeapSys)
	}
}
