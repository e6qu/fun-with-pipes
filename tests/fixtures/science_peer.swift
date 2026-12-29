// The workloads of science_peer.fwp, with the same algorithms and results.

func mix(_ check: UInt64, _ x: Double) -> UInt64 {
    (check ^ x.bitPattern) &* 0x100000001b3
}

func block(_ key: UInt64, _ stream: UInt64, _ index: UInt64) -> (UInt64, UInt64) {
    var a = UInt32(truncatingIfNeeded: index), b = UInt32(truncatingIfNeeded: index >> 32)
    var c = UInt32(truncatingIfNeeded: stream), d = UInt32(truncatingIfNeeded: stream >> 32)
    var left = UInt32(truncatingIfNeeded: key), right = UInt32(truncatingIfNeeded: key >> 32)
    for _ in 0..<10 {
        let p = 0xD2511F53 &* UInt64(a), q = 0xCD9E8D57 &* UInt64(c)
        a = UInt32(truncatingIfNeeded: q >> 32) ^ b ^ left
        b = UInt32(truncatingIfNeeded: q)
        c = UInt32(truncatingIfNeeded: p >> 32) ^ d ^ right
        d = UInt32(truncatingIfNeeded: p)
        left &+= 0x9E3779B9
        right &+= 0xBB67AE85
    }
    return (UInt64(a) | UInt64(b) << 32, UInt64(c) | UInt64(d) << 32)
}

struct Prng {
    let key: UInt64
    let stream: UInt64 = 0
    var position: UInt64 = 0
    var spare: UInt64 = 0

    init(seed: UInt64) { key = seed }

    mutating func next() -> UInt64 {
        let value: UInt64
        if position & 1 == 1 {
            value = spare
            spare = 0
        } else {
            (value, spare) = block(key, stream, position >> 1)
        }
        position += 1
        return value
    }

    mutating func uniform() -> Double { Double(next() >> 11) * 0x1p-53 }
    mutating func openUniform() -> Double { (Double(next() >> 12) + 0.5) * 0x1p-52 }

    mutating func below(_ n: UInt64) -> UInt64 {
        while true {
            let (high, low) = next().multipliedFullWidth(by: n)
            if low >= n || low >= (0 &- n) % n { return high }
        }
    }
}

/// The natural logarithm of a positive normal number.
func ln(_ x: Double) -> Double {
    let bits = x.bitPattern
    let exponent = (bits + 0x00095f6400000000) >> 52
    let n = Double(exponent) - 1023.0
    let f = Double(bitPattern: bits + 0x3ff0000000000000 - (exponent << 52)) - 1.0
    let s = f / (2.0 + f)
    let z = s * s
    let w = z * z
    let half = 0.5 * f * f
    let even = z * (0.6666666666666735 + w * (0.2857142874366239 + w * (0.1818357216161805 + w * 0.14798198605116586)))
    let odd = w * (0.3999999999940942 + w * (0.22222198432149784 + w * 0.15313837699209373))
    let rest = s * (half + (even + odd)) + n * 1.9082149292705877e-10
    return n * 0.6931471803691238 - (half - rest - f)
}

/// `(c0 + r * (c1 + r * ...))` for the coefficients of Wichura's AS 241.
@inline(__always)
func polynomial(
    _ r: Double, _ c0: Double, _ c1: Double, _ c2: Double, _ c3: Double,
    _ c4: Double, _ c5: Double, _ c6: Double, _ c7: Double
) -> Double {
    let high = c4 + r * (c5 + r * (c6 + r * c7))
    return c0 + r * (c1 + r * (c2 + r * (c3 + r * high)))
}

