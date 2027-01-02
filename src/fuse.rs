//! Fusion of list pipelines: `range a b | map f | filter p | fold g z`
//! (and the same over any list) becomes one `loop` whose state is the
//! position, the accumulator and the values the stages capture, so no
//! intermediate list is built. The C backend runs that loop with its state
//! in locals (`loop_shape` in src/cgen.rs).
//! Numeric array maps/folds use the same analysis. An immediately consumed
//! `array.generate` can supply indices directly to the loop when elements,
//! accumulator and captures are inline numbers. Its original count bound is
//! checked before entering the loop even though no array is allocated. A fold
//! of `array.zip-with` reads both arrays at one position in the same way.
//!
//! Fusing interleaves the stages: unfused, `map f` runs on every element
//! before `filter p` sees the first; fused, each element goes through every
//! stage in turn. That is unobservable when the stages are total apart from
//! their traps, and the traps cannot be told apart:
//!
//! - every stage function is pure (it calls only known functions and the
//!   primitives below) and terminates (no recursion, no `loop`);
//! - all the stages together can raise at most one trap message (say
//!   `arithmetic overflow in I64`): whichever stage raises it first, the
//!   program prints the same and exits the same way.
//!
//! The analysis is `Behaviors`: the trap messages a function can raise,
//! or `None` when it may do anything else (effects, divergence, calls of
//! unknown functions, primitives not listed here).

mod reads;
pub(crate) mod states;

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use crate::ir::*;
use crate::value::Value;

mod array_zip;

/// The trap messages an expression can raise when it is evaluated; `None`
/// when it may do anything else.
type Traps = Option<BTreeSet<String>>;

use reads::{Reading, Reads};

fn union(a: Traps, b: Traps) -> Traps {
    let (mut a, b) = (a?, b?);
    a.extend(b);
    Some(a)
}

fn none() -> Traps {
    Some(BTreeSet::new())
}

enum Num {
    Int(String),
    Float,
}

fn num(t: &MT) -> Option<Num> {
    let MT::Con(n, args) = t else { return None };
    if !args.is_empty() {
        return None;
    }
    let short = n.trim_start_matches("std::");
    if crate::solve::INT_TYPES.contains(&short) {
        Some(Num::Int(short.to_string()))
    } else if crate::solve::FLOAT_TYPES.contains(&short) {
        Some(Num::Float)
    } else {
        None
    }
}

/// These states can own storage, but releasing it has no resource-close effect.
/// Keep this bounded: no recursive records, closures or arbitrary type expansion.
pub(crate) fn numeric_iteration_state(ty: &MT) -> bool {
    num(ty).is_some()
        || matches!(ty, MT::Con(name, elements)
            if matches!(name.as_str(), "std::List" | "std::Array")
                && elements.len() == 1 && num(&elements[0]).is_some())
}

struct Behaviors<'p> {
    funcs: &'p [Func],
    memo: HashMap<FuncId, Traps>,
    active: Vec<FuncId>,
}

impl<'p> Behaviors<'p> {
    fn new(funcs: &'p [Func]) -> Self {
        Behaviors {
            funcs,
            memo: HashMap::new(),
            active: Vec::new(),
        }
    }

    /// What calling function `id` with `args` (all of them) can do.
    fn call(&mut self, id: FuncId, args: &[Expr]) -> Traps {
        // Rewrites can introduce functions after this analysis snapshot.
        // Their behavior is unproved here, rather than an index into old IR.
        let f = self.funcs.get(id)?;
        match &f.body {
            Body::Ctor(_) => none(),
            Body::Prim(sym) => match self.higher_order(sym, args) {
                Some(t) => t,
                None => prim(sym, &f.ty, args),
            },
            Body::Expr(e) => {
                if let Some(t) = self.memo.get(&id) {
                    return t.clone();
                }
                // recursion may not terminate
                if self.active.contains(&id) {
                    return None;
                }
                self.active.push(id);
                let t = self.expr(e);
                self.active.pop();
                self.memo.insert(id, t.clone());
                t
            }
            _ => None,
        }
    }

    /// What a higher-order primitive can do: what its function argument
    /// can, when it is a known function. `None` when `sym` is not one.
    fn higher_order(&mut self, sym: &str, args: &[Expr]) -> Option<Traps> {
        let n = match sym {
            "map" | "filter" | "find" | "take-while" | "drop-while" => 1,
            "fold" => 2,
            _ => return None,
        };
        Some(
            match args.first().and_then(|f| fn_value(self.funcs, f, n)) {
                Some((id, _)) => self.call(id, &dummy_args(self.funcs, id)),
                None => None,
            },
        )
    }

    fn all(&mut self, es: &[Expr]) -> Traps {
        es.iter().fold(none(), |acc, e| union(acc, self.expr(e)))
    }

    fn expr(&mut self, e: &Expr) -> Traps {
        match e {
            // Resource release is observable even when the source arrow is
            // pure. Fusion must not interleave an original frame's cleanup.
            Expr::ResourceRegion { .. } => None,
            Expr::Trace(_, b) | Expr::Dup(_, b) | Expr::Drop(_, b) => self.expr(b),
            Expr::BorrowGlobal(_, global, body) => {
                let initial = self.call(*global, &[]);
                union(initial, self.expr(body))
            }
            Expr::Local(_) | Expr::Const(_) => none(),
            // a constant binding is evaluated; a function is a value
            Expr::Func(id) => {
                if self.funcs.get(*id)?.arity == 0 {
                    self.call(*id, &[])
                } else {
                    none()
                }
            }
            Expr::Call(id, args) => union(self.all(args), self.call(*id, args)),
            Expr::Apply(f, args) => {
                let (id, mut all) = match &**f {
                    Expr::Func(id) => (*id, Vec::new()),
                    Expr::Apply(g, pre) => match &**g {
                        Expr::Func(id) => (*id, pre.clone()),
                        _ => return None,
                    },
                    _ => return None,
                };
                all.extend(args.iter().cloned());
                let arity = self.funcs.get(id)?.arity as usize;
                let t = self.all(&all);
                if all.len() < arity {
                    t
                } else if all.len() == arity {
                    union(t, self.call(id, &all))
                } else {
                    None
                }
            }
            Expr::Construct(_, a) | Expr::Record(a) => self.all(a),
            Expr::Field(r, _) => self.expr(r),
            Expr::SetFields(r, s) => {
                let t = self.expr(r);
                s.iter().fold(t, |acc, (_, x)| union(acc, self.expr(x)))
            }
            Expr::Let(_, v, b) => union(self.expr(v), self.expr(b)),
            Expr::Match(s, arms) => {
                let t = self.expr(s);
                arms.iter().fold(t, |acc, (_, b)| union(acc, self.expr(b)))
            }
        }
    }
}

/// What a primitive can do: only the explicitly proved contracts below are known.
fn prim(sym: &str, ty: &MT, args: &[Expr]) -> Traps {
    let (params, result) = ty.params(2);
    match sym {
        "eq" | "ne" | "lt" | "le" | "gt" | "ge" | "compare" | "min" | "max" => {
            // primitive numbers only: anything else compares structurally
            params.first().and_then(|t| num(t)).map(|_| BTreeSet::new())
        }
        // Hash accepts finite immutable structural values, not functions or
        // resources. It reads canonical bytes without callbacks or language
        // traps. Its borrowed input stays owned by the ordinary fused loop.
        "hash" => none(),
        // Integer conversion to F64 is defined for every supported integer.
        // It can round, but neither invokes a callback nor raises a trap.
        "int.to-float" if *result == MT::con("std::F64") => match num(params.first()?)? {
            Num::Int(_) => none(),
            Num::Float => None,
        },
        // Conversion keeps its actual rounding/NaN operation. It has no
        // language trap, so it may run directly on an array element instead
        // of first copying that element into an intermediate numeric list.
        "float.convert"
            if matches!(num(params.first()?), Some(Num::Float))
                && matches!(num(result), Some(Num::Float)) =>
        {
            none()
        }
        // F64 lane arithmetic/sum is total. Binary operations use the actual
        // common prefix, so their new array is no larger than either valid
        // input array, even for manually constructed records.
        "simd.add" | "simd.sub" | "simd.mul" | "simd.div" | "simd.min" | "simd.max"
            if f64_lanes(result).is_some() =>
        {
            none()
        }
        "simd.sum" if params.first().and_then(|t| f64_lanes(t)).is_some() => none(),
        "simd._dot-f64" | "simd._splat-dot-f64" => none(),
        // Splat has a declared size instead of an existing input array. Prove
        // its array limit on all targets, including 32-bit WASI: eight header
        // bytes and eight bytes per F64 lane. Larger shapes remain unknown.
        "simd.splat" if f64_lanes(result).is_some_and(|n| n <= (u32::MAX as u64 - 8) / 8) => none(),
        // These integer operations are total, including boxed wide integers.
        // Shifts are deliberately absent: their bit count can trap.
        "bit.and" | "bit.or" | "bit.xor" | "bit.not" => match num(result)? {
            Num::Int(_) => none(),
            Num::Float => None,
        },
        "prim.zero" | "prim.one" => num(result).map(|_| BTreeSet::new()),
        "prim.add" | "prim.sub" | "prim.mul" | "prim.neg" => match num(result)? {
            Num::Float => none(),
            Num::Int(n) => Some(BTreeSet::from([format!("arithmetic overflow in {}", n)])),
        },
        "prim.div" | "prim.rem" => match num(result)? {
            Num::Float => none(),
            Num::Int(n) => {
                // a literal divisor other than 0 and -1 cannot trap
                let safe = match args.first() {
                    Some(Expr::Const(v)) => v.as_i128().is_some_and(|d| d != 0 && d != -1),
                    _ => false,
                };
                if safe {
                    none()
                } else {
                    Some(BTreeSet::from([
                        "division by zero".to_string(),
                        format!("arithmetic overflow in {}", n),
                    ]))
                }
            }
        },
        // total, and with no effect but allocation (running out of memory
        // is not a trap a program can tell from another)
        "show" | "array._show-list" | "concat" | "string.length" | "string.byte-length"
        | "string.chars" | "split" | "join" | "lower" | "upper" | "trim" | "trim-start"
        | "trim-end" | "length" | "reverse" | "last" | "not" | "and" | "or" | "range" => none(),
        // ordered maps and sets: structural comparisons of keys
        s if (s.starts_with("map.") || s.starts_with("set."))
            && !matches!(
                s,
                "map.update" | "map.map-values" | "map._key-at" | "map._value-at"
            ) =>
        {
            none()
        }
        _ => None,
    }
}

/// What comparing two values of a type for equality can do.
fn equality(ty: &MT) -> Traps {
    (num(ty).is_some() || *ty == MT::con("std::String")).then(BTreeSet::new)
}

fn f64_lanes(ty: &MT) -> Option<u64> {
    let MT::Con(name, args) = ty else { return None };
    match (name.as_str(), args.as_slice()) {
        ("std::Vec", [MT::Nat(n), element]) if *element == MT::con("std::F64") => Some(*n),
        _ => None,
    }
}

fn unboxed_numeric(ty: &MT) -> bool {
    let MT::Con(name, args) = ty else {
        return false;
    };
    args.is_empty()
        && matches!(
            name.strip_prefix("std::").unwrap_or(name),
            "I8" | "I16"
                | "I32"
                | "I64"
                | "ISize"
                | "U8"
                | "U16"
                | "U32"
                | "U64"
                | "USize"
                | "F32"
                | "F64"
        )
}

/// Flat numeric records have no owned children or observable close operation.
/// The record box itself may be shared; zip-with keeps both source lists live
/// and acquires callback arguments through its existing typed ownership path.
fn zip_map_element(shapes: &Shapes, ty: &MT) -> bool {
    unboxed_numeric(ty)
        || record_fields(shapes, ty).is_some_and(|fields| {
            !fields.is_empty() && fields.iter().all(|(_, field)| unboxed_numeric(field))
        })
}

/// A fold's state that a loop keeps in its own fields: a number, or a record
/// of such states. It owns nothing.
pub(crate) fn numeric_state(shapes: &Shapes, ty: &MT) -> bool {
    fn check(shapes: &Shapes, ty: &MT, depth: usize) -> bool {
        unboxed_numeric(ty)
            || depth > 0
                && record_fields(shapes, ty).is_some_and(|fields| {
                    !fields.is_empty()
                        && fields
                            .iter()
                            .all(|(_, field)| check(shapes, field, depth - 1))
                })
    }
    check(shapes, ty, 3)
}

fn numeric_literal_list(mut expression: &Expr) -> Option<Vec<Value>> {
    let mut values = Vec::new();
    loop {
        match expression {
            Expr::Construct(0, fields) if fields.is_empty() => return Some(values),
            Expr::Const(Value::Data(0, fields)) if fields.is_empty() => return Some(values),
            Expr::Construct(1, fields) if fields.len() == 2 => {
                let Expr::Const(value) = &fields[0] else {
                    return None;
                };
                if !matches!(
                    value,
                    Value::I8(_)
                        | Value::U8(_)
                        | Value::I16(_)
                        | Value::U16(_)
                        | Value::I32(_)
                        | Value::U32(_)
                        | Value::I64(_)
                        | Value::U64(_)
                        | Value::F32(_)
                        | Value::F64(_)
                ) {
                    return None;
                }
                values.push(value.clone());
                expression = &fields[1];
            }
            _ => return None,
        }
    }
}

/// The elements of a written list, first to last.
fn written_list(mut expression: &Expr) -> Option<Vec<Expr>> {
    let mut elements = Vec::new();
    loop {
        match expression {
            Expr::Construct(0, fields) if fields.is_empty() => return Some(elements),
            Expr::Const(Value::Data(0, fields)) if fields.is_empty() => return Some(elements),
            Expr::Construct(1, fields)
                if fields.len() == 2 && elements.len() < crate::ownership::MAX_WRITTEN =>
            {
                elements.push(fields[0].clone());
                expression = &fields[1];
            }
            _ => return None,
        }
    }
}

/// Most numbers of a nested state: the widest record passed as a C struct.
const MAX_LEAVES: usize = 8;

/// The types of the numbers inside a state, in order.
fn number_types(shapes: &Shapes, ty: &MT, out: &mut Vec<MT>) {
    match record_fields(shapes, ty) {
        Some(fields) => fields
            .iter()
            .for_each(|(_, t)| number_types(shapes, t, out)),
        None => out.push(ty.clone()),
    }
}

/// The numbers inside a nested state, in order. `None` when it has no record
/// inside a record, or too many numbers.
fn nested_leaves(shapes: &Shapes, ty: &MT) -> Option<Vec<MT>> {
    let nested = record_fields(shapes, ty)?
        .iter()
        .any(|(_, field)| record_fields(shapes, field).is_some());
    if !nested || !numeric_state(shapes, ty) {
        return None;
    }
    let mut leaves = Vec::new();
    number_types(shapes, ty, &mut leaves);
    (leaves.len() <= MAX_LEAVES).then_some(leaves)
}

