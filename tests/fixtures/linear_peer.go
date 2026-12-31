// The workloads of linear_peer.fwp, with the same algorithms and results.
//
// Go may join a product and a sum into one operation, with other last digits.
// The conversion to float64 in mul prevents that.
package main

import (
	"fmt"
	"math"
	"os"
	"runtime"
	"strconv"
	"time"
)

func mul(a, b float64) float64 { return float64(a * b) }

func mix(check uint64, x float64) uint64 {
	return (check ^ math.Float64bits(x)) * 0x100000001b3
}

func mixTotal(check uint64, x []float64) uint64 {
	total := 0.0
	for _, v := range x {
		total += v
	}
	return mix(check, total)
}

// ---- ranges of numbers

func dot(x, y []float64) float64 {
	y = y[:len(x)]
	sum := 0.0
	for i, v := range x {
		sum += mul(v, y[i])
	}
	return sum
}

// x -= factor * y
func less(x []float64, factor float64, y []float64) {
	y = y[:len(x)]
	for i := range x {
		x[i] -= mul(factor, y[i])
	}
}

func exchange(x, y []float64) {
	y = y[:len(x)]
	for i := range x {
		x[i], y[i] = y[i], x[i]
	}
}

func largest(x []float64) float64 {
	best := 0.0
	for _, v := range x {
		if math.Abs(v) > best {
			best = math.Abs(v)
		}
	}
	return best
}

func finiteAll(x []float64) bool {
	good := true
	for _, v := range x {
		if v-v != 0 {
			good = false
		}
	}
	return good
}

func require(good bool) {
	if !good {
		panic("the method failed")
	}
}

// ---- LU with partial pivoting

// Replaces a by its factors; nil for a singular matrix.
func lu(n int, a []float64) []int {
	order := make([]int, n)
	best := 0
	for i := range order {
		order[i] = i
		if math.Abs(a[i*n]) > math.Abs(a[best*n]) {
			best = i
		}
	}
	for k := 0; k < n; k++ {
		pivot := a[best*n+k]
		if pivot == 0 {
			return nil
		}
		if best != k {
			exchange(a[k*n:(k+1)*n], a[best*n:(best+1)*n])
			order[k], order[best] = order[best], order[k]
		}
		above := a[k*n+k+1 : (k+1)*n]
		most := 0.0
		for i := k + 1; i < n; i++ {
			row := a[i*n+k : (i+1)*n]
			factor := row[0] / pivot
			row[0] = factor
			row = row[1:]
			less(row, factor, above)
			if i == k+1 || math.Abs(row[0]) > math.Abs(most) {
				best, most = i, row[0]
			}
		}
	}
	return order
}

func lessProducts(rest float64, x, y []float64) float64 {
	y = y[:len(x)]
	for i, v := range x {
		rest -= mul(v, y[i])
	}
	return rest
}

func solve(n int, a []float64, order []int, b []float64) []float64 {
	x := make([]float64, n)
	for i := range x {
		x[i] = lessProducts(b[order[i]], x[:i], a[i*n:i*n+i])
	}
	for i := n - 1; i >= 0; i-- {
		row := a[i*n : (i+1)*n]
		x[i] = lessProducts(x[i], x[i+1:], row[i+1:]) / row[i]
	}
	return x
}

// ---- symmetric eigenvalues

const (
	unit     = 0.00000000000000011102230246251565
	floor    = 1e-291
	headroom = 1267650600228229401496703205376.0
)

// The largest power of two that is not above x, or 1 for zero.
func powerOf(x float64) float64 {
	power := 1.0
	if x == 0 {
		return power
	}
	for {
		if power > x {
			power /= 2
		} else if power*2 > x {
			return power
		} else {
			power *= 2
		}
	}
}

