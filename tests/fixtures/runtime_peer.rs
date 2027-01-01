// The workloads of runtime_peer.fwp, with the same results.
use std::collections::HashMap;
use std::fmt::Write;
use std::time::Instant;

fn mix(check: u64, x: u64) -> u64 {
    (check ^ x).wrapping_mul(0x100000001b3)
}

fn scatter(k: u64) -> u64 {
    let x = k.wrapping_mul(0x9e3779b97f4a7c15);
    x ^ (x >> 32)
}

// ------------------------------------------------------------ Search tree

struct Node {
    left: Tree,
    right: Tree,
    at: u64,
}
type Tree = Option<Box<Node>>;

fn insert(mut place: &mut Tree, key: u64) {
    while let Some(node) = place {
        place = if key < node.at { &mut node.left } else { &mut node.right };
    }
    *place = Some(Box::new(Node { left: None, right: None, at: key }));
}

fn raise(tree: &mut Tree) {
    if let Some(node) = tree {
        raise(&mut node.left);
        node.at = node.at.wrapping_add(1);
        raise(&mut node.right);
    }
}

fn visit(tree: &Tree, check: u64) -> u64 {
    match tree {
        None => check,
        Some(node) => visit(&node.right, mix(visit(&node.left, check), node.at)),
    }
}

fn tree_step(size: u64, i: u64, check: u64) -> u64 {
    let mut found = None;
    for k in i..i + size {
        insert(&mut found, scatter(k));
    }
    raise(&mut found);
    visit(&found, check)
}

// ------------------------------------------------------------ Text

fn sample(text: &str, check: u64) -> u64 {
    let (bytes, size) = (text.as_bytes(), text.len());
    (0..16).fold(mix(check, size as u64), |check, k| {
        mix(check, bytes.get(k * size / 16).copied().unwrap_or(0) as u64)
    })
}

fn text_step(size: u64, i: u64, check: u64) -> u64 {
    let mut text = String::new();
    for k in 0..size {
        if k > 0 {
            text.push('\n');
        }
        write!(text, "{},{}", i + k, k * 3).unwrap();
    }
    sample(&text, check)
}

// ------------------------------------------------------------ JSON

// Numbers keep their text, and objects the order of their fields. Strings have
// no escapes here; one would be an error.
enum Json {
    Null,
    Bool(bool),
    Number(String),
    Text(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

struct Reader<'a> {
    data: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> u8 {
        self.data.as_bytes().get(self.at).copied().unwrap_or(0)
    }
    fn blank(&mut self) {
        while matches!(self.peek(), b' ' | b'\t' | b'\r' | b'\n') {
            self.at += 1;
        }
    }
    fn expect(&mut self, c: u8) {
        self.blank();
        assert!(self.peek() == c, "invalid JSON");
        self.at += 1;
    }
    fn text(&mut self) -> String {
        self.expect(b'"');
        let start = self.at;
        while self.peek() != b'"' {
            assert!(self.peek() != b'\\' && self.peek() >= 32, "unexpected escape");
            self.at += 1;
        }
        self.at += 1;
        self.data[start..self.at - 1].to_string()
    }
    fn word(&mut self, name: &str, found: Json) -> Json {
        assert!(self.data[self.at..].starts_with(name), "invalid JSON");
        self.at += name.len();
        found
    }
    fn digits(&mut self) -> usize {
        let start = self.at;
        while self.peek().is_ascii_digit() {
            self.at += 1;
        }
        assert!(self.at > start, "invalid JSON");
        self.at - start
    }
    fn number(&mut self) -> Json {
        let start = self.at;
        if self.peek() == b'-' {
            self.at += 1;
        }
        let zero = self.peek() == b'0';
        assert!(self.digits() == 1 || !zero, "invalid JSON");
        if self.peek() == b'.' {
            self.at += 1;
            self.digits();
        }
        if matches!(self.peek(), b'e' | b'E') {
            self.at += 1;
            if matches!(self.peek(), b'+' | b'-') {
                self.at += 1;
            }
            self.digits();
        }
        Json::Number(self.data[start..self.at].to_string())
    }
    /// The parts of an array or object up to its end.
    fn parts<T>(&mut self, end: u8, mut part: impl FnMut(&mut Self) -> T) -> Vec<T> {
        let mut found = Vec::new();
        self.at += 1;
        self.blank();
        if self.peek() == end {
            self.at += 1;
            return found;
        }
        loop {
            found.push(part(self));
            self.blank();
            if self.peek() != b',' {
                self.expect(end);
                return found;
            }
            self.at += 1;
        }
    }
    fn value(&mut self) -> Json {
        self.blank();
        match self.peek() {
            b'"' => Json::Text(self.text()),
            b'n' => self.word("null", Json::Null),
            b't' => self.word("true", Json::Bool(true)),
            b'f' => self.word("false", Json::Bool(false)),
            b'[' => Json::Array(self.parts(b']', |r| r.value())),
            b'{' => Json::Object(self.parts(b'}', |r| {
                let name = r.text();
                r.expect(b':');
                (name, r.value())
            })),
            _ => self.number(),
        }
    }
}

fn nodes(value: &Json) -> u64 {
    match value {
        Json::Array(items) => 1 + items.iter().map(nodes).sum::<u64>(),
        Json::Object(fields) => 1 + fields.iter().map(|(_, value)| nodes(value)).sum::<u64>(),
        _ => 1,
    }
}

fn write_text(text: &mut String, s: &str) {
    assert!(s.bytes().all(|c| c != b'"' && c != b'\\' && c >= 32), "unexpected escape");
    text.push('"');
    text.push_str(s);
    text.push('"');
}

fn write_value(text: &mut String, value: &Json) {
    match value {
        Json::Null => text.push_str("null"),
        Json::Bool(true) => text.push_str("true"),
        Json::Bool(false) => text.push_str("false"),
        Json::Number(digits) => text.push_str(digits),
        Json::Text(s) => write_text(text, s),
        Json::Array(items) => {
            text.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    text.push(',');
                }
                write_value(text, item);
            }
            text.push(']');
        }
        Json::Object(fields) => {
            text.push('{');
            for (i, (name, value)) in fields.iter().enumerate() {
                if i > 0 {
                    text.push(',');
                }
                write_text(text, name);
                text.push(':');
                write_value(text, value);
            }
            text.push('}');
        }
    }
}

