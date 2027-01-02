//! List operations directly after an array, map, set or bytes read the collection
//! itself. `tests/run/collection_reads.fwp` compares their results; here they must
//! request no memory, and every owner must be released.
use std::process::{Command, Output};

#[path = "support/allocation_report.rs"]
mod allocation_report;

fn run(name: &str, program: &str) -> Output {
    let directory = fwp::cgen::TempDir::new("collection-reads").unwrap();
    let source = directory.join(format!("{name}.fwp"));
    std::fs::write(&source, program).unwrap();
    let executable = directory.join(format!("{name}.exe"));
    let built = Command::new(env!("CARGO_BIN_EXE_fwp"))
        .args(["build", "-O2"])
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{name}: {}\n{program}",
        String::from_utf8_lossy(&built.stderr)
    );
    Command::new(&executable)
        .env("FWP_ALLOC_STATS", "1")
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

/// The allocation report of a program that must succeed and release everything.
fn report(name: &str, output: &Output) -> allocation_report::AllocationReport {
    assert!(output.status.success(), "{name}: {output:?}");
    let report = allocation_report::parse(&String::from_utf8_lossy(&output.stderr))
        .unwrap_or_else(|error| panic!("{name}: {error:?} {output:?}"));
    assert_eq!(report.live, 0, "{name}");
    report
}

/// Every operation on a list of numbers made by `SOURCE`, as one number.
const NUMBERS: &str = r#"
    let xs = input
    in let a = xs | SOURCE | sum
    in let b = xs | SOURCE | count (fn x -> x > round)
    in let c = xs | SOURCE | any (fn x -> x == round) | (match True -> 1; False -> 0)
    in let d = xs | SOURCE | all (fn x -> x >= round) | (match True -> 1; False -> 0)
    in let e = xs | SOURCE | find (fn x -> x > round) | (match Some x -> x; None -> 0)
    in let f = xs | SOURCE | index-of (round + 2) | option.unwrap-or 0
    in let g = xs | SOURCE | contains round | (match True -> 1; False -> 0)
    in let h = xs | SOURCE | maximum | option.unwrap-or 0
    in let i = xs | SOURCE | minimum | option.unwrap-or 0
    in let j = xs | SOURCE | fold (fn s -> fn x -> (s + x) % 1000) round
    in a + b + c + d + e + f + g + h + i + j
"#;

const TEXTS: &str = r#"
    let xs = input
    in let b = xs | SOURCE | count (fn x -> x > "40")
    in let c = xs | SOURCE | any (fn x -> x == "7") | (match True -> 1; False -> 0)
    in let d = xs | SOURCE | all (fn x -> x >= "5") | (match True -> 1; False -> 0)
    in let e = xs | SOURCE | find (fn x -> x > "50") | (match Some x -> string.length x; None -> 0)
    in let f = xs | SOURCE | index-of "60" | option.unwrap-or 0
    in let g = xs | SOURCE | contains "nothing" | (match True -> 1; False -> 0)
    in let h = xs | SOURCE | maximum | (match Some x -> string.length x; None -> 0)
    in let i = xs | SOURCE | minimum | (match Some x -> string.length x; None -> 0)
    in let j = xs | SOURCE | fold (fn s -> fn x -> s + string.length x) round
    in b + c + d + e + f + g + h + i + j
"#;

const ENTRIES: &str = r#"
    let m = input
    in let a = m | map.to-list | count (fn (k, v) -> v > round)
    in let b = m | map.to-list | any (fn (k, v) -> v == round) | (match True -> 1; False -> 0)
    in let c = m | map.to-list | fold (fn s -> fn (k, v) -> s + v) 0
    in a + b + c
"#;