/// The record type of `leaves`, in order.
fn flat_type(leaves: Vec<MT>) -> MT {
    MT::Record(
        leaves
            .into_iter()
            .enumerate()
            .map(|(i, ty)| (i.to_string(), ty))
            .collect(),
    )
}

/// The nested state of type `ty` whose numbers are the fields of `flat`.
fn nested_state(shapes: &Shapes, ty: &MT, flat: &Expr, next: &mut u32) -> Expr {
    match record_fields(shapes, ty) {
        Some(fields) => Expr::Record(
            fields
                .iter()
                .map(|(_, t)| nested_state(shapes, t, flat, next))
                .collect(),
        ),
        None => {
            *next += 1;
            Expr::Field(Box::new(flat.clone()), *next - 1)
        }
    }
}

/// Read the numbers of the nested state `whole`, in order.
fn leaf_reads(shapes: &Shapes, ty: &MT, whole: &Expr, out: &mut Vec<Expr>) {
    match (record_fields(shapes, ty), whole) {
        (Some(fields), Expr::Const(Value::Record(values))) => {
            for ((_, t), value) in fields.iter().zip(values.iter()) {
                leaf_reads(shapes, t, &Expr::Const(value.clone()), out);
            }
        }
        (Some(fields), whole) => {
            for (i, (_, t)) in fields.iter().enumerate() {
                let field = Expr::Field(Box::new(whole.clone()), i as u32);
                leaf_reads(shapes, t, &field, out);
            }
        }
        (None, whole) => out.push(whole.clone()),
    }
}

/// Whether `e` builds a record after its bindings.
fn builds_record(e: &Expr) -> bool {
    match e {
        Expr::Let(_, _, b) => builds_record(b),
        Expr::Record(_) => true,
        _ => false,
    }
}

/// Split `e`, of type `ty`, into bindings in evaluation order and its numbers,
/// each of which can then be read more than once.
fn take_numbers(
    shapes: &Shapes,
    locals: &mut Vec<MT>,
    ty: &MT,
    e: Expr,
    binds: &mut Vec<(Local, Expr)>,
    out: &mut Vec<Expr>,
) {
    match (record_fields(shapes, ty), e) {
        (_, Expr::Let(l, v, b)) => {
            binds.push((l, *v));
            take_numbers(shapes, locals, ty, *b, binds, out);
        }
        (Some(fields), Expr::Record(values)) => {
            for ((_, t), value) in fields.iter().zip(values) {
                take_numbers(shapes, locals, t, value, binds, out);
            }
        }
        (None, e @ (Expr::Local(_) | Expr::Const(_))) => out.push(e),
        (_, e) => {
            let l = locals.len() as Local;
            locals.push(ty.clone());
            binds.push((l, e));
            leaf_reads(shapes, ty, &Expr::Local(l), out);
        }
    }
}

/// The part of a value of type `ty` that `path` selects, from its `numbers`.
fn part_of(shapes: &Shapes, ty: &MT, path: &[u32], numbers: &[Expr]) -> Expr {
    let count = |t: &MT| {
        let mut types = Vec::new();
        number_types(shapes, t, &mut types);
        types.len()
    };
    match (record_fields(shapes, ty), path) {
        (Some(fields), [first, rest @ ..]) => {
            let skipped: usize = fields[..*first as usize]
                .iter()
                .map(|(_, t)| count(t))
                .sum();
            part_of(
                shapes,
                &fields[*first as usize].1,
                rest,
                &numbers[skipped..],
            )
        }
        (Some(fields), []) => {
            let mut start = 0;
            Expr::Record(
                fields
                    .iter()
                    .map(|(_, t)| {
                        let part = part_of(shapes, t, &[], &numbers[start..]);
                        start += count(t);
                        part
                    })
                    .collect(),
            )
        }
        (None, _) => numbers[0].clone(),
    }
}

/// The fields read from local `l`, outermost first, when `e` is such a read.
fn path_from(e: &Expr, l: Local) -> Option<Vec<u32>> {
    match e {
        Expr::Local(x) if *x == l => Some(Vec::new()),
        Expr::Field(r, i) => path_from(r, l).map(|mut path| {
            path.push(*i);
            path
        }),
        _ => None,
    }
}

/// Whether pattern `p` always matches and only names parts of records.
fn names_parts(p: &Pat) -> bool {
    match p {
        Pat::Bind(_) | Pat::Wild => true,
        Pat::Record(ps) => ps.iter().all(names_parts),
        _ => false,
    }
}

/// `body` with the names of `p` bound to the parts of `whole`.
fn bind_parts(p: &Pat, whole: Expr, body: Expr) -> Expr {
    match p {
        Pat::Bind(l) => Expr::Let(*l, Box::new(whole), Box::new(body)),
        Pat::Record(ps) => ps.iter().enumerate().rev().fold(body, |body, (i, p)| {
            bind_parts(p, Expr::Field(Box::new(whole.clone()), i as u32), body)
        }),
        _ => body,
    }
}

/// Whether `e` tests a part of local `l` in a way that needs the record.
fn tests_record(shapes: &Shapes, e: &Expr, l: Local, ty: &MT) -> bool {
    crate::opt::nested::any(e, &|e| {
        let Expr::Match(s, arms) = e else {
            return false;
        };
        let Some(path) = path_from(s, l) else {
            return false;
        };
        let part = path.iter().try_fold(ty, |ty, i| {
            record_fields(shapes, ty)?.get(*i as usize).map(|(_, t)| t)
        });
        part.is_some_and(|t| record_fields(shapes, t).is_some())
            && !matches!(arms.as_slice(), [(p, _)] if names_parts(p))
    })
}

/// `e` with the parts of local `l`, of type `ty`, read from its `numbers`.
fn read_numbers(shapes: &Shapes, e: Expr, l: Local, ty: &MT, numbers: &[Expr]) -> Expr {
    if let Some(path) = path_from(&e, l) {
        return part_of(shapes, ty, &path, numbers);
    }
    let e = match e {
        // A record written in place of `l` would have no type to match on.
        Expr::Match(s, mut arms)
            if path_from(&s, l).is_some()
                && matches!(arms.as_slice(), [(p @ Pat::Record(_), _)] if names_parts(p)) =>
        {
            let (p, body) = arms.remove(0);
            bind_parts(&p, *s, body)
        }
        e => e,
    };
    crate::opt::nested::map(e, &mut |x| read_numbers(shapes, x, l, ty, numbers))
}

/// Replace locals that hold a record of numbers built in `e` by one local for
/// each number. Every number is still computed once, in the same order.
fn separate_numbers(shapes: &Shapes, locals: &mut Vec<MT>, e: Expr) -> Expr {
    if let Expr::Let(l, v, b) = e {
        let ty = locals[l as usize].clone();
        if !builds_record(&v)
            || !numeric_state(shapes, &ty)
            || crate::resource::anchored(&b, l)
            || tests_record(shapes, &b, l, &ty)
        {
            let v = separate_numbers(shapes, locals, *v);
            return Expr::Let(
                l,
                Box::new(v),
                Box::new(separate_numbers(shapes, locals, *b)),
            );
        }
        let mut binds = Vec::new();
        let mut numbers = Vec::new();
        take_numbers(shapes, locals, &ty, *v, &mut binds, &mut numbers);
        let body = read_numbers(shapes, *b, l, &ty, &numbers);
        let separated = binds.into_iter().rev().fold(body, |body, (l, v)| {
            Expr::Let(l, Box::new(v), Box::new(body))
        });
        return separate_numbers(shapes, locals, separated);
    }
    crate::opt::nested::map(e, &mut |x| separate_numbers(shapes, locals, x))
}

/// A stage of a fused pipeline, outermost first as written in the IR.
enum Stage {
    Map(Expr),
    Filter(Expr),
}

/// Where the elements come from.
enum Producer {
    /// `range a b` at integer type `t`.
    Range(Expr, Expr, MT),
    /// Checked array count; its numeric generator is the innermost map stage.
    Generated(Expr),
    List(Expr),
    Array(Expr),
    /// `array.zip-with f ys xs`: both arrays are read at one position, so
    /// the zipped array itself is never built.
    Zip {
        callback: Expr,
        left: (Expr, MT),
        right: (Expr, MT),
    },
    /// A list made from a collection, whose elements are read in place.
    Read(Reading),
}

/// A function value `f` applied to `n` more arguments: a known function,
/// or one partially applied to locals and constants. Returns the function
/// and its captured arguments.
fn fn_value(funcs: &[Func], e: &Expr, n: usize) -> Option<(FuncId, Vec<Expr>)> {
    let (id, caps) = match e {
        Expr::Func(id) => (*id, Vec::new()),
        Expr::Apply(f, caps) => match &**f {
            Expr::Func(id) => (*id, caps.clone()),
            _ => return None,
        },
        _ => return None,
    };
    if !caps
        .iter()
        .all(|c| matches!(c, Expr::Local(_) | Expr::Const(_)))
    {
        return None;
    }
    let function = funcs.get(id)?;
    (function.arity as usize == caps.len() + n && function.arity > 0).then_some((id, caps))
}

fn prim_sym(funcs: &[Func], id: FuncId) -> Option<&str> {
    match &funcs.get(id)?.body {
        Body::Prim(s) => Some(s),
        _ => None,
    }
}

struct Fuser<'p> {
    funcs: &'p [Func],
    shapes: &'p mut Shapes,
    std_names: &'p std::collections::BTreeMap<FuncId, String>,
    beh: Behaviors<'p>,
    /// Functions made by this pass (step functions and primitives).
    made: Vec<Func>,
    /// The types of the caller's locals.
    locals: Vec<MT>,
}

