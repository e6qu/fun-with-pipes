//! Return the records inside a variant as separate values.
//!
//! `pop queue | match None -> … Some (x, rest) -> …` takes its result apart at
//! once, but `Some (x, { … })` holds two records that would be allocated for
//! it. When every result of the matched value builds those records, match on a
//! private variant whose constructors hold the fields instead: `Some x f0 f1`.
//! A function that gives such a value gets a worker returning the private
//! variant, and itself becomes a wrapper that builds the original value for
//! its other callers. Small variants are returned and matched without an
//! allocation, so neither the variant nor its records are then built.
//!
//! A record that some result only passes on is left whole: taking it apart
//! here would build it again later. Fields keep their evaluation order.

use super::nested::{any, map, results};
use super::{uses, Opt, MAX_BODY, ROUNDS};
use crate::ir::*;
use crate::resource::Observed;
use std::collections::{HashMap, HashSet};

/// Most fields of a constructor: the widest variant returned as a C struct.
const MAX_FLAT: usize = 8;
/// Most records inside each other that are taken apart.
const MAX_DEPTH: usize = 3;

/// How one field is held in the private variant.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Part {
    Whole,
    /// A record held as its fields.
    Split(Vec<Part>),
}

/// The parts of the fields of each constructor.
type Layout = Vec<Vec<Part>>;

impl Part {
    /// Every record in a value of type `t` taken apart.
    fn of(shapes: &Shapes, t: &MT, depth: usize) -> Part {
        match record_fields(shapes, t) {
            // One-field records include SIMD vectors, which have their own layout.
            Some(fs) if fs.len() > 1 && depth > 0 => Part::Split(
                fs.iter()
                    .map(|(_, t)| Part::of(shapes, t, depth - 1))
                    .collect(),
            ),
            _ => Part::Whole,
        }
    }

    /// Only what both take apart.
    fn meet(&mut self, other: &Part) {
        match (&mut *self, other) {
            (Part::Split(a), Part::Split(b)) => a.iter_mut().zip(b).for_each(|(a, b)| a.meet(b)),
            _ => *self = Part::Whole,
        }
    }

    fn split(&self) -> bool {
        matches!(self, Part::Split(_))
    }

    /// The types of the values that hold a value of type `t`.
    fn types(&self, shapes: &Shapes, t: &MT, out: &mut Vec<MT>) {
        match self {
            Part::Whole => out.push(t.clone()),
            Part::Split(parts) => {
                let fields = record_fields(shapes, t).expect("only records are split");
                for (part, (_, t)) in parts.iter().zip(fields) {
                    part.types(shapes, t, out);
                }
            }
        }
    }
}

/// The constructors of a type whose values can be returned as a struct.
fn constructors<'a>(prog: &'a Program, t: &MT) -> Option<&'a [(String, Vec<MT>)]> {
    // The results of loop steps have their own representation.
    if matches!(t, MT::Con(name, _) if name == "std::Step") {
        return None;
    }
    let Some(TypeShape::Adt(variants)) = prog.shapes.get(t) else {
        return None;
    };
    Some(variants)
}

/// Every record directly inside a constructor of `t` taken apart.
fn full(prog: &Program, t: &MT) -> Option<Layout> {
    let layout: Layout = constructors(prog, t)?
        .iter()
        .map(|(_, fields)| {
            fields
                .iter()
                .map(|t| Part::of(&prog.shapes, t, MAX_DEPTH))
                .collect()
        })
        .collect();
    layout.iter().flatten().any(Part::split).then_some(layout)
}

/// A call of a function with a body, given all its arguments.
fn known_call(prog: &Program, e: &Expr) -> Option<FuncId> {
    match e {
        Expr::Call(id, args) => {
            let f = prog.funcs.get(*id)?;
            (matches!(f.body, Body::Expr(_)) && f.arity > 0 && f.arity as usize == args.len())
                .then_some(*id)
        }
        _ => None,
    }
}

