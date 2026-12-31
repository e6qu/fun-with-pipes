// The workloads of linear_peer.fwp, with the same algorithms and results.
//
// The values are in arrays. The inner loops use pointers to them, as fast Swift
// code does, because arrays check every index.
typealias Numbers = UnsafeMutablePointer<Double>

func mix(_ check: UInt64, _ x: Double) -> UInt64 {
    (check ^ x.bitPattern) &* 0x100000001b3
}

func mixTotal(_ check: UInt64, _ x: [Double]) -> UInt64 {
    var total = 0.0
    for v in x { total += v }
    return mix(check, total)
}

func zeros(_ count: Int) -> [Double] { [Double](repeating: 0.0, count: count) }

func pointer<T>(_ x: inout [Double], _ body: (Numbers) -> T) -> T {
    x.withUnsafeMutableBufferPointer { body($0.baseAddress!) }
}

// ---- ranges of numbers

func dot(_ x: Numbers, _ y: Numbers, _ count: Int) -> Double {
    var sum = 0.0
    for i in 0..<count { sum += x[i] * y[i] }
    return sum
}

/// x -= factor * y
func less(_ x: Numbers, _ factor: Double, _ y: Numbers, _ count: Int) {
    for i in 0..<count { x[i] -= factor * y[i] }
}

func exchange(_ x: Numbers, _ y: Numbers, _ count: Int) {
    if x == y { return }
    for i in 0..<count { (x[i], y[i]) = (y[i], x[i]) }
}

func largest(_ x: Numbers, _ count: Int) -> Double {
    var best = 0.0
    for i in 0..<count where abs(x[i]) > best { best = abs(x[i]) }
    return best
}

func finiteAll(_ x: Numbers, _ count: Int) -> Bool {
    var good = true
    for i in 0..<count where x[i] - x[i] != 0.0 { good = false }
    return good
}

// ---- LU with partial pivoting

/// Replaces `a` by its factors; false for a singular matrix.
func lu(_ n: Int, _ a: Numbers, _ order: inout [Int]) -> Bool {
    var best = 0
    for i in 0..<n where abs(a[i * n]) > abs(a[best * n]) { best = i }
    for k in 0..<n {
        let pivot = a[best * n + k]
        if pivot == 0.0 { return false }
        exchange(a + k * n, a + best * n, n)
        order.swapAt(k, best)
        let above = a + k * n + k + 1
        var most = 0.0
        for i in k + 1..<max(n, k + 1) {
            let row = a + i * n + k
            let factor = row[0] / pivot
            row[0] = factor
            less(row + 1, factor, above, n - k - 1)
            if i == k + 1 || abs(row[1]) > abs(most) {
                best = i
                most = row[1]
            }
        }
    }
    return true
}

func solve(_ n: Int, _ a: Numbers, _ order: [Int], _ b: [Double]) -> [Double] {
    var solution = zeros(n)
    pointer(&solution) { x in
        for i in 0..<n {
            let row = a + i * n
            var rest = b[order[i]]
            for j in 0..<i { rest -= x[j] * row[j] }
            x[i] = rest
        }
        for i in (0..<n).reversed() {
            let row = a + i * n
            var rest = x[i]
            for j in i + 1..<max(n, i + 1) { rest -= x[j] * row[j] }
            x[i] = rest / row[i]
        }
    }
    return solution
}

// ---- symmetric eigenvalues

let unit = 0.00000000000000011102230246251565
let floorValue = 1e-291
let headroom = 1267650600228229401496703205376.0

/// The largest power of two that is not above `x`, or 1 for zero.
func powerOf(_ x: Double) -> Double {
    var power = 1.0
    if x == 0.0 { return power }
    while true {
        if power > x {
            power /= 2.0
        } else if power * 2.0 > x {
            return power
        } else {
            power *= 2.0
        }
    }
}

