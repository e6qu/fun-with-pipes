// The workloads of numerical_peer.fwp, with the same algorithms and results. The
// derivatives are written by hand, with the roundings of the calculated ones.
//
// Long arrays are read and written through pointers, as fast Swift code does, because
// arrays check every index. States of two bodies and rows of 4 parameters are SIMD
// vectors, and those of 3 substances too.
typealias Numbers = UnsafeMutablePointer<Double>
typealias Four = SIMD4<Double>
typealias Three = SIMD3<Double>

let unit = 0.00000000000000011102230246251565

func numbers(_ count: Int) -> Numbers { rows(count, 0.0) }

func rows<T>(_ count: Int, _ value: T) -> UnsafeMutablePointer<T> {
    let x = UnsafeMutablePointer<T>.allocate(capacity: count)
    x.initialize(repeating: value, count: count)
    return x
}

func mix(_ check: UInt64, _ x: Double) -> UInt64 {
    (check ^ x.bitPattern) &* 0x100000001b3
}

func mixAll<S: Sequence<Double>>(_ check: UInt64, _ x: S) -> UInt64 { x.reduce(check, mix) }

func finite(_ x: Double) -> Bool { x - x == 0.0 }

func values<V: SIMD<Double>>(_ x: V) -> [Double] { x.indices.map { x[$0] } }

func dot(_ x: Numbers, _ y: Numbers, _ count: Int) -> Double {
    var sum = 0.0
    for i in 0..<count { sum += x[i] * y[i] }
    return sum
}

func largest(_ x: Numbers, _ count: Int) -> Double {
    var best = 0.0
    for i in 0..<count where abs(x[i]) > best { best = abs(x[i]) }
    return best
}

func norm(_ x: Numbers, _ count: Int) -> Double {
    let most = largest(x, count)
    var sum = 0.0
    if !(most > 0.0) {
        for i in 0..<count { sum += x[i] }
        return sum
    }
    for i in 0..<count {
        let y = x[i] / most
        sum += y * y
    }
    return most * sum.squareRoot()
}

// ---- the power and logarithm of lib/special.fwp

func powerOfTwo(_ k: Double) -> Double { Double(bitPattern: UInt64(Int64(k) + 1023) << 52) }

func scaled(_ k: Double, _ x: Double) -> Double {
    if k < -1021.0 { return x * powerOfTwo(k + 1000.0) * 9.332636185032189e-302 }
    if k > 1023.0 { return x * 2.0 * powerOfTwo(k - 1.0) }
    return x * powerOfTwo(k)
}

func power(_ x: Double) -> Double {
    if x > 709.782712893384 { return .infinity }
    if x < -745.1332191019411 { return 0.0 }
    if x != x { return x }
    let k = (1.4426950408889634 * x + 0.5).rounded(.down)
    let high = x - k * 0.6931471803691238, low = k * 1.9082149292705877e-10
    let r = high - low, t = r * r
    let c5 = -1.6533902205465252e-06 + t * 4.1381367970572385e-08
    let c3 = -0.0027777777777015593 + t * (6.613756321437934e-05 + t * c5)
    let c = r - t * (0.16666666666666602 + t * c3)
    let value = 1.0 + high
    return scaled(k, value + (1.0 - value + high - (low - r * c / (2.0 - c))))
}

func ln(_ x: Double) -> Double {
    var x = x, k = 0.0
    if x == .infinity { return x }
    if !(x >= 2.2250738585072014e-308) {
        if !(x > 0.0) { return x == 0.0 ? -.infinity : .nan }
        k = -54.0
        x *= 18014398509481984.0
    }
    let bits = x.bitPattern, exponent = (bits + 0x00095f6400000000) >> 52
    let n = Double(exponent) - 1023.0 + k
    let f = Double(bitPattern: bits + 0x3ff0000000000000 - exponent << 52) - 1.0
    let s = f / (2.0 + f), z = s * s, w = z * z, half = 0.5 * f * f
    let odd = 0.2857142874366239 + w * (0.1818357216161805 + w * 0.14798198605116586)
    let even = 0.3999999999940942 + w * (0.22222198432149784 + w * 0.15313837699209373)
    let r = z * (0.6666666666666735 + w * odd) + w * even
    let rest = s * (half + r) + n * 1.9082149292705877e-10
    return n * 0.6931471803691238 - (half - rest - f)
}

func raised(_ p: Double, _ x: Double) -> Double { power(p * ln(x)) }

// ---- the sine of pi x

func leading(_ x: Double) -> Double { Double(bitPattern: x.bitPattern & 0xffffffff00000000) }

func product(_ a: Double, _ b: Double) -> (Double, Double) {
    let p = a * b, c = leading(a), d = leading(b)
    return (p, (a - c) * (b - d) - (p - c * d - (a - c) * d - c * (b - d)))
}

func halfTurns(_ r: Double) -> (Double, Double) {
    let (x, y) = product(r, 3.141592653589793)
    return (x, y + r * 1.2246467991473532e-16)
}

