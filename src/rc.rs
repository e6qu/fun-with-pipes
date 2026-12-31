//! Reference counting, as in Perceus: explicit `Dup` and `Drop` in the IR,
//! so that a value is freed as soon as its last reference goes, without a
//! collector. This pass runs after every other one; `check` verifies what
//! it produces.
//!
//! The ownership discipline:
//! - Ordinary functions own their parameters and return an owned value.
//!   Proved direct-call parameters can instead remain owned by the caller;
//!   constructors own their fields. A primitive's explicit contract says which
//!   arguments it borrows, consumes or shares. C and remote calls borrow their
//!   arguments; the caller keeps their owners through the call.
//! - Building a record or a variant, or applying a closure, consumes the
//!   parts.
//! - `match` and field access borrow the value they look into; a field
//!   that is kept gets a `Dup`, and a variable bound by a pattern gets one
//!   where its arm uses it.
//! - A local that the rest of its scope does not use is dropped right
//!   away: at its binding, or at the start of an arm that does not use it.
//! - Within a sequence of subexpressions (arguments, a `let`'s value and
//!   body), the last one that uses a local owns it and the earlier ones
//!   borrow it, so a local used several times is duplicated only where a
//!   use needs a reference of its own.
//!
//! Only locals whose representation may hold an owned pointer take part. Inline
//! numeric values, `Bool`, `()` and fieldless variants need no counts. Boxed wide
//! numbers still have owned storage.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::ir::*;

pub(crate) mod borrows;
pub(crate) mod unique;

type Set = BTreeSet<Local>;

/// Whether values of type `t` are counted: records and variants, which
/// compiled code allocates and may come to own alone, and arrays, maps
/// and sets, which some primitives update in place when unique
/// (`prim_consumes`). Strings and bytes participate when a primitive returns
/// an owned leaf; unknown runtime/FFI boundaries still promote them to sharing.
/// Compiled dynamic applications own closures and typed captures; task
/// handles own cached results, and channels own queued elements. Unknown
/// callbacks and other runtime values
/// remain shared. Unboxed numbers, `Bool`, `()` and fieldless variants need no
/// count. A type this pass does not know (`unknown`) is counted.
pub fn needs_rc(shapes: &Shapes, t: &MT) -> bool {
    match t {
        MT::Record(fs) => !fs.is_empty(),
        MT::Con(n, _)
            if n == "?"
                || is_container(n)
                || matches!(
                    n.as_str(),
                    "std::String"
                        | "std::Bytes"
                        | "std::I128"
                        | "std::U128"
                        | "std::F128"
                        | "std::Task"
                        | "std::Channel"
                        | "std::WeakChannel"
                        | "std::GrpcCell"
                        | "std::H2Stream"
                        | "std::File"
                        | "std::UdpSocket"
                        | "std::Conn"
                        | "std::Listener"
                ) =>
        {
            true
        }
        MT::Con(..) => match shapes.get(t) {
            Some(TypeShape::Adt(vs)) => vs.iter().any(|(_, fs)| !fs.is_empty()),
            Some(TypeShape::Record(fs)) => !fs.is_empty(),
            _ => false,
        },
        MT::Fun(..) => true,
        MT::Nat(_) => false,
    }
}

/// The type of a local this pass adds whose type no expression gives: it
/// is counted.
fn unknown() -> MT {
    MT::Con("?".into(), vec![])
}

/// Whether a call takes ownership of argument `j`: ordinary function/constructor
/// arguments without a proved borrow, and primitive Consume arguments.
pub fn consumes_arg(prog: &Program, id: FuncId, j: usize) -> bool {
    match &prog.funcs[id].body {
        Body::Expr(_) => !prog
            .borrowed_parameters
            .get(&id)
            .is_some_and(|ps| ps.contains(&(j as Local))),
        Body::Ctor(_) | Body::RegionEntry { .. } => true,
        Body::PackedRecordFold { .. } => j == 0,
        Body::OwnedScalarArrayMap { .. } => j + 1 == prog.funcs[id].arity as usize,
        Body::PackedRecordPairs { .. } => j == 0,
        Body::OwnedScalarBufferZip {
            slot,
            consume_array,
            ..
        } => *consume_array || j == 1 - slot,
        Body::DirectAdScope { .. }
        | Body::PackedRecordMap { .. }
        | Body::ScalarBufferMap { .. }
        | Body::ScalarBufferZip { .. }
        | Body::RangeZip { .. }
        | Body::PackedRecordRangeZip { .. }
        | Body::RegionCtor(_)
        | Body::ForeignC { .. }
        | Body::Remote(_) => false,
        Body::Prim(s) => prim_consumes(s, j),
    }
}

/// Arrays, maps and sets: what the runtime allocates and some primitives
/// update in place when compiled code holds the only reference.
pub fn is_container(name: &str) -> bool {
    matches!(name, "std::Array" | "std::Map" | "std::Set")
}

/// Whether the shared primitive contract transfers this reference.
pub fn prim_consumes(sym: &str, j: usize) -> bool {
    crate::ownership::primitive(sym)
        .is_some_and(|c| c.argument(j) == crate::ownership::Argument::Consume)
}

/// Historical name: consumed arguments also avoid runtime sharing.
pub fn prim_reads_only(sym: &str, j: usize) -> bool {
    crate::ownership::primitive(sym)
        .is_some_and(|c| c.argument(j) != crate::ownership::Argument::Share)
}

/// A direct temporary record can borrow its fields through a single-argument
/// primitive or direct worker with an explicit nonescape proof. The sequence pass keeps their
/// owners alive; the verifier and backend use this same representation rule.
/// Other records still consume their fields, including with stack storage off.
pub fn borrows_record_argument(prog: &Program, id: FuncId, j: usize, e: &Expr) -> bool {
    let funcs = &prog.funcs;
    let borrowed = &prog.borrowed_parameters;
    if funcs[id].arity != 1 || j != 0 || !matches!(e, Expr::Record(xs) if !xs.is_empty()) {
        return false;
    }
    if !matches!(
        funcs[id].ty.params(1).0.first().copied(),
        Some(MT::Record(_))
    ) {
        return false;
    }
    (matches!(&funcs[id].body, Body::Expr(_))
        && borrowed.get(&id).is_some_and(|ps| ps.contains(&0))
        || matches!(&funcs[id].body, Body::Prim(symbol)
        if crate::ownership::borrows_without_escape(symbol, j)
            && crate::ownership::primitive(symbol)
                .is_some_and(|c| c.argument(j) == crate::ownership::Argument::Borrow)))
        && crate::escape::stack_enabled()
}

/// Whether the primitive returns independently owned leaf or outer storage.
pub fn prim_fresh(sym: &str) -> bool {
    crate::ownership::primitive(sym).is_some_and(|c| {
        matches!(
            c.result,
            crate::ownership::ResultOwnership::FreshContainer
                | crate::ownership::ResultOwnership::FreshLeaf
                | crate::ownership::ResultOwnership::FreshTree
        )
    })
}

fn immediate_number(ty: &MT) -> bool {
    matches!(ty, MT::Con(name, args) if args.is_empty() && matches!(name.as_str(),
        "std::I8" | "std::I16" | "std::I32" | "std::I64" | "std::ISize" |
        "std::U8" | "std::U16" | "std::U32" | "std::U64" | "std::USize" |
        "std::F32" | "std::F64"))
}

/// Numeric cached-map borrows cannot cross a scheduler handoff or an unknown
/// callback. Check both the original span and its ownership-lowered form.
/// Initializing the cache happens before this span and retains normal effects.
fn cached_map_span(
    funcs: &[Func],
    shapes: &Shapes,
    locals: &[MT],
    local: Local,
    global: FuncId,
    body: &Expr,
) -> bool {
    let Some(function) = funcs.get(global) else {
        return false;
    };
    if function.arity != 0
        || locals.get(local as usize) != Some(&function.ty)
        || !matches!(&function.ty, MT::Con(name, fields)
            if name == "std::Map" && fields.len() == 2 && fields.iter().all(immediate_number))
    {
        return false;
    }
    // Lowering inserts releases between source expressions. Exclude resource,
    // task, closure and unknown destruction, not only explicit source effects.
    // Recursive destruction is not proved by this deliberately limited check.
    fn ordinary_drop(shapes: &Shapes, ty: &MT, visiting: &mut BTreeSet<MT>) -> bool {
        if !needs_rc(shapes, ty) {
            return true;
        }
        if !visiting.insert(ty.clone()) {
            return false;
        }
        let result = match ty {
            MT::Con(name, args)
                if matches!(name.as_str(), "std::Map" | "std::Set" | "std::Array") =>
            {
                args.iter().all(|ty| ordinary_drop(shapes, ty, visiting))
            }
            MT::Con(name, _)
                if matches!(
                    name.as_str(),
                    "std::String" | "std::Bytes" | "std::I128" | "std::U128" | "std::F128"
                ) =>
            {
                true
            }
            MT::Record(fields) => fields
                .iter()
                .all(|(_, ty)| ordinary_drop(shapes, ty, visiting)),
            MT::Con(..) => match shapes.get(ty) {
                Some(TypeShape::Record(fields)) => fields
                    .iter()
                    .all(|(_, ty)| ordinary_drop(shapes, ty, visiting)),
                Some(TypeShape::Adt(variants)) => variants
                    .iter()
                    .all(|(_, fields)| fields.iter().all(|ty| ordinary_drop(shapes, ty, visiting))),
                None | Some(TypeShape::Opaque | TypeShape::RegionLink { .. }) => false,
            },
            _ => false,
        };
        visiting.remove(ty);
        result
    }
    fn mentioned(e: &Expr, out: &mut Set) {
        match e {
            Expr::Trace(_, body) => mentioned(body, out),
            Expr::Local(local) => {
                out.insert(*local);
            }
            Expr::Const(_) | Expr::Func(_) => {}
            Expr::Let(local, value, body) => {
                out.insert(*local);
                mentioned(value, out);
                mentioned(body, out);
            }
            Expr::BorrowGlobal(local, _, body)
            | Expr::Dup(local, body)
            | Expr::Drop(local, body) => {
                out.insert(*local);
                mentioned(body, out);
            }
            Expr::Call(_, args) | Expr::Construct(_, args) | Expr::Record(args) => {
                for arg in args {
                    mentioned(arg, out);
                }
            }
            Expr::Apply(function, args) => {
                mentioned(function, out);
                for arg in args {
                    mentioned(arg, out);
                }
            }
            Expr::Field(base, _) => mentioned(base, out),
            Expr::SetFields(base, fields) => {
                mentioned(base, out);
                for (_, value) in fields {
                    mentioned(value, out);
                }
            }
            Expr::Match(value, arms) => {
                mentioned(value, out);
                for (pattern, body) in arms {
                    let mut bindings = Vec::new();
                    pat_binds(pattern, &mut bindings);
                    out.extend(bindings);
                    mentioned(body, out);
                }
            }
            Expr::ResourceRegion {
                parameters,
                bindings,
                body,
            } => {
                out.extend(parameters);
                out.extend(bindings);
                mentioned(body, out);
            }
        }
    }
    // Inlining leaves unused type slots behind. They cannot create a cleanup
    // action. Inspect actual reads and binders, including inserted releases.
    let mut relevant = Set::new();
    mentioned(body, &mut relevant);
    if !relevant.iter().all(|local| {
        locals
            .get(*local as usize)
            .is_some_and(|ty| ordinary_drop(shapes, ty, &mut BTreeSet::new()))
    }) {
        return false;
    }
    fn uses(e: &Expr, local: Local) -> bool {
        let mut found = Set::new();
        free(e, &mut found);
        found.contains(&local)
    }
    fn calculation(funcs: &[Func], e: &Expr) -> bool {
        match e {
            Expr::Local(_) | Expr::Const(_) => true,
            Expr::Field(base, _) => calculation(funcs, base),
            Expr::Let(_, value, body) => calculation(funcs, value) && calculation(funcs, body),
            Expr::Trace(_, body) | Expr::Dup(_, body) | Expr::Drop(_, body) => {
                calculation(funcs, body)
            }
            Expr::Call(id, args) => {
                let f = &funcs[*id];
                let (parameters, result) = f.ty.params(args.len());
                matches!(&f.body, Body::Prim(symbol) if matches!(symbol.as_str(),
                    "prim.add" | "prim.sub" | "prim.mul" | "prim.div" | "prim.rem" | "prim.neg" |
                    "wrapping.add" | "wrapping.sub" | "wrapping.mul" |
                    "eq" | "lt" | "le" | "gt" | "ge"))
                    && parameters.iter().all(|ty| immediate_number(ty))
                    && (immediate_number(result) || *result == MT::con("std::Bool"))
                    && args.iter().all(|arg| calculation(funcs, arg))
            }
            _ => false,
        }
    }
    fn read(funcs: &[Func], e: &Expr, local: Local) -> bool {
        let Expr::Call(id, args) = e else {
            return false;
        };
        let Body::Prim(symbol) = &funcs[*id].body else {
            return false;
        };
        let position = match symbol.as_str() {
            "map.get" if args.len() == 2 => 1,
            "map.size" if args.len() == 1 => 0,
            _ => return false,
        };
        matches!(args[position], Expr::Local(value) if value == local)
            && args.iter().enumerate().all(|(index, arg)| {
                index == position || (!uses(arg, local) && calculation(funcs, arg))
            })
    }
    fn span(funcs: &[Func], e: &Expr, local: Local, alive_after: bool) -> bool {
        if !uses(e, local) {
            return !alive_after || calculation(funcs, e);
        }
        match e {
            Expr::Let(_, value, tail) => {
                // A nested value may read the cache and then do more work.
                // That remaining work must also stay non-suspending whenever
                // the enclosing continuation will read the cache again.
                span(funcs, value, local, alive_after || uses(tail, local))
                    && span(funcs, tail, local, alive_after)
            }
            Expr::Dup(other, tail) | Expr::Drop(other, tail) if *other != local => {
                span(funcs, tail, local, alive_after)
            }
            _ => read(funcs, e, local),
        }
    }
    uses(body, local) && span(funcs, body, local, false)
}

struct Pass<'a> {
    prog: &'a Program,
    borrowed_parameters: &'a [Local],
    locals: Vec<MT>,
}

