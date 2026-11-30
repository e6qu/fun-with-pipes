//! Child cleanup that cannot acquire or invalidate its parent's last owner.
//!
//! Ordinary immutable fields only release their owned children. Weak handles
//! release metadata without following the target. Closures and strong resources
//! have opaque cleanup and remain outside this proof.

use std::collections::{HashMap, HashSet};

use crate::ir::{record_fields, Shapes, TypeShape, MT};

#[derive(Default)]
pub(super) struct DropProofs {
    completed: HashMap<MT, bool>,
}

impl DropProofs {
    pub(super) fn closed(&mut self, shapes: &Shapes, root: &MT) -> bool {
        if let Some(result) = self.completed.get(root) {
            return *result;
        }
        let mut pending = vec![root.clone()];
        let mut visited = HashSet::new();
        while let Some(ty) = pending.pop() {
            if !visited.insert(ty.clone()) {
                continue;
            }
            if let Some(result) = self.completed.get(&ty) {
                if *result {
                    continue;
                }
                self.completed.insert(root.clone(), false);
                return false;
            }
            let Some(children) = children(shapes, &ty) else {
                // Only the requested root is disproved. Other visited nodes
                // need not reach this opaque edge.
                self.completed.insert(root.clone(), false);
                return false;
            };
            pending.extend(children);
        }
        // Every edge is now checked, including edges out of recursive types.
        // Never cache success just because traversal encountered a cycle.
        for ty in visited {
            self.completed.insert(ty, true);
        }
        true
    }
}

fn children(shapes: &Shapes, ty: &MT) -> Option<Vec<MT>> {
    if matches!(ty, MT::Con(name, _) if name == "?") {
        return None;
    }
    if !crate::rc::needs_rc(shapes, ty) {
        return Some(Vec::new());
    }
    if let MT::Con(name, args) = ty {
        match name.as_str() {
            "std::String" | "std::Bytes" | "std::I128" | "std::U128" | "std::F128" => {
                return Some(Vec::new());
            }
            // This metadata owns no target or payload, regardless of its type.
            "std::WeakChannel" if args.len() == 1 => return Some(Vec::new()),
            "std::Array" | "std::Set" if args.len() == 1 => return Some(args.clone()),
            "std::Map" if args.len() == 2 => return Some(args.clone()),
            "std::Task" | "std::Channel" | "std::WeakChannel" | "std::GrpcCell"
            | "std::H2Stream" | "std::File" | "std::UdpSocket" | "std::Conn" | "std::Listener" => {
                return None
            }
            _ => {}
        }
    }
    if let Some(fields) = record_fields(shapes, ty) {
        return Some(fields.iter().map(|(_, field)| field.clone()).collect());
    }
    match shapes.get(ty) {
        Some(TypeShape::Adt(variants)) => Some(
            variants
                .iter()
                .flat_map(|(_, fields)| fields.iter().cloned())
                .collect(),
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recursive_component_checks_every_edge_before_caching() {
        let (a, b) = (MT::con("A"), MT::con("B"));
        let mut shapes = Shapes::new();
        shapes.insert(
            a.clone(),
            TypeShape::Record(vec![("next".into(), b.clone())]),
        );
        shapes.insert(
            b.clone(),
            TypeShape::Record(vec![
                ("data".into(), MT::con("std::String")),
                ("next".into(), a.clone()),
            ]),
        );
        let mut proof = DropProofs::default();
        assert!(proof.closed(&shapes, &a));
        assert!(proof.closed(&shapes, &b));
        // Visit the cycle before the opaque field; neither root may inherit
        // a provisional success from that cycle.
        shapes.insert(
            b.clone(),
            TypeShape::Record(vec![
                (
                    "callback".into(),
                    MT::Fun(Box::new(MT::unit()), Box::new(MT::unit())),
                ),
                ("next".into(), a.clone()),
            ]),
        );
        for roots in [[&a, &b], [&b, &a]] {
            let mut proof = DropProofs::default();
            for root in roots {
                assert!(!proof.closed(&shapes, root));
            }
            assert!(proof.closed(&shapes, &MT::con("std::String")));
        }
    }

    #[test]
    fn weak_metadata_does_not_destroy_its_payload_type() {
        let shapes = Shapes::new();
        let callback = MT::Fun(Box::new(MT::unit()), Box::new(MT::unit()));
        let weak = MT::Con("std::WeakChannel".into(), vec![callback.clone()]);
        let mut proof = DropProofs::default();
        assert!(proof.closed(&shapes, &weak));
        assert!(proof.closed(&shapes, &MT::Con("std::Array".into(), vec![weak])));
        assert!(!proof.closed(&shapes, &callback));
        for name in ["std::Channel", "std::Task", "std::GrpcCell"] {
            assert!(!proof.closed(&shapes, &MT::Con(name.into(), vec![MT::unit()])));
        }
        for name in ["std::File", "std::Conn", "std::H2Stream", "?"] {
            assert!(!proof.closed(&shapes, &MT::con(name)));
        }
    }

    #[test]
    fn every_constructor_and_container_field_must_have_closed_cleanup() {
        let root = MT::con("Choice");
        let mut shapes = Shapes::new();
        shapes.insert(
            root.clone(),
            TypeShape::Adt(vec![
                ("Plain".into(), vec![MT::con("std::String")]),
                ("Resource".into(), vec![MT::con("std::File")]),
            ]),
        );
        let mut proof = DropProofs::default();
        assert!(!proof.closed(&shapes, &root));
        assert!(!proof.closed(
            &shapes,
            &MT::Con("std::Map".into(), vec![MT::con("std::String"), root])
        ));
        assert!(proof.closed(
            &shapes,
            &MT::Con("std::Set".into(), vec![MT::con("std::String")])
        ));
    }
}