func sinPart(_ r: Double) -> Double {
    if abs(r) < 1.0e-9 { return r * 3.141592653589793 }
    let (x, y) = halfTurns(r), z = x * x, w = z * z
    let first = z * (-0.0001984126982985795 + z * 2.7557313707070068e-06)
    let second = z * w * (-2.5050760253406863e-08 + z * 1.58969099521155e-10)
    let s = 0.00833333333332249 + first + second, v = z * x
    return x - (z * (0.5 * y - v * s) - y - v * -0.16666666666666632)
}

func cosPart(_ r: Double) -> Double {
    let (x, y) = halfTurns(r), (z, rest) = product(x, x), w = z * z
    let low = 0.0416666666666666 + z * (-0.001388888888887411 + z * 2.480158728947673e-05)
    let high = -2.7557314351390663e-07 + z * (2.087572321298175e-09 + z * -1.1359647557788195e-11)
    let s = z * low + w * w * high
    let half = 0.5 * z, first = 1.0 - half
    return first + (1.0 - first - half + (z * s - (x * y + 0.5 * rest)))
}

func sinPi(_ x: Double) -> Double {
    let size = abs(x), y = size - 2.0 * (size * 0.5).rounded(.down)
    let n = (2.0 * y + 0.49999999999999994).rounded(.down), r = y - 0.5 * n
    let value: Double
    if n == 1.0 { value = cosPart(r) }
    else if n == 2.0 { value = 0.0 - sinPart(r) }
    else if n == 3.0 { value = 0.0 - cosPart(r) }
    else { value = sinPart(r) }
    return x.sign == .minus ? -value : value
}

// ---- splines

func rise(_ i: Int, _ xs: Numbers, _ ys: Numbers) -> Double {
    (ys[i + 1] - ys[i]) / (xs[i + 1] - xs[i])
}

/// Slopes of the spline whose first two and last two cubics are one, for at least 4 points.
func spline(_ n: Int, _ xs: Numbers, _ ys: Numbers) -> Numbers {
    for i in 0..<n { precondition(finite(xs[i]) && (i == 0 || xs[i] > xs[i - 1])) }
    let shares = numbers(n), slopes = numbers(n)
    defer { shares.deallocate() }
    var share = 0.0, slope = 0.0
    for i in 0..<n {
        let a, b, c, r: Double
        if i == 0 || i == n - 1 {
            let near = i == 0 ? 0 : n - 2, far = i == 0 ? 1 : n - 3
            let h = xs[near + 1] - xs[near], k = xs[far + 1] - xs[far], sum = h + k
            r = ((h + 2.0 * sum) * k * rise(near, xs, ys) + h * h * rise(far, xs, ys)) / sum
            (a, b, c) = i == 0 ? (0.0, k, sum) : (sum, k, 0.0)
        } else {
            let h = xs[i] - xs[i - 1], k = xs[i + 1] - xs[i]
            (a, b, c) = (k, 2.0 * (h + k), h)
            r = 3.0 * (k * rise(i - 1, xs, ys) + h * rise(i, xs, ys))
        }
        let pivot = b - a * share
        share = c / pivot
        slope = (r - a * slope) / pivot
        shares[i] = share
        slopes[i] = slope
    }
    for i in stride(from: n - 2, through: 0, by: -1) { slopes[i] -= shares[i] * slopes[i + 1] }
    return slopes
}

func splineAt(_ n: Int, _ xs: Numbers, _ ys: Numbers, _ slopes: Numbers, _ x: Double) -> Double {
    precondition(xs[0] <= x && x <= xs[n - 1])
    var i = 0, high = n - 1
    while high - i > 1 {
        let middle = i + (high - i) / 2
        if xs[middle] <= x { i = middle } else { high = middle }
    }
    let h = xs[i + 1] - xs[i], line = (ys[i + 1] - ys[i]) / h
    let left = slopes[i], right = slopes[i + 1], twist = left + right - 2.0 * line
    let fromLeft = x - xs[i], fromRight = x - xs[i + 1]
    let (y, t, m, bend) = fromLeft + fromRight > 0.0
        ? (ys[i + 1], fromRight, right, right - line + twist)
        : (ys[i], fromLeft, left, line - left - twist)
    let s = t / h
    return y + t * (m + s * (bend + s * twist))
}

func curve(_ check: UInt64, _ n: Int, _ xs: Numbers, _ ys: Numbers) -> UInt64 {
    let slopes = spline(n, xs, ys), width = xs[n - 1] / Double(n)
    defer { slopes.deallocate() }
    var sum = 0.0
    for i in 0..<n { sum += splineAt(n, xs, ys, slopes, (Double(i * 7919 % n) + 0.35) * width) }
    return mix(check, sum)
}

// ---- integrals: Gauss and Kronrod's rule with 21 positions

let nodes = [
    0.0, 0.14887433898163122, 0.2943928627014602, 0.4333953941292472, 0.5627571346686047,
    0.6794095682990244, 0.7808177265864169, 0.8650633666889845, 0.9301574913557082,
    0.9739065285171717, 0.9956571630258081,
]
let weights = [
    0.1494455540029169, 0.14773910490133849, 0.14277593857706009, 0.13470921731147334,
    0.12349197626206584, 0.10938715880229764, 0.0931254545836976, 0.07503967481091996,
    0.054755896574351995, 0.032558162307964725, 0.011694638867371874,
]
let gaussWeights = [
    0.0, 0.29552422471475287, 0.0, 0.26926671930999635, 0.0, 0.21908636251598204, 0.0,
    0.1494513491505806, 0.0, 0.06667134430868814, 0.0,
]

