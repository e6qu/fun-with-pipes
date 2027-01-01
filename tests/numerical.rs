//! Storage of the library modules `interpolate`, `integrate`, `root` and `optimize`:
//! methods for one variable request nothing for an evaluation. scripts/check-numerical-accuracy.py checks the results.
use std::process::Command;

#[path = "support/allocation_report.rs"]
mod allocation_report;

fn output(command: &mut Command) -> String {
    let out = command.output().unwrap();
    assert!(
        out.status.success(),
        "{command:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn evaluations_request_no_storage() {
    let directory = fwp::cgen::TempDir::new("numerical-storage").unwrap();
    let requested = |name: &str, count: u128| {
        let source = directory.join(format!("{name}-{count}.fwp"));
        let text = include_str!("fixtures/numerical_storage.fwp").replace(
            "main = COUNT | SELECTED",
            &format!("main = {count} | {name}"),
        );
        std::fs::write(&source, text).unwrap();
        let executable = directory.join(format!("{name}-{count}.exe"));
        output(
            Command::new(env!("CARGO_BIN_EXE_fwp"))
                .args(["build", "-O2"])
                .arg(&source)
                .arg("-o")
                .arg(&executable),
        );
        if let Some(root) = std::env::var_os("FWP_PRNG_ARTIFACTS") {
            std::fs::create_dir_all(&root).unwrap();
            output(
                Command::new(env!("CARGO_BIN_EXE_fwp"))
                    .args(["build", "-O2", "--emit-c"])
                    .arg(&source)
                    .arg("-o")
                    .arg(std::path::Path::new(&root).join(format!("{name}-{count}.c"))),
            );
        }
        let run = Command::new(&executable)
            .env("FWP_ALLOC_STATS", "1")
            .output()
            .unwrap();
        assert!(run.status.success(), "{name}: {run:?}");
        let report = allocation_report::parse(&String::from_utf8_lossy(&run.stderr)).unwrap();
        assert_eq!(report.live, 0, "{name}: {report:?}");
        report.allocated
    };
    let mut failures = Vec::new();
    // Bytes for each additional value, point or evaluation, in thousandths. A curve
    // has two given arrays, and a spline calculates two more. An interval of the
    // adaptive method takes 42 evaluations and four numbers, in an array that
    // doubles; copies while growing add up to at most four times its final size.
    for (name, few, many, limit) in [
        ("lines", 1_000, 100_000, 0),
        ("curves", 1_000, 100_000, 0),
        ("spline", 1_000, 100_000, 32_000),
        ("monotone", 1_000, 100_000, 24_000),
        ("adaptive", 1_000, 40_000, 3_100),
        ("endpoints", 1_000, 40_000, 0),
        ("bracketed", 60, 1_000, 0),
        // Calling a function with `Dual` numbers boxes its argument and its result.
        ("newton", 60, 1_000, 64_000),
        ("minimum", 60, 1_000, 0),
        // Whole arrays of ten numbers and the tape of the function.
        ("bfgs", 20, 60, 2_000_000),
        ("system", 20, 60, 10_500_000),
        // For each step of a differential equation with 100 variables: at most 6 arrays
        // of 800 bytes for `rk4`, 16 for `adaptive`, and here 2 for `leapfrog`.
        ("rk4", 100, 300, 4_800_000),
        ("leapfrog", 100, 300, 1_600_000),
        ("ode-adaptive", 100, 300, 12_800_000),
        // Eight matrices and 32 arrays for 60 variables. Boxed `Dual` numbers exceed
        // that with 10 variables, where it would be 8,960 bytes.
        ("stiff-large", 30, 60, 245_760_000),
        ("stiff-small", 30, 60, 20_000_000),
    ] {
        let more = requested(name, many).saturating_sub(requested(name, few));
        println!("{name}: {more} bytes for {} more", many - few);
        if more > limit * (many - few) / 1000 + 4096 {
            failures.push(format!("{name}: {more} bytes for {} more", many - few));
        }
    }
    // Every evaluation requests an array of 80,000 bytes, and the rest is far smaller.
    let calls = requested("rk4-calls", 60) - requested("rk4-calls", 20);
    println!("rk4-calls: {calls} bytes for 40 more");
    if calls / 80_000 != 4 * 40 {
        failures.push(format!(
            "rk4-calls: {calls} bytes are not four evaluations a step"
        ));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
