//! CPU kernels borrow inputs and own results across allocation and worker failures.
use std::process::{Command, Output};
fn checked(command: &mut Command) -> Output {
    let output = command.output().unwrap();
    assert!(output.status.success(), "{command:?}: {output:?}");
    output
}
fn emitted(source: &str, dir: &fwp::cgen::TempDir) -> String {
    let input = dir.join("main.fwp");
    let cfile = dir.join("main.c");
    std::fs::write(&input, source).unwrap();
    checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args(["build", "--emit-c"])
            .arg(input)
            .arg("-o")
            .arg(&cfile),
    );
    std::fs::read_to_string(cfile).unwrap()
}

#[test]
fn cpu_kernel_results_preserve_values_aliases_and_release_storage() {
    let dir = fwp::cgen::TempDir::new("cpu_kernel-ownership").unwrap();
    let source = include_str!("fixtures/cpu_kernel_ownership.fwp");
    let input = dir.join("main.fwp");
    std::fs::write(&input, source).unwrap();
    let raw = checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args(["run", "--interp"])
            .env("FWP_NO_OPT", "1")
            .arg(&input),
    );
    let optimized = checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args(["run", "--interp"])
            .env_remove("FWP_NO_OPT")
            .arg(&input),
    );
    assert_eq!(
        (&raw.stdout, &raw.stderr),
        (&optimized.stdout, &optimized.stderr)
    );

    let code = emitted(source, &dir);
    for opt in ["-O1", "-O2"] {
        let binary = dir.join("cpu_kernel.exe");
        fwp::cgen::compile_c(&code, &binary, opt).unwrap();
        let native = checked(&mut Command::new(&binary));
        assert_eq!((&native.stdout, &native.stderr), (&raw.stdout, &raw.stderr));
        let start = code
            .find("static void *fwp_main_thread(void *arg) {")
            .unwrap();
        let end = start + code[start..].find("\n}\n").unwrap() + 3;
        let body = code[start..end]
                .replace(
                    "    fwp_init_consts();\n",
                    "    fwp_init_consts();\n    size_t cpu_kernel_live_bytes=fwp_heap.live;\n",
                )
                .replace(
                    "    /* Ownership observation point: before runtime teardown. */\n",
                    "    /* Ownership observation point: before runtime teardown. */\n    if(fwp_heap.live!=cpu_kernel_live_bytes) exit(248);\n",
                );
        let mut measured = code.clone();
        measured.replace_range(start..end, &body);
        fwp::cgen::compile_c(&measured, &binary, opt).unwrap();
        let native = checked(&mut Command::new(&binary));
        assert_eq!(native.stdout, raw.stdout);
    }
}

fn probe_code(code: String) -> String {
    probe_with(code, include_str!("fixtures/cpu_kernel_cleanup.c"))
}

fn probe_with(code: String, main: &str) -> String {
    let mut code = code
        .replace("#define FWP_UNWIND 0", "#define FWP_UNWIND 1")
        .replace(
            "typedef uint64_t V;",
            "typedef uint64_t V;\nstatic void kernel_allocation(void);",
        );
    for (needle, hook) in [
        (
            "static inline void *fwp_alloc_init(size_t n) {",
            " kernel_allocation();",
        ),
        (
            "static inline void *fwp_heap_alloc(size_t n, int kind) {",
            " if(kind!=0) kernel_allocation();",
        ),
    ] {
        assert_eq!(code.matches(needle).count(), 1);
        code = code.replace(needle, &format!("{needle}{hook}"));
    }
    let start = code
        .find("/* ---------------------------------------------------------------- kernels */")
        .unwrap();
    let end = start + code[start..].find("/* F64 matrix fast path:").unwrap();
    let kernel = code[start..end]
        .replace("fwp_k_malloc(", "kernel_malloc(")
        .replace("free(", "kernel_free(")
        .replace("CreateThread(", "kernel_create(")
        .replace("WaitForSingleObject(", "kernel_join(")
        .replace("pthread_create(", "kernel_create(")
        .replace("pthread_join(", "kernel_join(")
        .replace("pthread_attr_init(", "kernel_attr_init(")
        .replace("pthread_attr_setstack(", "kernel_attr_setstack(")
        .replace("pthread_attr_destroy(", "kernel_attr_destroy(");
    code.replace_range(
        start..end,
        &format!("{}\n{kernel}", include_str!("fixtures/cpu_kernel_ledger.c")),
    );
    code[..code.find("int main(").unwrap()].to_string()
        + main
}

