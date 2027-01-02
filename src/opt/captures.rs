//! Carry the values a loop's step captures in the loop's own state.
//!
//! `loop (step limit) start` calls a closure for every iteration, and that
//! path allocates each step result. A step without captures runs as a direct
//! loop with its state in locals. So `(limit, state...)` becomes the state,
//! each `Again` passes `limit` on unchanged, and `Stop` is the same.

use super::nested::{any, map, readable, results, trap};
use super::{size, MAX_BODY};
use crate::ir::*;
use crate::resource::{
    contains_channel, contains_resource, has_observable_captures, may_hold_resource,
};
use std::cell::OnceCell;
use std::collections::HashMap;

/// Most fields of the new state. A direct loop keeps each in a C variable, so the
/// limit is not that of a record passed as a C struct. Above it, every iteration
/// builds a record for the original state and retains the captured owners.
const MAX_STATE: usize = 16;

/// The step without captures, and how it stores the original state.
#[derive(Clone)]
struct Closed {
    prim: FuncId,
    step: FuncId,
    /// The state's number of fields, when they are fields of the new state.
    spread: Option<u32>,
    state: MT,
}

fn read(l: Local, i: u32) -> Expr {
    Expr::Field(Box::new(Expr::Local(l)), i)
}

/// The step's body over the new state, which is local 0.
struct Rewrite {
    captures: u32,
    spread: Option<u32>,
    state: MT,
    locals: Vec<MT>,
}

impl Rewrite {
    fn whole(&self) -> Expr {
        match self.spread {
            None => read(0, self.captures),
            Some(n) => Expr::Record((0..n).map(|j| read(0, self.captures + j)).collect()),
        }
    }

    fn pattern(&self, p: Pat) -> Pat {
        match p {
            Pat::Bind(l) => Pat::Bind(l - self.captures),
            Pat::Construct(tag, ps) => {
                Pat::Construct(tag, ps.into_iter().map(|p| self.pattern(p)).collect())
            }
            Pat::Record(ps) => Pat::Record(ps.into_iter().map(|p| self.pattern(p)).collect()),
            Pat::Wild | Pat::Lit(_) => p,
        }
    }

    /// Renumber locals, and read captures and the original state from local 0.
    fn locals(&self, e: Expr) -> Expr {
        match e {
            Expr::Local(l) if l < self.captures => read(0, l),
            Expr::Local(l) if l == self.captures => self.whole(),
            Expr::Local(l) => Expr::Local(l - self.captures),
            Expr::Field(r, j)
                if self.spread.is_some() && matches!(*r, Expr::Local(l) if l == self.captures) =>
            {
                read(0, self.captures + j)
            }
            Expr::Let(l, v, b) => Expr::Let(
                l - self.captures,
                Box::new(self.locals(*v)),
                Box::new(self.locals(*b)),
            ),
            Expr::Match(s, arms) => Expr::Match(
                Box::new(self.locals(*s)),
                arms.into_iter()
                    .map(|(p, b)| (self.pattern(p), self.locals(b)))
                    .collect(),
            ),
            e => map(e, &mut |x| self.locals(x)),
        }
    }

    /// Pass the captures on in every `Again`.
    fn again(&mut self, e: Expr) -> Expr {
        match e {
            Expr::Let(l, v, b) => Expr::Let(l, v, Box::new(self.again(*b))),
            Expr::Trace(span, b) => Expr::Trace(span, Box::new(self.again(*b))),
            Expr::Match(s, arms) => Expr::Match(
                s,
                arms.into_iter().map(|(p, b)| (p, self.again(b))).collect(),
            ),
            Expr::Construct(0, mut xs) => {
                let next = xs.pop().expect("Again holds the next state");
                let kept = (0..self.captures).map(|i| read(0, i)).collect();
                let l = self.locals.len() as Local;
                let (state, bound) = extend(kept, next, self.spread, l);
                let e = Expr::Construct(0, vec![state]);
                match bound {
                    None => e,
                    Some(value) => {
                        self.locals.push(self.state.clone());
                        Expr::Let(l, Box::new(value), Box::new(e))
                    }
                }
            }
            e => e,
        }
    }

