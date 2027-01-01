//! Types, rows, and unification.
//!
//! Type variables live in a union-find style table with Rémy levels for
//! generalization. Records and effects share one row representation: a
//! sorted list of labelled entries plus an optional tail variable. Tuples are
//! records with numeric labels, and unit is the empty closed record.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};

pub use crate::ast::NatOp;

pub type TV = u32;

#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    Var(TV),
    /// Type constructor applied to arguments (possibly none). Names are
    /// canonical (`std::List`).
    Con(String, Vec<Type>),
    /// Application with a non-constructor head (higher-kinded variables).
    App(Box<Type>, Vec<Type>),
    /// Function type with the effect row performed when it is applied.
    Fun(Box<Type>, Box<Type>, Row),
    Record(Row),
    /// Type-level natural number.
    Nat(u64),
    /// Arithmetic on type-level naturals (`n + m`, `2 * n`).
    NatOp(NatOp, Box<Type>, Box<Type>),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Row {
    pub fields: Vec<(String, Type)>,
    pub tail: Option<TV>,
}

impl Row {
    pub fn closed(fields: Vec<(String, Type)>) -> Row {
        let mut r = Row { fields, tail: None };
        r.sort();
        r
    }

    pub fn empty() -> Row {
        Row::default()
    }

    pub fn sort(&mut self) {
        self.fields.sort_by(|a, b| label_cmp(&a.0, &b.0));
    }
}

/// Label order: numeric labels first (numerically), then names.
pub fn label_cmp(a: &str, b: &str) -> Ordering {
    match (a.parse::<u64>(), b.parse::<u64>()) {
        (Ok(x), Ok(y)) => x.cmp(&y),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        _ => a.cmp(b),
    }
}

impl Type {
    pub fn con(name: &str) -> Type {
        Type::Con(name.to_string(), vec![])
    }

    pub fn unit() -> Type {
        Type::Record(Row::empty())
    }

    pub fn fun(a: Type, b: Type, eff: Row) -> Type {
        Type::Fun(Box::new(a), Box::new(b), eff)
    }

