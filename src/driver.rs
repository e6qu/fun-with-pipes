//! Compilation driver: loads modules (the embedded standard library, the
//! root file and its imports) and runs the front end.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::ast::{Decl, Module, NodeId};
use crate::diag::{render_all, Diagnostic, SourceMap, Span};
use crate::env::Env;
use crate::infer::{check_program, Typed};
use crate::interp::{Ctl, Interp};
use crate::parser::parse_module_recover;

/// Embedded standard library sources, all forming the `std` module.
pub const STD_SOURCES: &[(&str, &str)] = &[
    ("<std>/prelude.fwp", include_str!("../lib/prelude.fwp")),
    ("<std>/list.fwp", include_str!("../lib/list.fwp")),
    ("<std>/option.fwp", include_str!("../lib/option.fwp")),
    ("<std>/string.fwp", include_str!("../lib/string.fwp")),
    (
        "<std>/collections.fwp",
        include_str!("../lib/collections.fwp"),
    ),
    ("<std>/iter.fwp", include_str!("../lib/iter.fwp")),
    ("<std>/io.fwp", include_str!("../lib/io.fwp")),
    ("<std>/fs.fwp", include_str!("../lib/fs.fwp")),
    ("<std>/process.fwp", include_str!("../lib/process.fwp")),
    ("<std>/cli.fwp", include_str!("../lib/cli.fwp")),
    ("<std>/csv.fwp", include_str!("../lib/csv.fwp")),
    ("<std>/numeric.fwp", include_str!("../lib/numeric.fwp")),
    ("<std>/autodiff.fwp", include_str!("../lib/autodiff.fwp")),
    ("<std>/ternary.fwp", include_str!("../lib/ternary.fwp")),
    ("<std>/simd.fwp", include_str!("../lib/simd.fwp")),
    ("<std>/tensor.fwp", include_str!("../lib/tensor.fwp")),
    ("<std>/task.fwp", include_str!("../lib/task.fwp")),
    ("<std>/grpc.fwp", include_str!("../lib/grpc.fwp")),
    ("<std>/net.fwp", include_str!("../lib/net.fwp")),
    ("<std>/tls.fwp", include_str!("../lib/tls.fwp")),
    ("<std>/json.fwp", include_str!("../lib/json.fwp")),
    ("<std>/url.fwp", include_str!("../lib/url.fwp")),
    ("<std>/log.fwp", include_str!("../lib/log.fwp")),
    ("<std>/http.fwp", include_str!("../lib/http.fwp")),
    ("<std>/websocket.fwp", include_str!("../lib/websocket.fwp")),
    ("<std>/rest.fwp", include_str!("../lib/rest.fwp")),
    ("<std>/mcp.fwp", include_str!("../lib/mcp.fwp")),
    ("<std>/ffi.fwp", include_str!("../lib/ffi.fwp")),
];

/// Library modules that are parsed and checked only when a program imports
/// them: the module's name, its file and its source.
pub const LIBRARY_MODULES: &[(&str, &str, &str)] = &[
    ("real", "<std>/real.fwp", include_str!("../lib/real.fwp")),
    ("prng", "<std>/prng.fwp", include_str!("../lib/prng.fwp")),
    (
        "special",
        "<std>/special.fwp",
        include_str!("../lib/special.fwp"),
    ),
    ("dist", "<std>/dist.fwp", include_str!("../lib/dist.fwp")),
    ("stats", "<std>/stats.fwp", include_str!("../lib/stats.fwp")),
    (
        "linear",
        "<std>/linear.fwp",
        include_str!("../lib/linear.fwp"),
    ),
    (
        "fourier",
        "<std>/fourier.fwp",
        include_str!("../lib/fourier.fwp"),
    ),
    (
        "sparse",
        "<std>/sparse.fwp",
        include_str!("../lib/sparse.fwp"),
    ),
    (
        "interpolate",
        "<std>/interpolate.fwp",
        include_str!("../lib/interpolate.fwp"),
    ),
    (
        "integrate",
        "<std>/integrate.fwp",
        include_str!("../lib/integrate.fwp"),
    ),
    ("root", "<std>/root.fwp", include_str!("../lib/root.fwp")),
    (
        "optimize",
        "<std>/optimize.fwp",
        include_str!("../lib/optimize.fwp"),
    ),
    ("ode", "<std>/ode.fwp", include_str!("../lib/ode.fwp")),
    (
        "hash-map",
        "<std>/hash-map.fwp",
        include_str!("../lib/hash-map.fwp"),
    ),
    (
        "hash-set",
        "<std>/hash-set.fwp",
        include_str!("../lib/hash-set.fwp"),
    ),
    ("deque", "<std>/deque.fwp", include_str!("../lib/deque.fwp")),
    (
        "priority-queue",
        "<std>/priority-queue.fwp",
        include_str!("../lib/priority-queue.fwp"),
    ),
];