    /// Read the captures before anything else. The state is then released once
    /// its own fields are read. A capture read later would keep all of it, and a
    /// collection inside one of its records would be copied when it changes.
    fn captures_first(&mut self, types: &[MT], e: Expr) -> Expr {
        fn named(e: Expr, first: Local, captures: u32) -> Expr {
            match &e {
                Expr::Field(r, i) if *i < captures && matches!(**r, Expr::Local(0)) => {
                    Expr::Local(first + i)
                }
                _ => map(e, &mut |x| named(x, first, captures)),
            }
        }
        let first = self.locals.len() as Local;
        self.locals.extend_from_slice(types);
        let body = named(e, first, self.captures);
        (0..self.captures).rev().fold(body, |body, i| {
            Expr::Let(first + i, Box::new(read(0, i)), Box::new(body))
        })
    }
}

/// The new state from the captures and an original state, which is bound to
/// `local` first when its fields cannot be read in place.
fn extend(
    mut fields: Vec<Expr>,
    state: Expr,
    spread: Option<u32>,
    local: Local,
) -> (Expr, Option<Expr>) {
    let mut bound = None;
    match (spread, state) {
        (None, state) => fields.push(state),
        (Some(_), Expr::Record(xs)) => fields.extend(xs),
        (Some(n), state) => {
            let base = if readable(&state) {
                state
            } else {
                bound = Some(state);
                Expr::Local(local)
            };
            fields.extend((0..n).map(|j| Expr::Field(Box::new(base.clone()), j)));
        }
    }
    (Expr::Record(fields), bound)
}

/// Bodies whose locals this pass may renumber.
fn plain_body(e: &Expr) -> bool {
    match e {
        Expr::ResourceRegion { .. } | Expr::Dup(..) | Expr::Drop(..) | Expr::BorrowGlobal(..) => {
            false
        }
        Expr::Local(_) | Expr::Const(_) | Expr::Func(_) => true,
        Expr::Trace(_, b) | Expr::Field(b, _) => plain_body(b),
        Expr::Call(_, a) | Expr::Construct(_, a) | Expr::Record(a) => a.iter().all(plain_body),
        Expr::Apply(f, a) => plain_body(f) && a.iter().all(plain_body),
        Expr::SetFields(r, s) => plain_body(r) && s.iter().all(|(_, x)| plain_body(x)),
        Expr::Let(_, v, b) => plain_body(v) && plain_body(b),
        Expr::Match(s, arms) => plain_body(s) && arms.iter().all(|(_, b)| plain_body(b)),
    }
}

/// A trap never gives a result, so a step may say that it stops with one. The
/// loop then sees `Again` or `Stop` at every end.
fn stop_traps(prog: &Program, e: Expr, answer: FuncId) -> Expr {
    match e {
        Expr::Let(l, v, b) => Expr::Let(l, v, Box::new(stop_traps(prog, *b, answer))),
        Expr::Trace(span, b) => Expr::Trace(span, Box::new(stop_traps(prog, *b, answer))),
        Expr::Match(s, arms) => Expr::Match(
            s,
            arms.into_iter()
                .map(|(p, b)| (p, stop_traps(prog, b, answer)))
                .collect(),
        ),
        e if trap(prog, &e) => {
            let Expr::Call(_, args) = e else {
                unreachable!()
            };
            Expr::Construct(1, vec![Expr::Call(answer, args)])
        }
        e => e,
    }
}

/// Write `Stop (prim.trap text)` for every `prim.trap text` that ends a step.
fn close_traps(prog: &mut Program) {
    let mut answers: HashMap<MT, FuncId> = HashMap::new();
    for id in 0..prog.funcs.len() {
        let f = &prog.funcs[id];
        let Body::Expr(body) = &f.body else { continue };
        let MT::Con(name, args) = f.ty.after_args(f.arity as usize) else {
            continue;
        };
        let [_, answer] = args.as_slice() else {
            continue;
        };
        if name != "std::Step" {
            continue;
        }
        let mut found = Vec::new();
        results(body, &mut found);
        let Some(Expr::Call(used, _)) = found.into_iter().find(|e| trap(prog, e)) else {
            continue;
        };
        let made = &prog.funcs[*used];
        let MT::Fun(text, _) = &made.ty else { continue };
        let made = Func {
            ty: MT::Fun(text.clone(), Box::new(answer.clone())),
            ..made.clone()
        };
        let body = body.clone();
        let answer = match answers.get(answer) {
            Some(known) => *known,
            None => {
                answers.insert(answer.clone(), prog.funcs.len());
                prog.funcs.push(made);
                prog.funcs.len() - 1
            }
        };
        prog.funcs[id].body = Body::Expr(stop_traps(prog, body, answer));
    }
}

