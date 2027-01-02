//! The library modules `deque` and `priority-queue`. `tests/run/queues_model.fwp`
//! compares random operations with a list and a sorted set; here the same program
//! runs with changed copies of the modules. Steps must not request memory, and
//! every owner must be released.
use std::process::{Command, Output};

#[path = "support/allocation_report.rs"]
mod allocation_report;

const DEQUE: &str = include_str!("../lib/deque.fwp");
const PRIORITY_QUEUE: &str = include_str!("../lib/priority-queue.fwp");
const MODEL: &str = include_str!("run/queues_model.fwp");

/// Builds `program` next to the given versions of the modules and runs it.
fn run(name: &str, deque: &str, priority_queue: &str, program: &str) -> Output {
    let directory = fwp::cgen::TempDir::new("queues").unwrap();
    std::fs::write(directory.join("ends.fwp"), deque).unwrap();
    std::fs::write(directory.join("smallest.fwp"), priority_queue).unwrap();
    let source = directory.join(format!("{name}.fwp"));
    let program = program
        .replace("import deque", "import ends")
        .replace("deque.", "ends.")
        .replace("import priority-queue", "import smallest")
        .replace("priority-queue.", "smallest.");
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
        "{name}: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    Command::new(&executable)
        .env("FWP_ALLOC_STATS", "1")
        .output()
        .unwrap()
}