/// Whether `e` calls a loop that builds its result, a record, in every `Stop`.
fn building_loop(prog: &Program, e: &Expr) -> bool {
    let Expr::Call(id, args) = e else {
        return false;
    };
    let [Expr::Func(step), Expr::Record(_)] = args.as_slice() else {
        return false;
    };
    if !matches!(&prog.funcs[*id].body, Body::Prim(s) if s == "loop") {
        return false;
    }
    let Body::Expr(body) = &prog.funcs[*step].body else {
        return false;
    };
    let mut steps = Vec::new();
    results(body, &mut steps);
    steps.into_iter().all(|e| match e {
        Expr::Construct(0, _) => true,
        Expr::Construct(1, xs) => {
            let mut stops = Vec::new();
            xs.iter().for_each(|x| results(x, &mut stops));
            stops
                .into_iter()
                .all(|e| matches!(e, Expr::Record(_)) || known_call(prog, e).is_some())
        }
        _ => false,
    })
}

/// The records that local values build, and the types of all locals.
#[derive(Clone)]
struct Built<'l> {
    locals: &'l [MT],
    parts: HashMap<Local, Part>,
}

impl<'l> Built<'l> {
    fn new(locals: &'l [MT]) -> Self {
        Built {
            locals,
            parts: HashMap::new(),
        }
    }

    fn bind(&mut self, prog: &Program, l: Local, v: &Expr) {
        let whole = Part::of(&prog.shapes, &self.locals[l as usize], MAX_DEPTH);
        if whole.split() {
            let part = self.shown(prog, v, &whole);
            self.parts.insert(l, part);
        }
    }

    /// The records that `e` builds on every path.
    fn shown(&self, prog: &Program, e: &Expr, whole: &Part) -> Part {
        let Part::Split(parts) = whole else {
            return Part::Whole;
        };
        match e {
            Expr::Record(xs) if xs.len() == parts.len() => Part::Split(
                xs.iter()
                    .zip(parts)
                    .map(|(x, part)| self.shown(prog, x, part))
                    .collect(),
            ),
            Expr::Local(l) => {
                let mut part = whole.clone();
                part.meet(self.parts.get(l).unwrap_or(&Part::Whole));
                part
            }
            Expr::Trace(_, b) => self.shown(prog, b, whole),
            Expr::Let(l, v, b) => {
                let mut inner = self.clone();
                inner.bind(prog, *l, v);
                inner.shown(prog, b, whole)
            }
            Expr::Match(_, arms) => {
                let mut part = whole.clone();
                for (_, b) in arms {
                    part.meet(&self.shown(prog, b, whole));
                }
                part
            }
            // A function or loop returns its record as separate fields, but
            // not those inside it.
            e if known_call(prog, e).is_some() || building_loop(prog, e) => {
                Part::Split(vec![Part::Whole; parts.len()])
            }
            _ => Part::Whole,
        }
    }
}

struct Layouts<'a> {
    prog: &'a Program,
    /// What each function takes apart in its result, if anything.
    funcs: Vec<Option<Layout>>,
    observed: Observed,
}

impl Layouts<'_> {
    /// Keep in `layout` what every result of `e` builds. Whether each result
    /// is a constructor or a call of a function that has a layout.
    fn narrow(&self, e: &Expr, built: &mut Built<'_>, layout: &mut Layout) -> bool {
        match e {
            Expr::Let(l, v, b) => {
                built.bind(self.prog, *l, v);
                self.narrow(b, built, layout)
            }
            Expr::Trace(_, b) => self.narrow(b, built, layout),
            Expr::Match(_, arms) => arms.iter().all(|(_, b)| self.narrow(b, built, layout)),
            Expr::Construct(tag, xs) => {
                let parts = &mut layout[*tag as usize];
                if parts.len() != xs.len() {
                    return false;
                }
                for (x, part) in xs.iter().zip(parts) {
                    *part = built.shown(self.prog, x, part);
                }
                true
            }
            e => match known_call(self.prog, e).and_then(|id| self.funcs[id].as_ref()) {
                Some(other) if other.len() == layout.len() => {
                    for (a, b) in layout.iter_mut().flatten().zip(other.iter().flatten()) {
                        a.meet(b);
                    }
                    true
                }
                _ => false,
            },
        }
    }

    /// The layouts of all functions: start from everything taken apart and
    /// narrow until nothing changes, since functions may call each other.
    fn of(prog: &Program) -> Layouts<'_> {
        let observed = Observed::default();
        let funcs = prog
            .funcs
            .iter()
            .map(|f| match &f.body {
                Body::Expr(body) if f.arity > 0 && super::size(body) <= MAX_BODY => {
                    let result = f.ty.params(f.arity as usize).1;
                    full(prog, result).filter(|_| !observed.release(prog, result))
                }
                _ => None,
            })
            .collect();
        let mut layouts = Layouts {
            prog,
            funcs,
            observed,
        };
        loop {
            let mut changed = false;
            for (id, f) in prog.funcs.iter().enumerate() {
                let (Some(old), Body::Expr(body)) = (&layouts.funcs[id], &f.body) else {
                    continue;
                };
                let mut new = old.clone();
                let ok = layouts.narrow(body, &mut Built::new(&f.locals), &mut new);
                let new = Some(new).filter(|new| ok && new.iter().flatten().any(Part::split));
                if new != layouts.funcs[id] {
                    layouts.funcs[id] = new;
                    changed = true;
                }
            }
            if !changed {
                return layouts;
            }
        }
    }
}