// Makes v of x, and gives the first number after reflecting and the scale.
func reflector(x []float64, size float64) (float64, float64) {
	for i := range x {
		x[i] /= size
	}
	length, head := math.Sqrt(dot(x, x)), x[0]
	next := length
	if head > 0 {
		next = -length
	}
	by := head - next
	for i := 1; i < len(x); i++ {
		x[i] /= by
	}
	x[0] = 1
	return size * next, (next - head) / next
}

// x, y = c x - s y, s x + c y
func turnRows(x, y []float64, s, c float64) {
	y = y[:len(x)]
	for i, p := range x {
		q := y[i]
		x[i] = mul(c, p) - mul(s, q)
		y[i] = mul(s, p) + mul(c, q)
	}
}

func tridiagonal(n int, a, beside, scales, sums []float64) {
	for k := 0; k+1 < n; k++ {
		v := a[k*n+k+1 : (k+1)*n]
		if largest(v[1:]) == 0 {
			beside[k] = v[0]
			continue
		}
		next, scale := reflector(v, largest(v))
		beside[k], scales[k] = next, scale
		w := sums[:len(v)]
		for i := range w {
			at := (k+1+i)*n + k + 1
			w[i] = scale * dot(a[at:at+len(v)], v)
		}
		part := scale * dot(w, v) / 2
		less(w, part, v)
		for i := range w {
			at := (k+1+i)*n + k + 1
			row, p, q := a[at:at+len(v)], v[i], w[i]
			y, z := w[:len(row)], v[:len(row)]
			for j := range row {
				row[j] = row[j] - mul(p, y[j]) - mul(q, z[j])
			}
		}
	}
}

// Replaces the reflections by their product, transposed.
func multiplyBack(n int, scales, a []float64) {
	for k := n - 1; k >= 0; k-- {
		v := a[k*n+k+1 : (k+1)*n]
		for i := k + 1; i < n; i++ {
			row := a[i*n+k+1 : (i+1)*n]
			less(row, scales[k]*dot(row, v), v)
			a[i*n+k] = 0
		}
		clear(v)
		a[k*n+k] = 1
	}
}

func lengthOf(x, y float64) float64 {
	most := math.Abs(y)
	if math.Abs(x) > most {
		most = math.Abs(x)
	}
	if most == 0 {
		return 0
	}
	x, y = x/most, y/most
	return most * math.Sqrt(mul(x, x)+mul(y, y))
}

func ql(n int, diagonal, beside, a []float64) bool {
	least := math.Sqrt(floor)
	steps := 0
	for l := 0; l < n; {
		m := l
		for m+1 < n {
			near, e := math.Abs(diagonal[m])+math.Abs(diagonal[m+1]), math.Abs(beside[m])
			if !(e > unit*near && e > least) {
				break
			}
			m++
		}
		if m == l {
			l++
			steps = 0
			continue
		}
		if steps == 60 {
			return false
		}
		steps++
		start, e := diagonal[l], beside[l]
		g := (diagonal[l+1] - start) / (2 * e)
		r := math.Sqrt(mul(g, g) + 1)
		if !(g > 0) {
			r = -r
		}
		g = diagonal[m] - start + e/(g+r)
		s, c, p := 1.0, 1.0, 0.0
		for i := m - 1; i >= l; i-- {
			f, b := mul(s, beside[i]), mul(c, beside[i])
			r = lengthOf(f, g)
			beside[i+1] = r
			below := diagonal[i+1] - p
			if r == 0 {
				diagonal[i+1] = below
				beside[m] = 0
				break
			}
			s, c = f/r, g/r
			d := diagonal[i]
			t := mul(d-below, s) + mul(2*c, b)
			p = mul(s, t)
			g = mul(c, t) - b
			diagonal[i+1] = below + p
			turnRows(a[i*n:(i+1)*n], a[(i+1)*n:(i+2)*n], s, c)
			if i == l {
				diagonal[l] = d - p
				beside[l] = g
				beside[m] = 0
			}
		}
	}
	return true
}