func normalQuantile(_ p: Double) -> Double {
    let q = p - 0.5
    if abs(q) <= 0.425 {
        let r = 0.180625 - q * q
        return q * polynomial(
            r, 3.3871328727963665, 133.14166789178438, 1971.5909503065513, 13731.69376550946,
            45921.95393154987, 67265.7709270087, 33430.57558358813, 2509.0809287301227) / polynomial(
            r, 1.0, 42.31333070160091, 687.1870074920579, 5394.196021424751,
            21213.794301586597, 39307.89580009271, 28729.085735721943, 5226.495278852854)
    }
    let tail = q < 0.0 ? p : 1.0 - p
    let s = (0.0 - ln(tail)).squareRoot()
    let z: Double
    if s <= 5.0 {
        let r = s - 1.6
        z = polynomial(
            r, 1.4234371107496835, 4.630337846156546, 5.769497221460691, 3.6478483247632045,
            1.2704582524523684, 0.2417807251774506, 0.022723844989269184, 0.0007745450142783414) / polynomial(
            r, 1.0, 2.053191626637759, 1.6763848301838038, 0.6897673349851,
            0.14810397642748008, 0.015198666563616457, 0.0005475938084995345, 1.0507500716444169e-09)
    } else {
        let r = s - 5.0
        z = polynomial(
            r, 6.657904643501103, 5.463784911164114, 1.7848265399172913, 0.29656057182850487,
            0.026532189526576124, 0.0012426609473880784, 2.7115555687434876e-05, 2.0103343992922881e-07) / polynomial(
            r, 1.0, 0.599832206555888, 0.1369298809227358, 0.014875361290850615,
            0.0007868691311456133, 1.8463183175100548e-05, 1.421511758316446e-07, 2.0442631033899397e-15)
    }
    return q < 0.0 ? 0.0 - z : z
}

func uniforms(_ size: Int, _ g: inout Prng) -> [Double] {
    var xs: [Double] = []
    xs.reserveCapacity(size)
    for _ in 0..<size { xs.append(g.uniform()) }
    return xs
}

func fill(_ size: Int, _ repeats: Int) -> UInt64 {
    var check: UInt64 = 0
    for i in 0..<repeats {
        var g = Prng(seed: UInt64(i))
        check = mix(check, uniforms(size, &g)[size - 1])
    }
    return check
}

func normalSum(_ size: Int, _ repeats: Int) -> UInt64 {
    var check: UInt64 = 0
    for i in 0..<repeats {
        var g = Prng(seed: UInt64(i))
        var total = 0.0
        for _ in 0..<size { total += normalQuantile(g.openUniform()) }
        check = mix(check, total)
    }
    return check
}

func shuffle(_ items: inout [Int64], _ repeats: Int) -> UInt64 {
    var g = Prng(seed: 7)
    for _ in 0..<repeats {
        for last in stride(from: items.count - 1, through: 1, by: -1) {
            let pick = Int(g.below(UInt64(last) + 1))
            items.swapAt(pick, last)
        }
    }
    return items.reduce(0) { mix($0, Double($1)) }
}

struct Sum {
    var value = 0.0
    var rest = 0.0

    mutating func add(_ x: Double) {
        let total = value + x
        let moved = total - value
        rest += (value - (total - moved)) + (x - moved)
        value = total
    }
}

/// Without the second pass of `stats` for extreme values, which stops here.
func summarize(_ xs: [Double], _ check: UInt64) -> UInt64 {
    var smallest = Double.infinity
    var largest = -Double.infinity
    for x in xs {
        if x < smallest || x.isNaN { smallest = x }
        if x > largest || x.isNaN { largest = x }
    }
    var all = Sum()
    for x in xs { all.add(x) }
    let count = Double(xs.count)
    let mean = (all.value + all.rest) / count
    var first = 0.0
    var squares = Sum()
    for x in xs {
        let d = x - mean
        first += d
        squares.add(d * d)
    }
    let second = squares.value + squares.rest
    precondition(second > 1e-60 * count && second < 1e60 * count)
    let sd = ((second - first * first / count) / (count - 1.0)).squareRoot()
    return mix(mix(mix(mix(check, mean), sd), smallest), largest)
}

func summary(_ xs: inout [Double], _ repeats: Int) -> UInt64 {
    var check: UInt64 = 0
    for i in 0..<repeats {
        xs[i % xs.count] = Double(i)
        check = summarize(xs, check)
    }
    return check
}

func timed(_ work: () -> UInt64) {
    let clock = ContinuousClock()
    let start = clock.now
    let check = work()
    let (seconds, attoseconds) = (clock.now - start).components
    print(check, seconds * 1_000_000_000 + attoseconds / 1_000_000_000)
}

let arguments = CommandLine.arguments
guard arguments.count == 4, let size = Int(arguments[2]), let repeats = Int(arguments[3]) else {
    fatalError("expected a workload, a size and a number of repeats")
}
switch arguments[1] {
case "fill": timed { fill(size, repeats) }
case "normal": timed { normalSum(size, repeats) }
case "shuffle":
    var items = (0..<size).map { Int64($0) }
    timed { shuffle(&items, repeats) }
case "summary":
    var g = Prng(seed: 11)
    var xs = uniforms(size, &g)
    timed { summary(&xs, repeats) }
default: fatalError("unknown workload")
}