/// Whether a module belongs to the library rather than to the user.
pub fn is_library_module(name: &str) -> bool {
    name == "std" || LIBRARY_MODULES.iter().any(|(n, _, _)| *n == name)
}

/// A program that imports every library module, to run their tests.
pub fn import_library_modules() -> String {
    LIBRARY_MODULES
        .iter()
        .map(|(name, _, _)| format!("import {name}\n"))
        .collect()
}

pub struct Compilation {
    pub sm: SourceMap,
    /// The file id of the root source in `sm`.
    pub root: u32,
    pub env: Env,
    pub typed: Typed,
    pub warnings: Vec<Diagnostic>,
}

impl Compilation {
    pub fn render_warnings(&self) -> String {
        render_all(&self.warnings, &self.sm)
    }
}

/// Front-end failure: the diagnostics (errors, and the warnings found
/// before them), rendered and as data.
#[derive(Debug)]
pub struct Failure {
    pub rendered: String,
    pub diagnostics: Vec<Diagnostic>,
    /// The files the diagnostics' spans refer to.
    pub sm: SourceMap,
    /// The file id of the root source in `sm` (`u32::MAX` if it was not
    /// loaded).
    pub root: u32,
}

impl Failure {
    fn new(diagnostics: Vec<Diagnostic>, sm: &SourceMap, root: u32) -> Failure {
        Failure {
            rendered: render_all(&diagnostics, sm),
            diagnostics,
            sm: sm.clone(),
            root,
        }
    }
}

struct Loader {
    sm: SourceMap,
    next_id: NodeId,
    modules: Vec<(String, HashSet<String>, Vec<Decl>)>,
    /// Imported modules and the file each was loaded from.
    loaded: HashMap<String, Option<PathBuf>>,
    errors: Vec<Diagnostic>,
    /// Keep the tests of library modules. Only a run of those tests needs
    /// them; for every other program, checking them would be wasted time.
    library_tests: bool,
}

impl Loader {
    /// Parse a file, recording every syntax error. Returns the
    /// declarations that parsed when there was no error.
    fn parse(&mut self, name: &str, text: &str, library: bool) -> Option<Module> {
        let phase = crate::compile_profile::phase(if library {
            "parse-library"
        } else {
            "parse-input"
        });
        phase.count("source_bytes", text.len());
        let file = self.sm.add(name.to_string(), text.to_string());
        let (mut m, errors) = parse_module_recover(text, file, &mut self.next_id);
        if library && !self.library_tests {
            m.decls.retain(|decl| !matches!(decl, Decl::Test { .. }));
        }
        let ok = errors.is_empty();
        self.errors.extend(errors);
        ok.then_some(m)
    }

    fn add_module(&mut self, module: &str, m: Module, dir: Option<&Path>) {
        let mut imports = HashSet::new();
        for d in &m.decls {
            if let Decl::Import { module: imp, span } = d {
                imports.insert(imp.clone());
                self.load_import(imp, *span, dir);
            }
        }
        self.modules.push((module.to_string(), imports, m.decls));
    }