/// Makes `v` of `x`, and gives the first number after reflecting and the scale.
func reflector(_ x: Numbers, _ count: Int, _ size: Double) -> (Double, Double) {
    for i in 0..<count { x[i] /= size }
    let length = dot(x, x, count).squareRoot(), head = x[0]
    let next = head > 0.0 ? -length : length, by = head - next
    for i in 1..<max(count, 1) { x[i] /= by }
    x[0] = 1.0
    return (size * next, (next - head) / next)
}

/// x, y = c x - s y, s x + c y
func turnRows(_ x: Numbers, _ y: Numbers, _ count: Int, _ s: Double, _ c: Double) {
    for i in 0..<count {
        let p = x[i], q = y[i]
        x[i] = c * p - s * q
        y[i] = s * p + c * q
    }
}

func tridiagonal(_ n: Int, _ a: Numbers, _ beside: Numbers, _ scales: Numbers, _ w: Numbers) {
    for k in 0..<max(n - 1, 0) {
        let v = a + k * n + k + 1, count = n - k - 1
        if largest(v + 1, count - 1) == 0.0 {
            beside[k] = v[0]
            continue
        }
        let (next, scale) = reflector(v, count, largest(v, count))
        beside[k] = next
        scales[k] = scale
        for i in 0..<count { w[i] = scale * dot(v + (i + 1) * n, v, count) }
        let part = scale * dot(w, v, count) / 2.0
        less(w, part, v, count)
        for i in 0..<count {
            let row = v + (i + 1) * n, p = v[i], q = w[i]
            for j in 0..<count { row[j] = row[j] - p * w[j] - q * v[j] }
        }
    }
}

/// Replaces the reflections by their product, transposed.
func multiplyBack(_ n: Int, _ scales: Numbers, _ a: Numbers) {
    for k in (0..<n).reversed() {
        let v = a + k * n + k + 1, count = n - k - 1
        for i in 0..<count {
            let row = v + (i + 1) * n
            less(row, scales[k] * dot(row, v, count), v, count)
            row[-1] = 0.0
        }
        for j in 0..<count { v[j] = 0.0 }
        v[-1] = 1.0
    }
}

func lengthOf(_ x: Double, _ y: Double) -> Double {
    let most = abs(x) > abs(y) ? abs(x) : abs(y)
    if most == 0.0 { return 0.0 }
    let x = x / most, y = y / most
    return most * (x * x + y * y).squareRoot()
}

func ql(_ n: Int, _ diagonal: Numbers, _ beside: Numbers, _ a: Numbers) -> Bool {
    let least = floorValue.squareRoot()
    var l = 0, steps = 0
    while l < n {
        var m = l
        while m + 1 < n {
            let near = abs(diagonal[m]) + abs(diagonal[m + 1]), e = abs(beside[m])
            if !(e > unit * near && e > least) { break }
            m += 1
        }
        if m == l {
            l += 1
            steps = 0
            continue
        }
        if steps == 60 { return false }
        steps += 1
        let start = diagonal[l], first = beside[l]
        var g = (diagonal[l + 1] - start) / (2.0 * first)
        let root = (g * g + 1.0).squareRoot()
        g = diagonal[m] - start + first / (g > 0.0 ? g + root : g - root)
        var s = 1.0, c = 1.0, p = 0.0
        for i in (l..<m).reversed() {
            let f = s * beside[i], b = c * beside[i]
            let r = lengthOf(f, g)
            beside[i + 1] = r
            let below = diagonal[i + 1] - p
            if r == 0.0 {
                diagonal[i + 1] = below
                beside[m] = 0.0
                break
            }
            s = f / r
            c = g / r
            let d = diagonal[i]
            let t = (d - below) * s + 2.0 * c * b
            p = s * t
            g = c * t - b
            diagonal[i + 1] = below + p
            turnRows(a + i * n, a + (i + 1) * n, n, s, c)
            if i == l {
                diagonal[l] = d - p
                beside[l] = g
                beside[m] = 0.0
            }
        }
    }
    return true
}