#[test]
fn reads_request_no_memory() {
    let number = "range 0 100";
    let word = "range 0 100 | map show";
    let pairs = "map (fn x -> (x, x)) | map.from-list";
    let cases = [
        (
            "array",
            "Array[I64]",
            NUMBERS,
            format!("{number} | array.from-list"),
            "array.to-list",
        ),
        (
            "set",
            "Set[I64]",
            NUMBERS,
            format!("{number} | set.from-list"),
            "set.to-list",
        ),
        (
            "keys",
            "Map[I64, I64]",
            NUMBERS,
            format!("{number} | {pairs}"),
            "map.keys",
        ),
        (
            "values",
            "Map[I64, I64]",
            NUMBERS,
            format!("{number} | {pairs}"),
            "map.values",
        ),
        (
            "text-array",
            "Array[String]",
            TEXTS,
            format!("{word} | array.from-list"),
            "array.to-list",
        ),
        (
            "text-set",
            "Set[String]",
            TEXTS,
            format!("{word} | set.from-list"),
            "set.to-list",
        ),
        (
            "text-keys",
            "Map[String, String]",
            TEXTS,
            format!("{word} | {pairs}"),
            "map.keys",
        ),
        (
            "text-values",
            "Map[String, String]",
            TEXTS,
            format!("{word} | {pairs}"),
            "map.values",
        ),
        (
            "entries",
            "Map[String, I64]",
            ENTRIES,
            format!("{number} | map (fn x -> (show x, x)) | map.from-list"),
            "map.to-list",
        ),
    ];
    for (name, ty, operations, input, source) in cases {
        let body = operations
            .replace("SOURCE", source)
            .replace("(match ", "(match\n        ")
            .replace("; ", "\n        ");
        let allocated = |rounds: usize| {
            let program = format!(
                "once : {ty} -> I64 -> I64\nonce = fn input -> fn round ->{body}\n\
                 main =\n    let input = {input}\n    in (0, 0)\n    | loop (fn (i, s) -> i == {rounds} | match\n        \
                 True -> Stop s\n        False -> Again (i + 1, (s + once input (i % 50)) % 1000003))\n    | echo\n"
            );
            report(name, &run(name, &program)).allocated
        };
        let (few, many) = (allocated(10), allocated(40));
        println!("{name}: {few} bytes for 10 rounds, {many} for 40");
        assert_eq!(few, many, "{name}");
    }
}

#[test]
fn an_array_is_built_without_a_list() {
    let allocated = |name: &str, work: &str| {
        let program = format!(
            "main =\n    () | args | length | (fn n -> array.generate (100000 + n) (fn i -> i))\n    | {work}\n    | array.length\n    | echo\n"
        );
        report(name, &run(name, &program)).allocated
    };
    let array = allocated("array", "id");
    let mapped = allocated(
        "mapped",
        "array.to-list | map (fn x -> x / 2) | array.from-list",
    );
    let twice = allocated(
        "twice",
        "array.to-list | map (fn x -> x / 2) | map (fn x -> x % 10) | array.from-list",
    );
    println!("array {array}, mapped {mapped}, mapped twice {twice}");
    assert!((mapped - array) * 100 <= array * 101, "{mapped} {array}");
    assert!((twice - array) * 100 <= array * 101, "{twice} {array}");
    // The only owner changes in place.
    let reversed = allocated("reversed", "array.reverse");
    let filtered = allocated("filtered", "array.filter (fn x -> x % 3 == 0)");
    println!("reversed {reversed}, filtered {filtered}");
    assert_eq!(reversed, array);
    assert_eq!(filtered, array);
}

/// A callback that stops early, in each kind of loop, and a cancelled task.
#[test]
fn interrupted_loops_release_their_collections() {
    let program = r#"
check : String -> String -> String ! {Error[String]}
check = fn stop -> fn x -> x == stop | match
    True -> fail x
    False -> concat "!" x

long : String -> String -> Bool ! {Error[String]}
long = fn stop -> fn x -> check stop x | string.length | gt 2

words-of : I64 -> List[String]
words-of = fn n -> range 0 n | map show

tried : String -> I64 ! {Error[String]}
tried = fn stop ->
    let xs = words-of 30 | array.from-list
    in let s = words-of 30 | set.from-list
    in let m = words-of 30 | map (fn x -> (x, concat "v" x)) | map.from-list
    in let a = xs | array.to-list | map (check stop) | array.from-list | array.length
    in let b = s | set.to-list | count (long stop)
    in let c = m | map.to-list | fold (fn s -> fn (k, v) -> s + string.length (check stop k)) 0
    in let d = m | map.values | map (check (concat "v" stop)) | length
    in let e = m | map.filter (fn k -> fn v -> long stop k) | map.size
    in let f = m | map.merge-with (fn y -> fn x -> concat y (check (concat "v" stop) x)) m | map.size
    in let g = xs | array.filter (long stop) | array.length
    in a + b + c + d + e + f + g

endless : () -> I64
endless = fn () ->
    let xs = words-of 1000 | array.from-list
    in (0, 0)
    | loop (fn (i, s) -> i < 0 | match
        True -> Stop s
        False -> Again (i + 1, (s + (xs | array.to-list | count (fn x -> x > "5"))) % 1000))

main =
    let _ = attempt tried "none" | echo
    in let _ = attempt tried "7" | echo
    in
        task.spawn endless
        | tap (const () | task.yield)
        | tap task.cancel
        | task.await
        | echo
"#;
    let output = run("interrupted", program);
    report("interrupted", &output);
    assert_eq!(text(&output.stdout), "Ok 230\nErr \"7\"\nNone\n");
    let trap = program.replace("True -> fail x", "True -> prim.trap x");
    let output = run("trapped", &trap);
    assert!(!output.status.success());
    let error = text(&output.stderr);
    assert!(error.contains("trap: 7"), "{error}");
}