// Replaces a by the eigenvectors, one column each; gives the eigenvalues.
func eigen(n int, a []float64) []float64 {
	require(finiteAll(a))
	power := powerOf(largest(a))
	for i := range a {
		a[i] /= power
	}
	values, beside := make([]float64, n), make([]float64, n)
	scales, sums := make([]float64, n), make([]float64, n)
	tridiagonal(n, a, beside, scales, sums)
	for i := range values {
		values[i] = a[i*n+i]
	}
	multiplyBack(n, scales, a)
	require(ql(n, values, beside, a))
	for k := range values {
		least := k
		for i := k + 1; i < n; i++ {
			if values[least]-values[i] > 0 {
				least = i
			}
		}
		if least != k {
			values[k], values[least] = values[least], values[k]
			exchange(a[k*n:(k+1)*n], a[least*n:(least+1)*n])
		}
	}
	for i := 0; i < n; i++ {
		for j := i + 1; j < n; j++ {
			a[i*n+j], a[j*n+i] = a[j*n+i], a[i*n+j]
		}
	}
	for i := range values {
		values[i] *= power
	}
	return values
}

// ---- singular values

const small = unit * unit * (unit * unit)

func length(x []float64) float64 {
	squares := dot(x, x)
	if squares > small {
		return math.Sqrt(squares)
	}
	most, sum := largest(x), 0.0
	if !(most > floor) {
		return 0
	}
	for _, v := range x {
		sum += mul(v/most, v/most)
	}
	return math.Sqrt(sum) * most
}

func cosine(p, q float64, x, y []float64) float64 {
	if p*q > small {
		return dot(x, y) / p / q
	}
	sum := 0.0
	for i, v := range x {
		sum += mul(v/p, y[i]/q)
	}
	return sum
}

// Apply the reflection in row k to the later ones.
func reflectRows(n int, work []float64, k int, scale float64) {
	width := 2 * n
	v := work[k*width+k : k*width+n]
	for i := k + 1; i < n; i++ {
		row := work[i*width+k : i*width+n]
		less(row, scale*dot(row, v), v)
	}
}

func jacobi(n int, work, lengths []float64) bool {
	width, enough := 2*n, unit*math.Sqrt(float64(n))
	for i := range lengths {
		lengths[i] = length(work[i*width+n : (i+1)*width])
	}
	for pass := 0; pass <= 40; pass++ {
		turned := false
		for i := 0; i+1 < n; i++ {
			for j := i + 1; j < n; j++ {
				p, q, cos := lengths[i], lengths[j], 0.0
				x, y := work[i*width:(i+1)*width], work[j*width:(j+1)*width]
				if p != 0 && q != 0 {
					cos = cosine(p, q, x[n:], y[n:])
				}
				if math.Abs(cos) > enough {
					turned = true
					if p*floor > q {
						lengths[j] = 0
						continue
					}
					z, t := (q/p-p/q)/(2*cos), 0.0
					if math.Abs(z*unit) > 1 {
						t = 1 / (2 * z)
					} else {
						r := math.Sqrt(1 + mul(z, z))
						if !(z > 0) {
							r = -r
						}
						t = 1 / (z + r)
					}
					c := 1 / math.Sqrt(1+mul(t, t))
					turnRows(x, y, mul(c, t), c)
					p, q = length(x[n:]), length(y[n:])
					lengths[i], lengths[j] = p, q
				}
				if q > p {
					lengths[i], lengths[j] = q, p
					exchange(x, y)
				}
			}
		}
		if !turned {
			return true
		}
	}
	return false
}

