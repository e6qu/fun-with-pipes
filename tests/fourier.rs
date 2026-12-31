//! Storage and long transforms of the `fourier` library module. Limits come from
//! docs/measurements/linear-algebra.md. scripts/check-fourier-accuracy.py checks
//! the accuracy, and tests/run/fourier_bits.fwp the bits on every platform.
use std::path::Path;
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

fn build(source: &Path, executable: &Path) {
    output(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args(["build", "-O2"])
            .arg(source)
            .arg("-o")
            .arg(executable),
    );
}

#[test]
fn long_transforms_return_to_their_input() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fourier_lengths.fwp");
    let directory = fwp::cgen::TempDir::new("fourier-lengths").unwrap();
    let executable = directory.join("lengths.exe");
    build(&source, &executable);
    let errors: Vec<f64> = output(&mut Command::new(&executable))
        .lines()
        .map(|line| line.parse().unwrap())
        .collect();
    println!("65536, 65537 and 1000000 numbers: {errors:?} units");
    // Twice the limit of one transform; 65537 is a prime number.
    assert_eq!(errors.len(), 3);
    for (error, limit) in errors.iter().zip([10.0, 40.0, 10.0]) {
        assert!(*error > 0.0 && *error <= limit, "{errors:?}");
    }
}

#[test]
fn transforms_request_at_most_three_arrays_of_their_input() {
    // 2^4 * 3^2 * 5 * 7, so that every kind of step runs; its half does too.
    const SIZE: u128 = 5040;
    let directory = fwp::cgen::TempDir::new("fourier-storage").unwrap();
    let requested = |name: &str| {
        let source = directory.join(format!("{name}.fwp"));
        let text = include_str!("fixtures/fourier_storage.fwp")
            .replace("SIZE | SELECTED", &format!("{SIZE} | {name}"));
        std::fs::write(&source, text).unwrap();
        let executable = directory.join(format!("{name}.exe"));
        build(&source, &executable);
        if let Some(root) = std::env::var_os("FWP_PRNG_ARTIFACTS") {
            std::fs::create_dir_all(&root).unwrap();
            output(
                Command::new(env!("CARGO_BIN_EXE_fwp"))
                    .args(["build", "-O2", "--emit-c"])
                    .arg(&source)
                    .arg("-o")
                    .arg(Path::new(&root).join(format!("{name}.c"))),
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
    // The bytes for each number of the input: 16 for a complex one.
    for (name, input, bytes) in [
        ("forward", "complex", 16),
        ("inverse", "complex", 16),
        ("forward-real", "real", 8),
        ("inverse-real", "spectrum", 8),
    ] {
        let used =
            requested(&format!("only-{name}")).saturating_sub(requested(&format!("only-{input}")));
        println!("{name}: {used} bytes");
        let limit = 3 * bytes * SIZE + 4096;
        if used > limit {
            failures.push(format!("{name}: {used} bytes over {limit}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