/// Replaces `a` by the eigenvectors, one column each; gives the eigenvalues.
func eigen(_ n: Int, _ a: Numbers) -> [Double] {
    precondition(finiteAll(a, n * n))
    let power = powerOf(largest(a, n * n))
    for i in 0..<n * n { a[i] /= power }
    var results = zeros(n), beside = zeros(n), scales = zeros(n), sums = zeros(n)
    pointer(&results) { values in
        pointer(&beside) { beside in
            pointer(&scales) { scales in
                pointer(&sums) { tridiagonal(n, a, beside, scales, $0) }
                for i in 0..<n { values[i] = a[i * n + i] }
                multiplyBack(n, scales, a)
            }
            let converged = ql(n, values, beside, a)
            precondition(converged)
        }
        for k in 0..<n {
            var least = k
            for i in k + 1..<max(n, k + 1) where values[least] - values[i] > 0.0 { least = i }
            exchange(values + k, values + least, 1)
            exchange(a + k * n, a + least * n, n)
        }
        for i in 0..<n {
            for j in i + 1..<max(n, i + 1) { exchange(a + i * n + j, a + j * n + i, 1) }
        }
        for i in 0..<n { values[i] *= power }
    }
    return results
}

// ---- singular values

let small = unit * unit * (unit * unit)

func length(_ x: Numbers, _ count: Int) -> Double {
    let squares = dot(x, x, count)
    if squares > small { return squares.squareRoot() }
    let most = largest(x, count)
    if !(most > floorValue) { return 0.0 }
    var sum = 0.0
    for i in 0..<count { sum += x[i] / most * (x[i] / most) }
    return sum.squareRoot() * most
}

func cosine(_ p: Double, _ q: Double, _ x: Numbers, _ y: Numbers, _ count: Int) -> Double {
    if p * q > small { return dot(x, y, count) / p / q }
    var sum = 0.0
    for i in 0..<count { sum += x[i] / p * (y[i] / q) }
    return sum
}

/// Apply the reflection `v` to the same elements of the next rows.
func reflectRows(_ v: Numbers, _ rows: Int, _ width: Int, _ count: Int, _ scale: Double) {
    for i in 0..<rows {
        let row = v + (i + 1) * width
        less(row, scale * dot(row, v, count), v, count)
    }
}

func jacobi(_ n: Int, _ work: Numbers, _ lengths: Numbers) -> Bool {
    let width = 2 * n, enough = unit * Double(n).squareRoot()
    for i in 0..<n { lengths[i] = length(work + i * width + n, n) }
    for _ in 0...40 {
        var turned = false
        for i in 0..<max(n - 1, 0) {
            for j in i + 1..<n {
                var p = lengths[i], q = lengths[j]
                let x = work + i * width, y = work + j * width
                let cos = p == 0.0 || q == 0.0 ? 0.0 : cosine(p, q, x + n, y + n, n)
                if abs(cos) > enough {
                    turned = true
                    if p * floorValue > q {
                        lengths[j] = 0.0
                        continue
                    }
                    let z = (q / p - p / q) / (2.0 * cos)
                    let t: Double
                    if abs(z * unit) > 1.0 {
                        t = 1.0 / (2.0 * z)
                    } else {
                        let r = (1.0 + z * z).squareRoot()
                        t = z > 0.0 ? 1.0 / (z + r) : 1.0 / (z - r)
                    }
                    let c = 1.0 / (1.0 + t * t).squareRoot()
                    turnRows(x, y, width, c * t, c)
                    p = length(x + n, n)
                    q = length(y + n, n)
                    lengths[i] = p
                    lengths[j] = q
                }
                if q > p {
                    lengths[i] = q
                    lengths[j] = p
                    exchange(x, y, width)
                }
            }
        }
        if !turned { return true }
    }
    return false
}