fn document(size: u64) -> String {
    let items: Vec<String> = (0..size)
        .map(|k| {
            format!(
                r#"{{"id":{k},"name":"item {k}","tags":["new","blue"],"price":{}}}"#,
                k * 3
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

fn json_step(source: &str, check: u64) -> u64 {
    let mut reader = Reader { data: source, at: 0 };
    let value = reader.value();
    reader.blank();
    assert!(reader.at == source.len(), "invalid JSON");
    let mut text = String::new();
    write_value(&mut text, &value);
    sample(&text, mix(check, nodes(&value)))
}

// ------------------------------------------------------------ Parser

enum Expression {
    Number(i64),
    Add(Box<Expression>, Box<Expression>),
    Multiply(Box<Expression>, Box<Expression>),
}

fn formula(at: i64, size: u64) -> String {
    let half = size / 2;
    match size {
        1 => (at % 17 - 8).to_string(),
        _ => format!(
            "{} {} {}",
            if size == 2 { '*' } else { '+' },
            formula(at, half),
            formula(at + half as i64, size - half)
        ),
    }
}

fn parse<'a>(words: &mut impl Iterator<Item = &'a str>) -> Expression {
    match words.next().expect("missing expression") {
        "+" => Expression::Add(Box::new(parse(words)), Box::new(parse(words))),
        "*" => Expression::Multiply(Box::new(parse(words)), Box::new(parse(words))),
        word => Expression::Number(word.parse().expect("expected a number")),
    }
}

fn evaluate(e: &Expression) -> i64 {
    match e {
        Expression::Number(n) => *n,
        Expression::Add(left, right) => evaluate(left).checked_add(evaluate(right)).expect("overflow"),
        Expression::Multiply(left, right) => evaluate(left).checked_mul(evaluate(right)).expect("overflow"),
    }
}

fn parse_step(source: &str, check: u64) -> u64 {
    let mut words = source.split_whitespace();
    let found = parse(&mut words);
    assert!(words.next().is_none(), "trailing input");
    mix(check, (evaluate(&found) + 1_000_000_000) as u64)
}

// ------------------------------------------------------------ Words

fn prose(size: u64) -> String {
    let words: Vec<String> = (0..size).map(|k| format!("Word{},", k * k % 1009)).collect();
    words.join(" ")
}

fn words_step(source: &str, check: u64) -> u64 {
    let mut counts: HashMap<String, u64> = HashMap::new();
    for word in source.split_whitespace() {
        *counts.entry(word.to_lowercase().replace(',', "")).or_insert(0) += 1;
    }
    let mut found: Vec<(String, u64)> = counts.into_iter().collect();
    found.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    found.iter().take(5).fold(check, |check, (word, count)| sample(word, mix(check, *count)))
}

// ------------------------------------------------------------ Program

fn timed(repeats: u64, step: impl Fn(u64, u64) -> u64) {
    let start = Instant::now();
    let check = (0..repeats).fold(0, |check, i| step(i, check));
    let elapsed = start.elapsed().as_nanos();
    println!("{check} {elapsed}");
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let [_, workload, size, repeats] = &arguments[..] else {
        panic!("expected a workload, a size and a number of repeats");
    };
    let size: u64 = size.parse().unwrap();
    let repeats: u64 = repeats.parse().unwrap();
    match workload.as_str() {
        "tree" => timed(repeats, |i, check| tree_step(size, i, check)),
        "text" => timed(repeats, |i, check| text_step(size, i, check)),
        "json" => {
            let source = document(size);
            timed(repeats, |_, check| json_step(&source, check));
        }
        "parse" => {
            let source = formula(0, size);
            timed(repeats, |_, check| parse_step(&source, check));
        }
        "words" => {
            let source = prose(size);
            timed(repeats, |_, check| words_step(&source, check));
        }
        "start" => timed(repeats, |_, check| check),
        _ => panic!("unknown workload"),
    }
}
