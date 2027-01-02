//! Keep the records of numbers in a loop's state in variables.
//!
//! `loop step (0, xs, (sum, rest))` has a record inside its state, and so has
//! any helper that repeats a given step. Its numbers become fields of the state
//! itself: `(0, xs, sum, rest)`. A direct loop keeps each field in a variable, so
//! `xs` moves to the next iteration without changing its reference count.
//!
//! A state that would get too many fields keeps its records, but a record inside
//! such a record becomes flat. `Stop` rebuilds the original value once. A step
//! that would still build a record in every iteration, for example to pass a
//! nested one to a function that is not inlined, keeps its state.

use super::*;
use crate::opt::nested::{any, map, readable, results};

type LoopKey = (FuncId, FuncId);

/// A loop with a flat state.
#[derive(Clone, Copy)]
struct FlatLoop {
    prim: FuncId,
    step: FuncId,
    /// Which layout its state has, as in `Layout`.
    spread: bool,
}

#[derive(Default)]
struct Loops {
    made: Vec<Func>,
    shapes: Vec<(MT, TypeShape)>,
    /// The new loop and step, or `None` when the original must stay.
    known: HashMap<LoopKey, Option<FlatLoop>>,
    observed: crate::resource::Observed,
}

struct States<'a> {
    prog: &'a Program,
    loops: &'a mut Loops,
    changed: bool,
}

/// How the flat state stores the fields of the original one.
struct Layout {
    /// The numbers of each field that is flattened.
    numbers: Vec<Option<Vec<MT>>>,
    /// Whether those numbers are fields of the state itself, not of a record.
    spread: bool,
}

impl Layout {
    fn new(shapes: &Shapes, state: &MT, spread: bool) -> Option<Self> {
        let types = record_fields(shapes, state)?;
        let numbers: Vec<_> = types
            .iter()
            .map(|(_, ty)| {
                if !spread {
                    return nested_leaves(shapes, ty);
                }
                record_fields(shapes, ty).filter(|_| numeric_state(shapes, ty))?;
                let mut leaves = Vec::new();
                number_types(shapes, ty, &mut leaves);
                Some(leaves)
            })
            .collect();
        let width: usize = numbers.iter().map(|n| n.as_ref().map_or(1, Vec::len)).sum();
        (numbers.iter().any(Option::is_some) && (!spread || width <= MAX_LEAVES))
            .then_some(Self { numbers, spread })
    }

