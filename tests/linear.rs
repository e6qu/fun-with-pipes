//! The `linear` library module: equal bits from the interpreter and both native
//! optimization levels. tests/run/linear_bits.fwp compares bits with C.
//! Limits come from docs/measurements/linear-algebra.md.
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

#[test]
fn factorizations_agree_in_every_engine() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/linear_values.fwp");
    let fwp = env!("CARGO_BIN_EXE_fwp");
    let expected = output(Command::new(fwp).args(["run", "--interp"]).arg(&source));
    assert!(!expected.contains("different"), "{expected}");
    let lines: Vec<&str> = expected.lines().collect();
    assert_eq!(lines.len(), 48, "{expected}");
    assert!(
        !lines[..20].iter().any(|line| line.contains("none")),
        "{expected}"
    );
    let triangle = "Some (Matrix {cols = 2, data = array[2.0, 0.0, 1.0, 2.0], rows = 2})";
    assert_eq!(
        lines[21..29],
        [
            "False",
            "Some 5.0",
            "Some 5.0",
            triangle,
            "None",
            triangle,
            triangle,
            "Some 0.25",
        ]
    );
    for line in &lines[29..34] {
        assert!(line.starts_with("True "), "q r differs from a: {line}");
    }
    assert_eq!(
        lines[34..37],
        ["Some [1000.0, 2000.0]", "None", "Some (-1.0)"],
        "least squares"
    );
    assert!(!lines[37..47].contains(&"none"), "no inverse: {expected}");
    assert_eq!(lines[47], "Some (-0.0625)", "derivative of an inverse");
    let directory = fwp::cgen::TempDir::new("linear").unwrap();
    // Row updates of F64 and F32 matrices check once for each row.
    let generated = directory.join("linear.c");
    output(
        Command::new(fwp)
            .args(["build", "--emit-c"])
            .arg(&source)
            .arg("-o")
            .arg(&generated),
    );
    let generated = std::fs::read_to_string(&generated).unwrap();
    let direct = generated.matches("/* direct numeric array update;").count();
    assert!(direct >= 2, "{direct} direct row updates");
    // So do the sums of products in Cholesky and in solving.
    let sums = generated
        .matches("/* direct numeric fold over two ranges;")
        .count();
    assert!(sums >= 2, "{sums} direct sums of products");
    // No F64 operation on ranges calls its function through a closure.
    for operation in [
        "/* array.update-from : (F64 -> F64 -> F64) ->",
        "/* array.fold-pairs : (F64 -> F64 -> F64 -> F64) ->",
    ] {
        let (_, definition) = generated.split_once(operation).unwrap();
        let (_, name) = definition.split_once("static V ").unwrap();
        let call = format!("= {}(", name.split('(').next().unwrap());
        assert!(!generated.contains(&call), "{operation} through a closure");
    }
    // And look up the owner of the matrix once for each column, not each row:
    // the definition in the runtime and at least the F64 and F32 loops.
    let known = generated.matches("fwp_array_set_known(").count();
    assert!(known > 2, "{known} writes to an array the loop owns");
    // Nested matches in a step must not hide its results: such a loop would
    // allocate its state for every element.
    assert!(
        !generated.contains("V step = fwp_owned_entry"),
        "a loop calls its step as a function value"
    );
    for level in ["-O1", "-O2"] {
        let executable = directory.join(format!("linear{level}.exe"));
        output(
            Command::new(fwp)
                .args(["build", level])
                .arg(&source)
                .arg("-o")
                .arg(&executable),
        );
        assert_eq!(output(&mut Command::new(&executable)), expected, "{level}");
    }
}

#[test]
fn factorizations_allocate_results_and_vectors_only() {
    const SIZE: u128 = 200;
    let directory = fwp::cgen::TempDir::new("linear-storage").unwrap();
    let requested = |name: &str| {
        let source = directory.join(format!("{name}.fwp"));
        let text = include_str!("fixtures/linear_storage.fwp")
            .replace("SIZE | SELECTED", &format!("{SIZE} | {name}"));
        std::fs::write(&source, text).unwrap();
        let executable = directory.join(format!("{name}.exe"));
        output(
            Command::new(env!("CARGO_BIN_EXE_fwp"))
                .args(["build", "-O2"])
                .arg(&source)
                .arg("-o")
                .arg(&executable),
        );
        let run = Command::new(&executable)
            .env("FWP_ALLOC_STATS", "1")
            .output()
            .unwrap();
        assert!(run.status.success(), "{name}: {run:?}");
        let report = allocation_report::parse(&String::from_utf8_lossy(&run.stderr)).unwrap();
        assert_eq!(report.live, 0, "{name}: {report:?}");
        report.allocated
    };
    // Every program makes one matrix. Beyond it, a routine may request its
    // result arrays, four vectors, and small records of a fixed size.
    let matrix_only = requested("only-matrix");
    let mut failures = Vec::new();
    for (name, matrices, vectors) in [
        ("lu", 1, 0),
        ("inverse", 2, 0),
        ("cholesky", 1, 0),
        ("qr", 2, 0),
        ("orthogonal", 2, 0),
        // One more result: the order of the columns.
        ("qr-pivoted", 2, 1),
        ("eigen-symmetric", 1, 1),
        // Two results; the contract allows two more.
        ("svd", 4, 1),
        // Real and imaginary parts are two; the contract allows two more.
        ("eigen", 4, 2),
    ] {
        let bytes = requested(&format!("only-{name}")).saturating_sub(matrix_only);
        println!("{name}: {bytes} bytes");
        let limit = 8 * (matrices * SIZE * SIZE + (vectors + 4) * SIZE) + 4096;
        if bytes > limit {
            failures.push(format!("{name}: {bytes} bytes over {limit}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