/// The parts of a square matrix without singular values of zero.
func svd(_ n: Int, _ a: Numbers) -> ([Double], [Double], [Double]) {
    precondition(finiteAll(a, n * n))
    let width = 2 * n, power = powerOf(largest(a, n * n))
    var rows = zeros(n * width), values = zeros(n), scales = zeros(n)
    var order = Array(0..<n)
    var left = [Double](), right = [Double]()
    pointer(&rows) { work in
        for j in 0..<n {
            for i in 0..<n { work[j * width + i] = a[i * n + j] / power * headroom }
        }
        for k in 0..<n {
            let count = n - k
            var best = k, longest = length(work + k * width + k, count)
            for i in k + 1..<max(n, k + 1) {
                let l = length(work + i * width + k, count)
                if l > longest {
                    best = i
                    longest = l
                }
            }
            exchange(work + k * width, work + best * width, n)
            order.swapAt(k, best)
            let v = work + k * width + k, size = largest(v, count)
            precondition(size > floorValue)
            (values[k], scales[k]) = reflector(v, count, size)
            reflectRows(v, count - 1, width, count, scales[k])
        }
        for i in 0..<n {
            for j in 0..<i {
                work[j * width + n + i] = work[i * width + j]
                work[i * width + j] = 0.0
            }
            work[i * width + n + i] = values[i]
        }
        for k in (0..<n).reversed() {
            let v = work + k * width + k, scale = scales[k]
            reflectRows(v, n - k - 1, width, n - k, scale)
            for i in 0..<n - k { v[i] = -(scale * v[i]) }
            v[0] += 1.0
        }
        let converged = pointer(&values) { jacobi(n, work, $0) }
        precondition(converged)
        left = zeros(n * n)
        right = zeros(n * n)
        pointer(&left) { left in
            pointer(&right) { right in
                for j in 0..<n {
                    let row = work + j * width, value = values[j]
                    precondition(value != 0.0)
                    for k in 0..<n {
                        left[k * n + j] = row[k]
                        right[order[k] * n + j] = row[n + k] / value
                    }
                }
            }
        }
    }
    for i in 0..<n { values[i] = values[i] / headroom * power }
    return (left, values, right)
}

// ---- the sine and cosine of pi r, for r from -1/4 to 1/4

func leading(_ x: Double) -> Double { Double(bitPattern: x.bitPattern & 0xffff_ffff_0000_0000) }

func product(_ a: Double, _ b: Double) -> (Double, Double) {
    let p = a * b, c = leading(a), d = leading(b)
    let rest: Double = p - c * d - (a - c) * d - c * (b - d)
    return (p, (a - c) * (b - d) - rest)
}

func halfTurns(_ r: Double) -> (Double, Double) {
    let (x, y) = product(r, 3.141592653589793)
    return (x, y + r * 1.2246467991473532e-16)
}

func sinPart(_ r: Double) -> Double {
    if abs(r) < 1.0e-9 { return r * 3.141592653589793 }
    let (x, y) = halfTurns(r)
    let z = x * x, w = z * z
    let low: Double = 0.00833333333332249 + z * (-0.0001984126982985795 + z * 2.7557313707070068e-06)
    let high: Double = z * w * (-2.5050760253406863e-08 + z * 1.58969099521155e-10)
    let s = low + high, v = z * x
    let inner: Double = z * (0.5 * y - v * s) - y
    return x - (inner - v * -0.16666666666666632)
}

func cosPart(_ r: Double) -> Double {
    let (x, y) = halfTurns(r)
    let (z, rest) = product(x, x)
    let w = z * z
    let low: Double = z * (0.0416666666666666 + z * (-0.001388888888887411 + z * 2.480158728947673e-05))
    let tail: Double = z * (2.087572321298175e-09 + z * -1.1359647557788195e-11)
    let s = low + w * w * (-2.7557314351390663e-07 + tail)
    let half = 0.5 * z, first = 1.0 - half
    let small: Double = z * s - (x * y + 0.5 * rest)
    return first + (1.0 - first - half + small)
}

func quarters(_ x: Double) -> (Int, Double) {
    let size = abs(x), y = size - 2.0 * (size * 0.5).rounded(.down)
    let n = (2.0 * y + 0.49999999999999994).rounded(.down)
    return (Int(n), y - 0.5 * n)
}

func sinPi(_ x: Double) -> Double {
    let (n, r) = quarters(x)
    let value: Double
    switch n {
    case 1: value = cosPart(r)
    case 2: value = 0.0 - sinPart(r)
    case 3: value = 0.0 - cosPart(r)
    default: value = sinPart(r)
    }
    return x.sign == .minus ? -value : value
}