    fn load_import(&mut self, name: &str, span: Span, dir: Option<&Path>) {
        if name == "std" || name == "main" {
            self.errors.push(Diagnostic::error(
                span,
                format!("`{}` is a reserved module name", name),
            ));
            return;
        }
        let file_name = format!("{}.fwp", name.replace('.', "/"));
        let path = dir.map(|d| d.join(&file_name));
        let canonical = path.as_deref().and_then(canonical_path);
        if let Some((_, file, text)) = LIBRARY_MODULES.iter().find(|(n, _, _)| *n == name) {
            if canonical.is_some() {
                self.errors.push(Diagnostic::error(
                    span,
                    format!(
                        "`{name}` is a library module, but `{file_name}` also exists here; rename that file"
                    ),
                ));
            } else if self.loaded.insert(name.to_string(), None).is_none() {
                if let Some(m) = self.parse(file, text, true) {
                    self.add_module(name, m, None);
                }
            }
            return;
        }
        if let Some(prev) = self.loaded.get(name) {
            if prev.is_some() && canonical.is_some() && *prev != canonical {
                self.errors.push(Diagnostic::error(
                    span,
                    format!(
                        "module `{}` is imported from two different files; module names must be unique",
                        name
                    ),                ));
            }
            return;
        }
        self.loaded.insert(name.to_string(), canonical);
        if let Some(path) = path {
            let source = {
                let _phase = crate::compile_profile::phase("load-import");
                std::fs::read_to_string(&path)
            };
            if let Ok(text) = source {
                if let Some(m) = self.parse(&path.to_string_lossy(), &text, false) {
                    let sub = path.parent().map(Path::to_path_buf);
                    self.add_module(name, m, sub.as_deref());
                }
                return;
            }
        }
        self.errors.push(Diagnostic::error(
            span,
            format!("cannot find module `{}` (looked for `{}`)", name, file_name),
        ));
    }
}

/// The canonical form of an existing file's path. WASI has no `realpath`
/// (nor symbolic links in the playground), so there `.` and `..` are
/// resolved by hand.
fn canonical_path(p: &Path) -> Option<PathBuf> {
    if let Ok(c) = std::fs::canonicalize(p) {
        return Some(c);
    }
    if !cfg!(target_family = "wasm") || !p.exists() {
        return None;
    }
    let abs = std::env::current_dir().ok()?.join(p);
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    Some(out)
}

/// Type-check a root source text.
pub fn check_source(name: &str, text: &str, dir: Option<&Path>) -> Result<Compilation, Failure> {
    check_source_with(name, text, dir, None)
}

/// Type-check a root source text with generated declarations added to
/// its module (`extra`: a file name and its text, such as the `main` of a
/// REST server, `src/rest.rs`).
pub fn check_source_with(
    name: &str,
    text: &str,
    dir: Option<&Path>,
    extra: Option<(&str, &str)>,
) -> Result<Compilation, Failure> {
    check_source_options(name, text, dir, extra, None, false)
}

pub(crate) fn check_repl_source(
    name: &str,
    text: &str,
    dir: &Path,
    entry: &str,
) -> Result<Compilation, Failure> {
    check_source_options(name, text, Some(dir), None, Some(entry.to_string()), false)
}