#[test]
fn sparse_products_release_their_result_after_workers_join() {
    let dir = fwp::cgen::TempDir::new("sparse-workers").unwrap();
    let program = include_str!("fixtures/sparse_workers.fwp");
    let input = dir.join("sparse.fwp");
    std::fs::write(&input, program).unwrap();
    let reference = checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args(["run", "--interp"])
            .arg(&input),
    );
    let rows = String::from_utf8(reference.stdout.clone()).unwrap();
    assert_eq!(rows.lines().count(), 6);
    assert!(rows
        .lines()
        .all(|row| row.ends_with("True True True True True")));
    let code = emitted(program, &dir);
    let probe = probe_with(
        code.clone(),
        include_str!("fixtures/sparse_workers_cleanup.c"),
    );
    let binary = dir.join("sparse.exe");
    let omitted = |before: &str, after: &str| {
        assert_eq!(probe.matches(before).count(), 1, "{before}");
        probe.replace(before, after)
    };
    let leaked = omitted(
        "if (owner->output) fwp_rc_free_arr(owner->output);",
        "/* omitted failed output disposal */",
    );
    let unnoticed = omitted(
        "if (sparse.bad) fwp_trap(\"device: malformed sparse matrix\");",
        "/* omitted check of the workers' findings */",
    );
    for opt in ["-O1", "-O2"] {
        fwp::cgen::compile_c(&code, &binary, opt).unwrap();
        let native = checked(&mut Command::new(&binary));
        assert_eq!(native.stdout, reference.stdout, "{opt}");
        for (candidate, expected) in [(&probe, 0), (&leaked, 248), (&unnoticed, 247)] {
            fwp::cgen::compile_c(candidate, &binary, opt).unwrap();
            let output = Command::new(&binary).output().unwrap();
            assert_eq!(output.status.code(), Some(expected), "{opt}: {output:?}");
        }
    }
}

#[test]
fn kernels_release_output_and_scratch_after_workers_join() {
    let dir = fwp::cgen::TempDir::new("cpu-kernel-cleanup").unwrap();
    let program = include_str!("fixtures/cpu_kernel_ownership.fwp");

    let code = emitted(program, &dir);
    let code = probe_code(code);
    let missing_inputs = code.replace(
        "kernel_free((void *)owner->kernel.inputs);",
        "/* omitted input-table disposal */",
    );
    let missing_output = code.replace(
        "if (owner->output) fwp_rc_free_arr(owner->output);",
        "/* omitted failed output disposal */",
    );
    assert_ne!(code, missing_inputs);
    assert_ne!(code, missing_output);
    for opt in ["-O1", "-O2"] {
        for (candidate, expected) in [(&code, 0), (&missing_inputs, 248), (&missing_output, 248)] {
            let binary = dir.join("cleanup.exe");
            fwp::cgen::compile_c(candidate, &binary, opt).unwrap();
            let output = Command::new(&binary).output().unwrap();
            assert_eq!(output.status.code(), Some(expected), "{opt}: {output:?}");
            if expected == 0 && opt == "-O2" {
                if let Some(path) = std::env::var_os("FWP_KERNEL_ARTIFACTS") {
                    let path = std::path::PathBuf::from(path);
                    std::fs::create_dir_all(&path).unwrap();
                    let label = "kernel-counted";
                    std::fs::write(path.join(format!("{label}.c")), candidate).unwrap();
                    std::fs::copy(&binary, path.join(format!("{label}.exe"))).unwrap();
                    std::fs::write(path.join(format!("{label}.txt")), output.stdout).unwrap();
                    let mut command = Command::new(if cfg!(target_os = "macos") {
                        "otool"
                    } else if cfg!(windows) {
                        "llvm-objdump"
                    } else {
                        "objdump"
                    });
                    let assembly = checked(
                        command
                            .arg(if cfg!(target_os = "macos") {
                                "-tvV"
                            } else {
                                "-d"
                            })
                            .arg(&binary),
                    );
                    std::fs::write(path.join(format!("{label}.asm")), assembly.stdout).unwrap();
                }
            }
        }
    }
}

