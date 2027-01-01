// The workloads of hash_map_peer.fwp, with the same results.
func mix(_ check: UInt64, _ x: UInt64) -> UInt64 { (check ^ x) &* 0x100000001b3 }

func keysOf(_ count: UInt64, _ different: UInt64) -> [UInt64] {
    (0..<count).map { ($0 * 7919 + 13) % different * 1000003 }
}

func counted<K: Hashable>(_ keys: [K]) -> [K: UInt64] {
    var found: [K: UInt64] = [:]
    for key in keys { found[key, default: 0] += 1 }
    return found
}

func timed(_ repeats: UInt64, _ first: UInt64, _ step: () -> Int) {
    let clock = ContinuousClock()
    let start = clock.now
    var check = first
    for _ in 0..<repeats { check = mix(check, UInt64(step())) }
    let (seconds, attoseconds) = (clock.now - start).components
    print(check, seconds * 1_000_000_000 + attoseconds / 1_000_000_000)
}

func count<K: Hashable>(_ repeats: UInt64, _ keys: [K], _ number: (K) -> UInt64) {
    let first = counted(keys).reduce(UInt64(0)) { $0 &+ number($1.key) &* ($1.value * $1.value) }
    timed(repeats, first) { counted(keys).count }
}

func collected(_ count: UInt64) -> Int {
    var found: [UInt64: [UInt64]] = [:]
    for value in 0..<count { found[1, default: []].append(value) }
    return found[1]?.count ?? 0
}

let arguments = CommandLine.arguments
guard arguments.count == 4, let size = UInt64(arguments[2]), let repeats = UInt64(arguments[3]) else {
    fatalError("expected a workload, a size and a number of repeats")
}
switch arguments[1] {
case "integers": count(repeats, keysOf(100000, size)) { $0 }
case "grow": count(repeats, keysOf(2 * size, size)) { $0 }
case "text": count(repeats, keysOf(100000, size).map { String($0) }) { UInt64($0.utf8.count) }
case "collect": timed(repeats, 0) { collected(size) }
default: fatalError("unknown workload")
}
