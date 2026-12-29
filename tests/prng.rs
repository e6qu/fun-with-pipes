//! Fixed-seed statistics and storage of the `prng` library module. The limits
//! come from docs/measurements/science-foundations.md; a failure needs an
//! explanation, not another seed.
use std::collections::HashMap;
use std::path::Path;
use std::process::{Command, Output};

#[path = "support/allocation_report.rs"]
mod allocation_report;

fn checked(command: &mut Command) -> Output {
    let out = command.output().unwrap();
    assert!(
        out.status.success(),
        "{command:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

fn build(source: &Path, executable: &Path) {
    checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args(["build", "-O2"])
            .arg(source)
            .arg("-o")
            .arg(executable),
    );
}

/// Pearson's statistic for equally likely outcomes.
fn chi_squared(counts: &[f64]) -> f64 {
    let expected = counts.iter().sum::<f64>() / counts.len() as f64;
    counts
        .iter()
        .map(|count| (count - expected).powi(2) / expected)
        .sum()
}

#[test]
fn fixed_seeds_pass_the_frozen_statistical_limits() {
    let directory = fwp::cgen::TempDir::new("prng").unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/prng_statistics.fwp");
    let executable = directory.join("prng.exe");
    build(&source, &executable);
    let output = String::from_utf8(checked(&mut Command::new(&executable)).stdout).unwrap();
    if let Some(root) = std::env::var_os("FWP_PRNG_ARTIFACTS") {
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(Path::new(&root).join("statistics.txt"), &output).unwrap();
    }
    let mut results = HashMap::new();
    for line in output.lines() {
        let mut fields = line.splitn(3, ' ');
        let mut next = || fields.next().unwrap();
        let (seed, name, value) = (next(), next(), next());
        let previous = results.insert((seed, name), value);
        assert!(previous.is_none(), "repeated result: {line}");
    }
    assert_eq!(results.len(), 28);
    // Chi-squared values exceeded with probability 1e-6.
    let tables = [
        ("below-3", 3, 27.63),
        ("below-6", 6, 35.89),
        ("below-1000", 1000, 1226.05),
        ("below-wide", 32, 83.64),
        ("below-remainder", 3, 27.63),
        ("biased-remainder", 3, 27.63),
        ("biased-6", 6, 35.89),
        ("shuffle", 120, 207.20),
        ("biased-shuffle", 120, 207.20),
    ];
    let numbers = [
        ("distance-f64", 2.69),
        ("distance-siblings", 2.69),
        ("biased-distance", 2.69),
        ("correlation", 6.0),
        ("biased-correlation", 6.0),
    ];
    let mut failures = Vec::new();
    for seed in ["20261227", "9"] {
        let mut judge = |name: &str, value: f64, limit: f64| {
            println!("{seed} {name}: {value} (limit {limit})");
            if (value < limit) == name.starts_with("biased") {
                failures.push(format!("{seed} {name}: {value} against {limit}"));
            }
        };
        for (name, bins, limit) in tables {
            let counts: Vec<f64> = results[&(seed, name)]
                .trim_matches(['[', ']'])
                .split(", ")
                .map(|count| count.parse().unwrap())
                .collect();
            assert_eq!(counts.len(), bins, "{name}");
            let draws = if bins == 120 { 1.2e6 } else { 1e6 };
            assert_eq!(counts.iter().sum::<f64>(), draws, "{name}");
            judge(name, chi_squared(&counts), limit);
        }
        for (name, limit) in numbers {
            judge(name, results[&(seed, name)].parse().unwrap(), limit);
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn prng_loops_release_storage_and_do_not_grow() {
    const SIZE: u128 = 100_000;
    let directory = fwp::cgen::TempDir::new("prng-storage").unwrap();
    let mut failures = Vec::new();
    // Bytes requested per element: nothing for sums of draws and of samples,
    // and only the one I64 array that `fill` returns and `shuffle` reorders in
    // place. `repeated` samples through a generic function of its step.
    for (name, ceiling) in [
        ("draw", 0),
        ("sampled", 0),
        ("repeated", 0),
        ("fill", 8),
        ("shuffle", 8),
    ] {
        let source = directory.join(format!("{name}.fwp"));
        let text = include_str!("fixtures/prng_storage.fwp")
            .replace("SELECTED SIZE", &format!("{name} {SIZE}"));
        std::fs::write(&source, text).unwrap();
        let executable = directory.join(format!("{name}.exe"));
        build(&source, &executable);
        let output = checked(Command::new(&executable).env("FWP_ALLOC_STATS", "1"));
        let report = allocation_report::parse(&String::from_utf8_lossy(&output.stderr)).unwrap();
        println!("{name}: {report:?}");
        if let Some(root) = std::env::var_os("FWP_PRNG_ARTIFACTS") {
            let root = Path::new(&root);
            std::fs::create_dir_all(root).unwrap();
            let emitted = checked(
                Command::new(env!("CARGO_BIN_EXE_fwp"))
                    .env("FWP_DUMP_IR", "all")
                    .args(["build", "-O2", "--emit-c"])
                    .arg(&source)
                    .arg("-o")
                    .arg(root.join(format!("{name}.c"))),
            );
            std::fs::write(root.join(format!("{name}.ir")), emitted.stderr).unwrap();
            std::fs::write(
                root.join(format!("{name}-storage.txt")),
                format!("{report:?}\n"),
            )
            .unwrap();
        }
        let limit = 65_536 + SIZE * ceiling;
        if report.allocated > limit || report.live != 0 {
            failures.push(format!("{name}: {report:?} over {limit}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The programs measured against C, Rust, Swift and Go must allocate nothing
/// for each element beyond one result array, whatever their loops look like.
#[test]
fn measured_workloads_do_not_allocate_for_each_element() {
    const SIZE: u128 = 100_000;
    let directory = fwp::cgen::TempDir::new("peer-storage").unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/science_peer.fwp");
    let executable = directory.join("peer.exe");
    build(&source, &executable);
    let root = std::env::var_os("FWP_PRNG_ARTIFACTS")
        .map_or_else(|| directory.join("emitted"), std::path::PathBuf::from);
    std::fs::create_dir_all(&root).unwrap();
    let emitted = checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .env("FWP_DUMP_IR", "all")
            .args(["build", "-O2", "--emit-c"])
            .arg(&source)
            .arg("-o")
            .arg(root.join("science_peer.c")),
    );
    std::fs::write(root.join("science_peer.ir"), emitted.stderr).unwrap();
    let code = std::fs::read_to_string(root.join("science_peer.c")).unwrap();
    let mut failures = Vec::new();
    // A pass over an array must not count references to it for each element.
    let passes: Vec<_> = code
        .split("/* loop of ")
        .skip(1)
        .map(|rest| rest.split("\n}\n").next().unwrap())
        .filter(|pass| {
            let state = pass.split(" -> ").next().unwrap();
            state.contains(": (I64, Array[") || state.contains(": (I64, I64, Array[")
        })
        .collect();
    assert!(passes.len() >= 6, "{} array passes", passes.len());
    for pass in passes {
        let name = pass.lines().next().unwrap();
        // The array's field in the state, and every name the step gives it.
        let index = name.split("Array[").next().unwrap().matches(',').count();
        let mut names = vec![format!("st->v{index}")];
        for line in pass.lines().map(str::trim) {
            if let Some((left, right)) = line.trim_end_matches(';').split_once(" = ") {
                if names.iter().any(|name| name == right) {
                    names.push(left.trim_start_matches("V ").to_owned());
                }
            }
            if names
                .iter()
                .any(|name| line.contains(&format!("fwp_rc_dup({name})")))
            {
                failures.push(format!("counted references to the array: {name}"));
            }
        }
        assert!(names.len() > 1, "the array is not read: {name}");
    }
    for (workload, ceiling) in [("fill", 8), ("normal", 0), ("shuffle", 0), ("summary", 0)] {
        let [one, two] = ["1", "2"].map(|repeats| {
            let output = checked(
                Command::new(&executable)
                    .args([workload, &SIZE.to_string(), repeats])
                    .env("FWP_ALLOC_STATS", "1"),
            );
            allocation_report::parse(&String::from_utf8_lossy(&output.stderr)).unwrap()
        });
        let repeat = two.allocated - one.allocated;
        println!("{workload}: {repeat} bytes for one more repeat, {two:?}");
        if repeat > SIZE * ceiling + 1024 || two.live != 0 {
            failures.push(format!("{workload}: {repeat} bytes, {two:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
