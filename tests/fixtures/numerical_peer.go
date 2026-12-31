// The workloads of numerical_peer.fwp, with the same algorithms and results. The
// derivatives are written by hand, with the roundings of the calculated ones.
//
// Go may join a product and a sum into one operation, with other last digits. The
// conversion to float64 in mul prevents that. Go also calculates constants exactly,
// so constants that need the rounded result are variables.
package main

import (
	"fmt"
	"math"
	"os"
	"runtime"
	"strconv"
	"time"
)

var unit = 0.00000000000000011102230246251565

func mul(a, b float64) float64 { return float64(a * b) }

func require(good bool) {
	if !good {
		panic("no result")
	}
}

func mix(check uint64, x float64) uint64 {
	return (check ^ math.Float64bits(x)) * 0x100000001b3
}

func mixAll(check uint64, x []float64) uint64 {
	for _, v := range x {
		check = mix(check, v)
	}
	return check
}

func finite(x float64) bool { return x-x == 0 }

func dot(x, y []float64) float64 {
	y = y[:len(x)]
	sum := 0.0
	for i, v := range x {
		sum += mul(v, y[i])
	}
	return sum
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

func norm(x []float64) float64 {
	most, sum := largest(x), 0.0
	if !(most > 0) {
		for _, v := range x {
			sum += v
		}
		return sum
	}
	for _, v := range x {
		y := v / most
		sum += mul(y, y)
	}
	return mul(most, math.Sqrt(sum))
}

// ---- the power and logarithm of lib/special.fwp

func powerOfTwo(k float64) float64 {
	return math.Float64frombits(uint64(int64(k)+1023) << 52)
}

func scaled(k, x float64) float64 {
	if k < -1021 {
		return x * powerOfTwo(k+1000) * 9.332636185032189e-302
	}
	if k > 1023 {
		return x * 2 * powerOfTwo(k-1)
	}
	return x * powerOfTwo(k)
}

func power(x float64) float64 {
	if x > 709.782712893384 {
		return math.Inf(1)
	}
	if x < -745.1332191019411 {
		return 0
	}
	if x != x {
		return x
	}
	k := math.Floor(mul(1.4426950408889634, x) + 0.5)
	high := x - mul(k, 0.6931471803691238)
	low := mul(k, 1.9082149292705877e-10)
	r := high - low
	t := mul(r, r)
	c := r - mul(t, 0.16666666666666602+mul(t, -0.0027777777777015593+
		mul(t, 6.613756321437934e-05+mul(t, -1.6533902205465252e-06+
			mul(t, 4.1381367970572385e-08)))))
	value := 1 + high
	return scaled(k, value+(1-value+high-(low-mul(r, c)/(2-c))))
}

func ln(x float64) float64 {
	k := 0.0
	if math.IsInf(x, 1) {
		return x
	}
	if !(x >= 2.2250738585072014e-308) {
		if x == 0 {
			return math.Inf(-1)
		}
		if !(x > 0) {
			return math.NaN()
		}
		k = -54
		x *= 18014398509481984
	}
	bits := math.Float64bits(x)
	exponent := (bits + 0x00095f6400000000) >> 52
	n := float64(exponent) - 1023 + k
	f := math.Float64frombits(bits+0x3ff0000000000000-exponent<<52) - 1
	s := f / (2 + f)
	z := mul(s, s)
	w := mul(z, z)
	half := mul(mul(0.5, f), f)
	r := mul(z, 0.6666666666666735+mul(w, 0.2857142874366239+
		mul(w, 0.1818357216161805+mul(w, 0.14798198605116586)))) +
		mul(w, 0.3999999999940942+mul(w, 0.22222198432149784+mul(w, 0.15313837699209373)))
	rest := mul(s, half+r) + mul(n, 1.9082149292705877e-10)
	return mul(n, 0.6931471803691238) - (half - rest - f)
}

func raised(p, x float64) float64 { return power(mul(p, ln(x))) }

// ---- the sine of pi x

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
		mul(mul(w, w), -2.7557314351390663e-07+
			mul(z, 2.087572321298175e-09+mul(z, -1.1359647557788195e-11)))
	half := mul(0.5, z)
	first := 1 - half
	return first + (1 - first - half + (mul(z, s) - (mul(x, y) + mul(0.5, rest))))
}

