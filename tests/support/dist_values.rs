//! The frozen inputs of `tests/fixtures/dist_values.fwp`, and the results that
//! every engine and platform must give for them.

/// FNV-1a over the little-endian encodings of all results.
pub const FINGERPRINT: u64 = 0xfd5e0cc0a32dd8b1;

pub struct Case {
    pub distribution: &'static str,
    pub a: f64,
    pub b: f64,
    pub x: f64,
    pub density: f64,
    pub cumulative: f64,
    pub upper: f64,
    pub p: f64,
    pub quantile: f64,
    /// The exact quantile minus `quantile`, in units of its last place.
    pub rest: f64,
    /// How much a relative error of the quantile grows in the smaller of `p`
    /// and `1 - p`; `None` for a quantile that is not judged.
    pub sensitivity: Option<f64>,
}

impl Case {
    pub fn whole(&self) -> bool {
        matches!(
            self.distribution,
            "bernoulli" | "binomial" | "geometric" | "negative-binomial" | "poisson"
        )
    }

    pub fn describe(&self) -> String {
        format!(
            "{} {:?} {:?} at {:?}, quantile of {:?} = {:?}",
            self.distribution, self.a, self.b, self.x, self.p, self.quantile
        )
    }
}

pub fn cases() -> Vec<Case> {
    include_str!("../fixtures/dist_references.txt")
        .lines()
        .map(|line| {
            let fields: Vec<&'static str> = line.split(' ').collect();
            let [distribution, numbers @ .., rest, sensitivity] = &fields[..] else {
                panic!("malformed reference: {line}");
            };
            let numbers: Vec<f64> = numbers
                .iter()
                .map(|field| f64::from_bits(u64::from_str_radix(field, 16).unwrap()))
                .collect();
            let [a, b, x, density, cumulative, upper, p, quantile] = numbers[..] else {
                panic!("malformed reference: {line}");
            };
            Case {
                distribution,
                a,
                b,
                x,
                density,
                cumulative,
                upper,
                p,
                quantile,
                rest: rest.parse().unwrap(),
                sensitivity: (*sensitivity != "skip").then(|| sensitivity.parse().unwrap()),
            }
        })
        .collect()
}

/// The program's standard input: one line for each case.
pub fn input(cases: &[Case]) -> String {
    cases
        .iter()
        .map(|c| {
            let [a, b, x, p] = [c.a, c.b, c.x, c.p].map(f64::to_bits);
            format!("{} {a} {b} {x} {p}\n", c.distribution)
        })
        .collect()
}

/// Density, its logarithm, both shares and the quantile of each case.
pub fn results(output: &str) -> Vec<[f64; 5]> {
    output
        .lines()
        .map(|line| {
            let values: Vec<f64> = line
                .split(' ')
                .map(|bits| f64::from_bits(bits.parse().unwrap()))
                .collect();
            values.try_into().unwrap()
        })
        .collect()
}

pub fn fingerprint(results: &[[f64; 5]]) -> u64 {
    results
        .iter()
        .flatten()
        .flat_map(|value| value.to_bits().to_le_bytes())
        .fold(0xcbf29ce484222325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        })
}
