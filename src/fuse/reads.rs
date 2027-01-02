//! Reading a collection by position, so that a loop over the list made from it
//! needs no list. Arrays, maps, sets and bytes all store their elements in one
//! ordered block: each read is one load, plus a reference if the element has one.
use super::*;
use crate::opt::nested::{any, map};

/// The conversion a loop replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reads {
    Array,
    Keys,
    Values,
    Entries,
    Set,
    Bytes,
}

impl Reads {
    /// The conversion to a list that `symbol` names.
    pub(super) fn of(symbol: &str) -> Option<Self> {
        Some(match symbol {
            "array.to-list" => Reads::Array,
            "map.keys" => Reads::Keys,
            "map.values" => Reads::Values,
            "map.to-list" => Reads::Entries,
            "set.to-list" => Reads::Set,
            "bytes.to-list" => Reads::Bytes,
            _ => return None,
        })
    }

    fn length(self) -> &'static str {
        match self {
            Reads::Array => "array.length",
            Reads::Keys | Reads::Values | Reads::Entries => "map.size",
            Reads::Set => "set.size",
            Reads::Bytes => "bytes.length",
        }
    }
}

/// A list made from a collection, read from position `start`.
#[derive(Clone)]
pub(super) struct Reading {
    pub(super) from: Reads,
    pub(super) collection: Expr,
    pub(super) input: MT,
    pub(super) element: MT,
    pub(super) start: i64,
}

/// Whether a loop may keep an element's collection until it ends. An element
/// that owns something to close would be closed later than before. A nested
/// array, map or set would have two owners where the list had made its element
/// the only one, so changing it in place would become a copy.
fn element_may_stay(shapes: &Shapes, ty: &MT, seen: &mut Vec<MT>) -> bool {
    if seen.contains(ty) {
        return true;
    }
    seen.push(ty.clone());
    match ty {
        MT::Record(fields) => fields
            .iter()
            .all(|(_, t)| element_may_stay(shapes, t, seen)),
        MT::Con(..) if num(ty).is_some() => true,
        MT::Con(name, _) if matches!(name.as_str(), "std::String" | "std::Bytes") => true,
        MT::Con(name, args) if name == "std::List" => {
            args.iter().all(|t| element_may_stay(shapes, t, seen))
        }
        MT::Con(..) => match shapes.get(ty) {
            Some(TypeShape::Adt(cases)) => cases
                .iter()
                .all(|(_, fields)| fields.iter().all(|t| element_may_stay(shapes, t, seen))),
            Some(TypeShape::Record(fields)) => fields
                .iter()
                .all(|(_, t)| element_may_stay(shapes, t, seen)),
            _ => false,
        },
        _ => false,
    }
}

/// The list after its first element, while `first_and_rest` tries to give it
/// to a loop: the conversion with one more argument. None of these remain.
fn rest_of(convert: FuncId, collection: Local) -> Expr {
    let mark = Expr::Const(Value::unit());
    Expr::Call(convert, vec![mark, Expr::Local(collection)])
}

