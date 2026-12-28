//! Keep a loop's nested state of numbers in variables.
//!
//! `loop step (0, (total, prng))` has a record inside a field of its state, as
//! any helper that repeats a given step does. The field becomes one flat record
//! of its numbers, which a direct loop keeps in variables. `Stop` rebuilds the
//! original value once. A step that would still build the nested record in every
//! iteration, for example to pass it to a function that is not inlined, keeps
//! its state.

use super::*;
use crate::opt::nested::{any, map, observable, readable, results};

type LoopKey = (FuncId, FuncId);

#[derive(Default)]
struct Loops {
    made: Vec<Func>,
    shapes: Vec<(MT, TypeShape)>,
    /// The new loop and step, or `None` when the original must stay.
    known: HashMap<LoopKey, Option<LoopKey>>,
}

struct States<'a> {
    prog: &'a Program,
    loops: &'a mut Loops,
    changed: bool,
}

fn field(l: Local, i: usize) -> Expr {
    Expr::Field(Box::new(Expr::Local(l)), i as u32)
}

fn bind(e: Expr, binds: Vec<(Local, Expr)>) -> Expr {
    binds
        .into_iter()
        .rev()
        .fold(e, |body, (l, v)| Expr::Let(l, Box::new(v), Box::new(body)))
}

/// The state `e` with its nested fields flat. What it computes is bound first,
/// in evaluation order.
fn flat_state(
    shapes: &Shapes,
    state: &MT,
    locals: &mut Vec<MT>,
    e: Expr,
    binds: &mut Vec<(Local, Expr)>,
) -> Expr {
    let values = match e {
        Expr::Let(l, v, b) => {
            binds.push((l, *v));
            return flat_state(shapes, state, locals, *b, binds);
        }
        Expr::Record(values) => values,
        e => {
            let l = locals.len() as Local;
            locals.push(state.clone());
            binds.push((l, e));
            let count = record_fields(shapes, state).map_or(0, <[_]>::len);
            (0..count).map(|i| field(l, i)).collect()
        }
    };
    let types = record_fields(shapes, state).unwrap_or_default();
    let mut fields = Vec::new();
    for ((_, ty), value) in types.iter().zip(values) {
        fields.push(if nested_leaves(shapes, ty).is_some() {
            let mut numbers = Vec::new();
            take_numbers(shapes, locals, ty, value, binds, &mut numbers);
            Expr::Record(numbers)
        } else if matches!(value, Expr::Const(_)) || readable(&value) {
            value
        } else {
            let l = locals.len() as Local;
            locals.push(ty.clone());
            binds.push((l, value));
            Expr::Local(l)
        });
    }
    Expr::Record(fields)
}

/// `e` reading the original state from the flat one, both local 0. Each nested
/// field has a local of its original type, which `separate_numbers` removes.
fn read_flat(shapes: &Shapes, types: &[(String, MT)], locals: &mut Vec<MT>, e: Expr) -> Expr {
    fn replace(e: Expr, fields: &[Expr]) -> Expr {
        match path_from(&e, 0).as_deref() {
            Some([]) => Expr::Record(fields.to_vec()),
            Some([first, rest @ ..]) => rest
                .iter()
                .fold(fields[*first as usize].clone(), |r, k| {
                    Expr::Field(Box::new(r), *k)
                }),
            None => map(e, &mut |x| replace(x, fields)),
        }
    }
    let mut binds = Vec::new();
    let mut fields = Vec::new();
    for (j, (_, ty)) in types.iter().enumerate() {
        fields.push(if nested_leaves(shapes, ty).is_some() {
            let l = locals.len() as Local;
            locals.push(ty.clone());
            binds.push((l, nested_state(shapes, ty, &field(0, j), &mut 0)));
            Expr::Local(l)
        } else {
            field(0, j)
        });
    }
    bind(replace(e, &fields), binds)
}