    pub fn tuple(items: Vec<Type>) -> Type {
        Type::Record(Row::closed(
            items
                .into_iter()
                .enumerate()
                .map(|(i, t)| (i.to_string(), t))
                .collect(),
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An ordinary type.
    Star,
    /// A record row tail.
    Row,
    /// An effect row tail.
    Eff,
}

#[derive(Clone, Debug)]
pub struct VarInfo {
    pub bound: Option<Type>,
    pub level: u32,
    pub kind: Kind,
    /// Rigid (skolem) variables cannot be bound; they carry the source name.
    pub rigid: Option<String>,
    /// A waiting pipe may add effects to this row. Rows joined to it inherit the mark.
    pub awaited: bool,
}

/// Declared nominal record: parameter template variables and field types.
#[derive(Clone, Debug)]
pub struct RecordTemplate {
    pub params: Vec<TV>,
    pub fields: Vec<(String, Type)>,
}

#[derive(Debug)]
pub enum UnifyError {
    Mismatch(Type, Type),
    Occurs(TV, Type),
    MissingLabel(String, Kind),
    LabelOnRigid(String),
    RigidRow,
    /// An abstract size (a marker) would leave the result of its call.
    Abstract(TV, Type),
}

#[derive(Default)]
pub struct TypeTable {
    pub vars: Vec<VarInfo>,
    pub records: HashMap<String, RecordTemplate>,
    /// Equations between sizes that cannot be decided yet (they hold
    /// variables still unknown); the checker takes them and tries again
    /// when more is known (`Infer::check_sizes`).
    pub deferred: Vec<(Type, Type)>,
    /// Abstract sizes still to be chosen: a function whose result has an
    /// abstract size (`List[t] -> Vector[t, _]`) carries a marker there,
    /// which each call replaces by a fresh rigid size of its own
    /// (`open_call`). A marker anywhere else is an error
    /// (`loose_marker`).
    pub markers: HashSet<TV>,
    /// How many rigid sizes calls have chosen (to name them apart).
    pub opened: usize,
}

/// A size as a polynomial: each product of variables (sorted, with
/// repetition for powers) with its coefficient; zero terms are absent.
pub type Poly = BTreeMap<Vec<TV>, u64>;

/// What a type is as a size.
#[derive(Debug, PartialEq)]
pub enum Size {
    Poly(Poly),
    /// Not a size.
    Other,
}

fn poly_add(mut p: Poly, q: Poly) -> Poly {
    for (m, c) in q {
        *p.entry(m).or_insert(0) += c;
    }
    p
}

fn poly_mul(p: &Poly, q: &Poly) -> Poly {
    let mut out = Poly::new();
    for (m1, c1) in p {
        for (m2, c2) in q {
            let mut m = m1.clone();
            m.extend(m2);
            m.sort();
            *out.entry(m).or_insert(0) += c1 * c2;
        }
    }
    out.retain(|_, c| *c != 0);
    out
}

impl Type {
    /// `a op b`, computed when both are numbers.
    pub fn nat_op(op: NatOp, a: Type, b: Type) -> Type {
        match (&a, &b) {
            (Type::Nat(x), Type::Nat(y)) => Type::Nat(match op {
                NatOp::Add => x.saturating_add(*y),
                NatOp::Mul => x.saturating_mul(*y),
            }),
            _ => Type::NatOp(op, Box::new(a), Box::new(b)),
        }
    }

    /// A polynomial as a type: a sum of products.
    pub fn from_poly(p: &Poly) -> Type {
        let mut terms = p.iter().map(|(m, c)| {
            let mut t: Option<Type> = if *c != 1 || m.is_empty() {
                Some(Type::Nat(*c))
            } else {
                None
            };
            for v in m {
                t = Some(match t {
                    None => Type::Var(*v),
                    Some(t) => Type::NatOp(NatOp::Mul, Box::new(t), Box::new(Type::Var(*v))),
                });
            }
            t.unwrap()
        });
        let first = terms.next().unwrap_or(Type::Nat(0));
        terms.fold(first, |a, b| Type::nat_op(NatOp::Add, a, b))
    }
}

impl TypeTable {
    pub fn fresh(&mut self, kind: Kind, level: u32) -> TV {
        self.vars.push(VarInfo {
            bound: None,
            level,
            kind,
            rigid: None,
            awaited: false,
        });
        (self.vars.len() - 1) as TV
    }

    pub fn fresh_rigid(&mut self, kind: Kind, level: u32, name: &str) -> TV {
        let v = self.fresh(kind, level);
        self.vars[v as usize].rigid = Some(name.to_string());
        v
    }

    pub fn fresh_ty(&mut self, level: u32) -> Type {
        Type::Var(self.fresh(Kind::Star, level))
    }

    pub fn fresh_eff(&mut self, level: u32) -> Row {
        Row {
            fields: vec![],
            tail: Some(self.fresh(Kind::Eff, level)),
        }
    }

    /// A fresh marker for an abstract size (see `markers`).
    pub fn fresh_marker(&mut self, name: &str) -> TV {
        let v = self.fresh_rigid(Kind::Star, 0, name);
        self.markers.insert(v);
        v
    }

    /// The type of a function at a call: when the call gives the final
    /// result and that result holds markers, each marker becomes a fresh
    /// rigid size, so results of different calls have different sizes.
    pub fn open_call(&mut self, f: &Type, level: u32) -> Type {
        let Type::Fun(a, b, e) = self.resolve(f) else {
            return f.clone();
        };
        if matches!(self.resolve(&b), Type::Fun(..)) {
            return Type::Fun(a, b, e);
        }
        let b = self.zonk(&b);
        let mut fv = Vec::new();
        self.free_vars(&b, &mut fv);
        let mut map = HashMap::new();
        fv.retain(|v| self.markers.contains(v));
        for v in fv {
            self.opened += 1;
            let name = format!(
                "{}{}",
                self.vars[v as usize].rigid.clone().unwrap(),
                self.opened
            );
            map.insert(v, Type::Var(self.fresh_rigid(Kind::Star, level, &name)));
        }
        if map.is_empty() {
            return Type::Fun(a, Box::new(b), e);
        }
        Type::Fun(a, Box::new(Self::subst(&b, &map)), e)
    }

    /// The final result of a function type with the markers there
    /// replaced by fresh rigid sizes (what one call of the whole chain
    /// gives).
    pub fn open_final(&mut self, t: &Type, level: u32) -> Type {
        match self.resolve(t) {
            Type::Fun(a, b, e) if matches!(self.resolve(&b), Type::Fun(..)) => {
                Type::Fun(a, Box::new(self.open_final(&b, level)), e)
            }
            Type::Fun(..) => self.open_call(t, level),
            other => other,
        }
    }

    /// A marker in `t` that is not in the final result of its function
    /// spine: an abstract size no call chooses.
    pub fn loose_marker(&self, t: &Type) -> Option<TV> {
        match self.resolve(t) {
            Type::Fun(a, b, _) => self.any_marker(&a).or_else(|| match self.resolve(&b) {
                Type::Fun(..) => self.loose_marker(&b),
                _ => None,
            }),
            other => self.any_marker(&other),
        }
    }

    fn any_marker(&self, t: &Type) -> Option<TV> {
        let mut fv = Vec::new();
        self.free_vars(t, &mut fv);
        fv.into_iter().find(|v| self.markers.contains(v))
    }

    pub fn is_rigid(&self, v: TV) -> bool {
        self.vars[v as usize].rigid.is_some()
    }

    fn bind(&mut self, v: TV, t: Type) {
        if self.vars[v as usize].awaited {
            if let Type::Record(row) = &t {
                self.await_row(row);
            }
        }
        self.vars[v as usize].bound = Some(t);
    }

    /// Follow variable bindings at the head and normalize constructor
    /// applications.
    pub fn resolve(&self, t: &Type) -> Type {
        let mut t = t.clone();
        loop {
            match t {
                Type::Var(v) => match &self.vars[v as usize].bound {
                    Some(b) => t = b.clone(),
                    None => return t,
                },
                Type::App(head, args) => {
                    let h = self.resolve(&head);
                    match h {
                        Type::Con(n, mut a) => {
                            a.extend(args);
                            return Type::Con(n, a);
                        }
                        Type::App(h2, mut a) => {
                            a.extend(args);
                            return Type::App(h2, a);
                        }
                        other => return Type::App(Box::new(other), args),
                    }
                }
                _ => return t,
            }
        }
    }

    /// Follow only variable bindings, borrowing the first unbound variable or
    /// non-variable node. Constructor applications are normalized by the walk.
    pub fn follow_bindings<'a>(&'a self, mut t: &'a Type) -> &'a Type {
        while let Type::Var(v) = t {
            match &self.vars[*v as usize].bound {
                Some(bound) => t = bound,
                None => break,
            }
        }
        t
    }

    /// The unbound variable at the end of a row.
    pub fn row_tail(&self, r: &Row) -> Option<TV> {
        let mut tail = r.tail;
        while let Some(v) = tail {
            match &self.vars[v as usize].bound {
                Some(Type::Record(next)) => tail = next.tail,
                Some(other) => panic!("row variable bound to non-row {:?}", other),
                None => break,
            }
        }
        tail
    }

    /// Record that a waiting pipe may add effects to this row.
    pub fn await_row(&mut self, r: &Row) {
        if let Some(v) = self.row_tail(r) {
            self.vars[v as usize].awaited = true;
        }
    }

    /// Flatten a row by following bound tail variables.
    pub fn flatten_row(&self, r: &Row) -> Row {
        let mut fields = r.fields.clone();
        let mut tail = r.tail;
        while let Some(v) = tail {
            match &self.vars[v as usize].bound {
                Some(Type::Record(r2)) => {
                    fields.extend(r2.fields.iter().cloned());
                    tail = r2.tail;
                }
                Some(other) => panic!("row variable bound to non-row {:?}", other),
                None => break,
            }
        }
        let mut row = Row { fields, tail };
        row.sort();
        row
    }

    /// Fully substitute bound variables.
    pub fn zonk(&self, t: &Type) -> Type {
        match self.follow_bindings(t) {
            Type::Var(v) => Type::Var(*v),
            Type::Con(n, args) => Type::Con(n.clone(), args.iter().map(|a| self.zonk(a)).collect()),
            Type::App(h, args) => {
                let head = self.zonk(h);
                let arguments = args.iter().map(|a| self.zonk(a));
                match head {
                    Type::Con(name, mut preceding) => {
                        preceding.extend(arguments);
                        Type::Con(name, preceding)
                    }
                    Type::App(head, mut preceding) => {
                        preceding.extend(arguments);
                        Type::App(head, preceding)
                    }
                    other => Type::App(Box::new(other), arguments.collect()),
                }
            }
            Type::Fun(a, b, e) => Type::Fun(
                Box::new(self.zonk(a)),
                Box::new(self.zonk(b)),
                self.zonk_row(e),
            ),
            Type::Record(r) => Type::Record(self.zonk_row(r)),
            Type::Nat(n) => Type::Nat(*n),
            Type::NatOp(op, a, b) => Type::nat_op(*op, self.zonk(a), self.zonk(b)),
        }
    }

    pub fn zonk_row(&self, r: &Row) -> Row {
        let r = self.flatten_row(r);
        Row {
            fields: r
                .fields
                .iter()
                .map(|(l, t)| (l.clone(), self.zonk(t)))
                .collect(),
            tail: r.tail,
        }
    }

    /// Collect unbound variables in order of first appearance.
    pub fn free_vars(&self, t: &Type, out: &mut Vec<TV>) {
        match self.follow_bindings(t) {
            Type::Var(v) => {
                if !out.contains(v) {
                    out.push(*v)
                }
            }
            Type::Con(_, args) => args.iter().for_each(|a| self.free_vars(a, out)),
            Type::App(h, args) => {
                self.free_vars(h, out);
                args.iter().for_each(|a| self.free_vars(a, out));
            }
            Type::Fun(a, b, e) => {
                self.free_vars(a, out);
                self.free_vars(b, out);
                self.free_vars_row(e, out);
            }
            Type::Record(r) => self.free_vars_row(r, out),
            Type::Nat(_) => {}
            Type::NatOp(_, a, b) => {
                self.free_vars(a, out);
                self.free_vars(b, out);
            }
        }
    }

    pub fn free_vars_row(&self, r: &Row, out: &mut Vec<TV>) {
        let r = self.flatten_row(r);
        for (_, t) in &r.fields {
            self.free_vars(t, out);
        }
        if let Some(v) = r.tail {
            if !out.contains(&v) {
                out.push(v);
            }
        }
    }

    /// Occurs check plus level adjustment.
    fn occurs_adjust(&mut self, v: TV, t: &Type, level: u32) -> bool {
        let mut fv = Vec::new();
        self.free_vars(t, &mut fv);
        for w in fv {
            if w == v {
                return true;
            }
            let info = &mut self.vars[w as usize];
            if info.level > level {
                info.level = level;
            }
        }
        false
    }

    /// Substitute template variables.
    pub fn subst(t: &Type, map: &HashMap<TV, Type>) -> Type {
        match t {
            Type::Var(v) => map.get(v).cloned().unwrap_or(Type::Var(*v)),
            Type::Con(n, args) => Type::Con(
                n.clone(),
                args.iter().map(|a| Self::subst(a, map)).collect(),
            ),
            Type::App(h, args) => Type::App(
                Box::new(Self::subst(h, map)),
                args.iter().map(|a| Self::subst(a, map)).collect(),
            ),
            Type::Fun(a, b, e) => Type::Fun(
                Box::new(Self::subst(a, map)),
                Box::new(Self::subst(b, map)),
                Self::subst_row(e, map),
            ),
            Type::Record(r) => Type::Record(Self::subst_row(r, map)),
            Type::Nat(n) => Type::Nat(*n),
            Type::NatOp(op, a, b) => Type::nat_op(*op, Self::subst(a, map), Self::subst(b, map)),
        }
    }

    pub fn subst_row(r: &Row, map: &HashMap<TV, Type>) -> Row {
        let mut fields: Vec<(String, Type)> = r
            .fields
            .iter()
            .map(|(l, t)| (l.clone(), Self::subst(t, map)))
            .collect();
        let mut tail = r.tail;
        if let Some(v) = r.tail {
            if let Some(rep) = map.get(&v) {
                match rep {
                    Type::Var(w) => tail = Some(*w),
                    Type::Record(r2) => {
                        fields.extend(r2.fields.iter().cloned());
                        tail = r2.tail;
                    }
                    _ => panic!("row substitution with non-row"),
                }
            }
        }
        let mut row = Row { fields, tail };
        row.sort();
        row
    }

    /// Expand a nominal record type to its closed structural row.
    pub fn expand_record(&self, name: &str, args: &[Type]) -> Option<Row> {
        let tpl = self.records.get(name)?;
        let map: HashMap<TV, Type> = tpl
            .params
            .iter()
            .cloned()
            .zip(args.iter().cloned())
            .collect();
        Some(Row::closed(
            tpl.fields
                .iter()
                .map(|(l, t)| (l.clone(), Self::subst(t, &map)))
                .collect(),
        ))
    }

    pub fn unify(&mut self, a: &Type, b: &Type) -> Result<(), UnifyError> {
        let (original_a, original_b) = (a, b);
        let a = self.resolve(a);
        let b = self.resolve(b);
        match (&a, &b) {
            (Type::Var(x), Type::Var(y)) if x == y => Ok(()),
            (Type::Var(x), _) if !self.is_rigid(*x) => {
                let target = if matches!((&b, original_b), (Type::Record(_), Type::Var(_))) {
                    original_b
                } else {
                    &b
                };
                self.bind_var(*x, target)
            }
            (_, Type::Var(y)) if !self.is_rigid(*y) => {
                let target = if matches!((&a, original_a), (Type::Record(_), Type::Var(_))) {
                    original_a
                } else {
                    &a
                };
                self.bind_var(*y, target)
            }
            (Type::Con(n, xs), Type::Con(m, ys)) if n == m && xs.len() == ys.len() => {
                for (x, y) in xs.iter().zip(ys) {
                    self.unify(x, y)?;
                }
                Ok(())
            }
            (Type::Con(n, xs), Type::Record(r)) | (Type::Record(r), Type::Con(n, xs))
                if self.records.contains_key(n) =>
            {
                let row = self.expand_record(n, xs).unwrap();
                self.unify_row(&row, r, Kind::Row)?;
                let nominal = Type::Con(n.clone(), xs.clone());
                self.refine_record_variable(original_a, &nominal)?;
                self.refine_record_variable(original_b, &nominal)
            }
            (Type::Con(n, xs), Type::App(h, ys)) | (Type::App(h, ys), Type::Con(n, xs)) => {
                if ys.len() > xs.len() {
                    return Err(UnifyError::Mismatch(a.clone(), b.clone()));
                }
                let k = xs.len() - ys.len();
                self.unify(h, &Type::Con(n.clone(), xs[..k].to_vec()))?;
                for (x, y) in xs[k..].iter().zip(ys) {
                    self.unify(x, y)?;
                }
                Ok(())
            }
            (Type::App(h1, xs), Type::App(h2, ys)) if xs.len() == ys.len() => {
                self.unify(h1, h2)?;
                for (x, y) in xs.iter().zip(ys) {
                    self.unify(x, y)?;
                }
                Ok(())
            }
            (Type::Fun(a1, r1, e1), Type::Fun(a2, r2, e2)) => {
                self.unify(a1, a2)?;
                self.unify(r1, r2)?;
                self.unify_row(e1, e2, Kind::Eff)
            }
            (Type::Record(r1), Type::Record(r2)) => {
                self.unify_row(r1, r2, Kind::Row)?;
                if let (Some(left), Some(right)) = (
                    self.record_variable(original_a),
                    self.record_variable(original_b),
                ) {
                    if left != right {
                        self.replace_record_binding(left, &Type::Var(right))?;
                    }
                }
                Ok(())
            }
            (Type::Nat(x), Type::Nat(y)) if x == y => Ok(()),
            (Type::NatOp(..), _) | (_, Type::NatOp(..)) => self.unify_size(&a, &b),
            _ => Err(UnifyError::Mismatch(a.clone(), b.clone())),
        }
    }

    /// `t` as a size.
    pub fn size(&self, t: &Type) -> Size {
        match self.resolve(t) {
            Type::Nat(n) => {
                let mut p = Poly::new();
                if n != 0 {
                    p.insert(vec![], n);
                }
                Size::Poly(p)
            }
            Type::Var(v) => Size::Poly(Poly::from([(vec![v], 1)])),
            Type::NatOp(op, a, b) => match (self.size(&a), self.size(&b)) {
                (Size::Other, _) | (_, Size::Other) => Size::Other,
                (Size::Poly(p), Size::Poly(q)) => Size::Poly(match op {
                    NatOp::Add => poly_add(p, q),
                    NatOp::Mul => poly_mul(&p, &q),
                }),
            },
            _ => Size::Other,
        }
    }

    /// Unify sizes, one of them computed (`n + m`): equal polynomials
    /// unify; an equation in one unknown variable (`v + 2 = m + 3`) binds
    /// it when its value is a natural (`v = m + 1`); an equation of known
    /// sizes that differ is an error; any other is deferred until more is
    /// known.
    fn unify_size(&mut self, a: &Type, b: &Type) -> Result<(), UnifyError> {
        let mismatch = || UnifyError::Mismatch(a.clone(), b.clone());
        let (p, q) = match (self.size(a), self.size(b)) {
            (Size::Poly(p), Size::Poly(q)) => (p, q),
            _ => return Err(mismatch()),
        };
        if p == q {
            return Ok(());
        }
        // p - q, as signed coefficients
        let mut d: BTreeMap<Vec<TV>, i128> = BTreeMap::new();
        for (m, c) in &p {
            *d.entry(m.clone()).or_insert(0) += *c as i128;
        }
        for (m, c) in &q {
            *d.entry(m.clone()).or_insert(0) -= *c as i128;
        }
        d.retain(|_, c| *c != 0);
        let flexible = |t: &TypeTable, m: &[TV]| m.iter().any(|v| !t.is_rigid(*v));
        let unknown: Vec<&Vec<TV>> = d.keys().filter(|m| flexible(self, m)).collect();
        if unknown.is_empty() {
            // only numbers and the signature's sizes: they must agree as
            // polynomials, whatever the sizes are
            return Err(mismatch());
        }
        // c·v + rest = 0, with v unknown and absent from rest
        if let [m] = unknown.as_slice() {
            if let [v] = m.as_slice() {
                let v = *v;
                let c = d[*m];
                let rest: Vec<(Vec<TV>, i128)> = d
                    .iter()
                    .filter(|(k, _)| *k != *m)
                    .map(|(k, x)| (k.clone(), *x))
                    .collect();
                if rest.iter().all(|(k, _)| !k.contains(&v)) {
                    // v = -rest / c, which must be a polynomial with natural
                    // coefficients
                    let mut val = Poly::new();
                    let mut ok = true;
                    for (k, x) in &rest {
                        let y = -x;
                        if y % c != 0 || y / c < 0 {
                            ok = false;
                            break;
                        }
                        val.insert(k.clone(), (y / c) as u64);
                    }
                    if ok {
                        return self.bind_var(v, &Type::from_poly(&val));
                    }
                    // the rest is numbers and rigid sizes, so no size fits
                    // v, now or later (`v + 1 = m` with m rigid)
                    return Err(mismatch());
                }
            }
        }
        self.deferred.push((a.clone(), b.clone()));
        Ok(())
    }

    /// Find the ordinary type variable carrying a structural record constraint.
    /// Row-tail variables are not value types and must never acquire a name.
    fn record_variable(&self, original: &Type) -> Option<TV> {
        let Type::Var(mut v) = original.clone() else {
            return None;
        };
        while let Some(Type::Var(next)) = self.vars[v as usize].bound {
            v = next;
        }
        (self.vars[v as usize].kind == Kind::Star
            && matches!(self.vars[v as usize].bound, Some(Type::Record(_))))
        .then_some(v)
    }

    /// A structural requirement learned through a variable must not erase a
    /// later named-record constraint. Keep every alias attached to that name
    /// after checking the fields. Literal row types remain rows.
    fn refine_record_variable(
        &mut self,
        original: &Type,
        nominal: &Type,
    ) -> Result<(), UnifyError> {
        if let Some(v) = self.record_variable(original) {
            self.replace_record_binding(v, nominal)?;
        }
        Ok(())
    }

    fn replace_record_binding(&mut self, v: TV, target: &Type) -> Result<(), UnifyError> {
        // Check occurrence and levels against an unbound root, including
        // phantom nominal parameters that do not appear in any record field.
        let structural = self.vars[v as usize].bound.take();
        if let Err(error) = self.bind_var(v, target) {
            self.vars[v as usize].bound = structural;
            return Err(error);
        }
        Ok(())
    }

    fn bind_var(&mut self, v: TV, t: &Type) -> Result<(), UnifyError> {
        if let Some(m) = self.loose_marker(t) {
            return Err(UnifyError::Abstract(m, t.clone()));
        }
        let level = self.vars[v as usize].level;
        if self.occurs_adjust(v, t, level) {
            return Err(UnifyError::Occurs(v, t.clone()));
        }
        self.bind(v, t.clone());
        Ok(())
    }

    pub fn unify_row(&mut self, r1: &Row, r2: &Row, kind: Kind) -> Result<(), UnifyError> {
        let r1 = self.flatten_row(r1);
        let r2 = self.flatten_row(r2);
        let m1: BTreeMap<&str, &Type> = r1.fields.iter().map(|(l, t)| (l.as_str(), t)).collect();
        let m2: BTreeMap<&str, &Type> = r2.fields.iter().map(|(l, t)| (l.as_str(), t)).collect();
        let mut only1 = Vec::new();
        let mut only2 = Vec::new();
        let mut common = Vec::new();
        for (l, t) in &r1.fields {
            match m2.get(l.as_str()) {
                Some(t2) => common.push((t.clone(), (*t2).clone())),
                None => only1.push((l.clone(), t.clone())),
            }
        }
        for (l, t) in &r2.fields {
            if !m1.contains_key(l.as_str()) {
                only2.push((l.clone(), t.clone()));
            }
        }
        for (a, b) in common {
            self.unify(&a, &b)?;
        }
        // Payload unification can bind an outer row's tail (for example a
        // function effect variable also used as the enclosing State tail).
        // Recompute differences before binding those tails, preserving the
        // newly required labels instead of overwriting their bindings.
        if r1
            .tail
            .is_some_and(|v| self.vars[v as usize].bound.is_some())
            || r2
                .tail
                .is_some_and(|v| self.vars[v as usize].bound.is_some())
        {
            return self.unify_row(&r1, &r2, kind);
        }
        let missing = |only: &Vec<(String, Type)>| -> UnifyError {
            UnifyError::MissingLabel(only[0].0.clone(), kind)
        };
        match (r1.tail, r2.tail) {
            (None, None) => {
                if !only1.is_empty() {
                    return Err(missing(&only1));
                }
                if !only2.is_empty() {
                    return Err(missing(&only2));
                }
                Ok(())
            }
            (Some(t1), None) => {
                if !only1.is_empty() {
                    return Err(missing(&only1));
                }
                self.bind_row_tail(t1, only2, None)
            }
            (None, Some(t2)) => {
                if !only2.is_empty() {
                    return Err(missing(&only2));
                }
                self.bind_row_tail(t2, only1, None)
            }
            (Some(t1), Some(t2)) if t1 == t2 => {
                if !only1.is_empty() || !only2.is_empty() {
                    return Err(UnifyError::RigidRow);
                }
                Ok(())
            }
            (Some(t1), Some(t2)) => {
                let rig1 = self.is_rigid(t1);
                let rig2 = self.is_rigid(t2);
                match (rig1, rig2) {
                    (true, true) => Err(UnifyError::RigidRow),
                    (true, false) => {
                        if !only2.is_empty() {
                            return Err(UnifyError::LabelOnRigid(only2[0].0.clone()));
                        }
                        self.bind_row_tail(t2, only1, Some(t1))
                    }
                    (false, true) => {
                        if !only1.is_empty() {
                            return Err(UnifyError::LabelOnRigid(only1[0].0.clone()));
                        }
                        self.bind_row_tail(t1, only2, Some(t2))
                    }
                    (false, false) => {
                        let level = self.vars[t1 as usize]
                            .level
                            .min(self.vars[t2 as usize].level);
                        let k = self.vars[t1 as usize].kind;
                        let t3 = self.fresh(k, level);
                        self.bind_row_tail(t1, only2, Some(t3))?;
                        self.bind_row_tail(t2, only1, Some(t3))
                    }
                }
            }
        }
    }

    fn bind_row_tail(
        &mut self,
        v: TV,
        fields: Vec<(String, Type)>,
        tail: Option<TV>,
    ) -> Result<(), UnifyError> {
        if self.is_rigid(v) {
            if fields.is_empty() && tail.is_none() {
                return Err(UnifyError::RigidRow);
            }
            if !fields.is_empty() {
                return Err(UnifyError::LabelOnRigid(fields[0].0.clone()));
            }
            return Err(UnifyError::RigidRow);
        }
        let mut row = Row { fields, tail };
        row.sort();
        let t = Type::Record(row);
        self.bind_var(v, &t)
    }
}

/// Human-readable type printing with stable variable names.
pub struct Printer<'a> {
    pub table: &'a TypeTable,
    names: HashMap<TV, String>,
    counts: HashMap<TV, usize>,
    next: [usize; 3],
    /// Sizes chosen by calls shown so far (numbered per printer).
    opened: usize,
}

impl<'a> Printer<'a> {
    pub fn new(table: &'a TypeTable) -> Self {
        Printer {
            table,
            names: HashMap::new(),
            counts: HashMap::new(),
            next: [0; 3],
            opened: 0,
        }
    }

    /// Prepare for printing `ts` together (so shared variables get the same
    /// names and lone effect tails can be hidden).
    pub fn prepare(&mut self, ts: &[&Type]) {
        for t in ts {
            let z = self.table.zonk(t);
            self.count(&z);
        }
    }

    fn count(&mut self, t: &Type) {
        match t {
            Type::Var(v) => *self.counts.entry(*v).or_default() += 1,
            Type::Con(_, a) => a.iter().for_each(|x| self.count(x)),
            Type::App(h, a) => {
                self.count(h);
                a.iter().for_each(|x| self.count(x));
            }
            Type::Fun(a, b, e) => {
                self.count(a);
                self.count(b);
                self.count_row(e);
            }
            Type::Record(r) => self.count_row(r),
            Type::Nat(_) => {}
            Type::NatOp(_, a, b) => {
                self.count(a);
                self.count(b);
            }
        }
    }

    fn count_row(&mut self, r: &Row) {
        for (_, t) in &r.fields {
            self.count(t);
        }
        if let Some(v) = r.tail {
            *self.counts.entry(v).or_default() += 1;
        }
    }

    fn var_name(&mut self, v: TV) -> String {
        if let Some(n) = self.names.get(&v) {
            return n.clone();
        }
        if let Some(n) = &self.table.vars[v as usize].rigid {
            // a size a call chose (`TypeTable::open_call`): numbered here
            if n.starts_with('_') && n.ends_with(|c: char| c.is_ascii_digit()) {
                self.opened += 1;
                let name = format!(
                    "{}{}",
                    n.trim_end_matches(|c: char| c.is_ascii_digit()),
                    self.opened
                );
                self.names.insert(v, name.clone());
                return name;
            }
            return n.clone();
        }
        let kind = self.table.vars[v as usize].kind;
        let k = kind as usize;
        let i = self.next[k];
        self.next[k] += 1;
        let name = match kind {
            Kind::Star => {
                let letters = b"abcdfghijklmnopqstuvwxyz";
                let l = letters[i % letters.len()] as char;
                if i < letters.len() {
                    l.to_string()
                } else {
                    format!("{}{}", l, i / letters.len())
                }
            }
            Kind::Row | Kind::Eff => {
                let base = if kind == Kind::Row { "r" } else { "e" };
                if i == 0 {
                    base.to_string()
                } else {
                    format!("{}{}", base, i)
                }
            }
        };
        self.names.insert(v, name.clone());
        name
    }

    pub fn show(&mut self, t: &Type) -> String {
        let z = self.table.zonk(t);
        if self.counts.is_empty() {
            self.count(&z);
        }
        self.go(&z)
    }

    fn go(&mut self, t: &Type) -> String {
        match t {
            Type::Fun(a, b, e) => {
                let lhs = self.atom_or_paren(a, true);
                let rhs = self.go(b);
                let eff = self.effects(e);
                if eff.is_empty() {
                    format!("{} -> {}", lhs, rhs)
                } else {
                    format!("{} -> {} ! {}", lhs, rhs, eff)
                }
            }
            _ => self.atom(t),
        }
    }

    fn atom_or_paren(&mut self, t: &Type, fun_needs_paren: bool) -> String {
        match t {
            Type::Fun(..) if fun_needs_paren => format!("({})", self.go(t)),
            _ => self.atom(t),
        }
    }

    fn effects(&mut self, e: &Row) -> String {
        let labels: Vec<String> = e
            .fields
            .iter()
            .map(|(l, t)| match t {
                Type::Record(r) if r.fields.is_empty() && r.tail.is_none() => l.clone(),
                _ => format!("{}[{}]", l, self.go(t)),
            })
            .collect();
        let tail = match e.tail {
            Some(v) if self.counts.get(&v).copied().unwrap_or(0) > 1 || self.table.is_rigid(v) => {
                Some(self.var_name(v))
            }
            _ => None,
        };
        match (labels.is_empty(), tail) {
            (true, None) => String::new(),
            (true, Some(t)) => t,
            (false, None) => format!("{{{}}}", labels.join(", ")),
            (false, Some(t)) => format!("{{{} | {}}}", labels.join(", "), t),
        }
    }

    fn atom(&mut self, t: &Type) -> String {
        match t {
            Type::Var(v) => self.var_name(*v),
            Type::Con(n, args) => {
                let short = display_name(n);
                if args.is_empty() {
                    short
                } else {
                    let a: Vec<String> = args.iter().map(|x| self.go(x)).collect();
                    format!("{}[{}]", short, a.join(", "))
                }
            }
            Type::App(h, args) => {
                let h = self.atom(h);
                let a: Vec<String> = args.iter().map(|x| self.go(x)).collect();
                format!("{}[{}]", h, a.join(", "))
            }
            Type::Fun(..) => format!("({})", self.go(t)),
            Type::Nat(n) => n.to_string(),
            Type::NatOp(op, a, b) => {
                // `*` binds tighter than `+`
                let side = |p: &mut Self, x: &Type| match (op, x) {
                    (NatOp::Mul, Type::NatOp(NatOp::Add, ..)) => format!("({})", p.atom(x)),
                    _ => p.atom(x),
                };
                let (l, r) = (side(self, a), side(self, b));
                format!("{} {} {}", l, op.text(), r)
            }
            Type::Record(r) => {
                let is_tuple = r.tail.is_none()
                    && !r.fields.is_empty()
                    && r.fields.len() > 1
                    && r.fields
                        .iter()
                        .enumerate()
                        .all(|(i, (l, _))| *l == i.to_string());
                if r.fields.is_empty() && r.tail.is_none() {
                    return "()".into();
                }
                if is_tuple {
                    let items: Vec<String> = r.fields.iter().map(|(_, t)| self.go(t)).collect();
                    return format!("({})", items.join(", "));
                }
                let fs: Vec<String> = r
                    .fields
                    .iter()
                    .map(|(l, t)| format!("{}: {}", l, self.go(t)))
                    .collect();
                match r.tail {
                    Some(v) => format!("{{{} | {}}}", fs.join(", "), self.var_name(v)),
                    None => format!("{{{}}}", fs.join(", ")),
                }
            }
        }
    }
}

/// Strip the module prefix from a canonical name for display.
pub fn display_name(n: &str) -> String {
    match n.split_once("::") {
        Some((m, rest)) if m == "std" || m == "main" => rest.to_string(),
        Some((m, rest)) => format!("{}.{}", m, rest),
        None => n.to_string(),
    }
}

/// Set of variables, used for generalization bookkeeping.
pub type VarSet = HashSet<TV>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_walks_follow_long_alias_chains_without_recursive_binding_steps() {
        let mut table = TypeTable::default();
        let aliases: Vec<_> = (0..10_000).map(|_| table.fresh(Kind::Star, 1)).collect();
        for pair in aliases.windows(2) {
            table.bind(pair[0], Type::Var(pair[1]));
        }
        let first = Type::Var(aliases[0]);
        let last = *aliases.last().unwrap();
        let mut variables = Vec::new();
        table.free_vars(&first, &mut variables);
        assert_eq!(variables, vec![last]);
        assert_eq!(table.zonk(&first), Type::Var(last));
        table.bind(last, Type::con("I64"));
        variables.clear();
        table.free_vars(&first, &mut variables);
        assert!(variables.is_empty());
        assert_eq!(table.zonk(&first), Type::con("I64"));
    }

    #[test]
    fn type_walks_preserve_nested_application_order_and_normalization() {
        let mut table = TypeTable::default();
        let a = table.fresh(Kind::Star, 1);
        let b = table.fresh(Kind::Star, 1);
        let head = table.fresh(Kind::Star, 1);
        table.bind(head, Type::Con("Triple".into(), vec![Type::Var(a)]));
        let input = Type::App(
            Box::new(Type::App(Box::new(Type::Var(head)), vec![Type::Var(b)])),
            vec![Type::Var(a)],
        );
        let mut variables = Vec::new();
        table.free_vars(&input, &mut variables);
        assert_eq!(variables, vec![a, b]);
        assert_eq!(
            table.zonk(&input),
            Type::Con(
                "Triple".into(),
                vec![Type::Var(a), Type::Var(b), Type::Var(a)]
            )
        );
        table.bind(a, Type::con("I64"));
        table.bind(b, Type::con("Bool"));
        assert_eq!(
            table.zonk(&input),
            Type::Con(
                "Triple".into(),
                vec![Type::con("I64"), Type::con("Bool"), Type::con("I64")]
            )
        );
        let open_head = Type::App(
            Box::new(Type::Var(table.fresh(Kind::Star, 1))),
            vec![Type::Nat(3)],
        );
        assert_eq!(table.zonk(&open_head), open_head);
    }

    #[test]
    fn type_walks_keep_numeric_row_order_open_tails_and_effects() {
        let mut table = TypeTable::default();
        let a = table.fresh(Kind::Star, 1);
        let b = table.fresh(Kind::Star, 1);
        let c = table.fresh(Kind::Star, 1);
        let tail = table.fresh(Kind::Row, 1);
        let open = table.fresh(Kind::Row, 1);
        table.bind(
            tail,
            Type::Record(Row {
                fields: vec![("3".into(), Type::Var(c))],
                tail: Some(open),
            }),
        );
        let row = Row {
            fields: vec![("10".into(), Type::Var(a)), ("2".into(), Type::Var(b))],
            tail: Some(tail),
        };
        let input = Type::Record(row.clone());
        let mut variables = Vec::new();
        table.free_vars(&input, &mut variables);
        assert_eq!(variables, vec![b, c, a, open]);
        table.bind(b, Type::con("I64"));
        let expected = Row {
            fields: vec![
                ("2".into(), Type::con("I64")),
                ("3".into(), Type::Var(c)),
                ("10".into(), Type::Var(a)),
            ],
            tail: Some(open),
        };
        assert_eq!(table.zonk(&input), Type::Record(expected.clone()));
        let function = Type::Fun(Box::new(Type::Var(c)), Box::new(Type::Var(a)), row);
        variables = vec![a];
        table.free_vars(&function, &mut variables);
        assert_eq!(variables, vec![a, c, open]);
        assert_eq!(
            table.zonk(&function),
            Type::Fun(Box::new(Type::Var(c)), Box::new(Type::Var(a)), expected)
        );
    }

    #[test]
    fn type_walks_normalize_naturals_and_reject_recursive_types() {
        let mut table = TypeTable::default();
        let n = table.fresh(Kind::Star, 1);
        table.bind(n, Type::Nat(4));
        let sum = Type::NatOp(NatOp::Add, Box::new(Type::Var(n)), Box::new(Type::Nat(3)));
        assert_eq!(table.zonk(&sum), Type::Nat(7));
        let mut variables = Vec::new();
        table.free_vars(&sum, &mut variables);
        assert!(variables.is_empty());
        let variable = Type::Var(table.fresh(Kind::Star, 1));
        let recursive = Type::Fun(
            Box::new(variable.clone()),
            Box::new(Type::con("I64")),
            Row::default(),
        );
        assert!(matches!(
            table.unify(&variable, &recursive),
            Err(UnifyError::Occurs(_, _))
        ));
        assert_eq!(table.zonk(&variable), variable);
    }

    #[test]
    fn nominal_constraints_preserve_structural_variable_aliases() {
        let mut table = TypeTable::default();
        for name in ["Gauge", "Other"] {
            table.records.insert(
                name.into(),
                RecordTemplate {
                    params: vec![],
                    fields: vec![("value".into(), Type::con("I64"))],
                },
            );
        }
        let record = Type::Var(table.fresh(Kind::Star, 1));
        let alias = Type::Var(table.fresh(Kind::Star, 1));
        let tail = table.fresh(Kind::Row, 1);
        table
            .unify(
                &record,
                &Type::Record(Row {
                    fields: vec![("value".into(), Type::con("I64"))],
                    tail: Some(tail),
                }),
            )
            .unwrap();
        table.unify(&alias, &record).unwrap();
        table.unify(&alias, &Type::con("Gauge")).unwrap();
        assert_eq!(table.resolve(&record), Type::con("Gauge"));
        assert_eq!(table.resolve(&alias), Type::con("Gauge"));
        assert!(table.unify(&record, &Type::con("Other")).is_err());
    }

    #[test]
    fn independently_inferred_field_constraints_share_nominal_identity() {
        let mut table = TypeTable::default();
        table.records.insert(
            "Gauge".into(),
            RecordTemplate {
                params: vec![],
                fields: vec![("value".into(), Type::con("I64"))],
            },
        );
        let left = Type::Var(table.fresh(Kind::Star, 1));
        let right = Type::Var(table.fresh(Kind::Star, 1));
        for input in [&left, &right] {
            let tail = table.fresh(Kind::Row, 1);
            table
                .unify(
                    input,
                    &Type::Record(Row {
                        fields: vec![("value".into(), Type::con("I64"))],
                        tail: Some(tail),
                    }),
                )
                .unwrap();
        }
        table.unify(&left, &right).unwrap();
        table.unify(&left, &Type::con("Gauge")).unwrap();
        assert_eq!(table.resolve(&right), Type::con("Gauge"));
    }

    #[test]
    fn nominal_refinement_rejects_phantom_occurrence() {
        let mut table = TypeTable::default();
        let parameter = table.fresh(Kind::Star, 1);
        table.records.insert(
            "Phantom".into(),
            RecordTemplate {
                params: vec![parameter],
                fields: vec![],
            },
        );
        let record = Type::Var(table.fresh(Kind::Star, 1));
        table.unify(&record, &Type::unit()).unwrap();
        assert!(matches!(
            table.unify(&record, &Type::Con("Phantom".into(), vec![record.clone()])),
            Err(UnifyError::Occurs(_, _))
        ));
        assert_eq!(table.resolve(&record), Type::unit());
    }
}