struct Close<'a> {
    prog: &'a Program,
    /// Whether a function may capture an owner whose release is observable. The
    /// answer needs every type of the program, so it is found at the first use.
    observable_captures: &'a OnceCell<bool>,
    made: Vec<Func>,
    shapes: Vec<(MT, TypeShape)>,
    known: HashMap<(FuncId, FuncId), Option<Closed>>,
    changed: bool,
}

impl Close<'_> {
    /// Whether the loop's state may own a value of type `t`: releasing it with
    /// the state must not be observable.
    fn carried(&self, t: &MT) -> bool {
        let shapes = &self.prog.shapes;
        !contains_resource(shapes, t)
            && !contains_channel(shapes, t)
            && !(may_hold_resource(shapes, t)
                && *self
                    .observable_captures
                    .get_or_init(|| has_observable_captures(&self.prog.funcs, shapes)))
    }

    fn step(&mut self, prim: FuncId, h: FuncId, captures: usize) -> Option<Closed> {
        if let Some(known) = self.known.get(&(prim, h)) {
            return known.clone();
        }
        let closed = self.build(prim, h, captures);
        self.known.insert((prim, h), closed.clone());
        closed
    }

    fn build(&mut self, prim: FuncId, h: FuncId, captures: usize) -> Option<Closed> {
        let prog = self.prog;
        let f = prog.funcs.get(h)?;
        let Body::Expr(body) = &f.body else {
            return None;
        };
        if f.arity as usize != captures + 1
            || size(body) > MAX_BODY
            || !plain_body(body)
            || !f.locals[..=captures].iter().all(|t| self.carried(t))
        {
            return None;
        }
        let mut found = Vec::new();
        results(body, &mut found);
        if !found
            .iter()
            .all(|e| matches!(e, Expr::Construct(0 | 1, xs) if xs.len() == 1))
        {
            return None;
        }
        let (_, step_result) = f.ty.params(captures + 1);
        let MT::Con(name, args) = step_result else {
            return None;
        };
        let [state, _] = args.as_slice() else {
            return None;
        };
        if name != "std::Step" {
            return None;
        }
        let state = state.clone();
        let parts = record_fields(&prog.shapes, &state)
            .filter(|fs| fs.len() > 1 && captures + fs.len() <= MAX_STATE);
        let spread = parts.map(|fs| fs.len() as u32);
        let mut types = f.locals[..captures].to_vec();
        match parts {
            Some(fs) => types.extend(fs.iter().map(|(_, t)| t.clone())),
            None => types.push(state.clone()),
        }
        if types.len() > MAX_STATE {
            return None;
        }
        let whole = MT::Record(
            types
                .into_iter()
                .enumerate()
                .map(|(i, t)| (i.to_string(), t))
                .collect(),
        );
        // Ownership lowering needs the fields of every variant type.
        let result = MT::Con(name.clone(), vec![whole.clone(), args[1].clone()]);
        self.shapes.push((
            result.clone(),
            TypeShape::Adt(vec![
                ("Again".into(), vec![whole.clone()]),
                ("Stop".into(), vec![args[1].clone()]),
            ]),
        ));
        let mut locals = vec![whole.clone()];
        locals.extend(f.locals[captures + 1..].iter().cloned());
        let mut rewrite = Rewrite {
            captures: captures as u32,
            spread,
            state: state.clone(),
            locals,
        };
        let body = rewrite.locals(body.clone());
        let mut body = rewrite.again(body);
        let owns = |t: &MT| {
            record_fields(&prog.shapes, t).is_some_and(|fs| fs.len() > 1)
                && crate::rc::needs_rc(&prog.shapes, t)
        };
        if record_fields(&prog.shapes, &state).is_some_and(|fs| fs.iter().any(|(_, t)| owns(t))) {
            body = rewrite.captures_first(&f.locals[..captures], body);
        }
        let step_type = MT::Fun(Box::new(whole.clone()), Box::new(result));
        let answer = prog.funcs[prim].ty.params(2).1.clone();
        let base = prog.funcs.len() + self.made.len();
        self.made.push(Func {
            name: format!("{}-closed", f.name),
            arity: 1,
            locals: rewrite.locals,
            ty: step_type.clone(),
            body: Body::Expr(body),
        });
        self.made.push(Func {
            name: prog.funcs[prim].name.clone(),
            arity: 2,
            locals: vec![step_type.clone(), whole.clone()],
            ty: MT::Fun(
                Box::new(step_type),
                Box::new(MT::Fun(Box::new(whole), Box::new(answer))),
            ),
            body: Body::Prim("loop".into()),
        });
        Some(Closed {
            prim: base + 1,
            step: base,
            spread,
            state,
        })
    }

    fn expr(&mut self, e: Expr, locals: &mut Vec<MT>) -> Expr {
        let e = map(e, &mut |x| self.expr(x, locals));
        let Expr::Call(prim, args) = &e else { return e };
        if !matches!(&self.prog.funcs[*prim].body, Body::Prim(s) if s == "loop") {
            return e;
        }
        let [Expr::Apply(h, captures), _] = args.as_slice() else {
            return e;
        };
        let Expr::Func(h) = **h else { return e };
        if !captures
            .iter()
            .all(|c| matches!(c, Expr::Const(_)) || readable(c))
        {
            return e;
        }
        let Some(closed) = self.step(*prim, h, captures.len()) else {
            return e;
        };
        self.changed = true;
        let kept = captures.clone();
        let Expr::Call(_, mut args) = e else {
            unreachable!()
        };
        let start = args.pop().expect("a loop has a start");
        let l = locals.len() as Local;
        let (state, bound) = extend(kept, start, closed.spread, l);
        let call = Expr::Call(closed.prim, vec![Expr::Func(closed.step), state]);
        match bound {
            None => call,
            Some(value) => {
                locals.push(closed.state);
                Expr::Let(l, Box::new(value), Box::new(call))
            }
        }
    }
}