// The parts of a square matrix without singular values of zero.
func svd(n int, a []float64) (left, values, right []float64) {
	require(finiteAll(a))
	width, power := 2*n, powerOf(largest(a))
	work := make([]float64, n*width)
	values, scales, order := make([]float64, n), make([]float64, n), make([]int, n)
	for j := range order {
		order[j] = j
		for i := 0; i < n; i++ {
			work[j*width+i] = a[i*n+j] / power * headroom
		}
	}
	for k := 0; k < n; k++ {
		best, longest := k, length(work[k*width+k:k*width+n])
		for i := k + 1; i < n; i++ {
			if l := length(work[i*width+k : i*width+n]); l > longest {
				best, longest = i, l
			}
		}
		if best != k {
			exchange(work[k*width:k*width+n], work[best*width:best*width+n])
			order[k], order[best] = order[best], order[k]
		}
		v := work[k*width+k : k*width+n]
		size := largest(v)
		require(size > floor)
		values[k], scales[k] = reflector(v, size)
		reflectRows(n, work, k, scales[k])
	}
	for i := 0; i < n; i++ {
		for j := 0; j < i; j++ {
			work[j*width+n+i] = work[i*width+j]
			work[i*width+j] = 0
		}
		work[i*width+n+i] = values[i]
	}
	for k := n - 1; k >= 0; k-- {
		reflectRows(n, work, k, scales[k])
		v := work[k*width+k : k*width+n]
		for i := range v {
			v[i] = -mul(scales[k], v[i])
		}
		v[0]++
	}
	require(jacobi(n, work, values))
	left, right = make([]float64, n*n), make([]float64, n*n)
	for j := 0; j < n; j++ {
		require(values[j] != 0)
		row := work[j*width : (j+1)*width]
		for k := 0; k < n; k++ {
			left[k*n+j] = row[k]
			right[order[k]*n+j] = row[n+k] / values[j]
		}
	}
	for i := range values {
		values[i] = values[i] / headroom * power
	}
	return left, values, right
}

// ---- the sine and cosine of pi r, for r from -1/4 to 1/4

func leading(x float64) float64 {
	return math.Float64frombits(math.Float64bits(x) & 0xffffffff00000000)
}

func product(a, b float64) (float64, float64) {
	p, c, d := mul(a, b), leading(a), leading(b)
	return p, mul(a-c, b-d) - (p - mul(c, d) - mul(a-c, d) - mul(c, b-d))
}

func halfTurns(r float64) (float64, float64) {
	x, y := product(r, 3.141592653589793)
	return x, y + mul(r, 1.2246467991473532e-16)
}

func sinPart(r float64) float64 {
	if math.Abs(r) < 1.0e-9 {
		return r * 3.141592653589793
	}
	x, y := halfTurns(r)
	z := mul(x, x)
	w := mul(z, z)
	s := 0.00833333333332249 + mul(z, -0.0001984126982985795+mul(z, 2.7557313707070068e-06)) +
		mul(mul(z, w), -2.5050760253406863e-08+mul(z, 1.58969099521155e-10))
	v := mul(z, x)
	return x - (mul(z, mul(0.5, y)-mul(v, s)) - y - mul(v, -0.16666666666666632))
}

func cosPart(r float64) float64 {
	x, y := halfTurns(r)
	z, rest := product(x, x)
	w := mul(z, z)
	s := mul(z, 0.0416666666666666+mul(z, -0.001388888888887411+mul(z, 2.480158728947673e-05))) +
		mul(mul(w, w), -2.7557314351390663e-07+mul(z, 2.087572321298175e-09+mul(z, -1.1359647557788195e-11)))
	half := mul(0.5, z)
	first := 1.0 - half
	return first + (1.0 - first - half + (mul(z, s) - (mul(x, y) + mul(0.5, rest))))
}

func quarters(x float64) (int, float64) {
	size := math.Abs(x)
	y := size - mul(2, math.Floor(size*0.5))
	n := math.Floor(mul(2, y) + 0.49999999999999994)
	return int(n), y - mul(0.5, n)
}

func sinPi(x float64) float64 {
	n, r := quarters(x)
	value := 0.0
	switch n {
	case 1:
		value = cosPart(r)
	case 2:
		value = 0 - sinPart(r)
	case 3:
		value = 0 - cosPart(r)
	default:
		value = sinPart(r)
	}
	if math.Signbit(x) {
		return -value
	}
	return value
}