impl Pass<'_> {
    fn counted(&self, l: Local) -> bool {
        needs_rc(&self.prog.shapes, &self.locals[l as usize])
    }

    fn fresh(&mut self, t: MT) -> Local {
        self.locals.push(t);
        self.locals.len() as Local - 1
    }

    fn ty(&self, e: &Expr) -> MT {
        let func = |id: FuncId| &self.prog.funcs[id].ty;
        // Literal scalar representations determine their type. Nominal values
        // still need the surrounding signature or whole-value pattern binding.
        type_of(&func, &self.prog.shapes, &self.locals, e).unwrap_or_else(|| {
            if let Expr::Const(value) = e {
                let name = match value {
                    crate::value::Value::I8(_) => "std::I8",
                    crate::value::Value::I16(_) => "std::I16",
                    crate::value::Value::I32(_) => "std::I32",
                    crate::value::Value::I64(_) => "std::I64",
                    crate::value::Value::I128(_) => "std::I128",
                    crate::value::Value::U8(_) => "std::U8",
                    crate::value::Value::U16(_) => "std::U16",
                    crate::value::Value::U32(_) => "std::U32",
                    crate::value::Value::U64(_) => "std::U64",
                    crate::value::Value::U128(_) => "std::U128",
                    crate::value::Value::F16(_) => "std::F16",
                    crate::value::Value::BF16(_) => "std::BF16",
                    crate::value::Value::F32(_) => "std::F32",
                    crate::value::Value::F64(_) => "std::F64",
                    crate::value::Value::F128(_) => "std::F128",
                    crate::value::Value::Str(_) => "std::String",
                    crate::value::Value::Bytes(_) => "std::Bytes",
                    crate::value::Value::Trit(_) => "std::Trit",
                    crate::value::Value::Record(fields) if fields.is_empty() => return MT::unit(),
                    _ => return unknown(),
                };
                MT::con(name)
            } else {
                unknown()
            }
        })
    }

    /// The counted locals `e` reads that it does not bind.
    fn free(&self, e: &Expr) -> Set {
        let mut out = Set::new();
        free(e, &mut out);
        out.retain(|l| self.counted(*l));
        out
    }

    /// `e`, consuming exactly the references in `owned` (which hold every
    /// counted local `e` reads that is not in `borrowed`), with the locals
    /// in `borrowed` alive throughout. Returns an owned value.
    fn conv(&mut self, e: &Expr, owned: &Set, borrowed: &Set) -> Expr {
        self.conv_typed(e, owned, borrowed, &self.ty(e))
    }

    /// Carry monomorphic context into constructor fields when IR omits their
    /// nominal type. Expression-inferred types remain authoritative.
    fn conv_typed(&mut self, e: &Expr, owned: &Set, borrowed: &Set, expected: &MT) -> Expr {
        let known = self.ty(e);
        let ty = if known == unknown() { expected } else { &known };
        let fv = self.free(e);
        let dead: Vec<Local> = owned.difference(&fv).copied().collect();
        let owned: Set = owned.intersection(&fv).copied().collect();
        let out = self.exact(e, &owned, borrowed, ty);
        dead.into_iter()
            .rev()
            .fold(out, |b, l| Expr::Drop(l, Box::new(b)))
    }

    /// A local as an owned value.
    fn take(&mut self, l: Local, owned: &Set) -> Expr {
        if !self.counted(l) || owned.contains(&l) {
            Expr::Local(l)
        } else {
            Expr::Dup(l, Box::new(Expr::Local(l)))
        }
    }

    fn exact(&mut self, e: &Expr, owned: &Set, borrowed: &Set, expected: &MT) -> Expr {
        match e {
            Expr::Local(l) => self.take(*l, owned),
            Expr::Const(_) | Expr::Func(_) => e.clone(),
            Expr::Call(id, args) => {
                if args.len() == 1 && borrows_record_argument(self.prog, *id, 0, &args[0]) {
                    let Expr::Record(fields) = &args[0] else {
                        unreachable!()
                    };
                    let MT::Record(types) = self.prog.funcs[*id].ty.params(1).0[0] else {
                        unreachable!()
                    };
                    let types: Vec<_> = types.iter().map(|(_, ty)| ty.clone()).collect();
                    let modes = vec![Mode::Borrow; fields.len()];
                    let id = *id;
                    return self.seq_typed(fields, &modes, &types, owned, borrowed, move |xs| {
                        Expr::Call(id, vec![Expr::Record(xs)])
                    });
                }
                let modes: Vec<Mode> = (0..args.len())
                    .map(|j| {
                        if consumes_arg(self.prog, *id, j) {
                            Mode::Consume
                        } else {
                            Mode::Borrow
                        }
                    })
                    .collect();
                let id = *id;
                let types: Vec<MT> = self.prog.funcs[id]
                    .ty
                    .params(args.len())
                    .0
                    .into_iter()
                    .cloned()
                    .collect();
                self.seq_typed(args, &modes, &types, owned, borrowed, move |xs| {
                    Expr::Call(id, xs)
                })
            }
            Expr::Construct(tag, args) => {
                let modes = vec![Mode::Consume; args.len()];
                let tag = *tag;
                let fields = match self.prog.shapes.get(expected) {
                    Some(TypeShape::Adt(vs)) => vs
                        .get(tag as usize)
                        .map(|(_, fs)| fs.clone())
                        .unwrap_or_default(),
                    _ => Vec::new(),
                };
                self.seq_typed(args, &modes, &fields, owned, borrowed, move |xs| {
                    Expr::Construct(tag, xs)
                })
            }
            Expr::Record(args) => {
                let modes = vec![Mode::Consume; args.len()];
                let fields = record_fields(&self.prog.shapes, expected)
                    .map(|fs| fs.iter().map(|(_, ty)| ty.clone()).collect::<Vec<_>>())
                    .unwrap_or_default();
                self.seq_typed(args, &modes, &fields, owned, borrowed, Expr::Record)
            }
            Expr::Apply(f, args) => {
                let mut parts = vec![(**f).clone()];
                parts.extend(args.iter().cloned());
                let modes = vec![Mode::Consume; parts.len()];
                let ft = self.ty(f);
                let mut types = vec![ft.clone()];
                types.extend(ft.params(args.len()).0.into_iter().cloned());
                self.seq_typed(&parts, &modes, &types, owned, borrowed, |mut xs| {
                    let f = xs.remove(0);
                    Expr::Apply(Box::new(f), xs)
                })
            }
            // the copy borrows the record and consumes the new fields; the
            // fields it keeps get a reference each (in the runtime)
            Expr::SetFields(r, sets) => {
                let mut parts = vec![(**r).clone()];
                parts.extend(sets.iter().map(|(_, x)| x.clone()));
                let mut modes = vec![Mode::Consume; parts.len()];
                modes[0] = Mode::Borrow;
                let idx: Vec<u32> = sets.iter().map(|(i, _)| *i).collect();
                let base = self.ty(r);
                let base = if base == unknown() {
                    expected.clone()
                } else {
                    base
                };
                let fields = record_fields(&self.prog.shapes, &base);
                let mut types = vec![base.clone()];
                types.extend(idx.iter().map(|i| {
                    fields
                        .and_then(|fs| fs.get(*i as usize))
                        .map(|(_, ty)| ty.clone())
                        .unwrap_or_else(unknown)
                }));
                self.seq_typed(&parts, &modes, &types, owned, borrowed, move |mut xs| {
                    let r = xs.remove(0);
                    Expr::SetFields(Box::new(r), idx.iter().copied().zip(xs).collect())
                })
            }
            // a field is read from a borrowed record and kept with a Dup;
            // the record is dropped after when this was its last use
            Expr::Field(r, i) => {
                let (base, owned_base, bind) = match &**r {
                    Expr::Local(x) => (*x, owned.contains(x), None),
                    r => {
                        let t = self.ty(r);
                        let v = self.conv(r, owned, borrowed);
                        let tl = self.fresh(t);
                        (tl, self.counted(tl), Some(v))
                    }
                };
                let y = self.fresh(self.ty(e));
                let mut body = Expr::Local(y);
                if owned_base {
                    body = Expr::Drop(base, Box::new(body));
                }
                if self.counted(y) {
                    body = Expr::Dup(y, Box::new(body));
                }
                let read = Expr::Field(Box::new(Expr::Local(base)), *i);
                let out = Expr::Let(y, Box::new(read), Box::new(body));
                match bind {
                    Some(v) => Expr::Let(base, Box::new(v), Box::new(out)),
                    None => out,
                }
            }
            Expr::Let(x, v, b) => {
                if let Expr::Field(base, _) = &**v {
                    if record_fields(&self.prog.shapes, &self.locals[*x as usize]).is_none()
                        && matches!(&**base, Expr::Local(parent) if self.borrowed_parameters.contains(parent))
                    {
                        let mut aliases = borrowed.clone();
                        aliases.insert(*x);
                        let body = self.conv_typed(b, owned, &aliases, expected);
                        return Expr::Let(*x, v.clone(), Box::new(body));
                    }
                }
                let global = match &**v {
                    Expr::Func(id) => Some(*id),
                    Expr::Call(id, args) if args.is_empty() => Some(*id),
                    _ => None,
                };
                if let Some(id) = global.filter(|id| {
                    cached_map_span(
                        &self.prog.funcs,
                        &self.prog.shapes,
                        &self.locals,
                        *x,
                        *id,
                        b,
                    )
                }) {
                    let mut scope = borrowed.clone();
                    scope.insert(*x);
                    let body = self.conv_typed(b, owned, &scope, expected);
                    return Expr::BorrowGlobal(*x, id, Box::new(body));
                }
                if self.counted(*x) && Self::plain_read(v) {
                    if let Some(exposed) = self.forward_hash_field(*x, v, b) {
                        return self.conv_typed(&exposed, owned, borrowed, expected);
                    }
                }
                // Simplification may name a temporary tuple just before hash.
                // Expose only its immediate, sole call use: no intervening
                // evaluation or resource frame may move across its fields.
                let call = |e: &Expr| match e {
                    Expr::Call(id, args)
                        if args.len() == 1
                            && matches!(&args[0], Expr::Local(l) if l == x)
                            && borrows_record_argument(self.prog, *id, 0, v) =>
                    {
                        Some(Expr::Call(*id, vec![(**v).clone()]))
                    }
                    _ => None,
                };
                let exposed = match &**b {
                    Expr::Let(y, value, tail) if !self.free(tail).contains(x) => {
                        call(value).map(|value| Expr::Let(*y, Box::new(value), tail.clone()))
                    }
                    other => call(other),
                };
                if let Some(exposed) = exposed {
                    return self.conv_typed(&exposed, owned, borrowed, expected);
                }
                let fb = self.free(b);
                // the body owns what it uses; the value borrows those
                let vo: Set = owned.difference(&fb).copied().collect();
                let mut vb = borrowed.clone();
                vb.extend(owned.intersection(&fb));
                let local_ty = self.locals[*x as usize].clone();
                let v = self.conv_typed(v, &vo, &vb, &local_ty);
                let mut bo: Set = owned.intersection(&fb).copied().collect();
                if self.counted(*x) {
                    bo.insert(*x);
                }
                let b = self.conv_typed(b, &bo, borrowed, expected);
                Expr::Let(*x, Box::new(v), Box::new(b))
            }
            Expr::Match(s, arms) => {
                let mut fa = Set::new();
                for (_, b) in arms {
                    fa.extend(self.free(b));
                }
                // the scrutinee as a local the arms borrow
                let (scrut, bind) = match &**s {
                    Expr::Local(l) => (*l, None),
                    s => {
                        let so: Set = owned.difference(&fa).copied().collect();
                        let mut sb = borrowed.clone();
                        sb.extend(owned.intersection(&fa));
                        let mut t = self.ty(s);
                        if t == unknown() {
                            // Whole-value patterns carry the nominal type even
                            // when their constructor scrutinee has no typed local.
                            t = arms
                                .iter()
                                .find_map(|(pat, _)| match pat {
                                    Pat::Bind(l) => self
                                        .locals
                                        .get(*l as usize)
                                        .filter(|ty| **ty != unknown())
                                        .cloned(),
                                    _ => None,
                                })
                                .unwrap_or(t);
                        }
                        let v = self.conv_typed(s, &so, &sb, &t);
                        (self.fresh(t), Some(v))
                    }
                };
                let mut ao: Set = owned.intersection(&fa).copied().collect();
                if bind.is_some() && self.counted(scrut) {
                    ao.insert(scrut);
                }
                if bind.is_none() && owned.contains(&scrut) {
                    ao.insert(scrut);
                }
                let arms: Vec<(Pat, Expr)> = arms
                    .iter()
                    .map(|(p, b)| {
                        // the variables a pattern binds are borrowed from the
                        // scrutinee: those the arm uses get a reference
                        let mut bound = Vec::new();
                        pat_binds(p, &mut bound);
                        let used: Vec<Local> = {
                            let fb = self.free(b);
                            bound.into_iter().filter(|v| fb.contains(v)).collect()
                        };
                        let mut o = ao.clone();
                        o.extend(used.iter().copied());
                        let body = self.conv_typed(b, &o, borrowed, expected);
                        let body = used
                            .iter()
                            .rev()
                            .fold(body, |e, v| Expr::Dup(*v, Box::new(e)));
                        (p.clone(), body)
                    })
                    .collect();
                let m = Expr::Match(Box::new(Expr::Local(scrut)), arms);
                match bind {
                    Some(v) => Expr::Let(scrut, Box::new(v), Box::new(m)),
                    None => m,
                }
            }
            Expr::ResourceRegion {
                parameters,
                bindings,
                body,
            } => Expr::ResourceRegion {
                parameters: parameters.clone(),
                bindings: bindings.clone(),
                body: Box::new(self.conv_typed(body, owned, borrowed, expected)),
            },
            Expr::Trace(span, body) => Expr::Trace(
                span.clone(),
                Box::new(self.conv_typed(body, owned, borrowed, expected)),
            ),
            Expr::Dup(..) | Expr::Drop(..) | Expr::BorrowGlobal(..) => {
                unreachable!("reference counting runs once")
            }
        }
    }

    fn plain_read(e: &Expr) -> bool {
        matches!(e, Expr::Local(_) | Expr::Const(_))
            || matches!(e, Expr::Field(base, _) if matches!(&**base, Expr::Local(_)))
    }

    /// A record assembled from caller-borrowed parameters need not acquire
    /// owners merely to project fields or pass a temporary to a proved borrow.
    /// Whole-record escapes, unknown calls and resource boundaries keep owners.
    fn forward_parameter_record(&self, e: &Expr, local: Local, fields: &[Expr]) -> Option<Expr> {
        let rewrite = |e: &Expr| self.forward_parameter_record(e, local, fields);
        let many = |xs: &[Expr]| xs.iter().map(rewrite).collect::<Option<Vec<_>>>();
        Some(match e {
            Expr::Local(l) if *l == local => return None,
            Expr::Local(_) | Expr::Const(_) | Expr::Func(_) => e.clone(),
            Expr::Field(base, index) if matches!(&**base, Expr::Local(l) if *l == local) => {
                fields.get(*index as usize)?.clone()
            }
            Expr::Field(base, index) => Expr::Field(Box::new(rewrite(base)?), *index),
            Expr::Call(id, args) => {
                let mut values = Vec::with_capacity(args.len());
                for (index, value) in args.iter().enumerate() {
                    if matches!(value, Expr::Local(l) if *l == local) {
                        let record = Expr::Record(fields.to_vec());
                        if !borrows_record_argument(self.prog, *id, index, &record) {
                            return None;
                        }
                        values.push(record);
                    } else {
                        values.push(rewrite(value)?);
                    }
                }
                Expr::Call(*id, values)
            }
            Expr::Apply(function, args) => Expr::Apply(Box::new(rewrite(function)?), many(args)?),
            Expr::Record(values) => Expr::Record(many(values)?),
            Expr::Construct(tag, values) => Expr::Construct(*tag, many(values)?),
            Expr::SetFields(base, values) => Expr::SetFields(
                Box::new(rewrite(base)?),
                values
                    .iter()
                    .map(|(index, value)| Some((*index, rewrite(value)?)))
                    .collect::<Option<Vec<_>>>()?,
            ),
            Expr::Let(l, value, body) => {
                Expr::Let(*l, Box::new(rewrite(value)?), Box::new(rewrite(body)?))
            }
            Expr::Match(value, arms) => Expr::Match(
                Box::new(rewrite(value)?),
                arms.iter()
                    .map(|(pattern, body)| Some((pattern.clone(), rewrite(body)?)))
                    .collect::<Option<Vec<_>>>()?,
            ),
            Expr::Trace(..)
            | Expr::ResourceRegion { .. }
            | Expr::Dup(..)
            | Expr::Drop(..)
            | Expr::BorrowGlobal(..) => return None,
        })
    }

    /// Carry enclosing continuations before ownership lowering makes field
    /// reads into temporary owners. A nested match scrutinee may borrow storage
    /// that its enclosing arm still needs even when the alias's own binding
    /// body does not mention that owner again.
    fn forward_aliases(&self, e: &Expr, after: &BTreeSet<borrows::ReadPath>) -> Expr {
        let nested = |e: &Expr| self.forward_aliases(e, &BTreeSet::new());
        match e {
            Expr::Let(local, value, body) => {
                let body = self.forward_aliases(body, after);
                let mut continuation = after.clone();
                borrows::reads(&body, &mut continuation);
                let value = self.forward_aliases(value, &continuation);
                if let Expr::Record(fields) = &value {
                    if !fields.is_empty()
                        && fields.iter().all(|field| matches!(field, Expr::Local(l)
                            if self.borrowed_parameters.contains(l)
                                && !crate::resource::observable_type(&self.prog.funcs, &self.prog.shapes, &self.locals[*l as usize])))
                    {
                        if let Some(forwarded) = self.forward_parameter_record(&body, *local, fields) {
                            // Projections can expose fresh aliases of borrowed
                            // parameters after the body's first normalization.
                            return self.forward_aliases(&forwarded, after);
                        }
                    }
                }
                if Self::plain_read(&value)
                    && record_fields(&self.prog.shapes, &self.locals[*local as usize]).is_none()
                    && borrows::parameter_type(self.prog, &self.locals[*local as usize])
                    && !crate::resource::observable_type(
                        &self.prog.funcs,
                        &self.prog.shapes,
                        &self.locals[*local as usize],
                    )
                    && !crate::resource::anchored(&body, *local)
                {
                    if let Some(forwarded) =
                        self.forward_borrowed_alias(*local, &value, &body, after)
                    {
                        return forwarded;
                    }
                }
                Expr::Let(*local, Box::new(value), Box::new(body))
            }
            Expr::Match(scrutinee, arms) => {
                let arms: Vec<_> = arms
                    .iter()
                    .map(|(p, b)| (p.clone(), self.forward_aliases(b, after)))
                    .collect();
                let mut continuation = after.clone();
                for (_, body) in &arms {
                    borrows::reads(body, &mut continuation);
                }
                Expr::Match(
                    Box::new(self.forward_aliases(scrutinee, &continuation)),
                    arms,
                )
            }
            // Arguments and resource frames establish their own continuations.
            // Do not infer a borrow from reads in a sibling argument or outside
            // the original resource scope.
            Expr::Call(id, args) => Expr::Call(*id, args.iter().map(nested).collect()),
            Expr::Apply(function, args) => Expr::Apply(
                Box::new(nested(function)),
                args.iter().map(nested).collect(),
            ),
            Expr::Record(fields) => Expr::Record(fields.iter().map(nested).collect()),
            Expr::Construct(tag, fields) => {
                Expr::Construct(*tag, fields.iter().map(nested).collect())
            }
            Expr::Field(base, field) => Expr::Field(Box::new(nested(base)), *field),
            Expr::SetFields(base, fields) => Expr::SetFields(
                Box::new(nested(base)),
                fields.iter().map(|(i, v)| (*i, nested(v))).collect(),
            ),
            Expr::ResourceRegion {
                parameters,
                bindings,
                body,
            } => Expr::ResourceRegion {
                parameters: parameters.clone(),
                bindings: bindings.clone(),
                body: Box::new(nested(body)),
            },
            Expr::Trace(point, body) => Expr::Trace(point.clone(), Box::new(nested(body))),
            Expr::Dup(local, body) => Expr::Dup(*local, Box::new(nested(body))),
            Expr::Drop(local, body) => Expr::Drop(*local, Box::new(nested(body))),
            Expr::BorrowGlobal(local, id, body) => {
                Expr::BorrowGlobal(*local, *id, Box::new(nested(body)))
            }
            Expr::Local(_) | Expr::Const(_) | Expr::Func(_) => e.clone(),
        }
    }

    /// Replace a temporary alias's borrowed call arguments with the original
    /// read while that storage is needed after each call or is a caller-borrowed
    /// parameter, whose owner lasts for the entire call. This keeps destruction
    /// timing and field-sensitive liveness unchanged. Calls, traps
    /// and branch decisions stay in order; sequence lowering protects the owner
    /// through argument evaluation and failure. Escapes and resource scopes do
    /// not qualify.
    fn forward_borrowed_alias(
        &self,
        local: Local,
        value: &Expr,
        body: &Expr,
        after: &BTreeSet<borrows::ReadPath>,
    ) -> Option<Expr> {
        if !self.free(body).contains(&local) {
            return Some(body.clone());
        }
        match body {
            Expr::Call(id, args)
                if borrows::retained_read(value, after)
                    || matches!(value, Expr::Local(l) if self.borrowed_parameters.contains(l)) =>
            {
                let mut forwarded = Vec::with_capacity(args.len());
                for (j, arg) in args.iter().enumerate() {
                    if !self.free(arg).contains(&local) {
                        forwarded.push(arg.clone());
                        continue;
                    }
                    let borrows = match &self.prog.funcs[*id].body {
                        Body::Prim(symbol) => crate::ownership::primitive(symbol)
                            .is_some_and(|c| c.argument(j) == crate::ownership::Argument::Borrow),
                        Body::Expr(_) => !consumes_arg(self.prog, *id, j),
                        _ => false,
                    };
                    if !borrows || !matches!(arg, Expr::Local(l) if *l == local) {
                        return None;
                    }
                    forwarded.push(value.clone());
                }
                Some(Expr::Call(*id, forwarded))
            }
            Expr::Let(y, computation, tail) => {
                let mut continuation = after.clone();
                borrows::reads(tail, &mut continuation);
                Some(Expr::Let(
                    *y,
                    Box::new(self.forward_borrowed_alias(
                        local,
                        value,
                        computation,
                        &continuation,
                    )?),
                    Box::new(self.forward_borrowed_alias(local, value, tail, after)?),
                ))
            }
            Expr::Match(scrutinee, arms) => {
                let mut continuation = after.clone();
                let mut forwarded = Vec::with_capacity(arms.len());
                for (pattern, arm) in arms {
                    borrows::reads(arm, &mut continuation);
                    forwarded.push((
                        pattern.clone(),
                        self.forward_borrowed_alias(local, value, arm, after)?,
                    ));
                }
                Some(Expr::Match(
                    Box::new(self.forward_borrowed_alias(
                        local,
                        value,
                        scrutinee,
                        &continuation,
                    )?),
                    forwarded,
                ))
            }
            // A record can contain the result of a borrowing operation without
            // storing the alias itself. Every field must satisfy the same
            // proof; a direct alias field escapes and is rejected below.
            Expr::Record(fields) => Some(Expr::Record(
                fields
                    .iter()
                    .map(|field| self.forward_borrowed_alias(local, value, field, after))
                    .collect::<Option<Vec<_>>>()?,
            )),
            _ => None,
        }
    }

    /// Forward a named pure field read into its immediate hash-only use. Only
    /// other pure reads may intervene; no calls, traps or resource frames move.
    /// Sequence ownership then borrows the original field instead of first
    /// creating an owned alias merely to borrow it again.
    fn forward_hash_field(&self, local: Local, value: &Expr, body: &Expr) -> Option<Expr> {
        let call = |e: &Expr| {
            let Expr::Call(id, args) = e else { return None };
            if args.len() != 1 || !borrows_record_argument(self.prog, *id, 0, &args[0]) {
                return None;
            }
            let Expr::Record(fields) = &args[0] else {
                unreachable!()
            };
            if !fields.iter().all(Self::plain_read)
                || fields.iter().any(|e| {
                    !matches!(e, Expr::Local(l) if *l == local) && self.free(e).contains(&local)
                })
                || !fields
                    .iter()
                    .any(|e| matches!(e, Expr::Local(l) if *l == local))
            {
                return None;
            }
            let fields = fields
                .iter()
                .map(|e| {
                    if matches!(e, Expr::Local(l) if *l == local) {
                        value.clone()
                    } else {
                        e.clone()
                    }
                })
                .collect();
            Some(Expr::Call(*id, vec![Expr::Record(fields)]))
        };
        match body {
            Expr::Let(y, computation, tail) => {
                if !self.free(tail).contains(&local) {
                    if let Some(computation) = call(computation) {
                        return Some(Expr::Let(*y, Box::new(computation), tail.clone()));
                    }
                }
                if Self::plain_read(computation) && !self.free(computation).contains(&local) {
                    return self
                        .forward_hash_field(local, value, tail)
                        .map(|tail| Expr::Let(*y, computation.clone(), Box::new(tail)));
                }
                None
            }
            other => call(other),
        }
    }

    /// Parts evaluated in order, then combined by `build`: each part that
    /// is a local in a borrowing position is passed as it is (and dropped
    /// after `build` when this was its last use and it is owned); any
    /// other part becomes an owned value. A local several parts use is
    /// owned by the last of them and borrowed by the others.
    /// Monomorphic parameter/field context supplies a constructor's type
    /// when IR has no standalone type. Keep it on ownership temporaries so
    /// their children are released by type, rather than by an unknown count.
    fn seq_typed(
        &mut self,
        parts: &[Expr],
        modes: &[Mode],
        expected: &[MT],
        owned: &Set,
        borrowed: &Set,
        build: impl FnOnce(Vec<Expr>) -> Expr,
    ) -> Expr {
        let types: Vec<MT> = parts
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let known = self.ty(p);
                if known == unknown() {
                    expected.get(i).cloned().unwrap_or(known)
                } else {
                    known
                }
            })
            .collect();
        let fvs: Vec<Set> = parts.iter().map(|p| self.free(p)).collect();
        // the last part that uses each owned local; a local passed to a
        // borrowing position is read by the operation itself, after every
        // part (position `parts.len()`)
        let end = parts.len();
        let mut last: BTreeMap<Local, usize> = BTreeMap::new();
        for (i, fv) in fvs.iter().enumerate() {
            for l in fv.intersection(owned) {
                last.insert(*l, i);
            }
        }
        for ((p, mode), ty) in parts.iter().zip(modes).zip(&types) {
            if matches!(mode, Mode::Borrow) && needs_rc(&self.prog.shapes, ty) {
                let owner = match p {
                    Expr::Local(l) => Some(l),
                    Expr::Field(base, _) => match &**base {
                        Expr::Local(l) => Some(l),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(l) = owner.filter(|l| owned.contains(l)) {
                    last.insert(*l, end);
                }
            }
        }
        // A plain owned argument need not acquire a second owner while later
        // arguments merely read it. Keep the original until those computations
        // finish, then transfer it at the operation. seq_typed binds the later
        // computations before that transfer, including their failure cleanup.
        let mut delayed_moves = BTreeSet::new();
        for (i, (part, mode)) in parts.iter().zip(modes).enumerate() {
            let Expr::Local(local) = part else { continue };
            if matches!(mode, Mode::Consume)
                && owned.contains(local)
                && last.get(local).is_some_and(|last| *last > i && *last < end)
                && borrows::parameter_type(self.prog, &types[i])
                && !crate::resource::observable_type(&self.prog.funcs, &self.prog.shapes, &types[i])
                && parts[i + 1..].iter().all(|part| {
                    borrows::uses_only_borrows(
                        self.prog,
                        &self.prog.borrowed_parameters,
                        &self.locals,
                        part,
                        &Set::from([*local]),
                        false,
                    )
                })
            {
                delayed_moves.insert(i);
                last.insert(*local, end);
            }
        }
        let mut binds: Vec<(Local, Expr)> = Vec::new();
        let mut xs = Vec::new();
        let mut drop_after: Vec<Local> = Vec::new();
        // Computed counted arguments stay owned while later arguments run.
        // With no pending counted arguments, the final consumed argument can
        // transfer directly, preserving stack, worker and loop representations.
        // Scalar computations also finish before pending owners transfer, so
        // their traps cannot strand earlier counted arguments.
        // A zero-argument function evaluates a CAF and returns an owned
        // cached value. It can allocate/trap, unlike a static function closure.
        let funcs = &self.prog.funcs;
        let inline = |p: &Expr| {
            matches!(p, Expr::Local(_) | Expr::Const(_))
                || matches!(p, Expr::Func(id) if funcs[*id].arity > 0)
        };
        // a borrowed part whose value is not counted needs no temporary:
        // nothing is dropped after the operation
        let uncounted: Vec<bool> = types
            .iter()
            .map(|t| !needs_rc(&self.prog.shapes, t))
            .collect();
        let last_bound = parts
            .iter()
            .zip(modes)
            .enumerate()
            .filter(|(i, (p, mode))| {
                !inline(p)
                    && ((!uncounted[*i] && (matches!(mode, Mode::Borrow) || *i + 1 < parts.len()))
                        || parts[..*i].iter().enumerate().any(|(j, earlier)| {
                            !uncounted[j] && (!inline(earlier) || matches!(earlier, Expr::Local(_)))
                        }))
            })
            .map(|(i, _)| i)
            .next_back();
        for (i, (p, mode)) in parts.iter().zip(modes).enumerate() {
            let mine: Set = last
                .iter()
                .filter(|(_, j)| **j == i)
                .map(|(l, _)| *l)
                .collect();
            let mut theirs = borrowed.clone();
            theirs.extend(last.iter().filter(|(_, j)| **j > i).map(|(l, _)| *l));
            match (mode, p) {
                (Mode::Consume, Expr::Local(_)) if delayed_moves.contains(&i) => {
                    xs.push(p.clone());
                }
                (Mode::Borrow, Expr::Local(l)) => {
                    if last.get(l) == Some(&end) && !drop_after.contains(l) {
                        drop_after.push(*l);
                    }
                    xs.push(Expr::Local(*l));
                }
                // A direct field read borrows its parent's reference. Keep
                // that owner through all arguments and the operation; no
                // temporary retain/release pair is needed for the field.
                // Scalar fields instead finish evaluation before a later
                // consuming argument can release the parent or reuse a child.
                (Mode::Borrow, Expr::Field(base, _))
                    if !uncounted[i] && matches!(&**base, Expr::Local(_)) =>
                {
                    let Expr::Local(l) = &**base else {
                        unreachable!()
                    };
                    if last.get(l) == Some(&end) && !drop_after.contains(l) {
                        drop_after.push(*l);
                    }
                    xs.push(p.clone());
                }
                (Mode::Borrow, Expr::Const(_)) => xs.push(p.clone()),
                (Mode::Borrow, Expr::Func(id)) if self.prog.funcs[*id].arity > 0 => {
                    xs.push(p.clone())
                }
                // computed in place, unless a later part is bound before
                // the operation (then bound too, in order)
                (Mode::Borrow, p) if uncounted[i] => {
                    let v = self.conv_typed(p, &mine, &theirs, &types[i]);
                    if last_bound.is_none_or(|j| i > j) {
                        xs.push(v);
                    } else {
                        let tl = self.fresh(types[i].clone());
                        binds.push((tl, v));
                        xs.push(Expr::Local(tl));
                    }
                }
                (Mode::Borrow, p) => {
                    // an owned temporary, dropped after the call
                    let t = types[i].clone();
                    let v = self.conv_typed(p, &mine, &theirs, &types[i]);
                    let tl = self.fresh(t);
                    binds.push((tl, v));
                    if self.counted(tl) {
                        drop_after.push(tl);
                    }
                    xs.push(Expr::Local(tl));
                }
                (Mode::Consume, p) => {
                    let v = self.conv_typed(p, &mine, &theirs, &types[i]);
                    if inline(&v)
                        || ((uncounted[i] || i + 1 == parts.len())
                            && last_bound.is_none_or(|j| i > j))
                    {
                        xs.push(v);
                    } else {
                        let t = types[i].clone();
                        let tl = self.fresh(t);
                        binds.push((tl, v));
                        xs.push(Expr::Local(tl));
                    }
                }
            }
        }
        let mut out = build(xs);
        if !drop_after.is_empty() {
            let t = self.ty(&out);
            let r = self.fresh(t);
            let body = drop_after
                .iter()
                .rev()
                .fold(Expr::Local(r), |b, l| Expr::Drop(*l, Box::new(b)));
            out = Expr::Let(r, Box::new(out), Box::new(body));
        }
        binds
            .into_iter()
            .rev()
            .fold(out, |b, (l, v)| Expr::Let(l, Box::new(v), Box::new(b)))
    }
}

