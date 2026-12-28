//! The workloads of science_peer.fwp, with the same algorithms and results.
use std::time::Instant;

struct Prng {
    key: u64,
    stream: u64,
    position: u64,
    spare: u64,
}

fn mix(check: u64, x: f64) -> u64 {
    (check ^ x.to_bits()).wrapping_mul(0x100000001b3)
}

fn block(key: u64, stream: u64, index: u64) -> (u64, u64) {
    let (mut a, mut b) = (index as u32, (index >> 32) as u32);
    let (mut c, mut d) = (stream as u32, (stream >> 32) as u32);
    let (mut left, mut right) = (key as u32, (key >> 32) as u32);
    for _ in 0..10 {
        let p = 0xD2511F53 * u64::from(a);
        let q = 0xCD9E8D57 * u64::from(c);
        a = (q >> 32) as u32 ^ b ^ left;
        b = q as u32;
        c = (p >> 32) as u32 ^ d ^ right;
        d = p as u32;
        left = left.wrapping_add(0x9E3779B9);
        right = right.wrapping_add(0xBB67AE85);
    }
    (
        u64::from(a) | u64::from(b) << 32,
        u64::from(c) | u64::from(d) << 32,
    )
}

impl Prng {
    fn seed(key: u64) -> Prng {
        Prng {
            key,
            stream: 0,
            position: 0,
            spare: 0,
        }
    }

    fn next(&mut self) -> u64 {
        let value = if self.position & 1 == 1 {
            std::mem::take(&mut self.spare)
        } else {
            let (value, spare) = block(self.key, self.stream, self.position >> 1);
            self.spare = spare;
            value
        };
        self.position += 1;
        value
    }

    fn uniform(&mut self) -> f64 {
        (self.next() >> 11) as f64 * 1.1102230246251565e-16
    }

    fn open_uniform(&mut self) -> f64 {
        ((self.next() >> 12) as f64 + 0.5) * 2.220446049250313e-16
    }

    fn below(&mut self, n: u64) -> u64 {
        loop {
            let product = u128::from(self.next()) * u128::from(n);
            let low = product as u64;
            if low >= n || low >= n.wrapping_neg() % n {
                return (product >> 64) as u64;
            }
        }
    }
}

/// The natural logarithm of a positive normal number.
fn ln(x: f64) -> f64 {
    let bits = x.to_bits();
    let exponent = (bits + 0x00095f6400000000) >> 52;
    let n = exponent as f64 - 1023.0;
    let f = f64::from_bits(bits + 0x3ff0000000000000 - (exponent << 52)) - 1.0;
    let s = f / (2.0 + f);
    let z = s * s;
    let w = z * z;
    let half = 0.5 * f * f;
    let r = z * (0.6666666666666735 + w * (0.2857142874366239 + w * (0.1818357216161805 + w * 0.14798198605116586)))
        + w * (0.3999999999940942 + w * (0.22222198432149784 + w * 0.15313837699209373));
    let rest = s * (half + r) + n * 1.9082149292705877e-10;
    n * 0.6931471803691238 - (half - rest - f)
}

fn normal_quantile(p: f64) -> f64 {
    let q = p - 0.5;
    if q.abs() <= 0.425 {
        let r = 0.180625 - q * q;
        return (q * (3.3871328727963665 + r * (133.14166789178438 + r * (1971.5909503065513 + r * (13731.69376550946 + r * (45921.95393154987 + r * (67265.7709270087 + r * (33430.57558358813 + r * 2509.0809287301227)))))))) / (1.0 + r * (42.31333070160091 + r * (687.1870074920579 + r * (5394.196021424751 + r * (21213.794301586597 + r * (39307.89580009271 + r * (28729.085735721943 + r * 5226.495278852854)))))));
    }
    let tail = if q < 0.0 { p } else { 1.0 - p };
    let s = (0.0 - ln(tail)).sqrt();
    let z = if s <= 5.0 {
        let r = s - 1.6;
        (1.4234371107496835 + r * (4.630337846156546 + r * (5.769497221460691 + r * (3.6478483247632045 + r * (1.2704582524523684 + r * (0.2417807251774506 + r * (0.022723844989269184 + r * 0.0007745450142783414))))))) / (1.0 + r * (2.053191626637759 + r * (1.6763848301838038 + r * (0.6897673349851 + r * (0.14810397642748008 + r * (0.015198666563616457 + r * (0.0005475938084995345 + r * 1.0507500716444169e-09)))))))
    } else {
        let r = s - 5.0;
        (6.657904643501103 + r * (5.463784911164114 + r * (1.7848265399172913 + r * (0.29656057182850487 + r * (0.026532189526576124 + r * (0.0012426609473880784 + r * (2.7115555687434876e-05 + r * 2.0103343992922881e-07))))))) / (1.0 + r * (0.599832206555888 + r * (0.1369298809227358 + r * (0.014875361290850615 + r * (0.0007868691311456133 + r * (1.8463183175100548e-05 + r * (1.421511758316446e-07 + r * 2.0442631033899397e-15)))))))
    };
    if q < 0.0 {
        0.0 - z
    } else {
        z
    }
}

