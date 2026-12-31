//! Keep a record returned inside another record as separate values.
//!
//! `let (value, next) = draw state` often has a branch per case, each building
//! `(value, { ... })`. The outer record is only read field by field, but its
//! inner record would be allocated in every branch. When every branch shows
//! its fields, or is a loop whose `Stop` does, bind one flat record instead,
//! and rebuild the inner record only where it is used whole. Existing scalar
//! replacement and loop-state slots then remove both. Fields are still
//! computed once and in their order.

use super::{only_fields, size, substitute, uses, Opt, MAX_BODY, ROUNDS};
use crate::ir::*;
use std::collections::HashMap;

/// Most fields of the flat record: the widest record returned as a C struct.
const MAX_FLAT: usize = 8;

/// Where one field of the original record is in the flat one: its offset, and
/// its number of fields when it is itself split.
#[derive(Clone, Copy)]
struct Part {
    offset: u32,
    width: Option<u32>,
}

/// Whether releasing a value of type `t` can be observed.
pub(crate) fn observable(prog: &Program, t: &MT) -> bool {
    crate::resource::observable_type(&prog.funcs, &prog.shapes, t)
        || crate::resource::may_hold_resource(&prog.shapes, t)
        || crate::resource::contains_channel(&prog.shapes, t)
}

/// A loop, its step and the width of each result field that is a record.
type LoopKey = (FuncId, FuncId, Vec<Option<u32>>);

/// Loops made for flat results, over every function of one round.
#[derive(Default)]
struct Loops {
    made: Vec<Func>,
    shapes: Vec<(MT, TypeShape)>,
    /// The new loop and step for each one already split.
    known: HashMap<LoopKey, (FuncId, FuncId)>,
}

struct Split<'a> {
    prog: &'a Program,
    loops: &'a mut Loops,
    locals: Vec<MT>,
    changed: bool,
}

/// The `Stop` payloads of the direct loop `e` calls, when all are records.
fn stops<'p>(prog: &'p Program, e: &Expr) -> Option<Vec<&'p Vec<Expr>>> {
    let Expr::Call(prim, args) = e else {
        return None;
    };
    let [Expr::Func(step), _] = args.as_slice() else {
        return None;
    };
    if !matches!(&prog.funcs.get(*prim)?.body, Body::Prim(s) if s == "loop") {
        return None;
    }
    let step = prog.funcs.get(*step)?;
    let Body::Expr(body) = &step.body else {
        return None;
    };
    if step.arity != 1 || size(body) > MAX_BODY {
        return None;
    }
    let mut found = Vec::new();
    results(body, &mut found);
    let mut records = Vec::new();
    for e in found {
        match e {
            Expr::Construct(0, xs) if xs.len() == 1 => {}
            Expr::Construct(1, xs) => match xs.as_slice() {
                [Expr::Record(fields)] => records.push(fields),
                _ => return None,
            },
            _ => return None,
        }
    }
    (!records.is_empty()).then_some(records)
}

/// A call that never returns.
pub(super) fn trap(prog: &Program, e: &Expr) -> bool {
    matches!(e, Expr::Call(id, _)
        if matches!(prog.funcs.get(*id).map(|f| &f.body), Some(Body::Prim(s)) if s == "prim.trap"))
}

/// The fields of a shown record in their flat layout.
fn flat_fields(fields: Vec<Expr>, parts: &[Part]) -> Vec<Expr> {
    let mut flat = Vec::new();
    for (field, part) in fields.into_iter().zip(parts) {
        match (part.width, field) {
            (None, field) => flat.push(field),
            (Some(_), Expr::Record(inner)) => flat.extend(inner),
            (Some(n), read) => flat.extend((0..n).map(|k| Expr::Field(Box::new(read.clone()), k))),
        }
    }
    flat
}

/// A loop step whose `Stop` gives the flat layout.
fn flat_stops(e: Expr, parts: &[Part]) -> Expr {
    match e {
        Expr::Let(l, v, b) => Expr::Let(l, v, Box::new(flat_stops(*b, parts))),
        Expr::Trace(span, b) => Expr::Trace(span, Box::new(flat_stops(*b, parts))),
        Expr::Match(s, arms) => Expr::Match(
            s,
            arms.into_iter()
                .map(|(p, b)| (p, flat_stops(b, parts)))
                .collect(),
        ),
        Expr::Construct(1, mut xs) => match xs.pop() {
            Some(Expr::Record(fields)) => {
                Expr::Construct(1, vec![Expr::Record(flat_fields(fields, parts))])
            }
            _ => unreachable!("every Stop was checked to hold a record"),
        },
        e => e,
    }
}

