// The workloads of queue_peer.fwp, with the same results. The standard library
// has neither a deque nor a priority queue, so both are written here.
func mix(_ check: UInt64, _ x: UInt64) -> UInt64 { (check ^ x) &* 0x100000001b3 }

func next(_ random: UInt64) -> UInt64 { random &* 6364136223846793005 &+ 1442695040888963407 }

// `count` elements from place `first`; the number of places is a power of two.
struct Queue {
    var items = [UInt64](repeating: 0, count: 8)
    var first = 0
    var count = 0

    mutating func pushBack(_ x: UInt64) {
        if count == items.count {
            items = (0..<2 * count).map { $0 < count ? items[(first + $0) & (count - 1)] : 0 }
            first = 0
        }
        items[(first + count) & (items.count - 1)] = x
        count += 1
    }

    mutating func popFront() -> UInt64? {
        if count == 0 { return nil }
        let x = items[first]
        first = (first + 1) & (items.count - 1)
        count -= 1
        return x
    }

    mutating func popBack() -> UInt64? {
        if count == 0 { return nil }
        count -= 1
        return items[(first + count) & (items.count - 1)]
    }
}

struct Entry {
    var priority: UInt64
    var value: UInt64
}

struct Heap {
    var items: [Entry] = []

    mutating func push(_ entry: Entry) {
        var i = items.count
        items.append(entry)
        while i > 0 && items[(i - 1) / 2].priority > entry.priority {
            items[i] = items[(i - 1) / 2]
            i = (i - 1) / 2
        }
        items[i] = entry
    }

    mutating func pop() -> Entry? {
        guard let entry = items.popLast() else { return nil }
        guard let first = items.first else { return entry }
        var i = 0
        while true {
            var child = 2 * i + 1
            if child + 1 < items.count && items[child + 1].priority < items[child].priority { child += 1 }
            if child >= items.count || items[child].priority >= entry.priority { break }
            items[i] = items[child]
            i = child
        }
        items[i] = entry
        return first
    }
}

func timed(_ repeats: UInt64, _ step: (UInt64, UInt64) -> UInt64) {
    let clock = ContinuousClock()
    let start = clock.now
    var check: UInt64 = 0
    for i in 0..<repeats { check = step(i, check) }
    let (seconds, attoseconds) = (clock.now - start).components
    print(check, seconds * 1_000_000_000 + attoseconds / 1_000_000_000)
}

func filled(_ size: UInt64) -> Queue {
    var queue = Queue()
    for i in 0..<size { queue.pushBack(i) }
    return queue
}

func queueSteps(_ size: UInt64, _ repeats: UInt64) {
    var queue = filled(size)
    timed(repeats) { _, before in
        var check = before
        for i in 0..<size {
            guard let x = queue.popFront() else { fatalError("empty") }
            check = mix(check, x)
            queue.pushBack(x + i)
        }
        return check
    }
}

func ends(_ size: UInt64, _ repeats: UInt64) {
    timed(repeats) { _, before in
        var check = before
        var queue = filled(size)
        while let x = queue.popFront() {
            check = mix(check, x)
            if let y = queue.popBack() { check = mix(check, y) }
        }
        return check
    }
}

func prioritySteps(_ size: UInt64, _ repeats: UInt64) {
    var heap = Heap()
    for i in 0..<size {
        let priority = i * 2654435761 % 4294967296
        heap.push(Entry(priority: priority, value: priority / 2))
    }
    timed(repeats) { number, before in
        var check = before
        var random = next(number + 1)
        for _ in 0..<size {
            guard let entry = heap.pop() else { fatalError("empty") }
            check = mix(check, entry.priority + entry.value)
            random = next(random)
            let later = entry.priority + (random >> 32)
            heap.push(Entry(priority: later, value: later / 2))
        }
        return check
    }
}

let arguments = CommandLine.arguments
guard arguments.count == 4, let size = UInt64(arguments[2]), let repeats = UInt64(arguments[3]) else {
    fatalError("expected a workload, a size and a number of repeats")
}
switch arguments[1] {
case "queue": queueSteps(size, repeats)
case "ends": ends(size, repeats)
case "priority": prioritySteps(size, repeats)
default: fatalError("unknown workload")
}
