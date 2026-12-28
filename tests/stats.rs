//! Accuracy of the `stats` library module against exact results, equal bits
//! from the interpreter and both native optimization levels, and storage.
//! Limits come from docs/measurements/science-foundations.md; a missed limit is
//! repaired or recorded, never relaxed.
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[path = "support/allocation_report.rs"]
mod allocation_report;
#[path = "support/stats_values.rs"]
mod stats_values;

use stats_values::{fingerprint, groups, histograms, Group, FINGERPRINT, SMALL};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/stats_values.fwp")
}

fn run(command: &mut Command, input: &str) -> String {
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
    String::from_utf8(out.stdout).unwrap()
}

fn interpreter() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fwp"));
    command.args(["run", "--interp"]).arg(fixture());
    command
}

fn build(level: &str, source: &Path, executable: &Path) {
    let built = Command::new(env!("CARGO_BIN_EXE_fwp"))
        .args(["build", level])
        .arg(source)
        .arg("-o")
        .arg(executable)
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
}

fn record(name: &str, text: &str) {
    println!("{text}");
    if let Some(root) = std::env::var_os("FWP_PRNG_ARTIFACTS") {
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(Path::new(&root).join(name), text).unwrap();
    }
}

fn encodings(output: &str) -> Vec<u64> {
    output.lines().map(|line| line.parse().unwrap()).collect()
}

fn input(groups: &[&Group]) -> String {
    groups.iter().map(|g| format!("{}\n", g.input)).collect()
}

#[test]
fn statistics_meet_their_limits_identically_in_every_engine() {
    let groups = groups();
    let (small, large): (Vec<_>, Vec<_>) = groups.iter().partition(|g| g.count <= SMALL);
    assert_eq!((small.len(), large.len()), (34, 4));
    let ordered: Vec<&Group> = small.iter().chain(&large).copied().collect();
    let expected: usize = ordered.iter().map(|g| g.expected.len()).sum();
    assert_eq!(expected, 25 * ordered.len());
    let directory = fwp::cgen::TempDir::new("stats").unwrap();
    let native = ["-O1", "-O2"].map(|level| {
        let executable = directory.join(format!("stats{level}.exe"));
        build(level, &fixture(), &executable);
        encodings(&run(&mut Command::new(&executable), &input(&ordered)))
    });
    assert_eq!(native[0].len(), expected);
    assert!(native[0] == native[1], "O1 and O2 differ");
    let interpreted = encodings(&run(&mut interpreter(), &input(&small)));
    assert_eq!(interpreted.len(), 25 * small.len());
    assert!(
        native[0].starts_with(&interpreted),
        "native code and the interpreter differ"
    );

    let mut worst: BTreeMap<&str, (f64, &str)> = BTreeMap::new();
    let mut failures = Vec::new();
    let judged = ordered
        .iter()
        .flat_map(|group| group.expected.iter().map(move |e| (group.data, e)));
    for ((data, expected), bits) in judged.zip(&native[0]) {
        let result = f64::from_bits(*bits);
        let reference = expected.reference;
        let error = if result == reference && reference.is_infinite() {
            0.0
        } else {
            let unit = f64::from_bits(reference.abs().to_bits() + 1) - reference.abs();
            (result - reference - expected.rest * unit).abs()
        };
        // The share of the allowed error. A NaN fails too.
        let share = match (error, expected.allowed) {
            (0.0, _) => 0.0,
            (error, 0.0) => error * f64::INFINITY,
            (error, allowed) => error / allowed,
        };
        let met = share <= 1.0;
        if !met {
            failures.push(format!(
                "{} of {data}: {result:?}, not {reference:?}; {share:.3} of the limit",
                expected.name
            ));
        }
        let entry = worst.entry(expected.name).or_insert((share, data));
        if share > entry.0 {
            *entry = (share, data);
        }
    }
    let mut report = String::from("worst error as a share of its limit\n");
    for (name, (share, data)) in &worst {
        report.push_str(&format!("{name}: {share:.3e} at {data}\n"));
    }
    let small_results = fingerprint(&interpreted);
    let all_results = fingerprint(&native[0]);
    report.push_str(&format!(
        "fingerprint {small_results:016x}, with large data {all_results:016x}\n"
    ));
    record("stats.txt", &report);
    assert!(
        failures.is_empty(),
        "{} missed limits:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert_eq!(
        small_results, FINGERPRINT,
        "results differ from other platforms: {small_results:016x}"
    );
}

#[test]
fn histograms_put_values_beside_every_edge_into_the_right_bin() {
    let cases = histograms();
    assert_eq!(cases.len(), 13);
    let input: String = cases.iter().map(|(line, _)| format!("{line}\n")).collect();
    let directory = fwp::cgen::TempDir::new("histogram").unwrap();
    let executable = directory.join("histogram.exe");
    build("-O2", &fixture(), &executable);
    for mut command in [interpreter(), Command::new(&executable)] {
        let output = run(&mut command, &input);
        assert_eq!(output.lines().count(), cases.len());
        for ((case, expected), found) in cases.iter().zip(output.lines()) {
            assert_eq!(found, expected, "{command:?}: {:.80}", case);
        }
    }
}

#[test]
fn statistics_allocate_nothing_for_each_value() {
    const SIZE: u128 = 100_000;
    let directory = fwp::cgen::TempDir::new("stats-storage").unwrap();
    let mut failures = Vec::new();
    let mut report = String::new();
    // Bytes requested per value: only the array itself, which `quantile` may
    // copy to sort it.
    for (name, call, ceiling) in [
        ("sum", "stats.sum", 8),
        ("sd", "stats.sd", 8),
        ("kurtosis", "stats.kurtosis", 8),
        (
            "summary",
            "stats.summary | option.map (fn { sd } -> sd)",
            8,
        ),
        ("correlation", "(fn xs -> stats.correlation xs xs)", 8),
        ("quantile", "stats.quantile 0.9", 16),
    ] {
        let source = directory.join(format!("{name}.fwp"));
        let text = format!(
            "import stats\nmain = array.generate {SIZE} int.to-float | {call} | echo\n"
        );
        std::fs::write(&source, text).unwrap();
        let executable = directory.join(format!("{name}.exe"));
        build("-O2", &source, &executable);
        let output = Command::new(&executable)
            .env("FWP_ALLOC_STATS", "1")
            .output()
            .unwrap();
        assert!(output.status.success(), "{name}: {output:?}");
        let storage = allocation_report::parse(&String::from_utf8_lossy(&output.stderr)).unwrap();
        report.push_str(&format!("{name}: {storage:?}\n"));
        let limit = 65_536 + SIZE * ceiling;
        if storage.allocated > limit || storage.live != 0 {
            failures.push(format!("{name}: {storage:?} over {limit}"));
        }
    }
    record("stats-storage.txt", &report);
    assert!(failures.is_empty(), "{failures:#?}");
}