impl Fuser<'_> {
    /// `e` as a reading, when it converts a collection to a list.
    pub(super) fn reading(&self, e: &Expr) -> Option<Reading> {
        let Expr::Call(id, args) = e else { return None };
        let (start, collection) = match args.as_slice() {
            [collection] => (0, collection),
            [Expr::Const(_), rest] => (1, rest),
            _ => return None,
        };
        let from = Reads::of(prim_sym(self.funcs, *id)?)?;
        if std::env::var("FWP_ARRAY_FUSION").as_deref() == Ok("0") {
            return None;
        }
        let (inputs, list) = self.funcs[*id].ty.params(1);
        let element = elem(list)?;
        if !element_may_stay(self.shapes, &element, &mut Vec::new()) {
            return None;
        }
        Some(Reading {
            from,
            collection: collection.clone(),
            input: inputs[0].clone(),
            element,
            start,
        })
    }

    /// Whether the position is inside the collection.
    pub(super) fn inside(&mut self, reading: &Reading, position: Expr, collection: Expr) -> Expr {
        let index = MT::con("std::I64");
        let length = self.size_of(reading, collection);
        let lt = self.prim("lt", fun2(&index, &index, &MT::con("std::Bool")), 2);
        Expr::Call(lt, vec![length, position])
    }

    /// The number of elements of the whole collection.
    pub(super) fn size_of(&mut self, reading: &Reading, collection: Expr) -> Expr {
        let ty = MT::Fun(
            Box::new(reading.input.clone()),
            Box::new(MT::con("std::I64")),
        );
        let length = self.prim(reading.from.length(), ty, 1);
        Expr::Call(length, vec![collection])
    }

    /// The element at a position known to be inside the collection.
    pub(super) fn element_at(
        &mut self,
        reading: &Reading,
        position: Expr,
        collection: Expr,
    ) -> Option<Expr> {
        let read = |me: &mut Self, symbol: &str, ty: &MT| {
            let ty = fun2(&MT::con("std::I64"), &reading.input, ty);
            let id = me.prim(symbol, ty, 2);
            Expr::Call(id, vec![position.clone(), collection.clone()])
        };
        Some(match reading.from {
            Reads::Array => read(self, "array._at", &reading.element),
            Reads::Keys => read(self, "map._key-at", &reading.element),
            Reads::Values => read(self, "map._value-at", &reading.element),
            Reads::Set => read(self, "set._at", &reading.element),
            Reads::Bytes => read(self, "bytes._at", &reading.element),
            Reads::Entries => {
                let fields = record_fields(self.shapes, &reading.element)?;
                let [(_, key), (_, value)] = fields else {
                    return None;
                };
                let (key, value) = (key.clone(), value.clone());
                Expr::Record(vec![
                    read(self, "map._key-at", &key),
                    read(self, "map._value-at", &value),
                ])
            }
        })
    }

    /// `match (to-list c) { Cons h t -> … fold g h t …, Nil -> … }` reads the
    /// first element and then loops over the others, without a list. Gives
    /// nothing when the rest of the list is needed for anything else.
    pub(super) fn first_and_rest(
        &mut self,
        scrutinee: &Expr,
        arms: &[(Pat, Expr)],
    ) -> Option<Expr> {
        if let Expr::Let(local, value, body) = scrutinee {
            let inner = self.first_and_rest(body, arms)?;
            return Some(Expr::Let(*local, value.clone(), Box::new(inner)));
        }
        let Expr::Call(convert, _) = scrutinee else {
            return None;
        };
        let convert = *convert;
        let reading = self.reading(scrutinee).filter(|r| r.start == 0)?;
        let mut full = None;
        let mut empty = None;
        for (pattern, body) in arms {
            match pattern {
                Pat::Construct(1, fields) if full.is_none() => {
                    let mut names = [None, None];
                    for (name, field) in names.iter_mut().zip(fields) {
                        match field {
                            Pat::Bind(l) => *name = Some(*l),
                            Pat::Wild => {}
                            _ => return None,
                        }
                    }
                    full = Some((names, body.clone()));
                }
                Pat::Construct(0, _) | Pat::Wild if empty.is_none() => {
                    empty = Some(body.clone());
                    if matches!(pattern, Pat::Wild) {
                        break;
                    }
                }
                _ => return None,
            }
        }
        // `_` before `Cons` leaves no arm for a full list.
        let (([head, tail], mut body), empty) = (full?, empty?);
        let made = self.made.len();
        let whole = self.fresh(reading.input.clone());
        if let Some(tail) = tail.filter(|t| crate::opt::uses(&body, *t) > 0) {
            if crate::opt::uses(&body, tail) != 1 {
                return None;
            }
            body = self.expr(put(body, tail, &rest_of(convert, whole)));
            let left =
                |e: &Expr| matches!(e, Expr::Call(id, args) if *id == convert && args.len() == 2);
            if any(&body, &left) {
                // Loops made for this attempt are not reachable.
                self.made.truncate(made);
                return None;
            }
        }
        if let Some(head) = head {
            let first =
                self.element_at(&reading, Expr::Const(Value::I64(0)), Expr::Local(whole))?;
            body = Expr::Let(head, Box::new(first), Box::new(body));
        }
        let inside = self.inside(&reading, Expr::Const(Value::I64(0)), Expr::Local(whole));
        Some(Expr::Let(
            whole,
            Box::new(reading.collection),
            Box::new(Expr::Match(
                Box::new(inside),
                vec![(Pat::Construct(1, vec![]), body), (Pat::Wild, empty)],
            )),
        ))
    }
}

