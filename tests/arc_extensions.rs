//! Reconstructed trees and wide numbers must physically reclaim in checked ARC.
use std::process::{Command, Output};

fn checked(command: &mut Command) -> Output {
    let result = command.output().unwrap();
    assert!(result.status.success(), "{command:?}: {result:?}");
    result
}

#[test]
fn proved_final_free_preserves_guards_counts_and_storage() {
    let dir = fwp::cgen::TempDir::new("last-owner-free").unwrap();
    let input = dir.join("main.fwp");
    std::fs::write(&input, include_str!("fixtures/last_owner_free.fwp")).unwrap();
    let reference = checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .env("FWP_NO_OPT", "1")
            .args(["run", "--interp"])
            .arg(&input),
    );
    let cfile = dir.join("main.c");
    checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args(["build", "--emit-c"])
            .arg(&input)
            .arg("-o")
            .arg(&cfile),
    );
    let ordinary = std::fs::read_to_string(&cfile).unwrap();
    for opt in ["-O1", "-O2"] {
        let binary = dir.join("ordinary.exe");
        fwp::cgen::compile_c(&ordinary, &binary, opt).unwrap();
        let actual = checked(&mut Command::new(binary));
        assert_eq!(actual.stdout, reference.stdout, "{opt}");
        assert!(actual.stderr.is_empty(), "{actual:?}");
    }
    // One exported boundary forces these descriptors even when main specializes.
    checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args(["build", "--emit-c", "--fn", "probe-entry"])
            .arg(&input)
            .arg("-o")
            .arg(&cfile),
    );
    let code = std::fs::read_to_string(&cfile).unwrap();
    let destructor = |ty: &str| {
        let marker = format!("/* {ty} */\nstatic void ");
        let start = code.find(&marker).unwrap_or_else(|| panic!("missing {ty}"));
        let definition = &code[start + marker.len()..];
        let name = definition.split_once('(').unwrap().0;
        let end = definition.find("\n}\n").unwrap() + 3;
        (name, &definition[..end])
    };
    let mut probe = include_str!("fixtures/last_owner_free.c").to_owned();
    for (ty, placeholder) in [
        ("(I64, I64)", "PROBE_PAIR"),
        ("List[I64]", "PROBE_LIST"),
        ("Array[I64]", "PROBE_ARRAY"),
        ("String", "PROBE_STRING"),
    ] {
        let (name, body) = destructor(ty);
        assert!(body.contains("fwp_rc_free_last(v)"), "{ty}: {body}");
        assert!(!body.contains("fwp_rc_free_obj(v)"), "{ty}: {body}");
        probe = probe.replace(placeholder, name);
    }
    for (ty, placeholder) in [
        ("(String, I64)", "PROBE_MIXED"),
        ("Array[String]", "PROBE_TEXTS"),
        ("Map[String, I64]", "PROBE_HEADERS"),
        ("Set[String]", "PROBE_KEYS"),
        ("PlainChain", "PROBE_CHAIN"),
        ("(WeakChannel[I64], String)", "PROBE_WEAK"),
    ] {
        let (name, body) = destructor(ty);
        assert!(!body.contains("fwp_rc_free_last(v)"), "{ty}: {body}");
        assert!(
            body.contains("fwp_rc_free_obj(v)") || body.contains("fwp_rc_free_arr(v)"),
            "{ty}: {body}"
        );
        probe = probe.replace(placeholder, name);
    }
    for ty in ["StrongBox", "CallbackBox", "Probe"] {
        assert!(destructor(ty).1.contains("fwp_rc_free_obj(v)"), "{ty}");
    }
    let (_, elements) = destructor("Array[String]");
    assert!(elements.contains("fwp_rc_free_arr(v)") && !elements.contains("fwp_rc_free_last(v)"));
    let (_, wrapped) = destructor("PlainChain");
    assert!(wrapped.matches("fwp_rc_release_last(v)").count() > 1);
    assert!(wrapped.contains("fwp_rc_free_obj(v)") && !wrapped.contains("fwp_rc_free_last(v)"));
    let (_, pair_body) = destructor("(I64, I64)");
    let runtime = &code[..code.find("int main(").unwrap()];
    let measured = format!("{runtime}\n{probe}")
        .replace(
            "typedef uint64_t V;",
            "typedef uint64_t V;\nstatic unsigned probe_lookups, probe_child_freed;\nstatic V probe_parent, probe_child;",
        )
        .replace(
            "static inline uint8_t *fwp_rc_slot(V v) {",
            "static inline uint8_t *fwp_rc_slot(V v) {\n    probe_lookups++;",
        )
        .replace(
            "static void fwp_mem_free(void *p) {\n    size_t ci;",
            "static void fwp_mem_free(void *p) {\n    if (probe_parent && (V)(uintptr_t)p == probe_parent && !probe_child_freed) exit(224);\n    if (probe_child && (V)(uintptr_t)p == probe_child) probe_child_freed = 1;\n    size_t ci;",
        );
    let missing_guard = measured.replace(
        pair_body,
        &pair_body.replace(
            "if (!fwp_rc_release_last(v)) return;",
            "/* omitted guard */",
        ),
    );
    let missing_free = measured.replace(
        "static void fwp_rc_free_last(V v) {\n    fwp_mem_free((void *)(uintptr_t)v);",
        "static void fwp_rc_free_last(V v) {\n    (void)v;",
    );
    assert_ne!(missing_guard, measured);
    assert_ne!(missing_free, measured);
    let (_, mixed_body) = destructor("(String, I64)");
    let (string_drop, _) = destructor("String");
    let child_call = format!("{string_drop}(OBJ(v)->f[0]);");
    assert!(mixed_body.contains(&child_call));
    let missing_child = measured.replace(
        mixed_body,
        &mixed_body.replace(&child_call, "/* omitted child */"),
    );
    let missing_parent = measured.replace(
        mixed_body,
        &mixed_body.replace("fwp_rc_free_obj(v);", "/* omitted parent */"),
    );
    let missing_child_guard = measured.replace(
        mixed_body,
        &mixed_body.replace(
            "if (!fwp_rc_release_last(v)) return;",
            "/* omitted parent guard */",
        ),
    );
    // Stop in the physical-free hook before a reordered parent release could
    // overwrite its fields. The control must not depend on a use-after-free.
    let early_parent = mixed_body
        .replace(
            "fwp_rc_free_obj(v);",
            "if (!probe_parent) fwp_rc_free_obj(v);",
        )
        .replace(
            &child_call,
            &format!("if (probe_parent) fwp_rc_free_obj(v); {child_call}"),
        );
    let wrong_order = measured.replace(mixed_body, &early_parent);
    assert_ne!(wrong_order, measured);
    // A reused address would then start with the count of its last value.
    let stale_count = measured.replace(
        "        fwp_rc_clear_slot(&fwp_heap.counts[((char *)p - fwp_heap.base) >> 4]);\n",
        "",
    );
    assert_ne!(stale_count, measured);
    for opt in ["-O1", "-O2"] {
        for (source, status) in [
            (&measured, 0),
            (&missing_guard, 231),
            (&missing_free, 233),
            (&stale_count, 235),
            (&missing_child, 204),
            (&missing_parent, 202),
            (&missing_child_guard, 201),
            (&wrong_order, 224),
        ] {
            let binary = dir.join("probe.exe");
            fwp::cgen::compile_c(source, &binary, opt).unwrap();
            let actual = Command::new(binary).output().unwrap();
            assert_eq!(actual.status.code(), Some(status), "{opt}: {actual:?}");
        }
    }
}