/// `e` with `f` applied to each direct subexpression, in evaluation order.
pub(crate) fn map(e: Expr, f: &mut dyn FnMut(Expr) -> Expr) -> Expr {
    fn boxed(e: Expr, f: &mut dyn FnMut(Expr) -> Expr) -> Box<Expr> {
        Box::new(f(e))
    }
    match e {
        Expr::Local(_) | Expr::Const(_) | Expr::Func(_) => e,
        Expr::Trace(span, b) => Expr::Trace(span, boxed(*b, f)),
        Expr::Call(id, a) => Expr::Call(id, a.into_iter().map(f).collect()),
        Expr::Apply(g, a) => {
            let g = boxed(*g, f);
            Expr::Apply(g, a.into_iter().map(f).collect())
        }
        Expr::Construct(tag, a) => Expr::Construct(tag, a.into_iter().map(f).collect()),
        Expr::Record(a) => Expr::Record(a.into_iter().map(f).collect()),
        Expr::Field(r, i) => Expr::Field(boxed(*r, f), i),
        Expr::SetFields(r, s) => {
            let r = boxed(*r, f);
            Expr::SetFields(r, s.into_iter().map(|(i, x)| (i, f(x))).collect())
        }
        Expr::Let(l, v, b) => {
            let v = boxed(*v, f);
            Expr::Let(l, v, boxed(*b, f))
        }
        Expr::BorrowGlobal(l, id, b) => Expr::BorrowGlobal(l, id, boxed(*b, f)),
        Expr::ResourceRegion {
            parameters,
            bindings,
            body,
        } => Expr::ResourceRegion {
            parameters,
            bindings,
            body: boxed(*body, f),
        },
        Expr::Match(s, arms) => {
            let s = boxed(*s, f);
            Expr::Match(s, arms.into_iter().map(|(p, b)| (p, f(b))).collect())
        }
        Expr::Dup(l, b) => Expr::Dup(l, boxed(*b, f)),
        Expr::Drop(l, b) => Expr::Drop(l, boxed(*b, f)),
    }
}

/// Whether `f` holds for `e` or any expression inside it. Passes ask this
/// before copying a body, since most functions have nothing for them to change.
pub(crate) fn any(e: &Expr, f: &dyn Fn(&Expr) -> bool) -> bool {
    let all = |xs: &[Expr]| xs.iter().any(|x| any(x, f));
    f(e) || match e {
        Expr::Local(_) | Expr::Const(_) | Expr::Func(_) => false,
        Expr::Trace(_, b)
        | Expr::Dup(_, b)
        | Expr::Drop(_, b)
        | Expr::BorrowGlobal(_, _, b)
        | Expr::ResourceRegion { body: b, .. }
        | Expr::Field(b, _) => any(b, f),
        Expr::Call(_, a) | Expr::Construct(_, a) | Expr::Record(a) => all(a),
        Expr::Apply(g, a) => any(g, f) || all(a),
        Expr::SetFields(r, s) => any(r, f) || s.iter().any(|(_, x)| any(x, f)),
        Expr::Let(_, v, b) => any(v, f) || any(b, f),
        Expr::Match(s, arms) => any(s, f) || arms.iter().any(|(_, b)| any(b, f)),
    }
}

/// Whether a result of `e` shows a record inside a record, or is a loop's.
/// Only such a value can be split; this needs no type lookup.
fn shows_nested(prog: &Program, e: &Expr) -> bool {
    match e {
        Expr::Let(_, _, b) | Expr::Trace(_, b) => shows_nested(prog, b),
        Expr::Match(_, arms) => arms.iter().any(|(_, b)| shows_nested(prog, b)),
        Expr::Record(xs) => xs.iter().any(|x| matches!(x, Expr::Record(_))),
        Expr::Call(id, args) => {
            matches!(args.as_slice(), [Expr::Func(_), _])
                && matches!(&prog.funcs[*id].body, Body::Prim(s) if s == "loop")
        }
        _ => false,
    }
}

fn is_local(e: &Expr, l: Local) -> bool {
    matches!(e, Expr::Local(x) if *x == l)
}

/// A read that can be repeated: a local, or a field of one.
pub(crate) fn readable(e: &Expr) -> bool {
    match e {
        Expr::Local(_) => true,
        Expr::Field(r, _) => matches!(**r, Expr::Local(_)),
        _ => false,
    }
}