impl Fuser<'_> {
    fn new_func(&mut self, f: Func) -> FuncId {
        self.made.push(f);
        self.funcs.len() + self.made.len() - 1
    }

    fn prim(&mut self, sym: &str, ty: MT, arity: u32) -> FuncId {
        let base = self.funcs.len();
        if let Some(i) = self
            .made
            .iter()
            .position(|f| matches!(&f.body, Body::Prim(s) if s == sym) && f.ty == ty)
        {
            return base + i;
        }
        self.new_func(Func {
            name: sym.to_string(),
            arity,
            locals: ty.params(arity as usize).0.into_iter().cloned().collect(),
            ty,
            body: Body::Prim(sym.to_string()),
        })
    }

    fn fresh(&mut self, ty: MT) -> Local {
        self.locals.push(ty);
        self.locals.len() as Local - 1
    }

    /// The type of `e` in a function with locals `locals`, functions made
    /// by this pass included.
    fn ty_in(&self, locals: &[MT], e: &Expr) -> Option<MT> {
        let base = self.funcs.len();
        let func = |id: FuncId| match id.checked_sub(base) {
            Some(i) => &self.made[i].ty,
            None => &self.funcs[id].ty,
        };
        type_of(&func, self.shapes, locals, e)
    }

    fn expr(&mut self, e: Expr) -> Expr {
        // Reconnect a named producer before recursively fusing its consumer.
        // Otherwise map/fold becomes a loop over the still-materialized local
        // and the original producer is no longer visible to that proof.
        if let Expr::Let(local, value, body) = &e {
            if matches!(&**value, Expr::Call(id, args)
            if matches!(
                (prim_sym(self.funcs, *id), args.len()),
                (Some("array.generate" | "range"), 2) | (Some("array.zip-with"), 3)
            ) || args.len() == 1
                && prim_sym(self.funcs, *id).and_then(Reads::of).is_some())
                && crate::opt::uses(body, *local) == 1
            {
                let mut joined = (**body).clone();
                let first = first_evaluated(&mut joined);
                if let Expr::Match(list, _) = first {
                    if matches!(&**list, Expr::Local(l) if l == local) {
                        **list = (**value).clone();
                        return self.expr(joined);
                    }
                }
                if self.join_collection_input(first, *local, value) {
                    return self.expr(joined);
                }
            }
        }
        let e = match e {
            Expr::ResourceRegion {
                parameters,
                bindings,
                body,
            } => Expr::ResourceRegion {
                parameters,
                bindings,
                body: Box::new(self.expr(*body)),
            },
            Expr::Call(id, args) => {
                Expr::Call(id, args.into_iter().map(|a| self.expr(a)).collect())
            }
            Expr::Apply(f, args) => Expr::Apply(
                Box::new(self.expr(*f)),
                args.into_iter().map(|a| self.expr(a)).collect(),
            ),
            Expr::Construct(t, a) => {
                Expr::Construct(t, a.into_iter().map(|x| self.expr(x)).collect())
            }
            Expr::Record(a) => Expr::Record(a.into_iter().map(|x| self.expr(x)).collect()),
            Expr::Field(r, i) => Expr::Field(Box::new(self.expr(*r)), i),
            Expr::SetFields(r, s) => Expr::SetFields(
                Box::new(self.expr(*r)),
                s.into_iter().map(|(i, x)| (i, self.expr(x))).collect(),
            ),
            Expr::Let(l, v, b) => Expr::Let(l, Box::new(self.expr(*v)), Box::new(self.expr(*b))),
            Expr::Match(s, arms) => Expr::Match(
                Box::new(self.expr(*s)),
                arms.into_iter().map(|(p, b)| (p, self.expr(b))).collect(),
            ),
            e => e,
        };
        if let Some(direct) = self.splat_dot(&e) {
            return direct;
        }
        if let Expr::Call(id, args) = &e {
            if let Some(direct) = self.state_range(*id, args) {
                return direct;
            }
        }
        match &e {
            Expr::Match(value, arms) => self
                .first_and_rest(value, arms)
                .or_else(|| self.tested_search(value, arms))
                .unwrap_or(e),
            Expr::Let(l, v, b)
                if matches!(&**b, Expr::Match(s, _) if matches!(&**s, Expr::Local(x) if x == l))
                    && crate::opt::uses(b, *l) == 1
                    && matches!(last_value(v), Expr::Call(id, _) if *id >= self.funcs.len()) =>
            {
                let Expr::Match(_, arms) = &**b else {
                    unreachable!()
                };
                self.tested_search(v, arms).unwrap_or(e)
            }
            Expr::Call(id, args) if self.consumer(*id, args).is_some() => {
                self.consume(*id, args).unwrap_or(e)
            }
            // `Let(l, xs, fold g z l)`: the list is consumed right away, and
            // evaluating the consumer's other arguments first changes
            // nothing when they can do nothing
            // The call may also be the first thing the body evaluates, as
            // in `Let(l, xs, Let(m, find p l, ...))`.
            Expr::Let(l, v, b) if crate::opt::uses(b, *l) == 1 => {
                let (l, v) = (*l, (**v).clone());
                let Expr::Let(_, _, b) = e else {
                    unreachable!()
                };
                let mut b = *b;
                let first = first_evaluated(&mut b);
                let fused = match first {
                    Expr::Call(id, args)
                        if (self.consumer(*id, args).is_some()
                            || prim_sym(self.funcs, *id) == Some("run-state"))
                            && matches!(args.last(), Some(Expr::Local(x)) if *x == l)
                            && args[..args.len() - 1]
                                .iter()
                                .all(|a| self.beh.expr(a) == none()) =>
                    {
                        let mut args = args.clone();
                        *args.last_mut().unwrap() = v.clone();
                        if prim_sym(self.funcs, *id) == Some("run-state") {
                            self.state_range(*id, &args)
                        } else {
                            self.consume(*id, &args)
                        }
                    }
                    _ => None,
                };
                match fused {
                    Some(f) => {
                        *first_evaluated(&mut b) = f;
                        b
                    }
                    None => Expr::Let(l, Box::new(v), Box::new(b)),
                }
            }
            _ => e,
        }
    }

    /// Move the sole producer use through an immediate collection chain. Every
    /// preceding argument must be total; arbitrary calls and resource frames
    /// stop the search. Fusion still proves callback/trap order independently.
    fn join_collection_input(&mut self, e: &mut Expr, local: Local, value: &Expr) -> bool {
        let Expr::Call(id, args) = e else {
            return false;
        };
        if !matches!(
            prim_sym(self.funcs, *id),
            Some(
                "array.map"
                    | "array.fold"
                    | "array.length"
                    | "map"
                    | "filter"
                    | "fold"
                    | "length"
                    | "find"
                    | "index-of"
            )
        ) || args.is_empty()
            || args[..args.len() - 1]
                .iter()
                .any(|arg| self.beh.expr(arg) != none())
        {
            return false;
        }
        let input = args.last_mut().unwrap();
        if matches!(input, Expr::Local(id) if *id == local) {
            *input = value.clone();
            true
        } else {
            self.join_collection_input(input, local, value)
        }
    }

    /// A known State consumer can receive range bounds instead of a list.
    /// Keep the handler itself: only its input and callback representation change.
    fn state_range(&mut self, handler: FuncId, args: &[Expr]) -> Option<Expr> {
        if prim_sym(self.funcs, handler) != Some("run-state")
            || args.len() != 3
            || std::env::var("FWP_STATE_RANGE_FUSION").as_deref() == Ok("0")
        {
            return None;
        }
        let integer = MT::con("std::I64");
        let plain =
            |ty: &MT| unboxed_numeric(ty) || *ty == MT::con("std::Bool") || *ty == MT::unit();
        let (handler_params, result) = self.funcs[handler].ty.params(3);
        if *handler_params[0] != integer {
            return None;
        }
        let result = result.clone();
        let Expr::Call(range, bounds) = &args[2] else {
            return None;
        };
        if prim_sym(self.funcs, *range) != Some("range")
            || bounds.len() != 2
            || *self.funcs[*range].ty.params(2).0[0] != integer
            || !bounds.iter().all(|bound| match bound {
                Expr::Local(_) | Expr::Const(Value::I64(_)) => true,
                Expr::Field(record, _) => matches!(&**record, Expr::Local(_)),
                _ => false,
            })
        {
            return None;
        }
        let (callback, mut captures) = fn_value(self.funcs, &args[1], 1)?;
        let funcs = self.funcs;
        let function = &funcs[callback];
        let list = captures.len() as Local;
        let (parameters, output) = function.ty.params(function.arity as usize);
        if *output != MT::unit() || !parameters[..captures.len()].iter().all(|ty| plain(ty)) {
            return None;
        }
        let Body::Expr(body) = &function.body else {
            return None;
        };
        if crate::opt::uses(body, list) != 1 {
            return None;
        }
        let mut tail = body;
        while let Expr::Let(local, value, rest) = tail {
            if !plain(&function.locals[*local as usize])
                || !matches!(&**value, Expr::Local(_) | Expr::Const(_))
            {
                return None;
            }
            tail = rest;
        }
        let Expr::Call(fold, inputs) = tail else {
            return None;
        };
        if prim_sym(self.funcs, *fold) != Some("fold")
            || inputs.len() != 3
            || !matches!(&inputs[2], Expr::Local(local) if *local == list)
        {
            return None;
        }
        let (fold_params, fold_result) = self.funcs[*fold].ty.params(3);
        if *fold_params[1] != MT::unit() || *fold_result != MT::unit() {
            return None;
        }
        let fold_params = fold_params.into_iter().cloned().collect();
        let (step, step_captures) = fn_value(self.funcs, &inputs[0], 2)?;
        if !self.funcs[step]
            .ty
            .params(step_captures.len())
            .0
            .iter()
            .all(|ty| plain(ty))
        {
            return None;
        }

        // Literal lower bounds need no closure field. A local bound becomes
        // one plain capture; the upper bound replaces the old list argument.
        let capture_lower = !matches!(&bounds[0], Expr::Const(Value::I64(_)));
        let extra = Local::from(capture_lower);
        let lower = if capture_lower {
            Expr::Local(list)
        } else {
            bounds[0].clone()
        };
        let producer = Expr::Call(*range, vec![lower, Expr::Local(list + extra)]);
        let substitutions = (0..function.nlocals())
            .map(|local| {
                Some(if local == list {
                    producer.clone()
                } else {
                    Expr::Local(local + if local > list { extra } else { 0 })
                })
            })
            .collect::<Vec<_>>();
        let mut rewritten = crate::opt::substitute(body, &substitutions);
        let mut locals = function.locals.clone();
        locals[list as usize] = integer.clone();
        if capture_lower {
            locals.insert(list as usize + 1, integer.clone());
        }
        let mut tail = &mut rewritten;
        while let Expr::Let(_, _, rest) = tail {
            tail = rest;
        }
        let Expr::Call(_, inputs) = tail else {
            unreachable!("substitution preserves the checked fold body");
        };
        let saved = std::mem::replace(&mut self.locals, locals);
        let fused = self.fuse_chain("fold", inputs, fold_params, MT::unit(), true);
        let locals = std::mem::replace(&mut self.locals, saved);
        *tail = fused?;
        let callback_type = locals[..function.arity as usize + extra as usize]
            .iter()
            .rev()
            .fold(MT::unit(), |result, argument| {
                MT::Fun(Box::new(argument.clone()), Box::new(result))
            });
        let specialized = self.new_func(Func {
            name: "range-state-consumer".into(),
            arity: function.arity + extra,
            locals,
            ty: callback_type,
            body: Body::Expr(rewritten),
        });
        if capture_lower {
            captures.push(bounds[0].clone());
        }
        let callback = if captures.is_empty() {
            Expr::Func(specialized)
        } else {
            Expr::Apply(Box::new(Expr::Func(specialized)), captures)
        };
        let callback_type = MT::Fun(Box::new(integer.clone()), Box::new(MT::unit()));
        let handler_type = MT::Fun(
            Box::new(integer.clone()),
            Box::new(fun2(&callback_type, &integer, &result)),
        );
        let handler = self.prim("run-state", handler_type, 3);
        Some(Expr::Call(
            handler,
            vec![args[0].clone(), callback, bounds[1].clone()],
        ))
    }

    /// Two consecutive splats whose only uses are the first dot call can stay
    /// as scalar values. Do not move evaluation across any intervening work.
    fn splat_dot(&mut self, expression: &Expr) -> Option<Expr> {
        let Expr::Let(left, left_value, rest) = expression else {
            return None;
        };
        let Expr::Let(right, right_value, body) = &**rest else {
            return None;
        };
        if crate::opt::uses(rest, *left) != 1 || crate::opt::uses(body, *right) != 1 {
            return None;
        }
        let splat = |expression: &Expr| {
            if let Expr::Const(Value::Record(fields)) = expression {
                if let [Value::Array(lanes)] = fields.as_ref() {
                    let scalar = match lanes.first() {
                        Some(Value::F64(value)) => *value,
                        None => 0.0,
                        _ => return None,
                    };
                    if lanes.iter().all(|lane| {
                        matches!(lane, Value::F64(value) if value.to_bits() == scalar.to_bits())
                    }) {
                        return Some((lanes.len() as u64, Expr::Const(Value::F64(scalar))));
                    }
                }
            }
            let Expr::Call(id, args) = expression else {
                return None;
            };
            if prim_sym(self.funcs, *id) != Some("simd.splat") || args.len() != 1 {
                return None;
            }
            let count = f64_lanes(self.funcs[*id].ty.params(1).1)?;
            (count <= (u32::MAX as u64 - 8) / 8).then(|| (count, args[0].clone()))
        };
        let (count, left_scalar) = splat(left_value)?;
        let (other_count, right_scalar) = splat(right_value)?;
        if count != other_count {
            return None;
        }
        let mut body = (**body).clone();
        let Expr::Call(id, args) = first_evaluated(&mut body) else {
            return None;
        };
        let function = self
            .funcs
            .get(*id)
            .or_else(|| self.made.get(id.checked_sub(self.funcs.len())?))?;
        if !matches!(&function.body, Body::Prim(symbol) if symbol == "simd._dot-f64")
            || args.len() != 2
        {
            return None;
        }
        let first = match &args[0] {
            Expr::Local(l) => *l,
            _ => return None,
        };
        let second = match &args[1] {
            Expr::Local(l) => *l,
            _ => return None,
        };
        if !((first == *left && second == *right) || (first == *right && second == *left)) {
            return None;
        }
        let number = MT::con("std::F64");
        let scalar_left = self.fresh(number.clone());
        let scalar_right = self.fresh(number.clone());
        let ty = MT::Fun(
            Box::new(MT::con("std::U64")),
            Box::new(fun2(&number, &number, &number)),
        );
        let direct = self.prim("simd._splat-dot-f64", ty, 3);
        let local = |original| {
            Expr::Local(if original == *left {
                scalar_left
            } else {
                scalar_right
            })
        };
        *first_evaluated(&mut body) = Expr::Call(
            direct,
            vec![Expr::Const(Value::U64(count)), local(first), local(second)],
        );
        Some(Expr::Let(
            scalar_left,
            Box::new(left_scalar),
            Box::new(Expr::Let(
                scalar_right,
                Box::new(right_scalar),
                Box::new(body),
            )),
        ))
    }

    fn std_name(&self, id: FuncId) -> Option<&str> {
        self.std_names.get(&id).map(String::as_str)
    }

    /// Direct iterator consumers over `iter.map`, `iter.filter` and `iter.take`
    /// stages of any iterator, as one loop that consumes the source one
    /// element at a time, without the stages' `Yield` cells and thunks.
    /// Iterators are lazy, so each element already goes through every
    /// stage in turn: the loop keeps that order exactly, effects and traps
    /// included, and forces the source's tail only when another element
    /// is wanted (so `iter.take n` forces nothing after the n-th).
    fn iter_consume(&mut self, consumer: FuncId, args: &[Expr]) -> Option<Expr> {
        let kind = match (self.std_name(consumer)?, args.len()) {
            ("std::iter.to-list", 1) => "list",
            ("std::iter.fold", 3) => "fold",
            ("std::iter.each", 2) => "each",
            ("std::iter.find", 2) => "find",
            _ => return None,
        };
        if kind != "list"
            && (std::env::var("FWP_ITER_CONSUMERS").is_ok_and(|v| v == "0")
                || !closure(self.funcs, &args[0]))
        {
            return None;
        }
        let it = args.last()?;
        // a stage's function: a closure built from known functions, which
        // the step applies to each element (and the optimizer then turns
        // into direct calls)
        enum St {
            Map(Expr),
            Filter(Expr),
            Take(usize),
        }
        let funcs = self.funcs;
        // outermost first, as written in the IR
        // with the element type after each stage
        let mut raw: Vec<(&str, &Expr, MT)> = Vec::new();
        let mut cur = it;
        while let Expr::Call(id, a) = cur {
            let kind = match (self.std_name(*id), a.len()) {
                (Some("std::iter.map"), 2) => "map",
                (Some("std::iter.filter"), 2) => "filter",
                (Some("std::iter.take"), 2) => "take",
                _ => break,
            };
            raw.push((kind, &a[0], elem(funcs[*id].ty.params(2).1)?));
            cur = &a[1];
        }
        if raw.is_empty() && kind == "list" {
            return None;
        }
        let iterator_ty = self.ty_in(&self.locals, cur)?;
        let src_elem = elem(&iterator_ty)?;
        let result_ty = funcs[consumer].ty.params(args.len()).1.clone();
        let i64 = MT::con("std::I64");
        // Both count-from and iterate compute the next element while building
        // the current Yield, even when the first take is already exhausted.
        enum Source {
            Successors { initial: Expr, advance: Expr },
            List(Expr),
            Array(Expr),
        }
        let producer = if std::env::var("FWP_ITER_PRODUCERS").is_ok_and(|v| v == "0") {
            None
        } else if let Expr::Call(id, arguments) = cur {
            match (self.std_name(*id), arguments.as_slice()) {
                (Some("std::iter.count-from"), [initial]) if src_elem == i64 => {
                    let add = self.prim("prim.add", fun2(&i64, &i64, &i64), 2);
                    Some(Source::Successors {
                        initial: initial.clone(),
                        advance: Expr::Apply(
                            Box::new(Expr::Func(add)),
                            vec![Expr::Const(Value::I64(1))],
                        ),
                    })
                }
                (Some("std::iter.iterate"), [advance, initial]) if closure(funcs, advance) => {
                    Some(Source::Successors {
                        initial: initial.clone(),
                        advance: advance.clone(),
                    })
                }
                (Some("std::iter.from-list"), [list]) => {
                    if let Expr::Call(convert, input) = list {
                        if prim_sym(funcs, *convert) == Some("array.to-list") && input.len() == 1 {
                            Some(Source::Array(input[0].clone()))
                        } else {
                            Some(Source::List(list.clone()))
                        }
                    } else {
                        Some(Source::List(list.clone()))
                    }
                }
                _ => None,
            }
        } else {
            None
        };
        let src_ty = match &producer {
            Some(Source::Successors { .. }) => MT::Record(vec![
                ("0".into(), src_elem.clone()),
                ("1".into(), src_elem.clone()),
            ]),
            Some(Source::List(source)) => self.ty_in(&self.locals, source)?,
            Some(Source::Array(_)) => MT::Con("std::Array".into(), vec![src_elem.clone()]),
            _ => iterator_ty.clone(),
        };
        // An immutable array has no observable work when converted to a list
        // except allocating that list. Keep its owner and read in index order;
        // an option match preserves the existing checked access operation.
        let array_access = if let Some(Source::Array(_)) = &producer {
            // The iterator's element type also describes its original array,
            // including a constant array with no expression-level type tag.
            let array = MT::Con("std::Array".into(), vec![src_elem.clone()]);
            let option = MT::Con("std::Option".into(), vec![src_elem.clone()]);
            self.shapes.entry(option.clone()).or_insert_with(|| {
                TypeShape::Adt(vec![
                    ("None".into(), vec![]),
                    ("Some".into(), vec![src_elem.clone()]),
                ])
            });
            Some((
                self.prim("array.get", fun2(&i64, &array, &option), 2),
                self.prim("prim.add", fun2(&i64, &i64, &i64), 2),
            ))
        } else {
            None
        };
        let lt = self.prim("lt", fun2(&i64, &i64, &MT::con("std::Bool")), 2);
        let subp = self.prim("prim.sub", fun2(&i64, &i64, &i64), 2);
        let rev = (kind == "list").then(|| {
            self.prim(
                "reverse",
                MT::Fun(Box::new(result_ty.clone()), Box::new(result_ty.clone())),
                1,
            )
        });
        // outer values in the unfused order: the stages' arguments
        // outermost first, then the source
        let mut binds: Vec<(Local, Expr)> = Vec::new();
        let initial = match kind {
            "fold" => {
                let local = self.fresh(result_ty.clone());
                binds.push((local, args[1].clone()));
                Expr::Local(local)
            }
            "each" => Expr::Const(Value::unit()),
            _ => Expr::Construct(0, vec![]),
        };
        let mut stages: Vec<St> = Vec::new();
        let mut takes: Vec<Expr> = Vec::new();
        for (kind, arg, _) in &raw {
            match *kind {
                "take" => {
                    let v = match arg {
                        Expr::Local(_) | Expr::Const(_) => (*arg).clone(),
                        _ => {
                            let l = self.fresh(i64.clone());
                            binds.push((l, (*arg).clone()));
                            Expr::Local(l)
                        }
                    };
                    takes.push(v);
                    stages.push(St::Take(takes.len() - 1));
                }
                k => {
                    if !closure(funcs, arg) {
                        return None;
                    }
                    stages.push(if k == "map" {
                        St::Map((*arg).clone())
                    } else {
                        St::Filter((*arg).clone())
                    });
                }
            }
        }
        stages.reverse(); // the source's side first
        let source = match &producer {
            Some(Source::Successors { initial, advance }) => {
                let current = self.fresh(src_elem.clone());
                binds.push((current, initial.clone()));
                Expr::Record(vec![
                    Expr::Local(current),
                    Expr::Apply(Box::new(advance.clone()), vec![Expr::Local(current)]),
                ])
            }
            Some(Source::List(list)) => list.clone(),
            Some(Source::Array(array)) => array.clone(),
            _ => cur.clone(),
        };
        let src = {
            let l = self.fresh(src_ty.clone());
            binds.push((l, source));
            Expr::Local(l)
        };
        // the state: the iterator, the list so far (reversed), the take
        // counters, then captured locals
        let nt = takes.len();
        // Keep an array and its index in separate state fields. Nesting the
        // pair would allocate two initial records before the flat native loop.
        let array_source = matches!(producer, Some(Source::Array(_)));
        let source_width = if array_source { 2 } else { 1 };
        let mut outer: Vec<Local> = Vec::new();
        let mut field = |e: &Expr| -> Expr {
            match e {
                Expr::Local(l) => {
                    let i = match outer.iter().position(|o| o == l) {
                        Some(i) => i,
                        None => {
                            outer.push(*l);
                            outer.len() - 1
                        }
                    };
                    Expr::Field(Box::new(Expr::Local(0)), (source_width + 1 + nt + i) as u32)
                }
                _ => e.clone(),
            }
        };
        let st = |i: usize| {
            let index = if i == 0 { 0 } else { i + source_width - 1 };
            Expr::Field(Box::new(Expr::Local(0)), index as u32)
        };
        let mut calls: Vec<Option<Expr>> = Vec::new();
        for s in &stages {
            calls.push(match s {
                St::Map(f) | St::Filter(f) => Some(map_locals(f, &mut field)),
                St::Take(_) => None,
            });
        }
        let callback = (kind != "list").then(|| map_locals(&args[0], &mut field));
        let advance = match &producer {
            Some(Source::Successors { advance, .. }) => Some(map_locals(advance, &mut field)),
            _ => None,
        };
        let nout = outer.len();
        let mut fields = vec![("0".to_string(), src_ty.clone())];
        if array_source {
            fields.push(("1".to_string(), i64.clone()));
        }
        fields.push((source_width.to_string(), result_ty.clone()));
        fields.extend((0..nt).map(|i| ((i + source_width + 1).to_string(), i64.clone())));
        fields.extend(outer.iter().enumerate().map(|(i, l)| {
            (
                (i + source_width + 1 + nt).to_string(),
                self.locals[*l as usize].clone(),
            )
        }));
        MT::sort_fields(&mut fields);
        let state_ty = MT::Record(fields);
        // step locals: the state, the source's head and tail, then the
        // stages' results
        let (h, t) = (1 as Local, 2 as Local);
        let mut nl: Vec<MT> = vec![
            state_ty.clone(),
            src_elem.clone(),
            match &producer {
                Some(Source::Successors { .. }) => src_elem,
                Some(Source::List(_)) => src_ty.clone(),
                Some(Source::Array(_)) => i64.clone(),
                _ => MT::Fun(Box::new(MT::unit()), Box::new(iterator_ty.clone())),
            },
        ];
        let unit = Expr::Const(Value::unit());
        let less_than_one = |c: Expr| Expr::Call(lt, vec![Expr::Const(Value::I64(1)), c]);
        // go on to the next element, or stop when a take is exhausted
        let go_on = |acc: Expr, counters: &[Expr], reached: &[usize]| {
            let tail = match &producer {
                Some(Source::Successors { .. }) => Expr::Record(vec![
                    Expr::Local(t),
                    Expr::Apply(
                        Box::new(advance.clone().expect("successor function")),
                        vec![Expr::Local(t)],
                    ),
                ]),
                Some(Source::List(_)) => Expr::Local(t),
                Some(Source::Array(_)) => Expr::Record(vec![st(0), Expr::Local(t)]),
                _ => Expr::Apply(Box::new(Expr::Local(t)), vec![unit.clone()]),
            };
            let mut fs = if array_source {
                let Expr::Record(fields) = tail else {
                    unreachable!("array iterator tail contains its array and index");
                };
                fields
            } else {
                vec![tail]
            };
            fs.push(acc.clone());
            fs.extend(counters.iter().cloned());
            fs.extend((0..nout).map(|i| st(2 + nt + i)));
            let mut e = Expr::Construct(0, vec![Expr::Record(fs)]);
            for &k in reached.iter().rev() {
                e = Expr::Match(
                    Box::new(less_than_one(counters[k].clone())),
                    vec![
                        (
                            Pat::Construct(1, vec![]),
                            Expr::Construct(1, vec![acc.clone()]),
                        ),
                        (Pat::Wild, e),
                    ],
                );
            }
            e
        };
        // the element through the stages, innermost (source side) first;
        // built from the end, so collect the steps first
        enum Do {
            Let(Local, Expr),
            Guard(Expr, Vec<Expr>, Vec<usize>),
            Take(Expr),
        }
        let mut steps: Vec<Do> = Vec::new();
        let mut reached = Vec::new();
        let mut x = Expr::Local(h);
        let mut counters: Vec<Expr> = (0..nt).map(|k| st(2 + k)).collect();
        let elems = raw.iter().rev().map(|(_, _, t)| t.clone());
        for ((s, c), e) in stages.iter().zip(&calls).zip(elems) {
            match (s, c) {
                (St::Map(_), Some(f)) => {
                    let l = nl.len() as Local;
                    nl.push(e);
                    steps.push(Do::Let(
                        l,
                        Expr::Apply(Box::new(f.clone()), vec![x.clone()]),
                    ));
                    x = Expr::Local(l);
                }
                (St::Filter(_), Some(f)) => {
                    let cond = Expr::Apply(Box::new(f.clone()), vec![x.clone()]);
                    steps.push(Do::Guard(cond, counters.clone(), reached.clone()));
                }
                (St::Take(k), _) => {
                    steps.push(Do::Take(less_than_one(counters[*k].clone())));
                    reached.push(*k);
                    let l = nl.len() as Local;
                    nl.push(i64.clone());
                    steps.push(Do::Let(
                        l,
                        Expr::Call(subp, vec![Expr::Const(Value::I64(1)), counters[*k].clone()]),
                    ));
                    counters[*k] = Expr::Local(l);
                }
                _ => return None,
            }
        }
        let mut body = match kind {
            "list" => go_on(Expr::Construct(1, vec![x, st(1)]), &counters, &reached),
            "find" => Expr::Match(
                Box::new(Expr::Apply(Box::new(callback?), vec![x.clone()])),
                vec![
                    (
                        Pat::Construct(1, vec![]),
                        Expr::Construct(1, vec![Expr::Construct(1, vec![x])]),
                    ),
                    (Pat::Wild, go_on(st(1), &counters, &reached)),
                ],
            ),
            "fold" | "each" => {
                // Finish the callback before forcing the tail. In particular,
                // failure must not evaluate a poisonous next element.
                let local = nl.len() as Local;
                nl.push(result_ty.clone());
                let inputs = if kind == "fold" {
                    vec![st(1), x]
                } else {
                    vec![x]
                };
                Expr::Let(
                    local,
                    Box::new(Expr::Apply(Box::new(callback?), inputs)),
                    Box::new(go_on(Expr::Local(local), &counters, &reached)),
                )
            }
            _ => unreachable!(),
        };
        for d in steps.into_iter().rev() {
            body = match d {
                Do::Let(l, v) => Expr::Let(l, Box::new(v), Box::new(body)),
                Do::Take(exhausted) => Expr::Match(
                    Box::new(exhausted),
                    vec![
                        (Pat::Construct(1, vec![]), Expr::Construct(1, vec![st(1)])),
                        (Pat::Wild, body),
                    ],
                ),
                Do::Guard(cond, cs, reached) => Expr::Match(
                    Box::new(cond),
                    vec![
                        (Pat::Construct(1, vec![]), body),
                        (Pat::Wild, go_on(st(1), &cs, &reached)),
                    ],
                ),
            };
        }
        let stop = Expr::Construct(1, vec![st(1)]);
        let body = if matches!(producer, Some(Source::Successors { .. })) {
            // Read the pair as fields: matching a whole nested record would
            // reconstruct a box in the flattened loop worker on every step.
            Expr::Let(
                h,
                Box::new(Expr::Field(Box::new(st(0)), 0)),
                Box::new(Expr::Let(
                    t,
                    Box::new(Expr::Field(Box::new(st(0)), 1)),
                    Box::new(body),
                )),
            )
        } else if let Some((get, next)) = array_access {
            // Project the typed state directly. Reconstructing an array/index
            // record here loses its field types before ownership lowering.
            let index = Expr::Field(Box::new(Expr::Local(0)), 1);
            Expr::Match(
                Box::new(Expr::Call(get, vec![index.clone(), st(0)])),
                vec![
                    (
                        Pat::Construct(1, vec![Pat::Bind(h)]),
                        Expr::Let(
                            t,
                            Box::new(Expr::Call(next, vec![Expr::Const(Value::I64(1)), index])),
                            Box::new(body),
                        ),
                    ),
                    (Pat::Wild, stop.clone()),
                ],
            )
        } else {
            Expr::Match(
                Box::new(st(0)),
                vec![
                    (Pat::Construct(1, vec![Pat::Bind(h), Pat::Bind(t)]), body),
                    (Pat::Wild, stop.clone()),
                ],
            )
        };
        let step_result = MT::Con(
            "std::Step".into(),
            vec![state_ty.clone(), result_ty.clone()],
        );
        // Ownership lowering needs the fields of compiler-generated variants
        // just as it needs the fields registered during monomorphization.
        self.shapes.entry(step_result.clone()).or_insert_with(|| {
            TypeShape::Adt(vec![
                ("Again".into(), vec![state_ty.clone()]),
                ("Stop".into(), vec![result_ty.clone()]),
            ])
        });
        let step_ty = MT::Fun(Box::new(state_ty.clone()), Box::new(step_result));
        let all: Vec<Func> = self.funcs.iter().chain(&self.made).cloned().collect();
        let (body, locals) = crate::opt::simplify(&all, self.shapes, body, nl, None);
        let step = self.new_func(Func {
            name: "fused-iter".into(),
            arity: 1,
            locals,
            ty: step_ty.clone(),
            body: Body::Expr(body),
        });
        let loop_id = self.prim(
            "loop",
            MT::Fun(
                Box::new(step_ty),
                Box::new(MT::Fun(Box::new(state_ty), Box::new(result_ty))),
            ),
            2,
        );
        let mut init = vec![src];
        if array_source {
            init.push(Expr::Const(Value::I64(0)));
        }
        init.push(initial);
        init.extend(takes);
        init.extend(outer.into_iter().map(Expr::Local));
        let mut out = Expr::Call(loop_id, vec![Expr::Func(step), Expr::Record(init)]);
        if let Some(rev) = rev {
            out = Expr::Call(rev, vec![out]);
        }
        for (l, v) in binds.into_iter().rev() {
            out = Expr::Let(l, Box::new(v), Box::new(out));
        }
        Some(out)
    }

    /// The primitive a fused pipeline can end in, if `id` is one.
    fn consumer(&self, id: FuncId, args: &[Expr]) -> Option<&'static str> {
        match (prim_sym(self.funcs, id)?, args.len()) {
            ("show" | "json.write", 1)
                if std::env::var("FWP_ARRAY_FUSION").map_or(true, |v| v != "0") =>
            {
                Some("array-list-text")
            }
            ("array.from-list", 1)
                if std::env::var("FWP_ARRAY_FUSION").map_or(true, |v| v != "0") =>
            {
                Some("array-map-list")
            }
            ("map.from-list" | "set.from-list", 1)
                if std::env::var("FWP_MAP_BUILD").map_or(true, |v| v != "0") =>
            {
                Some("collection-map-list")
            }
            ("simd.sum", 1)
                if self.funcs[id]
                    .ty
                    .params(1)
                    .0
                    .first()
                    .and_then(|t| f64_lanes(t))
                    .is_some() =>
            {
                Some("lane-dot")
            }
            ("fold", 3) => Some("fold"),
            ("array.fold", 3) if std::env::var("FWP_ARRAY_FUSION").map_or(true, |v| v != "0") => {
                Some("array-fold")
            }
            ("array.length", 1) if std::env::var("FWP_ARRAY_FUSION").map_or(true, |v| v != "0") => {
                Some("array-length")
            }
            ("length", 1) => Some("length"),
            ("find", 2) => Some("find"),
            ("index-of", 2) => Some("index-of"),
            ("last", 1) => Some("last"),
            _ => None,
        }
    }

    /// `consumer (stages (producer))` as a loop, when that is safe: a
    /// `fold g z`, `length`, or `find p` (which stops at the first match,
    /// so the stages before it may not trap at all).
    fn consume(&mut self, cons_id: FuncId, args: &[Expr]) -> Option<Expr> {
        let kind = self.consumer(cons_id, args)?;
        // Specializing a known callback can bind its eager captures before
        // building the producer. Keep those computations outside the loop and
        // in order. Only cross consumer arguments with no effects or traps.
        if let Some(Expr::Let(local, value, body)) = args.last() {
            if args[..args.len() - 1]
                .iter()
                .all(|arg| self.beh.expr(arg) == none())
            {
                let mut inner = args.to_vec();
                *inner.last_mut().unwrap() = (**body).clone();
                let consumed = self.consume(cons_id, &inner)?;
                return Some(Expr::Let(*local, value.clone(), Box::new(consumed)));
            }
            return None;
        }
        if kind == "last" {
            let Expr::Call(producer, inputs) = &args[0] else {
                return None;
            };
            let producer = self.funcs.get(*producer)?;
            if !matches!(&producer.body, Body::Prim(symbol) if symbol == "iterate")
                || producer.arity != 3
                || inputs.len() != 3
                || self.funcs[cons_id].arity != 1
            {
                return None;
            }
            let (parameters, produced) = producer.ty.params(3);
            if parameters.len() != 3 || !numeric_iteration_state(parameters[2]) {
                return None;
            }
            let state = parameters[2].clone();
            let count = MT::con("std::I64");
            let callback = MT::Fun(Box::new(state.clone()), Box::new(state.clone()));
            let list = MT::Con("std::List".into(), vec![state.clone()]);
            let result = MT::Con("std::Option".into(), vec![state.clone()]);
            if parameters != [&count, &callback, &state]
                || produced != &list
                || self.funcs[cons_id].ty != MT::Fun(Box::new(list), Box::new(result.clone()))
            {
                return None;
            }
            let ty = MT::Fun(Box::new(count), Box::new(fun2(&callback, &state, &result)));
            let direct = self.prim("list._iterate-last", ty, 3);
            // Keep every argument and its evaluation point. Only the unused
            // history and reverse copy disappear; callback work stays ordered.
            return Some(Expr::Call(direct, inputs.clone()));
        }
        if kind == "array-list-text" {
            let Expr::Call(producer, inputs) = &args[0] else {
                return None;
            };
            if prim_sym(self.funcs, *producer) != Some("array.to-list") || inputs.len() != 1 {
                return None;
            }
            let parameter = self.funcs[*producer].ty.params(1).0[0];
            let MT::Con(name, elements) = parameter else {
                return None;
            };
            if name != "std::Array" || elements.len() != 1 || !unboxed_numeric(&elements[0]) {
                return None;
            }
            // Array evaluation still finishes before formatting. Inline numeric
            // elements have no resource finalizers or temporary boxed owners.
            // The array remains borrowed until the complete string is built.
            let symbol = if prim_sym(self.funcs, cons_id) == Some("show") {
                "array._show-list"
            } else {
                "json.write"
            };
            let result = self.funcs[cons_id].ty.params(1).1.clone();
            let ty = MT::Fun(Box::new(parameter.clone()), Box::new(result));
            let direct = self.prim(symbol, ty, 1);
            return Some(Expr::Call(direct, inputs.clone()));
        }
        if kind == "lane-dot" {
            let Expr::Call(multiply, inputs) = &args[0] else {
                return None;
            };
            if prim_sym(self.funcs, *multiply) != Some("simd.mul") || inputs.len() != 2 {
                return None;
            }
            let (parameters, vector) = self.funcs[*multiply].ty.params(2);
            f64_lanes(vector)?;
            let ty = fun2(parameters[0], parameters[1], &MT::con("std::F64"));
            let direct = self.prim("simd._dot-f64", ty, 2);
            // The multiply's two arguments retain their original order. Only
            // its sole, immediately consumed result array/wrapper disappears.
            return Some(Expr::Call(direct, inputs.clone()));
        }
        if kind == "collection-map-list" {
            let result = self.funcs[cons_id].ty.params(1).1.clone();
            let MT::Con(name, fields) = &result else {
                return None;
            };
            let primitive = match (name.as_str(), fields.len()) {
                ("std::Map", 2) => "map._map-list",
                ("std::Set", 1) => "set._map-list",
                _ => return None,
            };
            if !fields.iter().all(unboxed_numeric) {
                return None;
            }
            // Integer ranges are already sorted and distinct. Preserve bound
            // evaluation, but construct their sole set consumer directly.
            if name == "std::Set" {
                if let Expr::Call(range, bounds) = &args[0] {
                    if prim_sym(self.funcs, *range) == Some("range") && bounds.len() == 2 {
                        let parameters = self.funcs[*range].ty.params(2).0;
                        let ty = fun2(parameters[0], parameters[1], &result);
                        let direct = self.prim("set._range", ty, 2);
                        return Some(Expr::Call(direct, bounds.clone()));
                    }
                }
            }
            let Expr::Call(map, inputs) = &args[0] else {
                return None;
            };
            if prim_sym(self.funcs, *map) != Some("map") || inputs.len() != 2 {
                return None;
            }
            // Preserve every callback in list order, before sorting. Numeric
            // fields have no resource finalizers whose timing could move.
            let parameters = self.funcs[*map].ty.params(2).0;
            if let Expr::Call(range, bounds) = &inputs[1] {
                if prim_sym(self.funcs, *range) == Some("range") && bounds.len() == 2 {
                    let range_parameters = self.funcs[*range].ty.params(2).0;
                    if range_parameters
                        .iter()
                        .all(|ty| **ty == MT::con("std::I64"))
                    {
                        let ty = MT::Fun(
                            Box::new(parameters[0].clone()),
                            Box::new(fun2(range_parameters[0], range_parameters[1], &result)),
                        );
                        let range_primitive = if primitive == "map._map-list" {
                            "map._map-range"
                        } else {
                            "set._map-range"
                        };
                        let direct = self.prim(range_primitive, ty, 3);
                        return Some(Expr::Call(
                            direct,
                            vec![inputs[0].clone(), bounds[0].clone(), bounds[1].clone()],
                        ));
                    }
                }
            }
            let ty = fun2(parameters[0], parameters[1], &result);
            let direct = self.prim(primitive, ty, 2);
            return Some(Expr::Call(direct, inputs.clone()));
        }
        if kind == "array-map-list" {
            let result = self.funcs[cons_id].ty.params(1).1.clone();
            if let Some(direct) = self.array_from(cons_id, &args[0], &result) {
                return Some(direct);
            }
            let MT::Con(name, elements) = &result else {
                return None;
            };
            if name != "std::Array" || elements.len() != 1 || !unboxed_numeric(&elements[0]) {
                return None;
            }
            // Only literal fixed-width numbers move into existing static array
            // storage. No calls, effects, traps or dynamically owned values are
            // evaluated early. Target-sized integers keep their target's layout.
            if !matches!(&elements[0], MT::Con(name, _) if matches!(name.as_str(), "std::ISize" | "std::USize"))
            {
                if let Some(values) = numeric_literal_list(&args[0]) {
                    return Some(Expr::Const(Value::Array(Rc::new(values))));
                }
            }
            // The numbers are calculated in the same order as before, and then
            // stored into the array without a list between.
            if let Some(values) = written_list(&args[0]).filter(|values| !values.is_empty()) {
                let ty = (0..values.len()).fold(result.clone(), |ty, _| {
                    MT::Fun(Box::new(elements[0].clone()), Box::new(ty))
                });
                let direct = self.prim("array._of", ty, values.len() as u32);
                return Some(Expr::Call(direct, values));
            }
            if let Expr::Call(range, bounds) = &args[0] {
                if prim_sym(self.funcs, *range) == Some("range") && bounds.len() == 2 {
                    let parameters = self.funcs[*range].ty.params(2).0;
                    let ty = fun2(parameters[0], parameters[1], &result);
                    let direct = self.prim("array._range", ty, 2);
                    return Some(Expr::Call(direct, bounds.clone()));
                }
            }
            if std::env::var("FWP_MAP_ARRAY").as_deref() == Ok("0") {
                return None;
            }
            let Expr::Call(map, inputs) = &args[0] else {
                return None;
            };
            if prim_sym(self.funcs, *map) != Some("map") || inputs.len() != 2 {
                return None;
            }
            // Callbacks still run in list order, all before array construction.
            // Restrict outputs to inline numbers: there are no result resources
            // whose destruction could move relative to later callbacks.
            let parameters = self.funcs[*map].ty.params(2).0;
            let ty = fun2(parameters[0], parameters[1], &result);
            let fused = self.prim("array._map-list", ty, 2);
            return Some(Expr::Call(fused, inputs.clone()));
        }
        let (cparams, result_ty) = self.funcs[cons_id].ty.params(args.len());
        let cparams: Vec<MT> = cparams.into_iter().cloned().collect();
        let result_ty = result_ty.clone();
        self.fuse_chain(kind, args, cparams, result_ty, false)
    }

    /// Materialize map/filter stages in one traversal. Two list stages, or
    /// one stage over a collection, avoid an intermediate list. Build the
    /// result in reverse and reverse it once, retaining the original order.
    fn materialize(&mut self, chain: &Expr) -> Option<Expr> {
        let mut n = 0;
        let mut cur = chain;
        while let Expr::Call(id, a) = cur {
            match prim_sym(self.funcs, *id) {
                Some("map" | "filter") if a.len() == 2 => {
                    n += 1;
                    cur = &a[1];
                }
                _ => break,
            }
        }
        if n < 2 && !(n == 1 && self.reading(cur).is_some()) {
            return None;
        }
        let Expr::Call(top, _) = chain else {
            return None;
        };
        let list_ty = self.funcs[*top].ty.params(2).1.clone();
        self.fuse_chain(
            "list",
            std::slice::from_ref(chain),
            vec![list_ty.clone()],
            list_ty,
            false,
        )
    }

    /// Run after existing consumers have fused: replacing map too early would
    /// hide it from fold/array construction and reintroduce their list results.
    /// Numeric and flat numeric-record inputs have no resource owners whose
    /// destruction would move across a callback. Keep both eager inputs and the
    /// existing zip-with result cleanup, but specialize away the mapped pair.
    fn map_zip(&mut self, map: FuncId, args: &[Expr]) -> Option<Expr> {
        if std::env::var("FWP_ZIP_MAP").as_deref() == Ok("0") {
            return None;
        }
        let (callback, captures) = fn_value(self.funcs, &args[0], 1)?;
        let mut producer = &args[1];
        let mut bindings = Vec::new();
        while let Expr::Let(local, value, body) = producer {
            let ty = self.locals.get(*local as usize)?;
            let numeric_list = matches!(ty, MT::Con(name, elements)
                if name == "std::List" && elements.len() == 1 && zip_map_element(self.shapes, &elements[0]));
            if !zip_map_element(self.shapes, ty) && !numeric_list {
                return None;
            }
            // Only numeric owners can remain live through the mapped callbacks;
            // extending a resource-bearing local's lifetime is observable.
            bindings.push((*local, (**value).clone()));
            producer = body;
        }
        let Expr::Call(zip, inputs) = producer else {
            return None;
        };
        if prim_sym(self.funcs, *zip) != Some("zip") || inputs.len() != 2 {
            return None;
        }
        let (zip_params, _) = self.funcs[*zip].ty.params(2);
        let left = elem(zip_params[0])?;
        let right = elem(zip_params[1])?;
        if !zip_map_element(self.shapes, &left) || !zip_map_element(self.shapes, &right) {
            return None;
        }
        let (callback_params, result) = self.funcs[callback].ty.params(captures.len() + 1);
        let result = result.clone();
        let mut parameters: Vec<MT> = callback_params[..captures.len()]
            .iter()
            .map(|ty| (*ty).clone())
            .collect();
        parameters.extend([left.clone(), right.clone()]);
        let n = captures.len() as Local;
        let mut call: Vec<Expr> = (0..n).map(Expr::Local).collect();
        // zip ys xs forms (x, y), while zip-with calls f y x.
        call.push(Expr::Record(vec![Expr::Local(n + 1), Expr::Local(n)]));
        let body = Expr::Call(callback, call);
        let all: Vec<Func> = self.funcs.iter().chain(&self.made).cloned().collect();
        let (body, locals) =
            crate::opt::simplify(&all, self.shapes, body, parameters.clone(), None);
        let ty = parameters
            .into_iter()
            .rev()
            .fold(result.clone(), |result, parameter| {
                MT::Fun(Box::new(parameter), Box::new(result))
            });
        let specialized = self.new_func(Func {
            name: "fused-zip-map".into(),
            arity: n + 2,
            locals,
            ty,
            body: Body::Expr(body),
        });
        let function = if captures.is_empty() {
            Expr::Func(specialized)
        } else {
            Expr::Apply(Box::new(Expr::Func(specialized)), captures)
        };
        let output = self.funcs[map].ty.params(2).1.clone();
        let callback_ty = fun2(&left, &right, &result);
        let zip_ty = MT::Fun(
            Box::new(callback_ty),
            Box::new(fun2(zip_params[0], zip_params[1], &output)),
        );
        let zip_with = self.prim("zip-with", zip_ty, 3);
        let mut result = Expr::Call(
            zip_with,
            vec![function, inputs[0].clone(), inputs[1].clone()],
        );
        for (local, value) in bindings.into_iter().rev() {
            result = Expr::Let(local, Box::new(value), Box::new(result));
        }
        Some(result)
    }

    /// Lists built by `map` and `filter` chains no consumer took: fused
    /// one by one, outermost first.
    fn lists(&mut self, e: Expr) -> Expr {
        // Optimizer ANF binds stage results before the next stage/consumer.
        // Rejoin an immediately consumed single-use value only when preceding
        // arguments are total: this preserves eager initial-stage evaluation.
        if let Expr::Let(local, value, body) = &e {
            if crate::opt::uses(body, *local) == 1 {
                let mut body = (**body).clone();
                if let Expr::Call(id, args) = first_evaluated(&mut body) {
                    if matches!(prim_sym(self.funcs, *id), Some("map" | "filter"))
                        && args.len() == 2
                        && matches!(&args[1], Expr::Local(l) if l == local)
                        && self.beh.expr(&args[0]) == none()
                    {
                        let inputs = vec![args[0].clone(), (**value).clone()];
                        if prim_sym(self.funcs, *id) == Some("map") {
                            if let Some(fused) = self.map_zip(*id, &inputs) {
                                *first_evaluated(&mut body) = fused;
                                return self.lists(body);
                            }
                        }
                        if let Some(fused) = self.materialize(&Expr::Call(*id, inputs)) {
                            *first_evaluated(&mut body) = fused;
                            return self.lists(body);
                        }
                    }
                    if matches!(
                        self.std_name(*id),
                        Some(
                            "std::iter.map"
                                | "std::iter.filter"
                                | "std::iter.take"
                                | "std::iter.fold"
                                | "std::iter.each"
                                | "std::iter.find"
                                | "std::iter.to-list"
                        )
                    ) && matches!(args.last(), Some(Expr::Local(l)) if l == local)
                        && args[..args.len() - 1]
                            .iter()
                            .all(|a| self.beh.expr(a) == none())
                    {
                        *args.last_mut().unwrap() = (**value).clone();
                        return self.lists(body);
                    }
                }
            }
        }
        if let Expr::Call(id, args) = &e {
            if let Some(r) = self.iter_consume(*id, args) {
                return r;
            }
        }
        if let Expr::Call(id, _) = &e {
            if matches!(prim_sym(self.funcs, *id), Some("map" | "filter")) {
                if let Some(r) = self.materialize(&e) {
                    return r;
                }
                if prim_sym(self.funcs, *id) == Some("map") {
                    let Expr::Call(_, args) = &e else {
                        unreachable!()
                    };
                    if args.len() == 2 {
                        if let Some(r) = self.map_zip(*id, args) {
                            return r;
                        }
                    }
                }
            }
        }
        match e {
            Expr::Call(id, args) => {
                Expr::Call(id, args.into_iter().map(|a| self.lists(a)).collect())
            }
            Expr::Apply(f, args) => Expr::Apply(
                Box::new(self.lists(*f)),
                args.into_iter().map(|a| self.lists(a)).collect(),
            ),
            Expr::Construct(t, a) => {
                Expr::Construct(t, a.into_iter().map(|x| self.lists(x)).collect())
            }
            Expr::Record(a) => Expr::Record(a.into_iter().map(|x| self.lists(x)).collect()),
            Expr::Field(r, i) => Expr::Field(Box::new(self.lists(*r)), i),
            Expr::SetFields(r, s) => Expr::SetFields(
                Box::new(self.lists(*r)),
                s.into_iter().map(|(i, x)| (i, self.lists(x))).collect(),
            ),
            Expr::Let(l, v, b) => Expr::Let(l, Box::new(self.lists(*v)), Box::new(self.lists(*b))),
            Expr::Match(sc, arms) => Expr::Match(
                Box::new(self.lists(*sc)),
                arms.into_iter().map(|(p, b)| (p, self.lists(b))).collect(),
            ),
            e => e,
        }
    }

    /// The loop for `kind` (`fold`, `length`, `find` or `list`) over the
    /// stages and producer of its last argument.
    fn fuse_chain(
        &mut self,
        kind: &'static str,
        args: &[Expr],
        cparams: Vec<MT>,
        result_ty: MT,
        effectful_range: bool,
    ) -> Option<Expr> {
        let array = kind.starts_with("array-");
        let kind = match kind {
            "array-fold" => "fold",
            "array-length" => "length",
            other => other,
        };
        let funcs = self.funcs;
        let list = args.last()?;
        let mut stages = Vec::new();
        let mut cur = list;
        loop {
            match cur {
                Expr::Call(id, a) if a.len() == 2 => match prim_sym(funcs, *id) {
                    Some("map") if !array => stages.push(Stage::Map(a[0].clone())),
                    Some("filter") if !array => stages.push(Stage::Filter(a[0].clone())),
                    Some("array.map") if array => stages.push(Stage::Map(a[0].clone())),
                    _ => break,
                },
                _ => break,
            }
            let Expr::Call(_, a) = cur else {
                unreachable!()
            };
            cur = &a[1];
        }
        let producer = match cur {
            Expr::Call(id, a)
                if array
                    && kind == "fold"
                    && a.len() == 2
                    && prim_sym(funcs, *id) == Some("array.generate") =>
            {
                stages.push(Stage::Map(a[1].clone()));
                Producer::Generated(a[0].clone())
            }
            Expr::Call(id, a)
                if array
                    && kind == "fold"
                    && a.len() == 3
                    && prim_sym(funcs, *id) == Some("array.zip-with") =>
            {
                let inputs = funcs[*id].ty.params(3).0;
                Producer::Zip {
                    callback: a[0].clone(),
                    left: (a[1].clone(), inputs[1].clone()),
                    right: (a[2].clone(), inputs[2].clone()),
                }
            }
            // A fold with a record as its state would allocate that record for
            // every element; as a loop it keeps the fields in variables.
            e if array
                && (!stages.is_empty()
                    || kind == "fold"
                        && !unboxed_numeric(&cparams[1])
                        && numeric_state(self.shapes, &cparams[1])) =>
            {
                Producer::Array(e.clone())
            }
            _ if array => return None,
            e if (!stages.is_empty() || kind != "list") && self.reading(e).is_some() => {
                let reading = self.reading(e)?;
                // `array.get` can keep the address of an array of numbers.
                if reading.from == Reads::Array
                    && reading.start == 0
                    && unboxed_numeric(&reading.element)
                    && (kind != "fold" || numeric_state(self.shapes, &cparams[1]))
                {
                    Producer::Array(reading.collection)
                } else {
                    Producer::Read(reading)
                }
            }
            Expr::Call(id, a) if a.len() == 2 && prim_sym(funcs, *id) == Some("range") => {
                let t = funcs[*id].ty.params(2).0[0].clone();
                match num(&t) {
                    Some(Num::Int(_)) if crate::interp::from_i128(&t, 1).is_ok() => {
                        Producer::Range(a[0].clone(), a[1].clone(), t)
                    }
                    _ => return None,
                }
            }
            // a list built by other means: worth it only with stages
            e if !stages.is_empty() => Producer::List(e.clone()),
            _ => return None,
        };
        let array_source = matches!(&producer, Producer::Array(_) | Producer::Zip { .. });
        // The state holds the position, the arrays read at it, the
        // accumulator, then captured values.
        let accumulator: u32 = match &producer {
            Producer::Zip { .. } => 3,
            Producer::Array(_) | Producer::Read(_) => 2,
            _ => 1,
        };
        let capture_start = accumulator as usize + 1;
        // the consumer's and stages' functions, and what they can do together
        let mut cv = match kind {
            "fold" => Some(fn_value(funcs, &args[0], 2)?),
            "find" => Some(fn_value(funcs, &args[0], 1)?),
            // Filled in below: `eq` with the value to look for.
            "index-of" => {
                let element = &cparams[0];
                let eq = self.prim("eq", fun2(element, element, &MT::con("std::Bool")), 2);
                Some((eq, vec![args[0].clone()]))
            }
            _ => None,
        };
        // Only the State-consumer rewrite may admit effects here. It supplies
        // a bare I64 range and a unit fold: there are no eager mapping stages
        // to interleave and no element owners to move across the callback.
        if effectful_range
            && !(kind == "fold"
                && stages.is_empty()
                && matches!(&producer, Producer::Range(_, _, t) if *t == MT::con("std::I64"))
                && cparams[1] == MT::unit()
                && result_ty == MT::unit())
        {
            return None;
        }
        // One function alone is called in the same order either way, whatever
        // it does. Only joined functions can change the order.
        let joined = stages.len() + usize::from(cv.is_some());
        let alone = matches!(&producer, Producer::Read(_)) && joined <= 1;
        let mut known = true;
        let mut can = |traps: Traps| {
            known &= traps.is_some();
            traps.or(alone.then(BTreeSet::new))
        };
        let mut traps = match &cv {
            Some(_) if effectful_range => BTreeSet::new(),
            Some(_) if kind == "index-of" => can(equality(&cparams[0]))?,
            Some((id, _)) => can(self.beh.call(*id, &dummy_args(funcs, *id)))?,
            None => BTreeSet::new(),
        };
        let mut fns = Vec::new();
        for s in &stages {
            let (Stage::Map(f) | Stage::Filter(f)) = s;
            let fv = fn_value(funcs, f, 1)?;
            traps.extend(can(self.beh.call(fv.0, &dummy_args(funcs, fv.0)))?);
            fns.push(fv);
        }
        let mut zip = match &producer {
            Producer::Zip { callback, .. } => {
                let fv = fn_value(funcs, callback, 2)?;
                traps.extend(self.beh.call(fv.0, &dummy_args(funcs, fv.0))?);
                Some(fv)
            }
            _ => None,
        };
        // Only joined stages can reorder two traps. A fold of an existing array
        // calls its one function in the same order either way.
        let single = stages.is_empty() && matches!(&producer, Producer::Array(_));
        let stops_early = matches!(kind, "find" | "index-of");
        if !single && !alone && traps.len() > usize::from(!stops_early) {
            return None;
        }
        if matches!(&producer, Producer::Generated(_) | Producer::Zip { .. }) {
            // Eliminating this array must not extend a captured resource's
            // lifetime across the fold. Keep this proof entirely scalar.
            for (id, captures) in fns.iter().chain(cv.iter()).chain(zip.iter()) {
                let (params, _) = funcs[*id].ty.params(funcs[*id].arity as usize);
                if !params[..captures.len()]
                    .iter()
                    .all(|ty| unboxed_numeric(ty))
                {
                    return None;
                }
            }
        }
        // the producer's list: its own type, or the list of what the
        // innermost stage takes
        let prod_ty = match &producer {
            Producer::Range(_, _, t) => t.clone(),
            Producer::Generated(_) => MT::Con("std::Array".into(), vec![MT::con("std::I64")]),
            Producer::Zip { right, .. } => right.1.clone(),
            Producer::Read(reading) => reading.input.clone(),
            Producer::List(e) | Producer::Array(e) => match self.ty_in(&self.locals, e) {
                Some(t) => t,
                None if single => cparams[2].clone(),
                None => {
                    let (id, caps) = fns.last()?;
                    let (ps, _) = funcs[*id].ty.params(caps.len() + 1);
                    MT::Con(
                        if array || array_source {
                            "std::Array"
                        } else {
                            "std::List"
                        }
                        .into(),
                        vec![(*ps.last()?).clone()],
                    )
                }
            },
        };
        if array || array_source {
            if !elem(&prod_ty).is_some_and(|t| unboxed_numeric(&t)) {
                return None;
            }
            if let (Producer::Zip { left, .. }, Some((id, captures))) = (&producer, &zip) {
                if !elem(&left.1).is_some_and(|t| unboxed_numeric(&t))
                    || !unboxed_numeric(funcs[*id].ty.params(captures.len() + 2).1)
                {
                    return None;
                }
            }
            for ((id, captures), stage) in fns.iter().zip(&stages) {
                let (params, result) = funcs[*id].ty.params(captures.len() + 1);
                if !unboxed_numeric(params.last()?)
                    || (matches!(stage, Stage::Map(_)) && !unboxed_numeric(result))
                {
                    return None;
                }
            }
            if kind == "fold"
                && (!numeric_state(self.shapes, &cparams[1])
                    || !numeric_state(self.shapes, &result_ty))
            {
                return None;
            }
        }
        // Independent, total numeric callbacks may visit elements backward
        // while consing the final list in source order. This avoids building
        // and then copying a reversed result. Effects, traps, possible
        // nontermination and owned captures keep forward traversal instead.
        let reading = match &producer {
            Producer::Read(reading) => Some(reading.clone()),
            _ => None,
        };
        let backward_list = kind == "list"
            && (array_source || reading.as_ref().is_some_and(|r| r.start == 0))
            && known
            && traps.is_empty()
            && fns.iter().all(|(id, captures)| {
                let (params, _) = funcs[*id].ty.params(captures.len() + 1);
                params[..captures.len()]
                    .iter()
                    .all(|ty| unboxed_numeric(ty))
            });
        // the accumulator: a fold's, a count, the list so far in reverse,
        // or nothing (`find`)
        let (z, acc_ty) = match kind {
            "fold" => (args[1].clone(), cparams[1].clone()),
            "build" => (args[0].clone(), cparams[0].clone()),
            "length" | "index-of" => (Expr::Const(Value::I64(0)), MT::con("std::I64")),
            "list" => (Expr::Construct(0, vec![]), result_ty.clone()),
            _ => (Expr::Const(Value::unit()), MT::unit()),
        };

        if let (Producer::Array(source), "fold" | "length") = (&producer, kind) {
            let calls: Vec<_> = stages
                .iter()
                .zip(&fns)
                .map(|(stage, f)| (matches!(stage, Stage::Filter(_)), f.clone()))
                .collect();
            let folded = self.one_fold(cv.as_ref(), &calls, &z, &acc_ty, (source, &prod_ty));
            if folded.is_some() {
                return folded;
            }
        }

        // Outer values, evaluated in the order the unfused program evaluates
        // them: g, z, the stages outermost first, then the producer.
        let mut binds: Vec<(Local, Expr)> = Vec::new();
        let mut bind = |me: &mut Self, e: &Expr, ty: &MT| -> Expr {
            match e {
                Expr::Local(_) | Expr::Const(_) => e.clone(),
                _ => {
                    let l = me.fresh(ty.clone());
                    binds.push((l, e.clone()));
                    Expr::Local(l)
                }
            }
        };
        if let (Some((_, captures)), "index-of") = (&mut cv, kind) {
            captures[0] = bind(self, &captures[0], &cparams[0]);
        }
        let z = bind(self, &z, &acc_ty);
        // A nested state is one flat record in the loop, which then keeps each
        // number in a variable. Only the consumer and the result see it whole.
        let leaves = (kind == "fold")
            .then(|| nested_leaves(self.shapes, &acc_ty))
            .flatten();
        let flatten = |shapes: &Shapes, whole: Expr| {
            if leaves.is_none() {
                return whole;
            }
            let mut reads = Vec::new();
            leaf_reads(shapes, &acc_ty, &whole, &mut reads);
            Expr::Record(reads)
        };
        let z = flatten(self.shapes, z);
        let (start, end) = match &producer {
            Producer::Range(a, b, t) => (bind(self, a, t), Some(bind(self, b, t))),
            Producer::Generated(count) => {
                let index = MT::con("std::I64");
                let checked = self.prim(
                    "array._checked-count",
                    MT::Fun(Box::new(index.clone()), Box::new(index.clone())),
                    1,
                );
                let count = Expr::Call(checked, vec![count.clone()]);
                (Expr::Const(Value::I64(0)), Some(bind(self, &count, &index)))
            }
            Producer::List(e) => (bind(self, e, &prod_ty), None),
            Producer::Zip { left, right, .. } => {
                // `array.zip-with f ys xs` evaluates f's captures first
                let (id, captures) = zip.as_mut()?;
                let (params, _) = funcs[*id].ty.params(funcs[*id].arity as usize);
                for (capture, ty) in captures.iter_mut().zip(params) {
                    *capture = bind(self, capture, ty);
                }
                let ys = bind(self, &left.0, &left.1);
                let xs = bind(self, &right.0, &right.1);
                (Expr::Record(vec![Expr::Const(Value::I64(0)), xs, ys]), None)
            }
            Producer::Read(reading) => {
                let input = bind(self, &reading.collection, &prod_ty);
                let position = if backward_list {
                    let index = MT::con("std::I64");
                    let length = self.size_of(reading, input.clone());
                    let add = self.prim("wrapping.add", fun2(&index, &index, &index), 2);
                    Expr::Call(add, vec![Expr::Const(Value::I64(-1)), length])
                } else {
                    Expr::Const(Value::I64(reading.start))
                };
                (Expr::Record(vec![position, input]), None)
            }
            Producer::Array(e) => {
                let input = bind(self, e, &prod_ty);
                let position = if backward_list {
                    let index = MT::con("std::I64");
                    let length = self.prim(
                        "array.length",
                        MT::Fun(Box::new(prod_ty.clone()), Box::new(index.clone())),
                        1,
                    );
                    let add = self.prim("wrapping.add", fun2(&index, &index, &index), 2);
                    Expr::Call(
                        add,
                        vec![
                            Expr::Const(Value::I64(-1)),
                            Expr::Call(length, vec![input.clone()]),
                        ],
                    )
                } else {
                    Expr::Const(Value::I64(0))
                };
                (Expr::Record(vec![position, input]), None)
            }
        };

        // the state: position, accumulator, then the outer locals the step
        // reads (the end of a range, the captured values)
        let mut outer: Vec<Local> = Vec::new();
        let mut field = |e: &Expr| -> Expr {
            match e {
                Expr::Local(l) => {
                    let i = match outer.iter().position(|o| o == l) {
                        Some(i) => i,
                        None => {
                            outer.push(*l);
                            outer.len() - 1
                        }
                    };
                    Expr::Field(Box::new(Expr::Local(0)), (i + capture_start) as u32)
                }
                _ => e.clone(),
            }
        };
        let st = |i: u32| Expr::Field(Box::new(Expr::Local(0)), i);
        let end = end.map(|e| field(&e));
        let apply = |field: &mut dyn FnMut(&Expr) -> Expr,
                     (id, caps): &(FuncId, Vec<Expr>),
                     xs: Vec<Expr>| {
            let mut a: Vec<Expr> = caps.iter().map(&mut *field).collect();
            a.extend(xs);
            Expr::Call(*id, a)
        };
        let fcalls: Vec<(bool, (FuncId, Vec<Expr>))> = stages
            .iter()
            .zip(fns)
            .map(|(s, f)| (matches!(s, Stage::Filter(_)), f))
            .collect();

        // step locals: 0 is the state; 1 and 2 the head and tail of a
        // list; then the stages' results (typed once the state's type is
        // known, below)
        let mut nl: Local = 1;
        let next = |nl: &mut Local| {
            *nl += 1;
            *nl - 1
        };
        let (elem0, next_pos, cell) = match &producer {
            Producer::Range(_, _, t) => {
                let one = Expr::Const(crate::interp::from_i128(t, 1).ok()?);
                let add = self.prim("prim.add", fun2(t, t, t), 2);
                (st(0), Expr::Call(add, vec![one, st(0)]), None)
            }
            Producer::Generated(_) => {
                let index = MT::con("std::I64");
                let add = self.prim("wrapping.add", fun2(&index, &index, &index), 2);
                // The checked count is below I64::MAX; this increment cannot
                // overflow. Generator and fold arithmetic remain checked.
                (
                    st(0),
                    Expr::Call(add, vec![Expr::Const(Value::I64(1)), st(0)]),
                    None,
                )
            }
            Producer::List(_) | Producer::Array(_) | Producer::Read(_) | Producer::Zip { .. } => {
                let (h, t) = (next(&mut nl), next(&mut nl));
                (Expr::Local(h), Expr::Local(t), Some((h, t)))
            }
        };
        // a zip's other element, beside the head
        let other = zip.is_some().then(|| next(&mut nl));
        let again = |pos: &Expr, acc: Expr, n: usize| {
            let mut fs = vec![pos.clone()];
            fs.extend((1..accumulator).map(st));
            fs.push(acc);
            fs.extend((0..n).map(|i| st((i + capture_start) as u32)));
            Expr::Construct(0, vec![Expr::Record(fs)])
        };
        // the stages innermost first, so build from the end: the element
        // after every stage goes into the accumulator
        let mut x = elem0;
        let mut lets: Vec<(Local, Expr)> = Vec::new();
        let mut guards: Vec<(usize, Expr)> = Vec::new();
        if let (Some(f), Some(y)) = (&zip, other) {
            // zip-with calls `f y x`
            let l = next(&mut nl);
            lets.push((l, apply(&mut field, f, vec![Expr::Local(y), x])));
            x = Expr::Local(l);
        }
        for (is_filter, f) in fcalls.iter().rev() {
            if *is_filter {
                guards.push((lets.len(), apply(&mut field, f, vec![x.clone()])));
            } else {
                let l = next(&mut nl);
                lets.push((l, apply(&mut field, f, vec![x.clone()])));
                x = Expr::Local(l);
            }
        }
        // the element after every stage, into the consumer
        let some = |x: Expr| Expr::Construct(1, vec![Expr::Construct(1, vec![x])]);
        let whole = match &leaves {
            Some(_) => nested_state(self.shapes, &acc_ty, &st(accumulator), &mut 0),
            None => st(accumulator),
        };
        let last = match kind {
            "fold" => {
                let folded = apply(&mut field, cv.as_ref()?, vec![whole.clone(), x.clone()]);
                Ok(if leaves.is_some() {
                    let l = next(&mut nl);
                    lets.push((l, folded));
                    flatten(self.shapes, Expr::Local(l))
                } else {
                    folded
                })
            }
            "list" => Ok(Expr::Construct(1, vec![x.clone(), st(accumulator)])),
            "build" => {
                let element = elem(&acc_ty)?;
                let push = self.prim("array.push", fun2(&element, &acc_ty, &acc_ty), 2);
                Ok(Expr::Call(push, vec![x.clone(), st(accumulator)]))
            }
            "length" => {
                let i64 = MT::con("std::I64");
                let add = self.prim("prim.add", fun2(&i64, &i64, &i64), 2);
                Ok(Expr::Call(
                    add,
                    vec![Expr::Const(Value::I64(1)), st(accumulator)],
                ))
            }
            _ => Err(apply(&mut field, cv.as_ref()?, vec![x.clone()])),
        };
        let n = outer.len();
        let skip = again(&next_pos, st(accumulator), n);
        // `index-of` counts the elements that did not match.
        let (found, missed) = if kind == "index-of" {
            let index = MT::con("std::I64");
            let add = self.prim("wrapping.add", fun2(&index, &index, &index), 2);
            let next = Expr::Call(add, vec![Expr::Const(Value::I64(1)), st(accumulator)]);
            (st(accumulator), again(&next_pos, next, n))
        } else {
            (x.clone(), skip.clone())
        };
        let mut body = match last {
            Ok(acc) => again(&next_pos, acc, n),
            // `find`: stop with the element it matches
            Err(cond) => Expr::Match(
                Box::new(cond),
                vec![
                    (Pat::Construct(1, vec![]), some(found)),
                    (Pat::Wild, missed),
                ],
            ),
        };
        // wrap from the last binding back to the first
        let mut li = lets.len();
        for (at, cond) in guards.into_iter().rev() {
            while li > at {
                li -= 1;
                let (l, v) = lets[li].clone();
                body = Expr::Let(l, Box::new(v), Box::new(body));
            }
            body = Expr::Match(
                Box::new(cond),
                vec![(Pat::Construct(1, vec![]), body), (Pat::Wild, skip.clone())],
            );
        }
        while li > 0 {
            li -= 1;
            let (l, v) = lets[li].clone();
            body = Expr::Let(l, Box::new(v), Box::new(body));
        }
        let stop = Expr::Construct(
            1,
            vec![if stops_early {
                Expr::Construct(0, vec![])
            } else {
                whole
            }],
        );
        let body = match &producer {
            Producer::Range(_, _, t) => {
                let lt = self.prim("lt", fun2(t, t, &MT::con("std::Bool")), 2);
                Expr::Match(
                    Box::new(Expr::Call(lt, vec![end.clone()?, st(0)])),
                    vec![(Pat::Construct(1, vec![]), body), (Pat::Wild, stop)],
                )
            }
            Producer::Generated(_) => {
                let index = MT::con("std::I64");
                let lt = self.prim("lt", fun2(&index, &index, &MT::con("std::Bool")), 2);
                Expr::Match(
                    Box::new(Expr::Call(lt, vec![end.clone()?, st(0)])),
                    vec![(Pat::Construct(1, vec![]), body), (Pat::Wild, stop)],
                )
            }
            Producer::Read(reading) => {
                let (h, t) = cell?;
                let index = MT::con("std::I64");
                // As for arrays below, neither step can overflow.
                let add = self.prim("wrapping.add", fun2(&index, &index, &index), 2);
                let step = Expr::Const(Value::I64(if backward_list { -1 } else { 1 }));
                let next = Expr::Call(add, vec![step, st(0)]);
                let inside = if backward_list {
                    let ge = self.prim("ge", fun2(&index, &index, &MT::con("std::Bool")), 2);
                    Expr::Call(ge, vec![Expr::Const(Value::I64(0)), st(0)])
                } else {
                    self.inside(reading, st(0), st(1))
                };
                let element = self.element_at(reading, st(0), st(1))?;
                let body = Expr::Let(t, Box::new(next), Box::new(body));
                let body = Expr::Let(h, Box::new(element), Box::new(body));
                Expr::Match(
                    Box::new(inside),
                    vec![(Pat::Construct(1, vec![]), body), (Pat::Wild, stop)],
                )
            }
            Producer::Array(_) | Producer::Zip { .. } => {
                let (h, t) = cell?;
                let index_ty = MT::con("std::I64");
                let element = elem(&prod_ty)?;
                let option = MT::Con("std::Option".into(), vec![element]);
                let get = self.prim("array.get", fun2(&index_ty, &prod_ty, &option), 2);
                // A successful read proves 0 <= position < length <= I64::MAX.
                // Forward traversal increments to length; backward traversal
                // decrements to -1. Neither can overflow. The next read returns
                // None at either boundary; callback arithmetic stays checked.
                let add = self.prim("wrapping.add", fun2(&index_ty, &index_ty, &index_ty), 2);
                let position = st(0);
                let input = st(1);
                let next = Expr::Call(
                    add,
                    vec![
                        Expr::Const(Value::I64(if backward_list { -1 } else { 1 })),
                        position.clone(),
                    ],
                );
                let mut body = Expr::Let(t, Box::new(next), Box::new(body));
                if let (Producer::Zip { left, .. }, Some(y)) = (&producer, other) {
                    // Stop at the shorter array, whichever it is.
                    let option = MT::Con("std::Option".into(), vec![elem(&left.1)?]);
                    let get = self.prim("array.get", fun2(&index_ty, &left.1, &option), 2);
                    body = Expr::Match(
                        Box::new(Expr::Call(get, vec![position.clone(), st(2)])),
                        vec![
                            (Pat::Construct(1, vec![Pat::Bind(y)]), body),
                            (Pat::Wild, stop.clone()),
                        ],
                    );
                }
                Expr::Match(
                    Box::new(Expr::Call(get, vec![position, input])),
                    vec![
                        (Pat::Construct(1, vec![Pat::Bind(h)]), body),
                        (Pat::Wild, stop),
                    ],
                )
            }
            Producer::List(_) => {
                let (h, t) = cell?;
                Expr::Match(
                    Box::new(st(0)),
                    vec![
                        (Pat::Construct(1, vec![Pat::Bind(h), Pat::Bind(t)]), body),
                        (Pat::Wild, stop),
                    ],
                )
            }
        };
        let pos_ty = match &producer {
            Producer::Range(_, _, t) => t.clone(),
            Producer::List(_) => prod_ty.clone(),
            Producer::Array(_)
            | Producer::Read(_)
            | Producer::Zip { .. }
            | Producer::Generated(_) => MT::con("std::I64"),
        };
        let mut state = vec![pos_ty.clone()];
        if array_source || reading.is_some() {
            state.push(prod_ty.clone());
        }
        if let Producer::Zip { left, .. } = &producer {
            state.push(left.1.clone());
        }
        state.push(leaves.clone().map_or_else(|| acc_ty.clone(), flat_type));
        let mut fields: Vec<(String, MT)> = state
            .into_iter()
            .enumerate()
            .map(|(i, ty)| (i.to_string(), ty))
            .collect();
        fields.extend(outer.iter().enumerate().map(|(i, l)| {
            (
                (i + capture_start).to_string(),
                self.locals[*l as usize].clone(),
            )
        }));
        MT::sort_fields(&mut fields);
        let state_ty = MT::Record(fields);
        // the step's locals: the state, a list's head and tail, the stages'
        // results (calls of known functions)
        let mut step_locals = vec![state_ty.clone()];
        if cell.is_some() {
            let element = match &reading {
                Some(reading) => reading.element.clone(),
                None => elem(&prod_ty)?,
            };
            step_locals.extend([element, pos_ty]);
        }
        if let Producer::Zip { left, .. } = &producer {
            step_locals.push(elem(&left.1)?);
        }
        for (l, v) in &lets {
            debug_assert_eq!(*l as usize, step_locals.len());
            step_locals.push(self.ty_in(&[], v)?);
        }
        debug_assert_eq!(step_locals.len(), nl as usize);
        let step_ty = self.step_type(&state_ty, &result_ty);
        let all: Vec<Func> = self.funcs.iter().chain(&self.made).cloned().collect();
        // A large consumer would return the nested state as a new record.
        let consumer = leaves.as_ref().and(cv.as_ref()).map(|(id, _)| *id);
        let (mut body, mut locals) =
            crate::opt::simplify(&all, self.shapes, body, step_locals, consumer);
        if leaves.is_some() {
            body = separate_numbers(self.shapes, &mut locals, body);
        }
        // the step may have inlined pipelines (from the functions as they
        // were before this pass): fuse those too
        let saved = std::mem::replace(&mut self.locals, locals);
        let body = self.expr(body);
        let locals = std::mem::replace(&mut self.locals, saved);
        let step = self.new_func(Func {
            name: "fused".into(),
            arity: 1,
            locals,
            ty: step_ty.clone(),
            body: Body::Expr(body),
        });
        let loop_id = self.prim(
            "loop",
            MT::Fun(
                Box::new(step_ty),
                Box::new(MT::Fun(Box::new(state_ty), Box::new(result_ty.clone()))),
            ),
            2,
        );
        let mut init = if array_source || reading.is_some() {
            let Expr::Record(mut positions) = start else {
                return None;
            };
            positions.push(z);
            positions
        } else {
            vec![start, z]
        };
        init.extend(outer.into_iter().map(Expr::Local));
        let mut out = Expr::Call(loop_id, vec![Expr::Func(step), Expr::Record(init)]);
        if kind == "list" && !backward_list {
            let ty = MT::Fun(Box::new(result_ty.clone()), Box::new(result_ty.clone()));
            let rev = self.prim("reverse", ty, 1);
            out = Expr::Call(rev, vec![out]);
        }
        for (l, v) in binds.into_iter().rev() {
            out = Expr::Let(l, Box::new(v), Box::new(out));
        }
        Some(out)
    }
}

