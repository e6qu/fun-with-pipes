//! Boxed-to-worker field conversion retains precise typed owners.
use std::process::Command;
#[path = "support/record_probe.rs"]
mod record_probe;
fn checked(command: &mut Command) -> std::process::Output {
    let out = command.output().unwrap();
    assert!(
        out.status.success(),
        "{command:?}: {:?}: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

#[test]
fn complete_field_moves_preserve_direct_boxed_and_shared_owners() {
    let dir = std::env::temp_dir().join(format!("fwp-field-transfers-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("transfers.fwp");
    let cfile = dir.join("transfers.c");
    std::fs::write(&source, include_str!("fixtures/field_owner_transfer.fwp")).unwrap();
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
    checked(
        Command::new(fwp)
            .args(["build", "--memory", "dynamic", "--emit-c", "-O2"])
            .arg(&source)
            .arg("-o")
            .arg(&cfile)
            .env_remove("FWP_NO_OPT"),
    );
    let main_code = std::fs::read_to_string(&cfile).unwrap();
    checked(
        Command::new(fwp)
            .args([
                "build", "--fn", "probe", "--memory", "dynamic", "--emit-c", "-O2",
            ])
            .arg(&source)
            .arg("-o")
            .arg(&cfile)
            .env_remove("FWP_NO_OPT"),
    );
    let emitted = std::fs::read_to_string(&cfile).unwrap();
    let mut probe = String::from("\nstatic void field_release(V value) { if (fwp_rc_release_last(value)) { /* physical-field-release */ fwp_mem_free((void *)(uintptr_t)value); } }\n");
    for (name, width) in [("reverse-two", 2), ("reverse-eight", 8)] {
        let start = emitted.find(&format!("/* {name} :")).unwrap();
        let definition = &emitted[start..];
        let id = definition
            .split("static fwp_wr")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap();
        let entry = format!("static V f{id}(");
        let worker = &definition[..definition.find(&entry).unwrap()];
        assert!(
            worker.contains("/* move complete separated field owners */"),
            "{name}: {worker}"
        );
        let arguments = (0..width)
            .map(|i| format!("children[{i}]"))
            .collect::<Vec<_>>()
            .join(", ");
        let fields = (0..width)
            .map(|i| format!("fields[{i}] = value.f{i};"))
            .collect::<Vec<_>>()
            .join(" ");
        probe.push_str(
            &include_str!("fixtures/field_owner_transfer_probe.c")
                .replace("@width@", &width.to_string())
                .replace("@result_type@", &format!("fwp_wr{id}"))
                .replace("@worker@", &format!("w{id}"))
                .replace("@entry@", &format!("f{id}"))
                .replace("@arguments@", &arguments)
                .replace("@copy_fields@", &fields),
        );
    }
    probe.push_str("\nint main(void) { fwp_heap_start(); fwp_fns = fwp_fn_table; fwp_prog_out = stdout; fwp_init_consts(); fwp_budget = INT32_MAX; for (int round = 0; round < 16; round++) for (int direct = 0; direct < 2; direct++) for (int shared = 0; shared < 2; shared++) for (int same = 0; same < 2; same++) { field_case_2(direct, shared, same); field_case_8(direct, shared, same); } return 0; }\n");
    let measured = emitted
        .replace(
            "typedef uint64_t V;",
            "typedef uint64_t V;\nstatic int field_active; static size_t field_dups;",
        )
        .replace(
            "static inline void fwp_rc_dup(V v) {",
            "static inline void fwp_rc_dup(V v) { if (field_active) field_dups++;",
        )
        .replace(
            "int main(int argc, char **argv)",
            "int original_main(int argc, char **argv)",
        )
        + &probe;
    let mut failures = Vec::new();
    for opt in ["-O1", "-O2"] {
        let executable = dir.join(format!("main{opt}.exe"));
        fwp::cgen::compile_c(&main_code, &executable, opt).unwrap();
        let actual = Command::new(&executable).output().unwrap();
        if !actual.status.success()
            || actual.stdout != reference.stdout
            || actual.stderr != reference.stderr
        {
            failures.push(format!("main/{opt}: {actual:?}"));
        }
        for (label, code, expected) in [
            ("owners", measured.clone(), 0),
            (
                "extra-owner",
                measured.replace(
                    "/* extra-field-owner-control */",
                    "if (direct) { fwp_rc_dup(fields[0]); fwp_rc_drop(fields[0]); }",
                ),
                251,
            ),
            (
                "missing-free",
                measured.replace(
                    "/* physical-field-release */ fwp_mem_free((void *)(uintptr_t)value);",
                    "/* omitted physical release */",
                ),
                253,
            ),
        ] {
            let executable = dir.join(format!("{label}{opt}.exe"));
            fwp::cgen::compile_c(&code, &executable, opt).unwrap();
            let actual = Command::new(&executable).output().unwrap();
            record_probe::save(
                "complete-field-transfers",
                &format!("{label}{opt}"),
                &code,
                &executable,
                &actual,
            );
            if actual.status.code() != Some(expected)
                || !actual.stdout.is_empty()
                || !actual.stderr.is_empty()
            {
                failures.push(format!(
                    "{label}/{opt}: expected {expected}, got {actual:?}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn complete_field_moves_preserve_unwind_and_result_boxing_cleanup() {
    let dir = std::env::temp_dir().join(format!("fwp-field-unwind-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("transfers.fwp");
    let cfile = dir.join("transfers.c");
    std::fs::write(&source, include_str!("fixtures/field_owner_transfer.fwp")).unwrap();
    checked(
        Command::new(env!("CARGO_BIN_EXE_fwp"))
            .args([
                "build", "--fn", "probe", "--memory", "dynamic", "--emit-c", "-O2",
            ])
            .arg(&source)
            .arg("-o")
            .arg(&cfile)
            .env_remove("FWP_NO_OPT"),
    );
    let emitted = std::fs::read_to_string(&cfile).unwrap();
    let mut code = emitted.clone();
    let mut probe = String::from(
        r#"
static fwp_task field_task;
static int field_recover(void) { return 1; }
static void field_enter(void) {
    field_entries++;
    if (field_mode == 1) fwp_trap("injected field entry failure");
    if (field_mode == 2) { fwp_cur->cancelled = 1; fwp_check_cancel(); }
}
static V field_yield(void) {
    field_yields++;
    if (field_mode == 3) fwp_trap("injected field continuation failure");
    if (field_mode == 4) { fwp_cur->cancelled = 1; fwp_check_cancel(); }
    return 0;
}
"#,
    );
    for (name, width) in [("yield-two", 2), ("yield-eight", 8)] {
        let start = emitted.find(&format!("/* {name} :")).unwrap();
        let definition = &emitted[start..];
        let id = definition
            .split("static fwp_wr")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap();
        let entry_start = definition.find(&format!("static V f{id}(")).unwrap();
        let worker = &definition[..entry_start];
        assert!(
            worker.contains("/* move complete separated field owners */"),
            "{name}: {worker}"
        );
        assert_eq!(worker.matches("FWP_TICK();").count(), 1);
        code = code.replace(
            worker,
            &worker.replace("FWP_TICK();", "field_enter(); FWP_TICK();"),
        );
        let entry = definition[entry_start..].lines().next().unwrap();
        let boxing = "V result = fwp_rc_fresh(fwp_record(";
        assert_eq!(entry.matches(boxing).count(), 1);
        code = code.replace(
            entry,
            &entry.replace(
                boxing,
                &format!("field_fail_allocation = field_mode == 5; {boxing}"),
            ),
        );
        let arguments = (0..width)
            .map(|i| format!("children[{i}]"))
            .collect::<Vec<_>>()
            .join(", ");
        probe.push_str(
            &include_str!("fixtures/field_owner_unwind_probe.c")
                .replace("@width@", &width.to_string())
                .replace("@result_type@", &format!("fwp_wr{id}"))
                .replace("@worker@", &format!("w{id}"))
                .replace("@entry@", &format!("f{id}"))
                .replace("@arguments@", &arguments),
        );
    }
    code = code.replace("typedef uint64_t V;", "typedef uint64_t V;\nstatic int field_mode, field_entries, field_yields, field_fail_allocation;\nstatic void field_enter(void); static V field_yield(void); static void fwp_trap(const char *);");
    for signature in [
        "static inline void *fwp_heap_alloc(size_t n, int kind) {",
        "static inline void *fwp_alloc_init(size_t n) {",
    ] {
        assert_eq!(code.matches(signature).count(), 1);
        code = code.replace(signature, &format!("{signature}\n    if (field_fail_allocation) {{ field_fail_allocation = 0; fwp_trap(\"injected field result allocation failure\"); }}"));
    }
    let yielding = "static V fwp_p_task_yield(void) {";
    let start = code.find(yielding).unwrap();
    let end = start + code[start..].find("\n}\n").unwrap() + 3;
    code.replace_range(
        start..end,
        "static V fwp_p_task_yield(void) { return field_yield(); }\n",
    );
    probe.push_str("\nint main(void) { fwp_heap_start(); fwp_fns = fwp_fn_table; fwp_prog_out = stdout; fwp_init_consts(); for (int round = 0; round < 16; round++) for (int direct = 0; direct < 2; direct++) for (int shared = 0; shared < 2; shared++) for (int same = 0; same < 2; same++) for (int mode = 1; mode <= 5; mode++) { if (direct && mode == 5) continue; field_unwind_2(direct, shared, same, mode); field_unwind_8(direct, shared, same, mode); } return 0; }\n");
    code = code.replace(
        "int main(int argc, char **argv)",
        "int original_main(int argc, char **argv)",
    ) + &probe;
    let physical = "static void fwp_rc_free_obj(V v) {\n    if (fwp_rc_last(v)) fwp_mem_free((void *)(uintptr_t)v);\n}";
    assert_eq!(code.matches(physical).count(), 1);
    let broken = code
        .replace(
            physical,
            "static void fwp_rc_free_obj(V v) { (void)v; /* omitted physical release */ }",
        )
        .replace(
            "static void fwp_rc_free_last(V v) {",
            "static void fwp_rc_free_last(V v) { (void)v; return;",
        );
    let mut failures = Vec::new();
    for opt in ["-O1", "-O2"] {
        for (label, source, expected) in [("unwind", &code, 0), ("missing-free", &broken, 245)] {
            let executable = dir.join(format!("{label}{opt}.exe"));
            fwp::cgen::compile_c(source, &executable, opt).unwrap();
            let output = Command::new(&executable).output().unwrap();
            record_probe::save(
                "complete-field-unwind",
                &format!("{label}{opt}"),
                source,
                &executable,
                &output,
            );
            if output.status.code() != Some(expected)
                || !output.stdout.is_empty()
                || !output.stderr.is_empty()
            {
                failures.push(format!(
                    "{label}/{opt}: expected {expected}, got {output:?}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn record_conversion_overflow_releases_box_and_remaining_callers() {
    let dir = std::env::temp_dir().join(format!("fwp-record-conversion-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("probe.fwp");
    let cfile = dir.join("probe.c");
    let exe = dir
        .join("probe")
        .with_extension(std::env::consts::EXE_EXTENSION);
    let fwp = env!("CARGO_BIN_EXE_fwp");
    std::fs::write(&src, r#"Box = { first: String, last: String, word: I64 }
rec work : Box -> String
work = if (.word | eq 0) (fork concat .first .last) (make Box { first = .first, last = .last, word = .word | sub 1 } | work)
holder : Box -> String -> String ! {IO}
holder = curry (fork concat (.0 | tap (show | echo) | work) .1)
other : Box -> String -> String ! {IO}
other = curry (const "other")
choose : Bool -> (Box -> String -> String ! {IO})
choose = if id (const holder) (const other)
main = [task.yield (), "later" | choose (read-all () | string.length | eq 0) (Box { first = "first", last = "last", word = 17 }) | echo] | ignore
"#).unwrap();
    let reference = checked(
        Command::new(fwp)
            .env("FWP_NO_OPT", "1")
            .args(["run", "--interp"])
            .arg(&src),
    );
    {
        checked(
            Command::new(fwp)
                .args(["build", "--memory", "dynamic"])
                .arg(&src)
                .args(["--emit-c", "-O2", "-o"])
                .arg(&cfile)
                .env("FWP_STACK", "0"),
        );
        let emitted = std::fs::read_to_string(&cfile).unwrap();
        let start = emitted.find("/* holder :").unwrap();
        let end = start + emitted[start..].find("/* other :").unwrap();
        let function = &emitted[start..end];
        let holder = function
            .split("static V f")
            .nth(1)
            .unwrap()
            .split('(')
            .next()
            .unwrap();
        let retained = function
            .lines()
            .filter(|line| line.contains("= {0, 0}") && line.contains("fwp_rc_dup("))
            .collect::<Vec<_>>();
        assert_eq!(
            retained.len(),
            1,
            "fixture must perform one boxed record field conversion"
        );
        assert!(
            !retained[0].contains(".v2"),
            "scalar field must have no owner slot"
        );
        let field_read = function
            .lines()
            .filter(|l| l.contains(" = OBJ(") && l.contains("->f[2];"))
            .collect::<Vec<_>>();
        assert_eq!(field_read.len(), 1, "fixture must read boxed scalar field");
        let line = field_read[0];
        let boxed = line
            .split("OBJ(")
            .nth(1)
            .unwrap()
            .split(')')
            .next()
            .unwrap();
        let mut runtime = emitted.replacen(line, &format!("{line} arm_conversion({boxed});"), 1);
        runtime = runtime
            .replacen(
                "/* holder :",
                "static void arm_conversion(V boxed);\n/* holder :",
                1,
            )
            .replace(
                "int main(int argc, char **argv)",
                "int original_main(int argc, char **argv)",
            );
        let probe = r#"
static volatile V first, last, other, scalar_word, observed_box;
static int converting, fail_field;
static jmp_buf overflow;
static int recover_overflow(void) { return 1; }
static int dead_string(V v) {
    return *fwp_rc_slot(v)==0;
}
static heap_rc_wide *wide(V v) { return *fwp_rc_wide_link(fwp_rc_slot(v)); }
static size_t count(V v) { uint8_t c=*fwp_rc_slot(v);return c==255?wide(v)->count:c; }
static void arm_conversion(V boxed) {
    if (!converting) return;
    observed_box=boxed;
    /* Overflow is meaningful only when the parent is shared: a unique
     * parent transfers its children without retaining them. */
    fwp_rc_dup(boxed);
    for (int i=1;i<255;i++) { fwp_rc_dup(OBJ(boxed)->f[0]);fwp_rc_dup(OBJ(boxed)->f[1]); }
    if (OBJ(boxed)->f[0]!=first || OBJ(boxed)->f[1]!=last) { fprintf(stderr,"conversion fields differ\n");exit(8); }
    if (!wide(first) || !wide(last)) { fprintf(stderr,"counts %u %u\n",*fwp_rc_slot(first),*fwp_rc_slot(last));exit(9); }
    wide(fail_field?OBJ(boxed)->f[1]:OBJ(boxed)->f[0])->count=SIZE_MAX;
    if (OBJ(boxed)->f[2]!=scalar_word) exit(10);
}
int main(void) {
    fwp_prog_out=stdout;fwp_heap_start();fwp_fns=fwp_fn_table;fwp_init_consts();
    size_t baseline=fwp_heap.live;
    for (volatile int round=0;round<32;round++) {
    for (volatile int field=0;field<2;field++)
    for (volatile int other_alias=0;other_alias<2;other_alias++) {
        first=fwp_rc_fresh(fwp_str_new("first",5));last=fwp_rc_fresh(fwp_str_new("other",5));
        other=fwp_rc_fresh(fwp_str_new("later",5));scalar_word=fwp_rc_fresh(fwp_str_new("scalar bits",11));
        if (other_alias) fwp_rc_dup(other);
        converting=1;fail_field=field;observed_box=0;
        fwp_trap_recover=recover_overflow;fwp_trap_jb=&overflow;fwp_trap_cleanup=0;
        if (!setjmp(overflow)) { fHOLDER(fwp_rc_fresh(fwp_record(3,(V[]){first,last,scalar_word})),other);return 1; }
        fwp_trap_recover=0;fwp_trap_jb=0;converting=0;
        if (!observed_box || fwp_cleanups) return 2;
        if (*fwp_rc_slot(observed_box)!=1) return 3;
        size_t first_expected=field?255:SIZE_MAX,last_expected=field?SIZE_MAX:255;
        if (count(first)!=first_expected || STR(first)->len!=5) return 4;
        if (count(last)!=last_expected || STR(last)->len!=5) return 5;
        if (*fwp_rc_slot(scalar_word)!=1 || STR(scalar_word)->len!=11) return 6;
        if (other_alias) { if (*fwp_rc_slot(other)!=1 || STR(other)->len!=5) return 7;fwp_rc_free_obj(other); }
        else if (!dead_string(other)) return 7;
        RECORD_DROP(observed_box);
        /* Restore the real fixture owners, discarding artificial overflow counts. */
        fwp_rc_fresh(first);fwp_rc_fresh(last);
        fwp_rc_free_obj(first);fwp_rc_free_obj(last);fwp_rc_free_obj(scalar_word);
    }
        if (fwp_heap.live!=baseline || fwp_heap.rc_wide_len) return 90;
    }
    puts("boxed conversion overflow releases original and remaining caller owners");return 0;
}
"#;
        let drop = emitted[emitted.find("/* Box */\nstatic void fwp_drop").unwrap()..]
            .split("static void ")
            .nth(1)
            .unwrap()
            .split('(')
            .next()
            .unwrap();
        let probe = probe.replace("HOLDER", holder).replace("RECORD_DROP", drop);
        let header = format!("static V f{holder}(V l0, V l1) {{");
        let start = runtime.find(&header).unwrap();
        let end = start + runtime[start..].find("\n}").unwrap() + 2;
        let worker = &runtime[start..end];
        let point = worker.find(retained[0]).unwrap();
        let pushes = worker[..point]
            .match_indices("fwp_cleanup_push(")
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        assert!(pushes.len() >= 2);
        let without_scope = |push: usize| {
            let end = push + worker[push..].find(';').unwrap() + 1;
            let node = worker[push..end]
                .split('&')
                .nth(1)
                .unwrap()
                .split(',')
                .next()
                .unwrap();
            let old = worker.replacen(&worker[push..end], "", 1).replacen(
                &format!("fwp_cleanup_pop(&{node});"),
                "",
                1,
            );
            runtime.replacen(worker, &old, 1)
        };
        let original_control = without_scope(*pushes.last().unwrap());
        let remaining_control = without_scope(pushes[pushes.len() - 2]);
        let partial_push = point + worker[point..].find("fwp_cleanup_push(").unwrap();
        let partial_control = without_scope(partial_push);
        for opt in ["-O1", "-O2"] {
            for (control, expected) in [
                (&original_control, 3),
                (&remaining_control, 7),
                (&partial_control, 4),
            ] {
                fwp::cgen::compile_c(&format!("{control}\n{probe}"), &exe, opt).unwrap();
                let out = Command::new(&exe).output().unwrap();
                record_probe::save(
                    "record_conversion_ownership",
                    &format!("counted{opt}-control{expected}"),
                    &format!("{control}\n{probe}"),
                    &exe,
                    &out,
                );
                assert_eq!(
                    out.status.code(),
                    Some(expected),
                    "missing conversion scope must leave its owner unreleased: {}",
                    String::from_utf8_lossy(&out.stderr)
                );
            }
            fwp::cgen::compile_c(&format!("{runtime}\n{probe}"), &exe, opt).unwrap();
            {
                let out = Command::new(&exe).output().unwrap();
                record_probe::save(
                    "record_conversion_ownership",
                    &format!("counted{opt}-normal"),
                    &format!("{runtime}\n{probe}"),
                    &exe,
                    &out,
                );
                assert!(out.status.success(), "counted {opt}: {out:?}");
            }

            {
                // Removing scalar-bit fixture cleanup leaves an allocation that
                // the field-count assertions do not detect. The ledger must.
                let leaked_probe = probe.replace("fwp_rc_free_obj(scalar_word);", "");
                assert_ne!(leaked_probe, probe);
                fwp::cgen::compile_c(&format!("{runtime}\n{leaked_probe}"), &exe, opt).unwrap();
                let leaked = Command::new(&exe).output().unwrap();
                record_probe::save(
                    "record_conversion_ownership",
                    &format!("counted{opt}-missing-release"),
                    &format!("{runtime}\n{leaked_probe}"),
                    &exe,
                    &leaked,
                );
                assert_eq!(leaked.status.code(), Some(90), "counted {opt}: {leaked:?}");
            }
            checked(
                Command::new(fwp)
                    .args(["build", "--memory", "dynamic"])
                    .arg(&src)
                    .args([opt, "-o"])
                    .arg(&exe)
                    .env("FWP_STACK", "0"),
            );
            let out = checked(&mut Command::new(&exe));
            assert_eq!(out.stdout, reference.stdout, "holder {holder}");
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn scalar_projection_skips_unrelated_field_owners_and_preserves_cleanup() {
    let dir = std::env::temp_dir().join(format!("fwp-scalar-projection-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("projection.fwp");
    let cfile = dir.join("projection.c");
    std::fs::write(
        &source,
        include_str!("fixtures/scalar_record_projection.fwp"),
    )
    .unwrap();
    let fwp = env!("CARGO_BIN_EXE_fwp");
    let reference = checked(
        Command::new(fwp)
            .env("FWP_NO_OPT", "1")
            .args(["run", "--interp"])
            .arg(&source),
    );
    checked(
        Command::new(fwp)
            .env_remove("FWP_NO_OPT")
            .args([
                "build", "--fn", "probe", "--memory", "dynamic", "--emit-c", "-O2",
            ])
            .arg(&source)
            .arg("-o")
            .arg(&cfile),
    );
    let mut emitted = std::fs::read_to_string(&cfile).unwrap();
    let mut probe = include_str!("fixtures/scalar_record_projection_probe.c").to_owned();
    for name in ["numeric", "text"] {
        let start = emitted
            .find(&format!("/* {name} :"))
            .expect("exported projection");
        let id = emitted[start..]
            .split("static V f")
            .nth(1)
            .unwrap()
            .split('(')
            .next()
            .unwrap();
        probe = probe.replace(&format!("@{name}@"), &format!("f{id}"));
        if name == "numeric" {
            let entry = emitted.find(&format!("static V f{id}(V l0) {{")).unwrap();
            let end = entry + emitted[entry..].find("\n}\n").unwrap() + 3;
            let body = &emitted[entry..end];
            assert!(
                body.contains("FWP_TICK();"),
                "projection must preserve its entry tick"
            );
            let interrupted = body.replace(
                "FWP_TICK();",
                "if (projection_fail) fwp_fail(0, NULL); FWP_TICK();",
            );
            emitted.replace_range(entry..end, &interrupted);
        }
    }
    let measured = emitted
        .replace("typedef uint64_t V;", "typedef uint64_t V;\nstatic int projection_active, projection_fail;\nstatic size_t projection_dups;")
        .replace("static inline void fwp_rc_dup(V v) {", "static inline void fwp_rc_dup(V v) {\n    if (projection_active) projection_dups++;")
        .replace("int main(int argc, char **argv)", "int original_main(int argc, char **argv)") + &probe;
    // Build ordinary main separately so source output is checked against the raw
    // interpreter as well as the direct exported-entry ownership observations.
    checked(
        Command::new(fwp)
            .env_remove("FWP_NO_OPT")
            .args(["build", "--memory", "dynamic", "--emit-c", "-O2"])
            .arg(&source)
            .arg("-o")
            .arg(&cfile),
    );
    let main_code = std::fs::read_to_string(&cfile).unwrap();
    let mut failures = Vec::new();
    for opt in ["-O1", "-O2"] {
        let executable = dir.join(format!("main{opt}.exe"));
        fwp::cgen::compile_c(&main_code, &executable, opt).unwrap();
        let actual = Command::new(&executable).output().unwrap();
        if !actual.status.success()
            || actual.stdout != reference.stdout
            || actual.stderr != reference.stderr
        {
            failures.push(format!("main/{opt}: {actual:?}"));
        }
        for (label, code, expected) in [
            ("owners", measured.clone(), 0),
            (
                "extra-owner",
                measured.replace(
                    "/* extra-owner-control */",
                    "if (!text) { fwp_rc_dup(scalar); fwp_rc_drop(scalar); }",
                ),
                243,
            ),
            (
                "missing-free",
                measured.replace(
                    "fwp_mem_free((void *)(uintptr_t)value);",
                    "/* omitted physical release */",
                ),
                247,
            ),
        ] {
            let executable = dir.join(format!("{label}{opt}.exe"));
            fwp::cgen::compile_c(&code, &executable, opt).unwrap();
            let actual = Command::new(&executable).output().unwrap();
            record_probe::save(
                "scalar-projection",
                &format!("{label}{opt}"),
                &code,
                &executable,
                &actual,
            );
            if actual.status.code() != Some(expected)
                || !actual.stdout.is_empty()
                || !actual.stderr.is_empty()
            {
                failures.push(format!(
                    "{label}/{opt}: expected {expected}, got {actual:?}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    std::fs::remove_dir_all(dir).unwrap();
}
