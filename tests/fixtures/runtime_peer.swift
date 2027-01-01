// The workloads of runtime_peer.fwp, with the same results.

func mix(_ check: UInt64, _ x: UInt64) -> UInt64 { (check ^ x) &* 0x100000001b3 }

func scatter(_ k: UInt64) -> UInt64 {
    let x = k &* 0x9e3779b97f4a7c15
    return x ^ (x >> 32)
}

// ------------------------------------------------------------ Search tree

final class Node {
    var left: Node?
    var right: Node?
    var at: UInt64
    init(_ key: UInt64) { at = key }
}

func insert(_ tree: inout Node?, _ key: UInt64) {
    guard var node = tree else {
        tree = Node(key)
        return
    }
    while true {
        if key < node.at {
            guard let next = node.left else {
                node.left = Node(key)
                return
            }
            node = next
        } else {
            guard let next = node.right else {
                node.right = Node(key)
                return
            }
            node = next
        }
    }
}

func raise(_ tree: Node?) {
    guard let node = tree else { return }
    raise(node.left)
    node.at &+= 1
    raise(node.right)
}

func visit(_ tree: Node?, _ check: UInt64) -> UInt64 {
    guard let node = tree else { return check }
    return visit(node.right, mix(visit(node.left, check), node.at))
}

func treeStep(_ size: UInt64, _ i: UInt64, _ check: UInt64) -> UInt64 {
    var found: Node?
    for k in i..<i + size { insert(&found, scatter(k)) }
    raise(found)
    return visit(found, check)
}

// ------------------------------------------------------------ Text

func sample(_ text: String, _ check: UInt64) -> UInt64 {
    var text = text
    return text.withUTF8 { bytes in
        let size = bytes.count
        var check = mix(check, UInt64(size))
        for k in 0..<16 {
            let place = k * size / 16
            check = mix(check, place < size ? UInt64(bytes[place]) : 0)
        }
        return check
    }
}

func textStep(_ size: UInt64, _ i: UInt64, _ check: UInt64) -> UInt64 {
    var text = ""
    for k in 0..<size {
        if k > 0 { text += "\n" }
        text += String(i + k)
        text += ","
        text += String(k * 3)
    }
    return sample(text, check)
}

// ------------------------------------------------------------ JSON

// Numbers keep their text, and objects the order of their fields. Strings have
// no escapes here; one would be an error.
enum Json {
    case null
    case bool(Bool)
    case number(String)
    case text(String)
    case array([Json])
    case object([(String, Json)])
}

struct Reader {
    let data: UnsafeBufferPointer<UInt8>
    var at = 0

    func peek() -> UInt8 { at < data.count ? data[at] : 0 }
    func part(_ start: Int, _ end: Int) -> String {
        String(decoding: UnsafeBufferPointer(rebasing: data[start..<end]), as: UTF8.self)
    }
    mutating func blank() {
        while peek() == 32 || peek() == 9 || peek() == 13 || peek() == 10 { at += 1 }
    }
    mutating func expect(_ c: UInt8) {
        blank()
        precondition(peek() == c, "invalid JSON")
        at += 1
    }
    mutating func text() -> String {
        expect(UInt8(ascii: "\""))
        let start = at
        while peek() != UInt8(ascii: "\"") {
            precondition(peek() != UInt8(ascii: "\\") && peek() >= 32, "unexpected escape")
            at += 1
        }
        at += 1
        return part(start, at - 1)
    }
    mutating func word(_ name: StaticString, _ found: Json) -> Json {
        for i in 0..<name.utf8CodeUnitCount {
            precondition(peek() == name.utf8Start[i], "invalid JSON")
            at += 1
        }
        return found
    }
    mutating func digits() -> Int {
        let start = at
        while peek() >= 48 && peek() <= 57 { at += 1 }
        precondition(at > start, "invalid JSON")
        return at - start
    }
    mutating func number() -> Json {
        let start = at
        if peek() == UInt8(ascii: "-") { at += 1 }
        let zero = peek() == 48
        precondition(digits() == 1 || !zero, "invalid JSON")
        if peek() == UInt8(ascii: ".") {
            at += 1
            _ = digits()
        }
        if peek() == UInt8(ascii: "e") || peek() == UInt8(ascii: "E") {
            at += 1
            if peek() == UInt8(ascii: "+") || peek() == UInt8(ascii: "-") { at += 1 }
            _ = digits()
        }
        return .number(part(start, at))
    }
    /// Whether another part follows, or the end.
    mutating func more(_ end: UInt8) -> Bool {
        blank()
        if peek() == UInt8(ascii: ",") {
            at += 1
            return true
        }
        expect(end)
        return false
    }
    mutating func value() -> Json {
        blank()
        switch peek() {
        case UInt8(ascii: "\""): return .text(text())
        case UInt8(ascii: "n"): return word("null", .null)
        case UInt8(ascii: "t"): return word("true", .bool(true))
        case UInt8(ascii: "f"): return word("false", .bool(false))
        case UInt8(ascii: "["):
            at += 1
            var items: [Json] = []
            blank()
            if peek() == UInt8(ascii: "]") {
                at += 1
                return .array(items)
            }
            repeat { items.append(value()) } while more(UInt8(ascii: "]"))
            return .array(items)
        case UInt8(ascii: "{"):
            at += 1
            var fields: [(String, Json)] = []
            blank()
            if peek() == UInt8(ascii: "}") {
                at += 1
                return .object(fields)
            }
            repeat {
                let name = text()
                expect(UInt8(ascii: ":"))
                fields.append((name, value()))
            } while more(UInt8(ascii: "}"))
            return .object(fields)
        default: return number()
        }
    }
}