/// A function value whose construction can do nothing: a known function,
/// a local or constant, or a known function partially applied to such.
fn closure(funcs: &[Func], e: &Expr) -> bool {
    fn arg(funcs: &[Func], e: &Expr) -> bool {
        matches!(e, Expr::Local(_) | Expr::Const(_)) || closure(funcs, e)
    }
    match e {
        Expr::Local(_) => true,
        Expr::Func(id) => funcs.get(*id).is_some_and(|f| f.arity > 0),
        Expr::Apply(f, a) => match &**f {
            Expr::Func(id) => {
                funcs.get(*id).is_some_and(|f| a.len() < f.arity as usize)
                    && a.iter().all(|x| arg(funcs, x))
            }
            _ => false,
        },
        _ => false,
    }
}

/// `e` with each local replaced by `f(local)` (for expressions without
/// binders: closures and their arguments).
fn map_locals(e: &Expr, f: &mut dyn FnMut(&Expr) -> Expr) -> Expr {
    match e {
        Expr::Local(_) => f(e),
        Expr::Apply(g, a) => Expr::Apply(
            Box::new(map_locals(g, f)),
            a.iter().map(|x| map_locals(x, f)).collect(),
        ),
        Expr::Call(g, a) => Expr::Call(*g, a.iter().map(|x| map_locals(x, f)).collect()),
        Expr::Record(a) => Expr::Record(a.iter().map(|x| map_locals(x, f)).collect()),
        Expr::Construct(t, a) => Expr::Construct(*t, a.iter().map(|x| map_locals(x, f)).collect()),
        _ => e.clone(),
    }
}

