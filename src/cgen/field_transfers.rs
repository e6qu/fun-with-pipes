//! Move the already-separated field owners that a record pattern names, without
//! copying them. Plain fields are copied; owners without a name are released.
//!
//! The ownership expression remains unchanged. Selection proves a call-free
//! group with the same owners at its exit, so later call-liveness identities
//! and ordinary boxed-entry cleanup remain valid.

use std::collections::HashMap;

use crate::ir::{record_fields, Expr, Local};

struct Projection {
    parent: Local,
    temporary: Local,
    index: usize,
    /// Whether the value gets its own owner; a plain value needs none.
    retained: bool,
    release: Option<*const Expr>,
}

fn projection(value: &Expr) -> Option<Projection> {
    let Expr::Let(temporary, read, body) = value else {
        return None;
    };
    let Expr::Field(base, index) = &**read else {
        return None;
    };
    let Expr::Local(parent) = &**base else {
        return None;
    };
    if parent == temporary {
        return None;
    }
    let (retained, body) = match &**body {
        Expr::Dup(local, body) if local == temporary => (true, &**body),
        body => (false, body),
    };
    let (release, result) = match body {
        Expr::Drop(released, result) if released == parent => {
            (Some(body as *const Expr), &**result)
        }
        result => (None, result),
    };
    matches!(result, Expr::Local(local) if local == temporary).then_some(Projection {
        parent: *parent,
        temporary: *temporary,
        index: *index as usize,
        retained,
        release,
    })
}

struct Binding {
    local: Local,
    temporary: Local,
    index: usize,
    retained: bool,
}

struct Transfer<'e> {
    bindings: Vec<Binding>,
    rest: &'e Expr,
    release: *const Expr,
}

/// One traversal of the immutable function. A later mention in another branch
/// conservatively prevents selecting an earlier branch. Pointer identities are
/// compared only, never dereferenced or carried across ownership-tree changes.
fn last_mentions(expr: &Expr, last: &mut HashMap<Local, *const Expr>) {
    match expr {
        Expr::Local(local) => {
            last.insert(*local, expr);
        }
        Expr::Const(_) | Expr::Func(_) => {}
        Expr::Call(_, arguments) | Expr::Construct(_, arguments) | Expr::Record(arguments) => {
            for argument in arguments {
                last_mentions(argument, last);
            }
        }
        Expr::Apply(function, arguments) => {
            last_mentions(function, last);
            for argument in arguments {
                last_mentions(argument, last);
            }
        }
        Expr::Field(base, _) => last_mentions(base, last),
        Expr::SetFields(base, fields) => {
            last_mentions(base, last);
            for (_, value) in fields {
                last_mentions(value, last);
            }
        }
        Expr::Let(_, value, body) => {
            last_mentions(value, last);
            last_mentions(body, last);
        }
        Expr::Match(value, arms) => {
            last_mentions(value, last);
            for (_, body) in arms {
                last_mentions(body, last);
            }
        }
        Expr::Dup(local, body) | Expr::Drop(local, body) => {
            last.insert(*local, expr);
            last_mentions(body, last);
        }
        Expr::Trace(_, body) | Expr::BorrowGlobal(_, _, body) => last_mentions(body, last),
        Expr::ResourceRegion {
            parameters,
            bindings,
            body,
        } => {
            for local in parameters.iter().chain(bindings) {
                last.insert(*local, expr);
            }
            last_mentions(body, last);
        }
    }
}