struct Part { var low, high, value, error: Double }

/// `values` has space for 22 numbers.
func rule(_ f: (Double) -> Double, _ low: Double, _ high: Double, _ values: Numbers) -> (Part, Double) {
    let half = high * 0.5 - low * 0.5, middle = low * 0.5 + high * 0.5
    let center = f(middle)
    var kronrod = center * weights[0], gauss = 0.0, whole = abs(kronrod)
    for i in 1...10 {
        let away = half * nodes[i], left = f(middle - away), right = f(middle + away)
        kronrod += weights[i] * (left + right)
        gauss += gaussWeights[i] * (left + right)
        whole += weights[i] * (abs(left) + abs(right))
        values[2 * i] = left
        values[2 * i + 1] = right
    }
    let mean = kronrod * 0.5
    var spread = weights[0] * abs(center - mean)
    for i in 1...10 {
        spread += weights[i] * (abs(values[2 * i] - mean) + abs(values[2 * i + 1] - mean))
    }
    let size = abs(half), least = 10.0 * unit * whole * size, apart = abs(kronrod - gauss)
    let share = 200.0 * apart / spread
    let error = spread > 0.0 && share < 1.0 ? spread * share * share.squareRoot() : apart
    return (Part(low: low, high: high, value: kronrod * half, error: max(least, error * size)), least)
}

/// The value, its error and the evaluations. The intervals are a heap with the largest
/// error first.
func integral(_ evaluations: Int, _ tolerance: Double, _ f: (Double) -> Double,
              _ a: Double, _ b: Double) -> (Double, Double, Int) {
    let space = numbers(22)
    defer { space.deallocate() }
    var (first, least) = rule(f, a, b, space)
    var heap = [first], used = 21, error = first.error
    while true {
        precondition(finite(error))
        let exact = error <= tolerance ? heap.reduce(0.0) { $0 + $1.error } : error
        if exact <= tolerance { return (heap.reduce(0.0) { $0 + $1.value }, exact, used) }
        first = heap[0]
        let middle = first.low * 0.5 + first.high * 0.5
        precondition(!(error <= 2.0 * least || middle == first.low || middle == first.high))
        precondition(used + 42 <= evaluations)
        let (left, leftLeast) = rule(f, first.low, middle, space)
        let (right, rightLeast) = rule(f, middle, first.high, space)
        used += 42
        error = exact - first.error + (left.error + right.error)
        least = max(least, leftLeast + rightLeast)
        var i = 0
        while 2 * i + 1 < heap.count {
            var next = 2 * i + 1
            if next + 1 < heap.count && heap[next + 1].error > heap[next].error { next += 1 }
            if !(heap[next].error > left.error) { break }
            heap[i] = heap[next]
            i = next
        }
        heap[i] = left
        i = heap.count
        heap.append(right)
        while i > 0 && right.error > heap[(i - 1) / 2].error {
            heap[i] = heap[(i - 1) / 2]
            i = (i - 1) / 2
        }
        heap[i] = right
    }
}

// ---- BFGS

struct Point {
    var x, gradient: Numbers
    var value = 0.0

    init(_ n: Int) { (x, gradient) = (numbers(n), numbers(n)) }

    func discard() {
        x.deallocate()
        gradient.deallocate()
    }
}

/// Rosenbrock's valley, with its gradient.
func valley(_ n: Int, _ p: inout Point) {
    let x = p.x, g = p.gradient
    var sum = 0.0
    for i in 0..<n - 1 {
        let along = x[i + 1] - x[i] * x[i], across = 1.0 - x[i]
        sum += 100.0 * along * along + across * across
    }
    for i in 0..<n { g[i] = 0.0 }
    for i in stride(from: n - 2, through: 0, by: -1) {
        let along = x[i + 1] - x[i] * x[i], across = 1.0 - x[i]
        let steep = 100.0 * along + 100.0 * along
        g[i] = g[i] - (across + across) - steep * x[i] - steep * x[i]
        g[i + 1] += steep
    }
    p.value = sum
}