/// What an expression gives after its bindings.
fn last_value(e: &Expr) -> &Expr {
    match e {
        Expr::Let(_, _, b) => last_value(b),
        e => e,
    }
}

/// The first evaluated operation, through unary calls, lets and trivial record prefixes.
/// Reading a local/constant cannot move an effect or a resource frame. Stop at
/// every other preceding expression, even a function value of unknown arity.
fn first_evaluated(e: &mut Expr) -> &mut Expr {
    let first_field = match &*e {
        Expr::Record(fields) => fields
            .iter()
            .position(|field| !matches!(field, Expr::Local(_) | Expr::Const(_))),
        _ => None,
    };
    let first_argument = matches!(e, Expr::Call(_, args)
        if args.len() == 1 && matches!(args[0], Expr::Call(..) | Expr::Let(..)));
    match (e, first_field, first_argument) {
        (Expr::Call(_, args), _, true) => {
            // A statically known unary call evaluates its sole argument first.
            // This exposes show inside print without crossing an earlier effect
            // or a resource frame. Multi-argument calls retain their ordering.
            first_evaluated(&mut args[0])
        }
        (Expr::Let(_, v, _), _, _) => first_evaluated(v),
        (Expr::Record(fields), Some(first), _) => first_evaluated(&mut fields[first]),
        (e, _, _) => e,
    }
}

