//! Accuracy of the `special` library module on frozen inputs, and identical
//! results from the interpreter and both native optimization levels. Limits
//! come from docs/measurements/science-foundations.md; a missed limit is
//! repaired or recorded, never relaxed. `scripts/generate-special-references.py`
//! writes the references.
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Below this, incomplete gamma and beta results must only be finite and
/// nonnegative.
const SMALLEST_JUDGED: f64 = 1e-290;

struct Case {
    function: &'static str,
    a: Option<f64>,
    b: Option<f64>,
    x: f64,
    reference: f64,
    /// The exact result minus `reference`, in units of its last place.
    rest: f64,
}

fn decode(field: &str) -> Option<f64> {
    (field != "-").then(|| f64::from_bits(u64::from_str_radix(field, 16).unwrap()))
}

fn cases() -> Vec<Case> {
    include_str!("fixtures/special_references.txt")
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

/// The gap between neighboring F64 values at `x`.
fn last_place(x: f64) -> f64 {
    let exponent = (x.to_bits() >> 52 & 0x7ff).max(1);
    if exponent > 52 {
        f64::from_bits((exponent - 52) << 52)
    } else {
        f64::from_bits(1 << (exponent - 1))
    }
}

/// How a result is judged: its error and the limit for it.
fn judge(case: &Case, result: f64) -> (String, f64, f64) {
    let name = case.function;
    let size = case.reference.abs();
    if size == 0.0 || size.is_infinite() {
        let wrong = if result == case.reference {
            0.0
        } else {
            f64::INFINITY
        };
        return (format!("{name}, exact"), wrong, 0.0);
    }
    let unit = last_place(case.reference);
    let units = ((result - case.reference) / unit - case.rest).abs();
    let relative = units * (unit / size);
    let largest = case.a.unwrap_or(0.0).max(case.b.unwrap_or(0.0));
    match name {
        "ln-beta" => (name.into(), units * unit / size.max(1.0), 1e-13),
        "gamma-p" | "gamma-q" | "beta-inc" => {
            if size < SMALLEST_JUDGED {
                let valid = result.is_finite() && result >= 0.0;
                let wrong = if valid { 0.0 } else { f64::INFINITY };
                (format!("{name}, tiny"), wrong, 0.0)
            } else if largest > 1e4 {
                (format!("{name}, large parameters"), relative, 1e-11)
            } else {
                (name.into(), relative, 1e-12)
            }
        }
        // The limits are for normal results; report the others.
        _ if size < f64::MIN_POSITIVE => (format!("{name}, subnormal"), units, f64::INFINITY),
        "ln" | "exp" => (name.into(), units, 1.0),
        "erf" | "erfc" => (name.into(), units, 2.0),
        "ln-gamma" => (name.into(), units, 4.0),
        // Near its zero, an absolute error of 1e-15 is enough.
        "digamma" if (case.x - 1.4616321449683622).abs() < 0.1 && units > 8.0 => {
            (format!("{name}, near zero"), units * unit, 1e-15)
        }
        "digamma" => (name.into(), units, 8.0),
        _ => panic!("no limit for {name}"),
    }
}

fn run(command: &mut Command, input: &str) -> Vec<u64> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let input = input.to_owned();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{command:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    writer.join().unwrap().unwrap();
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

#[test]
fn special_functions_meet_their_limits_identically_in_every_engine() {
    let cases = cases();
    assert_eq!(cases.len(), 5597);
    let bits = |value: Option<f64>| value.unwrap_or(0.0).to_bits();
    let input: String = cases
        .iter()
        .map(|c| {
            let (a, b, x) = (bits(c.a), bits(c.b), c.x.to_bits());
            format!("{} {a} {b} {x}\n", c.function)
        })
        .collect();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/special_values.fwp");
    let fwp = env!("CARGO_BIN_EXE_fwp");
    let directory = fwp::cgen::TempDir::new("special").unwrap();
    let interpreted = run(
        Command::new(fwp).args(["run", "--interp"]).arg(&source),
        &input,
    );
    assert_eq!(interpreted.len(), cases.len());
    for level in ["-O1", "-O2"] {
        let executable = directory.join(format!("special{level}.exe"));
        let built = Command::new(fwp)
            .args(["build", level])
            .arg(&source)
            .arg("-o")
            .arg(&executable)
            .output()
            .unwrap();
        assert!(
            built.status.success(),
            "{}",
            String::from_utf8_lossy(&built.stderr)
        );
        let native = run(&mut Command::new(&executable), &input);
        assert_eq!(native.len(), cases.len());
        for ((case, expected), found) in cases.iter().zip(&interpreted).zip(&native) {
            let (expected, found) = (f64::from_bits(*expected), f64::from_bits(*found));
            assert!(
                expected.to_bits() == found.to_bits() || expected.is_nan() && found.is_nan(),
                "{level} {} {:?} {:?} {:?}: {found:?}, interpreter {expected:?}",
                case.function,
                case.a,
                case.b,
                case.x
            );
        }
    }
    let mut worst: BTreeMap<String, (f64, f64, &Case, f64)> = BTreeMap::new();
    let mut failures = Vec::new();
    for (case, bits) in cases.iter().zip(&interpreted) {
        let result = f64::from_bits(*bits);
        let (kind, error, limit) = judge(case, result);
        // A NaN error fails too.
        let met = error <= limit;
        if !met {
            failures.push(format!(
                "{kind} {:?} {:?} {:?}: {result:?}, not {:?}; error {error:.3e} over {limit:.0e}",
                case.a, case.b, case.x, case.reference
            ));
        }
        let entry = worst.entry(kind).or_insert((error, limit, case, result));
        if error > entry.0 {
            *entry = (error, limit, case, result);
        }
    }
    let mut report = String::new();
    for (kind, (error, limit, case, _)) in &worst {
        report.push_str(&format!(
            "{kind}: worst {error:.3e}, limit {limit:.0e}, at {:?} {:?} {:?}\n",
            case.a, case.b, case.x
        ));
    }
    // One number for all results, to compare platforms (FNV-1a).
    let fingerprint = interpreted
        .iter()
        .flat_map(|bits| bits.to_le_bytes())
        .fold(0xcbf29ce484222325u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        });
    report.push_str(&format!("fingerprint {fingerprint:016x}\n"));
    println!("{report}");
    if let Some(root) = std::env::var_os("FWP_PRNG_ARTIFACTS") {
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(Path::new(&root).join("special.txt"), &report).unwrap();
    }
    assert!(
        failures.is_empty(),
        "{} missed limits:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