#[test]
fn compare_kernel_allocations_with_the_immutable_runtime_baseline() {
    let Some(baseline_path) = std::env::var_os("FWP_KERNEL_BASELINE") else {
        return;
    };
    let baseline = std::fs::read_to_string(baseline_path).unwrap();
    let range = |code: &str, end_marker: &str| {
        let start = code
            .find("/* ---------------------------------------------------------------- kernels */")
            .unwrap();
        let end = start + code[start..].find(end_marker).unwrap();
        start..end
    };
    let old_kernel = &baseline[range(
        &baseline,
        "/* ------------------------------------------------------------------ OpenCL",
    )];
    assert!(old_kernel.contains("double *out = (double *)fwp_k_malloc(n * sizeof(double));"));
    assert!(old_kernel.contains("memcpy(ARR(r)->d, out, n * sizeof(double));"));
    let dir = fwp::cgen::TempDir::new("cpu-kernel-baseline").unwrap();
    // Same compiled probe, inputs and accounting. Only the kernel executor is
    // replaced. Both versions use the current counted allocator.
    let mut code = emitted(include_str!("fixtures/cpu_kernel_ownership.fwp"), &dir);
    code.replace_range(range(&code, "/* F64 matrix fast path:"), old_kernel);
    let code = format!("#define KERNEL_BASELINE 1\n{}", probe_code(code));
    let binary = dir.join("baseline.exe");
    fwp::cgen::compile_c(&code, &binary, "-O2").unwrap();
    let output = checked(&mut Command::new(&binary));
    if let Some(path) = std::env::var_os("FWP_KERNEL_ARTIFACTS") {
        let path = std::path::PathBuf::from(path);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("kernel-baseline.c"), code).unwrap();
        std::fs::write(path.join("kernel-baseline-runtime.c"), baseline).unwrap();
        std::fs::write(path.join("kernel-baseline.txt"), output.stdout).unwrap();
        std::fs::copy(&binary, path.join("kernel-baseline.exe")).unwrap();
        let mut command = Command::new(if cfg!(target_os = "macos") {
            "otool"
        } else if cfg!(windows) {
            "llvm-objdump"
        } else {
            "objdump"
        });
        let assembly = checked(
            command
                .arg(if cfg!(target_os = "macos") {
                    "-tvV"
                } else {
                    "-d"
                })
                .arg(&binary),
        );
        std::fs::write(path.join("kernel-baseline.asm"), assembly.stdout).unwrap();
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn static_kernel_attribute_failures_join_started_workers() {
    let dir = fwp::cgen::TempDir::new("static-kernel-startup").unwrap();
    let source = dir.join("main.fwp");
    let cfile = dir.join("main.c");
    std::fs::write(&source, "main = ()\n").unwrap();
    checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args([
                "build",
                "--memory",
                "static",
                "--heap",
                "1M",
                "--pool",
                "8M",
                "--stack",
                "1M",
                "--tasks",
                "2",
                "--task-stack",
                "64K",
                "--threads",
                "3",
                "--emit-c",
            ])
            .arg(&source)
            .arg("-o")
            .arg(&cfile),
    );
    let code = probe_code(std::fs::read_to_string(cfile).unwrap());
    let code = code[..code.find("int main(").unwrap()].to_string()
        + include_str!("fixtures/cpu_kernel_startup.c");
    let guarded =
        "if (!status) status = kernel_create(&tids[started], &a, fwp_kjob_thread, &jobs[started]);";
    assert_eq!(code.matches(guarded).count(), 1);
    // Removing only this check uses an initialized attribute with its default
    // stack, so the detector exercises a missing error check without using an
    // invalid pthread object. The failed setup must never become a successful job.
    let missing = code.replace(guarded, guarded.strip_prefix("if (!status) ").unwrap());
    for (candidate, opt, expected) in [
        (code.as_str(), "-O0", 0),
        (code.as_str(), "-O2", 0),
        (missing.as_str(), "-O2", 247),
    ] {
        let binary = dir.join("kernel-startup.exe");
        fwp::cgen::compile_c(candidate, &binary, opt).unwrap();
        let actual = Command::new(&binary).output().unwrap();
        if let Some(path) = std::env::var_os("FWP_STARTUP_ARTIFACTS") {
            let path = std::path::PathBuf::from(path);
            std::fs::create_dir_all(&path).unwrap();
            let variant = if expected == 0 {
                "valid"
            } else {
                "missing-stack-check"
            };
            let label = format!("kernel-startup-{variant}{opt}");
            std::fs::write(path.join(format!("{label}.c")), candidate).unwrap();
            std::fs::copy(&binary, path.join(format!("{label}.exe"))).unwrap();
            std::fs::write(path.join(format!("{label}.stdout")), &actual.stdout).unwrap();
            std::fs::write(path.join(format!("{label}.stderr")), &actual.stderr).unwrap();
            std::fs::write(
                path.join(format!("{label}.status")),
                format!("{}\n", actual.status),
            )
            .unwrap();
        }
        assert_eq!(actual.status.code(), Some(expected), "{opt}: {actual:?}");
        assert!(actual.stderr.is_empty(), "{opt}: {actual:?}");
        if expected == 0 {
            assert_eq!(
                actual.stdout,
                b"static worker setup failures release attributes and join started workers\n"
            );
        }
    }
}