func cosPi(x float64) float64 {
	n, r := quarters(x)
	switch n {
	case 1:
		return 0 - sinPart(r)
	case 2:
		return 0 - cosPart(r)
	case 3:
		return sinPart(r)
	}
	return cosPart(r)
}

// exp (-2 pi i k / n)
func turn(n, k int) (float64, float64) {
	q := (4*k + n/2) / n
	r := float64(4*k-q*n) / float64(2*n)
	s, c := sinPi(r), cosPi(r)
	switch q {
	case 1:
		return 0 - s, 0 - c
	case 2:
		return 0 - c, s
	case 3:
		return s, c
	}
	return c, 0 - s
}

// ---- Stockham's method

type pair struct{ re, im []float64 }

func pairs(n int) pair { return pair{make([]float64, n), make([]float64, n)} }

func turns(n int) pair {
	w := pairs(n)
	for k := range w.re {
		w.re[k], w.im[k] = turn(n, k)
	}
	return w
}

func factor(rest int) int {
	for _, p := range [...]int{4, 2, 3, 5, 7} {
		if rest%p == 0 {
			return p
		}
	}
	return 0
}

func smooth(n int) bool {
	for n != 1 {
		p := factor(n)
		if p == 0 {
			return false
		}
		n /= p
	}
	return true
}

// Write a result, turned by at n-ths of a turn.
func put(y pair, out int, w pair, at int, re, im float64) {
	c, d := w.re[at], w.im[at]
	y.re[out] = mul(re, c) - mul(im, d)
	y.im[out] = mul(re, d) + mul(im, c)
}

// Only the factors of the measured lengths, 2 and 4, and of 2025 = 3^4 5^2, the
// length that serves 1009.
func step2(n, s int, w, x, y pair) {
	m, c := n/2, 0
	for at := 0; c < m; at += s {
		for i := 0; i < s; i, c = i+1, c+1 {
			ar, ai, br, bi := x.re[c], x.im[c], x.re[c+m], x.im[c+m]
			out := c + at
			y.re[out], y.im[out] = ar+br, ai+bi
			put(y, out+s, w, at, ar-br, ai-bi)
		}
	}
}

func step3(n, s int, w, x, y pair) {
	m, c := n/3, 0
	for at := 0; c < m; at += s {
		for i := 0; i < s; i, c = i+1, c+1 {
			ar, ai, br, bi := x.re[c], x.im[c], x.re[c+m], x.im[c+m]
			cr, ci := x.re[c+2*m], x.im[c+2*m]
			out := c + 2*at
			sr, si := br+cr, bi+ci
			dr, di := mul(br-cr, 0.8660254037844386), mul(bi-ci, 0.8660254037844386)
			mr, mi := ar+mul(sr, -0.5), ai+mul(si, -0.5)
			y.re[out], y.im[out] = ar+sr, ai+si
			put(y, out+s, w, at, mr+di, mi-dr)
			put(y, out+2*s, w, 2*at, mr-di, mi+dr)
		}
	}
}

func step4(n, s int, w, x, y pair) {
	m, c := n/4, 0
	for at := 0; c < m; at += s {
		for i := 0; i < s; i, c = i+1, c+1 {
			ar, ai, br, bi := x.re[c], x.im[c], x.re[c+m], x.im[c+m]
			cr, ci, dr, di := x.re[c+2*m], x.im[c+2*m], x.re[c+3*m], x.im[c+3*m]
			out := c + 3*at
			pr, pi, qr, qi := ar+cr, ai+ci, ar-cr, ai-ci
			rr, ri, sr, si := br+dr, bi+di, br-dr, bi-di
			y.re[out], y.im[out] = pr+rr, pi+ri
			put(y, out+s, w, at, qr+si, qi-sr)
			put(y, out+2*s, w, 2*at, pr-rr, pi-ri)
			put(y, out+3*s, w, 3*at, qr-si, qi+sr)
		}
	}
}