fn uniforms(size: usize, g: &mut Prng) -> Vec<f64> {
    (0..size).map(|_| g.uniform()).collect()
}

fn fill(size: usize, repeats: u64) -> u64 {
    (0..repeats).fold(0, |check, i| {
        let xs = uniforms(size, &mut Prng::seed(i));
        mix(check, xs[size - 1])
    })
}

fn normal_sum(size: usize, repeats: u64) -> u64 {
    (0..repeats).fold(0, |check, i| {
        let mut g = Prng::seed(i);
        let total = (0..size).fold(0.0, |total, _| total + normal_quantile(g.open_uniform()));
        mix(check, total)
    })
}

fn shuffle(items: &mut [i64], repeats: u64) -> u64 {
    let mut g = Prng::seed(7);
    for _ in 0..repeats {
        for last in (1..items.len()).rev() {
            let pick = g.below(last as u64 + 1) as usize;
            items.swap(pick, last);
        }
    }
    items.iter().fold(0, |check, &x| mix(check, x as f64))
}

struct Sum {
    value: f64,
    rest: f64,
}

impl Sum {
    fn add(self, x: f64) -> Sum {
        let total = self.value + x;
        let moved = total - self.value;
        Sum {
            value: total,
            rest: self.rest + ((self.value - (total - moved)) + (x - moved)),
        }
    }
}

const ZERO: Sum = Sum {
    value: 0.0,
    rest: 0.0,
};

/// Without the second pass of `stats` for extreme values, which stops here.
fn summarize(xs: &[f64], check: u64) -> u64 {
    let (mut smallest, mut largest) = (f64::INFINITY, f64::NEG_INFINITY);
    for &x in xs {
        if x < smallest || x.is_nan() {
            smallest = x;
        }
        if x > largest || x.is_nan() {
            largest = x;
        }
    }
    let all = xs.iter().fold(ZERO, |sum, &x| sum.add(x));
    let count = xs.len() as f64;
    let mean = (all.value + all.rest) / count;
    let (first, squares) = xs.iter().fold((0.0, ZERO), |(first, squares), &x| {
        let d = x - mean;
        (first + d, squares.add(d * d))
    });
    let second = squares.value + squares.rest;
    assert!(second > 1e-60 * count && second < 1e60 * count);
    let sd = ((second - first * first / count) / (count - 1.0)).sqrt();
    [mean, sd, smallest, largest].into_iter().fold(check, mix)
}

fn summary(xs: &mut [f64], repeats: u64) -> u64 {
    let size = xs.len();
    (0..repeats).fold(0, |check, i| {
        xs[i as usize % size] = i as f64;
        summarize(xs, check)
    })
}

fn timed(work: impl FnOnce() -> u64) {
    let start = Instant::now();
    let check = work();
    let elapsed = start.elapsed().as_nanos();
    println!("{check} {elapsed}");
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let [_, workload, size, repeats] = &arguments[..] else {
        panic!("expected a workload, a size and a number of repeats");
    };
    let size: usize = size.parse().unwrap();
    let repeats: u64 = repeats.parse().unwrap();
    match workload.as_str() {
        "fill" => timed(|| fill(size, repeats)),
        "normal" => timed(|| normal_sum(size, repeats)),
        "shuffle" => {
            let mut items: Vec<i64> = (0..size as i64).collect();
            timed(|| shuffle(&mut items, repeats));
        }
        "summary" => {
            let mut xs = uniforms(size, &mut Prng::seed(11));
            timed(|| summary(&mut xs, repeats));
        }
        _ => panic!("unknown workload"),
    }
}