/// The bindings up to the one that releases the record.
fn group_of<'e>(
    mut destination: Local,
    mut value: &'e Expr,
    mut body: &'e Expr,
    parent: Local,
    width: usize,
) -> Option<Transfer<'e>> {
    if !(2..=super::MAX_UNBOXED).contains(&width) {
        return None;
    }
    let mut bindings = Vec::with_capacity(width);
    let mut seen = 0u32;
    for _ in 0..width {
        let field = projection(value)?;
        if field.parent != parent
            || field.index >= width
            || seen & (1 << field.index) != 0
            || destination == parent
            || bindings
                .iter()
                .any(|binding: &Binding| binding.local == destination)
        {
            return None;
        }
        seen |= 1 << field.index;
        bindings.push(Binding {
            local: destination,
            temporary: field.temporary,
            index: field.index,
            retained: field.retained,
        });
        if let Some(release) = field.release {
            // One field alone is moved by its ordinary binding.
            return (bindings.len() > 1).then_some(Transfer {
                bindings,
                rest: body,
                release,
            });
        }
        let Expr::Let(next, next_value, next_body) = body else {
            return None;
        };
        destination = *next;
        value = next_value;
        body = next_body;
    }
    None
}

impl super::FnGen<'_, '_, '_> {
    pub(super) fn bind_field_transfers<'e>(
        &mut self,
        destination: Local,
        value: &'e Expr,
        body: &'e Expr,
    ) -> Option<&'e Expr> {
        if self.in_loop.is_some() {
            return None;
        }
        let parent = projection(value)?.parent;
        let values = self.fields.get(&parent)?;
        let ty = &self.locals[parent as usize];
        if self.resource_slots.contains_key(&parent)
            || self.g.resource_type(ty)
            || self
                .g
                .prog
                .borrowed_parameters
                .get(&self.me)
                .is_some_and(|parameters| parameters.contains(&parent))
        {
            return None;
        }
        let types = record_fields(&self.g.prog.shapes, ty)?.to_vec();
        if types.len() != values.len() {
            return None;
        }
        let transfer = group_of(destination, value, body, parent, values.len())?;
        let root = self.root;
        let last = self.field_last_uses.get_or_insert_with(|| {
            let mut last = HashMap::new();
            last_mentions(root, &mut last);
            last
        });
        if last.get(&parent) != Some(&transfer.release) {
            return None;
        }
        for Binding {
            local,
            temporary,
            index,
            retained,
        } in &transfer.bindings
        {
            if *retained != crate::rc::needs_rc(&self.g.prog.shapes, &types[*index].1)
                || self.resource_slots.contains_key(local)
                || self.fields.contains_key(local)
                || self.vlocals.contains_key(local)
                || self.stack_children.contains_key(local)
                || self.locals[*local as usize] != types[*index].1
                || self.locals[*temporary as usize] != types[*index].1
            {
                return None;
            }
        }
        let values = values.clone();
        let mut unnamed: Vec<bool> = types
            .iter()
            .map(|(_, ty)| crate::rc::needs_rc(&self.g.prog.shapes, ty))
            .collect();
        let drops: Vec<Option<String>> = types.iter().map(|(_, ty)| self.typed_drop(ty)).collect();
        self.line("/* move complete separated field owners */");
        for binding in transfer.bindings {
            self.line(&format!(
                "l{} = {};",
                binding.temporary, values[binding.index]
            ));
            self.line(&format!("l{} = l{};", binding.local, binding.temporary));
            unnamed[binding.index] = false;
        }
        for (index, drop) in drops.iter().enumerate() {
            if let (true, Some(drop)) = (unnamed[index], drop) {
                self.line(&format!("{drop}({});", values[index]));
            }
        }
        Some(transfer.rest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(parent: Local, index: u32, temporary: Local, release: bool) -> Expr {
        let result = Expr::Local(temporary);
        let result = if release {
            Expr::Drop(parent, Box::new(result))
        } else {
            result
        };
        Expr::Let(
            temporary,
            Box::new(Expr::Field(Box::new(Expr::Local(parent)), index)),
            Box::new(Expr::Dup(temporary, Box::new(result))),
        )
    }

    fn group(indices: &[u32], rest: Expr) -> Expr {
        indices
            .iter()
            .enumerate()
            .rev()
            .fold(rest, |body, (position, index)| {
                Expr::Let(
                    1 + position as Local,
                    Box::new(field(
                        0,
                        *index,
                        20 + position as Local,
                        position + 1 == indices.len(),
                    )),
                    Box::new(body),
                )
            })
    }

    fn select(expr: &Expr, width: usize) -> Option<Transfer<'_>> {
        let Expr::Let(local, value, body) = expr else {
            return None;
        };
        let transfer = group_of(*local, value, body, 0, width)?;
        let mut last = HashMap::new();
        last_mentions(expr, &mut last);
        (last.get(&0) == Some(&transfer.release)).then_some(transfer)
    }

    #[test]
    fn complete_reordered_transfers_preserve_the_original_continuation() {
        for indices in [vec![0, 1], vec![1, 0], (0..8).rev().collect()] {
            let body = group(&indices, Expr::Call(3, vec![Expr::Local(1)]));
            let transfer = select(&body, indices.len()).unwrap();
            assert_eq!(transfer.bindings.len(), indices.len());
            for (position, binding) in transfer.bindings.iter().enumerate() {
                assert_eq!(
                    (
                        binding.local,
                        binding.temporary,
                        binding.index,
                        binding.retained
                    ),
                    (
                        1 + position as Local,
                        20 + position as Local,
                        indices[position] as usize,
                        true
                    )
                );
            }
            let mut original = &body;
            for _ in &indices {
                let Expr::Let(_, _, rest) = original else {
                    unreachable!()
                };
                original = rest;
            }
            assert!(std::ptr::eq(transfer.rest, original));
        }
    }

    #[test]
    fn plain_and_unnamed_fields_do_not_prevent_a_transfer() {
        let plain = Expr::Let(
            30,
            Box::new(Expr::Field(Box::new(Expr::Local(0)), 1)),
            Box::new(Expr::Local(30)),
        );
        let body = Expr::Let(
            10,
            Box::new(plain),
            Box::new(group(&[3, 0], Expr::Local(1))),
        );
        let transfer = select(&body, 4).unwrap();
        let named: Vec<_> = transfer
            .bindings
            .iter()
            .map(|binding| (binding.index, binding.retained))
            .collect();
        assert_eq!(named, [(1, false), (3, true), (0, true)]);
    }

    #[test]
    fn repeated_single_out_of_range_and_live_parent_transfers_are_rejected() {
        for (indices, width) in [
            (vec![0, 0], 2),
            (vec![0], 2),
            (vec![0, 2], 2),
            (vec![0, 1], 1),
            ((0..9).collect(), 9),
        ] {
            assert!(select(&group(&indices, Expr::Local(1)), width).is_none());
        }
        for rest in [
            Expr::Local(0),
            Expr::Dup(0, Box::new(Expr::Local(1))),
            Expr::Drop(0, Box::new(Expr::Local(1))),
        ] {
            assert!(select(&group(&[0, 1], rest), 2).is_none());
        }
    }

    #[test]
    fn interrupted_or_mismatched_ownership_is_rejected() {
        let mut body = group(&[0, 1], Expr::Local(1));
        let Expr::Let(_, _, tail) = &mut body else {
            unreachable!()
        };
        let saved = tail.clone();
        **tail = Expr::Let(10, Box::new(Expr::Call(4, vec![])), saved);
        assert!(select(&body, 2).is_none());
        for value in [
            field(0, 0, 20, true),
            field(0, 0, 0, false),
            field(1, 0, 20, false),
        ] {
            let tail = group(&[1], Expr::Local(1));
            assert!(group_of(1, &value, &tail, 0, 2).is_none());
        }
        let value = Expr::Let(
            20,
            Box::new(Expr::Field(Box::new(Expr::Local(0)), 0)),
            Box::new(Expr::Dup(21, Box::new(Expr::Local(20)))),
        );
        assert!(projection(&value).is_none());
    }

    #[test]
    fn last_use_index_includes_enclosing_continuations() {
        let root = Expr::Let(
            50,
            Box::new(group(&[0, 1], Expr::Local(1))),
            Box::new(Expr::Local(0)),
        );
        let Expr::Let(_, value, _) = &root else {
            unreachable!()
        };
        let inner = select(value, 2).unwrap();
        let mut last = HashMap::new();
        last_mentions(&root, &mut last);
        assert_ne!(last.get(&0), Some(&inner.release));
    }
}
