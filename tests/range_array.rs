//! Arrays made at once from an integer range or a written list of numbers preserve
//! values, evaluation order and ownership.
use std::process::{Command, Output};

fn checked(command: &mut Command) -> Output {
    let output = command.output().unwrap();
    assert!(output.status.success(), "{command:?}: {output:?}");
    output
}

#[test]
fn direct_range_arrays_preserve_values_and_bound_order() {
    let dir = fwp::cgen::TempDir::new("range-array").unwrap();
    let compiler = env!("CARGO_BIN_EXE_fwp");
    let cases = [
        ("values", include_str!("fixtures/range_arrays.fwp"), true, 0),
        ("bounds", "lo : () -> I64 ! {IO}\nlo = const -2 | tap (const \"lower\" | echo)\nhi : () -> I64 ! {IO}\nhi = const 3 | tap (const \"upper\" | echo)\nmain = range (lo ()) (hi ()) | array.from-list | array.to-list | echo\n", true, 0),
        ("trap", "lo : () -> I64\nlo = const 1 | div 0\nhi : () -> I64\nhi = const 9223372036854775807 | add 1\nmain = range (lo ()) (hi ()) | array.from-list | array.to-list | echo\n", true, 101),
        ("wide", "main = range -2i128 3i128 | array.from-list | array.to-list | echo\n", false, 0),
    ];
    for (name, source, eligible, status) in cases {
        let input = dir.join("main.fwp");
        std::fs::write(&input, source).unwrap();
        let raw = Command::new(compiler)
            .env("FWP_NO_OPT", "1")
            .args(["run", "--interp"])
            .arg(&input)
            .output()
            .unwrap();
        assert_eq!(raw.status.code(), Some(status), "{name}: {raw:?}");
        if name == "bounds" {
            assert!(raw.stdout.starts_with(b"lower\nupper\n"));
        }
        for fusion in ["0", "1"] {
            let interpreted = Command::new(compiler)
                .env_remove("FWP_NO_OPT")
                .env("FWP_ARRAY_FUSION", fusion)
                .args(["run", "--interp"])
                .arg(&input)
                .output()
                .unwrap();
            assert_eq!(
                (
                    &interpreted.stdout,
                    &interpreted.stderr,
                    interpreted.status.code()
                ),
                (&raw.stdout, &raw.stderr, raw.status.code()),
                "{name} interp/{fusion}"
            );

            let cfile = dir.join("main.c");
            let mut build = Command::new(compiler);
            build
                .env("FWP_ARRAY_FUSION", fusion)
                .args(["build", "--emit-c"])
                .arg(&input)
                .arg("-o")
                .arg(&cfile);
            checked(&mut build);
            let code = std::fs::read_to_string(cfile).unwrap();
            assert_eq!(
                code.contains("return fwp_p_array_range(l0, l1,"),
                eligible && fusion == "1",
                "{name}/{fusion}"
            );
            for opt in ["-O1", "-O2"] {
                let binary = dir.join("main.exe");
                fwp::cgen::compile_c(&code, &binary, opt).unwrap();
                let actual = Command::new(&binary).output().unwrap();
                assert_eq!(
                    (&actual.stdout, &actual.stderr, actual.status.code()),
                    (&raw.stdout, &raw.stderr, raw.status.code()),
                    "{name}/{fusion}/{opt}"
                );
            }
        }
    }
}

#[test]
fn written_numbers_become_an_array_without_a_list() {
    let dir = fwp::cgen::TempDir::new("written-array").unwrap();
    let compiler = env!("CARGO_BIN_EXE_fwp");
    let noisy = "noisy : I64 -> I64 ! {IO}\nnoisy = fn x -> let y = x | echo in x * 3\n";
    let long: Vec<String> = (0..17).map(|i| format!("x + {i}")).collect();
    // Each program, whether its numbers go straight into the array, and its status.
    let cases = [
        (
            "order",
            format!("{noisy}main = [noisy 1, noisy 2, noisy 3] | array.from-list | array.to-list | echo\n"),
            true,
            0,
        ),
        (
            "trap",
            format!("{noisy}main = [noisy 1, 7 / (noisy 0), noisy 3] | array.from-list | array.to-list | echo\n"),
            true,
            101,
        ),
        (
            "small",
            "f : I8 -> Array[I8]\nf = fn x -> [x, x + 1i8, x * 2i8] | array.from-list\nmain = [-3i8, 5i8] | map (f | array.to-list) | echo\n".into(),
            true,
            0,
        ),
        (
            "bits",
            "f : F64 -> Array[F64]\nf = fn x -> [x, 0.0 - x, x / 0.0] | array.from-list\nmain = [0.0, -2.5] | map (f | array.to-list | map f64.to-bits) | echo\n".into(),
            true,
            0,
        ),
        (
            "too long",
            format!("f : I64 -> Array[I64]\nf = fn x -> [{}] | array.from-list\nmain = [1, 2] | map (f | array.to-list) | echo\n", long.join(", ")),
            false,
            0,
        ),
        (
            "wide",
            "f : F128 -> Array[F128]\nf = fn x -> [x, x + x] | array.from-list\nmain = [1.5f128] | map (f | array.to-list) | echo\n".into(),
            false,
            0,
        ),
        (
            "text",
            "f : String -> Array[String]\nf = fn x -> [x, concat x x] | array.from-list\nmain = [\"a\", \"b\"] | map (f | array.to-list) | echo\n".into(),
            false,
            0,
        ),
    ];
    for (name, source, direct, status) in cases {
        let input = dir.join("main.fwp");
        std::fs::write(&input, source).unwrap();
        let raw = Command::new(compiler)
            .env("FWP_NO_OPT", "1")
            .args(["run", "--interp"])
            .arg(&input)
            .output()
            .unwrap();
        assert_eq!(raw.status.code(), Some(status), "{name}: {raw:?}");
        for fusion in ["0", "1"] {
            let interpreted = Command::new(compiler)
                .env_remove("FWP_NO_OPT")
                .env("FWP_ARRAY_FUSION", fusion)
                .args(["run", "--interp"])
                .arg(&input)
                .output()
                .unwrap();
            assert_eq!(
                (&interpreted.stdout, interpreted.status.code()),
                (&raw.stdout, raw.status.code()),
                "{name} interp/{fusion}"
            );
            let cfile = dir.join("main.c");
            checked(
                Command::new(compiler)
                    .env("FWP_ARRAY_FUSION", fusion)
                    .args(["build", "--emit-c"])
                    .arg(&input)
                    .arg("-o")
                    .arg(&cfile),
            );
            let code = std::fs::read_to_string(cfile).unwrap();
            assert_eq!(
                code.contains("/* array._of : "),
                direct && fusion == "1",
                "{name}/{fusion}"
            );
            for opt in ["-O1", "-O2"] {
                let binary = dir.join("main.exe");
                fwp::cgen::compile_c(&code, &binary, opt).unwrap();
                let actual = Command::new(&binary).output().unwrap();
                assert_eq!(
                    (&actual.stdout, actual.status.code()),
                    (&raw.stdout, raw.status.code()),
                    "{name}/{fusion}/{opt}"
                );
            }
        }
    }
}