/// The step with a flat state in every `Again`.
fn flat_again(shapes: &Shapes, state: &MT, locals: &mut Vec<MT>, e: Expr) -> Expr {
    match e {
        Expr::Let(l, v, b) => Expr::Let(l, v, Box::new(flat_again(shapes, state, locals, *b))),
        Expr::Trace(span, b) => Expr::Trace(span, Box::new(flat_again(shapes, state, locals, *b))),
        Expr::Match(s, arms) => Expr::Match(
            s,
            arms.into_iter()
                .map(|(p, b)| (p, flat_again(shapes, state, locals, b)))
                .collect(),
        ),
        Expr::Construct(0, mut next) => {
            let next = next.pop().expect("Again holds the next state");
            let mut binds = Vec::new();
            let flat = flat_state(shapes, state, locals, next, &mut binds);
            bind(Expr::Construct(0, vec![flat]), binds)
        }
        e => e,
    }
}

/// The function whose call gives a nested record of numbers in `e`.
fn producer(prog: &Program, locals: &[MT], e: &Expr) -> Option<FuncId> {
    let found = std::cell::Cell::new(None);
    any(e, &|e| {
        let Expr::Let(l, v, _) = e else { return false };
        let mut v = &**v;
        while let Expr::Trace(_, b) = v {
            v = b;
        }
        if let Expr::Call(id, _) = v {
            if nested_leaves(&prog.shapes, &locals[*l as usize]).is_some()
                && matches!(prog.funcs[*id].body, Body::Expr(_))
            {
                found.set(Some(*id));
            }
        }
        found.get().is_some()
    });
    found.get()
}

/// Whether no iteration has to build a nested record of numbers on the heap.
fn separate(shapes: &Shapes, locals: &[MT], e: &Expr) -> bool {
    let nested =
        |e: &Expr| matches!(e, Expr::Record(xs) if xs.iter().any(|x| matches!(x, Expr::Record(_))));
    !any(e, &|e| match e {
        Expr::Let(l, v, _) if nested_leaves(shapes, &locals[*l as usize]).is_some() => {
            let mut found = Vec::new();
            results(v, &mut found);
            // Branches that each show the record are split by a later pass.
            builds_record(v) || !found.iter().all(|e| matches!(e, Expr::Record(_)))
        }
        Expr::Call(_, args) | Expr::Apply(_, args) => args.iter().any(nested),
        _ => false,
    })
}

