//! The `linear` library module: equal bits from the interpreter and both native
//! optimization levels, and from the routines it is to replace.
//! Limits come from docs/measurements/linear-algebra.md.
use std::path::Path;
use std::process::Command;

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
    assert_eq!(lines.len(), 14, "{expected}");
    assert_eq!(lines[11..], ["False", "Some 5.0", "Some 5.0"]);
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