/// A lower point from `start` in the direction `d`, in `found`.
func search(_ n: Int, _ f: (Int, inout Point) -> Void, _ start: Point, _ d: Numbers, _ slope: Double,
            _ first: Double, _ evaluations: Int, _ used: inout Int, _ found: inout Point,
            _ trial: inout Point) -> Bool {
    let origin = start.value, noise = 10.0 * unit * abs(origin)
    var step = first, low = 0.0, atLow = origin, slopeLow = slope
    var high = 0.0, atHigh = 0.0, slopeHigh = 0.0, closed = false, any = false
    while used < evaluations {
        for i in 0..<n { trial.x[i] = start.x[i] + step * d[i] }
        f(n, &trial)
        used += 1
        let value = trial.value, rise = dot(d, trial.gradient, n)
        let usable = finite(value) && finite(rise)
        let level = usable && abs(value - origin) <= noise
        let lower = usable
            && (value <= origin + 0.0001 * step * slope || (level && rise <= -0.9998 * slope))
        let enough = lower && abs(rise) <= 0.9 * abs(slope)
        if enough || (lower && (!any || value < found.value)) {
            swap(&found, &trial)
            any = true
        }
        if enough { return true }
        if !lower || (value >= atLow && low > 0.0 && !level) {
            closed = true
            (high, atHigh, slopeHigh) = usable ? (step, value, rise) : (step, .infinity, 0.0)
        } else {
            if closed ? rise * (high - low) >= 0.0 : rise >= 0.0 {
                closed = true
                (high, atHigh, slopeHigh) = (low, atLow, slopeLow)
            }
            (low, atLow, slopeLow) = (step, value, rise)
        }
        if !closed {
            step *= 4.0
            continue
        }
        let width = high - low
        if abs(width) <= 4.0 * unit * max(abs(high), abs(low)) { return any }
        let s = slopeLow + slopeHigh - 3.0 * (atHigh - atLow) / width
        var root = max(0.0, s * s - slopeLow * slopeHigh).squareRoot()
        if !(width > 0.0) { root = 0.0 - root }
        let t = high - width * (slopeHigh + root - s) / (slopeHigh - slopeLow + 2.0 * root)
        let one = low + 0.1 * width, other = high - 0.1 * width
        step = t >= min(one, other) && t <= max(one, other) ? t : low + 0.5 * width
    }
    return any
}

/// y = h x
func apply(_ n: Int, _ h: Numbers, _ x: Numbers, _ y: Numbers) {
    for i in 0..<n { y[i] = dot(x, h + i * n, n) }
}

func descent(_ check: UInt64, _ n: Int, _ start: [Double]) -> UInt64 {
    let evaluations = 10000, tolerance = 1e-8
    var now = Point(n), next = Point(n), trial = Point(n)
    let h = numbers(n * n), d = numbers(n), s = numbers(n), y = numbers(n), z = numbers(n)
    defer {
        for p in [now, next, trial] { p.discard() }
        for x in [h, d, s, y, z] { x.deallocate() }
    }
    var used = 1, known = false
    for i in 0..<n { now.x[i] = start[i] }
    valley(n, &now)
    while true {
        var good = finite(now.value)
        for i in 0..<n where !finite(now.gradient[i]) { good = false }
        precondition(good)
        let steepest = largest(now.gradient, n)
        if steepest <= tolerance { break }
        precondition(used < evaluations)
        var first = 1.0
        if known {
            apply(n, h, now.gradient, d)
            for i in 0..<n { d[i] = 0.0 - d[i] }
        } else {
            for i in 0..<n { d[i] = 0.0 - now.gradient[i] }
            first = min(1.0, 1.0 / steepest)
        }
        let slope = dot(now.gradient, d, n)
        if !(slope < 0.0 && search(n, valley, now, d, slope, first, evaluations, &used, &next, &trial)) {
            precondition(used < evaluations && known)
            known = false
            continue
        }
        for i in 0..<n {
            s[i] = next.x[i] - now.x[i]
            y[i] = next.gradient[i] - now.gradient[i]
        }
        let product = dot(s, y, n)
        if product > 0.0 {
            if !known {
                let scale = product / dot(y, y, n)
                for i in 0..<n * n { h[i] = 0.0 }
                for i in 0..<n { h[i * n + i] = scale }
                known = true
            }
            apply(n, h, y, z)
            let c = (1.0 + dot(y, z, n) / product) / product
            for i in 0..<n {
                let row = h + i * n, si = s[i], zi = z[i]
                for j in 0..<n { row[j] += c * si * s[j] - (zi * s[j] + si * z[j]) / product }
            }
        }
        swap(&now, &next)
    }
    let result = mix(mix(check, now.value), Double(used))
    return mixAll(result, UnsafeBufferPointer(start: now.x, count: n))
}

// ---- Levenberg and Marquardt's method, for 4 parameters

typealias Rows = UnsafeMutablePointer<Four>

/// The differences from every sample, and their derivatives.
func differences(_ data: [(t: Double, y: Double)], _ p: Four, _ values: Numbers, _ slopes: Rows) {
    for (i, sample) in data.enumerated() {
        let t = sample.t, square = t * t
        let above = p[0] + p[1] * t, below = 1.0 + p[2] * t + p[3] * square, whole = below * below
        values[i] = above / below - sample.y
        slopes[i] = Four(below, t * below, 0.0 - above * t, 0.0 - above * square) / whole
    }
}