fn put(e: Expr, local: Local, value: &Expr) -> Expr {
    match e {
        Expr::Local(l) if l == local => value.clone(),
        e => map(e, &mut |child| put(child, local, value)),
    }
}

/// A value of a type that owns nothing, for a field that is not read.
fn unused(ty: &MT) -> Option<Expr> {
    let MT::Con(name, _) = ty else { return None };
    Some(Expr::Const(match name.as_str() {
        "std::String" => Value::str(""),
        "std::F32" => Value::F32(0.0),
        "std::F64" => Value::F64(0.0),
        _ if unboxed_numeric(ty) => crate::interp::from_i128(ty, 0).ok()?,
        _ => return None,
    }))
}

/// The arms of a match on an Option: what `Some` binds, if its arm uses that,
/// then the two bodies.
fn option_arms(arms: &[(Pat, Expr)]) -> Option<(Option<Local>, &Expr, &Expr)> {
    let mut some = None;
    let mut none = None;
    for (pattern, body) in arms {
        match pattern {
            Pat::Construct(1, fields) if some.is_none() => match fields.as_slice() {
                [Pat::Wild] => some = Some((None, body)),
                [Pat::Bind(l)] => {
                    some = Some(((crate::opt::uses(body, *l) > 0).then_some(*l), body));
                }
                _ => return None,
            },
            Pat::Construct(0, _) if none.is_none() => none = Some(body),
            Pat::Wild => {
                some = some.or(Some((None, body)));
                none = none.or(Some(body));
                break;
            }
            _ => return None,
        }
    }
    let ((payload, some), none) = (some?, none?);
    Some((payload, some, none))
}