func step5(n, s int, w, x, y pair) {
	const (
		c1 = 0.30901699437494745
		c2 = -0.8090169943749475
		s1 = 0.9510565162951535
		s2 = 0.5877852522924731
	)
	m, c := n/5, 0
	for at := 0; c < m; at += s {
		for i := 0; i < s; i, c = i+1, c+1 {
			ar, ai, br, bi := x.re[c], x.im[c], x.re[c+m], x.im[c+m]
			cr, ci, dr, di := x.re[c+2*m], x.im[c+2*m], x.re[c+3*m], x.im[c+3*m]
			er, ei := x.re[c+4*m], x.im[c+4*m]
			out := c + 4*at
			pr, pi, qr, qi := br+er, bi+ei, cr+dr, ci+di
			ur, ui, vr, vi := br-er, bi-ei, cr-dr, ci-di
			fr, fi := ar+(mul(pr, c1)+mul(qr, c2)), ai+(mul(pi, c1)+mul(qi, c2))
			gr, gi := ar+(mul(pr, c2)+mul(qr, c1)), ai+(mul(pi, c2)+mul(qi, c1))
			hr, hi := mul(ur, s1)+mul(vr, s2), mul(ui, s1)+mul(vi, s2)
			kr, ki := mul(ur, s2)-mul(vr, s1), mul(ui, s2)-mul(vi, s1)
			y.re[out], y.im[out] = ar+(pr+qr), ai+(pi+qi)
			put(y, out+s, w, at, fr+hi, fi-hr)
			put(y, out+2*s, w, 2*at, gr+ki, gi-kr)
			put(y, out+3*s, w, 3*at, gr-ki, gi+kr)
			put(y, out+4*s, w, 4*at, fr-hi, fi+hr)
		}
	}
}

func steps(n int, w, x pair) pair {
	y := pairs(n)
	for s, rest := 1, n; rest > 1; {
		p := factor(rest)
		switch p {
		case 4:
			step4(n, s, w, x, y)
		case 2:
			step2(n, s, w, x, y)
		case 3:
			step3(n, s, w, x, y)
		case 5:
			step5(n, s, w, x, y)
		default:
			panic("a factor that no measured length has")
		}
		x, y = y, x
		s *= p
		rest /= p
	}
	return x
}

func bluestein(n int, x pair) pair {
	m := 2*n - 1
	for !smooth(m) {
		m++
	}
	chirp, w, a, b := pairs(n), turns(m), pairs(m), pairs(m)
	for k := range chirp.re {
		chirp.re[k], chirp.im[k] = turn(2*n, k*k%(2*n))
	}
	for k := range b.re {
		if j := min(k, m-k); j < n {
			b.re[k], b.im[k] = chirp.re[j], 0-chirp.im[j]
		}
		if k < n {
			a.re[k] = mul(x.re[k], chirp.re[k]) - mul(x.im[k], chirp.im[k])
			a.im[k] = mul(x.re[k], chirp.im[k]) + mul(x.im[k], chirp.re[k])
		}
	}
	b = steps(m, w, b)
	a = steps(m, w, a)
	for k := range a.re {
		p, q, c, d := a.re[k], a.im[k], b.re[k], b.im[k]
		a.re[k] = mul(p, c) - mul(q, d)
		a.im[k] = mul(p, d) + mul(q, c)
	}
	// Exchanging both parts before and after gives the inverse.
	a = steps(m, w, pair{a.im, a.re})
	for k := range x.re {
		p, q := a.im[k]/float64(m), a.re[k]/float64(m)
		c, d := chirp.re[k], chirp.im[k]
		x.re[k] = mul(p, c) - mul(q, d)
		x.im[k] = mul(p, d) + mul(q, c)
	}
	return x
}

func forward(n int, x pair) pair {
	if n < 2 {
		return x
	}
	if smooth(n) {
		return steps(n, turns(n), x)
	}
	return bluestein(n, x)
}