#[test]
fn direct_range_array_has_no_per_element_heap_allocations() {
    let dir = fwp::cgen::TempDir::new("range-array-counts").unwrap();
    let compiler = env!("CARGO_BIN_EXE_fwp");
    let input = dir.join("main.fwp");
    std::fs::write(
        &input,
        "main = range 0 257 | array.from-list | hash | echo\n",
    )
    .unwrap();
    let raw = checked(
        Command::new(compiler)
            .env("FWP_NO_OPT", "1")
            .args(["run", "--interp"])
            .arg(&input),
    );

    for fusion in ["0", "1"] {
        let cfile = dir.join("main.c");
        let mut build = Command::new(compiler);
        build
            .env("FWP_ARRAY_FUSION", fusion)
            .args(["build", "--emit-c"])
            .arg(&input)
            .arg("-o")
            .arg(&cfile);
        checked(&mut build);
        let mut code = std::fs::read_to_string(cfile).unwrap();
        let marker = "static inline void *fwp_heap_alloc(size_t n, int kind) {";
        assert_eq!(code.matches(marker).count(), 1);
        code = code.replace(
            marker,
            &format!("static unsigned range_requests;\n{marker} if(kind!=0) range_requests++;"),
        );
        let initialized = "static inline void *fwp_alloc_init(size_t n) {";
        assert_eq!(code.matches(initialized).count(), 1);
        code = code.replace(initialized, &format!("{initialized} range_requests++;"));
        let start = code
            .find("static void *fwp_main_thread(void *arg) {")
            .unwrap();
        let finish = start + code[start..].find("\n}\n").unwrap() + 3;
        let body = code[start..finish].replace("    fwp_init_consts();\n",
                "    fwp_init_consts();\n    range_requests = 0; size_t range_live_bytes = fwp_heap.live;\n")
                .replace("    /* Ownership observation point: before runtime teardown. */\n",
                "    /* Ownership observation point: before runtime teardown. */\n    if(range_requests > 6 || fwp_heap.live != range_live_bytes) exit(246);\n");
        code.replace_range(start..finish, &body);
        for opt in ["-O1", "-O2"] {
            let binary = dir.join("main.exe");
            fwp::cgen::compile_c(&code, &binary, opt).unwrap();
            let actual = Command::new(&binary).output().unwrap();
            assert_eq!(
                actual.status.code(),
                Some(if fusion == "1" { 0 } else { 246 }),
                "{fusion}/{opt}: {actual:?}"
            );
            assert_eq!(actual.stdout, raw.stdout);
        }
    }
}

#[test]
fn direct_range_array_checks_storage_before_allocation_and_cleans_failure() {
    let dir = fwp::cgen::TempDir::new("range-array-cleanup").unwrap();
    let input = dir.join("main.fwp");
    std::fs::write(&input, "main = range 0 3 | array.from-list | hash | echo\n").unwrap();

    let cfile = dir.join("main.c");
    checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args(["build", "--emit-c"])
            .arg(&input)
            .arg("-o")
            .arg(&cfile),
    );
    let code = std::fs::read_to_string(cfile).unwrap();
    let start = code.find("static V fwp_p_array_range(").unwrap();
    let end = start + code[start..].find("\n}\n").unwrap() + 3;
    let helper =
        code[start..end].replace("fwp_array_typed_new(n, elem)", "range_test_new(n, elem)");
    assert_ne!(helper, code[start..end]);
    let code = code[..start].to_string()
        + "static V range_test_new(size_t, const fwp_desc *);\n"
        + &helper
        + &code[end..];
    let code = code.replace("#define FWP_UNWIND 0", "#define FWP_UNWIND 1");
    let code = code[..code.find("int main(").unwrap()].to_string()
        + include_str!("fixtures/range_array_cleanup.c");
    for opt in ["-O1", "-O2"] {
        let binary = dir.join("probe.exe");
        fwp::cgen::compile_c(&code, &binary, opt).unwrap();
        checked(&mut Command::new(&binary));
    }
}