/// The step with the smallest sum of squares, by Householder reflections.
func damped(_ m: Int, _ damping: Double, _ sizes: Four, _ slopes: Rows, _ values: Numbers,
            _ a: Rows, _ b: Numbers, _ v: Numbers) -> Four {
    let count = m + 4, root = damping.squareRoot()
    var scales = Four(repeating: 0.0)
    for i in 0..<m {
        a[i] = slopes[i] / sizes
        b[i] = 0.0 - values[i]
    }
    for i in 0..<4 {
        a[m + i] = Four(repeating: 0.0)
        a[m + i][i] = root
        b[m + i] = 0.0
    }
    for k in 0..<4 {
        for i in k..<count { v[i] = a[i][k] }
        let size = largest(v + k, count - k)
        if size == 0.0 { continue }
        for i in k..<count { v[i] /= size }
        let length = dot(v + k, v + k, count - k).squareRoot(), head = v[k]
        let next = head > 0.0 ? -length : length, by = head - next, scale = (next - head) / next
        for i in k + 1..<count {
            v[i] /= by
            a[i][k] = v[i]
        }
        a[k][k] = size * next
        var sums = a[k]
        for i in k + 1..<count {
            for j in k + 1..<4 { sums[j] += v[i] * a[i][j] }
        }
        for j in k + 1..<4 { a[k][j] -= scale * sums[j] }
        for i in k + 1..<count {
            let factor = scale * v[i]
            for j in k + 1..<4 { a[i][j] -= factor * sums[j] }
        }
        scales[k] = scale
    }
    for k in 0..<4 {
        precondition(a[k][k] != 0.0)
        var sum = b[k]
        for i in k + 1..<count { sum += a[i][k] * b[i] }
        let step = scales[k] * sum
        b[k] -= step
        for i in k + 1..<count { b[i] -= step * a[i][k] }
    }
    var p = Four(repeating: 0.0)
    for i in stride(from: 3, through: 0, by: -1) {
        var rest = b[i]
        for j in i + 1..<4 { rest -= b[j] * a[i][j] }
        b[i] = rest / a[i][i]
        p[i] = b[i] / sizes[i]
    }
    return p
}

func fit(_ check: UInt64, _ data: [(t: Double, y: Double)]) -> UInt64 {
    let evaluations = 200, tolerance = 1e-10, m = data.count, zero = Four(repeating: 0.0)
    var x = Four(0.5, 1.0, 0.2, 0.2), most = zero, sizes = zero
    var values_ = numbers(m), nextValues = numbers(m), slopes = rows(m, zero), nextSlopes = rows(m, zero)
    let a = rows(m + 4, zero), b = numbers(m + 4), v = numbers(m + 4)
    defer {
        for p in [values_, nextValues, b, v] { p.deallocate() }
        for p in [slopes, nextSlopes, a] { p.deallocate() }
    }
    differences(data, x, values_, slopes)
    var size = norm(values_, m), damping = 1e-12, growth = 2.0, used = 1
    while true {
        for j in 0..<4 {
            for i in 0..<m { v[i] = slopes[i][j] }
            most[j] = max(most[j], norm(v, m))
            sizes[j] = most[j] > 0.0 ? most[j] : 1.0
        }
        precondition(finite(size))
        let p = damped(m, damping, sizes, slopes, values_, a, b, v), next = x + p
        var small = damping <= 0.01
        for j in 0..<4 where !(abs(p[j]) <= tolerance * abs(x[j])) { small = false }
        if small {
            x = next
            break
        }
        precondition(next != x && !(damping > 1e30))
        precondition(used < evaluations)
        differences(data, next, nextValues, nextSlopes)
        used += 1
        let nextSize = norm(nextValues, m)
        for i in 0..<m {
            let by = slopes[i] * p
            v[i] = by[0] + by[1] + by[2] + by[3] + values_[i]
        }
        let expected = norm(v, m)
        let promised = (size - expected) * (size + expected)
        let gained = (size - nextSize) * (size + nextSize), good = finite(nextSize)
        let level = good && abs(gained) <= 1e-14 * size * size && promised <= 1e-13 * size * size
        let lower = good && gained >= 0.0 && (promised <= 0.0 || gained > 0.0001 * promised)
        if lower {
            let share = promised > 0.0 ? 2.0 * gained / promised - 1.0 : 1.0
            damping = max(1e-20, damping * max(1.0 / 3.0, 1.0 - share * share * share))
        } else if level {
            damping = max(1e-20, damping / 3.0)
        } else {
            damping *= growth
            growth *= 2.0
            continue
        }
        (growth, x, size) = (2.0, next, nextSize)
        swap(&values_, &nextValues)
        swap(&slopes, &nextSlopes)
    }
    return mixAll(mix(mix(check, size), Double(used)), values(x))
}

// ---- two bodies by Dormand and Prince's method, and by Runge and Kutta's

let turn = 6.283185307179586
let start = Four(0.5, 0.0, 0.0, 1.7320508075688772)

func orbit(_ x: Four) -> Four {
    let square = x[0] * x[0] + x[1] * x[1], cube = square * square.squareRoot()
    return Four(x[2], x[3], 0.0 - x[0] / cube, 0.0 - x[1] / cube)
}

let shares: [Double] = [
    0.2,
    3.0 / 40.0, 9.0 / 40.0,
    44.0 / 45.0, -56.0 / 15.0, 32.0 / 9.0,
    19372.0 / 6561.0, -25360.0 / 2187.0, 64448.0 / 6561.0, -212.0 / 729.0,
    9017.0 / 3168.0, -355.0 / 33.0, 46732.0 / 5247.0, 49.0 / 176.0, -5103.0 / 18656.0,
    35.0 / 384.0, 0.0, 500.0 / 1113.0, 125.0 / 192.0, -2187.0 / 6784.0, 11.0 / 84.0,
]
let errors: [Double] = [
    71.0 / 57600.0, 0.0, -71.0 / 16695.0, 71.0 / 1920.0, -17253.0 / 339200.0, 22.0 / 525.0, -0.025,
]