    fn state(&self, types: &[(String, MT)]) -> MT {
        let mut fields = Vec::new();
        for ((_, ty), numbers) in types.iter().zip(&self.numbers) {
            match numbers {
                None => fields.push(ty.clone()),
                Some(numbers) if self.spread => fields.extend(numbers.iter().cloned()),
                Some(numbers) => fields.push(flat_type(numbers.clone())),
            }
        }
        flat_type(fields)
    }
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

/// The state `e` in its flat layout. What it computes is bound first,
/// in evaluation order.
fn flat_state(
    shapes: &Shapes,
    state: &MT,
    layout: &Layout,
    locals: &mut Vec<MT>,
    e: Expr,
    binds: &mut Vec<(Local, Expr)>,
) -> Expr {
    let values = match e {
        Expr::Let(l, v, b) => {
            binds.push((l, *v));
            return flat_state(shapes, state, layout, locals, *b, binds);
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
    for (((_, ty), value), flat) in types.iter().zip(values).zip(&layout.numbers) {
        if flat.is_some() {
            let mut numbers = Vec::new();
            take_numbers(shapes, locals, ty, value, binds, &mut numbers);
            if layout.spread {
                fields.extend(numbers);
            } else {
                fields.push(Expr::Record(numbers));
            }
        } else if matches!(value, Expr::Const(_)) || readable(&value) {
            fields.push(value);
        } else {
            let l = locals.len() as Local;
            locals.push(ty.clone());
            binds.push((l, value));
            fields.push(Expr::Local(l));
        }
    }
    Expr::Record(fields)
}

/// `e` reading the original state from the flat one, both local 0. Each flattened
/// field has a local of its original type, which `separate_numbers` removes.
fn read_flat(
    shapes: &Shapes,
    types: &[(String, MT)],
    layout: &Layout,
    locals: &mut Vec<MT>,
    e: Expr,
) -> Expr {
    fn replace(e: Expr, fields: &[Expr]) -> Expr {
        match path_from(&e, 0).as_deref() {
            Some([]) => Expr::Record(fields.to_vec()),
            Some([first, rest @ ..]) => {
                rest.iter().fold(fields[*first as usize].clone(), |r, k| {
                    Expr::Field(Box::new(r), *k)
                })
            }
            None => map(e, &mut |x| replace(x, fields)),
        }
    }
    let mut binds = Vec::new();
    let mut fields = Vec::new();
    let mut next = 0;
    for ((_, ty), flat) in types.iter().zip(&layout.numbers) {
        if flat.is_none() {
            fields.push(field(0, next as usize));
            next += 1;
            continue;
        }
        let value = if layout.spread {
            nested_state(shapes, ty, &Expr::Local(0), &mut next)
        } else {
            next += 1;
            nested_state(shapes, ty, &field(0, next as usize - 1), &mut 0)
        };
        let l = locals.len() as Local;
        locals.push(ty.clone());
        binds.push((l, value));
        fields.push(Expr::Local(l));
    }
    bind(replace(e, &fields), binds)
}

/// The step with a flat state in every `Again`.
fn flat_again(shapes: &Shapes, state: &MT, layout: &Layout, locals: &mut Vec<MT>, e: Expr) -> Expr {
    match e {
        Expr::Let(l, v, b) => Expr::Let(
            l,
            v,
            Box::new(flat_again(shapes, state, layout, locals, *b)),
        ),
        Expr::Trace(span, b) => Expr::Trace(
            span,
            Box::new(flat_again(shapes, state, layout, locals, *b)),
        ),
        Expr::Match(s, arms) => Expr::Match(
            s,
            arms.into_iter()
                .map(|(p, b)| (p, flat_again(shapes, state, layout, locals, b)))
                .collect(),
        ),
        Expr::Construct(0, mut next) => {
            let next = next.pop().expect("Again holds the next state");
            let mut binds = Vec::new();
            let flat = flat_state(shapes, state, layout, locals, next, &mut binds);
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

/// Whether no iteration has to build a record of numbers on the heap.
fn separate(prog: &Program, layout: &Layout, locals: &[MT], e: &Expr) -> bool {
    let shapes = &prog.shapes;
    let nested =
        |e: &Expr| matches!(e, Expr::Record(xs) if xs.iter().any(|x| matches!(x, Expr::Record(_))));
    // A direct loop, whose own state and result become flat too.
    let looped =
        |id: FuncId, args: &[Expr]| matches!(args, [Expr::Func(_), _]) && is_loop(prog, id);
    let shown = |v: &Expr| {
        let mut found = Vec::new();
        results(v, &mut found);
        // Branches that each show the record are split by a later pass.
        found.iter().all(|e| match e {
            Expr::Record(_) => true,
            Expr::Call(id, args) => {
                looped(*id, args)
                    || matches!(&prog.funcs[*id].body, Body::Prim(s) if s == "prim.trap")
            }
            _ => false,
        })
    };
    let called = |mut v: &Expr| {
        while let Expr::Trace(_, b) | Expr::Let(_, _, b) = v {
            v = b;
        }
        matches!(v, Expr::Call(..))
    };
    let part = |mut v: &Expr| {
        while let Expr::Field(b, _) = v {
            v = b;
        }
        matches!(v, Expr::Local(_))
    };
    !any(e, &|e| match e {
        Expr::Let(l, v, _) => {
            let ty = &locals[*l as usize];
            if nested_leaves(shapes, ty).is_some() {
                builds_record(v) || !shown(v)
            } else {
                // A call returns a flat record of numbers without storing it,
                // and naming a part of another record stores nothing.
                layout.spread
                    && record_fields(shapes, ty).is_some()
                    && numeric_state(shapes, ty)
                    && !called(v)
                    && !part(v)
                    && !shown(v)
            }
        }
        Expr::Call(id, args) => !looped(*id, args) && args.iter().any(nested),
        Expr::Apply(_, args) => args.iter().any(nested),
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
        let Some(flat) = direct.and_then(|step| self.flat_loop(prim, step)) else {
            return Expr::Call(prim, args);
        };
        self.changed = true;
        let start = args.pop().expect("a loop has a start");
        let state = self.prog.funcs[prim].ty.params(2).0[1].clone();
        let mut binds = Vec::new();
        let shapes = &self.prog.shapes;
        let layout =
            Layout::new(shapes, &state, flat.spread).expect("a flat loop has a flat state");
        let start = flat_state(shapes, &state, &layout, locals, start, &mut binds);
        bind(
            Expr::Call(flat.prim, vec![Expr::Func(flat.step), start]),
            binds,
        )
    }

    fn flat_loop(&mut self, prim: FuncId, step: FuncId) -> Option<FlatLoop> {
        if let Some(known) = self.loops.known.get(&(prim, step)) {
            return *known;
        }
        let made = [true, false]
            .into_iter()
            .find_map(|spread| self.make(prim, step, spread));
        self.loops.known.insert((prim, step), made);
        made
    }

    fn make(&mut self, prim: FuncId, step: FuncId, spread: bool) -> Option<FlatLoop> {
        // A step made in this round is looked at in the next one.
        let f = self.prog.funcs.get(step)?;
        let shapes = &self.prog.shapes;
        let Body::Expr(body) = &f.body else {
            return None;
        };
        let state = f.locals.first()?.clone();
        let types = record_fields(shapes, &state)?;
        let layout = Layout::new(shapes, &state, spread)?;
        if f.arity != 1
            || crate::opt::size(body) > crate::opt::MAX_BODY
            || self.loops.observed.release(self.prog, &state)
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
        let flat = layout.state(types);
        let mut locals = f.locals.clone();
        locals[0] = flat.clone();
        let body = read_flat(shapes, types, &layout, &mut locals, body.clone());
        let body = flat_again(shapes, &state, &layout, &mut locals, body);
        let called = producer(self.prog, &locals, &body);
        let (body, mut locals) =
            crate::opt::simplify(&self.prog.funcs, shapes, body, locals, called);
        let body = separate_numbers(shapes, &mut locals, body);
        if !separate(self.prog, &layout, &locals, &body) {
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
        Some(FlatLoop {
            prim: base + 1,
            step: base,
            spread,
        })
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
                    && [true, false].into_iter().any(|spread| {
                        let state = program.funcs[*prim].ty.params(2).0[1];
                        Layout::new(&program.shapes, state, spread).is_some()
                    }))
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
