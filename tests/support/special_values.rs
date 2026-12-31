//! The frozen inputs of `tests/fixtures/special_values.fwp`, and the results
//! that every engine and platform must give for them.

/// FNV-1a over the little-endian encodings of all results.
pub const FINGERPRINT: u64 = 0xe0f715e6a5342f92;

pub struct Case {
    pub function: &'static str,
    pub a: Option<f64>,
    pub b: Option<f64>,
    pub x: f64,
    pub reference: f64,
    /// The exact result minus `reference`, in units of its last place.
    pub rest: f64,
}

fn decode(field: &str) -> Option<f64> {
    (field != "-").then(|| f64::from_bits(u64::from_str_radix(field, 16).unwrap()))
}

pub fn cases() -> Vec<Case> {
    include_str!("../fixtures/special_references.txt")
        .lines()
        .map(|line| {
            let fields: Vec<&'static str> = line.split(' ').collect();
            let [function, a, b, x, reference, rest] = fields[..] else {
                panic!("malformed reference: {line}");
            };
            Case {
                function,
                a: decode(a),
                b: decode(b),
                x: decode(x).unwrap(),
                reference: decode(reference).unwrap(),
                rest: rest.parse().unwrap(),
            }
        })
        .collect()
}

/// The program's standard input: one line for each case.
pub fn input(cases: &[Case]) -> String {
    let bits = |value: Option<f64>| value.unwrap_or(0.0).to_bits();
    cases
        .iter()
        .map(|c| {
            let (a, b, x) = (bits(c.a), bits(c.b), c.x.to_bits());
            format!("{} {a} {b} {x}\n", c.function)
        })
        .collect()
}

/// The encodings that the program printed.
pub fn results(output: &str) -> Vec<u64> {
    output.lines().map(|line| line.parse().unwrap()).collect()
}

pub fn fingerprint(results: &[u64]) -> u64 {
    results
        .iter()
        .flat_map(|bits| bits.to_le_bytes())
        .fold(0xcbf29ce484222325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        })
}