#[test]
fn extended_owners_match_raw_interpreter_and_reclaim() {
    let dir = std::env::temp_dir().join(format!("fwp-arc-extensions-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cases = [
        (
            "graph-generations",
            include_str!("fixtures/graph_generations.fwp"),
        ),
        (
            "csv",
            r#"
rows : I64 -> List[List[String]]
rows = show | concat "a,b\n\"quoted,field\",\"escaped\"\"quote\"\nlast," | csv.parse
main = [
    range 0 64 | map (rows | both id (map (map string.length)) | show) | length | echo,
    "" | csv.parse | echo,
    "a,b\r\n\n\"open" | csv.parse | echo,
    "a;b\nc;d" | csv.parse-with ";" | echo,
    "aéb\ncé" | csv.parse-with "é" | echo,
] | ignore
"#,
        ),
        ("json-typed", include_str!("run/json_typed.fwp")),
        (
            "decoded-trees",
            r#"
Row = { name: String, tags: List[String], wide: I128, note: Option[String] }
read-rows : String -> Result[List[Row], String]
read-rows = csv.parse-records
read-map : String -> Result[Map[String, List[String]], String]
read-map = json.read
read-array : String -> Result[Array[String], String]
read-array = json.read
main = [
    range 0 33 | map (show | concat "{\"key\":[\"owned\",\"value\"],\"key\":[\"replacement\"]}" | json.parse | show) | length | echo,
    range 0 33 | map (format "[{},9007199254740993,1.2300e+9999]" | json.parse | both id (result.map json.encode) | show) | length | echo,
    "{\"key\":[\"owned\"],\"key\":[\"replacement\"]}" | read-map | both id id | echo,
    "[\"first\",3]" | read-array | echo,
    "{\"key\":[\"owned\"],\"bad\":[3]}" | read-map | echo,
    "[\"first\",{\"partial\":[true,false,]" | json.parse | echo,
    "[\"first\"] trailing" | json.parse | echo,
    "name,tags,wide,note\nalice,[],170141183460469231731687303715884105727,hi\nbob,[],3,\n" | read-rows | both id id | echo,
    "name,tags,wide,note\nalice,[],3,hello\nbob,[],bad,no\n" | read-rows | echo,
    "name,tags,wide\nalice,[bad,3\n" | read-rows | echo,
] | ignore
"#,
        ),
        (
            "state",
            r#"
read-state : () -> String ! {State[String]}
read-state = get
read-function : () -> String ! {State[(String -> String)]}
read-function = get | apply "c"
update-state : String -> () ! {State[String]}
update-state = concat | modify
fail-state : String -> () ! {State[String], Error[String]}
fail-state = tap update-state | fail
state-function : String -> (() -> String ! {State[String]})
state-function = concat | compose get
main = [
    range 0 65 | map (show | run-state "initial" (tap update-state | const () | get)) | echo,
    "next" | run-state "outer" (run-state "inner" update-state | echo | const () | get) | echo,
    "failure" | attempt (run-state "old" fail-state) | echo,
    () | run-state "fresh" (state-function "suffix") | echo,
    range 0 33 | run-state 0 (each (add | modify)) | echo,
    () | run-state ("a" | concat "b" | concat) read-function | .0 | echo,
] | ignore
"#,
        ),
        (
            "wide",
            r#"
signed : I64 -> I128
signed = from-int
unsigned : I64 -> U128
unsigned = from-int
unsigned-word : I64 -> U64
unsigned-word = from-int
signed-result : Option[I128] -> Option[I128]
signed-result = id
products : I128 -> (Option[I128], Option[I128], Option[I128], (I128, Bool))
products = make { 0 = checked.mul -170141183460469231731687303715884105728i128,
    1 = checked.mul 170141183460469231731687303715884105727i128,
    2 = checked.mul -7i128, 3 = overflowing.mul -170141183460469231731687303715884105728i128 }
work : I128 -> (I128, I128, I128, Option[I128], (I128, Bool))
work = make { 0 = add 2i128 | mul 3i128, 1 = neg | abs, 2 = abs,
    3 = checked.add 3i128, 4 = overflowing.mul 2i128 }
main = [
    range 0 129 | map (signed | work | show) | length | echo,
    range -3 4 | map (signed | products | show) | echo,
    range 0 5 | map (signed | add) | both (map (apply 2i128)) (map (apply 3i128)) | echo,
    range 0 17 | map (attempt (signed | tap (const "wide failure" | fail))) | length | echo,
    range 0 129 | map (unsigned | add 1u128 | bit.shl 65 | show) | length | echo,
    range 0 4 | map (unsigned-word | add 18446744073709551612u64
        | make { 0 = fork checked.mul id id, 1 = fork saturating.mul id id,
            2 = fork overflowing.mul id id }) | echo,
    range 0i128 33i128 | array.from-list | both id array.to-list | show | string.length | echo,
    range 0u128 33u128 | map (max 3u128 | min 30u128) | show | echo,
    -170141183460469231731687303715884105728i128 | show | echo,
    170141183460469231731687303715884105727i128 | checked.add 1i128 | echo,
    340282366920938463463374607431768211455u128 | wrapping.add 1u128 | echo,
    42 | int.convert | signed-result | echo,
] | ignore
"#,
        ),
        (
            "scoped-ad",
            r#"
loss : List[Rev[F64]] -> Rev[F64]
loss = nth 0 | option.unwrap-or (rev.const 0.0) | fork mul id id
main = [
    range 0 33 | map (int.to-float | singleton | grad loss | sum) | sum | echo,
    range 0 8 | map (ad.scope ad.tape) | length | echo,
    [3.0] | value-and-grad loss | echo,
] | ignore
"#,
        ),
    ];
    for (name, source) in cases {
        let input = dir.join(format!("{name}.fwp"));
        std::fs::write(&input, source).unwrap();
        let reference = checked(
            Command::new(env!("CARGO_BIN_EXE_fwp"))
                .env("FWP_NO_OPT", "1")
                .args(["run", "--interp"])
                .arg(&input),
        );
        if name == "graph-generations" {
            assert_eq!(
                reference.stdout,
                include_bytes!("fixtures/graph_generations.out")
            );
        }
        for stack in ["0", "1"] {
            let cfile = dir.join(format!("{name}-{stack}.c"));
            checked(
                Command::new(env!("CARGO_BIN_EXE_fwp"))
                    .env_remove("FWP_NO_OPT")
                    .env("FWP_STACK", stack)
                    .args(["build", "--emit-c"])
                    .arg(&input)
                    .arg("-o")
                    .arg(&cfile),
            );
            let emitted = std::fs::read_to_string(&cfile).unwrap();
            let main = emitted
                .find("static void *fwp_main_thread(void *arg) {")
                .unwrap();
            let (runtime, body) = emitted.split_at(main);
            let body = body.replace("    fwp_init_consts();\n", "    fwp_init_consts();\n    size_t extension_live_bytes = fwp_heap.live;\n")
                .replace("    /* Ownership observation point: before runtime teardown. */\n", "    /* Ownership observation point: before runtime teardown. */\n    if(fwp_heap.live > extension_live_bytes) { fprintf(stderr, \"unreclaimed: %ld\\n\", (long)(fwp_heap.live - extension_live_bytes)); exit(193); }\n");
            let body = if name == "scoped-ad" {
                body.replace("    /* Ownership observation point: before runtime teardown. */\n", "    /* Ownership observation point: before runtime teardown. */\n    for (int64_t i=0;i<fwp_ntapes;i++) if(fwp_tapes[i].live) exit(194);\n    if(fwp_tape_cached_bytes > FWP_AD_WORKSPACE_BUDGET) exit(195);\n")
            } else {
                body
            };
            let measured = format!("{runtime}{body}");
            for opt in ["-O1", "-O2"] {
                let binary = dir.join(format!("{name}-{stack}{opt}"));
                fwp::cgen::compile_c(&measured, &binary, opt).unwrap();
                if let Some(root) = std::env::var_os("FWP_ARC_ARTIFACTS") {
                    let root = std::path::PathBuf::from(root);
                    std::fs::create_dir_all(&root).unwrap();
                    std::fs::write(root.join(format!("{name}-{stack}{opt}.c")), &measured).unwrap();
                    let asm = checked(
                        Command::new(if cfg!(target_os = "macos") {
                            "otool"
                        } else {
                            "objdump"
                        })
                        .arg(if cfg!(target_os = "macos") {
                            "-tvV"
                        } else {
                            "-d"
                        })
                        .arg(&binary),
                    );
                    std::fs::write(root.join(format!("{name}-{stack}{opt}.asm")), asm.stdout)
                        .unwrap();
                }
                let actual = checked(&mut Command::new(&binary));
                assert_eq!(actual.stdout, reference.stdout, "{name}/{stack}/{opt}");
                assert!(actual.stderr.is_empty(), "{actual:?}");
            }
            // Omitting physical freeing must fail the same live-storage ledger.
            let omitted = measured
                .replace(
                    "static void fwp_rc_free_obj(V v) {",
                    "static void fwp_rc_free_obj(V v) { return;",
                )
                .replace(
                    "static void fwp_rc_free_last(V v) {",
                    "static void fwp_rc_free_last(V v) { return;",
                );
            assert_ne!(omitted, measured);
            let binary = dir.join(format!("{name}-{stack}-omitted"));
            fwp::cgen::compile_c(&omitted, &binary, "-O1").unwrap();
            assert_eq!(
                Command::new(binary).output().unwrap().status.code(),
                Some(193)
            );
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn raw_ad_cannot_escape_scope_proof_through_callbacks_or_arguments() {
    let dir = std::env::temp_dir().join(format!("fwp-ad-scope-rejections-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, source) in [
        ("direct", "main = 1 | ad.tape | echo\n"),
        ("before-scope", "main = 1 | ad.tape | ad.scope id | echo\n"),
        (
            "returned-callback",
            "escaped : () -> I64 -> I64\nescaped = ad.scope (const ad.tape)\nmain = escaped () 1 | echo\n",
        ),
        (
            "container-callback",
            "main = [1] | list.ap [ad.tape] | echo\n",
        ),
    ] {
        let source_path = dir.join(format!("{name}.fwp"));
        std::fs::write(&source_path, source).unwrap();
        for raw in [false, true] {
            for args in [vec!["run", "--interp"], vec!["build", "--emit-c"]] {
                let mut command = Command::new(env!("CARGO_BIN_EXE_fwp"));
                command.env_remove("FWP_NO_OPT");
                if raw { command.env("FWP_NO_OPT", "1"); }
                let result = command.args(&args).arg(&source_path)
                    .output().unwrap();
                assert!(!result.status.success(), "{name} {raw} {args:?}");
                assert!(result.stdout.is_empty(), "{result:?}");
                let error = String::from_utf8_lossy(&result.stderr);
                assert!(error.contains("tracing-free lifetime policy"), "{name}: {error}");
            }
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn csv_partial_construction_releases_fields_rows_and_scratch_on_trap() {
    let dir = std::env::temp_dir().join(format!("fwp-csv-unwind-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("csv.fwp");
    std::fs::write(&input, "main = \"a,b\\nc,d\" | csv.parse | echo\n").unwrap();
    let cfile = dir.join("csv.c");
    checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args(["build", "--emit-c"])
            .arg(&input)
            .arg("-o")
            .arg(&cfile),
    );
    let code = std::fs::read_to_string(cfile).unwrap();
    let call = code
        .split("return fwp_p_csv_parse_with(")
        .nth(1)
        .unwrap()
        .split(");")
        .next()
        .unwrap();
    let args: Vec<_> = call.split(", ").collect();
    assert_eq!(args.len(), 5);
    let call = format!(
        "fwp_p_csv_parse_with(separator, text, {}, {}, {})",
        args[2], args[3], args[4]
    );
    let probe = format!(
        r#"
static int csv_recover(void) {{ return 1; }}
int main(void) {{
    fwp_heap_start(); fwp_fns=fwp_fn_table; fwp_init_consts();
    V separator=fwp_cstr(","), text=fwp_cstr("a,b\nc,d\ne,f");
    size_t live_bytes=fwp_heap.live;
    jmp_buf trap; fwp_trap_jb=&trap; fwp_trap_cleanup=0; fwp_trap_recover=csv_recover;
    for(csv_probe_at=1;csv_probe_at<=6;csv_probe_at++) {{
        csv_probe_step=0;
        if(!setjmp(trap)) {{ (void){call}; return 191; }}
        if(strcmp(fwp_trap_msg,"CSV construction control")) return 192;
        if(fwp_cleanups || fwp_heap.live!=live_bytes) return 193;
    }}
    csv_probe_at=0;
    V rows={call};
    {drop_rows}(rows);
    if(fwp_cleanups || fwp_heap.live!=live_bytes) return 194;
    puts("CSV partial cleanup verified"); return 0;
}}
"#,
        drop_rows = args[3]
    );
    let declaration = "static int csv_probe_at,csv_probe_step; static void csv_probe_point(void){if(++csv_probe_step==csv_probe_at)fwp_trap(\"CSV construction control\");}\n";
    for marker in [
        "owner.row = fwp_private_cons_owned(owner.field, owner.row);",
        "owner.rows = fwp_private_cons_owned(owner.row, owner.rows);",
    ] {
        assert_eq!(code.matches(marker).count(), 1);
    }
    let code = code
        .replace(
            "static V fwp_p_csv_parse_with(V sepv",
            &format!("{declaration}static V fwp_p_csv_parse_with(V sepv"),
        )
        .replace(
            "owner.row = fwp_private_cons_owned(owner.field, owner.row);",
            "csv_probe_point(); owner.row = fwp_private_cons_owned(owner.field, owner.row);",
        )
        .replace(
            "owner.rows = fwp_private_cons_owned(owner.row, owner.rows);",
            "csv_probe_point(); owner.rows = fwp_private_cons_owned(owner.row, owner.rows);",
        )
        .replace(
            "int main(int argc, char **argv)",
            "int original_main(int argc, char **argv)",
        );
    let code = format!("{code}\n{probe}");
    let omitted = code.replace(
        "    o->drop_field(o->field);",
        "    /* omitted field release */",
    );
    assert_ne!(code, omitted);
    for opt in ["-O1", "-O2"] {
        let binary = dir.join(opt);
        fwp::cgen::compile_c(&code, &binary, opt).unwrap();
        assert_eq!(
            checked(&mut Command::new(&binary)).stdout,
            b"CSV partial cleanup verified\n"
        );
        fwp::cgen::compile_c(&omitted, &binary, opt).unwrap();
        assert_eq!(
            Command::new(&binary).output().unwrap().status.code(),
            Some(193)
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}
