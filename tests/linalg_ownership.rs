//! Conjugate gradients own their temporary storage and their result.
use std::process::{Command, Output};

fn checked(command: &mut Command) -> Output {
    let result = command.output().unwrap();
    assert!(result.status.success(), "{command:?}: {result:?}");
    result
}

#[test]
fn the_solver_preserves_values_and_reclaims_scratch_and_results() {
    let dir = fwp::cgen::TempDir::new("linalg-ownership").unwrap();
    let input = dir.join("solvers.fwp");
    std::fs::write(&input, include_str!("fixtures/linalg_ownership.fwp")).unwrap();
    let reference = checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .env("FWP_NO_OPT", "1")
            .args(["run", "--interp"])
            .arg(&input),
    );

    let cfile = dir.join("counted.c");
    checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .env_remove("FWP_NO_OPT")
            .args(["build", "--emit-c"])
            .arg(&input)
            .arg("-o")
            .arg(&cfile),
    );
    let source = std::fs::read_to_string(&cfile).unwrap();
    let binary = dir.join("program.exe");
    for opt in ["-O1", "-O2"] {
        fwp::cgen::compile_c(&source, &binary, opt).unwrap();
        let output = checked(&mut Command::new(&binary));
        assert_eq!(output.stdout, reference.stdout, "{opt}");
        assert_eq!(output.stderr, reference.stderr, "{opt}");
    }
    let start = source
        .find("/* ------------------------------------------------------- linear algebra */")
        .unwrap();
    let end = start + source[start..].find("/* Borrow each input row").unwrap();
    let body = source[start..end]
        .replace(
            "owner->scratch[slot] = buffer;",
            "owner->scratch[slot] = buffer; la_event();",
        )
        .replace(
            "owner->result = r;",
            "owner->result = r; la_event();",
        );
    let measured = format!(
        "{}static void la_event(void);\n{body}{}\n{}",
        &source[..start],
        source[end..].replace(
            "int main(int argc, char **argv)",
            "int original_main(int argc, char **argv)"
        ),
        include_str!("fixtures/linalg_ownership_probe.c")
    );
    for opt in ["-O1", "-O2"] {
        fwp::cgen::compile_c(&measured, &binary, opt).unwrap();

        checked(&mut Command::new(&binary));
    }
    for (before, after, expected) in [
        (
            "if (buffer) { fwp_mem_free(buffer); }",
            "if (buffer) { }",
            222,
        ),
        (
            "if (value) { fwp_rc_free_arr(value); }",
            "if (value) { }",
            224,
        ),
    ] {
        assert_eq!(measured.matches(before).count(), 1);
        fwp::cgen::compile_c(&measured.replacen(before, after, 1), &binary, "-O2").unwrap();
        let result = Command::new(&binary).output().unwrap();
        assert_eq!(result.status.code(), Some(expected), "{before}: {result:?}");
    }
}