impl Fuser<'_> {
    /// `match (loop …) { Some x -> …, None -> … }`, where the loop was made by
    /// this pass: it gives a Bool, and `x` beside it if that is used. So a
    /// search whose answer is only tested builds no Option.
    pub(super) fn tested_search(&mut self, searched: &Expr, arms: &[(Pat, Expr)]) -> Option<Expr> {
        if let Expr::Let(local, value, body) = searched {
            let inner = self.tested_search(body, arms)?;
            return Some(Expr::Let(*local, value.clone(), Box::new(inner)));
        }
        let Expr::Call(id, args) = searched else {
            return None;
        };
        let [Expr::Func(step), state] = args.as_slice() else {
            return None;
        };
        let base = self.funcs.len();
        let looped = self.made.get(id.checked_sub(base)?)?;
        if !matches!(&looped.body, Body::Prim(symbol) if symbol == "loop") {
            return None;
        }
        let MT::Con(name, found) = looped.ty.params(2).1 else {
            return None;
        };
        if name != "std::Option" {
            return None;
        }
        let found = found.first()?.clone();
        let (payload, some, none) = option_arms(arms)?;
        let truth = MT::con("std::Bool");
        let (result, missing) = match payload {
            Some(_) => {
                let missing = Expr::Record(vec![Expr::Construct(0, vec![]), unused(&found)?]);
                let fields = vec![("0".into(), truth), ("1".into(), found)];
                (MT::Record(fields), missing)
            }
            None => (truth, Expr::Construct(0, vec![])),
        };
        let mut step = self.made.get(step.checked_sub(base)?)?.clone();
        let Body::Expr(body) = step.body else {
            return None;
        };
        let body = answers(body, payload.is_some(), &missing)?;
        let state_ty = step.ty.params(1).0[0].clone();
        step.body = Body::Expr(body);
        step.ty = self.step_type(&state_ty, &result);
        let ty = fun2(&step.ty, &state_ty, &result);
        let step = self.new_func(step);
        let looped = self.prim("loop", ty, 2);
        let answer = Expr::Call(looped, vec![Expr::Func(step), state.clone()]);
        let choose = |test: Expr, some: Expr| {
            Expr::Match(
                Box::new(test),
                vec![(Pat::Construct(1, vec![]), some), (Pat::Wild, none.clone())],
            )
        };
        Some(match payload {
            None => choose(answer, some.clone()),
            Some(local) => {
                let whole = self.fresh(result);
                let field = |i| Expr::Field(Box::new(Expr::Local(whole)), i);
                let some = Expr::Let(local, Box::new(field(1)), Box::new(some.clone()));
                Expr::Let(whole, Box::new(answer), Box::new(choose(field(0), some)))
            }
        })
    }

    /// The type of a loop's step, with the shape of its result registered.
    pub(super) fn step_type(&mut self, state: &MT, result: &MT) -> MT {
        let step = MT::Con("std::Step".into(), vec![state.clone(), result.clone()]);
        // Ownership lowering needs the fields of compiler-generated variants
        // just as it needs the fields registered during monomorphization.
        self.shapes.entry(step.clone()).or_insert_with(|| {
            TypeShape::Adt(vec![
                ("Again".into(), vec![state.clone()]),
                ("Stop".into(), vec![result.clone()]),
            ])
        });
        MT::Fun(Box::new(state.clone()), Box::new(step))
    }

    /// `c | to-list | map f | … | array.from-list` fills the array directly.
    /// `made` is the array's type.
    pub(super) fn array_from(&mut self, build: FuncId, list: &Expr, made: &MT) -> Option<Expr> {
        let funcs = self.funcs;
        let mut stages = Vec::new();
        let mut filters = false;
        let mut source = list;
        while let Expr::Call(id, args) = source {
            let [stage, input] = args.as_slice() else {
                break;
            };
            match prim_sym(funcs, *id) {
                Some("map") => stages.push(stage),
                Some("filter") => filters = true,
                _ => break,
            }
            source = input;
        }
        let element = elem(made)?;
        if !element_may_stay(self.shapes, &element, &mut Vec::new()) {
            return None;
        }
        if filters {
            let empty = Expr::Call(build, vec![Expr::Construct(0, vec![])]);
            let list_ty = funcs[build].ty.params(1).0[0].clone();
            return self.fuse_chain(
                "build",
                &[empty, list.clone()],
                vec![made.clone(), list_ty],
                made.clone(),
                false,
            );
        }
        let reading = self.reading(source)?;
        // `array.map` also reuses an array that nothing else holds. Its loop
        // calls a known function directly when all it captures are numbers.
        let direct = |stage: &Expr| {
            fn_value(funcs, stage, 1).is_some_and(|(id, captures)| {
                let (types, result) = funcs[id].ty.params(captures.len() + 1);
                captures.is_empty() || types.into_iter().chain([result]).all(unboxed_numeric)
            })
        };
        if let ([only], Reads::Array, true) = (
            stages.as_slice(),
            reading.from,
            stages.first().is_some_and(|stage| direct(stage)),
        ) {
            let function = MT::Fun(Box::new(reading.element), Box::new(element));
            let ty = fun2(&function, &reading.input, made);
            let map = self.prim("array.map", ty, 2);
            return Some(Expr::Call(map, vec![(*only).clone(), reading.collection]));
        }
        self.filled(reading, &stages, made)
    }

    /// `array.fold` with one function that does the work of all stages and of
    /// the consumer, when they and the state are plain numbers. Its loop holds
    /// the array once for all elements; a state with the array does it for each.
    /// The stages and their functions are given outermost first. Without a
    /// consumer, the elements are counted.
    pub(super) fn one_fold(
        &mut self,
        consumer: Option<&(FuncId, Vec<Expr>)>,
        stages: &[(bool, (FuncId, Vec<Expr>))],
        start: &Expr,
        state: &MT,
        array: (&Expr, &MT),
    ) -> Option<Expr> {
        let funcs = self.funcs;
        let element = elem(array.1)?;
        if !unboxed_numeric(state) || !unboxed_numeric(&element) {
            return None;
        }
        let ty = MT::Fun(
            Box::new(fun2(state, &element, state)),
            Box::new(fun2(state, array.1, state)),
        );
        let fold = |step| vec![step, start.clone(), array.0.clone()];
        if let (Some((id, captures)), []) = (consumer, stages) {
            let (types, _) = funcs[*id].ty.params(captures.len());
            if !types.into_iter().all(unboxed_numeric) {
                return None;
            }
            let step = match captures.is_empty() {
                true => Expr::Func(*id),
                false => Expr::Apply(Box::new(Expr::Func(*id)), captures.clone()),
            };
            return Some(Expr::Call(self.prim("array.fold", ty, 3), fold(step)));
        }
        let mut params: Vec<MT> = Vec::new();
        let mut given: Vec<Expr> = Vec::new();
        let mut captured = |(id, captures): &(FuncId, Vec<Expr>)| {
            let (types, result) = funcs[*id].ty.params(funcs[*id].arity as usize);
            let mut args = Vec::new();
            for (capture, ty) in captures.iter().zip(types) {
                args.push(Expr::Local(params.len() as Local));
                params.push((*ty).clone());
                given.push(capture.clone());
            }
            (*id, args, result.clone())
        };
        let consumer = consumer.map(&mut captured);
        let calls: Vec<_> = stages
            .iter()
            .map(|(filter, function)| (*filter, captured(function)))
            .collect();
        if !params.iter().all(unboxed_numeric) {
            return None;
        }
        let whole = Expr::Local(params.len() as Local);
        let mut x = Expr::Local(params.len() as Local + 1);
        params.extend([state.clone(), element.clone()]);
        let mut locals = params.clone();
        let mut steps = Vec::new();
        for (filter, (id, mut args, result)) in calls.into_iter().rev() {
            args.push(x.clone());
            let call = Expr::Call(id, args);
            if filter {
                steps.push((None, call));
            } else {
                let local = locals.len() as Local;
                locals.push(result);
                steps.push((Some(local), call));
                x = Expr::Local(local);
            }
        }
        let last = match consumer {
            Some((id, mut args, _)) => {
                args.extend([whole.clone(), x]);
                Expr::Call(id, args)
            }
            None => {
                let add = self.prim("prim.add", fun2(state, state, state), 2);
                Expr::Call(add, vec![Expr::Const(Value::I64(1)), whole.clone()])
            }
        };
        let body = steps
            .into_iter()
            .rev()
            .fold(last, |body, (local, call)| match local {
                Some(local) => Expr::Let(local, Box::new(call), Box::new(body)),
                None => Expr::Match(
                    Box::new(call),
                    vec![
                        (Pat::Construct(1, vec![]), body),
                        (Pat::Wild, whole.clone()),
                    ],
                ),
            });
        let all: Vec<Func> = self.funcs.iter().chain(&self.made).cloned().collect();
        let (body, locals) = crate::opt::simplify(&all, self.shapes, body, locals, None);
        let step_ty = params.iter().rev().fold(state.clone(), |ty, p| {
            MT::Fun(Box::new(p.clone()), Box::new(ty))
        });
        let step = Expr::Func(self.new_func(Func {
            name: "fused".into(),
            arity: params.len() as u32,
            locals,
            ty: step_ty,
            body: Body::Expr(body),
        }));
        let step = match given.is_empty() {
            true => step,
            false => Expr::Apply(Box::new(step), given),
        };
        Some(Expr::Call(self.prim("array.fold", ty, 3), fold(step)))
    }

    /// An array with the elements of a reading after each of the stages, which
    /// are given outermost first.
    fn filled(&mut self, reading: Reading, stages: &[&Expr], made: &MT) -> Option<Expr> {
        let funcs = self.funcs;
        let element = elem(made)?;
        let mut functions = Vec::new();
        let mut traps = BTreeSet::new();
        for stage in stages {
            let function = fn_value(funcs, stage, 1)?;
            let can = self.beh.call(function.0, &dummy_args(funcs, function.0));
            match can {
                Some(can) => traps.extend(can),
                None if stages.len() == 1 => {}
                None => return None,
            }
            functions.push(function);
        }
        if stages.len() > 1 && traps.len() > 1 {
            return None;
        }
        // The function for one position: captures, then the collection, then
        // the position. Captures are locals and constants, so nothing moves.
        let mut params: Vec<MT> = Vec::new();
        let mut given: Vec<Expr> = Vec::new();
        let mut calls = Vec::new();
        for (id, captures) in functions.iter().rev() {
            let (types, result) = funcs[*id].ty.params(captures.len() + 1);
            let mut args = Vec::new();
            for (capture, ty) in captures.iter().zip(types) {
                args.push(Expr::Local(params.len() as Local));
                params.push((*ty).clone());
                given.push(capture.clone());
            }
            calls.push((*id, args, result.clone()));
        }
        let collection = params.len() as Local;
        let index = MT::con("std::I64");
        params.extend([reading.input.clone(), index.clone()]);
        let arity = params.len();
        let first = self.element_at(
            &reading,
            Expr::Local(collection + 1),
            Expr::Local(collection),
        )?;
        let mut locals = params.clone();
        let mut lets = vec![(arity as Local, first)];
        locals.push(reading.element.clone());
        for (id, mut args, result) in calls {
            args.push(Expr::Local(locals.len() as Local - 1));
            lets.push((locals.len() as Local, Expr::Call(id, args)));
            locals.push(result);
        }
        let value = Expr::Local(locals.len() as Local - 1);
        let body = lets.into_iter().rev().fold(value, |body, (local, value)| {
            Expr::Let(local, Box::new(value), Box::new(body))
        });
        let all: Vec<Func> = self.funcs.iter().chain(&self.made).cloned().collect();
        let (body, locals) = crate::opt::simplify(&all, self.shapes, body, locals, None);
        let ty = params.iter().rev().fold(element.clone(), |ty, p| {
            MT::Fun(Box::new(p.clone()), Box::new(ty))
        });
        let at = self.new_func(Func {
            name: "fused".into(),
            arity: arity as u32,
            locals,
            ty,
            body: Body::Expr(body),
        });
        let whole = self.fresh(reading.input.clone());
        given.push(Expr::Local(whole));
        let size = self.size_of(&reading, Expr::Local(whole));
        let function = MT::Fun(Box::new(index.clone()), Box::new(element));
        let ty = fun2(&index, &function, made);
        let generate = self.prim("array.generate", ty, 2);
        let at = Expr::Apply(Box::new(Expr::Func(at)), given);
        Some(Expr::Let(
            whole,
            Box::new(reading.collection),
            Box::new(Expr::Call(generate, vec![size, at])),
        ))
    }
}