#[derive(Clone, Copy)]
enum Mode {
    /// The part's value is taken over.
    Consume,
    /// The part is only read during the operation.
    Borrow,
}

fn free(e: &Expr, out: &mut Set) {
    let mut bound = Set::new();
    free_in(e, &mut bound, out);
}

fn free_in(e: &Expr, bound: &mut Set, out: &mut Set) {
    match e {
        Expr::Local(l) => {
            if !bound.contains(l) {
                out.insert(*l);
            }
        }
        Expr::Const(_) | Expr::Func(_) => {}
        Expr::Call(_, a) | Expr::Construct(_, a) | Expr::Record(a) => {
            a.iter().for_each(|x| free_in(x, bound, out))
        }
        Expr::Apply(f, a) => {
            free_in(f, bound, out);
            a.iter().for_each(|x| free_in(x, bound, out));
        }
        Expr::Field(r, _) => free_in(r, bound, out),
        Expr::SetFields(r, s) => {
            free_in(r, bound, out);
            s.iter().for_each(|(_, x)| free_in(x, bound, out));
        }
        Expr::Let(l, v, b) => {
            free_in(v, bound, out);
            bound.insert(*l);
            free_in(b, bound, out);
        }
        Expr::BorrowGlobal(l, _, b) => {
            bound.insert(*l);
            free_in(b, bound, out);
        }
        Expr::Match(s, arms) => {
            free_in(s, bound, out);
            for (p, b) in arms {
                let mut vs = Vec::new();
                pat_binds(p, &mut vs);
                bound.extend(vs);
                free_in(b, bound, out);
            }
        }
        Expr::ResourceRegion {
            parameters, body, ..
        } => {
            // Entry owners must survive until the region establishes its frame
            // references. Binding slots are initialized later inside the body.
            out.extend(parameters.iter().filter(|l| !bound.contains(l)).copied());
            free_in(body, bound, out);
        }
        Expr::Trace(_, body) => free_in(body, bound, out),
        Expr::Dup(l, b) | Expr::Drop(l, b) => {
            if !bound.contains(l) {
                out.insert(*l);
            }
            free_in(b, bound, out);
        }
    }
}

