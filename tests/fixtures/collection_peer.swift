// The workloads of collection_peer.fwp, with the same results. Sums are checked
// for overflow, as in fwp. A map is an array of entries sorted by key.
struct Entry {
    var key: Int
    var value: Int
}

func numbers(_ size: Int) -> [Int] { (0..<size).map { $0 * 7919 % 1000003 } }

func entries(_ size: Int, _ step: Int) -> [Entry] {
    (0..<size).map { Entry(key: $0 * step, value: $0 * 7919 % 1000003) }
}

func shown(_ map: [Entry]) -> Int {
    var low = 0
    var high = map.count
    while low < high {
        let middle = (low + high) / 2
        if map[middle].key < 6 { low = middle + 1 } else { high = middle }
    }
    return map.count + (low < map.count && map[low].key == 6 ? map[low].value : 0)
}

func merged(_ a: [Entry], _ b: [Entry], _ i: Int) -> [Entry] {
    var made: [Entry] = []
    var x = 0
    var y = 0
    while x < a.count || y < b.count {
        if y == b.count || (x < a.count && a[x].key < b[y].key) {
            made.append(a[x])
            x += 1
        } else if x == a.count || b[y].key < a[x].key {
            made.append(b[y])
            y += 1
        } else {
            made.append(Entry(key: a[x].key, value: a[x].value + b[y].value + i))
            x += 1
            y += 1
        }
    }
    return made
}

@inline(never)
func halved(_ xs: [Int], _ i: Int) -> [Int] { xs.map { ($0 + i) / 2 } }

func timed(_ repeats: Int, _ answer: (Int) -> Int) {
    let clock = ContinuousClock()
    let start = clock.now
    var check: UInt64 = 0
    for i in 0..<repeats {
        check = (check ^ UInt64(answer(i))) &* 0x100000001b3
    }
    let elapsed = clock.now - start
    let (seconds, attoseconds) = elapsed.components
    print(check, seconds * 1_000_000_000 + attoseconds / 1_000_000_000)
}

let arguments = CommandLine.arguments
guard arguments.count == 4, let size = Int(arguments[2]), let repeats = Int(arguments[3]) else {
    fatalError("expected a workload, a size and a number of repeats")
}
switch arguments[1] {
case "sum":
    let xs = numbers(size)
    timed(repeats) { i in xs.reduce(0, +) + i }
case "any":
    let xs = numbers(size)
    timed(repeats) { i in xs.contains { $0 == -1 - i } ? 1 : 0 }
case "count":
    let xs = numbers(size)
    timed(repeats) { i in xs.reduce(0) { $1 < 500000 + i ? $0 + 1 : $0 } }
case "words":
    let xs = (0..<size).map { String($0 * 7919 % 1000) }
    timed(repeats) { i in
        let wanted = String(i % 1000)
        return xs.reduce(0) { $1 == wanted ? $0 + 1 : $0 }
    }
case "halves":
    let xs = numbers(size)
    timed(repeats) { i in halved(xs, i)[1] }
case "entries":
    let map = entries(size, 2)
    timed(repeats) { i in map.reduce(0) { $0 + $1.key * $1.value } + i }
case "filter":
    let map = entries(size, 2)
    timed(repeats) { i in shown(map.filter { ($0.value + i) % 2 == 1 }) }
case "merge":
    let map = entries(size, 2)
    let other = entries(size, 3)
    timed(repeats) { i in shown(merged(map, other, i)) }
default: fatalError("unknown workload")
}