/// The private variants and workers of one program.
struct Payloads<'a> {
    layouts: Layouts<'a>,
    made: Vec<Func>,
    shapes: HashMap<MT, TypeShape>,
    /// The worker of a function for a layout.
    workers: HashMap<(FuncId, Layout), FuncId>,
}

/// One function body being rewritten.
struct Rewrite<'p, 'a> {
    all: &'p mut Payloads<'a>,
    locals: Vec<MT>,
    changed: bool,
}

impl<'a> Payloads<'a> {
    fn prog(&self) -> &'a Program {
        self.layouts.prog
    }

    /// The private variant holding values of type `t` in `layout`, unless a
    /// constructor would have too many fields.
    fn variant(&mut self, t: &MT, layout: &Layout) -> Option<MT> {
        let prog = self.prog();
        let mut variants = Vec::new();
        for ((name, fields), parts) in constructors(prog, t)?.iter().zip(layout) {
            let mut types = Vec::new();
            for (part, t) in parts.iter().zip(fields) {
                part.types(&prog.shapes, t, &mut types);
            }
            if types.len() > MAX_FLAT || types.iter().any(|field| crate::cgen::mentions(field, t)) {
                return None;
            }
            variants.push((name.clone(), types));
        }
        let all = variants.iter().flat_map(|(_, types)| types.clone());
        let counts = variants
            .iter()
            .map(|(_, types)| MT::Nat(types.len() as u64));
        let args = std::iter::once(t.clone())
            .chain(counts)
            .chain(all)
            .collect();
        let flat = MT::Con("std::Flat".into(), args);
        self.shapes
            .entry(flat.clone())
            .or_insert(TypeShape::Adt(variants));
        Some(flat)
    }

    /// The worker of function `id` giving its result in `layout`.
    fn worker(&mut self, id: FuncId, layout: &Layout) -> FuncId {
        if let Some(known) = self.workers.get(&(id, layout.clone())) {
            return *known;
        }
        let f = &self.prog().funcs[id];
        let worker = self.prog().funcs.len() + self.made.len();
        self.workers.insert((id, layout.clone()), worker);
        let (parameters, result) = f.ty.params(f.arity as usize);
        let flat = self
            .variant(result, layout)
            .expect("the layout of a caller has the same width");
        let ty = parameters
            .into_iter()
            .rev()
            .fold(flat, |t, p| MT::Fun(Box::new(p.clone()), Box::new(t)));
        self.made.push(Func {
            name: format!("{}-flat", f.name),
            arity: f.arity,
            locals: f.locals.clone(),
            ty,
            // Replaced below: a recursive function asks for its own worker.
            body: Body::Expr(Expr::Record(vec![])),
        });
        let Body::Expr(body) = &f.body else {
            unreachable!("only functions with a body have a layout")
        };
        let mut rewritten = Rewrite {
            all: self,
            locals: f.locals.clone(),
            changed: true,
        };
        let body = rewritten.flatten(body.clone(), layout, result);
        let locals = rewritten.locals;
        let made = &mut self.made[worker - self.layouts.prog.funcs.len()];
        made.body = Body::Expr(body);
        made.locals = locals;
        worker
    }

    /// The body of function `id` as a call of its worker.
    fn wrapper(&mut self, id: FuncId, layout: &Layout, worker: FuncId) -> (Expr, Vec<MT>) {
        let prog = self.prog();
        let f = &prog.funcs[id];
        let (parameters, result) = f.ty.params(f.arity as usize);
        let fields: Vec<Vec<MT>> = constructors(prog, result)
            .expect("a layout has constructors")
            .iter()
            .map(|(_, fields)| fields.clone())
            .collect();
        let flat = self.variant(result, layout).expect("the worker has it");
        let mut out = Rewrite {
            locals: parameters.into_iter().cloned().collect(),
            all: self,
            changed: true,
        };
        let arguments = (0..f.arity).map(Expr::Local).collect();
        let arms = fields
            .iter()
            .enumerate()
            .map(|(tag, fields)| {
                let bound: Vec<Local> = fields.iter().map(|t| out.fresh(t)).collect();
                let patterns = bound.iter().map(|l| Pat::Bind(*l)).collect();
                let whole = bound.into_iter().map(Expr::Local).collect();
                (
                    Pat::Construct(tag as u32, patterns),
                    Expr::Construct(tag as u32, whole),
                )
            })
            .collect();
        let body = out.matched(Expr::Call(worker, arguments), arms, layout, result, flat);
        (body, out.locals)
    }
}