fn pat_binds(p: &Pat, out: &mut Vec<Local>) {
    match p {
        Pat::Bind(l) => out.push(*l),
        Pat::Wild | Pat::Lit(_) => {}
        Pat::Construct(_, ps) | Pat::Record(ps) => ps.iter().for_each(|q| pat_binds(q, out)),
    }
}

/// The function bodies of `prog` with their references counted: the new
/// bodies and their locals, for each function with a body.
pub fn insert(prog: &Program) -> Vec<Option<(Expr, Vec<MT>)>> {
    prog.funcs
        .iter()
        .enumerate()
        .map(|(id, f)| {
            insert_function(
                prog,
                f,
                prog.borrowed_parameters.get(&id).map_or(&[], Vec::as_slice),
            )
        })
        .collect()
}

/// Insert ownership for a concrete function, including backend representations
/// whose state fields have become separate parameters.
pub(crate) fn insert_function(
    prog: &Program,
    f: &Func,
    borrowed_parameters: &[Local],
) -> Option<(Expr, Vec<MT>)> {
    assert!(borrowed_parameters.iter().all(|l| *l < f.arity));
    let Body::Expr(e) = &f.body else { return None };
    let mut p = Pass {
        prog,
        borrowed_parameters,
        locals: f.locals.clone(),
    };
    let borrowed: Set = borrowed_parameters
        .iter()
        .copied()
        .filter(|l| p.counted(*l))
        .collect();
    let params: Set = (0..f.arity)
        .filter(|l| p.counted(*l) && !borrowed.contains(l))
        .collect();
    let result = f.ty.params(f.arity as usize).1.clone();
    let e = p.forward_aliases(e, &BTreeSet::new());
    let body = p.conv_typed(&e, &params, &borrowed, &result);
    Some((body, p.locals))
}

// ----- checking ------------------------------------------------------------

/// What the checker knows of a counted local: the references it owns, or
/// that it is borrowed from another local (a field or a pattern variable)
/// and valid while that one is alive.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Held {
    Owned(u32),
    /// Borrowed from a local, with this many references of its own besides.
    From(Local, u32),
}

impl Held {
    /// The references that must still be given up.
    fn references(&self) -> u32 {
        match self {
            Held::Owned(n) | Held::From(_, n) => *n,
        }
    }
}

#[derive(Clone, Copy)]
struct Checker<'a> {
    /// The caller keeps these parameters alive, independently of local copies.
    borrowed_parameters: &'a [Local],
    prog: &'a Program,
    locals: &'a [MT],
    calls: Option<&'a RefCell<HashMap<*const Expr, CallLiveness>>>,
    include_values: bool,
}

/// The references still held by the caller before and after argument evaluation.
/// Consumed-value checkpoints also describe the caller after transferring the
/// result reference. Borrowed pattern/field aliases are never separate owners.
/// These maps
/// refer to this exact IR tree; they must not be reused after replacing it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CallLiveness {
    pub before_arguments: Vec<(Local, u32)>,
    pub at_entry: Vec<(Local, u32)>,
}

fn owned_references(st: &State) -> Vec<(Local, u32)> {
    st.iter()
        .map(|(&l, h)| (l, h.references()))
        .filter(|(_, n)| *n > 0)
        .collect()
}

type State = BTreeMap<Local, Held>;

impl Checker<'_> {
    fn record_call(&self, e: &Expr, before: Option<Vec<(Local, u32)>>, st: &State) {
        if let (Some(calls), Some(before_arguments)) = (self.calls, before) {
            calls.borrow_mut().insert(
                e as *const Expr,
                CallLiveness {
                    before_arguments,
                    at_entry: owned_references(st),
                },
            );
        }
    }

    fn counted(&self, l: Local) -> bool {
        needs_rc(&self.prog.shapes, &self.locals[l as usize])
    }

    fn alive(&self, st: &State, l: Local) -> bool {
        if self.borrowed_parameters.contains(&l) {
            return true;
        }
        match st.get(&l) {
            Some(Held::Owned(n)) => *n > 0,
            Some(Held::From(p, n)) => *n > 0 || self.alive(st, *p),
            None => false,
        }
    }

    fn need_alive(&self, st: &State, l: Local, what: &str) -> Result<(), String> {
        if !self.counted(l) || self.alive(st, l) {
            Ok(())
        } else {
            Err(format!("local {} {} after its last reference", l, what))
        }
    }

    /// One owned reference of `l` given up.
    fn release(&self, st: &mut State, l: Local, what: &str) -> Result<(), String> {
        if !self.counted(l) {
            return Ok(());
        }
        match st.get_mut(&l) {
            Some(Held::Owned(n) | Held::From(_, n)) if *n > 0 => {
                *n -= 1;
                Ok(())
            }
            Some(Held::From(..)) => Err(format!(
                "local {} {} without a reference of its own",
                l, what
            )),
            _ => Err(format!("local {} {} after its last reference", l, what)),
        }
    }

    /// Evaluate `e` for its effect on the references held. `consume`: the
    /// value is taken over (a local in that position gives up a
    /// reference). Returns the local the value is borrowed from, if it is
    /// a borrowed read.
    fn expr(&self, e: &Expr, st: &mut State, consume: bool) -> Result<(), String> {
        match e {
            Expr::Local(l) => {
                let before = (self.include_values && consume && self.counted(*l))
                    .then(|| owned_references(st));
                if consume {
                    self.release(st, *l, "is consumed")?;
                } else {
                    self.need_alive(st, *l, "is read")?;
                }
                // A boxed-to-struct conversion owns the consumed result while
                // these remaining references still belong to its caller.
                self.record_call(e, before, st);
                Ok(())
            }
            Expr::Func(id) if self.prog.funcs[*id].arity == 0 => {
                let before = self.calls.map(|_| owned_references(st));
                self.record_call(e, before, st);
                Ok(())
            }
            Expr::Const(_) | Expr::Func(_) => Ok(()),
            Expr::Call(id, args) => {
                let before = self.calls.map(|_| owned_references(st));
                let mut borrowed_owners = Vec::new();
                args.iter().enumerate().try_for_each(|(j, a)| {
                    if borrows_record_argument(self.prog, *id, j, a) {
                        let Expr::Record(fields) = a else {
                            unreachable!()
                        };
                        let MT::Record(types) = self.prog.funcs[*id].ty.params(1).0[0] else {
                            unreachable!()
                        };
                        if fields.len() != types.len() {
                            return Err("borrowed record field count differs from its type".into());
                        }
                        let mut owners = Vec::new();
                        for (field, (_, ty)) in fields.iter().zip(types) {
                            if needs_rc(&self.prog.shapes, ty) {
                                match field {
                                    Expr::Local(l) => owners.push(*l),
                                    Expr::Field(base, _) if matches!(&**base, Expr::Local(_)) => {
                                        let Expr::Local(l) = &**base else {
                                            unreachable!()
                                        };
                                        owners.push(*l);
                                    }
                                    Expr::Const(_) => {}
                                    _ => {
                                        return Err(
                                            "borrowed record field lacks a live owner".into()
                                        )
                                    }
                                }
                            }
                            self.expr(field, st, false)?;
                        }
                        // A later scalar computation may consume an earlier
                        // field's owner. Reading it earlier is not enough.
                        return owners.into_iter().try_for_each(|l| {
                            self.need_alive(st, l, "is borrowed by a temporary record")
                        });
                    }
                    let c = consumes_arg(self.prog, *id, j);
                    if !c
                        && needs_rc(
                            &self.prog.shapes,
                            self.prog.funcs[*id].ty.params(args.len()).0[j],
                        )
                    {
                        match a {
                            Expr::Local(l) => borrowed_owners.push(*l),
                            Expr::Field(base, _) => {
                                if let Expr::Local(l) = &**base {
                                    borrowed_owners.push(*l);
                                }
                            }
                            _ => {}
                        }
                    }
                    self.expr(a, st, c || !matches!(a, Expr::Local(_)))
                })?;
                for owner in borrowed_owners {
                    self.need_alive(st, owner, "is borrowed at call entry")?;
                }
                self.record_call(e, before, st);
                Ok(())
            }
            Expr::Construct(_, a) | Expr::Record(a) => {
                let before = self.calls.map(|_| owned_references(st));
                a.iter().try_for_each(|x| self.expr(x, st, true))?;
                if !a.is_empty() {
                    self.record_call(e, before, st);
                }
                Ok(())
            }
            Expr::Apply(f, a) => {
                let before = self.calls.map(|_| owned_references(st));
                self.expr(f, st, true)?;
                a.iter().try_for_each(|x| self.expr(x, st, true))?;
                self.record_call(e, before, st);
                Ok(())
            }
            Expr::SetFields(r, s) => {
                let before = self.calls.map(|_| owned_references(st));
                self.expr(r, st, !matches!(**r, Expr::Local(_)))?;
                s.iter().try_for_each(|(_, x)| self.expr(x, st, true))?;
                self.record_call(e, before, st);
                Ok(())
            }
            Expr::Field(r, _) => {
                // Reading flattened loop state may reconstruct a boxed value,
                // retaining its typed children before an allocating constructor.
                let before = self.include_values.then(|| owned_references(st));
                self.expr(r, st, !matches!(**r, Expr::Local(_)))?;
                self.record_call(e, before, st);
                Ok(())
            }
            Expr::Let(l, v, b) => {
                self.expr(v, st, true)?;
                if self.counted(*l) {
                    // a field read is borrowed from its record
                    let held = match &**v {
                        Expr::Field(r, _) => match &**r {
                            Expr::Local(p) => Held::From(*p, 0),
                            _ => return Err(format!("local {} reads a field of a temporary", l)),
                        },
                        _ => Held::Owned(1),
                    };
                    st.insert(*l, held);
                }
                self.expr(b, st, consume)
            }
            Expr::BorrowGlobal(local, global, body) => {
                if !cached_map_span(
                    &self.prog.funcs,
                    &self.prog.shapes,
                    self.locals,
                    *local,
                    *global,
                    body,
                ) {
                    return Err(format!(
                        "local {} has no valid cached-map borrow span",
                        local
                    ));
                }
                let before = self.calls.map(|_| owned_references(st));
                self.record_call(e, before, st);
                st.insert(*local, Held::Owned(0));
                let mut borrowed = self.borrowed_parameters.to_vec();
                borrowed.push(*local);
                Checker {
                    borrowed_parameters: &borrowed,
                    ..*self
                }
                .expr(body, st, consume)
            }
            Expr::Match(s, arms) => {
                // A boxed match result can enter a worker directly. Its
                // conversion must retain the caller owners left by every arm.
                let before = (self.include_values && consume).then(|| owned_references(st));
                let Expr::Local(x) = &**s else {
                    return Err("a match on an expression, not a local".into());
                };
                self.need_alive(st, *x, "is matched")?;
                let mut after: Option<State> = None;
                for (p, b) in arms {
                    let mut st2 = st.clone();
                    let mut bound = Vec::new();
                    pat_binds(p, &mut bound);
                    for v in bound {
                        if self.counted(v) {
                            st2.insert(v, Held::From(*x, 0));
                        }
                    }
                    self.expr(b, &mut st2, consume)?;
                    // what the arm binds goes out of scope, released
                    let inner: Vec<Local> = st2
                        .keys()
                        .filter(|l| !st.contains_key(l))
                        .copied()
                        .collect();
                    for v in inner {
                        if st2.get(&v).is_some_and(|h| h.references() > 0) {
                            return Err(format!("local {} is never released", v));
                        }
                        st2.remove(&v);
                    }
                    match &after {
                        None => after = Some(st2),
                        Some(a) if *a != st2 => {
                            return Err(format!(
                                "the arms of a match leave different references: {:?} and {:?}",
                                a, st2
                            ))
                        }
                        _ => {}
                    }
                }
                *st = after.unwrap_or_default();
                self.record_call(e, before, st);
                Ok(())
            }
            Expr::ResourceRegion { body, .. } => {
                let before = self.calls.map(|_| owned_references(st));
                self.record_call(e, before, st);
                self.expr(body, st, consume)
            }
            Expr::Trace(_, body) => self.expr(body, st, consume),
            Expr::Dup(l, b) => {
                // A retain can allocate wide-count metadata. Protect existing
                // references before it runs; the new reference does not exist yet.
                let before = self.calls.map(|_| owned_references(st));
                self.record_call(e, before, st);
                if self.counted(*l) {
                    self.need_alive(st, *l, "is duplicated")?;
                    match st.get_mut(l) {
                        // The extra reference does not end the borrow.
                        Some(Held::Owned(n) | Held::From(_, n)) => *n += 1,
                        _ => {
                            st.insert(*l, Held::Owned(1));
                        }
                    }
                }
                self.expr(b, st, consume)
            }
            Expr::Drop(l, b) => {
                self.release(st, *l, "is dropped")?;
                self.expr(b, st, consume)
            }
        }
    }
}