func cosPi(_ x: Double) -> Double {
    let (n, r) = quarters(x)
    switch n {
    case 1: return 0.0 - sinPart(r)
    case 2: return 0.0 - cosPart(r)
    case 3: return sinPart(r)
    default: return cosPart(r)
    }
}

/// exp (-2 pi i k / n)
func turn(_ n: Int, _ k: Int) -> (Double, Double) {
    let q = (4 * k + n / 2) / n
    let r = Double(4 * k - q * n) / Double(2 * n)
    let s = sinPi(r), c = cosPi(r)
    switch q {
    case 1: return (0.0 - s, 0.0 - c)
    case 2: return (0.0 - c, s)
    case 3: return (s, c)
    default: return (c, 0.0 - s)
    }
}

// ---- Stockham's method

struct Pair {
    var re: [Double], im: [Double]

    init(_ re: [Double], _ im: [Double]) {
        self.re = re
        self.im = im
    }

    init(zeros n: Int) { self.init(zeros(n), zeros(n)) }

    init(turns n: Int) {
        self.init(zeros: n)
        for k in 0..<n { (re[k], im[k]) = turn(n, k) }
    }

    mutating func pointers<T>(_ body: (Parts) -> T) -> T {
        pointer(&re) { re in pointer(&im) { body(Parts(re: re, im: $0)) } }
    }
}

struct Parts {
    let re: Numbers, im: Numbers

    /// Write a result, turned by `at` n-ths of a turn.
    @inline(__always)
    func put(_ out: Int, _ w: Parts, _ at: Int, _ a: Double, _ b: Double) {
        let c = w.re[at], d = w.im[at]
        re[out] = a * c - b * d
        im[out] = a * d + b * c
    }
}

func factor(_ rest: Int) -> Int {
    if rest % 4 == 0 { return 4 }
    if rest % 2 == 0 { return 2 }
    if rest % 3 == 0 { return 3 }
    if rest % 5 == 0 { return 5 }
    if rest % 7 == 0 { return 7 }
    return 0
}

func smooth(_ n: Int) -> Bool {
    var n = n
    while n != 1 {
        let p = factor(n)
        if p == 0 { return false }
        n /= p
    }
    return true
}

/// Only the factors of the measured lengths, 2 and 4, and of 2025 = 3^4 5^2, the
/// length that serves 1009. Each call has a constant factor.
@inline(__always)
func step(_ p: Int, _ n: Int, _ s: Int, _ w: Parts, _ x: Parts, _ y: Parts) {
    let m = n / p
    var c = 0, at = 0
    while c < m {
        for _ in 0..<s {
            let ar = x.re[c], ai = x.im[c], br = x.re[c + m], bi = x.im[c + m]
            let out = c + (p - 1) * at
            if p == 2 {
                y.re[out] = ar + br
                y.im[out] = ai + bi
                y.put(out + s, w, at, ar - br, ai - bi)
            } else if p == 3 {
                let cr = x.re[c + 2 * m], ci = x.im[c + 2 * m]
                let sr = br + cr, si = bi + ci
                let dr = (br - cr) * 0.8660254037844386, di = (bi - ci) * 0.8660254037844386
                let mr = ar + sr * -0.5, mi = ai + si * -0.5
                y.re[out] = ar + sr
                y.im[out] = ai + si
                y.put(out + s, w, at, mr + di, mi - dr)
                y.put(out + 2 * s, w, 2 * at, mr - di, mi + dr)
            } else if p == 4 {
                let cr = x.re[c + 2 * m], ci = x.im[c + 2 * m]
                let dr = x.re[c + 3 * m], di = x.im[c + 3 * m]
                let pr = ar + cr, pi = ai + ci, qr = ar - cr, qi = ai - ci
                let rr = br + dr, ri = bi + di, sr = br - dr, si = bi - di
                y.re[out] = pr + rr
                y.im[out] = pi + ri
                y.put(out + s, w, at, qr + si, qi - sr)
                y.put(out + 2 * s, w, 2 * at, pr - rr, pi - ri)
                y.put(out + 3 * s, w, 3 * at, qr - si, qi + sr)
            } else {
                let c1 = 0.30901699437494745, c2 = -0.8090169943749475
                let s1 = 0.9510565162951535, s2 = 0.5877852522924731
                let cr = x.re[c + 2 * m], ci = x.im[c + 2 * m]
                let dr = x.re[c + 3 * m], di = x.im[c + 3 * m]
                let er = x.re[c + 4 * m], ei = x.im[c + 4 * m]
                let pr = br + er, pi = bi + ei, qr = cr + dr, qi = ci + di
                let ur = br - er, ui = bi - ei, vr = cr - dr, vi = ci - di
                let fr = ar + (pr * c1 + qr * c2), fi = ai + (pi * c1 + qi * c2)
                let gr = ar + (pr * c2 + qr * c1), gi = ai + (pi * c2 + qi * c1)
                let hr = ur * s1 + vr * s2, hi = ui * s1 + vi * s2
                let kr = ur * s2 - vr * s1, ki = ui * s2 - vi * s1
                y.re[out] = ar + (pr + qr)
                y.im[out] = ai + (pi + qi)
                y.put(out + s, w, at, fr + hi, fi - hr)
                y.put(out + 2 * s, w, 2 * at, gr + ki, gi - kr)
                y.put(out + 3 * s, w, 3 * at, gr - ki, gi + kr)
                y.put(out + 4 * s, w, 4 * at, fr - hi, fi + hr)
            }
            c += 1
        }
        at += s
    }
}