impl Rewrite<'_, '_> {
    fn fresh(&mut self, t: &MT) -> Local {
        self.locals.push(t.clone());
        self.locals.len() as Local - 1
    }

    fn expr(&mut self, e: Expr) -> Expr {
        let e = map(e, &mut |x| self.expr(x));
        match e {
            Expr::Match(v, arms) => {
                let prog = self.all.prog();
                let ty = type_of(
                    &|id: FuncId| &prog.funcs[id].ty,
                    &prog.shapes,
                    &self.locals,
                    &v,
                );
                match ty.and_then(|ty| self.layout(&v, &arms, &ty)) {
                    Some((layout, ty, flat)) => self.replace(*v, arms, &layout, &ty, flat),
                    None => Expr::Match(v, arms),
                }
            }
            Expr::Let(l, v, b) => {
                if let Expr::Match(s, arms) = &*b {
                    if matches!(**s, Expr::Local(x) if x == l)
                        && arms.iter().all(|(_, b)| uses(b, l) == 0)
                        && !crate::resource::anchored(&b, l)
                    {
                        let ty = self.locals[l as usize].clone();
                        if let Some((layout, ty, flat)) = self.layout(&v, arms, &ty) {
                            let Expr::Match(_, arms) = *b else {
                                unreachable!()
                            };
                            return self.replace(*v, arms, &layout, &ty, flat);
                        }
                    }
                }
                Expr::Let(l, v, b)
            }
            e => e,
        }
    }

    /// The layout in which `arms` can match `v`, a value of type `ty`, and the
    /// private variant, when that removes at least one record.
    fn layout(&mut self, v: &Expr, arms: &[(Pat, Expr)], ty: &MT) -> Option<(Layout, MT, MT)> {
        let prog = self.all.prog();
        if !arms
            .iter()
            .all(|(p, _)| matches!(p, Pat::Construct(..) | Pat::Wild))
        {
            return None;
        }
        let mut layout = full(prog, ty)?;
        let mut built = Built::new(&self.locals);
        if !self.all.layouts.narrow(v, &mut built, &mut layout)
            || !layout.iter().flatten().any(Part::split)
            || self.all.layouts.observed.release(prog, ty)
        {
            return None;
        }
        let flat = self.all.variant(ty, &layout)?;
        Some((layout, ty.clone(), flat))
    }

    fn replace(
        &mut self,
        v: Expr,
        arms: Vec<(Pat, Expr)>,
        layout: &Layout,
        ty: &MT,
        flat: MT,
    ) -> Expr {
        self.changed = true;
        let v = self.flatten(v, layout, ty);
        self.matched(v, arms, layout, ty, flat)
    }