/// The square root of the mean square.
func mean<V: SIMD<Double>>(_ x: V) -> Double {
    var sum = 0.0
    for i in x.indices { sum += x[i] * x[i] }
    return (sum / Double(x.scalarCount)).squareRoot()
}

func sizes<V: SIMD<Double>>(_ x: V) -> V {
    var x = x
    for i in x.indices { x[i] = abs(x[i]) }
    return x
}

func units<V: SIMD<Double>>(_ tolerance: Double, _ sizes: V) -> V {
    var x = sizes
    for i in x.indices { x[i] = tolerance * max(1.0, x[i]) }
    return x
}

/// The first length to try, for times that rise.
func beginning<V: SIMD<Double>>(_ f: (V) -> V, _ tolerance: Double, _ span: Double, _ y: V, _ slope: V) -> Double {
    let unit = units(tolerance, sizes(y)), place = mean(y / unit), speed = mean(slope / unit)
    let small = min(place < 1e-5 || speed < 1e-5 ? 1e-6 : 0.01 * place / speed, abs(span))
    let most = max(speed, mean((f(y + small * slope) - slope) / unit) / small)
    let first = most <= 1e-15 ? max(1e-6, small * 0.001) : raised(0.2, 0.01 / most)
    let long = min(min(100.0 * small, first), abs(span))
    return finite(long) && long > 0.0 ? long : small
}

/// The values at the end and the evaluations.
func adaptive(_ steps: Int, _ tolerance: Double, _ end: Double, _ start: Four) -> (Four, Int) {
    let k = rows(7, Four(repeating: 0.0))
    defer { k.deallocate() }
    var y = start, time = 0.0, before = 1e-4, held = false
    k[0] = orbit(y)
    var h = beginning(orbit, tolerance, end, y, k[0])
    for used in 1...steps {
        let left = end - time, last = abs(left) <= 1.01 * abs(h)
        if last { h = left }
        var next = y, at = 0
        for s in 1...6 {
            var sum = Four(repeating: 0.0)
            for j in 0..<s {
                sum += shares[at] * k[j]
                at += 1
            }
            next = y + h * sum
            k[s] = orbit(next)
        }
        var sum = Four(repeating: 0.0)
        for j in 0..<7 { sum += errors[j] * k[j] }
        let error = mean(h * sum / units(tolerance, pointwiseMax(sizes(y), sizes(next))))
        let shrink = raised(0.17, error) / 0.9
        if error <= 1.0 {
            if last { return (next, 2 + 6 * used) }
            time += h
            y = next
            let growth = error > 0.0 ? raised(0.04, before) / shrink : 10.0
            h *= max(0.2, min(growth, held ? 1.0 : 10.0))
            k[0] = k[6]
            (before, held) = (max(error, 1e-4), false)
        } else {
            h *= finite(error) ? max(0.2, 1.0 / shrink) : 0.1
            precondition(abs(h) > 16.0 * unit * max(abs(time), abs(left)))
            held = true
        }
    }
    fatalError("too many steps")
}

func rk4(_ steps: Int, _ h: Double, _ start: Four) -> Four {
    let half = h / 2.0, sixth = h / 6.0
    var x = start
    for _ in 0..<steps {
        let first = orbit(x), second = orbit(x + half * first)
        let third = orbit(x + half * second), last = orbit(x + h * third)
        x += sixth * (first + 2.0 * second + 2.0 * third + last)
        precondition(finite(x[0]) && finite(x[1]) && finite(x[2]) && finite(x[3]))
    }
    return x
}

// ---- Robertson's reactions by the Radau IIA method of order 5

let root6 = 2.449489742783178
let early = (4.0 - root6) / 10.0, late = (4.0 + root6) / 10.0
let single = 3.6378342527444957, even = 2.6810828736277521, odd = 3.0504301992474105

/// The three stages of every substance, or their parts, are vectors too.
typealias Stages = (Three, Three, Three)

func toStages(_ x: Stages) -> Stages {
    let (a, b, c) = x
    return (
        0.091232394870892942792 * a - 0.14125529502095420843 * b - 0.030029194105147424492 * c,
        0.24171793270710701896 * a + 0.20412935229379993199 * b + 0.38294211275726193779 * c,
        0.96604818261509293619 * a + b
    )
}

func toParts(_ x: Stages) -> Stages {
    let (a, b, c) = x
    return (
        4.3255798900631553510 * a + 0.33919925181580986954 * b + 0.54177053993587487119 * c,
        -4.1787185915519047273 * a - 0.32768282076106238708 * b + 0.47662355450055045196 * c,
        -0.50287263494578687595 * a + 2.5719269498556054292 * b - 0.59603920482822492497 * c
    )
}

func reactions(_ x: Three) -> Three {
    let slow = 0.04 * x[0], fast = 1e4 * x[1] * x[2], square = 3e7 * x[1] * x[1]
    return Three(fast - slow, slow - fast - square, square)
}

func reactionSlopes(_ x: Three) -> [Double] {
    let byB = 1e4 * x[2], byC = 1e4 * x[1], square = 3e7 * x[1] + 3e7 * x[1]
    return [0.0 - 0.04, byB, byC, 0.04, 0.0 - byB - square, 0.0 - byC, 0.0, square, 0.0]
}