func nodes(_ value: Json) -> UInt64 {
    switch value {
    case .array(let items): return items.reduce(1) { $0 + nodes($1) }
    case .object(let fields): return fields.reduce(1) { $0 + nodes($1.1) }
    default: return 1
    }
}

func write(_ text: inout String, _ s: String) {
    precondition(s.utf8.allSatisfy { $0 != 34 && $0 != 92 && $0 >= 32 }, "unexpected escape")
    text += "\""
    text += s
    text += "\""
}

func write(_ text: inout String, _ value: Json) {
    switch value {
    case .null: text += "null"
    case .bool(let truth): text += truth ? "true" : "false"
    case .number(let digits): text += digits
    case .text(let s): write(&text, s)
    case .array(let items):
        text += "["
        for (i, item) in items.enumerated() {
            if i > 0 { text += "," }
            write(&text, item)
        }
        text += "]"
    case .object(let fields):
        text += "{"
        for (i, (name, value)) in fields.enumerated() {
            if i > 0 { text += "," }
            write(&text, name)
            text += ":"
            write(&text, value)
        }
        text += "}"
    }
}

func document(_ size: UInt64) -> String {
    let items = (0..<size).map {
        "{\"id\":\($0),\"name\":\"item \($0)\",\"tags\":[\"new\",\"blue\"],\"price\":\($0 * 3)}"
    }
    return "[" + items.joined(separator: ",") + "]"
}

func jsonStep(_ source: String, _ check: UInt64) -> UInt64 {
    var source = source
    let value = source.withUTF8 { bytes in
        var reader = Reader(data: bytes)
        let value = reader.value()
        reader.blank()
        precondition(reader.at == bytes.count, "invalid JSON")
        return value
    }
    var text = ""
    write(&text, value)
    return sample(text, mix(check, nodes(value)))
}

// ------------------------------------------------------------ Parser

indirect enum Expression {
    case number(Int64)
    case add(Expression, Expression)
    case multiply(Expression, Expression)
}

func formula(_ at: Int64, _ size: UInt64) -> String {
    if size == 1 { return String(at % 17 - 8) }
    let half = size / 2
    return (size == 2 ? "* " : "+ ") + formula(at, half) + " " + formula(at + Int64(half), size - half)
}

func parse(_ words: inout ArraySlice<Substring>) -> Expression {
    guard let word = words.popFirst() else { fatalError("missing expression") }
    if word == "+" || word == "*" {
        let left = parse(&words)
        let right = parse(&words)
        return word == "+" ? .add(left, right) : .multiply(left, right)
    }
    guard let n = Int64(word) else { fatalError("expected a number") }
    return .number(n)
}

func evaluate(_ e: Expression) -> Int64 {
    switch e {
    case .number(let n): return n
    case .add(let left, let right): return evaluate(left) + evaluate(right)
    case .multiply(let left, let right): return evaluate(left) * evaluate(right)
    }
}

func parseStep(_ source: String, _ check: UInt64) -> UInt64 {
    var words = source.split(whereSeparator: { $0.isWhitespace })[...]
    let found = parse(&words)
    precondition(words.isEmpty, "trailing input")
    return mix(check, UInt64(evaluate(found) + 1_000_000_000))
}

// ------------------------------------------------------------ Words

func prose(_ size: UInt64) -> String {
    (0..<size).map { "Word\($0 * $0 % 1009)," }.joined(separator: " ")
}

func wordsStep(_ source: String, _ check: UInt64) -> UInt64 {
    var counts: [String: UInt64] = [:]
    for word in source.split(whereSeparator: { $0.isWhitespace }) {
        counts[word.lowercased().filter { $0 != "," }, default: 0] += 1
    }
    let found = counts.sorted { $0.value != $1.value ? $0.value > $1.value : $0.key < $1.key }
    return found.prefix(5).reduce(check) { sample($1.key, mix($0, $1.value)) }
}

// ------------------------------------------------------------ Program

func timed(_ repeats: UInt64, _ step: (UInt64, UInt64) -> UInt64) {
    let clock = ContinuousClock()
    let start = clock.now
    var check: UInt64 = 0
    for i in 0..<repeats { check = step(i, check) }
    let (seconds, attoseconds) = (clock.now - start).components
    print(check, seconds * 1_000_000_000 + attoseconds / 1_000_000_000)
}

let arguments = CommandLine.arguments
guard arguments.count == 4, let size = UInt64(arguments[2]), let repeats = UInt64(arguments[3]) else {
    fatalError("expected a workload, a size and a number of repeats")
}
switch arguments[1] {
case "tree": timed(repeats) { treeStep(size, $0, $1) }
case "text": timed(repeats) { textStep(size, $0, $1) }
case "json":
    let source = document(size)
    timed(repeats) { jsonStep(source, $1) }
case "parse":
    let source = formula(0, size)
    timed(repeats) { parseStep(source, $1) }
case "words":
    let source = prose(size)
    timed(repeats) { wordsStep(source, $1) }
case "start": timed(repeats) { $1 }
default: fatalError("unknown workload")
}