    /// Match `v`, of the private type `flat`, with arms for the type `ty`.
    fn matched(
        &mut self,
        v: Expr,
        arms: Vec<(Pat, Expr)>,
        layout: &Layout,
        ty: &MT,
        flat: MT,
    ) -> Expr {
        let prog = self.all.prog();
        let variants = constructors(prog, ty).expect("a layout has constructors");
        let arms = arms
            .into_iter()
            .map(|(p, mut body)| {
                let Pat::Construct(tag, ps) = p else {
                    return (p, body);
                };
                let mut flat = Vec::new();
                let mut wholes = Vec::new();
                let fields = &variants[tag as usize].1;
                for ((p, part), t) in ps.into_iter().zip(&layout[tag as usize]).zip(fields) {
                    self.pattern(p, part, t, &mut flat, &mut wholes);
                }
                for (l, whole) in wholes.into_iter().rev() {
                    body = Expr::Let(l, Box::new(whole), Box::new(body));
                }
                (Pat::Construct(tag, flat), body)
            })
            .collect();
        let l = self.fresh(&flat);
        let matched = Expr::Match(Box::new(Expr::Local(l)), arms);
        Expr::Let(l, Box::new(v), Box::new(matched))
    }

    /// Patterns for the values holding a field of type `t`. A record that the
    /// arm names is built again from them, in `wholes`, inner ones first.
    fn pattern(
        &mut self,
        p: Pat,
        part: &Part,
        t: &MT,
        flat: &mut Vec<Pat>,
        wholes: &mut Vec<(Local, Expr)>,
    ) {
        let Part::Split(parts) = part else {
            flat.push(p);
            return;
        };
        let prog = self.all.prog();
        let fields = record_fields(&prog.shapes, t).expect("only records are split");
        match p {
            Pat::Record(ps) => {
                for ((p, part), (_, t)) in ps.into_iter().zip(parts).zip(fields) {
                    self.pattern(p, part, t, flat, wholes);
                }
            }
            Pat::Bind(l) => {
                let mut inner = Vec::new();
                for (part, (_, t)) in parts.iter().zip(fields) {
                    let field = self.fresh(t);
                    self.pattern(Pat::Bind(field), part, t, flat, wholes);
                    inner.push(Expr::Local(field));
                }
                wholes.push((l, Expr::Record(inner)));
            }
            _ => {
                for (part, (_, t)) in parts.iter().zip(fields) {
                    self.pattern(Pat::Wild, part, t, flat, wholes);
                }
            }
        }
    }

    /// `e`, of type `ty`, with every result in `layout`.
    fn flatten(&mut self, e: Expr, layout: &Layout, ty: &MT) -> Expr {
        match e {
            Expr::Let(l, v, b) => Expr::Let(l, v, Box::new(self.flatten(*b, layout, ty))),
            Expr::Trace(span, b) => Expr::Trace(span, Box::new(self.flatten(*b, layout, ty))),
            Expr::Match(s, arms) => Expr::Match(
                s,
                arms.into_iter()
                    .map(|(p, b)| (p, self.flatten(b, layout, ty)))
                    .collect(),
            ),
            Expr::Construct(tag, xs) => {
                let parts = &layout[tag as usize];
                // A record from a call is bound first, and so is then every
                // field, which keeps their order.
                let bind = xs.iter().zip(parts).any(|(x, part)| computed(x, part));
                let mut flat = Vec::new();
                let mut bindings = Vec::new();
                let variants =
                    constructors(self.all.prog(), ty).expect("a layout has constructors");
                let types = &variants[tag as usize].1;
                for ((x, part), t) in xs.into_iter().zip(parts).zip(types) {
                    self.fields(x, part, t, bind, &mut flat, &mut bindings);
                }
                let mut out = Expr::Construct(tag, flat);
                for (l, v) in bindings.into_iter().rev() {
                    out = Expr::Let(l, Box::new(v), Box::new(out));
                }
                out
            }
            Expr::Call(id, args) => Expr::Call(self.all.worker(id, layout), args),
            _ => unreachable!("every result was checked"),
        }
    }