fn replaced(module: &str, from: &str, to: &str) -> String {
    assert_eq!(module.matches(from).count(), 1, "{from}");
    module.replace(from, to)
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

#[test]
fn taking_all_of_the_other_side_gives_the_same_elements() {
    let deque = replaced(DEQUE, "(count + 1) / 2", "count");
    let output = run("whole", &deque, PRIORITY_QUEUE, MODEL);
    report("whole", &output);
    assert_eq!(
        text(&output.stdout),
        include_str!("run/queues_model.out").replace("\r\n", "\n")
    );
}

#[test]
fn the_model_detects_a_heap_that_compares_one_child() {
    let heap = replaced(
        PRIORITY_QUEUE,
        "real._at (left + 1) priorities < real._at left priorities",
        "False",
    );
    let output = run("one-child", DEQUE, &heap, MODEL);
    assert!(!output.status.success(), "{output:?}");
    let error = text(&output.stderr);
    assert!(error.contains("trap: "), "{error}");
}

#[test]
fn the_model_detects_an_element_lost_by_halving() {
    let deque = replaced(
        DEQUE,
        "array.truncate (count - half)",
        "array.truncate (half - 1)",
    );
    let output = run("lost", &deque, PRIORITY_QUEUE, MODEL);
    assert!(!output.status.success(), "{output:?}");
    let error = text(&output.stderr);
    assert!(error.contains("trap: "), "{error}");
}

/// Two steps in each iteration, one written in the loop and one in a function,
/// while 100 elements are held.
const DEQUE_STEPS: &str = r#"
import deque

step : I64 -> deque.Deque[I64] -> Option[(I64, deque.Deque[I64])]
step = fn i -> deque.push-back i | deque.pop-front

main =
    (0, 0, range 0 100 | deque.from-list)
    | loop (fn (i, sum, q) -> i == STEPS | match
        True -> Stop sum
        False -> q | deque.push-front i | deque.pop-back | match
            None -> Stop (0 - 1)
            Some (x, q) -> q | step i | match
                None -> Stop (0 - 2)
                Some (y, q) -> Again (i + 1, sum + x - y, q))
    | echo
"#;

const PRIORITY_QUEUE_STEPS: &str = r#"
import priority-queue

step : I64 -> priority-queue.PriorityQueue[I64, I64] -> Option[((I64, I64), priority-queue.PriorityQueue[I64, I64])]
step = fn i -> priority-queue.push (i * 7919 % 1000) i | priority-queue.pop

main =
    (0, 0, range 0 100 | map (fn i -> (i, i)) | priority-queue.from-list)
    | loop (fn (i, sum, q) -> i == STEPS | match
        True -> Stop sum
        False -> q | priority-queue.push (i * 31 % 1000) i | priority-queue.pop | match
            None -> Stop (0 - 1)
            Some ((p, x), q) -> q | step i | match
                None -> Stop (0 - 2)
                Some ((r, y), q) -> Again (i + 1, sum + p + x + y, q))
    | echo
"#;

/// The number of steps is a captured value, and the result has the whole queue.
const CAPTURED_STEPS: &str = r#"
import deque

steps-of : I64 -> (I64, deque.Deque[I64]) -> (I64, deque.Deque[I64])
steps-of = fn steps -> fn (sum, q) ->
    (0, sum, q)
    | loop (fn (i, sum, q) -> i == steps | match
        True -> Stop (sum, q)
        False -> q | deque.pop-front | match
            None -> Stop (sum, deque.empty)
            Some (x, q) -> Again (i + 1, sum + x, q | deque.push-back i))

main =
    (0, range 0 100 | deque.from-list)
    | steps-of (() | args | length | add STEPS)
    | (fn (sum, q) -> (sum, deque.size q))
    | echo
"#;

#[test]
fn steps_request_no_memory() {
    for (name, program) in [
        ("deque-steps", DEQUE_STEPS),
        ("priority-queue-steps", PRIORITY_QUEUE_STEPS),
        ("captured-steps", CAPTURED_STEPS),
    ] {
        let allocated = |steps: &str| {
            let program = program.replace("STEPS", steps);
            let output = run(name, DEQUE, PRIORITY_QUEUE, &program);
            report(name, &output).allocated
        };
        let (few, many) = (allocated("10000"), allocated("30000"));
        println!("{name}: {few} bytes for 10,000 iterations, {many} for 30,000");
        assert_eq!(few, many, "{name}");
    }
}

#[test]
fn adding_a_million_numbers_needs_little_memory() {
    for (name, limit, import, empty, push) in [
        ("deque", 32, "deque", "deque.empty", "deque.push-back i"),
        (
            "priority-queue",
            64,
            "priority-queue",
            "priority-queue.empty",
            "priority-queue.push (i * 7919 % 1000003) i",
        ),
    ] {
        let program = format!(
            "import {import}\n\nmain =\n    (0, {empty})\n    | loop (fn (i, q) -> i == 1000000 | match\n        \
             True -> Stop q\n        False -> Again (i + 1, q | {push}))\n    | {import}.size\n    | echo\n"
        );
        let output = run(name, DEQUE, PRIORITY_QUEUE, &program);
        let peak = report(name, &output).peak_live;
        assert_eq!(text(&output.stdout), "1000000\n");
        println!("{name}: {peak} peak live bytes for 1,000,000 elements");
        assert!(peak <= limit * 1_000_000, "{name}: {peak}");
    }
}

/// Each element is an array of 80,000 bytes; about three are held at a time.
#[test]
fn removed_elements_are_released_at_once() {
    let program = r#"
import deque
import priority-queue

big : I64 -> Array[I64]
big = array.make 10000

main =
    let start = range 0 3 | map big
    in let q =
        (0, start | deque.from-list)
        | loop (fn (i, q) -> i == 200 | match
            True -> Stop q
            False -> q | deque.push-back (big i) | deque.pop-front | match
                None -> Stop q
                Some (x, q) -> Again (i + 1, q))
    in let p =
        (0, start | map (fn x -> (0, x)) | priority-queue.from-list)
        | loop (fn (i, q) -> i == 200 | match
            True -> Stop q
            False -> q | priority-queue.push i (big i) | priority-queue.pop | match
                None -> Stop q
                Some (x, q) -> Again (i + 1, q))
    in (deque.size q, priority-queue.size p) | echo
"#;
    let output = run("released", DEQUE, PRIORITY_QUEUE, program);
    let peak = report("released", &output).peak_live;
    assert_eq!(text(&output.stdout), "(3, 3)\n");
    assert!(peak < 12 * 80_000, "{peak}");
}

/// A failure while both queues are held, and a cancelled task.
#[test]
fn interrupted_work_releases_the_queues() {
    let program = r#"
import deque
import priority-queue

grown : I64 -> I64 -> I64 ! {Error[String]}
grown = fn steps -> fn stop ->
    (0, deque.empty, priority-queue.empty)
    | loop (fn (i, q, p) -> i == steps | match
        True -> Stop (deque.size q + priority-queue.size p)
        False ->
            let q = q | deque.push-back (show i) | deque.push-front "x"
            in let p = p | priority-queue.push (show (i % 10)) (show i)
            in let (x, q) = q | deque.pop-back | option.unwrap-or ("", deque.empty)
            in let _ = i == stop | match
                True -> fail x
                False -> ()
            in Again (i + 1, q, p))

endless : () -> I64
endless = fn () ->
    (0, deque.empty)
    | loop (fn (i, q) -> i < 0 | match
        True -> Stop (deque.size q)
        False -> q | deque.push-back (show i) | deque.push-back "y" | deque.pop-front | match
            None -> Stop 0
            Some (x, q) -> deque.size q > 1000 | match
                True -> Again (i + 1, deque.empty)
                False -> Again (i + 1, q))

main =
    let _ = attempt (grown 50) 90 | echo
    in let _ = attempt (grown 50) 20 | echo
    in
        task.spawn endless
        | tap (const () | task.yield)
        | tap task.cancel
        | task.await
        | echo
"#;
    let output = run("interrupted", DEQUE, PRIORITY_QUEUE, program);
    report("interrupted", &output);
    assert_eq!(text(&output.stdout), "Ok 100\nErr \"20\"\nNone\n");
}