/// Check the counted references of a function body: no local is released
/// more often than it is held, none is read after its last reference, and
/// every one is released on every path.
pub fn check(prog: &Program, f: &Func, body: &Expr, locals: &[MT]) -> Result<(), String> {
    check_with_calls(prog, f, body, locals, None, false, &[])
}

#[cfg(test)]
fn call_liveness(
    prog: &Program,
    f: &Func,
    body: &Expr,
    locals: &[MT],
) -> Result<HashMap<*const Expr, CallLiveness>, String> {
    liveness(prog, f, body, locals, false, &[])
}

pub(crate) fn ownership_liveness(
    prog: &Program,
    f: &Func,
    body: &Expr,
    locals: &[MT],
    borrowed_parameters: &[Local],
) -> Result<HashMap<*const Expr, CallLiveness>, String> {
    liveness(prog, f, body, locals, true, borrowed_parameters)
}

fn liveness(
    prog: &Program,
    f: &Func,
    body: &Expr,
    locals: &[MT],
    include_values: bool,
    borrowed_parameters: &[Local],
) -> Result<HashMap<*const Expr, CallLiveness>, String> {
    let calls = RefCell::new(HashMap::new());
    check_with_calls(
        prog,
        f,
        body,
        locals,
        Some(&calls),
        include_values,
        borrowed_parameters,
    )?;
    Ok(calls.into_inner())
}