fn check_source_options(
    name: &str,
    text: &str,
    dir: Option<&Path>,
    extra: Option<(&str, &str)>,
    interactive_root: Option<String>,
    library_tests: bool,
) -> Result<Compilation, Failure> {
    let _phase = crate::compile_profile::phase("front-end");
    let mut ld = Loader {
        sm: SourceMap::default(),
        next_id: 0,
        modules: Vec::new(),
        loaded: HashMap::new(),
        errors: Vec::new(),
        library_tests,
    };
    let mut std_decls = Vec::new();
    for (n, src) in STD_SOURCES {
        if let Some(m) = ld.parse(n, src, true) {
            std_decls.extend(m.decls);
        }
    }
    let generated = {
        let _phase = crate::compile_profile::phase("generate-library-declarations");
        crate::stdgen::numeric_impls()
    };
    if let Some(m) = ld.parse("<std>/numeric-impls.fwp", &generated, true) {
        std_decls.extend(m.decls);
    }
    ld.modules.push(("std".into(), HashSet::new(), std_decls));
    let root = ld.sm.files.len() as u32;
    if let Some(mut m) = ld.parse(name, text, false) {
        if let Some((xname, xtext)) = extra {
            if let Some(x) = ld.parse(xname, xtext, false) {
                m.decls.extend(x.decls);
            }
        }
        ld.add_module("main", m, dir);
    }
    if !ld.errors.is_empty() {
        return Err(Failure::new(ld.errors, &ld.sm, root));
    }
    let macros = crate::macros::macro_names(&ld.modules)
        .into_values()
        .collect();
    let modules = match crate::macros::expand(ld.modules, &mut ld.next_id, &ld.sm) {
        Ok(m) => m,
        Err(errs) => return Err(Failure::new(errs, &ld.sm, root)),
    };
    let mut env = Env {
        interactive_root,
        next_node_id: ld.next_id,
        macros,
        ..Env::default()
    };
    env.collect(modules);
    let mut typed = Typed::default();
    if env.errors.is_empty() {
        check_program(&mut env, &mut typed);
    }
    let warnings = std::mem::take(&mut env.warnings);
    if !env.errors.is_empty() {
        let mut errs = std::mem::take(&mut env.errors);
        errs.sort_by_key(|d| (d.span.file, d.span.line, d.span.col));
        errs.dedup_by(|a, b| a.span == b.span && a.message == b.message);
        let mut all = warnings;
        all.extend(errs);
        return Err(Failure::new(all, &ld.sm, root));
    }
    Ok(Compilation {
        sm: ld.sm,
        root,
        env,
        typed,
        warnings,
    })
}

pub fn check_file(path: &Path) -> Result<Compilation, Failure> {
    check_file_options(path, false)
}

fn check_file_options(path: &Path, library_tests: bool) -> Result<Compilation, Failure> {
    let load = crate::compile_profile::phase("load-root");
    let text = std::fs::read_to_string(path).map_err(|e| {
        let d = Diagnostic::error(
            Span::DUMMY,
            format!("cannot read {}: {}", path.display(), e),
        );
        Failure::new(vec![d], &SourceMap::default(), u32::MAX)
    })?;
    drop(load);
    let name = path.to_string_lossy();
    check_source_options(&name, &text, path.parent(), None, None, library_tests)
}

/// Render `name : type` lines for the bindings of the main module.
pub fn signatures(c: &Compilation) -> String {
    let mut out = String::new();
    for i in crate::infer::module_bindings(&c.env, "main") {
        let b = &c.env.bindings[i];
        let g = &c.env.globals[&b.name];
        if let Some(s) = &g.scheme {
            out.push_str(&format!(
                "{} : {}\n",
                crate::types::display_name(&b.name),
                show_scheme(&c.env, s)
            ));
        }
    }
    out
}

/// Render a scheme as `type where C[a], ...`.
pub fn show_scheme(env: &Env, s: &crate::env::Scheme) -> String {
    let mut p = crate::types::Printer::new(&env.table);
    let mut all: Vec<&crate::types::Type> = vec![&s.ty];
    for pr in &s.preds {
        all.extend(pr.args.iter());
    }
    p.prepare(&all);
    let mut out = p.show(&s.ty);
    if !s.preds.is_empty() {
        let rank = |n: &str| match n {
            "std::IntLit" | "std::FloatLit" => 3,
            "std::Dup" => 4,
            n if crate::solve::STRUCTURAL.contains(&n) => 2,
            n if crate::env::BUILTIN_CLASSES.contains(&n.trim_start_matches("std::")) => 1,
            _ => 0,
        };
        let mut preds = s.preds.clone();
        preds.sort_by_key(|p| rank(&p.trait_name));
        let ps: Vec<String> = preds
            .iter()
            .map(|pr| {
                let args: Vec<String> = pr.args.iter().map(|a| p.show(a)).collect();
                format!(
                    "{}[{}]",
                    crate::types::display_name(&pr.trait_name),
                    args.join(", ")
                )
            })
            .collect();
        out.push_str(" where ");
        out.push_str(&ps.join(", "));
    }
    out
}