    /// The values holding `x`, of type `t`.
    fn fields(
        &mut self,
        x: Expr,
        part: &Part,
        t: &MT,
        bind: bool,
        flat: &mut Vec<Expr>,
        bindings: &mut Vec<(Local, Expr)>,
    ) {
        match (part, x) {
            (Part::Split(parts), Expr::Record(xs)) => {
                let prog = self.all.prog();
                let fields = record_fields(&prog.shapes, t).expect("only records are split");
                for ((x, part), (_, t)) in xs.into_iter().zip(parts).zip(fields) {
                    self.fields(x, part, t, bind, flat, bindings);
                }
            }
            (part, x) => {
                let x = if bind && !matches!(x, Expr::Local(_)) {
                    let l = self.fresh(t);
                    bindings.push((l, x));
                    Expr::Local(l)
                } else {
                    x
                };
                read(x, part, flat);
            }
        }
    }
}

/// The fields of `x`, a local or a field of one.
fn read(x: Expr, part: &Part, flat: &mut Vec<Expr>) {
    match part {
        Part::Whole => flat.push(x),
        Part::Split(parts) => {
            for (i, part) in parts.iter().enumerate() {
                read(Expr::Field(Box::new(x.clone()), i as u32), part, flat);
            }
        }
    }
}

/// Whether a record that `part` takes apart is the result of a call.
fn computed(x: &Expr, part: &Part) -> bool {
    match (part, x) {
        (Part::Whole, _) | (_, Expr::Local(_)) => false,
        (Part::Split(parts), Expr::Record(xs)) => {
            xs.iter().zip(parts).any(|(x, part)| computed(x, part))
        }
        _ => true,
    }
}

/// Take apart the records inside matched variants in every function.
pub fn split(prog: &mut Program) {
    let program: &Program = prog;
    let mut all = Payloads {
        layouts: Layouts::of(program),
        made: Vec::new(),
        shapes: HashMap::new(),
        workers: HashMap::new(),
    };
    let mut done: HashMap<FuncId, (Expr, Vec<MT>)> = HashMap::new();
    let matches = |e: &Expr| matches!(e, Expr::Match(..));
    for (id, f) in program.funcs.iter().enumerate() {
        let Body::Expr(body) = &f.body else { continue };
        if super::size(body) > MAX_BODY || !any(body, &matches) {
            continue;
        }
        let mut out = Rewrite {
            all: &mut all,
            locals: f.locals.clone(),
            changed: false,
        };
        let body = out.expr(body.clone());
        if out.changed {
            done.insert(id, (body, out.locals));
        }
    }
    // Workers made from original bodies may match such values themselves.
    let mut next = 0;
    while next < all.made.len() {
        let (body, locals) = match &all.made[next].body {
            Body::Expr(body) => (body.clone(), all.made[next].locals.clone()),
            _ => unreachable!("workers have bodies"),
        };
        let mut out = Rewrite {
            all: &mut all,
            locals,
            changed: false,
        };
        let body = out.expr(body);
        let locals = out.locals;
        all.made[next].body = Body::Expr(body);
        all.made[next].locals = locals;
        next += 1;
    }
    let mut wrapped = HashSet::new();
    let mut workers: Vec<_> = all.workers.clone().into_iter().collect();
    workers.sort_by_key(|(_, worker)| *worker);
    for ((id, layout), worker) in workers {
        if wrapped.insert(id) {
            done.insert(id, all.wrapper(id, &layout, worker));
        }
    }
    let Payloads { made, shapes, .. } = all;
    if done.is_empty() {
        return;
    }
    let first = prog.funcs.len();
    prog.funcs.extend(made);
    prog.shapes.extend(shapes);
    for (id, (body, locals)) in done.iter() {
        prog.funcs[*id].body = Body::Expr(body.clone());
        prog.funcs[*id].locals = locals.clone();
    }
    // Remove the records that are now only read by field. No budget: this
    // must not inline or duplicate anything else.
    let changed: Vec<FuncId> = done.into_keys().chain(first..prog.funcs.len()).collect();
    for id in changed {
        let Body::Expr(body) = &prog.funcs[id].body else {
            unreachable!("only functions with a body change")
        };
        let mut body = body.clone();
        let mut o = Opt {
            funcs: &prog.funcs,
            shapes: &prog.shapes,
            current: id,
            locals: prog.funcs[id].locals.clone(),
            budget: 0,
            resource_locals: Vec::new(),
            exposed: None,
        };
        for _ in 0..ROUNDS {
            body = o.expr(body, 0);
        }
        let locals = o.locals;
        prog.funcs[id].body = Body::Expr(body);
        prog.funcs[id].locals = locals;
    }
}