fn check_with_calls(
    prog: &Program,
    f: &Func,
    body: &Expr,
    locals: &[MT],
    calls: Option<&RefCell<HashMap<*const Expr, CallLiveness>>>,
    include_values: bool,
    borrowed_parameters: &[Local],
) -> Result<(), String> {
    assert!(borrowed_parameters.iter().all(|l| *l < f.arity));
    let c = Checker {
        borrowed_parameters,
        prog,
        locals,
        calls,
        include_values,
    };
    let mut st = State::new();
    for l in 0..f.arity {
        if c.counted(l) {
            st.insert(l, Held::Owned(u32::from(!borrowed_parameters.contains(&l))));
        }
    }
    c.expr(body, &mut st, true)?;
    for (l, h) in &st {
        let n = h.references();
        if n > 0 {
            return Err(format!("local {} keeps {} reference(s)", l, n));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::Value;

    fn list() -> MT {
        MT::Con("std::List".into(), vec![MT::con("std::I64")])
    }

    /// A program of one function of `params`, with `extra` more locals.
    fn prog(params: Vec<MT>, extra: Vec<MT>, body: Expr) -> Program {
        let mut p = Program::default();
        p.shapes.insert(
            list(),
            TypeShape::Adt(vec![
                ("Nil".into(), vec![]),
                ("Cons".into(), vec![MT::con("std::I64"), list()]),
            ]),
        );
        let arity = params.len() as u32;
        let ty = params
            .iter()
            .rev()
            .fold(list(), |t, a| MT::Fun(Box::new(a.clone()), Box::new(t)));
        let mut locals = params;
        locals.extend(extra);
        p.funcs.push(Func {
            name: "f".into(),
            arity,
            locals,
            ty,
            body: Body::Expr(body),
        });
        p
    }

    fn counted(p: &Program) -> (Expr, Vec<MT>) {
        let (e, ls) = insert(p).remove(0).unwrap();
        check(p, &p.funcs[0], &e, &ls).unwrap_or_else(|m| panic!("{}: {:?}", m, e));
        (e, ls)
    }

    fn checked(p: &Program, e: Expr) -> Result<(), String> {
        check(p, &p.funcs[0], &e, &p.funcs[0].locals)
    }

    #[test]
    fn literal_match_selectors_keep_concrete_temporary_types() {
        for (value, ty) in [
            (Value::I64(0), MT::con("std::I64")),
            (Value::Str("key".into()), MT::con("std::String")),
        ] {
            let body = Expr::Match(
                Box::new(Expr::Const(value)),
                vec![(Pat::Wild, Expr::Const(Value::unit()))],
            );
            let mut p = prog(vec![], vec![], body);
            p.funcs[0].ty = MT::unit();
            let (_, locals) = counted(&p);
            assert!(locals.contains(&ty), "{locals:?}");
            assert!(!locals.contains(&unknown()), "{locals:?}");
        }
    }

    fn cached_map_program() -> Program {
        let number = MT::con("std::I64");
        let map = MT::Con("std::Map".into(), vec![number.clone(), number.clone()]);
        let option = MT::Con("std::Option".into(), vec![number.clone()]);
        let mut p = Program::default();
        p.shapes.insert(
            option.clone(),
            TypeShape::Adt(vec![
                ("None".into(), vec![]),
                ("Some".into(), vec![number.clone()]),
            ]),
        );
        p.funcs = vec![
            Func {
                name: "lookup".into(),
                arity: 1,
                locals: vec![number.clone(), map.clone(), number.clone(), option.clone()],
                ty: MT::Fun(Box::new(number.clone()), Box::new(option.clone())),
                body: Body::Expr(Expr::Let(
                    1,
                    Box::new(Expr::Func(1)),
                    Box::new(Expr::Let(
                        2,
                        Box::new(Expr::Call(
                            2,
                            vec![Expr::Local(0), Expr::Const(Value::I64(3))],
                        )),
                        Box::new(Expr::Call(3, vec![Expr::Local(2), Expr::Local(1)])),
                    )),
                )),
            },
            Func {
                name: "table".into(),
                arity: 0,
                locals: vec![],
                ty: map.clone(),
                body: Body::Prim("map.empty".into()),
            },
            Func {
                name: "multiply".into(),
                arity: 2,
                locals: vec![number.clone(), number.clone()],
                ty: MT::Fun(
                    Box::new(number.clone()),
                    Box::new(MT::Fun(Box::new(number.clone()), Box::new(number.clone()))),
                ),
                body: Body::Prim("prim.mul".into()),
            },
            Func {
                name: "get".into(),
                arity: 2,
                locals: vec![number.clone(), map.clone()],
                ty: MT::Fun(
                    Box::new(number.clone()),
                    Box::new(MT::Fun(Box::new(map), Box::new(option))),
                ),
                body: Body::Prim("map.get".into()),
            },
            Func {
                name: "unknown".into(),
                arity: 1,
                locals: vec![number.clone()],
                ty: MT::Fun(Box::new(number.clone()), Box::new(number)),
                body: Body::Prim("probe.suspend".into()),
            },
        ];
        p
    }

    #[test]
    fn cached_map_borrow_keeps_global_ownership_out_of_local_cleanup() {
        let p = cached_map_program();
        let (body, locals) = counted(&p);
        assert!(matches!(body, Expr::BorrowGlobal(1, 1, _)), "{body:?}");
        let calls = ownership_liveness(&p, &p.funcs[0], &body, &locals, &[]).unwrap();
        assert!(calls.values().all(|c| c
            .before_arguments
            .iter()
            .chain(&c.at_entry)
            .all(|(l, _)| *l != 1)));
        assert!(!format!("{body:?}").contains("Dup(1,"));
        assert!(!format!("{body:?}").contains("Drop(1,"));
    }

    #[test]
    fn cached_map_borrow_rejects_unknown_calls_escapes_and_resource_cleanup() {
        let mut p = cached_map_program();
        let Body::Expr(Expr::Let(_, _, body)) = &mut p.funcs[0].body else {
            panic!()
        };
        **body = Expr::Let(
            2,
            Box::new(Expr::Call(4, vec![Expr::Local(0)])),
            body.clone(),
        );
        let (body, _) = counted(&p);
        assert!(!format!("{body:?}").contains("BorrowGlobal"));

        let mut p = cached_map_program();
        let map = p.funcs[1].ty.clone();
        p.funcs[0].ty = MT::Fun(Box::new(MT::con("std::I64")), Box::new(map));
        p.funcs[0].body = Body::Expr(Expr::Let(
            1,
            Box::new(Expr::Func(1)),
            Box::new(Expr::Local(1)),
        ));
        let (body, _) = counted(&p);
        assert!(!format!("{body:?}").contains("BorrowGlobal"));

        let mut p = cached_map_program();
        p.funcs[0].locals[0] = MT::Con("std::Task".into(), vec![MT::con("std::I64")]);
        let Body::Expr(Expr::Let(_, _, body)) = &p.funcs[0].body else {
            panic!()
        };
        assert!(!cached_map_span(
            &p.funcs,
            &p.shapes,
            &p.funcs[0].locals,
            1,
            1,
            body
        ));
    }

    #[test]
    fn cached_map_borrow_verifier_rejects_an_unowned_drop_or_effectful_span() {
        let p = cached_map_program();
        let call = Expr::Call(3, vec![Expr::Local(0), Expr::Local(1)]);
        for body in [
            Expr::Drop(1, Box::new(call.clone())),
            Expr::Local(1),
            Expr::Let(
                2,
                Box::new(Expr::Call(4, vec![Expr::Local(0)])),
                Box::new(call),
            ),
        ] {
            assert!(checked(&p, Expr::BorrowGlobal(1, 1, Box::new(body))).is_err());
        }
    }

    #[test]
    fn cached_map_borrow_checks_nested_continuations_and_actual_local_uses() {
        let mut p = cached_map_program();
        // Inlining can leave unused function/task type slots. They introduce
        // neither a value nor a destructor, and must not prohibit a borrow.
        p.funcs[0].locals.extend([
            MT::Con("std::Task".into(), vec![MT::con("std::I64")]),
            MT::Fun(Box::new(MT::con("std::I64")), Box::new(MT::con("std::I64"))),
        ]);
        let (body, _) = counted(&p);
        assert!(matches!(body, Expr::BorrowGlobal(1, 1, _)));

        let get = Expr::Call(3, vec![Expr::Local(0), Expr::Local(1)]);
        let unknown = Expr::Call(4, vec![Expr::Local(0)]);
        let after_read = Expr::Let(3, Box::new(get.clone()), Box::new(unknown));
        // A callback after the final read is safe: the borrowed value is dead.
        assert!(cached_map_span(
            &p.funcs,
            &p.shapes,
            &p.funcs[0].locals,
            1,
            1,
            &after_read
        ));
        // The same nested expression is unsafe when an enclosing continuation
        // still needs the map. The callback could yield to a replacing owner.
        let nested = Expr::Let(2, Box::new(after_read), Box::new(get));
        assert!(!cached_map_span(
            &p.funcs,
            &p.shapes,
            &p.funcs[0].locals,
            1,
            1,
            &nested
        ));
        assert!(checked(&p, Expr::BorrowGlobal(1, 1, Box::new(nested))).is_err());
    }

    fn hash_record_program(second: Expr, second_ty: MT) -> Program {
        let record = MT::Record(vec![("0".into(), list()), ("1".into(), second_ty)]);
        let body = Expr::Call(1, vec![Expr::Record(vec![Expr::Local(0), second])]);
        let mut p = prog(vec![list()], vec![], body);
        p.funcs[0].ty = MT::Fun(Box::new(list()), Box::new(MT::con("std::U64")));
        p.funcs.push(Func {
            name: "hash".into(),
            arity: 1,
            locals: vec![record.clone()],
            ty: MT::Fun(Box::new(record), Box::new(MT::con("std::U64"))),
            body: Body::Prim("hash".into()),
        });
        p.funcs.push(Func {
            name: "consume".into(),
            arity: 1,
            locals: vec![list()],
            ty: MT::Fun(Box::new(list()), Box::new(MT::con("std::I64"))),
            body: Body::Expr(Expr::Const(Value::I64(0))),
        });
        p
    }

    #[test]
    fn caller_borrowed_aliases_borrow_on_last_read_and_own_escapes() {
        for (ty, eligible) in [
            (
                MT::Con("std::Array".into(), vec![MT::con("std::F64")]),
                true,
            ),
            (list(), false),
        ] {
            let record = MT::Record(vec![("0".into(), ty.clone()), ("1".into(), ty.clone())]);
            let mut p = prog(vec![ty.clone()], vec![ty.clone(), record], Expr::Local(0));
            p.funcs.push(Func {
                name: "hash".into(),
                arity: 1,
                locals: vec![ty.clone()],
                ty: MT::Fun(Box::new(ty.clone()), Box::new(MT::con("std::U64"))),
                body: Body::Prim("hash".into()),
            });
            // Algebraic list aliases deliberately keep their existing owners;
            // the direct-borrow representation proof currently excludes them.
            assert_eq!(borrows::parameter_type(&p, &ty), eligible);
            for through_record in [false, true] {
                for escapes in [false, true] {
                    p.funcs[0].ty = MT::Fun(
                        Box::new(ty.clone()),
                        Box::new(if escapes {
                            ty.clone()
                        } else {
                            MT::con("std::U64")
                        }),
                    );
                    let value = if through_record {
                        Expr::Field(Box::new(Expr::Local(2)), 0)
                    } else {
                        Expr::Local(0)
                    };
                    let alias = Expr::Let(
                        1,
                        Box::new(value),
                        Box::new(if escapes {
                            Expr::Local(1)
                        } else {
                            Expr::Call(1, vec![Expr::Local(1)])
                        }),
                    );
                    p.funcs[0].body = Body::Expr(if through_record {
                        Expr::Let(
                            2,
                            Box::new(Expr::Record(vec![Expr::Local(0), Expr::Local(0)])),
                            Box::new(alias),
                        )
                    } else {
                        alias
                    });
                    let (body, locals) = insert_function(&p, &p.funcs[0], &[0]).unwrap();
                    ownership_liveness(&p, &p.funcs[0], &body, &locals, &[0]).unwrap();
                    assert_eq!(
                        format!("{body:?}").contains("Dup("),
                        escapes || !eligible,
                        "type={ty:?}, through_record={through_record}, escapes={escapes}: {body:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn caller_borrowed_record_fields_do_not_gain_temporary_owners() {
        let mut p = hash_record_program(Expr::Local(0), list());
        let record = p.funcs[1].locals[0].clone();
        p.funcs[0].locals.extend([record, MT::con("std::U64")]);
        p.funcs[0].body = Body::Expr(Expr::Let(
            1,
            Box::new(Expr::Record(vec![Expr::Local(0), Expr::Local(0)])),
            Box::new(Expr::Let(
                2,
                Box::new(Expr::Call(1, vec![Expr::Local(1)])),
                Box::new(Expr::Call(1, vec![Expr::Local(1)])),
            )),
        ));
        let (body, locals) = insert_function(&p, &p.funcs[0], &[0]).unwrap();
        ownership_liveness(&p, &p.funcs[0], &body, &locals, &[0]).unwrap();
        assert_eq!(
            format!("{body:?}").contains("Dup("),
            !crate::escape::stack_enabled()
        );
    }

    #[test]
    fn escaping_borrowed_parameter_fields_still_acquire_owners() {
        let mut p = hash_record_program(Expr::Local(0), list());
        let record = p.funcs[1].locals[0].clone();
        p.funcs[0].locals.push(record.clone());
        for whole in [false, true] {
            let result = if whole { record.clone() } else { list() };
            p.funcs[0].ty = MT::Fun(Box::new(list()), Box::new(result));
            p.funcs[0].body = Body::Expr(Expr::Let(
                1,
                Box::new(Expr::Record(vec![Expr::Local(0), Expr::Local(0)])),
                Box::new(if whole {
                    Expr::Local(1)
                } else {
                    Expr::Field(Box::new(Expr::Local(1)), 0)
                }),
            ));
            let (body, locals) = insert_function(&p, &p.funcs[0], &[0]).unwrap();
            ownership_liveness(&p, &p.funcs[0], &body, &locals, &[0]).unwrap();
            assert!(format!("{body:?}").contains("Dup("));
            assert_eq!(format!("{body:?}").contains("Record("), whole);
        }
    }

    #[test]
    fn hash_record_fields_borrow_aliases_without_duplicate_owners() {
        let p = hash_record_program(Expr::Local(0), list());
        let (body, _) = counted(&p);
        assert_eq!(
            format!("{body:?}").contains("Dup("),
            !crate::escape::stack_enabled()
        );
    }

    #[test]
    fn hash_record_named_just_before_its_only_call_borrows_fields() {
        let mut p = hash_record_program(Expr::Local(0), list());
        let record = p.funcs[1].locals[0].clone();
        p.funcs[0].locals.extend([record, MT::con("std::U64")]);
        p.funcs[0].body = Body::Expr(Expr::Let(
            1,
            Box::new(Expr::Record(vec![Expr::Local(0), Expr::Local(0)])),
            Box::new(Expr::Let(
                2,
                Box::new(Expr::Call(1, vec![Expr::Local(1)])),
                Box::new(Expr::Local(2)),
            )),
        ));
        let (body, _) = counted(&p);
        assert_eq!(
            format!("{body:?}").contains("Dup("),
            !crate::escape::stack_enabled()
        );
    }

    #[test]
    fn hash_record_named_field_reads_borrow_the_original_parent() {
        let mut p = hash_record_program(Expr::Local(0), list());
        let parent = MT::Record(vec![("0".into(), list()), ("1".into(), list())]);
        p.funcs[0].ty = MT::Fun(Box::new(parent.clone()), Box::new(MT::con("std::U64")));
        p.funcs[0].locals = vec![parent, list()];
        p.funcs[0].body = Body::Expr(Expr::Let(
            1,
            Box::new(Expr::Field(Box::new(Expr::Local(0)), 0)),
            Box::new(Expr::Call(
                1,
                vec![Expr::Record(vec![
                    Expr::Local(1),
                    Expr::Field(Box::new(Expr::Local(0)), 1),
                ])],
            )),
        ));
        let (body, _) = counted(&p);
        assert_eq!(
            format!("{body:?}").contains("Dup("),
            !crate::escape::stack_enabled()
        );
    }

    #[test]
    fn hash_record_keeps_earlier_fields_alive_through_later_consumption() {
        let p = hash_record_program(Expr::Call(2, vec![Expr::Local(0)]), MT::con("std::I64"));
        let (body, _) = counted(&p);
        assert!(format!("{body:?}").contains("Dup(0,"), "{body:?}");
        let Body::Expr(raw) = &p.funcs[0].body else {
            unreachable!()
        };
        assert!(
            checked(&p, raw.clone()).is_err(),
            "accepted a field after its owner was consumed"
        );
    }

    fn borrowed_alias_program(tail: Expr) -> Program {
        let string = MT::con("std::String");
        let pair = MT::Record(vec![
            ("0".into(), string.clone()),
            ("1".into(), string.clone()),
        ]);
        let body = Expr::Let(
            1,
            Box::new(Expr::Field(Box::new(Expr::Local(0)), 0)),
            Box::new(Expr::Let(
                2,
                Box::new(Expr::Call(1, vec![Expr::Local(1)])),
                Box::new(tail),
            )),
        );
        let mut p = prog(
            vec![pair.clone()],
            vec![string.clone(), MT::con("std::I64")],
            body,
        );
        p.funcs[0].ty = MT::Fun(Box::new(pair.clone()), Box::new(pair));
        p.funcs.push(Func {
            name: "length".into(),
            arity: 1,
            locals: vec![string.clone()],
            ty: MT::Fun(Box::new(string), Box::new(MT::con("std::I64"))),
            body: Body::Prim("string.length".into()),
        });
        p
    }

    #[test]
    fn borrowed_alias_uses_the_continuing_owner_without_a_second_reference() {
        let p = borrowed_alias_program(Expr::Local(0));
        let (body, _) = counted(&p);
        assert!(!format!("{body:?}").contains("Dup("), "{body:?}");
        assert!(!format!("{body:?}").contains("Let(1,"), "{body:?}");
        // A later read of the same field also keeps its storage alive.
        let mut p = borrowed_alias_program(Expr::Field(Box::new(Expr::Local(0)), 0));
        p.funcs[0].ty = MT::Fun(
            Box::new(p.funcs[0].locals[0].clone()),
            Box::new(MT::con("std::String")),
        );
        let (body, _) = counted(&p);
        assert!(!format!("{body:?}").contains("Let(1,"), "{body:?}");
    }

    #[test]
    fn borrowed_alias_keeps_ownership_without_the_same_later_field() {
        for tail in [
            Expr::Const(Value::Str("done".into())),
            Expr::Field(Box::new(Expr::Local(0)), 1),
        ] {
            let mut p = borrowed_alias_program(tail);
            p.funcs[0].ty = MT::Fun(
                Box::new(p.funcs[0].locals[0].clone()),
                Box::new(MT::con("std::String")),
            );
            let (body, _) = counted(&p);
            assert!(format!("{body:?}").contains("Let(1,"), "{body:?}");
        }
    }

    #[test]
    fn borrowed_alias_does_not_cross_consumption_escapes_or_resource_scopes() {
        for call in [
            Body::Expr(Expr::Const(Value::I64(0))),
            Body::Prim("probe.unknown".into()),
        ] {
            let mut p = borrowed_alias_program(Expr::Local(0));
            p.funcs[1].body = call;
            let (body, _) = counted(&p);
            assert!(format!("{body:?}").contains("Let(1,"), "{body:?}");
        }

        let mut p = borrowed_alias_program(Expr::Local(1));
        p.funcs[0].ty = MT::Fun(
            Box::new(p.funcs[0].locals[0].clone()),
            Box::new(MT::con("std::String")),
        );
        let (body, _) = counted(&p);
        assert!(format!("{body:?}").contains("Let(1,"), "{body:?}");

        let mut p = borrowed_alias_program(Expr::Local(0));
        let Body::Expr(Expr::Let(_, _, body)) = &mut p.funcs[0].body else {
            unreachable!()
        };
        **body = Expr::ResourceRegion {
            parameters: vec![],
            bindings: vec![],
            body: body.clone(),
        };
        let (body, _) = counted(&p);
        assert!(format!("{body:?}").contains("Let(1,"), "{body:?}");
    }

    #[test]
    fn borrowed_alias_checks_each_branch_independently() {
        let mut p = borrowed_alias_program(Expr::Local(0));
        let Body::Expr(Expr::Let(_, _, body)) = &mut p.funcs[0].body else {
            unreachable!()
        };
        let original = body.clone();
        **body = Expr::Match(
            Box::new(Expr::Const(Value::I64(0))),
            vec![
                (Pat::Lit(Value::I64(0)), *original),
                (Pat::Wild, Expr::Local(0)),
            ],
        );
        let (body, _) = counted(&p);
        assert!(!format!("{body:?}").contains("Let(1,"), "{body:?}");

        // The alias's branch does not keep the owner; a sibling branch does.
        // Its sibling must not justify borrowing in this branch.
        let Body::Expr(Expr::Let(_, _, body)) = &mut p.funcs[0].body else {
            unreachable!()
        };
        let Expr::Match(_, arms) = &mut **body else {
            unreachable!()
        };
        let Expr::Let(_, _, tail) = &mut arms[0].1 else {
            unreachable!()
        };
        **tail = Expr::Record(vec![
            Expr::Const(Value::Str("a".into())),
            Expr::Const(Value::Str("b".into())),
        ]);
        let (body, _) = counted(&p);
        assert!(format!("{body:?}").contains("Let(1,"), "{body:?}");
    }

    #[test]
    fn borrowed_alias_uses_enclosing_match_continuations_by_field() {
        for field in [0, 1] {
            let mut p = borrowed_alias_program(Expr::Local(0));
            p.funcs[0].ty = MT::Fun(
                Box::new(p.funcs[0].locals[0].clone()),
                Box::new(MT::con("std::String")),
            );
            p.funcs[0].body = Body::Expr(Expr::Match(
                Box::new(Expr::Let(
                    1,
                    Box::new(Expr::Field(Box::new(Expr::Local(0)), 0)),
                    Box::new(Expr::Call(1, vec![Expr::Local(1)])),
                )),
                vec![(Pat::Wild, Expr::Field(Box::new(Expr::Local(0)), field))],
            ));
            let (body, _) = counted(&p);
            assert_eq!(
                format!("{body:?}").contains("Let(1,"),
                field == 1,
                "{body:?}"
            );
        }
    }

    #[test]
    fn borrowed_alias_in_record_calculations_cannot_escape_as_a_field() {
        for (fields, retained) in [
            (
                vec![
                    Expr::Call(1, vec![Expr::Local(1)]),
                    Expr::Const(Value::I64(42)),
                ],
                false,
            ),
            (
                vec![Expr::Call(1, vec![Expr::Local(1)]), Expr::Local(1)],
                true,
            ),
        ] {
            let mut p = borrowed_alias_program(Expr::Local(0));
            p.funcs[0].locals[2] = MT::Record(vec![
                ("0".into(), MT::con("std::I64")),
                (
                    "1".into(),
                    MT::con(if retained { "std::String" } else { "std::I64" }),
                ),
            ]);
            let Body::Expr(Expr::Let(_, _, body)) = &mut p.funcs[0].body else {
                unreachable!()
            };
            let Expr::Let(_, computation, _) = &mut **body else {
                unreachable!()
            };
            **computation = Expr::Record(fields);
            let (body, _) = counted(&p);
            assert_eq!(format!("{body:?}").contains("Let(1,"), retained, "{body:?}");
        }
    }

    #[test]
    fn borrowed_alias_keeps_resource_bearing_channel_bindings() {
        let channel = MT::Con("std::Channel".into(), vec![MT::con("std::File")]);
        let pair = MT::Record(vec![
            ("0".into(), channel.clone()),
            ("1".into(), channel.clone()),
        ]);
        let mut p = borrowed_alias_program(Expr::Local(0));
        p.funcs[0].locals = vec![pair.clone(), channel.clone(), MT::unit()];
        p.funcs[0].ty = MT::Fun(Box::new(pair.clone()), Box::new(pair));
        p.funcs[1].locals = vec![channel.clone()];
        p.funcs[1].ty = MT::Fun(Box::new(channel), Box::new(MT::unit()));
        p.funcs[1].body = Body::Prim("channel.close".into());
        let (body, _) = counted(&p);
        assert!(format!("{body:?}").contains("Let(1,"), "{body:?}");
    }

    #[test]
    fn a_parameter_returned_is_moved() {
        let p = prog(vec![list()], vec![], Expr::Local(0));
        assert!(matches!(counted(&p).0, Expr::Local(0)));
    }

    #[test]
    fn a_parameter_used_twice_is_duplicated_once() {
        let p = prog(
            vec![list()],
            vec![],
            Expr::Record(vec![Expr::Local(0), Expr::Local(0)]),
        );
        let s = format!("{:?}", counted(&p).0);
        assert_eq!(s.matches("Dup(0").count(), 1, "{}", s);
        assert!(!s.contains("Drop"), "{}", s);
    }

    #[test]
    fn field_moves_wait_for_later_borrows_without_losing_duplicate_owners() {
        for copies in [1, 2] {
            let string = MT::con("std::String");
            let number = MT::con("std::I64");
            let mut fields = vec![Expr::Local(0); copies];
            fields.push(Expr::Call(1, vec![Expr::Local(0)]));
            let mut p = prog(vec![string.clone()], vec![], Expr::Record(fields));
            let mut types: Vec<_> = (0..copies)
                .map(|i| (i.to_string(), string.clone()))
                .collect();
            types.push((copies.to_string(), number.clone()));
            p.funcs[0].ty = MT::Fun(Box::new(string.clone()), Box::new(MT::Record(types)));
            p.funcs.push(Func {
                name: "length".into(),
                arity: 1,
                locals: vec![string.clone()],
                ty: MT::Fun(Box::new(string), Box::new(number)),
                body: Body::Prim("string.length".into()),
            });
            let (body, locals) = counted(&p);
            let text = format!("{body:?}");
            assert_eq!(text.matches("Dup(").count(), copies - 1, "{text}");
            let calls = call_liveness(&p, &p.funcs[0], &body, &locals).unwrap();
            assert!(
                calls.values().any(|call| call.at_entry.contains(&(0, 1))),
                "{calls:?}"
            );
        }
    }

    #[test]
    fn an_unused_parameter_is_dropped() {
        let p = prog(vec![list()], vec![], Expr::Construct(0, vec![]));
        assert!(matches!(counted(&p).0, Expr::Drop(0, _)));
    }

    #[test]
    fn original_resource_parameters_enter_the_frame_before_dead_drops() {
        let resource = MT::Record(vec![("file".into(), MT::con("std::File"))]);
        let p = prog(
            vec![resource],
            vec![],
            Expr::ResourceRegion {
                parameters: vec![0],
                bindings: vec![],
                body: Box::new(Expr::Construct(0, vec![])),
            },
        );
        let (e, locals) = counted(&p);
        let Expr::ResourceRegion { body, .. } = &e else {
            panic!("parameter dropped before the original region: {e:?}");
        };
        assert!(matches!(**body, Expr::Drop(0, _)), "{e:?}");
        let calls = call_liveness(&p, &p.funcs[0], &e, &locals).unwrap();
        assert_eq!(calls[&(&e as *const Expr)].at_entry, vec![(0, 1)]);
    }

    #[test]
    fn uninitialized_region_bindings_are_not_entry_owners() {
        let resource = MT::Record(vec![("file".into(), MT::con("std::File"))]);
        let p = prog(
            vec![resource.clone()],
            vec![resource],
            Expr::ResourceRegion {
                parameters: vec![],
                bindings: vec![1],
                body: Box::new(Expr::Let(
                    1,
                    Box::new(Expr::Local(0)),
                    Box::new(Expr::Construct(0, vec![])),
                )),
            },
        );
        let (e, locals) = counted(&p);
        let calls = call_liveness(&p, &p.funcs[0], &e, &locals).unwrap();
        assert!(calls[&(&e as *const Expr)]
            .at_entry
            .iter()
            .all(|(l, _)| *l != 1));
    }

    #[test]
    fn scalars_are_not_counted() {
        let i = MT::con("std::I64");
        let p = prog(vec![i], vec![], Expr::Construct(0, vec![]));
        assert!(matches!(counted(&p).0, Expr::Construct(..)));
    }

    #[test]
    fn a_match_dups_the_fields_an_arm_keeps_and_drops_the_rest() {
        // match xs { Nil -> Nil; Cons _ t -> t }
        let body = Expr::Match(
            Box::new(Expr::Local(0)),
            vec![
                (Pat::Construct(0, vec![]), Expr::Construct(0, vec![])),
                (
                    Pat::Construct(1, vec![Pat::Wild, Pat::Bind(1)]),
                    Expr::Local(1),
                ),
            ],
        );
        let p = prog(vec![list()], vec![list()], body);
        let s = format!("{:?}", counted(&p).0);
        assert!(s.contains("Dup(1, Drop(0, Local(1)))"), "{}", s);
        assert!(s.contains("Drop(0, Construct(0, []))"), "{}", s);
    }

    #[test]
    fn a_borrowed_argument_lives_until_the_operation() {
        // a record copy borrows its base while computing the new field
        // from it: the base is dropped after the copy, not before
        let body = Expr::SetFields(
            Box::new(Expr::Local(0)),
            vec![(1, Expr::Field(Box::new(Expr::Local(0)), 1))],
        );
        let p = prog(vec![list()], vec![], body);
        counted(&p);
    }

    #[test]
    fn borrowed_field_keeps_parent_through_a_later_consuming_argument() {
        let record = MT::Record(vec![("items".into(), list())]);
        let mut p = prog(vec![record.clone()], vec![], Expr::Const(Value::unit()));
        p.funcs[0].body = Body::Expr(Expr::Call(
            1,
            vec![
                Expr::Field(Box::new(Expr::Local(0)), 0),
                Expr::Call(2, vec![Expr::Local(0)]),
            ],
        ));
        p.funcs.push(Func {
            name: "borrow".into(),
            arity: 2,
            locals: vec![list(), record.clone()],
            ty: MT::Fun(
                Box::new(list()),
                Box::new(MT::Fun(Box::new(record.clone()), Box::new(list()))),
            ),
            body: Body::Prim("borrow-probe".into()),
        });
        p.funcs.push(Func {
            name: "consume".into(),
            arity: 1,
            locals: vec![record.clone()],
            ty: MT::Fun(Box::new(record.clone()), Box::new(record)),
            body: Body::Expr(Expr::Local(0)),
        });
        let (body, locals) = counted(&p);
        let text = format!("{body:?}");
        assert_eq!(text.matches("Dup(").count(), 1, "{text}");
        let calls = call_liveness(&p, &p.funcs[0], &body, &locals).unwrap();
        fn borrowed_call(e: &Expr) -> Option<&Expr> {
            match e {
                Expr::Call(1, _) => Some(e),
                Expr::Let(_, value, body) => borrowed_call(value).or_else(|| borrowed_call(body)),
                Expr::Trace(_, body) | Expr::Dup(_, body) | Expr::Drop(_, body) => {
                    borrowed_call(body)
                }
                _ => None,
            }
        }
        let call = borrowed_call(&body).unwrap() as *const Expr;
        let outer = &calls[&call];
        assert!(outer.at_entry.contains(&(0, 1)), "{outer:?}");
        // Merely reading the field before the next argument is insufficient:
        // its parent must remain owned when the borrowed operation starts.
        let Body::Expr(unlowered) = &p.funcs[0].body else {
            unreachable!()
        };
        let error = check(&p, &p.funcs[0], unlowered, &p.funcs[0].locals).unwrap_err();
        assert!(error.contains("borrowed at call entry"), "{error}");
    }

    #[test]
    fn parts_keep_their_order() {
        // prim(uncounted read of x, counted part that releases x): the
        // first part must still run before the second
        let mut p = prog(vec![list()], vec![], Expr::Const(Value::unit()));
        p.funcs.push(Func {
            name: "prim".into(),
            arity: 2,
            locals: vec![MT::con("std::I64"), list()],
            ty: MT::Fun(
                Box::new(MT::con("std::I64")),
                Box::new(MT::Fun(Box::new(list()), Box::new(MT::unit()))),
            ),
            body: Body::Prim("prim".into()),
        });
        p.funcs.push(Func {
            name: "len".into(),
            arity: 1,
            locals: vec![list()],
            ty: MT::Fun(Box::new(list()), Box::new(MT::con("std::I64"))),
            body: Body::Prim("len".into()),
        });
        let body = Expr::Call(
            1,
            vec![
                Expr::Call(2, vec![Expr::Local(0)]),
                Expr::Construct(1, vec![Expr::Const(Value::I64(0)), Expr::Local(0)]),
            ],
        );
        p.funcs[0].body = Body::Expr(body);
        let (e, _) = counted(&p);
        // the length is computed first
        let s = format!("{:?}", e);
        let len = s.find("Call(2").unwrap();
        let cons = s.find("Construct(1").unwrap();
        assert!(len < cons, "{}", s);
    }

    #[test]
    fn borrowed_parameters_do_not_become_cleanup_owners() {
        let p = prog(vec![list(), list()], vec![], Expr::Local(1));
        let (body, locals) = insert_function(&p, &p.funcs[0], &[0]).unwrap();
        assert!(matches!(body, Expr::Local(1)));
        let live = ownership_liveness(&p, &p.funcs[0], &body, &locals, &[0]).unwrap();
        assert!(live
            .values()
            .all(|c| !c.before_arguments.iter().any(|(l, _)| *l == 0)));
        let bad = Expr::Drop(0, Box::new(body));
        assert!(ownership_liveness(&p, &p.funcs[0], &bad, &locals, &[0]).is_err());
    }

    #[test]
    fn returned_borrowed_parameter_acquires_an_owner() {
        let p = prog(vec![list()], vec![], Expr::Local(0));
        let (body, locals) = insert_function(&p, &p.funcs[0], &[0]).unwrap();
        assert!(matches!(&body, Expr::Dup(0, next) if matches!(**next, Expr::Local(0))));
        ownership_liveness(&p, &p.funcs[0], &body, &locals, &[0]).unwrap();
        assert!(ownership_liveness(&p, &p.funcs[0], &Expr::Local(0), &locals, &[0]).is_err());
    }

    #[test]
    fn external_borrow_survives_consumption_of_a_local_copy() {
        let mut p = prog(
            vec![list()],
            vec![MT::unit()],
            Expr::Let(
                1,
                Box::new(Expr::Call(1, vec![Expr::Local(0)])),
                Box::new(Expr::Local(0)),
            ),
        );
        p.funcs.push(Func {
            name: "consume".into(),
            arity: 1,
            locals: vec![list()],
            ty: MT::Fun(Box::new(list()), Box::new(MT::unit())),
            body: Body::Expr(Expr::Const(Value::unit())),
        });
        let (body, locals) = insert_function(&p, &p.funcs[0], &[0]).unwrap();
        let live = ownership_liveness(&p, &p.funcs[0], &body, &locals, &[0]).unwrap();
        // Both escapes receive their own reference; after the first transfer,
        // the caller's original borrow is still valid for the second one.
        assert_eq!(format!("{body:?}").matches("Dup(0,").count(), 2);
        assert!(live
            .values()
            .any(|c| c.before_arguments == vec![(0, 1)] && c.at_entry.is_empty()));
    }

    #[test]
    fn call_liveness_distinguishes_borrows_transfers_and_duplicate_owners() {
        let mut p = prog(vec![list()], vec![MT::unit()], Expr::Local(0));
        p.funcs.push(Func {
            name: "borrow".into(),
            arity: 1,
            locals: vec![list()],
            ty: MT::Fun(Box::new(list()), Box::new(MT::unit())),
            body: Body::Prim("probe.borrow".into()),
        });
        let body = Expr::Dup(
            0,
            Box::new(Expr::Let(
                1,
                Box::new(Expr::Call(1, vec![Expr::Local(0)])),
                Box::new(Expr::Drop(0, Box::new(Expr::Call(0, vec![Expr::Local(0)])))),
            )),
        );
        let calls = call_liveness(&p, &p.funcs[0], &body, &p.funcs[0].locals).unwrap();
        assert!(calls
            .values()
            .any(|c| c.before_arguments == vec![(0, 2)] && c.at_entry == vec![(0, 2)]));
        assert!(calls
            .values()
            .any(|c| c.before_arguments == vec![(0, 1)] && c.at_entry.is_empty()));
    }

    #[test]
    fn earlier_consumed_arguments_remain_owned_during_later_calls() {
        let mut p = prog(vec![list()], vec![], Expr::Local(0));
        p.funcs.push(Func {
            name: "produce".into(),
            arity: 1,
            locals: vec![list()],
            ty: MT::Fun(Box::new(list()), Box::new(list())),
            body: Body::Prim("probe.produce".into()),
        });
        p.funcs[0].body = Body::Expr(Expr::Record(vec![
            Expr::Call(1, vec![Expr::Local(0)]),
            Expr::Call(1, vec![Expr::Local(0)]),
        ]));
        let (body, locals) = counted(&p);
        let calls = call_liveness(&p, &p.funcs[0], &body, &locals).unwrap();
        let second = calls
            .values()
            .find(|c| c.at_entry.iter().any(|(l, _)| *l > 0))
            .unwrap();
        assert_eq!(second.at_entry.len(), 2); // input plus the first produced value
        assert_eq!(second.at_entry[0], (0, 1));
        assert_eq!(second.at_entry[1].1, 1);
    }

    #[test]
    fn nested_constructor_temporaries_inherit_the_function_result_shape() {
        let inner = MT::con("Inner");
        let outer = MT::con("Outer");
        let string = MT::con("std::String");
        let i64 = MT::con("std::I64");
        let body = Expr::Construct(
            0,
            vec![
                Expr::Construct(0, vec![Expr::Local(0)]),
                Expr::Call(1, vec![Expr::Const(Value::I64(0))]),
            ],
        );
        let mut p = prog(vec![string.clone()], vec![], body);
        p.shapes.insert(
            inner.clone(),
            TypeShape::Adt(vec![("Leaf".into(), vec![string.clone()])]),
        );
        p.shapes.insert(
            outer.clone(),
            TypeShape::Adt(vec![("Pair".into(), vec![inner.clone(), i64.clone()])]),
        );
        p.funcs[0].ty = MT::Fun(Box::new(string), Box::new(outer));
        p.funcs.push(Func {
            name: "guard".into(),
            arity: 1,
            locals: vec![i64.clone()],
            ty: MT::Fun(Box::new(i64.clone()), Box::new(i64)),
            body: Body::Prim("probe.guard".into()),
        });
        let (body, locals) = counted(&p);
        assert!(locals.contains(&inner));
        assert!(
            !locals.contains(&unknown()),
            "untyped constructor temporary: {locals:?}"
        );
        let calls = call_liveness(&p, &p.funcs[0], &body, &locals).unwrap();
        assert!(calls
            .values()
            .any(|c| c.at_entry.iter().any(|(l, _)| locals[*l as usize] == inner)));
    }

    #[test]
    fn dynamic_arguments_and_updates_keep_nested_constructor_types() {
        let inner = MT::con("Inner");
        let string = MT::con("std::String");
        let i64 = MT::con("std::I64");
        let ft = MT::Fun(
            Box::new(inner.clone()),
            Box::new(MT::Fun(Box::new(i64.clone()), Box::new(inner.clone()))),
        );
        let body = Expr::Apply(
            Box::new(Expr::Local(0)),
            vec![
                Expr::Construct(0, vec![Expr::Local(1)]),
                Expr::Const(Value::I64(1)),
            ],
        );
        let mut p = prog(vec![ft.clone(), string.clone()], vec![], body);
        p.shapes.insert(
            inner.clone(),
            TypeShape::Adt(vec![("Leaf".into(), vec![string.clone()])]),
        );
        p.funcs[0].ty = MT::Fun(
            Box::new(ft),
            Box::new(MT::Fun(Box::new(string.clone()), Box::new(inner.clone()))),
        );
        let (_, locals) = counted(&p);
        assert!(locals.contains(&inner));
        assert!(!locals.contains(&unknown()));
        let record = MT::Record(vec![
            ("payload".into(), inner.clone()),
            ("word".into(), i64),
        ]);
        p.funcs[0].locals = vec![record.clone(), string.clone()];
        p.funcs[0].ty = MT::Fun(
            Box::new(record.clone()),
            Box::new(MT::Fun(Box::new(string), Box::new(record))),
        );
        p.funcs[0].body = Body::Expr(Expr::SetFields(
            Box::new(Expr::Local(0)),
            vec![(0, Expr::Construct(0, vec![Expr::Local(1)]))],
        ));
        let (_, locals) = counted(&p);
        assert!(locals.contains(&inner));
        assert!(!locals.contains(&unknown()));
    }

    #[test]
    fn consumed_value_conversion_keeps_only_remaining_caller_owners() {
        let body = Expr::Record(vec![Expr::Local(0), Expr::Local(1)]);
        let p = prog(vec![list(), list()], vec![], body.clone());
        let live = ownership_liveness(&p, &p.funcs[0], &body, &p.funcs[0].locals, &[]).unwrap();
        let Expr::Record(fields) = &body else {
            unreachable!()
        };
        let first = live.get(&(&fields[0] as *const Expr)).unwrap();
        assert_eq!(first.before_arguments, vec![(0, 1), (1, 1)]);
        assert_eq!(first.at_entry, vec![(1, 1)]);
        assert!(live
            .get(&(&fields[1] as *const Expr))
            .unwrap()
            .at_entry
            .is_empty());
    }

    #[test]
    fn update_liveness_keeps_the_borrowed_base_and_remaining_owners() {
        let string = MT::con("std::String");
        let record = MT::Record(vec![
            ("kept".into(), string.clone()),
            ("replaced".into(), string.clone()),
        ]);
        let body = Expr::Let(
            3,
            Box::new(Expr::SetFields(
                Box::new(Expr::Local(0)),
                vec![(1, Expr::Local(1))],
            )),
            Box::new(Expr::Drop(
                0,
                Box::new(Expr::Drop(2, Box::new(Expr::Local(3)))),
            )),
        );
        let p = prog(
            vec![record.clone(), string.clone(), string],
            vec![record],
            body.clone(),
        );
        let live = ownership_liveness(&p, &p.funcs[0], &body, &p.funcs[0].locals, &[]).unwrap();
        let Expr::Let(_, update, _) = &body else {
            unreachable!()
        };
        let call = live.get(&(&**update as *const Expr)).unwrap();
        assert_eq!(call.before_arguments, vec![(0, 1), (1, 1), (2, 1)]);
        assert_eq!(call.at_entry, vec![(0, 1), (2, 1)]);
    }

    #[test]
    fn retain_liveness_excludes_the_unfinished_extra_reference() {
        let body = Expr::Dup(
            0,
            Box::new(Expr::Record(vec![
                Expr::Local(0),
                Expr::Local(0),
                Expr::Local(1),
            ])),
        );
        let p = prog(vec![list(), list()], vec![], body.clone());
        let calls = call_liveness(&p, &p.funcs[0], &body, &p.funcs[0].locals).unwrap();
        let retaining = calls.get(&(&body as *const Expr)).unwrap();
        assert_eq!(retaining.before_arguments, vec![(0, 1), (1, 1)]);
        assert_eq!(retaining.at_entry, vec![(0, 1), (1, 1)]);
        assert!(calls
            .values()
            .any(|c| c.before_arguments == vec![(0, 2), (1, 1)] && c.at_entry.is_empty()));
    }

    #[test]
    fn constructors_transfer_fields_and_keep_other_caller_owners() {
        let record = MT::Record(vec![("0".into(), list())]);
        let body = Expr::Let(
            2,
            Box::new(Expr::Record(vec![Expr::Local(0)])),
            Box::new(Expr::Record(vec![Expr::Local(2), Expr::Local(1)])),
        );
        let p = prog(vec![list(), list()], vec![record], body.clone());
        let calls = call_liveness(&p, &p.funcs[0], &body, &p.funcs[0].locals).unwrap();
        assert_eq!(calls.len(), 2);
        assert!(calls
            .values()
            .any(|c| c.before_arguments == vec![(0, 1), (1, 1)] && c.at_entry == vec![(1, 1)]));
        assert!(calls
            .values()
            .any(|c| c.before_arguments == vec![(1, 1), (2, 1)] && c.at_entry.is_empty()));
    }

    #[test]
    fn earlier_duplicate_remains_owned_during_the_final_call() {
        let mut p = prog(vec![list()], vec![], Expr::Local(0));
        p.funcs.push(Func {
            name: "produce".into(),
            arity: 1,
            locals: vec![list()],
            ty: MT::Fun(Box::new(list()), Box::new(list())),
            body: Body::Prim("probe.produce".into()),
        });
        p.funcs[0].body = Body::Expr(Expr::Record(vec![
            Expr::Local(0),
            Expr::Call(1, vec![Expr::Local(0)]),
        ]));
        let (body, locals) = counted(&p);
        let calls = call_liveness(&p, &p.funcs[0], &body, &locals).unwrap();
        let call = calls
            .values()
            .find(|call| call.at_entry.iter().any(|(local, _)| *local > 0))
            .unwrap();
        assert_eq!(call.at_entry.len(), 2);
        assert_eq!(call.at_entry[0], (0, 1));
        assert!(call.at_entry[1].0 > 0);
        assert_eq!(call.at_entry[1].1, 1);
    }

    #[test]
    fn earlier_owner_remains_owned_during_a_final_scalar_call() {
        let mut p = prog(vec![list()], vec![], Expr::Local(0));
        p.funcs.push(Func {
            name: "length".into(),
            arity: 1,
            locals: vec![list()],
            ty: MT::Fun(Box::new(list()), Box::new(MT::con("std::I64"))),
            body: Body::Prim("len".into()),
        });
        p.funcs[0].body = Body::Expr(Expr::Record(vec![
            Expr::Local(0),
            Expr::Call(1, vec![Expr::Local(0)]),
        ]));
        let (body, locals) = counted(&p);
        let calls = call_liveness(&p, &p.funcs[0], &body, &locals).unwrap();
        let call = calls
            .values()
            .find(|call| call.at_entry.iter().any(|(local, _)| *local > 0))
            .unwrap();
        assert_eq!(call.at_entry.len(), 2);
        assert_eq!(call.at_entry[0], (0, 1));
        assert!(call.at_entry[1].0 > 0);
        assert_eq!(call.at_entry[1].1, 1);
    }

    #[test]
    fn earlier_caf_owner_remains_owned_during_a_final_scalar_call() {
        let mut p = prog(vec![list()], vec![], Expr::Local(0));
        p.funcs.push(Func {
            name: "cached".into(),
            arity: 0,
            locals: vec![],
            ty: list(),
            body: Body::Expr(Expr::Construct(0, vec![])),
        });
        p.funcs.push(Func {
            name: "length".into(),
            arity: 1,
            locals: vec![list()],
            ty: MT::Fun(Box::new(list()), Box::new(MT::con("std::I64"))),
            body: Body::Prim("len".into()),
        });
        p.funcs[0].body = Body::Expr(Expr::Record(vec![
            Expr::Func(1),
            Expr::Call(2, vec![Expr::Local(0)]),
        ]));
        let (body, locals) = counted(&p);
        let calls = call_liveness(&p, &p.funcs[0], &body, &locals).unwrap();
        let scalar = calls
            .values()
            .find(|call| call.at_entry.iter().any(|(local, _)| *local > 0))
            .unwrap();
        assert_eq!(scalar.at_entry.len(), 2);
        assert_eq!(scalar.at_entry[0], (0, 1));
        assert_eq!(scalar.at_entry[1].1, 1);
    }

    #[test]
    fn matched_value_conversion_keeps_remaining_caller_owners() {
        let record = MT::Record(vec![("0".into(), list())]);
        let body = Expr::Let(
            2,
            Box::new(Expr::Match(
                Box::new(Expr::Local(0)),
                vec![(Pat::Wild, Expr::Local(0))],
            )),
            Box::new(Expr::Drop(1, Box::new(Expr::Local(2)))),
        );
        let mut p = prog(
            vec![record.clone(), list()],
            vec![record.clone()],
            body.clone(),
        );
        p.funcs[0].ty = MT::Fun(
            Box::new(record.clone()),
            Box::new(MT::Fun(Box::new(list()), Box::new(record))),
        );
        let live = ownership_liveness(&p, &p.funcs[0], &body, &p.funcs[0].locals, &[]).unwrap();
        let Expr::Let(_, matched, _) = &body else {
            unreachable!()
        };
        let value = live.get(&(&**matched as *const Expr)).unwrap();
        assert_eq!(value.before_arguments, vec![(0, 1), (1, 1)]);
        assert_eq!(value.at_entry, vec![(1, 1)]);
    }

    #[test]
    fn borrowed_pattern_values_are_not_unwind_owners() {
        let mut p = prog(vec![list()], vec![list(), MT::unit()], Expr::Local(0));
        p.funcs.push(Func {
            name: "borrow".into(),
            arity: 1,
            locals: vec![list()],
            ty: MT::Fun(Box::new(list()), Box::new(MT::unit())),
            body: Body::Prim("probe.borrow".into()),
        });
        let body = Expr::Match(
            Box::new(Expr::Local(0)),
            vec![
                (
                    Pat::Construct(0, vec![]),
                    Expr::Drop(0, Box::new(Expr::Construct(0, vec![]))),
                ),
                (
                    Pat::Construct(1, vec![Pat::Wild, Pat::Bind(1)]),
                    Expr::Let(
                        2,
                        Box::new(Expr::Call(1, vec![Expr::Local(1)])),
                        Box::new(Expr::Drop(0, Box::new(Expr::Construct(0, vec![])))),
                    ),
                ),
            ],
        );
        let calls = call_liveness(&p, &p.funcs[0], &body, &p.funcs[0].locals).unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls.values().next().unwrap().at_entry, vec![(0, 1)]);
    }

    #[test]
    fn an_extra_reference_does_not_end_a_borrow() {
        // One arm keeps a field of a caller's record; the other ignores it.
        let string = MT::con("std::String");
        let pair = MT::Record(vec![
            ("0".into(), string.clone()),
            ("1".into(), string.clone()),
        ]);
        let choose = |kept: Expr| {
            Expr::Let(
                2,
                Box::new(Expr::Field(Box::new(Expr::Local(0)), 0)),
                Box::new(Expr::Match(
                    Box::new(Expr::Local(1)),
                    vec![
                        (Pat::Lit(Value::I64(0)), kept),
                        (Pat::Wild, Expr::Const(Value::Str("other".into()))),
                    ],
                )),
            )
        };
        let mut p = prog(
            vec![pair.clone(), MT::con("std::I64")],
            vec![string.clone()],
            choose(Expr::Local(2)),
        );
        p.funcs[0].ty = MT::Fun(
            Box::new(pair),
            Box::new(MT::Fun(Box::new(MT::con("std::I64")), Box::new(string))),
        );
        let (body, locals) = insert_function(&p, &p.funcs[0], &[0]).unwrap();
        assert!(format!("{body:?}").contains("Dup(2,"), "{body:?}");
        ownership_liveness(&p, &p.funcs[0], &body, &locals, &[0]).unwrap();
        // The extra reference must still be given up, and only once.
        let lost = Expr::Dup(2, Box::new(Expr::Const(Value::Str("lost".into()))));
        let twice = Expr::Dup(
            2,
            Box::new(Expr::Drop(
                2,
                Box::new(Expr::Drop(
                    2,
                    Box::new(Expr::Const(Value::Str("twice".into()))),
                )),
            )),
        );
        for wrong in [lost, twice] {
            assert!(ownership_liveness(&p, &p.funcs[0], &choose(wrong), &locals, &[0]).is_err());
        }
    }

    #[test]
    fn the_checker_rejects_mistakes() {
        let p = prog(vec![list()], vec![], Expr::Local(0));
        // a reference kept
        assert!(checked(&p, Expr::Construct(0, vec![])).is_err());
        // released twice
        let twice = Expr::Drop(
            0,
            Box::new(Expr::Drop(0, Box::new(Expr::Construct(0, vec![])))),
        );
        assert!(checked(&p, twice).is_err());
        // consumed twice without a Dup
        assert!(checked(&p, Expr::Record(vec![Expr::Local(0), Expr::Local(0)])).is_err());
        // read after its last reference
        let late = Expr::Drop(0, Box::new(Expr::Field(Box::new(Expr::Local(0)), 0)));
        assert!(checked(&p, late).is_err());
        // arms that disagree
        let arms = Expr::Match(
            Box::new(Expr::Local(0)),
            vec![
                (Pat::Construct(0, vec![]), Expr::Local(0)),
                (Pat::Wild, Expr::Construct(0, vec![])),
            ],
        );
        assert!(checked(&p, arms).is_err());
    }
}