/// The element type of a list or iterator type.
fn elem(t: &MT) -> Option<MT> {
    match t {
        MT::Con(_, a) if a.len() == 1 => Some(a[0].clone()),
        _ => None,
    }
}

fn fun2(a: &MT, b: &MT, r: &MT) -> MT {
    MT::Fun(
        Box::new(a.clone()),
        Box::new(MT::Fun(Box::new(b.clone()), Box::new(r.clone()))),
    )
}

/// Arguments standing for unknown values, to ask what a call can do.
fn dummy_args(funcs: &[Func], id: FuncId) -> Vec<Expr> {
    (0..funcs[id].arity).map(Expr::Local).collect()
}

/// Fuse the list pipelines of every function.
pub fn fuse(prog: &mut Program) {
    array_zip::lower(prog);
    let elements: Vec<_> = prog
        .funcs
        .iter()
        .flat_map(|f| &f.locals)
        .filter_map(|ty| match ty {
            MT::Con(name, args)
                if name == "std::Array" && args.len() == 1 && unboxed_numeric(&args[0]) =>
            {
                Some(args[0].clone())
            }
            _ => None,
        })
        .collect();
    for element in elements {
        prog.shapes
            .entry(MT::Con("std::Option".into(), vec![element.clone()]))
            .or_insert_with(|| {
                TypeShape::Adt(vec![
                    ("None".into(), vec![]),
                    ("Some".into(), vec![element]),
                ])
            });
    }
    let snapshot = prog.funcs.clone();
    let std_names = prog.std_names.clone();
    let mut made = Vec::new();
    for id in 0..snapshot.len() {
        let Body::Expr(body) = &snapshot[id].body else {
            continue;
        };
        let mut f = Fuser {
            funcs: &snapshot,
            shapes: &mut prog.shapes,
            std_names: &std_names,
            beh: Behaviors::new(&snapshot),
            made: std::mem::take(&mut made),
            locals: snapshot[id].locals.clone(),
        };
        let body = f.expr(body.clone());
        let body = f.lists(body);
        made = f.made;
        prog.funcs[id].body = Body::Expr(body);
        prog.funcs[id].locals = f.locals;
    }
    prog.funcs.extend(made);
}