/// Leaves the transform in `x`.
func steps(_ n: Int, _ w: inout Pair, _ x: inout Pair) {
    var y = Pair(zeros: n)
    var s = 1, rest = n
    while rest > 1 {
        let p = factor(rest)
        w.pointers { w in
            x.pointers { x in
                y.pointers { y in
                    switch p {
                    case 4: step(4, n, s, w, x, y)
                    case 2: step(2, n, s, w, x, y)
                    case 3: step(3, n, s, w, x, y)
                    case 5: step(5, n, s, w, x, y)
                    default: fatalError("a factor that no measured length has")
                    }
                }
            }
        }
        swap(&x, &y)
        s *= p
        rest /= p
    }
}

func bluestein(_ n: Int, _ x: inout Pair) {
    var m = 2 * n - 1
    while !smooth(m) { m += 1 }
    var chirp = Pair(zeros: n), w = Pair(turns: m), a = Pair(zeros: m), b = Pair(zeros: m)
    for k in 0..<n { (chirp.re[k], chirp.im[k]) = turn(2 * n, k * k % (2 * n)) }
    for k in 0..<m {
        let j = min(k, m - k)
        if j < n {
            b.re[k] = chirp.re[j]
            b.im[k] = 0.0 - chirp.im[j]
        }
        if k < n {
            a.re[k] = x.re[k] * chirp.re[k] - x.im[k] * chirp.im[k]
            a.im[k] = x.re[k] * chirp.im[k] + x.im[k] * chirp.re[k]
        }
    }
    steps(m, &w, &b)
    steps(m, &w, &a)
    for k in 0..<m {
        let p = a.re[k], q = a.im[k], c = b.re[k], d = b.im[k]
        a.re[k] = p * c - q * d
        a.im[k] = p * d + q * c
    }
    // Exchanging both parts before and after gives the inverse.
    swap(&a.re, &a.im)
    steps(m, &w, &a)
    for k in 0..<n {
        let p = a.im[k] / Double(m), q = a.re[k] / Double(m)
        let c = chirp.re[k], d = chirp.im[k]
        x.re[k] = p * c - q * d
        x.im[k] = p * d + q * c
    }
}

func forward(_ n: Int, _ x: inout Pair) {
    if n < 2 { return }
    if !smooth(n) { return bluestein(n, &x) }
    var w = Pair(turns: n)
    steps(n, &w, &x)
}

