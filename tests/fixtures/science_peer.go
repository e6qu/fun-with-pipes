// The workloads of science_peer.fwp, with the same algorithms and results.
//
// Go may join a product and a sum into one operation, with other last digits.
// The conversions to float64 around products prevent that.
package main

import (
	"fmt"
	"math"
	"math/bits"
	"os"
	"runtime"
	"strconv"
	"time"
)

type prng struct{ key, stream, position, spare uint64 }

func mix(check uint64, x float64) uint64 {
	return (check ^ math.Float64bits(x)) * 0x100000001b3
}

func block(key, stream, index uint64) (uint64, uint64) {
	a, b, c, d := uint32(index), uint32(index>>32), uint32(stream), uint32(stream>>32)
	left, right := uint32(key), uint32(key>>32)
	for range 10 {
		p, q := 0xD2511F53*uint64(a), 0xCD9E8D57*uint64(c)
		a, b, c, d = uint32(q>>32)^b^left, uint32(q), uint32(p>>32)^d^right, uint32(p)
		left += 0x9E3779B9
		right += 0xBB67AE85
	}
	return uint64(a) | uint64(b)<<32, uint64(c) | uint64(d)<<32
}

func (g *prng) next() uint64 {
	var value uint64
	if g.position&1 == 1 {
		value, g.spare = g.spare, 0
	} else {
		value, g.spare = block(g.key, g.stream, g.position>>1)
	}
	g.position++
	return value
}

func (g *prng) uniform() float64     { return float64(g.next()>>11) * 0x1p-53 }
func (g *prng) openUniform() float64 { return (float64(g.next()>>12) + 0.5) * 0x1p-52 }

func (g *prng) below(n uint64) uint64 {
	for {
		high, low := bits.Mul64(g.next(), n)
		if low >= n || low >= -n%n {
			return high
		}
	}
}

// ln is the natural logarithm of a positive normal number.
func ln(x float64) float64 {
	b := math.Float64bits(x)
	exponent := (b + 0x00095f6400000000) >> 52
	n := float64(exponent) - 1023.0
	f := math.Float64frombits(b+0x3ff0000000000000-exponent<<52) - 1.0
	s := f / (2.0 + f)
	z := float64(s * s)
	w := float64(z * z)
	half := float64(0.5 * f * f)
	even := float64(z * (0.6666666666666735 + float64(w*(0.2857142874366239+float64(w*(0.1818357216161805+float64(w*0.14798198605116586)))))))
	odd := float64(w * (0.3999999999940942 + float64(w*(0.22222198432149784+float64(w*0.15313837699209373)))))
	rest := float64(s*(half+(even+odd))) + float64(n*1.9082149292705877e-10)
	return float64(n*0.6931471803691238) - (half - rest - f)
}

// polynomial is c[0] + r * (c[1] + r * ...).
func polynomial(r float64, c *[8]float64) float64 {
	high := c[4] + float64(r*(c[5]+float64(r*(c[6]+float64(r*c[7])))))
	return c[0] + float64(r*(c[1]+float64(r*(c[2]+float64(r*(c[3]+float64(r*high)))))))
}

// The coefficients of Wichura's AS 241.
var (
	centralTop    = [8]float64{3.3871328727963665, 133.14166789178438, 1971.5909503065513, 13731.69376550946, 45921.95393154987, 67265.7709270087, 33430.57558358813, 2509.0809287301227}
	centralBottom = [8]float64{1.0, 42.31333070160091, 687.1870074920579, 5394.196021424751, 21213.794301586597, 39307.89580009271, 28729.085735721943, 5226.495278852854}
	nearTop       = [8]float64{1.4234371107496835, 4.630337846156546, 5.769497221460691, 3.6478483247632045, 1.2704582524523684, 0.2417807251774506, 0.022723844989269184, 0.0007745450142783414}
	nearBottom    = [8]float64{1.0, 2.053191626637759, 1.6763848301838038, 0.6897673349851, 0.14810397642748008, 0.015198666563616457, 0.0005475938084995345, 1.0507500716444169e-09}
	farTop        = [8]float64{6.657904643501103, 5.463784911164114, 1.7848265399172913, 0.29656057182850487, 0.026532189526576124, 0.0012426609473880784, 2.7115555687434876e-05, 2.0103343992922881e-07}
	farBottom     = [8]float64{1.0, 0.599832206555888, 0.1369298809227358, 0.014875361290850615, 0.0007868691311456133, 1.8463183175100548e-05, 1.421511758316446e-07, 2.0442631033899397e-15}
)