/// Specialize canonical standard F64 products. Overlapping primitive numeric
/// impls are rejected by inference. Runtime matrix.cast retains its existing
/// behavior, so incompatible runtime shapes still evaluate the original body.
pub fn specialize_matrices(prog: &mut Program) {
    if std::env::var("FWP_MATRIX_BLOCKING").as_deref() == Ok("0") {
        return;
    }
    let candidates: Vec<_> = prog
        .std_names
        .iter()
        .filter(|(_, name)| name.as_str() == "std::matmul")
        .map(|(id, _)| *id)
        .collect();
    let array = MT::Con("std::Array".into(), vec![MT::con("std::F64")]);
    let integer = MT::con("std::I64");
    for id in candidates {
        let f = &prog.funcs[id];
        if f.arity != 2 {
            continue;
        }
        let (params, result) = f.ty.params(2);
        let matrix = |ty: &MT| {
            matches!(ty, MT::Con(name, args) if name == "std::Matrix" && args.first() == Some(&MT::con("std::F64")))
                && record_fields(&prog.shapes, ty).is_some_and(|fields| {
                    fields
                        == [
                            ("cols".into(), integer.clone()),
                            ("data".into(), array.clone()),
                            ("rows".into(), integer.clone()),
                        ]
                })
        };
        if !params.iter().all(|p| matrix(p)) || !matrix(result) {
            continue;
        }
        let Body::Expr(original) = &f.body else {
            continue;
        };
        let original = original.clone();
        let valid = prog.funcs.len();
        let compute = valid + 1;
        let primitive = |name: &str, locals: Vec<MT>, result: MT| {
            let ty = locals
                .iter()
                .rev()
                .fold(result, |r, p| MT::Fun(Box::new(p.clone()), Box::new(r)));
            Func {
                name: name.into(),
                arity: locals.len() as u32,
                locals,
                ty,
                body: Body::Prim(name.into()),
            }
        };
        prog.funcs.push(primitive(
            "matrix._valid-f64",
            vec![integer.clone(); 4]
                .into_iter()
                .chain([array.clone(), array.clone()])
                .collect(),
            MT::con("std::Bool"),
        ));
        prog.funcs.push(primitive(
            "matrix._mul-f64",
            vec![integer.clone(); 3]
                .into_iter()
                .chain([array.clone(), array.clone()])
                .collect(),
            array.clone(),
        ));
        let field = |local, index| Expr::Field(Box::new(Expr::Local(local)), index);
        // Scalar dimensions and borrowed arrays cross the primitive boundary
        // directly: no temporary Matrix records are needed for either call.
        let valid_args = vec![
            field(1, 2),
            field(1, 0),
            field(0, 2),
            field(0, 0),
            field(1, 1),
            field(0, 1),
        ];
        let compute_args = vec![
            field(1, 2),
            field(1, 0),
            field(0, 0),
            field(1, 1),
            field(0, 1),
        ];
        prog.funcs[id].body = Body::Expr(Expr::Match(
            Box::new(Expr::Call(valid, valid_args)),
            vec![
                (
                    Pat::Construct(1, vec![]),
                    Expr::Record(vec![
                        field(0, 0),
                        Expr::Call(compute, compute_args),
                        field(1, 2),
                    ]),
                ),
                (Pat::Wild, original),
            ],
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_iteration_selects_only_numeric_states_with_one_history_use() {
        let integer = MT::con("std::I64");
        let float = MT::con("std::F64");
        for (state, eligible) in [
            (integer.clone(), true),
            (MT::con("std::I128"), true),
            (MT::con("std::F128"), true),
            (MT::Con("std::List".into(), vec![float.clone()]), true),
            (MT::Con("std::Array".into(), vec![float]), true),
            (MT::con("std::File"), false),
            (MT::con("std::String"), false),
            (MT::con("?"), false),
            (
                MT::Con("std::List".into(), vec![MT::con("std::Conn")]),
                false,
            ),
            (
                MT::Fun(Box::new(integer.clone()), Box::new(integer.clone())),
                false,
            ),
        ] {
            for shared in [false, true] {
                for primitive in [false, true] {
                    let callback = MT::Fun(Box::new(state.clone()), Box::new(state.clone()));
                    let list = MT::Con("std::List".into(), vec![state.clone()]);
                    let option = MT::Con("std::Option".into(), vec![state.clone()]);
                    let result = if shared {
                        MT::Record(vec![
                            ("0".into(), list.clone()),
                            ("1".into(), option.clone()),
                        ])
                    } else {
                        option.clone()
                    };
                    let last = Expr::Call(1, vec![Expr::Local(3)]);
                    let body = if shared {
                        Expr::Record(vec![Expr::Local(3), last])
                    } else {
                        last
                    };
                    let mut program = Program::default();
                    program.shapes.insert(
                        option.clone(),
                        TypeShape::Adt(vec![
                            ("None".into(), vec![]),
                            ("Some".into(), vec![state.clone()]),
                        ]),
                    );
                    program.funcs = vec![
                        Func {
                            name: "iterate".into(),
                            arity: 3,
                            locals: vec![integer.clone(), callback.clone(), state.clone()],
                            ty: MT::Fun(
                                Box::new(integer.clone()),
                                Box::new(fun2(&callback, &state, &list)),
                            ),
                            body: Body::Prim("iterate".into()),
                        },
                        Func {
                            name: "last".into(),
                            arity: 1,
                            locals: vec![list.clone()],
                            ty: MT::Fun(Box::new(list.clone()), Box::new(option)),
                            body: if primitive {
                                Body::Prim("last".into())
                            } else {
                                Body::Expr(Expr::Construct(0, vec![]))
                            },
                        },
                        Func {
                            name: "finish".into(),
                            arity: 3,
                            locals: vec![integer.clone(), callback.clone(), state.clone(), list],
                            ty: MT::Fun(
                                Box::new(integer.clone()),
                                Box::new(fun2(&callback, &state, &result)),
                            ),
                            body: Body::Expr(Expr::Let(
                                3,
                                Box::new(Expr::Call(
                                    0,
                                    vec![Expr::Local(0), Expr::Local(1), Expr::Local(2)],
                                )),
                                Box::new(body),
                            )),
                        },
                    ];
                    fuse(&mut program);
                    let selected = program.funcs.iter().any(
                        |f| matches!(&f.body, Body::Prim(symbol) if symbol == "list._iterate-last"),
                    );
                    assert_eq!(
                        selected,
                        eligible && !shared && primitive,
                        "{state}/{shared}/{primitive}"
                    );
                    crate::ir::check_locals(&program).unwrap();
                }
            }
        }
    }

    #[test]
    fn zip_map_records_exclude_owned_children_and_boxed_numbers() {
        let mut shapes = Shapes::new();
        let point = MT::con("Point");
        let fields = vec![
            ("value".into(), MT::con("std::F64")),
            ("vertex".into(), MT::con("std::I64")),
        ];
        shapes.insert(point.clone(), TypeShape::Record(fields.clone()));
        assert!(zip_map_element(&shapes, &point));
        assert!(zip_map_element(&shapes, &MT::Record(fields)));
        for field in [
            point,
            MT::con("std::String"),
            MT::con("std::File"),
            MT::con("std::F128"),
            MT::con("std::I128"),
            MT::con("std::F16"),
            MT::Con("std::List".into(), vec![MT::con("std::I64")]),
            MT::Con("std::Channel".into(), vec![MT::con("std::I64")]),
            MT::Fun(Box::new(MT::con("std::I64")), Box::new(MT::con("std::I64"))),
        ] {
            let wrapper = MT::con("Wrapper");
            shapes.insert(
                wrapper.clone(),
                TypeShape::Record(vec![("field".into(), field)]),
            );
            assert!(!zip_map_element(&shapes, &wrapper));
        }
        assert!(!zip_map_element(&shapes, &MT::unit()));
    }

    #[test]
    fn functions_created_after_the_analysis_snapshot_remain_unproved() {
        let integer = MT::con("std::I64");
        let original = Func {
            name: "original".into(),
            arity: 2,
            locals: vec![integer.clone(), integer.clone()],
            ty: fun2(&integer, &integer, &integer),
            body: Body::Expr(Expr::Local(0)),
        };
        let snapshot = vec![original.clone()];
        let created = snapshot.len();
        let mut current = snapshot.clone();
        current.push(Func {
            name: "created".into(),
            ..original
        });
        for expression in [
            Expr::Func(created),
            Expr::Apply(
                Box::new(Expr::Func(created)),
                vec![Expr::Const(Value::I64(1))],
            ),
            Expr::Call(
                created,
                vec![Expr::Const(Value::I64(1)), Expr::Const(Value::I64(2))],
            ),
        ] {
            assert_eq!(Behaviors::new(&snapshot).expr(&expression), None);
            assert_eq!(Behaviors::new(&current).expr(&expression), none());
        }
        assert!(fn_value(&snapshot, &Expr::Func(created), 2).is_none());
        assert!(fn_value(&current, &Expr::Func(created), 2).is_some());
        assert!(!closure(&snapshot, &Expr::Func(created)));
        assert!(closure(&current, &Expr::Func(created)));
    }

    #[test]
    fn f64_lane_proofs_respect_sizes_and_numeric_rules() {
        let f64 = MT::con("std::F64");
        let i64 = MT::con("std::I64");
        let vector = |n, t: MT| MT::Con("std::Vec".into(), vec![MT::Nat(n), t]);
        let unary = |a, b| MT::Fun(Box::new(a), Box::new(b));
        assert_eq!(
            prim("int.to-float", &unary(i64.clone(), f64.clone()), &[]),
            none()
        );
        let limit = (u32::MAX as u64 - 8) / 8;
        assert_eq!(
            prim(
                "simd.splat",
                &unary(f64.clone(), vector(limit, f64.clone())),
                &[]
            ),
            none()
        );
        assert_eq!(
            prim(
                "simd.splat",
                &unary(f64.clone(), vector(limit + 1, f64.clone())),
                &[]
            ),
            None
        );
        assert_eq!(
            prim(
                "simd.splat",
                &unary(i64.clone(), vector(4, i64.clone())),
                &[]
            ),
            None
        );
        for symbol in [
            "simd.add", "simd.sub", "simd.mul", "simd.div", "simd.min", "simd.max",
        ] {
            let v = vector(4, f64.clone());
            assert_eq!(
                prim(symbol, &unary(v.clone(), unary(v.clone(), v)), &[]),
                none()
            );
        }
        let integer = vector(4, i64.clone());
        assert_eq!(
            prim(
                "simd.div",
                &unary(integer.clone(), unary(integer.clone(), integer)),
                &[]
            ),
            None
        );
        assert_eq!(
            prim("simd.sum", &unary(vector(0, f64.clone()), f64), &[]),
            none()
        );
    }
}
