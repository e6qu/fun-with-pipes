//! The frozen inputs of `tests/fixtures/stats_values.fwp`, and the results that
//! every engine and platform must give for them.
//! `scripts/generate-stats-references.py` describes both reference files.

/// FNV-1a over the little-endian encodings of the results for all data of at
/// most `SMALL` values.
pub const FINGERPRINT: u64 = 0;

/// The interpreter takes too long for more values.
pub const SMALL: usize = 10_000;

pub struct Expected {
    pub name: &'static str,
    pub reference: f64,
    /// The exact result minus `reference`, in units of its last place.
    pub rest: f64,
    /// The largest error that the contract allows.
    pub allowed: f64,
}

pub struct Group {
    pub data: &'static str,
    pub count: usize,
    /// The line that makes the program compute this data's results.
    pub input: String,
    pub expected: Vec<Expected>,
}

fn encoding(field: &str) -> u64 {
    u64::from_str_radix(field, 16).unwrap()
}

fn line<'a>(head: &str, encodings: impl Iterator<Item = &'a str>) -> String {
    let mut line = head.to_owned();
    for field in encodings {
        line.push_str(&format!(" {}", encoding(field)));
    }
    line
}

fn nist(name: &str) -> Vec<f64> {
    include_str!("../fixtures/nist_univariate.txt")
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
        .unwrap()
        .split(' ')
        .map(|number| number.parse().unwrap())
        .collect()
}

pub fn groups() -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for text in include_str!("../fixtures/stats_references.txt").lines() {
        let fields: Vec<&'static str> = text.split(' ').collect();
        let (count, input) = match fields[..] {
            ["values", ref values @ ..] => {
                (values.len(), line("values", values.iter().copied()))
            }
            ["nist", name] => {
                let values = nist(name);
                let mut input = "values".to_owned();
                for value in &values {
                    input.push_str(&format!(" {}", value.to_bits()));
                }
                (values.len(), input)
            }
            ["made", kind, count, seed, a, b] => (
                count.parse().unwrap(),
                line(&format!("made {kind} {count} {seed}"), [a, b].into_iter()),
            ),
            [name, reference, rest, allowed] => {
                groups.last_mut().unwrap().expected.push(Expected {
                    name,
                    reference: f64::from_bits(encoding(reference)),
                    rest: rest.parse().unwrap(),
                    allowed: f64::from_bits(encoding(allowed)),
                });
                continue;
            }
            _ => panic!("malformed reference: {text}"),
        };
        groups.push(Group {
            data: &text[..text.len().min(80)],
            count,
            input,
            expected: Vec::new(),
        });
    }
    groups
}

/// Inputs for histograms, and the line that each must print.
pub fn histograms() -> Vec<(String, String)> {
    let lines: Vec<&str> = include_str!("../fixtures/histogram_references.txt")
        .lines()
        .collect();
    lines
        .chunks(2)
        .map(|pair| {
            let fields: Vec<&str> = pair[0].split(' ').collect();
            let [low, high, bins, ref values @ ..] = fields[..] else {
                panic!("malformed histogram: {}", pair[0]);
            };
            let mut input = line("histogram", [low, high].into_iter());
            input.push_str(&format!(" {bins}"));
            input.push_str(&line("", values.iter().copied()));
            (input, format!("[{}]", pair[1].replace(' ', ", ")))
        })
        .collect()
}

pub fn fingerprint(results: &[u64]) -> u64 {
    results
        .iter()
        .flat_map(|bits| bits.to_le_bytes())
        .fold(0xcbf29ce484222325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        })
}