impl States<'_> {
    fn expr(&mut self, e: Expr, locals: &mut Vec<MT>) -> Expr {
        let e = map(e, &mut |x| self.expr(x, locals));
        let Expr::Call(prim, mut args) = e else {
            return e;
        };
        let direct = match args.as_slice() {
            [Expr::Func(step), _] if is_loop(self.prog, prim) => Some(*step),
            _ => None,
        };
        let Some((flat_prim, flat_step)) = direct.and_then(|step| self.flat_loop(prim, step))
        else {
            return Expr::Call(prim, args);
        };
        self.changed = true;
        let start = args.pop().expect("a loop has a start");
        let state = self.prog.funcs[prim].ty.params(2).0[1].clone();
        let mut binds = Vec::new();
        let start = flat_state(&self.prog.shapes, &state, locals, start, &mut binds);
        bind(
            Expr::Call(flat_prim, vec![Expr::Func(flat_step), start]),
            binds,
        )
    }

    fn flat_loop(&mut self, prim: FuncId, step: FuncId) -> Option<LoopKey> {
        if let Some(known) = self.loops.known.get(&(prim, step)) {
            return *known;
        }
        let made = self.make(prim, step);
        self.loops.known.insert((prim, step), made);
        made
    }

    fn make(&mut self, prim: FuncId, step: FuncId) -> Option<LoopKey> {
        // A step made in this round is looked at in the next one.
        let f = self.prog.funcs.get(step)?;
        let shapes = &self.prog.shapes;
        let Body::Expr(body) = &f.body else {
            return None;
        };
        let state = f.locals.first()?.clone();
        let types = record_fields(shapes, &state)?;
        if f.arity != 1
            || crate::opt::size(body) > crate::opt::MAX_BODY
            || !types
                .iter()
                .any(|(_, t)| nested_leaves(shapes, t).is_some())
            || observable(self.prog, &state)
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
        let flat = MT::Record(
            types
                .iter()
                .enumerate()
                .map(|(i, (_, t))| {
                    let ty = nested_leaves(shapes, t).map_or_else(|| t.clone(), flat_type);
                    (i.to_string(), ty)
                })
                .collect(),
        );
        let mut locals = f.locals.clone();
        locals[0] = flat.clone();
        let body = read_flat(shapes, types, &mut locals, body.clone());
        let body = flat_again(shapes, &state, &mut locals, body);
        let called = producer(self.prog, &locals, &body);
        let (body, mut locals) =
            crate::opt::simplify(&self.prog.funcs, shapes, body, locals, called);
        let body = separate_numbers(shapes, &mut locals, body);
        if !separate(shapes, &locals, &body) {
            return None;
        }
        let result = self.prog.funcs[prim].ty.params(2).1.clone();
        let stepped = MT::Con("std::Step".into(), vec![flat.clone(), result.clone()]);
        self.loops.shapes.push((
            stepped.clone(),
            TypeShape::Adt(vec![
                ("Again".into(), vec![flat.clone()]),
                ("Stop".into(), vec![result.clone()]),
            ]),
        ));
        let step_type = MT::Fun(Box::new(flat.clone()), Box::new(stepped));
        let base = self.prog.funcs.len() + self.loops.made.len();
        self.loops.made.push(Func {
            name: format!("{}-numbers", f.name),
            arity: 1,
            locals,
            ty: step_type.clone(),
            body: Body::Expr(body),
        });
        self.loops.made.push(Func {
            name: self.prog.funcs[prim].name.clone(),
            arity: 2,
            locals: vec![step_type.clone(), flat.clone()],
            ty: fun2(&step_type, &flat, &result),
            body: Body::Prim("loop".into()),
        });
        Some((base + 1, base))
    }
}

fn is_loop(prog: &Program, id: FuncId) -> bool {
    matches!(prog.funcs.get(id).map(|f| &f.body), Some(Body::Prim(s)) if s == "loop")
}

/// Flatten the nested states of the direct loops in every function.
pub fn flatten(prog: &mut Program) {
    let mut loops = Loops::default();
    // A new step can hold loops of its own.
    let mut first = 0;
    while first < prog.funcs.len() {
        let count = prog.funcs.len();
        let program: &Program = prog;
        let mut done = Vec::new();
        for (id, f) in program.funcs.iter().enumerate().skip(first) {
            let Body::Expr(body) = &f.body else { continue };
            let candidate = |e: &Expr| {
                matches!(e, Expr::Call(prim, args)
                    if matches!(args.as_slice(), [Expr::Func(_), _])
                        && is_loop(program, *prim)
                        && record_fields(&program.shapes, program.funcs[*prim].ty.params(2).0[1])
                            .is_some_and(|fields| fields
                                .iter()
                                .any(|(_, t)| nested_leaves(&program.shapes, t).is_some())))
            };
            if !any(body, &candidate) || crate::opt::size(body) > crate::opt::MAX_BODY {
                continue;
            }
            let mut states = States {
                prog: program,
                loops: &mut loops,
                changed: false,
            };
            let mut locals = f.locals.clone();
            let body = states.expr(body.clone(), &mut locals);
            if states.changed {
                done.push((id, body, locals));
            }
        }
        for (id, body, locals) in done {
            prog.funcs[id].body = Body::Expr(body);
            prog.funcs[id].locals = locals;
        }
        prog.funcs.append(&mut loops.made);
        for (ty, shape) in loops.shapes.drain(..) {
            prog.shapes.entry(ty).or_insert(shape);
        }
        first = count;
    }
}
