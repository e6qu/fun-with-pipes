//! Keep a record returned inside another record as separate values.
//!
//! `let (value, next) = draw state` often has a branch per case, each building
//! `(value, { ... })`. The outer record is only read field by field, but its
//! inner record would be allocated in every branch. When every branch shows
//! its fields, bind one flat record instead, and rebuild the inner record only
//! where it is used whole. Existing scalar replacement and loop-state slots
//! then remove both. Fields are still computed once and in their order.

use super::{only_fields, size, substitute, uses, Opt, MAX_BODY, ROUNDS};
use crate::ir::*;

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
pub(super) fn observable(prog: &Program, t: &MT) -> bool {
    crate::resource::observable_type(&prog.funcs, &prog.shapes, t)
        || crate::resource::may_hold_resource(&prog.shapes, t)
        || crate::resource::contains_channel(&prog.shapes, t)
}

struct Split<'a> {
    prog: &'a Program,
    locals: Vec<MT>,
    changed: bool,
}

/// `e` with `f` applied to each direct subexpression, in evaluation order.
pub(super) fn map(e: Expr, f: &mut dyn FnMut(Expr) -> Expr) -> Expr {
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

fn is_local(e: &Expr, l: Local) -> bool {
    matches!(e, Expr::Local(x) if *x == l)
}

/// A read that can be repeated: a local, or a field of one.
pub(super) fn readable(e: &Expr) -> bool {
    match e {
        Expr::Local(_) => true,
        Expr::Field(r, _) => matches!(**r, Expr::Local(_)),
        _ => false,
    }
}

/// Every result `e` can give, after its bindings and choices.
pub(super) fn results<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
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

/// `e` whose results, all shown records, become flat records.
fn flatten(e: Expr, parts: &[Part]) -> Expr {
    match e {
        Expr::Let(l, v, b) => Expr::Let(l, v, Box::new(flatten(*b, parts))),
        Expr::Trace(span, b) => Expr::Trace(span, Box::new(flatten(*b, parts))),
        Expr::Match(s, arms) => Expr::Match(
            s,
            arms.into_iter()
                .map(|(p, b)| (p, flatten(b, parts)))
                .collect(),
        ),
        Expr::Record(fields) => {
            let mut flat = Vec::new();
            for (field, part) in fields.into_iter().zip(parts) {
                match (part.width, field) {
                    (None, field) => flat.push(field),
                    (Some(_), Expr::Record(inner)) => flat.extend(inner),
                    (Some(n), read) => {
                        flat.extend((0..n).map(|k| Expr::Field(Box::new(read.clone()), k)))
                    }
                }
            }
            Expr::Record(flat)
        }
        _ => unreachable!("every result was checked to be a record"),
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
        self.locals.push(MT::Record(fields));
        Expr::Let(
            flat,
            Box::new(flatten(*v, &parts)),
            Box::new(redirect(*b, l, flat, &parts)),
        )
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
        for e in found {
            match e {
                Expr::Record(xs) if xs.len() == fields.len() => records.push(xs),
                _ => return None,
            }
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
                }) && records.iter().any(|xs| matches!(xs[i], Expr::Record(_)))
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
    let mut done = Vec::new();
    let program: &Program = prog;
    for (id, f) in program.funcs.iter().enumerate() {
        let Body::Expr(body) = &f.body else { continue };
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
            locals: f.locals.clone(),
            changed: false,
        };
        let step = f.arity == 1
            && record_fields(&program.shapes, &f.locals[0]).is_some()
            && matches!(f.ty.params(1).1, MT::Con(name, _) if name == "std::Step");
        let mut body = split.expr(body.clone());
        if !split.changed && !step {
            continue;
        }
        // Remove the rebuilt records that are only read by field. No budget:
        // this must not inline or duplicate anything else.
        let mut o = Opt {
            funcs: &program.funcs,
            shapes: &program.shapes,
            current: id,
            locals: split.locals,
            budget: 0,
            resource_locals: Vec::new(),
            exposed: None,
        };
        if split.changed {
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
        let mut split = Split {
            prog: &prog,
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