/// Every result `e` can give, after its bindings and choices.
pub(crate) fn results<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
    match e {
        Expr::Let(_, _, b) | Expr::Trace(_, b) => results(b, out),
        Expr::Match(_, arms) => arms.iter().for_each(|(_, b)| results(b, out)),
        _ => out.push(e),
    }
}

/// How often field `i` of local `l` is used as a whole record.
fn whole_uses(e: &Expr, l: Local, i: u32) -> usize {
    match e {
        Expr::Field(r, _) if matches!(&**r, Expr::Field(q, _) if is_local(q, l)) => 0,
        Expr::Field(r, j) if is_local(r, l) => (*j == i) as usize,
        Expr::Local(_) | Expr::Const(_) | Expr::Func(_) => 0,
        Expr::Trace(_, b)
        | Expr::Dup(_, b)
        | Expr::Drop(_, b)
        | Expr::BorrowGlobal(_, _, b)
        | Expr::ResourceRegion { body: b, .. }
        | Expr::Field(b, _) => whole_uses(b, l, i),
        Expr::Call(_, a) | Expr::Construct(_, a) | Expr::Record(a) => {
            a.iter().map(|x| whole_uses(x, l, i)).sum()
        }
        Expr::Apply(f, a) => {
            whole_uses(f, l, i) + a.iter().map(|x| whole_uses(x, l, i)).sum::<usize>()
        }
        Expr::SetFields(r, s) => {
            whole_uses(r, l, i) + s.iter().map(|(_, x)| whole_uses(x, l, i)).sum::<usize>()
        }
        Expr::Let(_, v, b) => whole_uses(v, l, i) + whole_uses(b, l, i),
        Expr::Match(s, arms) => {
            whole_uses(s, l, i) + arms.iter().map(|(_, b)| whole_uses(b, l, i)).sum::<usize>()
        }
    }
}

/// `e` reading the fields of `l` from the flat record `flat`.
fn redirect(e: Expr, l: Local, flat: Local, parts: &[Part]) -> Expr {
    let read = |offset: u32| Expr::Field(Box::new(Expr::Local(flat)), offset);
    if let Expr::Field(r, k) = &e {
        if let Expr::Field(q, j) = &**r {
            let part = parts.get(*j as usize);
            if let Some(Part {
                offset,
                width: Some(_),
            }) = part.filter(|_| is_local(q, l))
            {
                return read(offset + k);
            }
        }
        if is_local(r, l) {
            let part = parts[*k as usize];
            return match part.width {
                None => read(part.offset),
                Some(n) => Expr::Record((0..n).map(|k| read(part.offset + k)).collect()),
            };
        }
    }
    map(e, &mut |x| redirect(x, l, flat, parts))
}