/// A step's body with each answer `Some x` and `None` in its new form.
fn answers(e: Expr, payload: bool, missing: &Expr) -> Option<Expr> {
    Some(match e {
        Expr::Let(l, v, b) => Expr::Let(l, v, Box::new(answers(*b, payload, missing)?)),
        Expr::Trace(span, b) => Expr::Trace(span, Box::new(answers(*b, payload, missing)?)),
        Expr::Match(s, arms) => Expr::Match(
            s,
            arms.into_iter()
                .map(|(p, b)| Some((p, answers(b, payload, missing)?)))
                .collect::<Option<_>>()?,
        ),
        Expr::Construct(0, state) => Expr::Construct(0, state),
        Expr::Construct(1, result) => {
            let [Expr::Construct(tag, fields)] = result.as_slice() else {
                return None;
            };
            let answer = match (tag, fields.as_slice()) {
                (1, [x]) if payload => Expr::Record(vec![Expr::Construct(1, vec![]), x.clone()]),
                // The value found is not needed; it is a plain read.
                (1, [Expr::Local(_) | Expr::Const(_) | Expr::Field(..)]) => {
                    Expr::Construct(1, vec![])
                }
                (0, []) => missing.clone(),
                _ => return None,
            };
            Expr::Construct(1, vec![answer])
        }
        _ => return None,
    })
}