/// Space for the factors of an n by n matrix.
struct Factors {
    let n: Int, a: Numbers, order: UnsafeMutablePointer<Int>, x: Numbers

    init(_ n: Int) { (self.n, a, order, x) = (n, numbers(n * n), rows(n, 0), numbers(n)) }

    func discard() {
        a.deallocate()
        order.deallocate()
        x.deallocate()
    }

    /// False for a singular matrix.
    func lu() -> Bool {
        var best = 0
        for i in 0..<n {
            order[i] = i
            if abs(a[i * n]) > abs(a[best * n]) { best = i }
        }
        for k in 0..<n {
            let pivot = a[best * n + k]
            if pivot == 0.0 { return false }
            if best != k {
                for j in 0..<n { (a[k * n + j], a[best * n + j]) = (a[best * n + j], a[k * n + j]) }
                (order[k], order[best]) = (order[best], order[k])
            }
            var most = 0.0
            for i in k + 1..<max(n, k + 1) {
                let factor = a[i * n + k] / pivot
                a[i * n + k] = factor
                for j in k + 1..<n { a[i * n + j] -= factor * a[k * n + j] }
                if i == k + 1 || abs(a[i * n + k + 1]) > abs(most) { (best, most) = (i, a[i * n + k + 1]) }
            }
        }
        return true
    }

    /// Replaces `b` by the solution.
    func solve(_ b: Numbers) {
        for i in 0..<n {
            var rest = b[order[i]]
            for j in 0..<i { rest -= x[j] * a[i * n + j] }
            x[i] = rest
        }
        for i in stride(from: n - 1, through: 0, by: -1) {
            for j in i + 1..<max(n, i + 1) { x[i] -= x[j] * a[i * n + j] }
            x[i] /= a[i * n + i]
        }
        for i in 0..<n { b[i] = x[i] }
    }
}

struct Systems {
    let small = Factors(3), large = Factors(6), b = numbers(9)

    func discard() {
        small.discard()
        large.discard()
        b.deallocate()
    }

    func factor(_ h: Double, _ slopes: [Double]) -> Bool {
        for i in 0..<36 { large.a[i] = 0.0 }
        for i in 0..<3 {
            for j in 0..<3 {
                let slope = slopes[3 * i + j], own = i == j
                small.a[3 * i + j] = own ? single / h - slope : 0.0 - slope
                let value = own ? even / h - slope : 0.0 - slope
                large.a[6 * i + j] = value
                large.a[6 * (3 + i) + 3 + j] = value
            }
            large.a[6 * i + 3 + i] = 0.0 - odd / h
            large.a[6 * (3 + i) + i] = odd / h
        }
        return small.lu() && large.lu()
    }

    func solveSmall(_ x: Three) -> Three {
        for i in 0..<3 { b[i] = x[i] }
        small.solve(b)
        return Three(b[0], b[1], b[2])
    }

    func solveLarge(_ x: Three, _ y: Three) -> (Three, Three) {
        for i in 0..<3 { (b[i], b[3 + i]) = (x[i], y[i]) }
        large.solve(b)
        return (Three(b[0], b[1], b[2]), Three(b[3], b[4], b[5]))
    }
}

func curved(_ x: Stages, _ s: Double) -> Three {
    let (a, b, c) = x
    let last = (b - c) / (late - 1.0), between = (a - b) / (early - late)
    let bend = (between - last) / (early - 1.0), twist = bend - (between - a / early) / late
    return s * (last + (s - (late - 1.0)) * (bend + (s - (early - 1.0)) * twist))
}

/// Newton's method for the stages: whether and how fast it converged, and the rounds.
func newton(_ precise: Double, _ unit: Three, _ h: Double, _ y: Three, _ f: Systems,
            _ stages: inout Stages) -> (Bool, Double, Int) {
    var parts = toParts(stages), before = 0.0, rate = 0.0
    for k in 1...7 {
        let w = toParts((reactions(y + stages.0), reactions(y + stages.1), reactions(y + stages.2)))
        let one = f.solveSmall(w.0 - single * parts.0 / h)
        let two = f.solveLarge(w.1 - (even * parts.1 - odd * parts.2) / h,
                               w.2 - (even * parts.2 + odd * parts.1) / h)
        var sum = 0.0
        for x in [one / unit, two.0 / unit, two.1 / unit] {
            for i in 0..<3 { sum += x[i] * x[i] }
        }
        let change = (sum / 9.0).squareRoot()
        rate = k == 1 ? 0.0 : k == 2 ? change / before : (rate * (change / before)).squareRoot()
        let left = k == 1 ? change : rate / (1.0 - rate) * change
        let settled = change <= 0.01 * precise || (k > 1 && rate < 0.99 && left <= precise)
        if !finite(change) || (k > 1 && !settled
            && (rate >= 0.99 || left * raised(Double(7 - k), rate) > precise)) {
            return (false, rate, k)
        }
        parts = (parts.0 + one, parts.1 + two.0, parts.2 + two.1)
        stages = toStages(parts)
        if settled { return (true, rate, k) }
        before = change
    }
    return (false, rate, 7)
}