impl Split<'_> {
    fn expr(&mut self, e: Expr) -> Expr {
        let e = map(e, &mut |x| self.expr(x));
        let Expr::Let(l, v, b) = e else { return e };
        let Some((parts, fields)) = self.parts(l, &v, &b) else {
            return Expr::Let(l, v, b);
        };
        self.changed = true;
        let flat = self.locals.len() as Local;
        let ty = MT::Record(fields);
        self.locals.push(ty.clone());
        let whole = self.locals[l as usize].clone();
        Expr::Let(
            flat,
            Box::new(self.flatten(*v, &parts, &whole, &ty)),
            Box::new(redirect(*b, l, flat, &parts)),
        )
    }

    /// `e`, a value of type `whole`, whose results become records of type `flat`.
    fn flatten(&mut self, e: Expr, parts: &[Part], whole: &MT, flat: &MT) -> Expr {
        match e {
            Expr::Let(l, v, b) => Expr::Let(l, v, Box::new(self.flatten(*b, parts, whole, flat))),
            Expr::Trace(span, b) => {
                Expr::Trace(span, Box::new(self.flatten(*b, parts, whole, flat)))
            }
            Expr::Match(s, arms) => Expr::Match(
                s,
                arms.into_iter()
                    .map(|(p, b)| (p, self.flatten(b, parts, whole, flat)))
                    .collect(),
            ),
            Expr::Record(fields) => Expr::Record(flat_fields(fields, parts)),
            // Nothing after a trap runs; reading its result keeps the types.
            e if trap(self.prog, &e) => {
                let l = self.locals.len() as Local;
                self.locals.push(whole.clone());
                let fields = (0..parts.len() as u32)
                    .map(|i| Expr::Field(Box::new(Expr::Local(l)), i))
                    .collect();
                let fields = Expr::Record(flat_fields(fields, parts));
                Expr::Let(l, Box::new(e), Box::new(fields))
            }
            Expr::Call(prim, mut args) => {
                let Expr::Func(step) = args[0] else {
                    unreachable!("every result was checked")
                };
                let (prim, step) = self.flat_loop(prim, step, parts, flat);
                args[0] = Expr::Func(step);
                Expr::Call(prim, args)
            }
            _ => unreachable!("every result was checked"),
        }
    }

    /// The loop `prim` and its `step`, giving a record of type `flat`.
    fn flat_loop(
        &mut self,
        prim: FuncId,
        step: FuncId,
        parts: &[Part],
        flat: &MT,
    ) -> (FuncId, FuncId) {
        let key = (
            prim,
            step,
            parts.iter().map(|p| p.width).collect::<Vec<_>>(),
        );
        if let Some(known) = self.loops.known.get(&key) {
            return *known;
        }
        let f = &self.prog.funcs[step];
        let Body::Expr(body) = &f.body else {
            unreachable!("the step was checked")
        };
        let state = f.locals[0].clone();
        let result = MT::Con("std::Step".into(), vec![state.clone(), flat.clone()]);
        self.loops.shapes.push((
            result.clone(),
            TypeShape::Adt(vec![
                ("Again".into(), vec![state.clone()]),
                ("Stop".into(), vec![flat.clone()]),
            ]),
        ));
        let step_type = MT::Fun(Box::new(state.clone()), Box::new(result));
        let base = self.prog.funcs.len() + self.loops.made.len();
        self.loops.made.push(Func {
            name: format!("{}-flat", f.name),
            arity: 1,
            locals: f.locals.clone(),
            ty: step_type.clone(),
            body: Body::Expr(flat_stops(body.clone(), parts)),
        });
        self.loops.made.push(Func {
            name: self.prog.funcs[prim].name.clone(),
            arity: 2,
            locals: vec![step_type.clone(), state.clone()],
            ty: MT::Fun(
                Box::new(step_type),
                Box::new(MT::Fun(Box::new(state), Box::new(flat.clone()))),
            ),
            body: Body::Prim("loop".into()),
        });
        self.loops.known.insert(key, (base + 1, base));
        (base + 1, base)
    }

    /// The flat layout of local `l`, when splitting it is possible and removes
    /// at least one inner record.
    #[allow(clippy::type_complexity)]
    fn parts(&self, l: Local, v: &Expr, b: &Expr) -> Option<(Vec<Part>, Vec<(String, MT)>)> {
        let shapes = &self.prog.shapes;
        let ty = &self.locals[l as usize];
        let fields = record_fields(shapes, ty)?;
        // One-field records include SIMD vectors, which have their own layout.
        let inner = |t: &MT| {
            record_fields(shapes, t)
                .filter(|fs| fs.len() > 1)
                .map(|fs| fs.to_vec())
        };
        if !fields.iter().any(|(_, t)| inner(t).is_some()) {
            return None;
        }
        let mut found = Vec::new();
        results(v, &mut found);
        let mut records = Vec::new();
        let mut from_loop = false;
        for e in found {
            match e {
                Expr::Record(xs) => records.push(xs),
                e if trap(self.prog, e) => {}
                e => {
                    records.extend(stops(self.prog, e)?);
                    from_loop = true;
                }
            }
        }
        if records.iter().any(|xs| xs.len() != fields.len()) {
            return None;
        }
        let mut parts = Vec::new();
        let mut types = Vec::new();
        let mut split = false;
        for (i, (_, t)) in fields.iter().enumerate() {
            let offset = types.len() as u32;
            let nested = inner(t).filter(|fs| {
                records.iter().all(|xs| match &xs[i] {
                    Expr::Record(ys) => ys.len() == fs.len(),
                    other => readable(other),
                }) && (from_loop || records.iter().any(|xs| matches!(xs[i], Expr::Record(_))))
                    && whole_uses(b, l, i as u32) <= 1
            });
            split |= nested.is_some();
            let width = nested.as_ref().map(|fs| fs.len() as u32);
            types.extend(nested.map_or_else(
                || vec![t.clone()],
                |fs| fs.into_iter().map(|(_, t)| t).collect(),
            ));
            parts.push(Part { offset, width });
        }
        // Releasing a resource is observable, so its owner keeps its layout.
        if !split
            || types.len() > MAX_FLAT
            // A loop returns only values without owners as separate fields.
            || (from_loop && types.iter().any(|t| crate::rc::needs_rc(shapes, t)))
            || !only_fields(b, l)
            || crate::resource::anchored(b, l)
            || observable(self.prog, ty)
        {
            return None;
        }
        let types = types
            .into_iter()
            .enumerate()
            .map(|(i, t)| (i.to_string(), t))
            .collect();
        Some((parts, types))
    }
}

