//! Ownership at native primitive boundaries. Unproved owning cycles and lifetime
//! boundaries are rejected; neither tracing nor permanent retention is available.
//! Contracts cover containers, text/byte results and synchronous list callbacks.
//! Array/map/set elements are typed owners. Spawned tasks take a counted
//! callback owner. Synchronous service scopes borrow callbacks; detached children
//! retain the shared settings they need for their independent lifetimes.
use Argument::{Borrow as B, Consume as C};
use ResultOwnership::Shared as R;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Argument {
    /// Borrow for this call, without sharing the outer value.
    Borrow,
    /// Transfer one owned reference to the runtime wrapper.
    Consume,
    /// Borrow, but promote to runtime sharing because the value may escape.
    Share,
}

/// Longest written list that becomes an array through one call.
pub const MAX_WRITTEN: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultOwnership {
    Shared,
    /// Immutable static storage; no allocation or reference count is required.
    Static,
    /// Exits, traps or transfers control to an effect handler; no normal result exists.
    Never,
    /// An owned resource or resource-bearing result prepared by the runtime.
    OwnedResource,
    /// Synchronous effect handler owns either callback result or error payload.
    OwnedAttempt,
    /// Typed State slots retain their own references and return owned aliases.
    OwnedState,
    FreshContainer,
    /// A synchronous callback returns a typed owned value.
    OwnedCallback,
    /// Runtime task storage owns its cached typed result.
    OwnedTask,
    /// Owned Option storage and a typed task-result reference.
    OwnedTaskOption,
    /// Counted channel storage and typed queue ownership.
    ChannelOperation,
    /// Typed array boundary, including scalar/optional/list results.
    ArrayOperation {
        consumed: Option<usize>,
    },
    /// Typed ordered map/set boundary, including alias results.
    MapOperation {
        consumed: Option<usize>,
    },
    /// One new record/variant allocation with typed borrowed field aliases.
    FreshOuter,
    /// An owned result from a consumed initial state and callback-produced values.
    /// The runtime may return the state directly or wrap the final state.
    OwnedAccumulator {
        argument: usize,
        runtime: &'static str,
    },
    /// New owned list nodes containing already-owned callback results.
    FreshSpine,
    /// Runtime constructs counted list nodes retaining borrowed elements and
    /// cleans partial copies. An optional suffix retains the specified argument.
    CopiedSpine {
        runtime: &'static str,
        tail: Option<usize>,
    },
    /// New nested structural nodes with typed borrowed element aliases.
    CopiedStructure,
    /// One owned reference to a borrowed list suffix.
    AliasTail {
        argument: usize,
    },
    FreshLeaf,
    /// A tree of new counted allocations: no input aliases or internal sharing.
    FreshTree,
    /// Runtime constructs an already-counted tree and cleans partial construction.
    OwnedTree,
    /// Numeric result: scalar bits, a fresh box, or a fresh aggregate of boxes.
    Numeric,
    /// One owned reference to whichever borrowed argument is selected.
    SelectedArgument,
    /// An owned reference to the indicated argument's leaf allocation.
    AliasLeaf {
        argument: usize,
    },
    /// One owned reference to any typed borrowed argument; scalars need no count.
    AliasArgument {
        argument: usize,
    },
    /// A copy, or the unchanged leaf argument on a no-op path.
    FreshOrAliasLeaf {
        argument: usize,
    },
    /// Consume one leaf owner, returning it unchanged or releasing it after a copy.
    OwnedLeaf {
        argument: usize,
    },
    /// The wrapper consumes the indicated argument on every path. It may
    /// reuse that container or return a copy; array.set wraps it in Option.
    OwnedContainer {
        argument: usize,
        runtime: &'static str,
        wrapped: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callback {
    Shared(usize),
    /// Keep a counted callback owner for asynchronous invocation. Consume
    /// transfers the caller's owner; Borrow requires a runtime duplicate.
    /// A task or connection owns it until invocation and cleanup finish.
    Retained(usize),
    /// Invoke synchronously without retaining the callback function itself.
    /// Supplied values borrow by type; returned values carry ownership.
    Borrowed(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Contract {
    pub arguments: &'static [Argument],
    pub result: ResultOwnership,
    pub callback: Option<Callback>,
    /// Arguments whose values/elements may be reachable from the result.
    /// Callback entries include values captured by the callback.
    pub aliases: &'static [usize],
}

impl Contract {
    /// Only proven synchronous callbacks may borrow without runtime sharing.
    /// Borrowing alone does not establish that an argument cannot escape.
    pub fn borrows_callback(self) -> bool {
        matches!(self.callback, Some(Callback::Borrowed(_)))
    }

    pub fn callback_argument(self) -> Option<usize> {
        self.callback.map(|c| match c {
            Callback::Shared(i) | Callback::Borrowed(i) | Callback::Retained(i) => i,
        })
    }

    pub fn argument(self, index: usize) -> Argument {
        self.arguments
            .get(index)
            .copied()
            .unwrap_or(Argument::Share)
    }
}

/// Whether an argument's outer object is used only during this call. This is
/// stronger than Borrow: borrowed inputs may otherwise be returned or retained.
/// List length traverses links and returns an immediate count, retaining nothing.
/// Hash only reads typed bytes and returns an immediate fingerprint. Array list
/// display copies numeric text into a fresh string without retaining its input. Synchronous
/// callbacks may return captured children, but never the callback object itself.
/// Array reads return a scalar or separately owned element, never the outer array.
pub fn borrows_without_escape(symbol: &str, index: usize) -> bool {
    if (matches!(
        symbol,
        "length" | "hash" | "array._show-list" | "array.length"
    ) && index == 0)
        || (matches!(
            symbol,
            "array.get" | "array._at" | "bytes._at" | "map._key-at" | "map._value-at" | "set._at"
        ) && index == 1)
    {
        return true;
    }
    primitive(symbol).is_some_and(|c| c.borrows_callback() && c.callback_argument() == Some(index))
}

/// Complete array/map/set contracts and selected String/Bytes contracts. Comparison-only keys
/// borrow; arrays/maps/sets own typed element references.
/// Synchronous list/container callbacks borrow;
/// spawned/deadline thunks and server handlers retain a counted owner.
/// Array slices may retain a shared backing owner; small slices copy to limit retention.
pub fn primitive(symbol: &str) -> Option<Contract> {
    let (arguments, result, callback, aliases): (
        &'static [Argument],
        ResultOwnership,
        Option<Callback>,
        &'static [usize],
    ) = match symbol {
        "grpc._force" => (&[C], ResultOwnership::OwnedTree, None, &[]),
        "grpc.with-gzip" => (
            &[B],
            ResultOwnership::OwnedCallback,
            Some(Callback::Borrowed(0)),
            &[0],
        ),
        "grpc.with-metadata" | "grpc.with-deadline" | "grpc.with-tls" => (
            &[B, B],
            ResultOwnership::OwnedCallback,
            Some(Callback::Borrowed(1)),
            &[1],
        ),
        "grpc.with-response-metadata" => (
            &[B],
            ResultOwnership::OwnedTree,
            Some(Callback::Borrowed(0)),
            &[0],
        ),
        "grpc.set-header" | "grpc.set-trailer" => (&[B, B], R, None, &[]),
        "http2.body" | "http2.send" => (&[B, B, B], ResultOwnership::OwnedTree, None, &[]),
        "http2.pooled" => (&[B], R, None, &[]),
        "http2.respond" => (&[B, B, B, B, B], R, None, &[]),
        "http2.data" => (&[B, B, B], R, None, &[]),
        "http2.serve" => (&[B, B, B, B, B], R, Some(Callback::Retained(3)), &[]),
        "signal.shutdown-requested" | "signal.request-shutdown" => (&[B], R, None, &[]),
        "http2.request" | "grpc.metadata" | "grpc.peer-subject" => {
            (&[B], ResultOwnership::OwnedTree, None, &[])
        }
        "tcp.listen" | "tcp.connect" | "tcp.accept" => {
            (&[B], ResultOwnership::OwnedResource, None, &[])
        }
        "tcp.accept-for" => (&[B, B], ResultOwnership::OwnedTree, None, &[]),
        "tcp.local-addr" | "tcp.peer-addr" | "tls.alpn" => {
            (&[B], ResultOwnership::FreshLeaf, None, &[])
        }
        "tcp.read" => (&[B, B], ResultOwnership::FreshLeaf, None, &[]),
        "tcp.read-for" => (&[B, B, B], ResultOwnership::OwnedTree, None, &[]),
        "tcp.write" => (&[B, B], R, None, &[]),
        "tcp.write-for" => (&[B, B, B], R, None, &[]),
        "tcp.stop" | "tcp.close" | "tls.handshake" | "tls.secure" | "tls.available" => {
            (&[B], R, None, &[])
        }
        "tls._connect" => (
            &[B, B, B, B, B, B, B],
            ResultOwnership::OwnedResource,
            None,
            &[],
        ),
        "tls._listen" => (&[B, B, B, B, B], ResultOwnership::OwnedResource, None, &[]),
        "tls.peer-subject" => (&[B], ResultOwnership::OwnedTree, None, &[]),
        "udp.bind" => (&[B], ResultOwnership::OwnedResource, None, &[]),
        "udp.local-addr" => (&[B], ResultOwnership::FreshLeaf, None, &[]),
        "udp.send-to" => (&[B, B, B], R, None, &[]),
        "udp.recv-from" => (&[B, B], ResultOwnership::OwnedTree, None, &[]),
        "udp.close" => (&[B], R, None, &[]),
        "dns.resolve" => (&[B], ResultOwnership::OwnedTree, None, &[]),
        "device.run" | "device.sparse" => (&[B, B, B, B, B], ResultOwnership::FreshLeaf, None, &[]),
        "device.sum" => (&[B, B, B, B, B], R, None, &[]),
        "metrics.add" | "metrics.set" | "metrics.observe" => (&[B, B], R, None, &[]),
        "metrics.snapshot" => (&[B], ResultOwnership::OwnedTree, None, &[]),
        "syntax.show" => (&[B], ResultOwnership::FreshLeaf, None, &[]),
        "url.decode"
        | "form.decode"
        | "url.split"
        | "http.parse-request-head"
        | "http.parse-response-head" => (&[B], ResultOwnership::OwnedTree, None, &[]),
        "zlib.gunzip" | "zlib.inflate" | "ws.inflate" => {
            (&[B, B], ResultOwnership::OwnedTree, None, &[])
        }
        "ws.parse" => (&[B, B, B], ResultOwnership::OwnedTree, None, &[]),
        "ws.close-parse" => (&[B], ResultOwnership::OwnedTree, None, &[]),
        "zlib.crc32" => (&[B, B], R, None, &[]),
        "http.field-ok" => (&[B, B], R, None, &[]),
        "http.content-length" => (&[B], R, None, &[]),
        "int.parse-hex" => (&[B], ResultOwnership::FreshOuter, None, &[]),
        "trit.from-sign" | "trit.to-int" | "tint.to-int" => (&[B], R, None, &[]),
        "tint.of-int" | "tint.from-trits" => (&[B], ResultOwnership::FreshOuter, None, &[]),
        "tint.trits" => (&[B], ResultOwnership::OwnedTree, None, &[]),
        "trits.pack" => (&[B], ResultOwnership::FreshLeaf, None, &[]),
        "trits.unpack" => (&[B, B], ResultOwnership::OwnedTree, None, &[]),
        // Bool tags are immortal immediates; these operations allocate nothing.
        "not" => (&[B], R, None, &[]),
        "and" | "or" => (&[B, B], R, None, &[]),
        "prim.zero" | "prim.one" => (&[], ResultOwnership::Numeric, None, &[]),
        "prim.neg" | "prim.from-int" | "prim.from-float" | "bit.not" | "int.convert"
        | "f64.to-bits" | "f64.from-bits" | "f32.to-bits" | "f32.from-bits" | "float.to-int"
        | "float.convert" | "int.to-float" | "sqrt" | "exp" | "ln" | "sin" | "cos" | "tan"
        | "floor" | "ceil" | "round" | "asin" | "acos" | "atan" | "sinh" | "cosh" | "tanh"
        | "asinh" | "acosh" | "atanh" | "log2" | "log10" | "log1p" | "exp2" | "expm1" => {
            (&[B], ResultOwnership::Numeric, None, &[])
        }
        "prim.add" | "prim.sub" | "prim.mul" | "prim.div" | "prim.rem" | "wrapping.add"
        | "wrapping.sub" | "wrapping.mul" | "saturating.add" | "saturating.sub"
        | "saturating.mul" | "overflowing.add" | "overflowing.sub" | "overflowing.mul"
        | "checked.add" | "checked.sub" | "checked.mul" | "checked.div" | "bit.and" | "bit.or"
        | "bit.xor" | "bit.shl" | "bit.shr" | "pow" | "atan2" | "hypot" => {
            (&[B, B], ResultOwnership::Numeric, None, &[])
        }
        "abs" => (&[B], ResultOwnership::Numeric, None, &[0]),
        "min" | "max" => (&[B, B], ResultOwnership::SelectedArgument, None, &[0, 1]),
        "get" | "put" => (&[B], ResultOwnership::OwnedState, None, &[]),
        "modify" => (
            &[B],
            ResultOwnership::OwnedState,
            Some(Callback::Borrowed(0)),
            &[],
        ),
        "run-state" => (
            &[B, B, B],
            ResultOwnership::OwnedState,
            Some(Callback::Borrowed(1)),
            &[0, 1, 2],
        ),
        // Serializers and codecs copy their borrowed inputs into fresh leaves.
        "json.encode" | "json.write" | "url.encode" | "int.to-hex" | "cli.help" | "zlib.gzip"
        | "zlib.gzip-chunk" | "zlib.deflate" | "ws.accept" | "ws.deflate" => {
            (&[B], ResultOwnership::FreshLeaf, None, &[])
        }
        "ws.key" => (&[B], ResultOwnership::FreshLeaf, None, &[]),
        "zlib.gzip-end" | "ws.close-payload" => (&[B, B], ResultOwnership::FreshLeaf, None, &[]),
        "ws.frame" => (&[B, B, B], ResultOwnership::FreshLeaf, None, &[]),
        // Raw address words are not managed owners. String conversion copies;
        // wide scalar reads and read-string copy into owned language storage.
        "mem.alloc" | "mem.free" | "mem.string" | "ptr.cast" | "ptr.address" => {
            (&[B], R, None, &[])
        }
        "ptr.read" => (&[B], ResultOwnership::Numeric, None, &[]),
        "ptr.at" | "ptr.write" => (&[B, B], R, None, &[]),
        "ptr.read-string" => (&[B], ResultOwnership::FreshLeaf, None, &[]),
        "matrix._valid-f64" => (&[B, B, B, B, B, B], R, None, &[]),
        "matrix._mul-f64" => (&[B, B, B, B, B], ResultOwnership::FreshLeaf, None, &[]),
        "ad.tape" => (&[B], ResultOwnership::Shared, None, &[]),
        "ad.push" => (&[B, B, B, B], ResultOwnership::Shared, None, &[]),
        "ad.backward" | "ad._backward-one" => (&[B, B, B], ResultOwnership::FreshLeaf, None, &[]),
        // The scalar-operation tuple owns embedded callbacks until scoped tape
        // retirement. arc_scope proves these container callbacks explicitly.
        "ad.tape-owned" => (&[B, B], ResultOwnership::Shared, None, &[]),
        "ad.push-owned" => (&[B, C, B, C], ResultOwnership::Shared, None, &[]),
        "ad.backward-owned" | "ad._backward-owned-one" => {
            (&[B, B, B], ResultOwnership::OwnedTree, None, &[])
        }
        "task.spawn" => (
            &[C],
            ResultOwnership::OwnedTask,
            Some(Callback::Retained(0)),
            &[0],
        ),
        "fail" | "prim.trap" | "exit" => (&[B], ResultOwnership::Never, None, &[]),
        "attempt" => (
            &[B, B],
            ResultOwnership::OwnedAttempt,
            Some(Callback::Borrowed(0)),
            &[0, 1],
        ),
        "file.open" | "file.create" => (&[B], ResultOwnership::OwnedResource, None, &[]),
        "file.read-all" => (&[B], ResultOwnership::OwnedResource, None, &[0]),
        "file.write" => (&[B, B], ResultOwnership::OwnedResource, None, &[1]),
        "file.close" => (&[B], R, None, &[]),
        "file.with" => (
            &[B, B],
            ResultOwnership::OwnedResource,
            Some(Callback::Borrowed(1)),
            &[1],
        ),
        "ad.scope2" => (
            &[B, B, B],
            ResultOwnership::OwnedCallback,
            Some(Callback::Borrowed(0)),
            &[0, 1, 2],
        ),
        "ad.scope" => (
            &[B, B],
            ResultOwnership::OwnedCallback,
            Some(Callback::Borrowed(0)),
            &[0, 1],
        ),
        "task.scope" => (
            &[B],
            ResultOwnership::OwnedCallback,
            Some(Callback::Borrowed(0)),
            &[0],
        ),
        "task.within" => (
            &[B, C],
            ResultOwnership::OwnedTaskOption,
            Some(Callback::Retained(1)),
            &[1],
        ),
        "task.await" => (&[B], ResultOwnership::OwnedTaskOption, None, &[0]),
        "channel.recv" => (&[B], ResultOwnership::ChannelOperation, None, &[0]),
        "channel.recv-for" => (&[B, B], ResultOwnership::ChannelOperation, None, &[1]),
        "task.deadline" => (
            &[B, B],
            ResultOwnership::AliasArgument { argument: 1 },
            None,
            &[1],
        ),
        "task.sleep" | "task.yield" | "task.cancelled" => (&[B], R, None, &[]),
        "task.cancel" => (&[B], R, None, &[]),
        "channel.make" | "channel.close" => (&[B], ResultOwnership::ChannelOperation, None, &[]),
        "channel.send" => (&[B, C], ResultOwnership::ChannelOperation, None, &[]),
        "channel.downgrade" | "channel.upgrade" => {
            (&[B], ResultOwnership::OwnedResource, None, &[])
        }
        "trim" | "trim-start" | "trim-end" | "lower" | "upper" => {
            (&[C], ResultOwnership::OwnedLeaf { argument: 0 }, None, &[0])
        }
        "string.reverse" => (&[B], ResultOwnership::FreshLeaf, None, &[]),
        "concat" | "bytes.append" | "string.repeat" | "bytes.from-list" => {
            let args: &'static [Argument] = if symbol == "bytes.from-list" {
                &[B]
            } else {
                &[B, B]
            };
            (args, ResultOwnership::FreshLeaf, None, &[])
        }
        "string.slice" | "bytes.slice" => (&[B, B, B], ResultOwnership::FreshLeaf, None, &[]),
        "join" | "format" => (&[B, B], ResultOwnership::FreshLeaf, None, &[]),
        "show" | "array._show-list" => (&[B], ResultOwnership::FreshLeaf, None, &[]),
        "dir.create-all" | "dir.create" | "dir.remove" | "file.remove" | "file.exists"
        | "file.is-dir" => (&[B], R, None, &[]),
        "file.rename" | "file.append" | "file.write-bytes" | "file.write-new" => {
            (&[B, B], R, None, &[])
        }
        "file.read" | "file.read-bytes" | "env.cwd" | "time.monotonic" | "time.unix" => {
            (&[B], ResultOwnership::FreshLeaf, None, &[])
        }
        "file.info" => (&[B], ResultOwnership::OwnedTree, None, &[]),
        "process.run-input" => (&[B, B], ResultOwnership::OwnedTree, None, &[]),
        // These observations return immediate scalars and allocate no managed values.
        "process.call" | "term.is-tty" | "term.width" | "random.u64" | "random.f64" => {
            (&[B], R, None, &[])
        }
        "lines" | "read-line" | "read-lines" | "read-all" | "args" | "env.get" | "env.vars"
        | "dir.list" | "term.read-secret" => (&[B], ResultOwnership::OwnedTree, None, &[]),
        "string.chars"
        | "words"
        | "string.codepoints"
        | "string.from-codepoints"
        | "string.from-bytes"
        | "bytes.to-list" => (&[B], ResultOwnership::FreshTree, None, &[]),
        "split" | "string.split-once" | "string.find" | "bytes.find" | "bytes.get" => {
            (&[B, B], ResultOwnership::FreshTree, None, &[])
        }
        "list.ap" => (&[B, B], ResultOwnership::FreshSpine, None, &[0, 1]),
        "list.flat-map" => (
            &[B, B],
            ResultOwnership::FreshSpine,
            Some(Callback::Borrowed(0)),
            &[0, 1],
        ),
        // Selected only for String -> String callbacks with no captures.
        // The source list owner moves; result strings may alias its elements.
        "list._map-strings" => (
            &[B, C],
            ResultOwnership::FreshSpine,
            Some(Callback::Borrowed(0)),
            &[0, 1],
        ),
        "map" => (
            &[B, B],
            ResultOwnership::FreshSpine,
            Some(Callback::Borrowed(0)),
            &[0, 1],
        ),
        "loop" => (
            &[B, C],
            ResultOwnership::OwnedAccumulator {
                argument: 1,
                runtime: "loop",
            },
            Some(Callback::Borrowed(0)),
            &[0, 1],
        ),
        "scan" => (
            &[B, B, B],
            ResultOwnership::FreshSpine,
            Some(Callback::Borrowed(0)),
            &[0, 1, 2],
        ),
        "iterate" => (
            &[B, B, B],
            ResultOwnership::FreshSpine,
            Some(Callback::Borrowed(1)),
            &[1, 2],
        ),
        "list._iterate-last" => (
            &[B, B, C],
            ResultOwnership::OwnedAccumulator {
                argument: 2,
                runtime: "iterate_last",
            },
            Some(Callback::Borrowed(1)),
            &[1, 2],
        ),
        "zip-with" => (
            &[B, B, B],
            ResultOwnership::FreshSpine,
            Some(Callback::Borrowed(0)),
            &[0, 1, 2],
        ),
        "fold-right" => (
            &[B, C, B],
            ResultOwnership::OwnedAccumulator {
                argument: 1,
                runtime: "fold_right",
            },
            Some(Callback::Borrowed(0)),
            &[0, 1, 2],
        ),
        "fold" => (
            &[B, C, B],
            ResultOwnership::OwnedAccumulator {
                argument: 1,
                runtime: "fold",
            },
            Some(Callback::Borrowed(0)),
            &[0, 1, 2],
        ),
        // The original library loop keeps its callback, seed and list alive
        // until traversal returns. The runtime owns a separate current state.
        "list._fold-until" => (
            &[B, B, B],
            ResultOwnership::OwnedTree,
            Some(Callback::Borrowed(0)),
            &[0, 1, 2],
        ),
        "filter" => (
            &[B, B],
            ResultOwnership::FreshSpine,
            Some(Callback::Borrowed(0)),
            &[1],
        ),
        "take-while" => (
            &[B, B],
            ResultOwnership::FreshSpine,
            Some(Callback::Borrowed(0)),
            &[1],
        ),
        "drop-while" => (
            &[B, B],
            ResultOwnership::AliasTail { argument: 1 },
            Some(Callback::Borrowed(0)),
            &[1],
        ),
        "sort-by" => (
            &[B, B],
            ResultOwnership::CopiedSpine {
                runtime: "sort_by",
                tail: None,
            },
            Some(Callback::Borrowed(0)),
            &[1],
        ),
        "sort" | "unique" => (
            &[B],
            ResultOwnership::CopiedSpine {
                runtime: if symbol == "sort" { "sort" } else { "unique" },
                tail: None,
            },
            None,
            &[0],
        ),
        "reverse" | "flatten" => (
            &[B],
            ResultOwnership::CopiedSpine {
                runtime: if symbol == "reverse" {
                    "reverse"
                } else {
                    "flatten"
                },
                tail: None,
            },
            None,
            &[0],
        ),
        "take" => (
            &[B, B],
            ResultOwnership::CopiedSpine {
                runtime: "take",
                tail: None,
            },
            None,
            &[1],
        ),
        "append" => (
            &[B, B],
            ResultOwnership::CopiedSpine {
                runtime: "append",
                tail: Some(0),
            },
            None,
            &[0, 1],
        ),
        "drop" => (
            &[B, B],
            ResultOwnership::AliasTail { argument: 1 },
            None,
            &[1],
        ),
        "range" => (&[B, B], ResultOwnership::FreshSpine, None, &[]),
        "repeat" => (&[B, B], ResultOwnership::CopiedStructure, None, &[1]),
        "zip" => (&[B, B], ResultOwnership::CopiedStructure, None, &[0, 1]),
        "unzip" => (&[B], ResultOwnership::CopiedStructure, None, &[0]),
        "chunks" => (&[B, B], ResultOwnership::CopiedStructure, None, &[1]),
        "simd._splat-dot-f64" => (&[B, B, B], ResultOwnership::Numeric, None, &[]),
        "simd._dot-f64" => (&[B, B], ResultOwnership::Numeric, None, &[]),
        "simd.splat" | "simd.from-array" | "simd.sum" => {
            (&[B], ResultOwnership::OwnedTree, None, &[])
        }
        "simd.add" | "simd.sub" | "simd.mul" | "simd.div" | "simd.min" | "simd.max" => {
            (&[B, B], ResultOwnership::OwnedTree, None, &[])
        }
        "list.transpose" => (&[B], ResultOwnership::CopiedStructure, None, &[0]),
        "nth" => (&[B, B], ResultOwnership::FreshOuter, None, &[1]),
        "last" => (&[B], ResultOwnership::FreshOuter, None, &[0]),
        "index-of" => (&[B, B], ResultOwnership::FreshOuter, None, &[]),
        "find" => (
            &[B, B],
            ResultOwnership::FreshOuter,
            Some(Callback::Borrowed(0)),
            &[1],
        ),
        "csv.parse-with" => (&[B, B], ResultOwnership::OwnedTree, None, &[]),
        "cli.parse" => (&[B, B], ResultOwnership::OwnedTree, None, &[]),
        "json.parse" | "json.read" | "csv.decode" => (&[B], ResultOwnership::OwnedTree, None, &[]),
        "parse-int" | "parse-float" => (&[B], ResultOwnership::FreshTree, None, &[]),
        "length" | "hash" => (&[B], R, None, &[]),
        "string.to-bytes" => (&[B], ResultOwnership::AliasLeaf { argument: 0 }, None, &[0]),
        "replace" => (
            &[B, B, C],
            ResultOwnership::OwnedLeaf { argument: 2 },
            None,
            &[2],
        ),
        "pad-left" | "pad-right" => (
            &[B, B, B],
            ResultOwnership::FreshOrAliasLeaf { argument: 2 },
            None,
            &[2],
        ),
        "string.length"
        | "string.byte-length"
        | "bytes.length"
        | "print"
        | "write"
        | "eprint"
        | "ewrite"
        | "print._integer"
        | "string._integer-length" => (&[B], R, None, &[]),
        "string.contains" | "starts-with" | "ends-with" | "eq" | "ne" | "lt" | "le" | "gt"
        | "ge" | "compare" => (&[B, B], R, None, &[]),
        "array.to-list" => (
            &[B],
            ResultOwnership::ArrayOperation { consumed: None },
            None,
            &[0],
        ),
        "array.from-list" | "array.sort" => (
            &[C],
            ResultOwnership::ArrayOperation { consumed: Some(0) },
            None,
            &[0],
        ),
        "array.get" | "array.make" => (
            &[B, B],
            ResultOwnership::ArrayOperation { consumed: None },
            None,
            &[1],
        ),
        "array.set" => (
            &[B, B, C],
            ResultOwnership::ArrayOperation { consumed: Some(2) },
            None,
            &[1, 2],
        ),
        "array.exchange" => (
            &[B, B, B, C],
            ResultOwnership::ArrayOperation { consumed: Some(3) },
            None,
            &[3],
        ),
        "array.update-from" => (
            &[B, B, B, B, C],
            ResultOwnership::ArrayOperation { consumed: Some(4) },
            Some(Callback::Borrowed(0)),
            &[0, 4],
        ),
        "array.truncate" => (
            &[B, C],
            ResultOwnership::ArrayOperation { consumed: Some(1) },
            None,
            &[1],
        ),
        "array.push" => (
            &[B, C],
            ResultOwnership::ArrayOperation { consumed: Some(1) },
            None,
            &[0, 1],
        ),
        "array.generate" => (
            &[B, B],
            ResultOwnership::ArrayOperation { consumed: None },
            Some(Callback::Borrowed(1)),
            &[1],
        ),
        "array.map" => (
            &[B, B],
            ResultOwnership::ArrayOperation { consumed: None },
            Some(Callback::Borrowed(0)),
            &[0, 1],
        ),
        "array.zip-with" => (
            &[B, B, B],
            ResultOwnership::ArrayOperation { consumed: None },
            Some(Callback::Borrowed(0)),
            &[0, 1, 2],
        ),
        // Compiler-only numeric map/list materialization. Callback results are
        // inline numbers; only the returned array owns managed storage.
        "array._range" | "set._range" => (&[B, B], ResultOwnership::OwnedTree, None, &[]),
        // An argument for each number of a written array.
        "array._of" => (&[B; MAX_WRITTEN], ResultOwnership::OwnedTree, None, &[]),
        "array._map-list" => (
            &[B, B],
            ResultOwnership::OwnedTree,
            Some(Callback::Borrowed(0)),
            &[],
        ),
        // Compiler-only numeric map/set construction owns its output buffer;
        // callbacks borrow their inputs and return inline fields.
        "map._map-range" | "set._map-range" => (
            &[B, B, B],
            ResultOwnership::OwnedTree,
            Some(Callback::Borrowed(0)),
            &[],
        ),
        "map._map-list" | "set._map-list" => (
            &[B, B],
            ResultOwnership::OwnedTree,
            Some(Callback::Borrowed(0)),
            &[],
        ),
        "array.fold" => (
            &[B, C, B],
            ResultOwnership::ArrayOperation { consumed: Some(1) },
            Some(Callback::Borrowed(0)),
            &[0, 1, 2],
        ),
        "array.fold-pairs" => (
            &[B, C, B, B, B, B, B],
            ResultOwnership::ArrayOperation { consumed: Some(1) },
            Some(Callback::Borrowed(0)),
            &[0, 1, 3, 6],
        ),
        "array.slice" => (
            &[B, B, B],
            ResultOwnership::ArrayOperation { consumed: None },
            None,
            &[2],
        ),
        "array.append" => (
            &[B, B],
            ResultOwnership::ArrayOperation { consumed: None },
            None,
            &[0, 1],
        ),
        "array._checked-count" | "array.length" | "map.size" | "set.size" => (&[B], R, None, &[]),
        // Compiler-only reads of an element at a position the loop has checked.
        // The wrapper takes a reference of its own to the element.
        "array._at" | "bytes._at" | "map._key-at" | "map._value-at" | "set._at" => {
            (&[B, B], ResultOwnership::OwnedTree, None, &[1])
        }
        "map.empty" | "set.empty" => (&[], ResultOwnership::Static, None, &[]),
        "map.contains" | "set.contains" => (&[B, B], R, None, &[]),
        "map.from-list" | "set.from-list" | "map.keys" | "map.values" | "map.to-list"
        | "set.to-list" => (
            &[B],
            ResultOwnership::MapOperation { consumed: None },
            None,
            &[0],
        ),
        "map.get" => (
            &[B, B],
            ResultOwnership::MapOperation { consumed: None },
            None,
            &[1],
        ),
        "map.insert" => (
            &[B, B, C],
            ResultOwnership::MapOperation { consumed: Some(2) },
            None,
            &[0, 1, 2],
        ),
        "map.remove" | "set.remove" => (
            &[B, C],
            ResultOwnership::MapOperation { consumed: Some(1) },
            None,
            &[1],
        ),
        "set.insert" => (
            &[B, C],
            ResultOwnership::MapOperation { consumed: Some(1) },
            None,
            &[0, 1],
        ),
        "map.update" => (
            &[B, B, B, C],
            ResultOwnership::MapOperation { consumed: Some(3) },
            Some(Callback::Borrowed(1)),
            &[0, 1, 2, 3],
        ),
        "map.merge-with" => (
            &[B, B, B],
            ResultOwnership::MapOperation { consumed: None },
            Some(Callback::Borrowed(0)),
            &[0, 1, 2],
        ),
        "map.map-values" | "map.filter" => (
            &[B, B],
            ResultOwnership::MapOperation { consumed: None },
            Some(Callback::Borrowed(0)),
            &[0, 1],
        ),
        "set.union" | "set.intersect" | "set.diff" => (
            &[B, B],
            ResultOwnership::MapOperation { consumed: None },
            None,
            &[0, 1],
        ),
        _ => return None,
    };
    Some(Contract {
        arguments,
        result,
        callback,
        aliases,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrowed_arguments_need_an_independent_nonescape_proof() {
        assert!(borrows_without_escape("length", 0));
        assert!(!borrows_without_escape("length", 1));
        assert!(borrows_without_escape("array.length", 0));
        assert!(borrows_without_escape("array.get", 1));
        assert!(borrows_without_escape("hash", 0));
        assert!(!borrows_without_escape("hash", 1));
        assert!(borrows_without_escape("array._show-list", 0));
        assert!(!borrows_without_escape("array._show-list", 1));
        assert!(!borrows_without_escape("ad.push", 0));
        assert!(!borrows_without_escape("ad.push", 1));
        assert!(!borrows_without_escape("ad.push-owned", 0));
        assert!(!borrows_without_escape("ad.push-owned", 1));
        let recording = primitive("ad.push").unwrap();
        assert_eq!(recording.arguments, &[Argument::Borrow; 4]);
        assert_eq!(recording.result, ResultOwnership::Shared);
        assert!(recording.callback.is_none() && recording.aliases.is_empty());
        let typed_recording = primitive("ad.push-owned").unwrap();
        assert_eq!(
            typed_recording.arguments,
            &[
                Argument::Borrow,
                Argument::Consume,
                Argument::Borrow,
                Argument::Consume
            ]
        );
        assert!(typed_recording.callback.is_none() && typed_recording.aliases.is_empty());
        let display = primitive("array._show-list").unwrap();
        assert_eq!(display.arguments, &[Argument::Borrow]);
        assert_eq!(display.result, ResultOwnership::FreshLeaf);
        assert!(display.callback.is_none() && display.aliases.is_empty());
        assert!(borrows_without_escape("map", 0));
        assert!(!borrows_without_escape("map", 1));
        assert!(!borrows_without_escape("task.spawn", 0));
        for symbol in ["array.get", "get", "put", "ad.tape-owned", "unknown"] {
            assert!(!borrows_without_escape(symbol, 0), "{symbol}");
        }
    }

    #[test]
    fn declared_collection_and_text_boundaries_have_consistent_contracts() {
        let ap = primitive("list.ap").unwrap();
        assert_eq!(ap.arguments, &[Argument::Borrow, Argument::Borrow]);
        assert_eq!(ap.result, ResultOwnership::FreshSpine);
        assert!(ap.callback.is_none());
        assert_eq!(ap.aliases, &[0, 1]);
        let flat_map = primitive("list.flat-map").unwrap();
        assert_eq!(flat_map.arguments, &[Argument::Borrow, Argument::Borrow]);
        assert_eq!(flat_map.result, ResultOwnership::FreshSpine);
        assert_eq!(flat_map.callback, Some(Callback::Borrowed(0)));
        assert_eq!(flat_map.aliases, &[0, 1]);
        for symbol in [
            "channel.make",
            "channel.recv",
            "channel.recv-for",
            "channel.close",
        ] {
            let channel = primitive(symbol).unwrap();
            assert_eq!(channel.result, ResultOwnership::ChannelOperation);
            assert!(channel.arguments.iter().all(|arg| *arg == Argument::Borrow));
        }
        let send = primitive("channel.send").unwrap();
        assert_eq!(send.result, ResultOwnership::ChannelOperation);
        assert_eq!(send.arguments, &[Argument::Borrow, Argument::Consume]);
        assert!(send.aliases.is_empty());
        let spawn = primitive("task.spawn").unwrap();
        assert_eq!(spawn.argument(0), Argument::Consume);
        assert_eq!(spawn.callback, Some(Callback::Retained(0)));
        assert_eq!(spawn.result, ResultOwnership::OwnedTask);
        let await_contract = primitive("task.await").unwrap();
        assert_eq!(await_contract.argument(0), Argument::Borrow);
        assert_eq!(await_contract.result, ResultOwnership::OwnedTaskOption);
        assert!(!spawn.borrows_callback()); // asynchronous callbacks still escape
        let scope = primitive("task.scope").unwrap();
        assert!(scope.borrows_callback());
        assert_eq!(scope.argument(0), Argument::Borrow);
        assert_eq!(scope.result, ResultOwnership::OwnedCallback);
        let ad_scope = primitive("ad.scope").unwrap();
        assert_eq!(ad_scope.argument(0), Argument::Borrow);
        assert_eq!(ad_scope.callback, Some(Callback::Borrowed(0)));
        assert_eq!(ad_scope.result, ResultOwnership::OwnedCallback);
        assert_eq!(ad_scope.argument(1), Argument::Borrow);
        assert_eq!(ad_scope.aliases, &[0, 1]);
        let within = primitive("task.within").unwrap();
        assert_eq!(within.argument(1), Argument::Consume);
        assert_eq!(within.callback, Some(Callback::Retained(1)));
        assert!(!within.borrows_callback());
        for (library, collections) in [
            (include_str!("../lib/collections.fwp"), true),
            (include_str!("../lib/string.fwp"), false),
            (include_str!("../lib/task.fwp"), false),
            (include_str!("../lib/ffi.fwp"), false),
        ] {
            for line in library.lines() {
                let Some(declaration) = line.strip_prefix("foreign \"fwp\" ") else {
                    continue;
                };
                let symbol = declaration.split_whitespace().next().unwrap();
                if collections
                    && !["array.", "map.", "set.", "bytes."]
                        .iter()
                        .any(|p| symbol.starts_with(p))
                {
                    continue;
                }
                let c = primitive(symbol).unwrap_or_else(|| panic!("missing contract: {symbol}"));
                assert!(c.aliases.iter().all(|i| *i < c.arguments.len()), "{symbol}");
                if let Some(i) = c.callback_argument() {
                    assert_eq!(
                        c.argument(i),
                        if matches!(symbol, "task.spawn" | "task.within") {
                            Argument::Consume
                        } else if c.borrows_callback()
                            || matches!(c.callback, Some(Callback::Retained(_)))
                        {
                            Argument::Borrow
                        } else {
                            Argument::Share
                        },
                        "{symbol}"
                    );
                }
                let consumed: Vec<_> = c
                    .arguments
                    .iter()
                    .enumerate()
                    .filter_map(|(i, a)| (*a == Argument::Consume).then_some(i))
                    .collect();
                match c.result {
                    ResultOwnership::ArrayOperation { consumed: argument }
                    | ResultOwnership::MapOperation { consumed: argument } => {
                        assert_eq!(
                            consumed,
                            argument.into_iter().collect::<Vec<_>>(),
                            "{symbol}"
                        );
                    }
                    ResultOwnership::OwnedContainer { argument, .. }
                    | ResultOwnership::OwnedAccumulator { argument, .. } => {
                        assert_eq!(consumed, vec![argument], "{symbol}")
                    }
                    ResultOwnership::OwnedLeaf { argument } => {
                        assert_eq!(consumed, vec![argument], "{symbol}");
                        assert_eq!(c.aliases, &[argument], "{symbol}");
                    }
                    ResultOwnership::AliasTail { argument }
                    | ResultOwnership::AliasArgument { argument }
                    | ResultOwnership::AliasLeaf { argument }
                    | ResultOwnership::FreshOrAliasLeaf { argument } => {
                        assert!(consumed.is_empty(), "{symbol}");
                        assert_eq!(c.argument(argument), Argument::Borrow, "{symbol}");
                        assert!(c.aliases.contains(&argument), "{symbol}");
                    }
                    ResultOwnership::FreshTree => {
                        assert!(
                            consumed.is_empty() && c.aliases.is_empty() && c.callback.is_none(),
                            "{symbol}"
                        );
                    }
                    ResultOwnership::ChannelOperation if symbol == "channel.send" => {
                        assert_eq!(consumed, vec![1], "{symbol}");
                    }
                    ResultOwnership::OwnedTask => assert_eq!(consumed, vec![0], "{symbol}"),
                    ResultOwnership::OwnedTaskOption if symbol == "task.within" => {
                        assert_eq!(consumed, vec![1], "{symbol}");
                    }
                    _ => assert!(consumed.is_empty(), "{symbol}"),
                }
            }
        }
        let lists = include_str!("../lib/list.fwp");
        for symbol in [
            "map",
            "filter",
            "take-while",
            "drop-while",
            "find",
            "sort-by",
        ] {
            assert!(lists
                .lines()
                .any(|line| line.starts_with(&format!("foreign \"fwp\" {symbol} :"))));
            let contract = primitive(symbol).unwrap();
            assert!(contract.borrows_callback());
            assert_eq!(contract.callback, Some(Callback::Borrowed(0)));
            assert_eq!(contract.arguments, &[Argument::Borrow, Argument::Borrow]);
        }
        for (symbol, callback) in [("scan", 0), ("iterate", 1)] {
            assert!(lists
                .lines()
                .any(|line| line.starts_with(&format!("foreign \"fwp\" {symbol} :"))));
            let contract = primitive(symbol).unwrap();
            assert_eq!(contract.arguments, &[Argument::Borrow; 3]);
            assert_eq!(contract.callback, Some(Callback::Borrowed(callback)));
            assert_eq!(contract.result, ResultOwnership::FreshSpine);
            assert!(contract.aliases.iter().all(|i| *i < 3));
        }
        for symbol in [
            "reverse", "take", "append", "flatten", "drop", "nth", "index-of", "sort", "unique",
            "zip", "unzip", "chunks", "range", "repeat",
        ] {
            assert!(lists
                .lines()
                .any(|line| line.starts_with(&format!("foreign \"fwp\" {symbol} :"))));
            let c = primitive(symbol).unwrap();
            assert!(c.arguments.iter().all(|a| *a == Argument::Borrow));
            assert!(c.callback.is_none());
            assert!(c.aliases.iter().all(|i| *i < c.arguments.len()));
            if let ResultOwnership::CopiedSpine {
                tail: Some(argument),
                ..
            }
            | ResultOwnership::AliasTail { argument } = c.result
            {
                assert!(c.aliases.contains(&argument), "{symbol}");
                assert_eq!(c.argument(argument), Argument::Borrow);
            }
        }
        assert!(include_str!("../lib/prelude.fwp")
            .lines()
            .any(|line| line.starts_with("foreign \"fwp\" loop :")));
        let loop_contract = primitive("loop").unwrap();
        assert_eq!(
            loop_contract.arguments,
            &[Argument::Borrow, Argument::Consume]
        );
        assert_eq!(loop_contract.callback, Some(Callback::Borrowed(0)));
        assert_eq!(
            loop_contract.result,
            ResultOwnership::OwnedAccumulator {
                argument: 1,
                runtime: "loop",
            }
        );
        let final_iteration = primitive("list._iterate-last").unwrap();
        assert_eq!(
            final_iteration.arguments,
            &[Argument::Borrow, Argument::Borrow, Argument::Consume]
        );
        assert_eq!(final_iteration.callback, Some(Callback::Borrowed(1)));
        assert_eq!(final_iteration.aliases, &[1, 2]);
        assert_eq!(
            final_iteration.result,
            ResultOwnership::OwnedAccumulator {
                argument: 2,
                runtime: "iterate_last",
            }
        );
        let last = primitive("last").unwrap();
        assert_eq!(last.arguments, &[Argument::Borrow]);
        assert_eq!(last.result, ResultOwnership::FreshOuter);
        assert_eq!(last.aliases, &[0]);
        assert!(primitive("array.map").unwrap().borrows_callback());
        assert!(primitive("array.zip-with").unwrap().borrows_callback());
        assert!(primitive("array.update-from").unwrap().borrows_callback());
        assert!(primitive("array.fold-pairs").unwrap().borrows_callback());
        assert!(primitive("map.map-values").unwrap().borrows_callback());
        assert!(primitive("unknown").is_none());
    }
}
