//! Fold transfers its accumulator while borrowing list elements and callbacks.
use std::path::PathBuf;
use std::process::{Command, Output};

#[path = "support/allocation_report.rs"]
mod allocation_report;
#[path = "support/record_probe.rs"]
mod record_probe;
fn checked(command: &mut Command) -> Output {
    let out = command.output().unwrap();
    assert!(
        out.status.success(),
        "{command:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}
struct Scratch(PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("fwp-fold-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn numeric_callback_inputs_preserve_order_shared_lists_and_mixed_owners() {
    let dir = Scratch::new("numeric-callback-inputs");
    let source = dir.0.join("inputs.fwp");
    std::fs::write(
        &source,
        include_str!("fixtures/numeric_callback_inputs.fwp"),
    )
    .unwrap();
    let fwp = env!("CARGO_BIN_EXE_fwp");
    let reference = checked(
        Command::new(fwp)
            .args(["run", "--interp"])
            .arg(&source)
            .env("FWP_NO_OPT", "1"),
    );
    let interpreted = checked(
        Command::new(fwp)
            .args(["run", "--interp"])
            .arg(&source)
            .env_remove("FWP_NO_OPT"),
    );
    assert_eq!(interpreted.stdout, reference.stdout);
    assert_eq!(interpreted.stderr, reference.stderr);
    for stack in ["0", "1"] {
        let cfile = dir.0.join(format!("inputs-{stack}.c"));
        checked(
            Command::new(fwp)
                .args(["build", "--memory", "dynamic", "--emit-c", "-O2"])
                .arg(&source)
                .arg("-o")
                .arg(&cfile)
                .env("FWP_STACK", stack),
        );
        let code = std::fs::read_to_string(&cfile).unwrap();
        for opt in ["-O1", "-O2"] {
            let exe = dir.0.join(format!("inputs-{stack}-{opt}.exe"));
            fwp::cgen::compile_c(&code, &exe, opt).unwrap();
            let output = checked(Command::new(&exe).env("FWP_ALLOC_STATS", "1"));
            record_probe::save(
                "numeric_callback_inputs",
                &format!("stack-{stack}-{opt}"),
                &code,
                &exe,
                &output,
            );
            assert!(
                code.contains(" : (I64, F64, I64, F64) -> Point */"),
                "nested argument must become four numeric fields"
            );
            let maps: Vec<_> = code
                .split("/* Eager packed numeric records:")
                .skip(1)
                .map(|section| section.split("\n}\n").next().unwrap())
                .collect();
            assert!(maps.len() >= 2);
            assert!(
                maps.iter()
                    .any(|body| !body.contains("fwp_args")
                        && body.contains("OBJ(arguments[0])->f[0]"))
            );
            assert!(maps.iter().any(|body| body.contains("fwp_args")
                && body.contains("OBJ(arguments[")
                && body.contains(", 1);")));
            assert_eq!(output.stdout, reference.stdout);
            let stats =
                allocation_report::parse(std::str::from_utf8(&output.stderr).unwrap()).unwrap();
            assert_eq!(stats.live, 0, "{stack}/{opt}: {stats:?}");
        }
    }
}

#[test]
fn packed_record_maps_finish_before_seed_and_fold_effects() {
    let dir = Scratch::new("packed-record-order");
    let src = dir.0.join("packed.fwp");
    std::fs::write(
        &src,
        r#"
mapped : I64 -> (I64, F64) ! {IO}
mapped = fn n -> let printed = n | echo in (n, 0.5)
paired : I64 -> I64 -> (I64, F64) ! {IO}
paired = fn y -> fn x -> let printed = (x, y) | echo in (x + y, 0.5)
seed : () -> (I64, F64) ! {IO}
seed = fn ignored -> let printed = 77 | echo in (0, 1.0)
step : (I64, F64) -> (I64, F64) -> (I64, F64) ! {IO}
step = fn (count, total) -> fn (n, value) ->
    let printed = n + 100 | echo
    in (count + n, total + value)
run : List[I64] -> (I64, F64) ! {IO}
run = fn input -> let values = map mapped input in fold step (seed ()) values
zip-run : List[I64] -> List[I64] -> (I64, F64) ! {IO}
zip-run = fn left -> fn right ->
    let values = zip-with paired left right
    in fold step (seed ()) values
input-alias : List[I64] -> ((I64, F64), List[I64]) ! {IO}
input-alias = fn input -> (run input, input)
output-alias : List[I64] -> ((I64, F64), List[(I64, F64)]) ! {IO}
output-alias = fn input ->
    let values = map mapped input
    in (fold step (seed ()) values, values)
main = [
    run [] | show,
    run [1] | show,
    run [1, 2] | show,
    zip-run [10, 20, 30] [1, 2] | show,
    zip-run [] [1, 2] | show,
    zip-run [10, 20] [] | show,
    input-alias [3, 4] | show,
    output-alias [5, 6] | show,
] | each print
"#,
    )
    .unwrap();
    let fwp = env!("CARGO_BIN_EXE_fwp");
    let reference = checked(
        Command::new(fwp)
            .args(["run", "--interp"])
            .arg(&src)
            .env("FWP_NO_OPT", "1"),
    );
    assert!(reference
        .stdout
        .starts_with(b"77\n1\n77\n101\n1\n2\n77\n101\n102\n"));
    let optimized = checked(Command::new(fwp).args(["run", "--interp"]).arg(&src));
    assert_eq!(optimized.stdout, reference.stdout);
    for stack in ["0", "1"] {
        let cfile = dir.0.join(format!("packed-{stack}.c"));
        checked(
            Command::new(fwp)
                .args(["build", "--memory", "dynamic", "--emit-c"])
                .arg(&src)
                .arg("-o")
                .arg(&cfile)
                .env("FWP_STACK", stack),
        );
        let code = std::fs::read_to_string(&cfile).unwrap();
        assert!(
            code.matches("Eager packed numeric records").count() >= 2,
            "map and zip-with must both select; stack={stack}"
        );
        assert!(code.contains("Fold after the complete packed map"));
        for opt in ["-O1", "-O2"] {
            let exe = dir.0.join(format!("packed-{stack}-{opt}.exe"));
            fwp::cgen::compile_c(&code, &exe, opt).unwrap();
            let output = checked(Command::new(&exe).env("FWP_ALLOC_STATS", "1"));
            record_probe::save(
                "packed_record_order",
                &format!("stack-{stack}-{opt}"),
                &code,
                &exe,
                &output,
            );
            assert_eq!(output.stdout, reference.stdout, "{stack}/{opt}");
            let stats =
                allocation_report::parse(std::str::from_utf8(&output.stderr).unwrap()).unwrap();
            assert_eq!(stats.live, 0, "{stack}/{opt}: {stats:?}");
        }
    }
}

#[test]
fn packed_record_selection_requires_private_numeric_values_and_known_callbacks() {
    let dir = Scratch::new("packed-record-exclusions");
    let numeric = "mapped : I64 -> (I64, F64) ! {IO}\nmapped = fn n -> let printed = n | echo in (n, 0.5)\nstep : (I64, F64) -> (I64, F64) -> (I64, F64)\nstep = fn (a, b) -> fn (c, d) -> (a + c, b + d)\n";
    let cases = [
        ("shared", format!("{numeric}export transform : List[I64] -> ((I64, F64), List[(I64, F64)]) ! {{IO}}\ntransform = fn xs -> let ys = map mapped xs in (fold step (0, 0.0) ys, ys)\n")),
        ("escaping", format!("{numeric}export transform : List[I64] -> List[(I64, F64)] ! {{IO}}\ntransform = map mapped\n")),
        ("right", format!("{numeric}export transform : List[I64] -> (I64, F64) ! {{IO}}\ntransform = fn xs -> let ys = map mapped xs in fold-right step (0, 0.0) ys\n")),
        ("dynamic-map", format!("{numeric}export transform : (I64 -> (I64, F64)) -> List[I64] -> (I64, F64)\ntransform = fn callback -> fn xs -> let ys = map callback xs in fold step (0, 0.0) ys\n")),
        ("dynamic-fold", format!("{numeric}export transform : ((I64, F64) -> (I64, F64) -> (I64, F64)) -> List[I64] -> (I64, F64) ! {{IO}}\ntransform = fn callback -> fn xs -> let ys = map mapped xs in fold callback (0, 0.0) ys\n")),
        ("captured", format!("{numeric}export transform : I64 -> List[I64] -> (I64, F64) ! {{IO}}\ntransform = fn offset -> fn xs -> let ys = map (fn n -> let printed = n | echo in (n + offset, 0.5)) xs in fold step (0, 0.0) ys\n")),
        ("managed", "mapped : I64 -> (I64, String) ! {IO}\nmapped = fn n -> let printed = n | echo in (n, show n)\nstep : (I64, String) -> (I64, String) -> (I64, String)\nstep = fn (a, b) -> fn (c, d) -> (a + c, concat b d)\nexport transform : List[I64] -> (I64, String) ! {IO}\ntransform = fn xs -> let ys = map mapped xs in fold step (0, \"\") ys\n".into()),
        ("nested", "mapped : I64 -> ((I64, I64), F64) ! {IO}\nmapped = fn n -> let printed = n | echo in ((n, n), 0.5)\nstep : ((I64, I64), F64) -> ((I64, I64), F64) -> ((I64, I64), F64)\nstep = fn ((a, b), c) -> fn ((d, e), f) -> ((a + d, b + e), c + f)\nexport transform : List[I64] -> ((I64, I64), F64) ! {IO}\ntransform = fn xs -> let ys = map mapped xs in fold step ((0, 0), 0.0) ys\n".into()),
        ("wide", "mapped : F128 -> (F128, I64) ! {IO}\nmapped = fn n -> let printed = n | echo in (n, 1)\nstep : (F128, I64) -> (F128, I64) -> (F128, I64)\nstep = fn (a, b) -> fn (c, d) -> (a + c, b + d)\nexport transform : (F128, I64) -> List[F128] -> (F128, I64) ! {IO}\ntransform = fn seed -> fn xs -> let ys = map mapped xs in fold step seed ys\n".into()),
    ];
    for (name, source) in cases {
        let input = dir.0.join(format!("{name}.fwp"));
        let cfile = dir.0.join(format!("{name}.c"));
        std::fs::write(&input, source).unwrap();
        checked(
            Command::new(env!("CARGO_BIN_EXE_fwp"))
                .args(["build", "--fn", "transform", "--emit-c"])
                .arg(&input)
                .arg("-o")
                .arg(&cfile),
        );
        let code = std::fs::read_to_string(cfile).unwrap();
        assert!(!code.contains("Eager packed numeric records"), "{name}");
        assert!(
            !code.contains("Fold after the complete packed map"),
            "{name}"
        );
    }
}

#[test]
fn numeric_record_folds_preserve_aliases_empty_inputs_and_effects() {
    let dir = Scratch::new("numeric-records");
    let src = dir.0.join("records.fwp");
    std::fs::write(
        &src,
        r#"
step : (I64, F64) -> (I64, F64) -> (I64, F64)
step = fn acc -> fn item -> ((acc | .0) + (item | .0), (acc | .1) + (item | .1))
destructured-step : (I64, F64) -> (I64, F64) -> (I64, F64)
destructured-step = fn (count, total) -> fn (n, value) -> (count + n, total + value)
scalar-step : (I64, F64) -> I64 -> (I64, F64)
scalar-step = fn acc -> fn n -> ((acc | .0) + n, (acc | .1) + 0.5)
fail-step : (I64, F64) -> I64 -> (I64, F64) ! {Error[String]}
fail-step = fn (count, total) -> fn n ->
    n == 2 | match
        True -> fail "stop"
        False -> (count + n, total + 0.5)
aliases : (I64, F64) -> List[(I64, F64)] -> ((I64, F64), (I64, F64), List[(I64, F64)])
aliases = fn seed -> fn values -> (fold step seed values, seed, values)
main =
    let n = read-all () | string.length
    in let seed = (n, 0.5)
    in [
        aliases (n, 0.5) [(1, 1.5), (2, 2.5)] | show,
        aliases (n, 0.5) [] | show,
        aliases (n, 0.5) [(3, 1.5)] | show,
        aliases seed [seed, seed] | show,
        [(1, 1.5), (2, 2.5)] | fold destructured-step (n, 0.5) | show,
        [1, 2, 3] | fold scalar-step (n, 0.5) | show,
        [1, 2, 3] | attempt (fold fail-step (n, 0.5)) | show,
    ] | each print
"#,
    )
    .unwrap();
    let fwp = env!("CARGO_BIN_EXE_fwp");
    let reference = checked(
        Command::new(fwp)
            .args(["run", "--interp"])
            .arg(&src)
            .env("FWP_NO_OPT", "1"),
    );
    let optimized = checked(Command::new(fwp).args(["run", "--interp"]).arg(&src));
    assert_eq!(optimized.stdout, reference.stdout);
    for stack in ["0", "1"] {
        let cfile = dir.0.join(format!("records-{stack}.c"));
        checked(
            Command::new(fwp)
                .args(["build", "--memory", "dynamic"])
                .arg(&src)
                .args(["--emit-c", "-o"])
                .arg(&cfile)
                .env("FWP_STACK", stack),
        );
        let code = std::fs::read_to_string(&cfile).unwrap();
        if let Some(root) = std::env::var_os("FWP_ARC_ARTIFACTS") {
            let evidence = PathBuf::from(root).join("record-ownership/record_fold_values");
            std::fs::create_dir_all(&evidence).unwrap();
            std::fs::copy(&src, evidence.join("input.fwp")).unwrap();
            std::fs::write(evidence.join(format!("stack-{stack}.c")), &code).unwrap();
        }
        // Both equivalent source forms must expose direct numeric workers.
        // Counting only the projection form would miss a destructuring regression.
        assert!(
            code.matches("Numeric record fold: one result box").count() >= 4,
            "projected/destructured tuples, scalar elements and effects need direct workers; stack={stack}"
        );
        for opt in ["-O1", "-O2"] {
            let exe = dir.0.join(format!("records-{stack}-{opt}.exe"));
            fwp::cgen::compile_c(&code, &exe, opt).unwrap();
            let out = checked(Command::new(&exe).env("FWP_ALLOC_STATS", "1"));
            record_probe::save(
                "record_fold_values",
                &format!("stack-{stack}-{opt}"),
                &code,
                &exe,
                &out,
            );
            assert_eq!(out.stdout, reference.stdout, "{stack}/{opt}");
            let stats =
                allocation_report::parse(std::str::from_utf8(&out.stderr).unwrap()).unwrap();
            assert_eq!(stats.live, 0, "{stack}/{opt}: {stats:?}");
        }
    }
}

/// The state of these folds is a record that owns arrays or text.
#[test]
fn owned_record_folds_keep_aliases_and_allocate_no_record_for_a_step() {
    let dir = Scratch::new("owned-records");
    let src = dir.0.join("owned.fwp");
    std::fs::write(
        &src,
        r#"
State = { counts: Array[I64], steps: I64, last: String, unused: Array[I64] }
start : I64 -> State
start = fn n -> { counts = array.make 4 n, steps = 0, last = "none", unused = array.make 2 n }
count : State -> I64 -> State
count = fn { counts, steps, last, unused } -> fn n ->
    let old = counts | array.get (n % 4) | option.unwrap-or 0
    in let counts = counts | array.set (n % 4) (old + 1) | option.unwrap-or (array.make 0 0)
    in { counts = counts, steps = steps + 1, last = last, unused = unused }
name : State -> String -> State
name = fn { counts, steps, unused } -> fn text ->
    { counts = counts, steps = steps + 1, last = text, unused = unused }
stop : State -> I64 -> State ! {Error[String]}
stop = fn state -> fn n -> n == 3 | match
    True -> fail (state | .last)
    False -> count state n
values : State -> (List[I64], I64, String, List[I64])
values = fn { counts, steps, last, unused } ->
    (counts | array.to-list, steps, last, unused | array.to-list)
main =
    let n = read-all () | string.length
    in let seed = start n
    in let many = range 0 1000 | map (rem 7)
    in let words = [1, 2, 3] | map show
    in [
        many | fold count seed | values | show,
        many | fold count (start n) | values | show,
        words | fold name seed | values | show,
        words | show,
        [] | fold count seed | values | show,
        [1, 2] | attempt (fold stop seed) | result.map values | show,
        [1, 3, 2] | attempt (fold stop seed) | result.map values | show,
        seed | values | show,
    ] | each print
"#,
    )
    .unwrap();
    let fwp = env!("CARGO_BIN_EXE_fwp");
    let reference = checked(
        Command::new(fwp)
            .args(["run", "--interp"])
            .arg(&src)
            .env("FWP_NO_OPT", "1"),
    );
    let cfile = dir.0.join("owned.c");
    checked(
        Command::new(fwp)
            .arg("build")
            .arg(&src)
            .args(["--emit-c", "-o"])
            .arg(&cfile),
    );
    let code = std::fs::read_to_string(&cfile).unwrap();
    let folds: Vec<&str> = code
        .split("static V fwp_owned_record_fold")
        .skip(1)
        .map(|text| text.split("\n}\n").next().unwrap())
        .filter(|text| text.contains("while (xs)"))
        .collect();
    assert!(folds.len() >= 3, "{}", folds.len());
    for fold in folds {
        let (_, steps) = fold.split_once("while (xs)").unwrap();
        let (steps, _) = steps.split_once("    }\n").unwrap();
        assert!(!steps.contains("fwp_record("), "{steps}");
    }
    for opt in ["-O1", "-O2"] {
        let exe = dir.0.join(format!("owned{opt}.exe"));
        fwp::cgen::compile_c(&code, &exe, opt).unwrap();
        let out = checked(Command::new(&exe).env("FWP_ALLOC_STATS", "1"));
        assert_eq!(out.stdout, reference.stdout, "{opt}");
        let stats = allocation_report::parse(std::str::from_utf8(&out.stderr).unwrap()).unwrap();
        assert_eq!(stats.live, 0, "{opt}: {stats:?}");
    }
}

#[test]
fn numeric_record_folds_allocate_only_the_final_result() {
    let dir = Scratch::new("record-counts");
    let input = dir.0.join("point.fwp");
    let cfile = dir.0.join("point.c");
    std::fs::write(&input, r#"
Point = {index: I64, value: F64}
step : Point -> Point -> Point
step = fn {index = count, value = total} -> fn {index = n, value = amount} -> Point {index = count + n, value = total + amount}
export transform : Point -> List[Point] -> Point
transform = fold step
"#).unwrap();
    checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args([
                "build",
                "--fn",
                "transform",
                "--memory",
                "dynamic",
                "--emit-c",
            ])
            .arg(&input)
            .arg("-o")
            .arg(&cfile),
    );
    let code = std::fs::read_to_string(cfile).unwrap();
    let helper_start = code.find("static V fwp_record_fold").unwrap();
    let helper = code[helper_start..]
        .split('(')
        .next()
        .unwrap()
        .strip_prefix("static V ")
        .unwrap();
    let drop_name = |ty: &str| {
        let start = code
            .find(&format!("/* {ty} */\nstatic void fwp_drop"))
            .unwrap();
        code[start..]
            .split("static void ")
            .nth(1)
            .unwrap()
            .split('(')
            .next()
            .unwrap()
    };
    let point_drop = drop_name("Point");
    let probe = include_str!("fixtures/record_fold_counts.c")
        .replace("RECORD_FOLD", helper)
        .replace("DROP_POINT", point_drop)
        .replace("DROP_LIST", drop_name("List[Point]"));
    let mut prefix = code[..code.find("int main(").unwrap()].replace("typedef uint64_t V;",
        "typedef uint64_t V;\nstatic uint64_t record_fold_allocations, record_fold_bytes, record_fold_retains;");
    for marker in [
        "static inline void *fwp_heap_alloc(size_t n, int kind) {",
        "static inline void *fwp_alloc_init(size_t n) {",
    ] {
        assert_eq!(prefix.matches(marker).count(), 1);
        let condition = if marker.contains("int kind") {
            "if (kind != 0) "
        } else {
            ""
        };
        prefix = prefix.replace(
            marker,
            &format!("{marker}\n{condition}{{record_fold_allocations++; record_fold_bytes += n;}}"),
        );
    }
    let retain = "static inline void fwp_rc_dup(V v) {\n    uint8_t *c = fwp_rc_slot(v);\n    if (c && *c) {";
    assert_eq!(prefix.matches(retain).count(), 1);
    prefix = prefix.replace(retain, &format!("{retain}\nrecord_fold_retains++;"));
    let normal = format!("{prefix}\n{probe}");
    let missing_result = normal.replace(&format!("{point_drop}(result);"), ";");
    let missing_seed = normal.replace(
        &format!("    {point_drop}(z);\n    while (xs)"),
        "    while (xs)",
    );
    assert_ne!(normal, missing_result);
    assert_ne!(normal, missing_seed);
    for opt in ["-O1", "-O2"] {
        for (name, source, expected) in [
            ("ordinary", &normal, 0),
            ("missing-result", &missing_result, 90),
            ("missing-seed", &missing_seed, 90),
        ] {
            let exe = dir.0.join(format!("{name}-{opt}.exe"));
            fwp::cgen::compile_c(source, &exe, opt).unwrap();
            let output = Command::new(&exe).output().unwrap();
            record_probe::save(
                "record_fold",
                &format!("{name}-{opt}"),
                source,
                &exe,
                &output,
            );
            assert_eq!(
                output.status.code(),
                Some(expected),
                "{name}/{opt}: {output:?}"
            );
        }
    }
}
#[test]
fn record_fold_selection_excludes_owned_fields_and_other_calling_conventions() {
    let dir = Scratch::new("record-exclusions");
    let cases = [
        ("managed", "step : (I64, String) -> I64 -> (I64, String)\nstep = fn acc -> fn value -> ((acc | .0) + value, acc | .1)\nexport transform : (I64, String) -> List[I64] -> (I64, String)\ntransform = fold step\n"),
        ("nested", "step : ((I64, I64), F64) -> I64 -> ((I64, I64), F64)\nstep = fn acc -> fn value -> (((acc | .0 | .0) + value, (acc | .0 | .1) + 1), acc | .1)\nexport transform : ((I64, I64), F64) -> List[I64] -> ((I64, I64), F64)\ntransform = fold step\n"),
        ("wide", "step : (F128, I64) -> I64 -> (F128, I64)\nstep = fn acc -> fn n -> (acc | .0, (acc | .1) + n)\nexport transform : (F128, I64) -> List[I64] -> (F128, I64)\ntransform = fold step\n"),
        ("whole-value", "step : (I64, F64) -> I64 -> (I64, F64)\nstep = const\nexport transform : (I64, F64) -> List[I64] -> (I64, F64)\ntransform = fold step\n"),
        ("right", "step : I64 -> (I64, F64) -> (I64, F64)\nstep = fn n -> fn acc -> ((acc | .0) + n, (acc | .1) + 0.5)\nexport transform : (I64, F64) -> List[I64] -> (I64, F64)\ntransform = fold-right step\n"),
        ("captured", "step : I64 -> (I64, F64) -> I64 -> (I64, F64)\nstep = fn offset -> fn acc -> fn n -> ((acc | .0) + n + offset, (acc | .1) + 0.5)\nexport transform : I64 -> (I64, F64) -> List[I64] -> (I64, F64)\ntransform = step | fold\n"),
        ("dynamic", "export transform : ((I64, F64) -> I64 -> (I64, F64)) -> (I64, F64) -> List[I64] -> (I64, F64)\ntransform = fold\n"),
    ];
    for (name, source) in cases {
        let input = dir.0.join(format!("{name}.fwp"));
        let cfile = dir.0.join(format!("{name}.c"));
        std::fs::write(&input, source).unwrap();
        checked(
            Command::new(env!("CARGO_BIN_EXE_fwp"))
                .args(["build", "--fn", "transform", "--emit-c"])
                .arg(&input)
                .arg("-o")
                .arg(&cfile),
        );
        let code = std::fs::read_to_string(cfile).unwrap();
        assert!(
            !code.contains("Numeric record fold: one result box"),
            "{name}"
        );
    }
}

#[test]
fn accumulator_input_and_capture_aliases_preserve_values() {
    let dir = Scratch::new("aliases");
    let src = dir.0.join("aliases.fwp");
    std::fs::write(
        &src,
        r#"
choose : I64 -> (String -> String -> String)
choose = if (rem 2 | eq 0)
    (const concat)
    (const (flip concat))
three : String -> String -> String -> String
three = curry3 (fork concat .0 (fork concat .1 .2))
keep : String -> (String, String)
keep = both (flip (fold concat) ["a", "b"]) id
function-step : (String -> String) -> String -> (String -> String)
function-step = curry (fork const .0 .1)
use-functions : List[String] -> (String, String)
use-functions = fold function-step (concat "kept") | both (apply "!") (apply "?")
main = [
    ["a", "b", "c"] | both (fold concat "seed") id | echo,
    ["a", "b", "c"] | both (fold const "seed") id | echo,
    ["a", "b", "c"] | both (fold (flip const) "seed") id | echo,
    ["a", "b", "c"] | fold (3 | choose) "seed" | echo,
    ["a", "b", "c"] | fold (4 | choose) "seed" | echo,
    ["a", "b"] | fold (three "prefix") "seed" | echo,
    [] | fold concat "empty" | echo,
    [1, 2, 3] | fold add 7 | echo,
    ["a", "b"] | use-functions | echo,
    read-all () | concat "input" | keep | echo,
] | ignore
"#,
    )
    .unwrap();
    let fwp = env!("CARGO_BIN_EXE_fwp");
    let reference = checked(
        Command::new(fwp)
            .args(["run", "--interp"])
            .arg(&src)
            .env("FWP_NO_OPT", "1"),
    );
    for opt in ["-O1", "-O2"] {
        for stack in ["0", "1"] {
            let exe = dir.0.join(format!("aliases{opt}-{stack}"));
            checked(
                Command::new(fwp)
                    .args(["build"])
                    .arg(&src)
                    .args([opt, "-o"])
                    .arg(&exe)
                    .env("FWP_STACK", stack),
            );

            let out = checked(&mut Command::new(&exe));
            assert_eq!(out.stdout, reference.stdout, "{opt}, stack {stack}");
        }
    }
}
#[test]
fn folded_accumulators_are_released_without_tracing() {
    let dir = Scratch::new("counts");
    let src = dir.0.join("loop.fwp");
    std::fs::write(
        &src,
        r#"
choose : I64 -> (String -> String -> String)
choose = if (rem 2 | eq 0)
    (const concat)
    (const (flip concat))
size : I64 -> I64
size = choose | flip fold "seed" | apply ["a", "b", "c"] | string.length
step : (I64, I64) -> Step[(I64, I64), I64]
step = if (.0 | eq 0) (.1 | Stop)
    (make { 0 = .0 | sub 1, 1 = fork add .1 (.0 | size) } | Again)
main = (10000, 0) | loop step | echo
"#,
    )
    .unwrap();
    let fwp = env!("CARGO_BIN_EXE_fwp");
    let reference = checked(
        Command::new(fwp)
            .args(["run", "--interp"])
            .arg(&src)
            .env("FWP_NO_OPT", "1"),
    );
    let emitted = dir.0.join("loop.c");
    checked(
        Command::new(fwp)
            .args(["build"])
            .arg(&src)
            .args(["--emit-c", "-o"])
            .arg(&emitted)
            .env("FWP_STACK", "0"),
    );
    let owned = std::fs::read_to_string(emitted).unwrap();
    let start = owned.find("static V fwp_p_fold_own(").unwrap();
    let end = start + owned[start..].find("\n}\n").unwrap();
    let callback = "z = fwp_apply_borrowed_prefix(f, 2, args, 1);";
    assert_eq!(owned[start..end].matches(callback).count(), 1);
    let mut retained = owned.clone();
    retained.replace_range(
        start..end,
        &owned[start..end].replace(callback, &format!("{callback} fwp_rc_dup(z);")),
    );
    // Captured HOFs also transfer accumulators through the owned entry.
    retained = retained
        .lines()
        .map(|line| {
            let trimmed = line.trim();
            if let Some(call) = trimmed
                .strip_prefix("z = ")
                .and_then(|s| s.strip_suffix(';'))
            {
                if call.starts_with("fwp_owned_entry") || call.starts_with("fwp_borrowed_fold") {
                    let indent = &line[..line.len() - line.trim_start().len()];
                    return format!("{indent}z = {call}; fwp_rc_dup(z);");
                }
            }
            line.to_string()
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut freed = Vec::new();
    for (name, code) in [("retained", &retained), ("owned", &owned)] {
        let exe = dir.0.join(name);
        fwp::cgen::compile_c(code, &exe, "-O1").unwrap();
        let out = checked(Command::new(&exe).env("FWP_ALLOC_STATS", "1"));
        assert_eq!(out.stdout, reference.stdout);
        let stats = String::from_utf8_lossy(&out.stderr);

        let report = allocation_report::parse(&stats).expect("allocation report");
        if name == "owned" {
            assert_eq!(report.live, 0, "{name}: {report:?}");
        } else {
            assert!(
                report.live > 0,
                "ineffective retained-owner control: {name}: {report:?}"
            );
        }
        freed.push(report.released as f64 / 1_048_576.0);
    }
    eprintln!("fold MiB freed by counts: {freed:?}");
    assert!(freed[1] > freed[0] + 0.3, "{freed:?}");
}

#[test]
fn known_fold_callbacks_borrow_captures_and_elements_without_retain_traffic() {
    let dir = Scratch::new("borrowed-parameters");
    let fwp = env!("CARGO_BIN_EXE_fwp");
    for (fold, ty, body) in [
        (
            "fold",
            "String -> I64 -> String -> I64",
            "if (fork eq .0 .2) (.1 | add 1) .1",
        ),
        (
            "fold-right",
            "String -> String -> I64 -> I64",
            "if (fork eq .0 .1) (.2 | add 1) .2",
        ),
    ] {
        let source = dir.0.join(format!("{fold}.fwp"));
        // Heap strings prevent literal constants from hiding reference traffic.
        // The callback only compares its capture/element and updates an integer.
        std::fs::write(&source, format!(r#"step : {ty}
step = curry3 ({body})
count : String -> List[String] -> I64
count = step | flip {fold} 0
main = (read-all () | concat "needle!", ["needle", "skip"] | map (concat "!")) | uncurry count | echo
"#)).unwrap();
        let reference = checked(
            Command::new(fwp)
                .args(["run", "--interp"])
                .arg(&source)
                .env("FWP_NO_OPT", "1"),
        );
        assert_eq!(reference.stdout, b"1\n");
        for stack in ["0", "1"] {
            let cfile = dir.0.join(format!("{fold}-{stack}.c"));
            checked(
                Command::new(fwp)
                    .args(["build"])
                    .arg(&source)
                    .args(["--emit-c", "-o"])
                    .arg(&cfile)
                    .env("FWP_STACK", stack),
            );
            let emitted = std::fs::read_to_string(cfile).unwrap();
            assert_eq!(
                emitted.contains("/* direct callback captures without a closure */"),
                stack == "1",
                "{fold}/{stack}: callback representation"
            );
            let helpers: Vec<_> = emitted
                .lines()
                .filter_map(|line| {
                    line.strip_prefix("static V fwp_borrowed_fold")
                        .filter(|line| line.ends_with('{'))
                        .map(|line| line.split('(').next().unwrap())
                })
                .collect();
            assert!(
                !helpers.is_empty(),
                "{fold}: no callback body with borrowed parameters"
            );
            let retain = "static inline void fwp_rc_dup(V v) {\n    uint8_t *c = fwp_rc_slot(v);\n    if (c && *c) {";
            assert_eq!(emitted.matches(retain).count(), 1);
            let runtime = emitted
                .replace(
                    retain,
                    &format!("{retain}\n        if (probe_active) probe_retains++;"),
                )
                .replace(
                    "int main(int argc, char **argv)",
                    "int original_main(int argc, char **argv)",
                );
            for broken in [false, true] {
                let mut runtime = runtime.clone();
                for id in &helpers {
                    let call = format!("z = fwp_borrowed_fold{id}(args);");
                    assert_eq!(runtime.matches(&call).count(), 1);
                    let extra = if broken {
                        "fwp_rc_dup(args[0]); fwp_rc_drop(args[0]);"
                    } else {
                        ""
                    };
                    runtime = runtime.replace(&call, &format!("probe_retains=0; probe_active=1; {extra} {call} probe_active=0; if(probe_retains)_Exit(88); probe_calls++;"));
                }
                let code = format!("static unsigned probe_active,probe_retains,probe_calls;\n{runtime}\nint main(int argc,char **argv){{int status=original_main(argc,argv);if(!status && probe_calls!=2)return 89;return status;}}\n");
                for opt in ["-O1", "-O2"] {
                    let exe = dir
                        .0
                        .join(format!("borrowed-{fold}-{stack}-{broken}{opt}.exe"));
                    fwp::cgen::compile_c(&code, &exe, opt).unwrap();
                    let artifacts =
                        std::env::var_os("FWP_CALLBACK_CAPTURE_ARTIFACTS").map(PathBuf::from);
                    let stem = format!("{fold}-{stack}-{broken}{opt}");
                    if let Some(path) = &artifacts {
                        std::fs::create_dir_all(path).unwrap();
                        std::fs::write(path.join(format!("{stem}.c")), &code).unwrap();
                        std::fs::copy(&exe, path.join(format!("{stem}.exe"))).unwrap();
                    }

                    let output = Command::new(&exe).output().unwrap();
                    assert_eq!(
                        output.status.code(),
                        Some(if broken { 88 } else { 0 }),
                        "{fold}/{stack}/{opt}/broken={broken}: {output:?}"
                    );
                    if !broken {
                        assert_eq!(output.stdout, reference.stdout);
                    }
                    if let Some(path) = &artifacts {
                        std::fs::write(path.join(format!("{stem}.stdout")), &output.stdout)
                            .unwrap();
                        std::fs::write(path.join(format!("{stem}.stderr")), &output.stderr)
                            .unwrap();
                        std::fs::write(
                            path.join(format!("{stem}.status")),
                            format!("{:?}\n", output.status.code()),
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
}