func sinPi(x float64) float64 {
	size := math.Abs(x)
	y := size - mul(2, math.Floor(size*0.5))
	n := math.Floor(mul(2, y) + 0.49999999999999994)
	r := y - mul(0.5, n)
	var value float64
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

// ---- splines

func rise(i int, xs, ys []float64) float64 {
	return (ys[i+1] - ys[i]) / (xs[i+1] - xs[i])
}

// Slopes of the spline whose first two and last two cubics are one, for at least 4 points.
func spline(xs, ys []float64) []float64 {
	n := len(xs)
	for i, x := range xs {
		require(finite(x) && (i == 0 || x > xs[i-1]))
	}
	shares, slopes := make([]float64, n), make([]float64, n)
	share, slope := 0.0, 0.0
	for i := range xs {
		var a, b, c, r float64
		if i == 0 || i == n-1 {
			near, far := 0, 1
			if i > 0 {
				near, far = n-2, n-3
			}
			h, k := xs[near+1]-xs[near], xs[far+1]-xs[far]
			sum := h + k
			r = (mul(mul(h+mul(2, sum), k), rise(near, xs, ys)) +
				mul(mul(h, h), rise(far, xs, ys))) / sum
			b = k
			if i == 0 {
				c = sum
			} else {
				a = sum
			}
		} else {
			h, k := xs[i]-xs[i-1], xs[i+1]-xs[i]
			a, b, c = k, mul(2, h+k), h
			r = mul(3, mul(k, rise(i-1, xs, ys))+mul(h, rise(i, xs, ys)))
		}
		pivot := b - mul(a, share)
		share = c / pivot
		slope = (r - mul(a, slope)) / pivot
		shares[i], slopes[i] = share, slope
	}
	for i := n - 2; i >= 0; i-- {
		slopes[i] -= mul(shares[i], slopes[i+1])
	}
	return slopes
}

func splineAt(xs, ys, slopes []float64, x float64) float64 {
	i, high := 0, len(xs)-1
	require(xs[0] <= x && x <= xs[high])
	for high-i > 1 {
		middle := i + (high-i)/2
		if xs[middle] <= x {
			i = middle
		} else {
			high = middle
		}
	}
	h := xs[i+1] - xs[i]
	line := (ys[i+1] - ys[i]) / h
	left, right := slopes[i], slopes[i+1]
	twist := left + right - mul(2, line)
	fromLeft, fromRight := x-xs[i], x-xs[i+1]
	y, t, m, bend := ys[i], fromLeft, left, line-left-twist
	if fromLeft+fromRight > 0 {
		y, t, m, bend = ys[i+1], fromRight, right, right-line+twist
	}
	s := t / h
	return y + mul(t, m+mul(s, bend+mul(s, twist)))
}

func curve(check uint64, xs, ys []float64) uint64 {
	n := len(xs)
	slopes := spline(xs, ys)
	width, sum := xs[n-1]/float64(n), 0.0
	for i := range xs {
		sum += splineAt(xs, ys, slopes, mul(float64(i*7919%n)+0.35, width))
	}
	return mix(check, sum)
}

// ---- integrals: Gauss and Kronrod's rule with 21 positions

var nodes = [11]float64{
	0.0, 0.14887433898163122, 0.2943928627014602, 0.4333953941292472, 0.5627571346686047,
	0.6794095682990244, 0.7808177265864169, 0.8650633666889845, 0.9301574913557082,
	0.9739065285171717, 0.9956571630258081,
}
var weights = [11]float64{
	0.1494455540029169, 0.14773910490133849, 0.14277593857706009, 0.13470921731147334,
	0.12349197626206584, 0.10938715880229764, 0.0931254545836976, 0.07503967481091996,
	0.054755896574351995, 0.032558162307964725, 0.011694638867371874,
}
var gaussWeights = [11]float64{
	0.0, 0.29552422471475287, 0.0, 0.26926671930999635, 0.0, 0.21908636251598204, 0.0,
	0.1494513491505806, 0.0, 0.06667134430868814, 0.0,
}

type part struct{ low, high, value, error float64 }

func rule(f func(float64) float64, low, high float64) (part, float64) {
	half, middle := mul(high, 0.5)-mul(low, 0.5), mul(low, 0.5)+mul(high, 0.5)
	center := f(middle)
	kronrod := mul(center, weights[0])
	gauss, whole := 0.0, math.Abs(kronrod)
	var lefts, rights [11]float64
	for i := 1; i <= 10; i++ {
		away := mul(half, nodes[i])
		left, right := f(middle-away), f(middle+away)
		kronrod += mul(weights[i], left+right)
		gauss += mul(gaussWeights[i], left+right)
		whole += mul(weights[i], math.Abs(left)+math.Abs(right))
		lefts[i], rights[i] = left, right
	}
	mean := mul(kronrod, 0.5)
	spread := mul(weights[0], math.Abs(center-mean))
	for i := 1; i <= 10; i++ {
		spread += mul(weights[i], math.Abs(lefts[i]-mean)+math.Abs(rights[i]-mean))
	}
	size, apart := math.Abs(half), math.Abs(kronrod-gauss)
	least := mul(mul(mul(10, unit), whole), size)
	share, error := mul(200, apart)/spread, apart
	if spread > 0 && share < 1 {
		error = mul(mul(spread, share), math.Sqrt(share))
	}
	return part{low, high, mul(kronrod, half), max(least, mul(error, size))}, least
}

// The value, its error and the evaluations. The intervals are a heap with the largest
// error first.
func integral(evaluations int, tolerance float64, f func(float64) float64, a, b float64) (float64, float64, int) {
	first, least := rule(f, a, b)
	heap, used, error := []part{first}, 21, first.error
	for {
		require(finite(error))
		exact := error
		if error <= tolerance {
			exact = 0
			for _, p := range heap {
				exact += p.error
			}
		}
		if exact <= tolerance {
			value := 0.0
			for _, p := range heap {
				value += p.value
			}
			return value, exact, used
		}
		top := heap[0]
		middle := mul(top.low, 0.5) + mul(top.high, 0.5)
		require(!(error <= 2*least || middle == top.low || middle == top.high))
		require(used+42 <= evaluations)
		left, leftLeast := rule(f, top.low, middle)
		right, rightLeast := rule(f, middle, top.high)
		used += 42
		error = exact - top.error + (left.error + right.error)
		least = max(least, leftLeast+rightLeast)
		i := 0
		for {
			next := 2*i + 1
			if next >= len(heap) {
				break
			}
			if next+1 < len(heap) && heap[next+1].error > heap[next].error {
				next++
			}
			if !(heap[next].error > left.error) {
				break
			}
			heap[i] = heap[next]
			i = next
		}
		heap[i] = left
		i = len(heap)
		heap = append(heap, right)
		for i > 0 && right.error > heap[(i-1)/2].error {
			heap[i] = heap[(i-1)/2]
			i = (i - 1) / 2
		}
		heap[i] = right
	}
}

// ---- BFGS

type point struct {
	x, gradient []float64
	value       float64
}

func newPoint(n int) *point { return &point{make([]float64, n), make([]float64, n), 0} }

// Rosenbrock's valley, with its gradient.
func valley(p *point) {
	x, g := p.x, p.gradient[:len(p.x)]
	p.value = 0
	for i := 0; i+1 < len(x); i++ {
		along, across := x[i+1]-mul(x[i], x[i]), 1-x[i]
		p.value += mul(mul(100, along), along) + mul(across, across)
	}
	clear(g)
	for i := len(x) - 2; i >= 0; i-- {
		along, across := x[i+1]-mul(x[i], x[i]), 1-x[i]
		steep := mul(100, along) + mul(100, along)
		g[i] = g[i] - (across + across) - mul(steep, x[i]) - mul(steep, x[i])
		g[i+1] += steep
	}
}

// Finds a lower point from `start` in the direction `d`, or nil. `spare` holds two
// points to write to.
func search(f func(*point), start *point, d []float64, slope, step float64, evaluations int,
	used *int, spare *[2]*point) *point {
	origin := start.value
	noise := mul(mul(10, unit), math.Abs(origin))
	low, atLow, slopeLow := 0.0, origin, slope
	high, atHigh, slopeHigh := 0.0, 0.0, 0.0
	closed := false
	var best *point
	for *used < evaluations {
		trial := spare[0]
		for i, x := range start.x {
			trial.x[i] = x + mul(step, d[i])
		}
		f(trial)
		*used++
		value, rise := trial.value, dot(d, trial.gradient)
		usable := finite(value) && finite(rise)
		level := usable && math.Abs(value-origin) <= noise
		lower := usable && (value <= origin+mul(mul(0.0001, step), slope) ||
			(level && rise <= mul(-0.9998, slope)))
		enough := lower && math.Abs(rise) <= mul(0.9, math.Abs(slope))
		if enough || (lower && (best == nil || value < best.value)) {
			best = trial
			spare[0], spare[1] = spare[1], spare[0]
		}
		if enough {
			return best
		}
		if !lower || (value >= atLow && low > 0 && !level) {
			closed, high, atHigh, slopeHigh = true, step, value, rise
			if !usable {
				atHigh, slopeHigh = math.Inf(1), 0
			}
		} else {
			turned := rise >= 0
			if closed {
				turned = mul(rise, high-low) >= 0
			}
			if turned {
				closed, high, atHigh, slopeHigh = true, low, atLow, slopeLow
			}
			low, atLow, slopeLow = step, value, rise
		}
		if !closed {
			step = mul(4, step)
			continue
		}
		width := high - low
		if math.Abs(width) <= mul(mul(4, unit), max(math.Abs(high), math.Abs(low))) {
			return best
		}
		s := slopeLow + slopeHigh - mul(3, atHigh-atLow)/width
		root := math.Sqrt(max(0, mul(s, s)-mul(slopeLow, slopeHigh)))
		if !(width > 0) {
			root = 0 - root
		}
		t := high - mul(width, slopeHigh+root-s)/(slopeHigh-slopeLow+mul(2, root))
		one, other := low+mul(0.1, width), high-mul(0.1, width)
		if t >= min(one, other) && t <= max(one, other) {
			step = t
		} else {
			step = low + mul(0.5, width)
		}
	}
	return best
}

// y = h x
func apply(h, x, y []float64) {
	n := len(x)
	for i := range y {
		y[i] = dot(x, h[i*n:(i+1)*n])
	}
}

// The lowest point and the evaluations.
func bfgs(evaluations int, tolerance float64, f func(*point), start []float64) (*point, int) {
	n := len(start)
	now, spare := newPoint(n), [2]*point{newPoint(n), newPoint(n)}
	h, z := make([]float64, n*n), make([]float64, n)
	d, s, y := make([]float64, n), make([]float64, n), make([]float64, n)
	used, known := 1, false
	copy(now.x, start)
	f(now)
	for {
		require(finite(now.value))
		for _, g := range now.gradient {
			require(finite(g))
		}
		steepest, first := largest(now.gradient), 1.0
		if steepest <= tolerance {
			return now, used
		}
		require(used < evaluations)
		if known {
			apply(h, now.gradient, d)
		} else {
			copy(d, now.gradient)
			first = min(1, 1/steepest)
		}
		for i := range d {
			d[i] = 0 - d[i]
		}
		slope := dot(now.gradient, d)
		var next *point
		if slope < 0 {
			next = search(f, now, d, slope, first, evaluations, &used, &spare)
		}
		if next == nil {
			require(used < evaluations && known)
			known = false
			continue
		}
		for i := range s {
			s[i] = next.x[i] - now.x[i]
			y[i] = next.gradient[i] - now.gradient[i]
		}
		product := dot(s, y)
		if product > 0 {
			if !known {
				clear(h)
				scale := product / dot(y, y)
				for i := 0; i < n; i++ {
					h[i*n+i] = scale
				}
				known = true
			}
			apply(h, y, z)
			c := (1 + dot(y, z)/product) / product
			for i, si := range s {
				row, zi := h[i*n:(i+1)*n], z[i]
				for j := range row {
					row[j] += mul(mul(c, si), s[j]) - (mul(zi, s[j])+mul(si, z[j]))/product
				}
			}
		}
		// `next` was the point written last, which `search` moved to the second place.
		spare[1] = now
		now = next
	}
}

// ---- Levenberg and Marquardt's method, for 4 parameters

type row = [4]float64
type sample struct{ t, y float64 }

// The differences from every sample, and their derivatives.
func differences(data []sample, p *row, values []float64, slopes []row) {
	for i, v := range data {
		square := mul(v.t, v.t)
		above := p[0] + mul(p[1], v.t)
		below := 1 + mul(p[2], v.t) + mul(p[3], square)
		whole := mul(below, below)
		values[i] = above/below - v.y
		slopes[i] = row{below / whole, mul(v.t, below) / whole,
			(0 - mul(above, v.t)) / whole, (0 - mul(above, square)) / whole}
	}
}

// The step with the smallest sum of squares, by Householder reflections.
func damped(damping float64, sizes *row, slopes []row, values []float64, a []row, b, v []float64) row {
	m := len(values)
	var scales, p row
	for i := range slopes {
		for j := range sizes {
			a[i][j] = slopes[i][j] / sizes[j]
		}
		b[i] = 0 - values[i]
	}
	for i := range sizes {
		a[m+i] = row{}
		a[m+i][i] = math.Sqrt(damping)
		b[m+i] = 0
	}
	for k := range sizes {
		for i := k; i < len(a); i++ {
			v[i] = a[i][k]
		}
		size := largest(v[k:])
		if size == 0 {
			continue
		}
		for i := k; i < len(a); i++ {
			v[i] /= size
		}
		length, head := math.Sqrt(dot(v[k:], v[k:])), v[k]
		next := length
		if head > 0 {
			next = -length
		}
		by, scale := head-next, (next-head)/next
		for i := k + 1; i < len(a); i++ {
			v[i] /= by
			a[i][k] = v[i]
		}
		a[k][k] = mul(size, next)
		sums := a[k]
		for i := k + 1; i < len(a); i++ {
			for j := k + 1; j < 4; j++ {
				sums[j] += mul(v[i], a[i][j])
			}
		}
		for j := k + 1; j < 4; j++ {
			a[k][j] -= mul(scale, sums[j])
		}
		for i := k + 1; i < len(a); i++ {
			factor := mul(scale, v[i])
			for j := k + 1; j < 4; j++ {
				a[i][j] -= mul(factor, sums[j])
			}
		}
		scales[k] = scale
	}
	for k := range sizes {
		require(a[k][k] != 0)
		sum := b[k]
		for i := k + 1; i < len(a); i++ {
			sum += mul(a[i][k], b[i])
		}
		step := mul(scales[k], sum)
		b[k] -= step
		for i := k + 1; i < len(a); i++ {
			b[i] -= mul(step, a[i][k])
		}
	}
	for i := 3; i >= 0; i-- {
		rest := b[i]
		for j := i + 1; j < 4; j++ {
			rest -= mul(b[j], a[i][j])
		}
		b[i] = rest / a[i][i]
		p[i] = b[i] / sizes[i]
	}
	return p
}

// The parameters, the size of the differences and the evaluations.
func leastSquares(evaluations int, tolerance float64, data []sample, x row) (row, float64, int) {
	m := len(data)
	values, slopes := make([]float64, m), make([]row, m)
	nextValues, nextSlopes := make([]float64, m), make([]row, m)
	a, b, v := make([]row, m+4), make([]float64, m+4), make([]float64, m+4)
	var most, sizes row
	differences(data, &x, values, slopes)
	size, damping, growth, used := norm(values), 1e-12, 2.0, 1
	for {
		for j := range most {
			for i := range slopes {
				v[i] = slopes[i][j]
			}
			most[j] = max(most[j], norm(v[:m]))
			sizes[j] = 1
			if most[j] > 0 {
				sizes[j] = most[j]
			}
		}
		require(finite(size))
		p := damped(damping, &sizes, slopes, values, a, b, v)
		next, small := x, true
		for j := range x {
			next[j] = x[j] + p[j]
			small = small && math.Abs(p[j]) <= mul(tolerance, math.Abs(x[j]))
		}
		if small && damping <= 0.01 {
			return next, size, used
		}
		require(next != x && !(damping > 1e30))
		require(used < evaluations)
		differences(data, &next, nextValues, nextSlopes)
		used++
		nextSize := norm(nextValues)
		for i := range slopes {
			v[i] = dot(slopes[i][:], p[:]) + values[i]
		}
		expected := norm(v[:m])
		promised := mul(size-expected, size+expected)
		gained := mul(size-nextSize, size+nextSize)
		good := finite(nextSize)
		level := good && math.Abs(gained) <= 1e-14*size*size && promised <= 1e-13*size*size
		lower := good && gained >= 0 && (promised <= 0 || gained > mul(0.0001, promised))
		if lower {
			share := 1.0
			if promised > 0 {
				share = mul(2, gained)/promised - 1
			}
			damping = max(1e-20, mul(damping, max(1.0/3.0, 1-mul(mul(share, share), share))))
		} else if level {
			damping = max(1e-20, damping/3)
		} else {
			damping = mul(damping, growth)
			growth = mul(2, growth)
			continue
		}
		growth, x, size = 2, next, nextSize
		values, nextValues = nextValues, values
		slopes, nextSlopes = nextSlopes, slopes
	}
}

// ---- two bodies by Dormand and Prince's method, and by Runge and Kutta's

var turn = 6.283185307179586
var start = [4]float64{0.5, 0, 0, 1.7320508075688772}

func orbit(x *[4]float64) [4]float64 {
	square := mul(x[0], x[0]) + mul(x[1], x[1])
	cube := mul(square, math.Sqrt(square))
	return [4]float64{x[2], x[3], 0 - x[0]/cube, 0 - x[1]/cube}
}

var shares = [7][6]float64{
	{},
	{0.2},
	{3.0 / 40.0, 9.0 / 40.0},
	{44.0 / 45.0, -56.0 / 15.0, 32.0 / 9.0},
	{19372.0 / 6561.0, -25360.0 / 2187.0, 64448.0 / 6561.0, -212.0 / 729.0},
	{9017.0 / 3168.0, -355.0 / 33.0, 46732.0 / 5247.0, 49.0 / 176.0, -5103.0 / 18656.0},
	{35.0 / 384.0, 0.0, 500.0 / 1113.0, 125.0 / 192.0, -2187.0 / 6784.0, 11.0 / 84.0},
}
var errors = [7]float64{
	71.0 / 57600.0, 0.0, -71.0 / 16695.0, 71.0 / 1920.0, -17253.0 / 339200.0, 22.0 / 525.0, -0.025,
}

func unitOf(tolerance, x float64) float64 { return mul(tolerance, max(1, math.Abs(x))) }

// The square root of the mean square of x[i] / unit[i].
func mean(x, unit []float64) float64 {
	sum := 0.0
	for i, v := range x {
		v /= unit[i]
		sum += mul(v, v)
	}
	return math.Sqrt(sum / float64(len(x)))
}

// The first length to try, for times that rise. `f` writes the speed at its first argument.
func beginning(f func(x, k []float64), tolerance, span float64, y, slope []float64) float64 {
	n := len(y)
	units, next, speeds := make([]float64, n), make([]float64, n), make([]float64, n)
	for i := range y {
		units[i] = unitOf(tolerance, y[i])
	}
	place, speed, small := mean(y, units), mean(slope, units), 1e-6
	if !(place < 1e-5 || speed < 1e-5) {
		small = mul(0.01, place) / speed
	}
	small = min(small, math.Abs(span))
	for i := range y {
		next[i] = y[i] + mul(small, slope[i])
	}
	f(next, speeds)
	for i := range y {
		next[i] = speeds[i] - slope[i]
	}
	most := max(speed, mean(next, units)/small)
	long := max(1e-6, mul(small, 0.001))
	if !(most <= 1e-15) {
		long = raised(0.2, 0.01/most)
	}
	long = min(mul(100, small), long, math.Abs(span))
	if finite(long) && long > 0 {
		return long
	}
	return small
}

// The values at the end and the evaluations.
func adaptive(steps int, tolerance, end float64, y [4]float64) ([4]float64, int) {
	var k [7][4]float64
	k[0] = orbit(&y)
	h := beginning(func(x, k []float64) {
		found := orbit((*[4]float64)(x))
		copy(k, found[:])
	}, tolerance, end, y[:], k[0][:])
	time, before, held := 0.0, 1e-4, false
	for used := 1; used <= steps; used++ {
		left := end - time
		last := math.Abs(left) <= mul(1.01, math.Abs(h))
		if last {
			h = left
		}
		var next, missed, units [4]float64
		for s := 1; s <= 6; s++ {
			for i := range next {
				sum := 0.0
				for j := 0; j < s; j++ {
					sum += mul(shares[s][j], k[j][i])
				}
				next[i] = y[i] + mul(h, sum)
			}
			k[s] = orbit(&next)
		}
		for i := range next {
			sum := 0.0
			for j := range errors {
				sum += mul(errors[j], k[j][i])
			}
			missed[i] = mul(h, sum)
			units[i] = unitOf(tolerance, max(math.Abs(y[i]), math.Abs(next[i])))
		}
		error := mean(missed[:], units[:])
		shrink := raised(0.17, error) / 0.9
		if error <= 1 {
			if last {
				return next, 2 + 6*used
			}
			time += h
			y = next
			growth, most := 10.0, 10.0
			if error > 0 {
				growth = raised(0.04, before) / shrink
			}
			if held {
				most = 1
			}
			h = mul(h, max(0.2, min(growth, most)))
			k[0] = k[6]
			before, held = max(error, 1e-4), false
		} else {
			share := 0.1
			if finite(error) {
				share = max(0.2, 1/shrink)
			}
			h = mul(h, share)
			require(math.Abs(h) > mul(16*unit, max(math.Abs(time), math.Abs(left))))
			held = true
		}
	}
	panic("too many steps")
}

func rk4(steps int, h float64, x [4]float64) [4]float64 {
	half, sixth := h/2, h/6
	var y [4]float64
	for step := 0; step < steps; step++ {
		first := orbit(&x)
		for i := range y {
			y[i] = x[i] + mul(half, first[i])
		}
		second := orbit(&y)
		for i := range y {
			y[i] = x[i] + mul(half, second[i])
		}
		third := orbit(&y)
		for i := range y {
			y[i] = x[i] + mul(h, third[i])
		}
		last := orbit(&y)
		for i := range x {
			x[i] += mul(sixth, first[i]+mul(2, second[i])+mul(2, third[i])+last[i])
			require(finite(x[i]))
		}
	}
	return x
}

// ---- Robertson's reactions by the Radau IIA method of order 5

var root6 = 2.449489742783178
var early = (4 - root6) / 10
var late = (4 + root6) / 10
var forFirst, forSecond = mul(-7, root6) - 13, mul(7, root6) - 13

const (
	single = 3.6378342527444957
	even   = 2.6810828736277521
	odd    = 3.0504301992474105
)

type three = [3]float64

func toStages(x three) three {
	a, b, c := x[0], x[1], x[2]
	return three{
		mul(0.091232394870892942792, a) - mul(0.14125529502095420843, b) - mul(0.030029194105147424492, c),
		mul(0.24171793270710701896, a) + mul(0.20412935229379993199, b) + mul(0.38294211275726193779, c),
		mul(0.96604818261509293619, a) + b,
	}
}

func toParts(a, b, c float64) three {
	return three{
		mul(4.3255798900631553510, a) + mul(0.33919925181580986954, b) + mul(0.54177053993587487119, c),
		mul(-4.1787185915519047273, a) - mul(0.32768282076106238708, b) + mul(0.47662355450055045196, c),
		mul(-0.50287263494578687595, a) + mul(2.5719269498556054292, b) - mul(0.59603920482822492497, c),
	}
}

func reactions(x *three) three {
	slow, fast := mul(0.04, x[0]), mul(mul(1e4, x[1]), x[2])
	square := mul(mul(3e7, x[1]), x[1])
	return three{fast - slow, slow - fast - square, square}
}

func reactionSlopes(x *three) [3]three {
	byB, byC := mul(1e4, x[2]), mul(1e4, x[1])
	square := mul(3e7, x[1]) + mul(3e7, x[1])
	return [3]three{{-0.04, byB, byC}, {0.04, 0 - byB - square, 0 - byC}, {0, square, 0}}
}

// The factors of an n by n matrix with n up to 6.
type factors struct {
	n     int
	a     [6][6]float64
	order [6]int
}

// False for a singular matrix. The matrix in `f` is replaced by its factors.
func (f *factors) lu() bool {
	best, a := 0, f.a[:f.n]
	for i := range a {
		f.order[i] = i
		if math.Abs(a[i][0]) > math.Abs(a[best][0]) {
			best = i
		}
	}
	for k := range a {
		pivot, most := a[best][k], 0.0
		if pivot == 0 {
			return false
		}
		if best != k {
			a[k], a[best] = a[best], a[k]
			f.order[k], f.order[best] = f.order[best], f.order[k]
		}
		for i := k + 1; i < len(a); i++ {
			factor := a[i][k] / pivot
			a[i][k] = factor
			for j := k + 1; j < len(a); j++ {
				a[i][j] -= mul(factor, a[k][j])
			}
			if i == k+1 || math.Abs(a[i][k+1]) > math.Abs(most) {
				best, most = i, a[i][k+1]
			}
		}
	}
	return true
}

func (f *factors) solve(b *[6]float64) [6]float64 {
	var x [6]float64
	a := f.a[:f.n]
	for i := range a {
		x[i] = b[f.order[i]]
		for j := 0; j < i; j++ {
			x[i] -= mul(x[j], a[i][j])
		}
	}
	for i := len(a) - 1; i >= 0; i-- {
		for j := i + 1; j < len(a); j++ {
			x[i] -= mul(x[j], a[i][j])
		}
		x[i] /= a[i][i]
	}
	return x
}

type systems struct{ small, large factors }

func (f *systems) factor(h float64, slopes *[3]three) bool {
	f.small.n, f.large.n = 3, 6
	f.large.a = [6][6]float64{}
	for i := range slopes {
		for j, slope := range slopes[i] {
			small, large := 0-slope, 0-slope
			if i == j {
				small, large = single/h-slope, even/h-slope
				f.large.a[i][3+j], f.large.a[3+i][j] = 0-odd/h, odd/h
			}
			f.small.a[i][j] = small
			f.large.a[i][j], f.large.a[3+i][3+j] = large, large
		}
	}
	return f.small.lu() && f.large.lu()
}

func curved(x *three, s float64) float64 {
	a, b, c := x[0], x[1], x[2]
	last, between := (b-c)/(late-1), (a-b)/(early-late)
	bend := (between - last) / (early - 1)
	twist := bend - (between-a/early)/late
	return mul(s, last+mul(s-(late-1), bend+mul(s-(early-1), twist)))
}

// Newton's method for the stages: whether and how fast it converged, and the rounds.
func newton(precise float64, units *three, h float64, y *three, f *systems, stages *[3]three) (bool, float64, int) {
	var parts, speeds [3]three
	before, rate := 0.0, 0.0
	for i, s := range stages {
		parts[i] = toParts(s[0], s[1], s[2])
	}
	for k := 1; k <= 7; k++ {
		for s := range speeds {
			var x three
			for i := range x {
				x[i] = y[i] + stages[i][s]
			}
			speeds[s] = reactions(&x)
		}
		var one, two [6]float64
		for i, p := range parts {
			w := toParts(speeds[0][i], speeds[1][i], speeds[2][i])
			one[i] = w[0] - mul(single, p[0])/h
			two[i] = w[1] - (mul(even, p[1])-mul(odd, p[2]))/h
			two[3+i] = w[2] - (mul(even, p[2])+mul(odd, p[1]))/h
		}
		one, two = f.small.solve(&one), f.large.solve(&two)
		sum := 0.0
		for i := range units {
			c := one[i] / units[i]
			sum += mul(c, c)
		}
		for i, c := range two {
			c /= units[i%3]
			sum += mul(c, c)
		}
		change := math.Sqrt(sum / 9)
		left := change
		if k == 2 {
			rate = change / before
		} else if k > 2 {
			rate = math.Sqrt(mul(rate, change/before))
		}
		if k > 1 {
			left = mul(rate/(1-rate), change)
		}
		settled := change <= mul(0.01, precise) || (k > 1 && rate < 0.99 && left <= precise)
		if !finite(change) || (k > 1 && !settled &&
			(rate >= 0.99 || mul(left, raised(float64(7-k), rate)) > precise)) {
			return false, rate, k
		}
		for i, p := range parts {
			parts[i] = three{p[0] + one[i], p[1] + two[i], p[2] + two[3+i]}
			stages[i] = toStages(parts[i])
		}
		if settled {
			return true, rate, k
		}
		before = change
	}
	return false, rate, 7
}

// The values at the end, the steps and the evaluations.
func stiff(steps int, tolerance, end float64, y three) (three, int, int) {
	inner := mul(0.1, raised(2.0/3.0, tolerance))
	precise := max(10*unit/inner, min(0.03, math.Sqrt(inner)))
	slope, slopes := reactions(&y), reactionSlopes(&y)
	h := beginning(func(x, k []float64) {
		found := reactions((*three)(x))
		copy(k, found[:])
	}, inner, end, y[:], slope[:])
	time, length, evaluations := 0.0, 0.0, 4
	fresh, held, any := true, false, false
	var last [3]three
	var f systems
	for used := 1; used <= steps; used++ {
		require(math.Abs(h) > mul(16*unit, max(math.Abs(time), math.Abs(end-time))))
		left := end - time
		done := math.Abs(left) <= mul(1.01, math.Abs(h))
		if done {
			h = left
		}
		var units, rest, right three
		var stages [3]three
		for i := range units {
			units[i] = unitOf(inner, y[i])
			if any {
				ratio := h / length
				stages[i] = three{curved(&last[i], mul(early, ratio)),
					curved(&last[i], mul(late, ratio)), curved(&last[i], ratio)}
			}
		}
		found, rate, rounds := f.factor(h, &slopes), 1.0, 0
		if found {
			found, rate, rounds = newton(precise, &units, h, &y, &f, &stages)
		}
		evaluations += 3 * rounds
		if !found {
			held = true
			if fresh {
				h = mul(h, 0.5)
			} else {
				slope, slopes, fresh = reactions(&y), reactionSlopes(&y), true
				evaluations += 3
			}
			continue
		}
		for i, s := range stages {
			rest[i] = (mul(forFirst, s[0]) + mul(forSecond, s[1]) - s[2]) / mul(3, h)
			right[i] = rest[i] + slope[i]
		}
		missed := f.small.solve(&[6]float64{right[0], right[1], right[2]})
		error := mean(missed[:3], units[:])
		if error >= 1 && (held || !any) {
			for i := range right {
				right[i] = y[i] + missed[i]
			}
			right = reactions(&right)
			for i := range right {
				right[i] = rest[i] + right[i]
			}
			missed = f.small.solve(&[6]float64{right[0], right[1], right[2]})
			error = mean(missed[:3], units[:])
			evaluations++
		}
		growth := 8.0
		if error > 0 {
			growth = 0.1
			if finite(error) {
				safe := mul(0.9, 15) / (14 + float64(rounds))
				growth = max(0.2, min(8, safe/raised(0.25, error)))
			}
		}
		if !(error < 1) {
			h, held = mul(h, min(growth, 0.9)), true
			continue
		}
		for i := range y {
			y[i] += stages[i][2]
		}
		time += h
		if held {
			growth = min(growth, 1)
		}
		keep := rate <= 0.001 && rounds <= 2
		slope = reactions(&y)
		if keep {
			evaluations++
		} else {
			slopes = reactionSlopes(&y)
			evaluations += 3
		}
		if done {
			return y, used, evaluations
		}
		fresh, held, any = !keep, false, true
		last, length = stages, h
		h = mul(h, growth)
	}
	panic("too many steps")
}

func timed(repeats int, work func(uint64) uint64) {
	start := time.Now()
	check := uint64(0)
	for i := 0; i < repeats; i++ {
		check = work(check)
	}
	fmt.Println(check, time.Since(start).Nanoseconds())
}

func main() {
	if len(os.Args) != 4 {
		panic("expected a workload, a size and a number of repeats")
	}
	n, err := strconv.Atoi(os.Args[2])
	require(err == nil)
	repeats, err := strconv.Atoi(os.Args[3])
	require(err == nil)
	size := float64(n)
	switch os.Args[1] {
	case "spline":
		xs, ys := make([]float64, n), make([]float64, n)
		for i := range xs {
			xs[i] = float64(i) + mul(float64(i*i%7), 0.1)
			ys[i] = float64((31*i + 17*(i%101)) % 1009)
		}
		timed(repeats, func(check uint64) uint64 { return curve(check, xs, ys) })
	case "integral":
		wave := func(x float64) float64 { return sinPi(mul(mul(size, x), x)) }
		timed(repeats, func(check uint64) uint64 {
			value, error, used := integral(1_000_000, 1e-10, wave, 0, 1)
			return mix(mix(mix(check, value), error), float64(used))
		})
	case "bfgs":
		x := make([]float64, n)
		for i := range x {
			x[i] = 1
			if i%2 == 0 {
				x[i] = -1.2
			}
		}
		timed(repeats, func(check uint64) uint64 {
			found, used := bfgs(10000, 1e-8, valley, x)
			return mixAll(mix(mix(check, found.value), float64(used)), found.x)
		})
	case "fit":
		data := make([]sample, n)
		for i := range data {
			t := mul(10, float64(i)) / size
			y := (1 + mul(2, t)) / (1 + mul(0.5, t) + mul(0.1, mul(t, t)))
			data[i] = sample{t, y + mul(float64(i*37%101-50), 0.0002)}
		}
		timed(repeats, func(check uint64) uint64 {
			x, value, used := leastSquares(200, 1e-10, data, row{0.5, 1, 0.2, 0.2})
			return mixAll(mix(mix(check, value), float64(used)), x[:])
		})
	case "adaptive":
		timed(repeats, func(check uint64) uint64 {
			y, used := adaptive(10_000_000, 1e-10, mul(size, turn), start)
			return mixAll(mixAll(mix(check, float64(used)), start[:]), y[:])
		})
	case "rk4":
		timed(repeats, func(check uint64) uint64 {
			x := rk4(1000*n, turn/1000, start)
			return mixAll(check, x[:])
		})
	case "stiff":
		timed(repeats, func(check uint64) uint64 {
			y, steps, used := stiff(100_000, 1e-6, size, three{1, 0, 0})
			check = mix(mix(check, float64(steps)), float64(used))
			return mixAll(mixAll(check, []float64{1, 0, 0}), y[:])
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