/// Whether local `l` is read by field, except for at most one use of the whole
/// record in each `Stop` the loop step `e` can give.
fn whole_only_in_stop(e: &Expr, l: Local) -> bool {
    match e {
        Expr::Let(_, v, b) => only_fields(v, l) && whole_only_in_stop(b, l),
        Expr::Trace(_, b) => whole_only_in_stop(b, l),
        Expr::Match(s, arms) => {
            only_fields(s, l) && arms.iter().all(|(_, b)| whole_only_in_stop(b, l))
        }
        Expr::Construct(1, xs) => xs.iter().map(|x| uses(x, l)).sum::<usize>() <= 1,
        _ => only_fields(e, l),
    }
}

/// In a loop step, read a record in the state from the state itself when only
/// the final `Stop` needs it whole. A local for it would be built from the
/// state's separate fields in every iteration.
fn read_state(e: Expr, shapes: &Shapes, plain: &dyn Fn(&MT) -> bool, locals: &[MT]) -> Expr {
    let next = |e: Expr| read_state(e, shapes, plain, locals);
    match e {
        Expr::Let(l, v, b) => {
            let ty = &locals[l as usize];
            let from_state = matches!(&*v, Expr::Field(r, _) if is_local(r, 0));
            if from_state
                && record_fields(shapes, ty).is_some_and(|fs| (2..=MAX_FLAT).contains(&fs.len()))
                && !only_fields(&b, l)
                && whole_only_in_stop(&b, l)
                && plain(ty)
                && !crate::resource::anchored(&b, l)
            {
                let mut s: Vec<Option<Expr>> = vec![None; locals.len()];
                s[l as usize] = Some(*v);
                return next(substitute(&b, &s));
            }
            Expr::Let(l, v, Box::new(next(*b)))
        }
        Expr::Trace(span, b) => Expr::Trace(span, Box::new(next(*b))),
        Expr::Match(s, arms) => {
            Expr::Match(s, arms.into_iter().map(|(p, b)| (p, next(b))).collect())
        }
        e => e,
    }
}

/// Split nested records in every function that binds one.
pub fn split(prog: &mut Program) {
    // The steps made for flat results are functions of the next round.
    let mut first = 0;
    while first < prog.funcs.len() {
        let count = prog.funcs.len();
        round(prog, first);
        first = count;
    }
}