/// Lower a checked program to IR, with the doc comments of its files.
pub fn lower(
    c: Compilation,
    roots: crate::mono::Roots,
) -> Result<(Compilation, crate::ir::Program), Failure> {
    match crate::mono::lower(&c.env, &c.typed, roots) {
        Ok(mut p) => {
            p.docs = crate::cli::Docs::from_sources(&c.sm, c.root);
            if let Err(d) = crate::rpc::annotate(&mut p, &c) {
                return Err(Failure::new(vec![d], &c.sm, c.root));
            }
            Ok((c, p))
        }
        Err(d) => Err(Failure::new(vec![d], &c.sm, c.root)),
    }
}

/// Check and lower a file to IR.
pub fn compile_file(
    path: &Path,
    roots: crate::mono::Roots,
) -> Result<(Compilation, crate::ir::Program), Failure> {
    let c = check_file_options(path, roots.std_tests)?;
    lower(c, roots)
}

/// Check and lower source text to IR.
pub fn compile_source(
    name: &str,
    text: &str,
    roots: crate::mono::Roots,
) -> Result<(Compilation, crate::ir::Program), Failure> {
    compile_source_in(name, text, None, roots)
}

/// Check and lower source text whose imports are found in `dir`.
pub fn compile_source_in(
    name: &str,
    text: &str,
    dir: Option<&Path>,
    roots: crate::mono::Roots,
) -> Result<(Compilation, crate::ir::Program), Failure> {
    let c = check_source_options(name, text, dir, None, None, roots.std_tests)?;
    lower(c, roots)
}

/// The file name of a program read from standard input (`fwp run -`).
pub const STDIN_NAME: &str = "<stdin>";