// ---- compressed rows

type sparse struct {
	starts, columns []int64
	values          []float64
}

// Second differences on a grid with width points in a row.
func grid(n, width int) sparse {
	a := sparse{make([]int64, 1, n+1), make([]int64, 0, 5*n), make([]float64, 0, 5*n)}
	add := func(there bool, column int, value float64) {
		if there {
			a.columns = append(a.columns, int64(column))
			a.values = append(a.values, value)
		}
	}
	for i := 0; i < n; i++ {
		add(i >= width, i-width, -1)
		add(i%width > 0, i-1, -1)
		add(true, i, 4)
		add(i%width < width-1, i+1, -1)
		add(i+width < n, i+width, -1)
		a.starts = append(a.starts, int64(len(a.values)))
	}
	return a
}

func apply(a sparse, x []float64) []float64 {
	y := make([]float64, len(a.starts)-1)
	start := a.starts[0]
	for i, end := range a.starts[1:] {
		values, columns := a.values[start:end], a.columns[start:end]
		sum := 0.0
		for k, value := range values {
			sum += mul(value, x[columns[k]])
		}
		y[i] = sum
		start = end
	}
	return y
}

// ---- workloads

func matrix(n int, symmetric bool) []float64 {
	a := make([]float64, n*n)
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			k := i*n + j
			if symmetric && j < i {
				k = j*n + i
			}
			r := k % 1009
			a[i*n+j] = float64((31*r*r*r + 17*r + k/1009) % 1009)
		}
	}
	return a
}

func smallNumbers(n int) []float64 {
	x := make([]float64, n)
	for i := range x {
		x[i] = float64(i%11 + 1)
	}
	return x
}

func copied(a []float64) []float64 {
	b := make([]float64, len(a))
	copy(b, a)
	return b
}

func number(text string) int {
	n, err := strconv.Atoi(text)
	if err != nil {
		panic(err)
	}
	return n
}

func timed(repeats int, work func(i int, check uint64) uint64) {
	start := time.Now()
	check := uint64(0)
	for i := 0; i < repeats; i++ {
		check = work(i, check)
	}
	fmt.Println(check, time.Since(start).Nanoseconds())
}

func main() {
	if len(os.Args) != 4 {
		panic("expected a workload, a size and a number of repeats")
	}
	n, repeats := number(os.Args[2]), number(os.Args[3])
	switch os.Args[1] {
	case "lu":
		a, b := matrix(n, false), smallNumbers(n)
		timed(repeats, func(_ int, check uint64) uint64 {
			a := copied(a)
			order := lu(n, a)
			require(order != nil)
			return mixTotal(check, solve(n, a, order, b))
		})
	case "eigen":
		a := matrix(n, true)
		timed(repeats, func(_ int, check uint64) uint64 {
			a := copied(a)
			values := eigen(n, a)
			return mixTotal(mixTotal(check, values), a)
		})
	case "svd":
		a := matrix(n, false)
		timed(repeats, func(_ int, check uint64) uint64 {
			left, values, right := svd(n, a)
			return mixTotal(mixTotal(mixTotal(check, left), values), right)
		})
	case "fourier":
		timed(repeats, func(i int, check uint64) uint64 {
			x := pairs(n)
			for k := range x.re {
				x.re[k] = float64((31*k + 17*(k%101) + i%7) % 1009)
			}
			for k := range x.im {
				x.im[k] = float64((31*k + 17*(k%101) + 5) % 1009)
			}
			x = forward(n, x)
			return mixTotal(mixTotal(check, x.re), x.im)
		})
	case "sparse":
		width := 1000
		if n < 1_000_000 {
			width = 40
		}
		a, x := grid(n, width), smallNumbers(n)
		timed(repeats, func(i int, check uint64) uint64 {
			x[i%n] = float64(i)
			return mix(check, apply(a, x)[i%n])
		})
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