func normalQuantile(p float64) float64 {
	q := p - 0.5
	if math.Abs(q) <= 0.425 {
		r := 0.180625 - float64(q*q)
		return float64(q*polynomial(r, &centralTop)) / polynomial(r, &centralBottom)
	}
	tail := 1.0 - p
	if q < 0.0 {
		tail = p
	}
	s := math.Sqrt(0.0 - ln(tail))
	var z float64
	if s <= 5.0 {
		r := s - 1.6
		z = polynomial(r, &nearTop) / polynomial(r, &nearBottom)
	} else {
		r := s - 5.0
		z = polynomial(r, &farTop) / polynomial(r, &farBottom)
	}
	if q < 0.0 {
		return 0.0 - z
	}
	return z
}

func uniforms(size int, g *prng) []float64 {
	xs := make([]float64, size)
	for i := range xs {
		xs[i] = g.uniform()
	}
	return xs
}

func fill(size, repeats int) uint64 {
	var check uint64
	for i := range repeats {
		xs := uniforms(size, &prng{key: uint64(i)})
		check = mix(check, xs[size-1])
	}
	return check
}

func normalSum(size, repeats int) uint64 {
	var check uint64
	for i := range repeats {
		g := prng{key: uint64(i)}
		total := 0.0
		for range size {
			total += normalQuantile(g.openUniform())
		}
		check = mix(check, total)
	}
	return check
}

func shuffle(items []int64, repeats int) uint64 {
	g := prng{key: 7}
	for range repeats {
		for last := len(items) - 1; last >= 1; last-- {
			pick := g.below(uint64(last) + 1)
			items[pick], items[last] = items[last], items[pick]
		}
	}
	var check uint64
	for _, x := range items {
		check = mix(check, float64(x))
	}
	return check
}

type sum struct{ value, rest float64 }

func (s *sum) add(x float64) {
	total := s.value + x
	moved := total - s.value
	s.rest += (s.value - (total - moved)) + (x - moved)
	s.value = total
}

// summarize lacks the second pass of `stats` for extreme values and stops there.
func summarize(xs []float64, check uint64) uint64 {
	smallest, largest := math.Inf(1), math.Inf(-1)
	for _, x := range xs {
		if x < smallest || x != x {
			smallest = x
		}
		if x > largest || x != x {
			largest = x
		}
	}
	var all, squares sum
	for _, x := range xs {
		all.add(x)
	}
	count := float64(len(xs))
	mean := (all.value + all.rest) / count
	first := 0.0
	for _, x := range xs {
		d := x - mean
		first += d
		squares.add(float64(d * d))
	}
	second := squares.value + squares.rest
	if !(second > 1e-60*count && second < 1e60*count) {
		panic("extreme values")
	}
	sd := math.Sqrt((second - float64(first*first)/count) / (count - 1.0))
	return mix(mix(mix(mix(check, mean), sd), smallest), largest)
}

func summary(xs []float64, repeats int) uint64 {
	var check uint64
	for i := range repeats {
		xs[i%len(xs)] = float64(i)
		check = summarize(xs, check)
	}
	return check
}

func timed(work func() uint64) {
	start := time.Now()
	check := work()
	fmt.Println(check, time.Since(start).Nanoseconds())
}

func number(text string) int {
	n, err := strconv.Atoi(text)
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
	case "fill":
		timed(func() uint64 { return fill(size, repeats) })
	case "normal":
		timed(func() uint64 { return normalSum(size, repeats) })
	case "shuffle":
		items := make([]int64, size)
		for i := range items {
			items[i] = int64(i)
		}
		timed(func() uint64 { return shuffle(items, repeats) })
	case "summary":
		xs := uniforms(size, &prng{key: 11})
		timed(func() uint64 { return summary(xs, repeats) })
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