/// Read a program from standard input.
pub fn read_stdin() -> std::io::Result<String> {
    let mut buf = Vec::new();
    crate::sys::Input.read_to_end(&mut buf)?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Type-check the program at `path`, or standard input when `path` is
/// `-` (its imports are then found in the current directory).
pub fn check_input(path: &str) -> Result<Compilation, Failure> {
    check_input_options(path, false)
}

fn check_input_options(path: &str, library_tests: bool) -> Result<Compilation, Failure> {
    if path != "-" {
        return check_file_options(Path::new(path), library_tests);
    }
    let text = read_stdin().map_err(|e| {
        let d = Diagnostic::error(Span::DUMMY, format!("cannot read standard input: {}", e));
        Failure::new(vec![d], &SourceMap::default(), u32::MAX)
    })?;
    let dir = Some(Path::new("."));
    check_source_options(STDIN_NAME, &text, dir, None, None, library_tests)
}

/// Check and lower the program at `path` (`-`: standard input) to IR.
pub fn compile_input(
    path: &str,
    roots: crate::mono::Roots,
) -> Result<(Compilation, crate::ir::Program), Failure> {
    let c = check_input_options(path, roots.std_tests)?;
    lower(c, roots)
}

/// Why tasks cannot run in a WebAssembly host without fibers.
pub const WASM_NO_TASKS: &str =
    "tasks need a WebAssembly host with JavaScript Promise Integration (JSPI)";

/// Whether this build of fwp can run tasks: natively always; in
/// WebAssembly when the host switches fibers (web/fibers.js).
pub fn tasks_available() -> bool {
    #[cfg(target_family = "wasm")]
    return crate::fiber::available();
    #[cfg(not(target_family = "wasm"))]
    true
}

/// Why the interpreter of the WebAssembly build of fwp cannot run `prog`:
/// it has no sockets, no processes and no `dlopen` (so no foreign C
/// functions), and tasks only where the host provides fibers (with
/// JavaScript Promise Integration). These are the effects the
/// `wasm32-wasi` target rejects too, checked when the program is lowered,
/// before it starts.
pub fn wasm_host_unsupported(prog: &crate::ir::Program) -> Option<String> {
    const BUILD: &str = "the WebAssembly build of fwp";
    if crate::cgen::uses_services(prog) {
        return Some(format!(
            "services (gRPC calls) are not available in {}",
            BUILD
        ));
    }
    if let Some((effect, sym)) = crate::cgen::wasm_missing_effect(prog) {
        return Some(format!(
            "{} does not provide the `{}` effect (used by `{}`)",
            BUILD, effect, sym
        ));
    }
    if let Some(sym) = crate::cgen::async_prim(prog) {
        if !tasks_available() {
            return Some(format!(
                "{} does not provide the `Async` effect (used by `{}`) in this host: {}",
                BUILD, sym, WASM_NO_TASKS
            ));
        }
    }
    prog.funcs.iter().find_map(|f| match &f.body {
        crate::ir::Body::ForeignC { symbol, .. } => Some(format!(
            "foreign C functions are not available in {} (`{}`)",
            BUILD, symbol
        )),
        _ => None,
    })
}

/// The stack of the WebAssembly build of fwp, in bytes. It must match the
/// `-zstack-size` linker argument in `.cargo/config.toml`.
pub const WASM_STACK_SIZE: usize = 512 << 20;

/// Run `f` on a thread with a large stack (deeply recursive tacit code).
/// WebAssembly has no threads: `f` runs on the main stack, whose size is
/// set at link time ([`WASM_STACK_SIZE`]).
#[cfg(target_family = "wasm")]
pub fn with_big_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    crate::interp::set_stack_limit(WASM_STACK_SIZE);
    f()
}

/// Run `f` on a thread with a large stack (deeply recursive tacit code).
#[cfg(not(target_family = "wasm"))]
pub fn with_big_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let size: usize = if cfg!(target_pointer_width = "64") {
        4 << 30
    } else {
        256 << 20
    };
    std::thread::Builder::new()
        .stack_size(size)
        .spawn(move || {
            crate::interp::set_stack_limit(size);
            f()
        })
        .expect("spawn interpreter thread")
        .join()
        .expect("interpreter thread panicked")
}

/// Run the tests of a program; returns (passed, failed).
pub fn run_tests(
    prog: &crate::ir::Program,
    out: &mut (dyn std::io::Write + Send),
) -> (usize, usize) {
    let (mut pass, mut fail) = (0, 0);
    for (name, id) in &prog.tests {
        let r = Interp::new(prog, Box::new(&mut *out)).and_then(|mut it| it.call_root(*id, vec![]));
        let status = match r {
            Ok(v) if v.as_bool() => {
                pass += 1;
                "ok".to_string()
            }
            Ok(_) => {
                fail += 1;
                "FAILED".to_string()
            }
            Err(Ctl::Fail(v, mt)) => {
                fail += 1;
                format!(
                    "FAILED (error: {})",
                    crate::value::display(&v, &mt, prog, true)
                )
            }
            Err(Ctl::Trap(m)) => {
                fail += 1;
                format!("FAILED (trap: {})", m)
            }
            Err(Ctl::Exit(c)) => {
                fail += 1;
                format!("FAILED (exit {})", c)
            }
            Err(Ctl::Cancelled) => {
                fail += 1;
                "FAILED (cancelled)".to_string()
            }
        };
        let _ = writeln!(out, "test {} ... {}", name, status);
    }
    (pass, fail)
}
