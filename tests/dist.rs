//! Accuracy, engine agreement and fixed-seed sampling of the `dist` library
//! module. Limits come from docs/measurements/science-foundations.md; a missed
//! limit is repaired or recorded, never relaxed.
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

#[path = "support/dist_values.rs"]
mod dist_values;

use dist_values::{cases, fingerprint, input, results, Case, FINGERPRINT};

/// Smaller densities and shares are not judged.
const SMALLEST_JUDGED: f64 = 1e-290;

fn checked(command: &mut Command) -> Vec<u8> {
    let out = command.output().unwrap();
    assert!(
        out.status.success(),
        "{command:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

fn build(level: &str, source: &Path, executable: &Path) {
    checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args(["build", level])
            .arg(source)
            .arg("-o")
            .arg(executable),
    );
}

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn record(name: &str, text: &str) {
    println!("{text}");
    if let Some(root) = std::env::var_os("FWP_PRNG_ARTIFACTS") {
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(Path::new(&root).join(name), text).unwrap();
    }
}

fn relative(found: f64, exact: f64) -> f64 {
    if found == exact {
        0.0
    } else {
        ((found - exact) / exact).abs()
    }
}

/// The error of each result of a case, and its limit.
fn judge(case: &Case, found: &[f64; 5]) -> Vec<(&'static str, f64, f64)> {
    let [density, ln_density, cumulative, upper, quantile] = *found;
    let mut errors = Vec::new();
    for (name, found, exact) in [
        ("density", density, case.density),
        ("cumulative", cumulative, case.cumulative),
        ("upper tail", upper, case.upper),
    ] {
        if exact >= SMALLEST_JUDGED {
            errors.push((name, relative(found, exact), 1e-12));
        } else {
            let valid = found.is_finite() && found >= 0.0;
            errors.push(("tiny results", if valid { 0.0 } else { f64::INFINITY }, 0.0));
        }
    }
    // Not in the contract: the logarithm must agree with the density.
    if case.density >= SMALLEST_JUDGED {
        let exact = case.density.ln();
        let error = (ln_density - exact).abs() / exact.abs().max(1.0);
        errors.push(("logarithm of the density", error, 1e-11));
    }
    let Some(sensitivity) = case.sensitivity else {
        return errors;
    };
    if case.whole() {
        let wrong = if quantile == case.quantile {
            0.0
        } else {
            f64::INFINITY
        };
        errors.push(("quantile", wrong, 0.0));
    } else if case.distribution == "normal" && case.a == 0.0 {
        let rest = case.rest * f64::EPSILON / 2.0;
        // `rest` is in units of the last place, so its relative size is
        // between half and all of the machine precision.
        let error = relative(quantile, case.quantile);
        errors.push(("standard quantile", (error - rest.abs()).max(0.0), 1e-15));
    } else {
        let error = relative(quantile, case.quantile);
        errors.push(("quantile", error * sensitivity.min(1.0), 1e-11));
    }
    errors
}

#[test]
fn distributions_meet_their_limits_identically_in_every_engine() {
    let cases = cases();
    assert_eq!(cases.len(), 15 * 500);
    let directory = fwp::cgen::TempDir::new("dist").unwrap();
    let lines = directory.join("input.txt");
    std::fs::write(&lines, input(&cases)).unwrap();
    let run = |command: &mut Command| {
        let output = checked(command.stdin(std::fs::File::open(&lines).unwrap()));
        let found = results(&String::from_utf8(output).unwrap());
        assert_eq!(found.len(), cases.len());
        found
    };
    let source = fixture("dist_values.fwp");
    let interpreted = run(Command::new(env!("CARGO_BIN_EXE_fwp"))
        .args(["run", "--interp"])
        .arg(&source));
    for level in ["-O1", "-O2"] {
        let executable = directory.join(format!("dist{level}.exe"));
        build(level, &source, &executable);
        let native = run(&mut Command::new(&executable));
        for ((case, expected), found) in cases.iter().zip(&interpreted).zip(&native) {
            assert!(
                expected
                    .iter()
                    .zip(found)
                    .all(|(a, b)| a.to_bits() == b.to_bits()),
                "{level} {}: {found:?}, interpreter {expected:?}",
                case.describe()
            );
        }
    }
    let mut worst: BTreeMap<(&str, &str), (f64, f64, String)> = BTreeMap::new();
    let mut failures = Vec::new();
    for (case, found) in cases.iter().zip(&interpreted) {
        for (kind, error, limit) in judge(case, found) {
            // A NaN error fails too.
            let met = error <= limit;
            if !met {
                failures.push(format!(
                    "{} {kind}: error {error:.3e} over {limit:.0e}; found {found:?}",
                    case.describe()
                ));
            }
            let entry =
                worst
                    .entry((case.distribution, kind))
                    .or_insert((0.0, limit, String::new()));
            if error > entry.0 || !met {
                *entry = (error, limit, case.describe());
            }
        }
    }
    let skipped = cases.iter().filter(|c| c.sensitivity.is_none()).count();
    let mut report: String = worst
        .iter()
        .map(|((distribution, kind), (error, limit, place))| {
            format!("{distribution}, {kind}: worst {error:.3e}, limit {limit:.0e}, {place}\n")
        })
        .collect();
    let found = fingerprint(&interpreted);
    report.push_str(&format!(
        "{skipped} quantiles too close to a step\nfingerprint {found:016x}\n"
    ));
    record("dist.txt", &report);
    assert!(
        failures.is_empty(),
        "{} missed limits:\n{}",
        failures.len(),
        failures[..failures.len().min(60)].join("\n")
    );
    assert_eq!(
        found, FINGERPRINT,
        "results differ from other platforms: {found:016x}"
    );
}

#[test]
fn samplers_pass_the_frozen_statistical_limits() {
    let directory = fwp::cgen::TempDir::new("dist-statistics").unwrap();
    let executable = directory.join("statistics.exe");
    build("-O2", &fixture("dist_statistics.fwp"), &executable);
    let output = String::from_utf8(checked(&mut Command::new(&executable))).unwrap();
    record("dist-statistics.txt", &output);
    let whole = [
        "bernoulli",
        "binomial",
        "geometric",
        "negative-binomial",
        "poisson",
        "categorical",
    ];
    let mut failures = Vec::new();
    for line in output.lines() {
        let fields: Vec<&str> = line.split(' ').collect();
        let [_, name, value] = fields[..] else {
            panic!("malformed result: {line}");
        };
        let value: f64 = value.parse().unwrap();
        let (biased, sampler) = match name.strip_prefix("biased-") {
            Some(sampler) => (true, sampler),
            None => (false, name),
        };
        let good = if whole.iter().any(|prefix| sampler.starts_with(prefix)) {
            // The chance of a result at least this far off.
            value > 1e-6
        } else {
            value < 2.69
        };
        if good == biased || value.is_nan() || value < 0.0 {
            failures.push(line.to_owned());
        }
    }
    assert_eq!(output.lines().count(), 2 * 50);
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn moments_limits_and_invalid_parameters_are_exact() {
    let source = fixture("dist_edges.fwp");
    let directory = fwp::cgen::TempDir::new("dist-edges").unwrap();
    let executable = directory.join("edges.exe");
    build("-O2", &source, &executable);
    let interpreted = checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args(["run", "--interp"])
            .arg(&source),
    );
    for output in [interpreted, checked(&mut Command::new(&executable))] {
        // Failed checks come before the number of checks.
        assert_eq!(String::from_utf8(output).unwrap().trim(), "427");
    }
}