/// Close every loop step whose captures can be part of the loop's state.
pub fn close(prog: &mut Program) {
    close_traps(prog);
    let mut known = HashMap::new();
    // New steps only have types that the program had before.
    let observable_captures = OnceCell::new();
    // A new step can hold loops that capture values too.
    let mut first = 0;
    while first < prog.funcs.len() {
        let count = prog.funcs.len();
        round(prog, first, &mut known, &observable_captures);
        first = count;
    }
}

/// Close the loops in the functions from `first` on.
fn round(
    prog: &mut Program,
    first: usize,
    known: &mut HashMap<(FuncId, FuncId), Option<Closed>>,
    observable_captures: &OnceCell<bool>,
) {
    let program: &Program = prog;
    let mut close = Close {
        prog: program,
        observable_captures,
        made: Vec::new(),
        shapes: Vec::new(),
        known: std::mem::take(known),
        changed: false,
    };
    let mut done = Vec::new();
    for (id, f) in program.funcs.iter().enumerate().skip(first) {
        let Body::Expr(body) = &f.body else { continue };
        let captured = |e: &Expr| {
            matches!(e, Expr::Call(prim, args)
                if matches!(args.as_slice(), [Expr::Apply(..), _])
                    && matches!(&program.funcs[*prim].body, Body::Prim(s) if s == "loop"))
        };
        if !any(body, &captured) || size(body) > MAX_BODY {
            continue;
        }
        let mut locals = f.locals.clone();
        close.changed = false;
        let body = close.expr(body.clone(), &mut locals);
        if close.changed {
            done.push((id, body, locals));
        }
    }
    let Close {
        made,
        shapes,
        known: seen,
        ..
    } = close;
    *known = seen;
    for (id, body, locals) in done {
        prog.funcs[id].body = Body::Expr(body);
        prog.funcs[id].locals = locals;
    }
    prog.funcs.extend(made);
    for (ty, shape) in shapes {
        prog.shapes.entry(ty).or_insert(shape);
    }
}
