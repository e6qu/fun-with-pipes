//! Storage of the `sparse` library module: a solver's steps request nothing for
//! each element. scripts/check-sparse-accuracy.py checks the results.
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
fn solver_steps_reuse_their_arrays() {
    const SIZE: u128 = 5000;
    let directory = fwp::cgen::TempDir::new("sparse-storage").unwrap();
    let requested = |name: &str, steps: u32| {
        let source = directory.join(format!("{name}-{steps}.fwp"));
        let text = include_str!("fixtures/sparse_storage.fwp")
            .replace("SIZE | SELECTED", &format!("{SIZE} | {name}"))
            .replace("STEPS", &steps.to_string());
        std::fs::write(&source, text).unwrap();
        let executable = directory.join(format!("{name}-{steps}.exe"));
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
                    .arg(std::path::Path::new(&root).join(format!("{name}-{steps}.c"))),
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
    let inputs = requested("only-inputs", 1);
    let mut failures = Vec::new();
    // Vectors of the input's length that a whole program may request. GMRES also
    // keeps one vector more than the steps between its restarts.
    for (name, steps, vectors) in [
        ("only-product", 1, 1),
        ("only-cg", 10, 9),
        ("only-gmres", 10, 18),
    ] {
        let bytes = requested(name, steps).saturating_sub(inputs);
        println!("{name}: {bytes} bytes for {steps} steps");
        let limit = 8 * vectors * SIZE + 8192;
        if bytes > limit {
            failures.push(format!("{name}: {bytes} bytes over {limit}"));
        }
    }
    // Ten more steps of conjugate gradients need at most small records.
    let more = requested("only-cg", 20).saturating_sub(requested("only-cg", 10));
    println!("ten more steps of only-cg: {more} bytes");
    if more > 4096 {
        failures.push(format!("ten more steps request {more} bytes"));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