/// The values at the end, the steps and the evaluations.
func stiff(_ steps: Int, _ tolerance: Double, _ end: Double, _ start: Three) -> (Three, Int, Int) {
    let inner = 0.1 * raised(2.0 / 3.0, tolerance), zero = Three(repeating: 0.0)
    let precise = max(10.0 * unit / inner, min(0.03, inner.squareRoot()))
    let factors = Systems()
    defer { factors.discard() }
    var time = 0.0, y = start, slope = reactions(start), slopes = reactionSlopes(start)
    var last: (Double, Stages)? = nil, fresh = true, held = false, evaluations = 4
    var h = beginning(reactions, inner, end, y, slope)
    for used in 1...steps {
        precondition(abs(h) > 16.0 * unit * max(abs(time), abs(end - time)))
        let left = end - time, done = abs(left) <= 1.01 * abs(h)
        if done { h = left }
        let unit = units(inner, sizes(y))
        var stages = (zero, zero, zero)
        if let (length, old) = last {
            let ratio = h / length
            stages = (curved(old, early * ratio), curved(old, late * ratio), curved(old, ratio))
        }
        var found = factors.factor(h, slopes), rate = 1.0, rounds = 0
        if found { (found, rate, rounds) = newton(precise, unit, h, y, factors, &stages) }
        evaluations += 3 * rounds
        if !found {
            held = true
            if fresh {
                h *= 0.5
            } else {
                (slope, slopes, fresh) = (reactions(y), reactionSlopes(y), true)
                evaluations += 3
            }
            continue
        }
        let first = (-7.0 * root6 - 13.0) * stages.0, second = (7.0 * root6 - 13.0) * stages.1
        let rest = (first + second - stages.2) / (3.0 * h)
        var missed = factors.solveSmall(rest + slope), error = mean(missed / unit)
        if error >= 1.0 && (held || last == nil) {
            missed = factors.solveSmall(rest + reactions(y + missed))
            error = mean(missed / unit)
            evaluations += 1
        }
        let safe = 0.9 * 15.0 / (14.0 + Double(rounds))
        var growth = 8.0
        if error > 0.0 { growth = finite(error) ? max(0.2, min(8.0, safe / raised(0.25, error))) : 0.1 }
        if !(error < 1.0) {
            h *= min(growth, 0.9)
            held = true
            continue
        }
        y += stages.2
        time += h
        if held { growth = min(growth, 1.0) }
        let keep = rate <= 0.001 && rounds <= 2
        slope = reactions(y)
        if !keep { slopes = reactionSlopes(y) }
        evaluations += keep ? 1 : 3
        if done { return (y, used, evaluations) }
        last = (h, stages)
        h *= growth
        (fresh, held) = (!keep, false)
    }
    fatalError("too many steps")
}

func timed(_ repeats: Int, _ work: (UInt64) -> UInt64) {
    let clock = ContinuousClock(), start = clock.now
    var check: UInt64 = 0
    for _ in 0..<repeats { check = work(check) }
    let (seconds, attoseconds) = (clock.now - start).components
    print(check, seconds * 1_000_000_000 + attoseconds / 1_000_000_000)
}

func main() {
    let arguments = CommandLine.arguments
    guard arguments.count == 4, let n = Int(arguments[2]), let repeats = Int(arguments[3]) else {
        fatalError("expected a workload, a size and a number of repeats")
    }
    let size = Double(n)
    switch arguments[1] {
    case "spline":
        let xs = numbers(n), ys = numbers(n)
        for i in 0..<n {
            xs[i] = Double(i) + Double(i * i % 7) * 0.1
            ys[i] = Double((31 * i + 17 * (i % 101)) % 1009)
        }
        timed(repeats) { curve($0, n, xs, ys) }
    case "integral":
        timed(repeats) { check in
            let (value, error, used) = integral(1_000_000, 1e-10, { sinPi(size * $0 * $0) }, 0.0, 1.0)
            return mix(mix(mix(check, value), error), Double(used))
        }
    case "bfgs":
        let start = (0..<n).map { $0 % 2 == 0 ? -1.2 : 1.0 }
        timed(repeats) { descent($0, n, start) }
    case "fit":
        let data = (0..<n).map { i -> (t: Double, y: Double) in
            let t = 10.0 * Double(i) / size
            let y = (1.0 + 2.0 * t) / (1.0 + 0.5 * t + 0.1 * (t * t))
            return (t, y + Double(i * 37 % 101 - 50) * 0.0002)
        }
        timed(repeats) { fit($0, data) }
    case "adaptive":
        timed(repeats) { check in
            let (y, used) = adaptive(10_000_000, 1e-10, size * turn, start)
            return mixAll(mixAll(mix(check, Double(used)), values(start)), values(y))
        }
    case "rk4":
        timed(repeats) { mixAll($0, values(rk4(1000 * n, turn / 1000.0, start))) }
    case "stiff":
        let start = Three(1.0, 0.0, 0.0)
        timed(repeats) { check in
            let (y, steps, used) = stiff(100_000, 1e-6, size, start)
            return mixAll(mix(mix(check, Double(steps)), Double(used)), values(start) + values(y))
        }
    default: fatalError("unknown workload")
    }
}

main()