/// Split the functions from `first` on. Those made by an earlier round need
/// their rebuilt records removed even when nothing else is split.
fn round(prog: &mut Program, first: usize) {
    let mut found = Vec::new();
    let mut loops = Loops::default();
    let program: &Program = prog;
    for (id, f) in program.funcs.iter().enumerate().skip(first) {
        let Body::Expr(body) = &f.body else { continue };
        let step = f.arity == 1
            && matches!(&f.ty, MT::Fun(_, r) if matches!(&**r, MT::Con(name, _) if name == "std::Step"));
        let binds = |e: &Expr| matches!(e, Expr::Let(_, v, _) if shows_nested(program, v));
        if first == 0 && !step && !any(body, &binds) {
            continue;
        }
        let nested = |t: &MT| {
            record_fields(&program.shapes, t).is_some_and(|fs| {
                fs.iter()
                    .any(|(_, t)| record_fields(&program.shapes, t).is_some_and(|fs| fs.len() > 1))
            })
        };
        if !f.locals.iter().any(nested) || size(body) > MAX_BODY {
            continue;
        }
        let mut split = Split {
            prog: program,
            loops: &mut loops,
            locals: f.locals.clone(),
            changed: first > 0,
        };
        let step = step && record_fields(&program.shapes, &f.locals[0]).is_some();
        let body = split.expr(body.clone());
        if split.changed || step {
            found.push((id, body, split.locals, split.changed, step));
        }
    }
    // The new bodies call the new loops, so add those before simplifying.
    let Loops { made, shapes, .. } = loops;
    prog.funcs.extend(made);
    for (ty, shape) in shapes {
        prog.shapes.entry(ty).or_insert(shape);
    }
    let program: &Program = prog;
    let mut done = Vec::new();
    for (id, mut body, locals, changed, step) in found {
        // Remove the rebuilt records that are only read by field. No budget:
        // this must not inline or duplicate anything else.
        let mut o = Opt {
            funcs: &program.funcs,
            shapes: &program.shapes,
            current: id,
            locals,
            budget: 0,
            resource_locals: Vec::new(),
            exposed: None,
        };
        if changed {
            for _ in 0..ROUNDS {
                body = o.expr(body, 0);
            }
        }
        if step {
            let plain = |t: &MT| !observable(program, t);
            body = read_state(body, &program.shapes, &plain, &o.locals);
        }
        done.push((id, body, o.locals));
    }
    for (id, body, locals) in done {
        prog.funcs[id].body = Body::Expr(body);
        prog.funcs[id].locals = locals;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(n: i64) -> Expr {
        Expr::Const(crate::value::Value::I64(n))
    }

    fn field(l: Local, i: u32) -> Expr {
        Expr::Field(Box::new(Expr::Local(l)), i)
    }

    fn pair(a: MT, b: MT) -> MT {
        MT::Record(vec![("0".into(), a), ("1".into(), b)])
    }

    /// `let 1 = match 0 { _ -> (3, (4, 5)), _ -> other } in body`, split.
    fn run(other: Expr, body: Expr) -> (bool, Expr) {
        let int = MT::con("std::I64");
        let inner = pair(int.clone(), int.clone());
        let prog = Program::default();
        let mut loops = Loops::default();
        let mut split = Split {
            prog: &prog,
            loops: &mut loops,
            locals: vec![inner.clone(), pair(int, inner)],
            changed: false,
        };
        let shown = Expr::Record(vec![number(3), Expr::Record(vec![number(4), number(5)])]);
        let choice = Expr::Match(
            Box::new(field(0, 0)),
            vec![
                (Pat::Lit(crate::value::Value::I64(0)), shown),
                (Pat::Wild, other),
            ],
        );
        let e = split.expr(Expr::Let(1, Box::new(choice), Box::new(body)));
        (split.changed, e)
    }

    #[test]
    fn a_nested_record_becomes_fields_of_one_flat_record() {
        let other = Expr::Record(vec![number(6), Expr::Local(0)]);
        let (changed, e) = run(other, Expr::Field(Box::new(field(1, 1)), 1));
        assert!(changed);
        let Expr::Let(2, value, body) = e else {
            panic!("expected the flat local")
        };
        assert!(matches!(&*body, Expr::Field(r, 2) if is_local(r, 2)));
        let mut found = Vec::new();
        results(&value, &mut found);
        assert_eq!(found.len(), 2);
        assert!(found
            .iter()
            .all(|e| matches!(e, Expr::Record(xs) if xs.len() == 3)));
    }

    #[test]
    fn a_state_record_needed_whole_only_by_stop_is_read_from_the_state() {
        let int = MT::con("std::I64");
        let inner = pair(int.clone(), int.clone());
        let locals = vec![pair(int, inner.clone()), inner];
        let shapes = Shapes::new();
        let step = |again: Expr| {
            let choice = Expr::Match(
                Box::new(field(0, 0)),
                vec![
                    (
                        Pat::Lit(crate::value::Value::I64(0)),
                        Expr::Construct(1, vec![Expr::Local(1)]),
                    ),
                    (Pat::Wild, Expr::Construct(0, vec![again])),
                ],
            );
            let e = Expr::Let(1, Box::new(field(0, 1)), Box::new(choice));
            read_state(e, &shapes, &|_| true, &locals)
        };
        let split = Expr::Record(vec![
            field(1, 0),
            Expr::Record(vec![field(1, 1), number(2)]),
        ]);
        assert!(matches!(step(split), Expr::Match(..)));
        let whole = Expr::Record(vec![number(1), Expr::Local(1)]);
        assert!(matches!(step(whole), Expr::Let(1, ..)));
    }

    #[test]
    fn an_unknown_result_or_a_second_whole_use_keeps_the_record() {
        let whole = || field(1, 1);
        assert!(!run(Expr::Local(1), whole()).0);
        let other = || Expr::Record(vec![number(6), Expr::Local(0)]);
        assert!(run(other(), whole()).0);
        assert!(!run(other(), Expr::Record(vec![whole(), whole()])).0);
        assert!(!run(other(), Expr::Local(1)).0);
    }
}
