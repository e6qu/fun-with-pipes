//! The `hash-map` library module. `tests/run/hash_map_model.fwp` compares random
//! operations with the sorted map; here the same program runs with changed copies
//! of the module, and programs that stop early must release their maps.
use std::process::{Command, Output};

#[path = "support/allocation_report.rs"]
mod allocation_report;

const MODULE: &str = include_str!("../lib/hash-map.fwp");
const MODEL: &str = include_str!("run/hash_map_model.fwp");

/// Builds `program` next to the given version of the module and runs it.
fn run(name: &str, module: &str, program: &str) -> Output {
    let directory = fwp::cgen::TempDir::new("hash-map").unwrap();
    std::fs::write(directory.join("changed.fwp"), module).unwrap();
    let source = directory.join(format!("{name}.fwp"));
    let program = program
        .replace("import hash-map", "import changed")
        .replace("hash-map.", "changed.");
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

fn replaced(from: &str, to: &str) -> String {
    assert_eq!(MODULE.matches(from).count(), 1, "{from}");
    MODULE.replace(from, to)
}

fn live_bytes(name: &str, output: &Output) -> usize {
    allocation_report::parse(&String::from_utf8_lossy(&output.stderr))
        .unwrap_or_else(|error| panic!("{name}: {error:?} {output:?}"))
        .live
}

#[test]
fn equal_hashes_change_only_the_speed() {
    let module = replaced("bit.xor h (bit.shr 32 h)", "bit.and 3 h");
    let output = run("weak", &module, MODEL);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        include_str!("run/hash_map_model.out").replace("\r\n", "\n")
    );
    assert_eq!(live_bytes("weak", &output), 0);
}

#[test]
fn the_model_detects_a_place_lost_on_removal() {
    let module = replaced(
        "(place, _next places place, slots)",
        "(place, place, slots | real._put place 0)",
    );
    let output = run("lossy", &module, MODEL);
    assert!(!output.status.success(), "{output:?}");
    let error = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(error.contains("trap: "), "{error}");
}

/// The function given to `change` stops the program or the operation while the
/// map is already taken apart.
#[test]
fn interrupted_changes_release_the_map() {
    let program = r#"
import hash-map

stops : I64 -> Array[String] -> Array[String] ! {Error[String]}
stops = fn n -> fn words -> n == 50 | match
    True -> fail "stop"
    False -> words | array.push (show n)

filled : I64 -> hash-map.HashMap[String, Array[String]] ! {Error[String]}
filled = fn count ->
    range 0 count
    | fold (fn m -> fn n ->
        m | hash-map.change (show (n % 7)) (stops n) (array.make 1 "first")) hash-map.empty

main =
    let kept = attempt filled 50
    in let failed = attempt filled 60
    in let show-size = match
        Ok m -> m | hash-map.size | show
        Err text -> text
    in [kept | show-size, failed | show-size, kept | show-size] | each print
"#;
    let output = run("interrupted", MODULE, program);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        "7\nstop\n7\n"
    );
    assert_eq!(live_bytes("interrupted", &output), 0);
}

/// A fold whose state is a map allocates nothing for an update of a known key.
#[test]
fn counting_known_keys_allocates_nothing_for_each_update() {
    let allocated = |updates: u32| {
        let program = format!(
            r#"
import hash-map
main =
    range 0 {updates}
    | fold (fn m -> fn n -> m | hash-map.change (n % 100) (add 1) 0) hash-map.empty
    | hash-map.size
    | echo
"#
        );
        let output = run("counting", MODULE, &program);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(live_bytes("counting", &output), 0);
        allocation_report::parse(&String::from_utf8_lossy(&output.stderr))
            .unwrap()
            .allocated
    };
    let (few, many) = (allocated(10_000), allocated(20_000));
    println!("{few} bytes for 10,000 updates, {many} for 20,000");
    // The list of numbers takes 32 bytes for each.
    assert!(many - few <= 32 * 10_000, "{few} {many}");
}