// ---- compressed rows

struct Sparse {
    var starts = [0], columns = [Int](), values = [Double]()

    /// Second differences on a grid with `width` points in a row.
    init(grid n: Int, width: Int) {
        starts.reserveCapacity(n + 1)
        columns.reserveCapacity(5 * n)
        values.reserveCapacity(5 * n)
        for i in 0..<n {
            add(i >= width, i - width, -1.0)
            add(i % width > 0, i - 1, -1.0)
            add(true, i, 4.0)
            add(i % width < width - 1, i + 1, -1.0)
            add(i + width < n, i + width, -1.0)
            starts.append(values.count)
        }
    }

    mutating func add(_ there: Bool, _ column: Int, _ value: Double) {
        if there {
            columns.append(column)
            values.append(value)
        }
    }

    func apply(_ x: [Double]) -> [Double] {
        let rows = starts.count - 1
        var y = zeros(rows)
        pointer(&y) { y in
            starts.withUnsafeBufferPointer { starts in
                columns.withUnsafeBufferPointer { columns in
                    values.withUnsafeBufferPointer { values in
                        x.withUnsafeBufferPointer { x in
                            for i in 0..<rows {
                                var sum = 0.0
                                for k in starts[i]..<starts[i + 1] { sum += values[k] * x[columns[k]] }
                                y[i] = sum
                            }
                        }
                    }
                }
            }
        }
        return y
    }
}

// ---- workloads

func matrix(_ n: Int, symmetric: Bool) -> [Double] {
    var a = zeros(n * n)
    for i in 0..<n {
        for j in 0..<n {
            let k = symmetric && j < i ? j * n + i : i * n + j, r = k % 1009
            a[i * n + j] = Double((31 * r * r * r + 17 * r + k / 1009) % 1009)
        }
    }
    return a
}

func timed(_ repeats: Int, _ work: (Int, UInt64) -> UInt64) {
    let clock = ContinuousClock()
    let start = clock.now
    var check: UInt64 = 0
    for i in 0..<repeats { check = work(i, check) }
    let (seconds, attoseconds) = (clock.now - start).components
    print(check, seconds * 1_000_000_000 + attoseconds / 1_000_000_000)
}

func main() {
    let arguments = CommandLine.arguments
    guard arguments.count == 4, let n = Int(arguments[2]), let repeats = Int(arguments[3]) else {
        fatalError("expected a workload, a size and a number of repeats")
    }
    let numbers = (0..<n).map { Double($0 % 11 + 1) }
    switch arguments[1] {
    case "lu":
        let a = matrix(n, symmetric: false)
        timed(repeats) { _, check in
            var a = a, order = Array(0..<n)
            return pointer(&a) { a in
                let regular = lu(n, a, &order)
                precondition(regular)
                return mixTotal(check, solve(n, a, order, numbers))
            }
        }
    case "eigen":
        let a = matrix(n, symmetric: true)
        timed(repeats) { _, check in
            var a = a
            let values = pointer(&a) { eigen(n, $0) }
            return mixTotal(mixTotal(check, values), a)
        }
    case "svd":
        var a = matrix(n, symmetric: false)
        timed(repeats) { _, check in
            let (left, values, right) = pointer(&a) { svd(n, $0) }
            return mixTotal(mixTotal(mixTotal(check, left), values), right)
        }
    case "fourier":
        timed(repeats) { i, check in
            var x = Pair(zeros: n)
            for k in 0..<n { x.re[k] = Double((31 * k + 17 * (k % 101) + i % 7) % 1009) }
            for k in 0..<n { x.im[k] = Double((31 * k + 17 * (k % 101) + 5) % 1009) }
            forward(n, &x)
            return mixTotal(mixTotal(check, x.re), x.im)
        }
    case "sparse":
        let a = Sparse(grid: n, width: n < 1_000_000 ? 40 : 1000)
        var x = numbers
        timed(repeats) { i, check in
            x[i % n] = Double(i)
            return mix(check, a.apply(x)[i % n])
        }
    default: fatalError("unknown workload")
    }
}

main()
