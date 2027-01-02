# Standard library

A signature reference; start with [tutorials 1–5](tutorials/README.md).
Sections that begin with `import` need that line in the program; the others are
always available. Signatures describe functions,
not complete programs to paste into a file.

| Notation | Meaning |
|---|---|
| `A -> B` | Takes A, returns B; repeated arrows take inputs one at a time. |
| `List[a]` | List with element type `a`. |
| `where Ord[a]` | Requires ordering operations for `a`. |
| `! e` / `! {IO}` | Propagates effects / requires IO. |
| `foreign "fwp"` | Runtime primitive; no external C function to supply. |
| `builtin` | Type with hidden runtime implementation. |

Read `map : (a -> b ! e) -> List[a] -> List[b] ! e` in three steps:

1. Supply a function from `a` to `b`, possibly performing effects `e`.
2. Supply a list of `a` values; the transformed data comes last.
3. Receive a list of `b` values, with those same effects.

Example: `[1, 2] | map (add 1)` gives `[2, 3]`.

Generated from `lib/*.fwp` by `tests/stdlib_doc.rs`; edit those sources.
Regenerate with `FWP_BLESS=1 cargo test --test stdlib_doc` on a GitHub runner,
or through `scripts/local-guard.py` when local limits permit.

- [Prelude](#prelude)
- [Lists](#lists)
- [Option and Result](#option-and-result)
- [Strings](#strings)
- [Arrays, maps, sets and bytes](#arrays-maps-sets-and-bytes)
- [Iterators](#iterators)
- [Console, environment and time](#console-environment-and-time)
- [Files, directories and paths](#files-directories-and-paths)
- [Processes](#processes)
- [Command-line programs and terminals](#command-line-programs-and-terminals)
- [CSV](#csv)
- [Tasks and channels](#tasks-and-channels)
- [Networking](#networking)
- [TLS](#tls)
- [HTTP](#http)
- [WebSocket](#websocket)
- [JSON](#json)
- [REST endpoints and clients](#rest-endpoints-and-clients)
- [MCP servers](#mcp-servers)
- [gRPC](#grpc)
- [URLs](#urls)
- [Logs and metrics](#logs-and-metrics)
- [Vectors, matrices and complex numbers](#vectors-matrices-and-complex-numbers)
- [Automatic differentiation](#automatic-differentiation)
- [Tensor expressions](#tensor-expressions)
- [Balanced ternary](#balanced-ternary)
- [SIMD](#simd)
- [C interop](#c-interop)
- [Real numbers for numerical modules](#real-numbers-for-numerical-modules)
- [Pseudorandom numbers](#pseudorandom-numbers)
- [Special functions](#special-functions)
- [Probability distributions](#probability-distributions)
- [Descriptive statistics](#descriptive-statistics)
- [Factorizations and equations](#factorizations-and-equations)
- [Fourier transforms](#fourier-transforms)
- [Sparse matrices](#sparse-matrices)
- [Curves through points](#curves-through-points)
- [Integrals](#integrals)
- [Zeros of functions](#zeros-of-functions)
- [Minima, curve fitting and systems of equations](#minima-curve-fitting-and-systems-of-equations)
- [Differential equations](#differential-equations)
- [Hash maps](#hash-maps)
- [Hash sets](#hash-sets)
- [Deques](#deques)
- [Priority queues](#priority-queues)

## Prelude

`lib/prelude.fwp`

Core types and functions. The transformed input comes last:
`5 | sub 1` gives `4`; `10 | div 2` gives `5`; `3 | lt 5` gives `True`.

| Helper | Example |
|---|---|
| `id` returns its input | `5 | id` gives `5`. |
| `const x` ignores an input | `5 | const 1` gives `1`. |
| `both f g` computes two results | `5 | both id (add 1)` gives `(5, 6)`. |
| `fork h f g` passes both results to `h` | Uses `f`'s result first, then `g`'s. |

A number is a value; `const` explicitly makes a function returning that value.
See [lesson 1](tutorials/01-pipes-and-functions/README.md).

```fwp
I8 = builtin
I16 = builtin
I32 = builtin
I64 = builtin
I128 = builtin
U8 = builtin
U16 = builtin
U32 = builtin
U64 = builtin
U128 = builtin
ISize = builtin
USize = builtin
F16 = builtin
BF16 = builtin
F32 = builtin
F64 = builtin
F128 = builtin
String = builtin
Bytes = builtin
Trit = builtin
TInt[N] = builtin
Array[T] = builtin
Map[K, V] = builtin
Set[T] = builtin
Duration = { nanos: I64 }

Bool =
    | False
    | True

Ordering =
    | Less
    | Equal
    | Greater

Option[T] =
    | None
    | Some T

Result[T, E] =
    | Ok T
    | Err E

List[T] =
    | Nil
    | Cons T List[T]

Syntax =
    | SName String
    | SCtor String
    | SInt I64
    | SFloat String
    | SStr String
    | SSelect List[String]
    | SApply Syntax List[Syntax]
    | SPipe Syntax Syntax
    | SUnit
    | STuple List[Syntax]
    | SList List[Syntax]
    | SRecord List[(String, Syntax)]
    | SMatch List[(SynPat, Syntax)]
    | SComptime Syntax
    # any other construct, as source text
    | SOther String
    # a macro invocation `name!(args)`
    | SMacro String List[Syntax]
    # a record form with fields: kind is "with", "update", "make",
    # "make T", or "record T" for `T { ... }`
    | SFields String List[(String, Syntax)]
    | SLet SynPat Syntax Syntax
    | SLambda SynPat Syntax
    | SQuote Syntax

SynPat =
    | PHole
    | PInt I64
    | PStr String
    | PCtor String List[SynPat]
    | PBare String
    | PTuple List[SynPat]
    | PUnit
    | PName String
    | PRecord List[(String, SynPat)]
    | PIgnore

# Renders a syntax value as source text, without evaluating it. For example,
# `SApply (SName "add") [SInt 1] | syntax.show` returns "add 1". The returned
# string owns its storage; the input syntax value is unchanged.
syntax.show : Syntax -> String
TypeInfo = { name: String, args: List[String], shape: TypeShape }

TypeShape =
    | ShapePrim
    | ShapeFunction
    | ShapeTuple List[String]
    | ShapeRecord List[FieldInfo]
    | ShapeVariants List[VariantInfo]
FieldInfo = { name: String, ty: String }
VariantInfo = { name: String, fields: List[String] }
id : a -> a
const : a -> b -> a
flip : (a -> b -> c ! e) -> b -> a -> c ! e
compose : (a -> b ! e) -> (b -> c ! e) -> a -> c ! e
apply : a -> (a -> b ! e) -> b ! e
fork : (b -> c -> d ! e) -> (a -> b ! e) -> (a -> c ! e) -> a -> d ! e where Dup[a]
both : (a -> b ! e) -> (a -> c ! e) -> a -> (b, c) ! e where Dup[a]
dup : a -> (a, a) where Dup[a]
on : (b -> b -> c ! e) -> (a -> b ! e) -> a -> a -> c ! e
uncurry : (a -> b -> c ! e) -> (a, b) -> c ! e
curry : ((a, b) -> c ! e) -> a -> b -> c ! e
swap : (a, b) -> (b, a)
first : (a -> c ! e) -> (a, b) -> (c, b) ! e
second : (b -> c ! e) -> (a, b) -> (a, c) ! e
if : (a -> Bool ! e) -> (a -> b ! e) -> (a -> b ! e) -> a -> b ! e where Dup[a]
then2 : (a -> b -> c ! e) -> (c -> d ! e) -> a -> b -> d ! e
curry3 : ((a, b, c) -> d ! e) -> a -> b -> c -> d ! e
uncurry3 : (a -> b -> c -> d ! e) -> (a, b, c) -> d ! e
tap : (a -> b ! e) -> a -> a ! e where Dup[a]

# One step of `loop`: go again from a new state, or stop with a result.
Step[S, R] =
    | Again S
    | Stop R

# Call the step with the current state: Again supplies the next state,
# Stop returns the result. The loop itself uses constant stack space;
# the step can still recurse or build growing data.
loop : (s -> Step[s, r] ! e) -> s -> r ! e

trait Add[T] =
    add : T -> T -> T

trait Sub[T] =
    sub : T -> T -> T

trait Mul[T] =
    mul : T -> T -> T

trait Div[T] =
    div : T -> T -> T

trait Rem[T] =
    rem : T -> T -> T

trait Neg[T] =
    neg : T -> T

trait Zero[T] =
    zero : T

trait One[T] =
    one : T

trait FromInt[T] =
    from-int : I64 -> T

trait FromFloat[T] =
    from-float : F64 -> T
trait Ring[T] : Add[T], Sub[T], Mul[T], Zero[T], One[T] = {}
trait Field[T] : Ring[T], Div[T] = {}

# Primitive implementations; the impls themselves are generated for every
# numeric primitive type.
prim.add : a -> a -> a
prim.sub : a -> a -> a
prim.mul : a -> a -> a
prim.div : a -> a -> a
prim.rem : a -> a -> a
prim.neg : a -> a
prim.zero : a
prim.one : a
prim.from-int : I64 -> a
prim.from-float : F64 -> a

# Stop the program with `fwp: trap: <message>` (exit code 101), as a failed
# run-time check does; for library invariants, not for recoverable errors.
prim.trap : String -> a

# Explicit overflow behaviour (default arithmetic is checked and traps).
wrapping.add : a -> a -> a where Integer[a]
wrapping.sub : a -> a -> a where Integer[a]
wrapping.mul : a -> a -> a where Integer[a]
saturating.add : a -> a -> a where Integer[a]
saturating.sub : a -> a -> a where Integer[a]
saturating.mul : a -> a -> a where Integer[a]
overflowing.add : a -> a -> (a, Bool) where Integer[a]
overflowing.sub : a -> a -> (a, Bool) where Integer[a]
overflowing.mul : a -> a -> (a, Bool) where Integer[a]
checked.add : a -> a -> Option[a] where Integer[a]
checked.sub : a -> a -> Option[a] where Integer[a]
checked.mul : a -> a -> Option[a] where Integer[a]
checked.div : a -> a -> Option[a] where Integer[a]

# Bit operations.
bit.and : a -> a -> a where Integer[a]
bit.or : a -> a -> a where Integer[a]
bit.xor : a -> a -> a where Integer[a]
bit.not : a -> a where Integer[a]
bit.shl : U32 -> a -> a where Integer[a]
bit.shr : U32 -> a -> a where Integer[a]

# Explicit conversions (there are no implicit ones).
int.convert : a -> Option[b] where Integer[a], Integer[b]
int.to-float : a -> b where Integer[a], Float[b]
float.to-int : a -> Option[b] where Float[a], Integer[b]

# Converting to the same float type preserves every bit, including NaN payloads.
# Converting to a different type rounds to that destination format.
float.convert : a -> b where Float[a], Float[b]

# The IEEE 754 encoding of a float, and back: `1.0 | f64.to-bits` is
# 0x3ff0000000000000. Both directions keep every bit, including NaN payloads.
f64.to-bits : F64 -> U64
f64.from-bits : U64 -> F64
f32.to-bits : F32 -> U32
f32.from-bits : U32 -> F32

# Floating point. The elementary functions are methods of `Floating`, so
# generic numeric code also works for dual and complex numbers.
trait Floating[T] =
    sqrt : T -> T
    exp : T -> T
    ln : T -> T
    sin : T -> T
    cos : T -> T
    tan : T -> T
prim.sqrt : a -> a where Float[a] = "sqrt"
prim.exp : a -> a where Float[a] = "exp"
prim.ln : a -> a where Float[a] = "ln"
prim.sin : a -> a where Float[a] = "sin"
prim.cos : a -> a where Float[a] = "cos"
prim.tan : a -> a where Float[a] = "tan"

# Scalar floating functions preserve their input format: F16, BF16, F32,
# F64 or F128. These require Float, not Floating; dual/complex instances do
# not acquire automatic derivative rules from these scalar declarations.
# Inverse trig returns radians. asin/acos require [-1, 1]; acosh requires
# x >= 1 and atanh requires [-1, 1] (endpoints give signed infinity).
# Inputs outside the real domain give NaN, not an exception.
asin : a -> a where Float[a]
acos : a -> a where Float[a]
atan : a -> a where Float[a]
sinh : a -> a where Float[a]
cosh : a -> a where Float[a]
tanh : a -> a where Float[a]
asinh : a -> a where Float[a]
acosh : a -> a where Float[a]
atanh : a -> a where Float[a]

# log2/log10 use bases 2/10. log1p x computes ln(1+x) accurately near zero;
# expm1 x computes exp(x)-1 accurately there. exp2 x is 2 raised to x.
log2 : a -> a where Float[a]
log10 : a -> a where Float[a]
log1p : a -> a where Float[a]
exp2 : a -> a where Float[a]
expm1 : a -> a where Float[a]

# y | atan2 x returns the angle of (x,y) in radians, including its quadrant.
# 3.0 | hypot 4.0 is 5.0: hypot scales before squaring to avoid unnecessary
# overflow/underflow. Both arguments must have the same floating type.
atan2 : a -> a -> a where Float[a]
hypot : a -> a -> a where Float[a]
pow : a -> a -> a where Float[a]
floor : a -> a where Float[a]
ceil : a -> a where Float[a]
round : a -> a where Float[a]
abs : a -> a where Signed[a]
eq : a -> a -> Bool where Eq[a]
ne : a -> a -> Bool where Eq[a]
lt : a -> a -> Bool where Ord[a]
le : a -> a -> Bool where Ord[a]
gt : a -> a -> Bool where Ord[a]
ge : a -> a -> Bool where Ord[a]
compare : a -> a -> Ordering where Ord[a]
min : a -> a -> a where Ord[a]
max : a -> a -> a where Ord[a]

# hash returns a deterministic 64-bit fingerprint using FNV-1a over the typed
# binary encoding. For example, 1i8 contributes one byte; 1i64 contributes eight
# little-endian bytes, so their hashes need not match. This is not a cryptographic
# hash. Native code borrows the input and hashes its bytes without a temporary buffer.
hash : a -> U64 where Hash[a]
not : Bool -> Bool
and : Bool -> Bool -> Bool
or : Bool -> Bool -> Bool

trait Functor[F] =
    fmap : (a -> b ! e) -> F[a] -> F[b] ! e

trait Applicative[F] : Functor[F] =
    pure : a -> F[a]
    ap : F[a -> b] -> F[a] -> F[b]

trait Monad[M] : Applicative[M] =
    bind : (a -> M[b] ! e) -> M[a] -> M[b] ! e
list.flat-map : (a -> List[b] ! e) -> List[a] -> List[b] ! e
list.ap : List[a -> b] -> List[a] -> List[b]
fail : x -> a ! {Error[x]}
attempt : (a -> b ! {Error[x] | e}) -> a -> Result[b, x] ! e
try : Result[a, x] -> a ! {Error[x]}
or-fail : x -> Option[a] -> a ! {Error[x]}
get : () -> s ! {State[s]}
put : s -> () ! {State[s]}
modify : (s -> s) -> () ! {State[s]}
run-state : s -> (a -> b ! {State[s] | e}) -> a -> (b, s) ! e
random.u64 : () -> U64 ! {Random}
random.f64 : () -> F64 ! {Random}
resource File = builtin
IoError = { kind: String, message: String }
file.open : String -> File ! {FileIO, Error[IoError]}
file.create : String -> File ! {FileIO, Error[IoError]}
file.close : File -> () ! {FileIO}
file.read-all : File -> (String, File) ! {FileIO, Error[IoError]}
file.write : String -> File -> File ! {FileIO, Error[IoError]}
file.with : String -> (File -> (a, File) ! {FileIO, Error[IoError] | e}) -> a ! {FileIO, Error[IoError] | e}

# Read the complete UTF-8 text. Missing files and invalid UTF-8 raise IoError.
# For example, file.read "notes.txt" returns that file's contents as a String.
file.read : String -> String ! {FileIO, Error[IoError]}

# Create or replace a text file; an existing file is truncated, not appended.
# For example, "hello\n" | file.write-new "notes.txt" leaves just that line.
file.write-new : String -> String -> () ! {FileIO, Error[IoError]}
print : String -> () ! {IO}
show : a -> String where Display[a]
args : () -> List[String] ! {IO}
exit : I32 -> a ! {IO}

# Print any displayable value on its own line: `x | echo`.
echo : a -> () ! {IO} where Display[a]

# Discard a value. Effects in a list or tuple happen left to right, so
# `[print "a", print "b"] | ignore` sequences them.
ignore : a -> ()
```

## Lists

`lib/list.fwp`

Lists are ordered sequences, such as `[1, 2, 3]`. Functions take the list last.

| Operation | Example result |
|---|---|
| Transform each item: `map (add 1)` | `[1, 2, 3]` becomes `[2, 3, 4]`. |
| Keep matches: `filter (gt 1)` | `[1, 2, 3]` becomes `[2, 3]`. |
| Combine with a running result: `fold add 0` | `[1, 2, 3]` becomes `6`. |

Indices start at zero. Optional lookups return `Some value` or `None`.
A predicate is a function returning `Bool`; an accumulator is the running result.

```fwp
map : (a -> b ! e) -> List[a] -> List[b] ! e
filter : (a -> Bool ! e) -> List[a] -> List[a] ! e
fold : (b -> a -> b ! e) -> b -> List[a] -> b ! e
fold-right : (a -> b -> b ! e) -> b -> List[a] -> b ! e
sort : List[a] -> List[a] where Ord[a]
sort-by : (a -> k ! e) -> List[a] -> List[a] ! e where Ord[k]
length : List[a] -> I64
reverse : List[a] -> List[a]

# `xs | append ys` is xs followed by ys.
append : List[a] -> List[a] -> List[a]
flatten : List[List[a]] -> List[a]
take : I64 -> List[a] -> List[a]
drop : I64 -> List[a] -> List[a]
take-while : (a -> Bool ! e) -> List[a] -> List[a] ! e
drop-while : (a -> Bool ! e) -> List[a] -> List[a] ! e

# `xs | zip ys` pairs each x with the y at the same position.
zip : List[b] -> List[a] -> List[(a, b)]

# `xs | zip-with f ys` is `f y x` for each pair, the subject's element last
# as everywhere else: `xs | zip-with sub ys` is x - y, like `x | sub y`.
zip-with : (b -> a -> c ! e) -> List[b] -> List[a] -> List[c] ! e
unzip : List[(a, b)] -> (List[a], List[b])

# `range 0 5` is [0, 1, 2, 3, 4].
range : a -> a -> List[a] where Integer[a]
repeat : I64 -> a -> List[a]
nth : I64 -> List[a] -> Option[a]
find : (a -> Bool ! e) -> List[a] -> Option[a] ! e
index-of : a -> List[a] -> Option[I64] where Eq[a]
unique : List[a] -> List[a] where Ord[a]
scan : (b -> a -> b ! e) -> b -> List[a] -> List[b] ! e
chunks : I64 -> List[a] -> List[List[a]]
iterate : I64 -> (a -> a ! e) -> a -> List[a] ! e
head : List[a] -> Option[a]
tail : List[a] -> Option[List[a]]

# Return the final item, or `None` for an empty list. `[7, 8] | last` is `Some 8`.
# Walks the list without constructing a reversed copy.
last : List[a] -> Option[a]
is-empty : List[a] -> Bool
any : (a -> Bool ! e) -> List[a] -> Bool ! e
all : (a -> Bool ! e) -> List[a] -> Bool ! e
count : (a -> Bool ! e) -> List[a] -> I64 ! e
contains : a -> List[a] -> Bool where Eq[a]

# (accepted, rejected), each in the original order; the predicate runs
# once per element
partition : (a -> Bool ! e) -> List[a] -> (List[a], List[a]) ! e where Dup[a]
enumerate : List[a] -> List[(I64, a)] where Dup[a]
each : (a -> () ! e) -> List[a] -> () ! e
filter-map : (a -> Option[b] ! e) -> List[a] -> List[b] ! e
maximum : List[a] -> Option[a] where Ord[a]
minimum : List[a] -> Option[a] where Ord[a]
singleton : a -> List[a]
sum : List[a] -> a where Add[a], Zero[a]
product : List[a] -> a where Mul[a], One[a]

# Fold left until the callback returns Stop state. Again state continues;
# exhaustion returns the current state, including the seed for an empty list.
# Later callbacks are skipped, but the input list is evaluated eagerly.
fold-until : (s -> a -> Step[s, s] ! e) -> s -> List[a] -> s ! e where Dup[s], Dup[a]

# Map left to right while threading explicit state. The callback takes state
# then element and returns (mapped value, next state). The result is
# (mapped list, final state); output order matches input order.
map-accum : (s -> a -> (b, s) ! e) -> s -> List[a] -> (List[b], s) ! e where Dup[s], Dup[a], Dup[b]
```

## Option and Result

`lib/option.fwp`

`Option[T]` represents a possibly absent value: `Some value` or `None`.
`Result[T, E]` represents success or an explained failure: `Ok value` or `Err error`.

- `Some 3 | option.map (add 1)` gives `Some 4`.
- `None | option.unwrap-or 0` gives `0`.
- An `Error[E]` effect transfers control to a handler; `attempt` turns it into a Result.

`curry` converts a tuple-taking function to successive single-argument calls.
In a tuple match, forwarding holes supply payloads to the arm in order.

```fwp
option.map : (a -> b ! e) -> Option[a] -> Option[b] ! e
option.and-then : (a -> Option[b] ! e) -> Option[a] -> Option[b] ! e
option.ap : Option[a -> b] -> Option[a] -> Option[b]
option.unwrap-or : a -> Option[a] -> a
option.or-else : Option[a] -> Option[a] -> Option[a]
option.is-some : Option[a] -> Bool
option.is-none : Option[a] -> Bool
option.to-list : Option[a] -> List[a]
option.filter : (a -> Bool ! e) -> Option[a] -> Option[a] ! e where Dup[a]
result.map : (a -> b ! e) -> Result[a, x] -> Result[b, x] ! e
result.map-err : (x -> y ! e) -> Result[a, x] -> Result[a, y] ! e
result.and-then : (a -> Result[b, x] ! e) -> Result[a, x] -> Result[b, x] ! e
result.unwrap-or : a -> Result[a, x] -> a
result.is-ok : Result[a, x] -> Bool
result.to-option : Result[a, x] -> Option[a]
result.from-option : x -> Option[a] -> Result[a, x]
```

## Strings

`lib/string.fwp`

Strings are immutable UTF-8 text. A Unicode scalar is one code point;
a displayed character can contain several, such as a letter plus an accent.

- `string.length` counts scalars; `string.byte-length` counts encoded bytes.
- `lower` and `upper` change ASCII letters only: `"Hi" | lower` gives `"hi"`.
- `concat "!"` appends to the input: `"hi" | concat "!"` gives `"hi!"`.

Positions use scalar indices unless the operation explicitly names bytes.

```fwp
trim : String -> String
trim-start : String -> String
trim-end : String -> String
lower : String -> String
upper : String -> String

# `s | concat t` is s followed by t.
concat : String -> String -> String
string.length : String -> I64
string.byte-length : String -> I64
string.chars : String -> List[String]

# `"a,b" | split ","` is ["a", "b"].
split : String -> String -> List[String]

# `["a", "b"] | join ", "` is "a, b".
join : String -> List[String] -> String
lines : String -> List[String]
words : String -> List[String]
string.contains : String -> String -> Bool
starts-with : String -> String -> Bool
ends-with : String -> String -> Bool

# `s | replace "a" "b"` replaces every "a" by "b".
replace : String -> String -> String -> String
string.repeat : I64 -> String -> String
string.reverse : String -> String
string.slice : I64 -> I64 -> String -> String
string.find : String -> String -> Option[I64]

# `s | pad-left n fill` puts copies of the first character of `fill` before
# `s` until it is n characters (Unicode scalar values) long; pad-right puts
# them after. A string already n or more characters long is returned
# unchanged (never truncated), as it is for an empty `fill` or n <= 0.
pad-left : I64 -> String -> String -> String
pad-right : I64 -> String -> String -> String
string.codepoints : String -> List[U32]
string.from-codepoints : List[U32] -> Option[String]
string.to-bytes : String -> Bytes
string.from-bytes : Bytes -> Option[String]
parse-int : String -> Option[a] where Integer[a]

# decimal and exponent notation, plus `nan`, `inf`, `-inf` and `infinity`
# in any case (so `show` output such as "NaN" parses back)
parse-float : String -> Option[a] where Float[a]

# Fill `{}` placeholders with the fields of a tuple or record (or with the
# value itself), displayed as by `show` but with strings unquoted:
# `("x", 2) | format "{} = {}"` is "x = 2". `{{` and `}}` are literal braces.
# The number of placeholders must equal the number of values (the fields,
# or 1 for any other value); a mismatch is a trap.
format : String -> a -> String where Display[a]
string.is-empty : String -> Bool

# the parts before and after the first occurrence of a separator
string.split-once : String -> String -> Option[(String, String)]
```

## Arrays, maps, sets and bytes

`lib/collections.fwp`

Immutable indexed arrays, ordered maps/sets and raw byte strings.

| Type | Stores | Example operation |
|---|---|---|
| `Array[T]` | Values by zero-based position | `array.get 0` returns the first as an Option. |
| `Map[K, V]` | A value for each unique key | `map.get key` looks up that key. |
| `Set[T]` | Distinct values | Keys use the comparison trait `Ord`. |
| `Bytes` | Raw bytes | Separate from Unicode text. |

Updates return new logical values; proved unique storage may be reused.
`map f` transforms a list; `map.get` looks up a key/value map.

```fwp
array.from-list : List[a] -> Array[a]
array.to-list : Array[a] -> List[a]
array.length : Array[a] -> I64
array.get : I64 -> Array[a] -> Option[a]
array.set : I64 -> a -> Array[a] -> Option[Array[a]]
array.push : a -> Array[a] -> Array[a]

# `xs | array.truncate n` keeps the first `n` elements. An array nobody else holds
# is shortened in place and keeps its memory for later `array.push`; a shared one
# is copied. `array.slice` does not copy large arrays of numbers.
array.truncate : I64 -> Array[a] -> Array[a]
array.make : I64 -> a -> Array[a]
array.generate : I64 -> (I64 -> a ! e) -> Array[a] ! e
array.map : (a -> b ! e) -> Array[a] -> Array[b] ! e

# `xs | array.zip-with f ys` combines elements at the same position as `f y x`,
# in the argument order of `zip-with`. It stops at the shorter array.
array.zip-with : (b -> a -> c ! e) -> Array[b] -> Array[a] -> Array[c] ! e

# `xs | array.update-from f from to count` replaces `count` elements, starting
# at `to`, by combining each with one from the same array, starting at `from`:
# element `to + k` becomes `f xs[from + k] xs[to + k]`. Both ranges must lie in
# the array and may not partly overlap; otherwise the program stops. An array
# nobody else holds is updated in place, with one check for the whole range.
array.update-from : (a -> a -> a ! e) -> I64 -> I64 -> I64 -> Array[a] -> Array[a] ! e

# `xs | array.exchange i j count` swaps the `count` elements starting at `i` with
# those starting at `j`, under the same rules for the two ranges.
array.exchange : I64 -> I64 -> I64 -> Array[a] -> Array[a]
array.fold : (b -> a -> b ! e) -> b -> Array[a] -> b ! e

# `xs | array.fold-pairs f start i ys j count` folds over `count` pairs, one
# element of each array: `f` takes the result so far, `ys[j + k]` and `xs[i + k]`.
# Both ranges must lie in their arrays; otherwise the program stops. With `f` as
# `fn sum -> fn y -> fn x -> sum + x * y` this is the dot product of two ranges.
array.fold-pairs : (b -> a -> a -> b ! e) -> b -> I64 -> Array[a] -> I64 -> I64 -> Array[a] -> b ! e
array.slice : I64 -> I64 -> Array[a] -> Array[a]
array.append : Array[a] -> Array[a] -> Array[a]
array.sort : Array[a] -> Array[a] where Ord[a]

# The elements in the opposite order. An array nobody else holds is reversed in
# place; a shared one is copied once.
array.reverse : Array[a] -> Array[a]

# `xs | array.filter f` keeps the elements for which `f` gives True, in order.
# An array nobody else holds is changed in place and keeps its memory; a shared
# one is copied once, when the first element after a rejected one moves.
array.filter : (a -> Bool ! e) -> Array[a] -> Array[a] ! e where Dup[a]
map.empty : Map[k, v]
map.insert : k -> v -> Map[k, v] -> Map[k, v] where Ord[k]
map.get : k -> Map[k, v] -> Option[v] where Ord[k]
map.remove : k -> Map[k, v] -> Map[k, v] where Ord[k]
map.contains : k -> Map[k, v] -> Bool where Ord[k]
map.size : Map[k, v] -> I64
map.keys : Map[k, v] -> List[k]
map.values : Map[k, v] -> List[v]
map.to-list : Map[k, v] -> List[(k, v)]
map.from-list : List[(k, v)] -> Map[k, v] where Ord[k]

# `m | map.update k f d` applies f to the value at k (or to d if absent).
map.update : k -> (v -> v ! e) -> v -> Map[k, v] -> Map[k, v] ! e where Ord[k]
map.map-values : (v -> w ! e) -> Map[k, v] -> Map[k, w] ! e

# `m | map.filter (fn k -> fn v -> v > 0)` keeps the entries for which the
# callback gives True. It runs once for each entry, in key order.
map.filter : (k -> v -> Bool ! e) -> Map[k, v] -> Map[k, v] ! e where Dup[k], Dup[v]

# `m | map.merge-with f other` has the keys of both maps, in one pass over them.
# For a key in both, the value is `f y x`, where `y` is from `other` and `x` from
# `m`: the argument order of `zip-with`. `map.merge-with add` adds counts.
map.merge-with : (v -> v -> v ! e) -> Map[k, v] -> Map[k, v] -> Map[k, v] ! e where Ord[k], Dup[k], Dup[v]
set.empty : Set[a]
set.insert : a -> Set[a] -> Set[a] where Ord[a]
set.remove : a -> Set[a] -> Set[a] where Ord[a]
set.contains : a -> Set[a] -> Bool where Ord[a]
set.size : Set[a] -> I64
set.to-list : Set[a] -> List[a]
set.from-list : List[a] -> Set[a] where Ord[a]
set.union : Set[a] -> Set[a] -> Set[a] where Ord[a]
set.intersect : Set[a] -> Set[a] -> Set[a] where Ord[a]
set.diff : Set[a] -> Set[a] -> Set[a] where Ord[a]
bytes.from-list : List[U8] -> Bytes
bytes.to-list : Bytes -> List[U8]
bytes.length : Bytes -> I64
bytes.get : I64 -> Bytes -> Option[U8]
bytes.slice : I64 -> I64 -> Bytes -> Bytes
bytes.append : Bytes -> Bytes -> Bytes

# Count occurrences: `["a", "b", "a"] | frequencies`.
frequencies : List[a] -> Map[a, I64] where Ord[a]

# The elements by key, in their original order:
# `[1, 2, 3, 4] | group-by (rem 2)` is `map {0: [2, 4], 1: [1, 3]}`.
group-by : (a -> k ! e) -> List[a] -> Map[k, List[a]] ! e where Ord[k]

# offset of the first occurrence of a byte sequence
bytes.find : Bytes -> Bytes -> Option[I64]
```

## Iterators

`lib/iter.fwp`

An iterator supplies values on demand, so it can describe an infinite sequence.
`Yield` holds a value and a function producing the rest; `Done` ends it.

`0 | iter.count-from | iter.take 3 | iter.to-list` gives `[0, 1, 2]`.
`iter.take` limits consumption; `iter.to-list` collects the results.
Some producers prepare a successor ahead of consumption, so a failure in that
next step can still occur. See [lesson 5](tutorials/05-collections/README.md).

```fwp
Iterator[T] =
    | Done
    | Yield T (() -> Iterator[T])

# `iter.later f x` is a thunk that computes `f x` when forced. (Note that
# `x | f | const` would compute `f x` immediately.)
iter.later : (a -> b ! e) -> a -> () -> b ! e

# `iter.count-from 0` is 0, 1, 2, ...
iter.count-from : a -> Iterator[a] where Add[a], One[a], Dup[a]
iter.from-list : List[a] -> Iterator[a]
iter.to-list : Iterator[a] -> List[a]

# The arms below receive their holes as one tuple via `curry3` and pick
# them apart with selectors: (f, x, rest).
iter.map : (a -> b) -> Iterator[a] -> Iterator[b] where Dup[a]

# Rejected elements are skipped in a `loop`, so long runs of them run in
# constant stack space.
iter.filter : (a -> Bool) -> Iterator[a] -> Iterator[a] where Dup[a]

# `iter.take n` is the first n elements (none when n <= 0). The element
# after the n-th is never forced.
iter.take : I64 -> Iterator[a] -> Iterator[a] where Dup[a]

# `iter.iterate f x` is x, f x, f (f x), ...
iter.iterate : (a -> a) -> a -> Iterator[a] where Dup[a]

# `iter.drop n` skips the first n elements, which are computed at once.
iter.drop : I64 -> Iterator[a] -> Iterator[a] where Dup[a]

# The elements before the first one that `f` rejects.
iter.take-while : (a -> Bool) -> Iterator[a] -> Iterator[a] where Dup[a]

# The first element that `f` rejects, and everything after it.
iter.drop-while : (a -> Bool) -> Iterator[a] -> Iterator[a] where Dup[a]

# `xs | iter.zip ys` pairs elements at the same position as `(x, y)`. It ends
# with the shorter iterator.
iter.zip : Iterator[b] -> Iterator[a] -> Iterator[(a, b)] where Dup[a], Dup[b]

# Each element with its position, counted from 0.
iter.enumerate : Iterator[a] -> Iterator[(I64, a)] where Dup[a]

# Every state of a fold, the first one included:
# `1 | iter.count-from | iter.scan add 0` is 0, 1, 3, 6, ...
iter.scan : (s -> a -> s) -> s -> Iterator[a] -> Iterator[s] where Dup[s], Dup[a]

# The values in the `Some` results of `f`.
iter.filter-map : (a -> Option[b]) -> Iterator[a] -> Iterator[b] where Dup[a], Dup[b]

# The elements of each iterator in turn. Empty ones are skipped in a loop.
iter.flatten : Iterator[Iterator[a]] -> Iterator[a] where Dup[a]

# `xs | iter.append ys` is every element of `xs`, then those of `ys`.
iter.append : Iterator[a] -> Iterator[a] -> Iterator[a] where Dup[a]

# Fold left in constant stack space without building a list. The callback
# takes state then element, and finishes before the next tail is forced.
iter.fold : (s -> a -> s ! e) -> s -> Iterator[a] -> s ! e where Dup[s], Dup[a]

# Run the callback once per element, in order, without building a list.
iter.each : (a -> () ! e) -> Iterator[a] -> () ! e where Dup[a]

# Return the first match, or None at the end. Never force the tail after
# a match. A callback failure also leaves the next tail unforced.
iter.find : (a -> Bool ! e) -> Iterator[a] -> Option[a] ! e where Dup[a]
```

## Console, environment and time

`lib/io.fwp`

Console streams, process settings and time.

- Standard input supplies data; `read-line` returns `None` at its end.
- Standard output carries results: `print "hi"` writes `hi` and a newline;
  `write` omits the newline.
- Standard error carries diagnostics; `eprint`/`ewrite` write there.
- Environment variables are named settings inherited by a process.
- `Duration` stores an elapsed interval, such as `50ms`, not a calendar date.

```fwp
write : String -> () ! {IO}
eprint : String -> () ! {IO}

# Write text on stderr without a newline (prompts, progress).
ewrite : String -> () ! {IO}

# Standard input, to its next line or its end. Reading waits for data; an input
# that cannot be read, such as a directory, is a trap.
read-line : () -> Option[String] ! {IO}
read-all : () -> String ! {IO}
read-lines : () -> List[String] ! {IO}

# Look up a name and copy its value. A name containing a zero byte (`\0`)
# is invalid and returns None, like a missing name.
env.get : String -> Option[String] ! {IO}

# All environment variables, sorted by name.
env.vars : () -> List[(String, String)] ! {IO}

# The absolute current working directory, copied into a string.
# Failure raises an IoError: an error value with kind and message fields.
# Its kind is "cwd"; no substitute path is returned.
# `attempt env.cwd ()` returns `Ok path` or `Err error`, so callers can handle
# an unavailable directory explicitly.
env.cwd : () -> String ! {IO, Error[IoError]}

# Elapsed time since process clock initialization; useful for measuring intervals.
# The clock cannot go backward. A Duration stores signed 64-bit nanoseconds
# (one billion per second). An unreadable clock or out-of-range elapsed time traps.
time.monotonic : () -> Duration ! {IO}

# Wall-clock nanoseconds since 1970-01-01 UTC, stored in a Duration record.
# Times before 1970 are negative. An unreadable or out-of-range clock traps.
# Clock corrections can change this value; use time.monotonic for elapsed time.
time.unix : () -> Duration ! {IO}

# Apply `f` to each line of standard input as it is read, in constant
# memory: `() | each-line (upper | print)`.
each-line : (String -> () ! {IO | e}) -> () -> () ! {IO | e}

# `s | fold-lines f` folds `f` over the lines of standard input as they
# are read, from the state `s`: `0 | fold-lines (curry (.0 | add 1))`
# counts them.
fold-lines : (s -> String -> s ! {IO | e}) -> s -> s ! {IO | e} where Dup[s]

# The user's home directory (`HOME`).
env.home : () -> Option[String] ! {IO}
duration.nanos : Duration -> I64
duration.millis : Duration -> I64
duration.from-millis : I64 -> Duration
```

## Files, directories and paths

`lib/fs.fwp`

Files, directories and paths. A path names a location; a directory holds entries.

- `path.*` functions manipulate strings with `/` separators without accessing files.
- File operations declare `FileIO` and can raise `Error[IoError]`, naming the path.
- `File` is an affine resource: it cannot be duplicated. Scoped helpers close it
  on exit; `FileInfo` reports size, modification time and directory status.
- OS paths cannot contain a zero byte. Operations reject one before access with
  `path contains a NUL character`; `file.exists` and `file.is-dir` return `False`.
  For example, `"notes.txt\0suffix"` cannot name or modify `"notes.txt"`.

```fwp
FileInfo = { size: I64, modified: Duration, is-dir: Bool }

# Whether a file or directory exists.
file.exists : String -> Bool ! {FileIO}
file.is-dir : String -> Bool ! {FileIO}

# Size, modification time (since the Unix epoch) and kind of a file.
# Modification times before the epoch are reported as zero. Nanoseconds use
# the existing I64 representation: wider timestamps keep their low 64 bits.
file.info : String -> FileInfo ! {FileIO, Error[IoError]}
file.remove : String -> () ! {FileIO, Error[IoError]}

# `"old.txt" | file.rename "new.txt"` moves a file.
file.rename : String -> String -> () ! {FileIO, Error[IoError]}

# `text | file.append "log.txt"` adds to the end of a file (creating it).
file.append : String -> String -> () ! {FileIO, Error[IoError]}
file.read-bytes : String -> Bytes ! {FileIO, Error[IoError]}
file.write-bytes : String -> Bytes -> () ! {FileIO, Error[IoError]}

# The names in a directory (without `.` and `..`), sorted.
dir.list : String -> List[String] ! {FileIO, Error[IoError]}
dir.create : String -> () ! {FileIO, Error[IoError]}

# Create a directory and its missing parents (`mkdir -p`).
dir.create-all : String -> () ! {FileIO, Error[IoError]}

# Remove an empty directory.
dir.remove : String -> () ! {FileIO, Error[IoError]}

# The lines of a file.
file.read-lines : String -> List[String] ! {FileIO, Error[IoError]}

# `lines | file.write-lines "out.txt"` writes each line and a newline.
file.write-lines : String -> List[String] -> () ! {FileIO, Error[IoError]}

# `"a.txt" | file.copy "b.txt"` copies a file.
file.copy : String -> String -> () ! {FileIO, Error[IoError]}

# Every file below a directory (not the directories), as paths that start
# with it, in name order.
rec dir.walk : String -> List[String] ! {FileIO, Error[IoError]}

# `dir | path.join name` is `dir/name`, or `name` when it is absolute.
path.join : String -> String -> String

# Whether a path starts at the root.
path.is-absolute : String -> Bool

# A path without its trailing slashes (except a lone `/`).
path.strip-slashes : String -> String

# The last component: `"src/main.fwp" | path.basename` is `"main.fwp"`.
path.basename : String -> String

# All but the last component: `"src/main.fwp"` gives `"src"`, `"main.fwp"`
# gives `"."` and `"/etc"` gives `"/"`.
path.dirname : String -> String

# The extension of the last component without the dot (`"txt"` for
# `"notes.txt"`), or `""`. A leading dot (`.profile`) is not one.
path.extension : String -> String

# The last component without its extension.
path.stem : String -> String

# Remove `.` components, empty components and `x/..` pairs:
# `"a/./b/../c/"` is `"a/c"`, `"/../x"` is `"/x"` and `""` is `"."`.
path.normalize : String -> String
```

## Processes

`lib/process.fwp`

A process is a running external program. Commands are lists: executable, then
arguments. `PATH` names the directories searched for that executable.

- Arguments pass directly: `*` stays literal; no shell expansion or redirection runs.
- Exit status `0` means success; output and error streams are separate strings.
- A missing executable raises `IoError` with kind `"spawn"`.
- A zero byte (`\0`) in any argument is rejected with kind `"spawn"` before starting.

Use a shell explicitly when its parsing is intended.

```fwp
# What a finished program wrote, and its exit status (128 plus the signal
# number when a POSIX signal ended it). POSIX children start with ordinary
# SIGPIPE handling, even though the parent handles its own broken pipes.
ProcessOutput = { status: I32, stdout: String, stderr: String }

# `["git", "status", "--short"] | process.run` runs a program with empty
# input and collects its output.
process.run : List[String] -> ProcessOutput ! {Process, Error[IoError]}

# `cmd | process.run-input text` gives the program `text` as its standard
# input.
process.run-input : String -> List[String] -> ProcessOutput ! {Process, Error[IoError]}

# Run a program on the program's own standard input, output and error;
# its exit status.
process.call : List[String] -> I32 ! {Process, Error[IoError]}

# The standard output of a program that must succeed; otherwise an
# `IoError` with its standard error (`kind = "status"`).
process.output : List[String] -> String ! {Process, Error[IoError]}
```

## Command-line programs and terminals

`lib/cli.fwp`

A command-line interface (CLI) accepts positional arguments and named flags.
`cli.parse` checks argument text against an options-record type and explicit
defaults; it does not automatically read environment variables.

These functions support a hand-written `main`, terminal output, colors, prompts
and progress. Redirected output may not be a terminal.
To generate flags, help and subcommands from exported functions, use the
[CLI guide](cli.md) and [lesson 16](tutorials/16-clis/README.md).

```fwp
# Parse command-line arguments as executables do: each field of the
# options record is a flag (`--name value`, `--name=value`; a `Bool` field
# is a switch, `--name` or `--no-name`; an `Option` field is optional; a
# `List` field repeatable; a field comment `# -x ...` adds the short flag
# `-x`); other arguments are positional, and `--` ends the flags. Fields
# whose flags are absent keep the value they have in the first argument:
# `args () | cli.parse defaults` is `Ok (options, positional)` or
# `Err message`.
cli.parse : o -> List[String] -> Result[(o, List[String]), String]

# The help lines of the flags of an options record, with the defaults of
# the given value.
cli.help : o -> String

# Report a usage error: `message | cli.usage-error usage` prints the
# message and the usage on stderr and exits with status 2.
cli.usage-error : String -> String -> a ! {IO}

# The result of an exported function that chooses its exit status:
# `output` is written as a result of its type would be (a list one
# element per line, `None` nothing, `Err` as an error...), then the
# program exits with `status` (modulo 256).
Outcome[T] = { output: T, status: I32 }

# `lines | outcome.of (if is-empty (const 1) (const 0))`: the status
# computed from the output.
outcome.of : (a -> I32 ! e) -> a -> Outcome[a] ! e where Dup[a]

# `outcome.exit 3 output`: the output with a fixed status.
outcome.exit : I32 -> a -> Outcome[a]

# Status 1 when the output satisfies the predicate (`grep` finding
# nothing): `outcome.fail-if is-empty`.
outcome.fail-if : (a -> Bool ! e) -> a -> Outcome[a] ! e where Dup[a]

# Whether a standard stream (0 stdin, 1 stdout, 2 stderr) is a terminal.
term.is-tty : I32 -> Bool ! {IO}

# The width of the terminal in columns: `COLUMNS` when it is set to a
# number, else the width of the terminal of stdout, stderr or stdin, else
# 80.
term.width : () -> I64 ! {IO}

# Read a line from standard input without showing it, when it is a
# terminal (a newline is written on stderr after it); `None` at the end
# of the input. WebAssembly targets cannot turn the echo off.
term.read-secret : () -> Option[String] ! {IO}

# Whether to colour standard output: it is a terminal and `NO_COLOR` is
# not set (see no-color.org).
term.color : () -> Bool ! {IO}

# `"error" | term.paint ansi.red` is red when `term.color` holds, and
# plain text otherwise.
term.paint : (String -> String ! {IO | e}) -> String -> String ! {IO | e}

# Text in an ANSI style: `ansi.style "1;31"` is bold red.
ansi.style : String -> String -> String
ansi.bold : String -> String
ansi.dim : String -> String
ansi.underline : String -> String
ansi.red : String -> String
ansi.green : String -> String
ansi.yellow : String -> String
ansi.blue : String -> String
ansi.magenta : String -> String
ansi.cyan : String -> String

# `"Name: " | prompt.line` asks on stderr and reads a line from standard
# input; `None` at the end of the input.
prompt.line : String -> Option[String] ! {IO}

# `"Delete it?" | prompt.confirm` asks `Delete it? [y/N] ` and is `True`
# for an answer that starts with `y` or `Y` (not at the end of the input).
prompt.confirm : String -> Bool ! {IO}

# `"Password: " | prompt.password` asks on stderr and reads a line
# without showing it (see `term.read-secret`).
prompt.password : String -> Option[String] ! {IO}

# `"12 of 40 files" | progress.show` writes a status line on stderr that
# the next one replaces, when stderr is a terminal; nothing otherwise, so
# that logs and pipes stay clean. The line is cut to the terminal's width.
progress.show : String -> () ! {IO}

# Clear the status line of `progress.show` (when stderr is a terminal).
progress.clear : () -> () ! {IO}

# The text `progress.show` writes for a terminal `width` columns wide:
# a carriage return, the line cut to `width - 1` characters and an
# erase-to-end-of-line.
progress.line : I64 -> String -> String

# `(done, total) | progress.bar 20` is `[#####               ]  25%`.
progress.bar : I64 -> (I64, I64) -> String

# Rows of cells as lines of aligned columns, two spaces apart. Widths
# count characters.
table.lines : List[List[String]] -> List[String]

# `table.lines` as one string, each line ending in a newline.
table.format : List[List[String]] -> String

# The width of each column: its longest cell, in characters.
table.widths : List[List[String]] -> List[I64]
```

## CSV

`lib/csv.fwp`

CSV is a sequence of rows containing text fields, usually separated by commas.
A header names columns. A tab separator gives TSV.

- RFC 4180 quoting permits separators/newlines inside double-quoted fields;
  `""` inside a quoted field means one quote.
- Separators are explicitly selectable one-byte values; lines end in `\n` or `\r\n`.
- Reading is lenient: text after a closing quote stays in the field, an unclosed
  quote extends to the end, and empty lines are skipped.
- Plain parsing returns strings. Typed reading converts fields to record types
  and reports conversion failures.

```fwp
# `"a,b\n1,2\n" | csv.parse` is `[["a", "b"], ["1", "2"]]`.
csv.parse : String -> List[List[String]]

# `text | csv.parse-with ";"` reads fields separated by the first byte of
# the separator (`"\t"` for tab-separated values).
csv.parse-with : String -> String -> List[List[String]]

# Records of a record type from rows whose first row is the header: each
# field comes from the column of its name (a header `First Name` or
# `first_name` is the field `first-name`), parsed as a command-line
# argument (strings as they are, numbers, `true`, constructor names of
# enumerations in any case). An `Option` field is `None` when its cell is
# empty or its column missing. A missing column or a cell that does not
# parse is an `Err` with the row number (the header is row 1).
csv.decode : List[List[String]] -> Result[List[t], String] where Decode[t]

# `file.read "people.csv" | csv.parse-records` with a type annotation:
# `csv.parse` then `csv.decode`.
csv.parse-records : String -> Result[List[t], String] where Decode[t]

# Rows as CSV text: every line ends with `\n`, and a field is quoted when
# it contains a comma, a quote or a line break.
csv.encode : List[List[String]] -> String

# `rows | csv.encode-with "\t"`.
csv.encode-with : String -> List[List[String]] -> String

# One field, quoted when it needs to be: `"a,b" | csv.field ","` is
# `"\"a,b\""`.
csv.field : String -> String -> String

# One record without its newline: `["a", "b c"] | csv.format-row ";"`.
csv.format-row : String -> List[String] -> String
```

## Tasks and channels

`lib/task.fwp`

A task is a scheduled computation, not necessarily a parallel OS thread.
Tasks form a tree: a parent finishes after its children; cancellation reaches
its subtree. A channel is a bounded queue of values.

- Sending to a full channel waits; closing preserves messages, then receive gives `None`.
- Await waits for completion; a deadline requests cancellation after a time limit.
- Cancellation unwinds at cooperation points such as waits and generated-code
  scheduling checks. `attempt` does not catch it.
- Native tasks use lightweight stacks on an event loop. Interpreter tasks use
  host threads with one executing language code at a time.
- WebAssembly suspension needs the supported JSPI or Asyncify host/build path.

[Lesson 6](tutorials/06-tasks-and-channels/README.md) follows a producer and consumer.

```fwp
Task[a] = builtin
Channel[a] = builtin

# A non-owning reference to a channel. It keeps only expiration metadata alive.
WeakChannel[a] = builtin

# start a task; it may perform IO but must handle its own errors
task.spawn : (() -> a ! {Async, IO, Network, FileIO}) -> Task[a] ! {Async}

# wait for a task and its children; `None` if it produced no result
# cancelling a task does not erase a result it already produced
task.await : Task[a] -> Option[a] ! {Async}

# request cancellation of a task and its children; await to confirm completion
task.cancel : Task[a] -> () ! {Async}

# run a task with a deadline and wait for it
task.within : Duration -> (() -> a ! {Async, IO, Network, FileIO}) -> Option[a] ! {Async}
task.sleep : Duration -> () ! {Async}
task.yield : () -> () ! {Async}

# set (or tighten) the current task's deadline, passing a value through
task.deadline : Duration -> a -> a ! {Async}
task.cancelled : () -> Bool ! {Async}

# run a function and wait for every task it started; when it fails, those
# tasks are cancelled
task.scope : (() -> a ! {Async | e}) -> a ! {Async | e}

# bounded FIFO channels: `send` waits while the channel is full, which
# propagates backpressure; `recv` gives `None` once closed and drained
channel.make : I64 -> Channel[a] ! {Async}
channel.send : Channel[a] -> a -> Bool ! {Async}
channel.recv : Channel[a] -> Option[a] ! {Async}
channel.recv-for : Duration -> Channel[a] -> Option[a] ! {Async}
channel.close : Channel[a] -> () ! {Async}

# Observe a channel without keeping its queue or captured values alive.
# Closing a channel does not expire this reference; releasing its last owner does.
channel.downgrade : Channel[a] -> WeakChannel[a] ! {Async}

# Acquire an independent owner if the channel is still alive, otherwise None.
# The acquired channel obeys the same owning-cycle checks as any other channel.
channel.upgrade : WeakChannel[a] -> Option[Channel[a]] ! {Async}

# every value received from a channel until it is closed and drained
channel.drain : Channel[a] -> List[a] ! {Async}

# run tasks for every element and collect their results in order
task.map : (a -> b ! {Async, IO, Network, FileIO}) -> List[a] -> List[Option[b]] ! {Async}
spawn-with : (a -> b ! {Async, IO, Network, FileIO}) -> a -> Task[b] ! {Async}
```

## Networking

`lib/net.fwp`

TCP provides an ordered byte stream; UDP sends independent datagrams;
DNS resolves names to addresses. A listener accepts connections.

- Addresses use `host:port`: `127.0.0.1:8080` selects this computer and port 8080.
- Socket waiting suspends only the calling task, letting other ready tasks run.
- A NUL byte in an address raises `IoError`; it never silently shortens the address.

Connections read/write bytes. See [networking](concurrency.md).

```fwp
Listener = builtin
Conn = builtin
UdpSocket = builtin

# Listen for connections. Copies share the same listener. Explicit tcp.stop
# affects every copy; releasing the last owner also closes it. A function or
# task that captures a listener keeps it alive for its original scope.
tcp.listen : String -> Listener ! {Network, Error[IoError]}
tcp.local-addr : Listener -> String ! {Network}
tcp.accept : Listener -> Conn ! {Async, Network, Error[IoError]}
tcp.accept-for : Duration -> Listener -> Option[Conn] ! {Async, Network, Error[IoError]}

# stop listening
tcp.stop : Listener -> () ! {Network}

# Connect to a remote listener. Connection copies share one byte stream;
# tcp.close closes it through every copy, and the last owner also closes it.
tcp.connect : String -> Conn ! {Async, Network, Error[IoError]}

# read up to n bytes; empty at end of stream
tcp.read : I64 -> Conn -> Bytes ! {Async, Network, Error[IoError]}
tcp.read-for : Duration -> I64 -> Conn -> Option[Bytes] ! {Async, Network, Error[IoError]}
tcp.write : Bytes -> Conn -> () ! {Async, Network, Error[IoError]}

# write, failing with a "timeout" error if that takes longer than the
# duration (part of the data may have been sent)
tcp.write-for : Duration -> Bytes -> Conn -> () ! {Async, Network, Error[IoError]}
tcp.close : Conn -> () ! {Network}
tcp.peer-addr : Conn -> String ! {Network}

# Bind a UDP socket to a host and port. Port 0 asks the operating system to
# choose an unused port; udp.local-addr returns the resulting address.
# Copies refer to the same socket. A closure or task can keep a socket alive.
# Releasing its final owner closes it; udp.close closes it through every copy.
udp.bind : String -> UdpSocket ! {Network, Error[IoError]}
udp.local-addr : UdpSocket -> String ! {Network}
udp.send-to : String -> Bytes -> UdpSocket -> () ! {Async, Network, Error[IoError]}

# Receive one datagram, up to the requested byte count, and its sender address.
# The returned bytes and address belong to the caller; the socket stays usable.
udp.recv-from : I64 -> UdpSocket -> (Bytes, String) ! {Async, Network, Error[IoError]}

# Close the shared socket. Repeating close is safe; pending operations wake
# and report that the socket is closed.
udp.close : UdpSocket -> () ! {Network}

# Resolve a hostname or numeric IP address to distinct address strings, in the
# order supplied by the operating system. There is no fixed result-count limit.
# Embedded NUL bytes fail with IoError; they never shorten the hostname.
# For example, "127.0.0.1" | dns.resolve returns ["127.0.0.1"].
# This call waits for the system resolver; the returned list owns its strings.
dns.resolve : String -> List[String] ! {Network, Error[IoError]}

# SIGINT/SIGTERM arrived (or `signal.request-shutdown` was called); the
# first call installs the signal handlers
signal.shutdown-requested : () -> Bool ! {Async}
signal.request-shutdown : () -> () ! {Async}
```

## TLS

`lib/tls.fwp`

Transport Layer Security (TLS) encrypts connections and verifies identities
using system OpenSSL 3. A certificate names an identity/public key; its owner
keeps the private key. Clients check the requested hostname and trusted
certificate authorities (CAs). The handshake establishes protection; ALPN
selects an application protocol.

- A TLS connection is a `Conn`; TCP read/write/close operations work unchanged.
- `tls.connect` handshakes on open; `tls.accept` on the first read/write.
  Waiting affects that task, not other ready tasks.
- Failures are `IoError` with kind `"tls"`, for example a hostname mismatch.

[Lesson 18](tutorials/18-tls/README.md) creates test certificates;
[the TLS guide](tls.md) gives configuration details.

```fwp
# How a client connects. The server's certificate is verified unless
# `insecure`: against the system's CA certificates (`SSL_CERT_FILE` and
# `SSL_CERT_DIR` override them) or those in `ca-file` (PEM), and it must be
# for `server-name`, by default the host of the address (sent with SNI
# unless it is an IP address). `alpn`: the protocols to offer
# (`tls.alpn` tells the one chosen). `cert-file` and `key-file`: a client
# certificate chain and its private key (PEM), for servers that require
# one (mutual TLS); the key may be in the certificate's file.
TlsOptions = {
    ca-file: Option[String],
    insecure: Bool,
    server-name: Option[String],
    alpn: List[String],
    cert-file: Option[String],
    key-file: Option[String],
}

# A server's certificate chain and private key (PEM files), the protocols
# it accepts (ALPN), in its order of preference, and the CA certificates
# (PEM) of the client certificates it requires (mutual TLS; `None`: it
# does not ask clients for certificates).
TlsServer = {
    cert-file: String,
    key-file: String,
    alpn: List[String],
    client-ca: Option[String],
}

# finish the handshake now (for an accepted connection: its handshake
# otherwise happens on its first read or write); nothing for a plain
# connection
tls.handshake : Conn -> () ! {Async, Network, Error[IoError]}

# the protocol chosen with ALPN ("" for none)
tls.alpn : Conn -> String ! {Network}

# a TLS connection (not a plain TCP one)
tls.secure : Conn -> Bool ! {Network}

# the subject of the certificate the peer presented
# (`CN=alice,O=Example`, as RFC 2253 writes names), after the handshake:
# the client's for a server that requires client certificates, the
# server's for a client; `None` for a plain connection
tls.peer-subject : Conn -> Option[String] ! {Network}

# OpenSSL can be used (the interpreter loads it when a program first uses
# TLS; native programs that use TLS are linked with it)
tls.available : () -> Bool ! {Network}

# The same functions as `tcp.*`.
tls.accept : Listener -> Conn ! {Async, Network, Error[IoError]} = "tcp.accept"
tls.accept-for : Duration -> Listener -> Option[Conn] ! {Async, Network, Error[IoError]} = "tcp.accept-for"
tls.local-addr : Listener -> String ! {Network} = "tcp.local-addr"
tls.stop : Listener -> () ! {Network} = "tcp.stop"
tls.read : I64 -> Conn -> Bytes ! {Async, Network, Error[IoError]} = "tcp.read"
tls.read-for : Duration -> I64 -> Conn -> Option[Bytes] ! {Async, Network, Error[IoError]} = "tcp.read-for"
tls.write : Bytes -> Conn -> () ! {Async, Network, Error[IoError]} = "tcp.write"
tls.write-for : Duration -> Bytes -> Conn -> () ! {Async, Network, Error[IoError]} = "tcp.write-for"
tls.close : Conn -> () ! {Network} = "tcp.close"
tls.peer-addr : Conn -> String ! {Network} = "tcp.peer-addr"

# verify with the system's CA certificates; no protocols
tls.options : TlsOptions

# trust the CA certificates of a PEM file
tls.with-ca : String -> TlsOptions -> TlsOptions

# present a client certificate chain and its private key (PEM files):
# `tls.options | tls.with-cert "client.pem" "client.key"`
tls.with-cert : String -> String -> TlsOptions -> TlsOptions

# a server with a certificate chain and key (PEM files), without protocols
tls.server : String -> String -> TlsServer

# require client certificates signed by the CA certificates of a PEM file
# (mutual TLS): a client without one fails its handshake
tls.with-client-ca : String -> TlsServer -> TlsServer

# connect to "host:port" and finish the handshake
tls.connect : String -> Conn ! {Async, Network, Error[IoError]}
tls.connect-with : TlsOptions -> String -> Conn ! {Async, Network, Error[IoError]}

# listen on "host:port"; connections accepted from it are TLS connections
tls.listen : TlsServer -> String -> Listener ! {Network, Error[IoError]}
```

## HTTP

`lib/http.fwp`

HTTP exchanges requests (method, path, headers, body) and responses
(status, headers, body). A route chooses a handler; middleware adds behavior.
A handler is a `Request -> Response` function, for example:

```fwp
handler = timeout 2s | auth.bearer token | service | json.response
```

- Connections run in separate tasks with connection/request-size/count limits
  and idle, header, body, write and request timeouts.
- SIGINT/SIGTERM stops acceptance, permits a grace period, then cancels remaining work.
- TLS configuration enables HTTPS; TLS connections use the same `Conn` interface.
- HTTP/2 uses TLS protocol selection (`h2`) or cleartext preface/upgrade (`h2c`).
  Each stream runs in a task with the same handlers, limits and timeouts.
- The client pools one HTTP/2 connection per origin after TLS negotiation.
- Responses can be compressed via config or middleware; encoded request bodies
  and client responses are decompressed.

[Lesson 8](tutorials/08-http-server/README.md) builds a complete server.

```fwp
Request = {
    method: String,
    path: String,
    query: String,
    version: String,
    headers: List[(String, String)],
    body: Bytes,
    params: List[(String, String)],
    remote: String,
}

# a response body: complete, or streamed with chunked transfer encoding. A
# streaming body is produced by a function that the server runs in its own
# task, sending chunks into a bounded channel (which gives backpressure);
# `channel.send` returns False once the client has gone away.
#
# `Body.Upgrade f` (with status 101) switches the connection to another
# protocol: after the response head, the server runs `f` with the
# connection and the bytes it already read past the request, then closes
# the connection (WebSocket is built on it: lib/websocket.fwp).
Body =
    | Body.Full Bytes
    | Body.Stream (Channel[Bytes] -> () ! {Async, IO, Network, FileIO})
    | Body.Upgrade (Conn -> Bytes -> () ! {Async, IO, Network, FileIO})
Response = { status: I64, headers: List[(String, String)], body: Body }
HttpError = { status: I64, message: String }

ServerConfig = {
    addr: String,
    max-connections: I64,
    max-header-bytes: I64,
    max-body-bytes: I64,
    max-requests-per-connection: I64,
    idle-timeout: Duration,
    header-timeout: Duration,
    body-timeout: Duration,
    write-timeout: Duration,
    request-timeout: Duration,
    shutdown-grace: Duration,
    tls: Option[TlsServer],
    # serve HTTP/2 too (h2 with ALPN over TLS, h2c with prior knowledge
    # or `Upgrade: h2c`)
    http2: Bool,
    # compress responses of at least this many bytes with gzip (or
    # deflate) for clients that accept it (`Accept-Encoding`), and
    # streamed responses with gzip as they go
    compress: Option[I64],
    # the response to an error the server answers itself (a malformed
    # request, a body too large, a request timeout): its status and
    # message; `http.text` by default (REST servers answer JSON)
    error-response: I64 -> String -> Response,
}
http.config : String -> ServerConfig

# a response with a status, a content type and a body
http.respond : I64 -> String -> Bytes -> Response
http.text : I64 -> String -> Response
http.json : I64 -> Json -> Response
json.response : Json -> Response
http.stream : I64 -> String -> (Channel[Bytes] -> () ! {Async, IO, Network, FileIO}) -> Response

# add a header
http.with-header : String -> String -> Response -> Response

# abort the handler with an error response
http.fail : I64 -> String -> a ! {Error[HttpError]}
http.reason : I64 -> String

# a request header (names are case-insensitive)
http.header : String -> Request -> Option[String]
http.query-param : String -> Request -> Option[String]

# a path parameter bound by the router (`/users/:id`)
http.param : String -> Request -> Option[String]

# the subject of the client's certificate (`CN=alice,O=Example`), when the
# server requires client certificates (mutual TLS: `client-ca` in its
# `TlsServer`), which it has then verified
http.peer-subject : Request -> Option[String]
http.body-text : Request -> String
http.form : Request -> List[(String, String)]

# the cookies of a request (`Cookie: a=1; b=2`), as name and value pairs
# (a value in double quotes without them)
http.cookies : Request -> List[(String, String)]

# a cookie of a request
http.cookie : String -> Request -> Option[String]

# the body as JSON; 400 if it is not
http.json-body : Request -> Json ! {Error[HttpError]}

# give the rest of the request this long (the handler is cancelled and the
# client gets 503 when it passes)
timeout : Duration -> a -> a ! {Async}

# require `Authorization: Bearer <token>`
auth.bearer : String -> Request -> Request ! {Error[HttpError]}

# count requests by method in the `http_requests_total` metric
http.count : Request -> Request ! {IO}

Route = {
    method: String,
    pattern: List[String],
    handler: Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]},
}

# `http.route "GET" "/users/:id" handler`; method "*" matches any method
http.route : String -> String -> (Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}) -> Route

# dispatch to the first matching route; 404 or 405 otherwise
http.router : List[Route] -> Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}

# Listen on `addr` and serve until a shutdown signal; HTTPS with `tls`
# (`http.config addr | with { tls = Some (tls.server "cert.pem" "key.pem") }`).
http.serve : ServerConfig -> (Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}) -> () ! {Async, IO, Network, Error[IoError]}

# listen on a config's address, with TLS if it has `tls`
http.listen : ServerConfig -> Listener ! {Network, Error[IoError]}

# Serve on a listener (for example one bound to port 0; a listener from
# `tls.listen` serves HTTPS).
http.serve-on : Listener -> (ServerConfig, Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}) -> () ! {Async, IO, Network}

# gzip (RFC 1952) and the zlib format of HTTP's `deflate` content coding
# (RFC 1950), written from scratch; `-max` decompression gives up past
# that many bytes (a guard against decompression bombs)
gzip.compress : Bytes -> Bytes = "zlib.gzip"
gzip.decompress-max : I64 -> Bytes -> Result[Bytes, String] = "zlib.gunzip"
deflate.compress : Bytes -> Bytes = "zlib.deflate"

# the zlib format, or raw DEFLATE (which some servers send)
deflate.decompress-max : I64 -> Bytes -> Result[Bytes, String] = "zlib.inflate"

# decompress up to 64 MiB
gzip.decompress : Bytes -> Result[Bytes, String]
deflate.decompress : Bytes -> Result[Bytes, String]

# compress a handler's responses whose bodies have at least `min` bytes,
# with gzip or deflate, for clients that accept it (`Accept-Encoding`);
# streamed bodies, responses with a content encoding of their own and
# already compressed types (images, video, audio, archives) are left as
# they are
http.compress : I64 -> (Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}) -> Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}

ClientRequest = {
    method: String,
    url: String,
    headers: List[(String, String)],
    body: Bytes,
}
ClientResponse = { status: I64, headers: List[(String, String)], body: Bytes }
http.get : String -> ClientResponse ! {Async, Network, Error[IoError]}
http.post : String -> Bytes -> ClientResponse ! {Async, Network, Error[IoError]}

# How the client speaks HTTP: `Auto` uses HTTP/2 when a TLS server
# chooses it with ALPN (and HTTP/1.1 otherwise), `Http1` always HTTP/1.1,
# and `Http2` always HTTP/2 (on cleartext connections with prior
# knowledge: h2c).
HttpVersion =
    | HttpVersion.Auto
    | HttpVersion.Http1
    | HttpVersion.Http2

# The client's options: TLS for `https://` URLs, the HTTP version, and
# compression (the client sends `accept-encoding: gzip, deflate`, unless
# the request has an `accept-encoding` of its own, and decompresses
# responses with a `content-encoding` of gzip or deflate).
ClientOptions = { tls: TlsOptions, version: HttpVersion, compression: Bool }

# verify certificates with the system's CA certificates, HTTP/2 when the
# server chooses it, compression
http.client : ClientOptions

# send a request and read the whole response. `https://` URLs are fetched
# over TLS, verifying the server's certificate with the system's CA
# certificates; HTTP/2 connections (which TLS servers may choose) are kept
# and reused for later requests to the same origin, HTTP/1.1 ones are not
http.send : ClientRequest -> ClientResponse ! {Async, Network, Error[IoError]}

# send a request, with these TLS options for `https://` URLs (for example
# `tls.options | tls.with-ca "ca.pem"`)
http.send-with : TlsOptions -> ClientRequest -> ClientResponse ! {Async, Network, Error[IoError]}

# send a request with these options
# (`http.client | with { version = HttpVersion.Http2 }`)
http.send-using : ClientOptions -> ClientRequest -> ClientResponse ! {Async, Network, Error[IoError]}
```

## WebSocket

`lib/websocket.fwp`

A WebSocket upgrades HTTP/1.1 to a two-way message connection (RFC 6455).
`http.websocket` accepts it; `ws.connect` opens `ws://` or encrypted `wss://` URLs.

- The session is a pair of channels: `incoming` receives messages, `outgoing` sends.
- Incoming ends with `WsMessage.Close` (peer code/reason or failure), then closes.
- Closing outgoing, or sending Close, starts a handshake bounded by `close-timeout`.
- Frames carry message pieces/control signals. Pings get pongs, fragments are
  reassembled and client frames are masked.
- Oversized messages close with 1009; invalid frames with 1002; invalid UTF-8 with 1007.
- Configured compression uses negotiated permessage-deflate (RFC 7692), with
  independent messages and no context takeover in either direction.

[Lesson 19](tutorials/19-websockets-and-http2/README.md) demonstrates an exchange.

```fwp
WsMessage =
    | WsMessage.Text String
    | WsMessage.Binary Bytes
    | WsMessage.Ping Bytes
    | WsMessage.Pong Bytes
    | WsMessage.Close I64 String

# `done` finishes when the session is over and its connection closed;
# `protocol` is the subprotocol the two sides agreed on, if any
WebSocket = {
    incoming: Channel[WsMessage],
    outgoing: Channel[WsMessage],
    done: Task[()],
    protocol: Option[String],
}

# the largest message, the time the peer has to answer a close, the
# capacity of each channel, the subprotocols (`Sec-WebSocket-Protocol`):
# a server's, in its order of preference, or those a client offers, and
# whether to compress messages of at least so many bytes (offered by a
# client, accepted by a server)
WsConfig = {
    max-message-bytes: I64,
    close-timeout: Duration,
    queue: I64,
    protocols: List[String],
    compress: Option[I64],
}
ws.config : WsConfig

# send a message; `False` once the session is closing
ws.send : WsMessage -> WebSocket -> Bool ! {Async}
ws.send-text : String -> WebSocket -> Bool ! {Async}

# the next message; `None` once the session is over
ws.recv : WebSocket -> Option[WsMessage] ! {Async}

# close the session (code 1000)
ws.close : WebSocket -> () ! {Async}

# close the session with a code and a reason
ws.close-with : I64 -> String -> WebSocket -> () ! {Async}

# wait until the session is over
ws.wait : WebSocket -> () ! {Async}

# a handler that upgrades a request to a WebSocket session and runs `f`
# with it (in the connection's task); when `f` returns, the session is
# closed. Requests that are not upgrades get 400 (426 for another
# WebSocket version).
http.websocket : (WebSocket -> () ! {Async, IO, Network, FileIO}) -> Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}
http.websocket-with : WsConfig -> (WebSocket -> () ! {Async, IO, Network, FileIO}) -> Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}

# connect to a `ws://` or `wss://` URL
ws.connect : String -> WebSocket ! {Async, Network, Error[IoError]}

# connect with a config, and TLS options for `wss://` URLs
ws.connect-with : WsConfig -> TlsOptions -> String -> WebSocket ! {Async, Network, Error[IoError]}
```

## JSON

`lib/json.fwp`

JSON represents objects, arrays, strings, numbers, Booleans and null as text.
`Json` is the untyped tree; a typed codec reads/writes a specific fwp type.

- Encoding produces text/data; decoding validates it and returns a value or error.
- `Json.Null` is an explicit constructor, not a hidden absent language value.
- [REST encodings](rest.md) define records, variants and special-number rules.

```fwp
# Json.Num stores the original numeric text, not a rounded floating value.
# For example, Json.Num "9007199254740993" keeps that exact integer.
# Use json.encode-value to convert a typed number into JSON, and json.decode
# to read it back at a chosen numeric type. Json equality compares stored text,
# so numeric comparison requires decoding: "1" and "1.0" have different spellings.
Json =
    | Json.Null
    | Json.Bool Bool
    | Json.Num String
    | Json.Str String
    | Json.Arr List[Json]
    | Json.Obj List[(String, Json)]

# parse JSON text; errors name the byte offset
json.parse : String -> Result[Json, String]

# Compact JSON text; number spelling is preserved. A manually constructed
# Json.Num must contain one valid JSON number; encoding invalid text traps.
json.encode : Json -> String

# The JSON text of any value whose type can be encoded: records are
# objects, lists arrays, `Option` fields are left out when `None`, enums
# are strings and other variants `{"type": "Circle", "value": ...}`.
# Integers are written exactly; `I128` and `U128` as strings, `Bytes` in
# base64 and `Duration` as `"1500ms"`. See docs/rest.md for the mapping.
json.write : a -> String where Encode[a]

# A value of the expected type from JSON text. Errors give the JSON path
# of the offending value: `$.items[2].price: expected a number, got "x"`.
# Integers, floats and `Bool` may also be strings (`"42"`).
json.read : String -> Result[a, String] where Decode[a]

# `json.write` as a `Json` value, preserving every digit of its numbers.
# The parser's nesting limit still applies; exceeding it traps instead of
# silently replacing the value with Json.Null.
json.encode-value : a -> Json where Encode[a]

# a typed value from a `Json` value (see `json.read`)
json.decode : Json -> Result[a, String] where Decode[a]

# the value of the first pair with the given key
json.lookup : String -> List[(String, a)] -> Option[a]

# field of an object
json.get : String -> Json -> Option[Json]

# element of an array
json.at : I64 -> Json -> Option[Json]
json.as-string : Json -> Option[String]

# Convert numeric text explicitly to F64, with F64 rounding/range limits.
json.as-number : Json -> Option[F64]
json.as-bool : Json -> Option[Bool]
json.as-array : Json -> Option[List[Json]]
json.as-object : Json -> Option[List[(String, Json)]]
json.int : I64 -> Json
json.object : List[(String, Json)] -> Json
json.strings : List[String] -> Json
```

## REST endpoints and clients

`lib/rest.fwp`

A REST endpoint maps an HTTP method/path to a function. `--rest` builds or
serves exported functions exposed as `rest`; generated servers use these helpers.

- Path, query, header and body values supply arguments, decoded with `json.read`.
- Invalid input produces 400 with its location, such as
  `query.limit: expected an integer, got "x"`.
- `json.write` encodes results. `None` gives 404; `Err` or raised `Error`
  produces `{"error": ...}` with the route's status.
- Schemas describe valid JSON; OpenAPI collects schemas and endpoint descriptions.

A hand-written server can assemble `rest.main openapi-text [rest.endpoint route function, ...]`.
Most applications use exposure comments; see [lesson 17](tutorials/17-rest-and-openapi/README.md).

```fwp
# Where an argument of an endpoint comes from: a path parameter, a query
# parameter (required or not), every value of a repeated query parameter,
# the fields of an options record from the query (with the kind of each:
# 0 a value, 1 optional, 2 repeated, 3 a switch), the body (`True` if it
# may be absent), nothing (a `()` parameter), a request header (required
# or not), every line of a repeated header, a cookie (required or not),
# the whole `Request`, the principal that authentication found
# (`rest.secured`), the fields of an options record from the query,
# headers and cookies, or a body of the media types it accepts ("json",
# "form", "multipart"), with `True` if it may be absent and the fields of
# its record as a form.
RestSource =
    | RestSource.Path String
    | RestSource.Query String Bool
    | RestSource.Queries String
    | RestSource.Fields List[(String, I64)]
    | RestSource.Body Bool
    | RestSource.Unit
    | RestSource.Header String Bool
    | RestSource.Headers String
    | RestSource.Cookie String Bool
    | RestSource.Request
    | RestSource.Principal
    | RestSource.Options List[RestField]
    | RestSource.Content Bool List[String] List[RestFormField]

# A field of an options record: its JSON name, its kind (0 a value, 1
# optional, 2 repeated, 3 a switch) and where it is read.
RestField = { name: String, kind: I64, place: RestPlace }

# A field of a body read from a form (`application/x-www-form-urlencoded`
# or `multipart/form-data`): its JSON name, its kind (0 a value, 1
# optional, 2 repeated, 3 a switch) and what its parts are (0 text, 1
# `Bytes`, 2 an `Upload`).
RestFormField = { name: String, kind: I64, part: I64 }

# A file sent in a form (`multipart/form-data`): its file name, its media
# type and its content. A field of this type in the body of an endpoint
# that accepts forms (`# accepts: multipart`) takes a file part; in JSON
# it is an object whose `bytes` are base64.
Upload = { filename: String, content-type: String, bytes: Bytes }

# A part of a `multipart/form-data` body: the name of its field, its file
# name (for a file), its media type (`text/plain` by default) and its
# content.
RestPart = {
    name: String,
    filename: Option[String],
    content-type: String,
    bytes: Bytes,
}

# Where a field of an options record is read: the query parameter of its
# name, a request header, or a cookie.
RestPlace =
    | RestPlace.Query
    | RestPlace.Header String
    | RestPlace.Cookie String

# A security scheme: `Authorization: Bearer <token>`, an API key in a
# place ("header", "query" or "cookie") under a name, or the subject of
# the client's certificate (mutual TLS, `http.peer-subject`).
RestAuth =
    | RestAuth.Bearer
    | RestAuth.ApiKey String String
    | RestAuth.ClientCert

# Cross-origin requests (CORS): the origins allowed (`*` for any; none
# allows no cross-origin request), the methods and request headers they
# may use, the response headers they may read, and how long (in seconds)
# browsers may keep the answer to a preflight request.
RestCors = {
    origins: List[String],
    methods: List[String],
    headers: List[String],
    expose: List[String],
    max-age: I64,
}

# A REST server: the OpenAPI document (served at `/openapi.json`), an HTML
# page that presents it (served at `/docs` unless empty), the routes, and
# what cross-origin requests it allows.
RestApi = { openapi: String, docs: String, routes: List[Route], cors: RestCors }

# A response of the endpoint's choosing: its status, headers to add, and
# the body (no body for `()`). An endpoint whose function returns a
# `RestReply[T]` sets them per call (`rest.reply 201 item | rest.with-header
# "location" "/items/7"`); its `# status:` line lists the statuses it may
# answer with.
RestReply[T] = { status: I64, headers: List[(String, String)], body: T }

# An endpoint: its method and path (`/items/{id}`), the sources of the
# function's arguments in order, the status of a success, and the status
# of an error: by variant name, else the error's own `status` field, else
# `error-status`.
RestRoute = {
    method: String,
    path: String,
    sources: List[RestSource],
    status: I64,
    error-status: I64,
    errors: List[(String, I64)],
}

# A route of `http.router` that calls a function with the arguments of a
# request and responds with its result as JSON.
rest.endpoint : RestRoute -> (a -> b ! {Async, IO, Network, FileIO, Error[e]}) -> Route where Decode[a], Encode[b], Encode[e]

# `rest.endpoint` for a function returning `Option`: `None` is a 404.
rest.endpoint-option : RestRoute -> (a -> Option[b] ! {Async, IO, Network, FileIO, Error[e]}) -> Route where Decode[a], Encode[b], Encode[e]

# `rest.endpoint` for a function returning `Result`: `Err` is an error
# response, like a raised `Error`.
rest.endpoint-result : RestRoute -> (a -> Result[b, x] ! {Async, IO, Network, FileIO, Error[e]}) -> Route where Decode[a], Encode[b], Encode[x], Encode[e]

# `rest.endpoint` for a function returning `RestReply`: its status and
# headers, and its body as JSON.
rest.endpoint-reply : RestRoute -> (a -> RestReply[b] ! {Async, IO, Network, FileIO, Error[e]}) -> Route where Decode[a], Encode[b], Encode[e]

# `rest.endpoint-reply` for a `RestReply[()]`: no body.
rest.endpoint-reply-empty : RestRoute -> (a -> RestReply[()] ! {Async, IO, Network, FileIO, Error[e]}) -> Route where Decode[a], Encode[e]

# The media type of a request's body, in lower case and without its
# parameters (`multipart/form-data`); "" without a `Content-Type`.
rest.media-type : Request -> String

# The parts of a `multipart/form-data` body with a boundary
# (`rest.header-param "boundary"` of its `Content-Type`); `None` when
# there is no part.
rest.multipart-parts : String -> Bytes -> Option[List[RestPart]]

# A parameter of a header value: `rest.header-param "boundary"
# "multipart/form-data; boundary=\"x\""` is `Some "x"`.
rest.header-param : String -> String -> Option[String]

# The file of a part.
rest.upload-of : RestPart -> Upload

# 200 (or the route's status) with the JSON of a value; 204 has no body
rest.success : RestRoute -> b -> Response where Encode[b]

# headers added to a response
rest.add-headers : List[(String, String)] -> Response -> Response

# `rest.reply 201 item`: a reply with a status, the value as its body and
# no headers
rest.reply : I64 -> b -> RestReply[b]

# add a header to a reply: `rest.with-header "location" "/items/7"`
rest.with-header : String -> String -> RestReply[b] -> RestReply[b]

# a response with a status and a JSON text
rest.json-text : I64 -> String -> Response

# An error value as a response: `{"error": <the error as JSON>}`.
rest.failure : RestRoute -> e -> Response where Encode[e]

# `rest.endpoint` for an endpoint that writes its result in several media
# types (`# produces:`): each format is a media type and how a value is
# written in it (`("text/plain; charset=utf-8", show)`); the one the
# request's `Accept` header prefers is used (the first one without it),
# and a request that accepts none of them gets a 406. Errors stay JSON.
rest.endpoint-as : List[(String, b -> String)] -> RestRoute -> (a -> b ! {Async, IO, Network, FileIO, Error[e]}) -> Route where Decode[a], Encode[e]

# `rest.endpoint-as` for a function returning `Option`: `None` is a 404.
rest.endpoint-option-as : List[(String, b -> String)] -> RestRoute -> (a -> Option[b] ! {Async, IO, Network, FileIO, Error[e]}) -> Route where Decode[a], Encode[e]

# `rest.endpoint-as` for a function returning `Result`: `Err` is an error
# response.
rest.endpoint-result-as : List[(String, b -> String)] -> RestRoute -> (a -> Result[b, x] ! {Async, IO, Network, FileIO, Error[e]}) -> Route where Decode[a], Encode[x], Encode[e]

# `rest.endpoint-as` for a function returning `RestReply`.
rest.endpoint-reply-as : List[(String, b -> String)] -> RestRoute -> (a -> RestReply[b] ! {Async, IO, Network, FileIO, Error[e]}) -> Route where Decode[a], Encode[e]

# A route that answers 406 to requests whose `Accept` header accepts none
# of the media types, before calling its handler.
rest.negotiated : List[String] -> Route -> Route

# The media type of those offered (in the order of the server's
# preference) that an `Accept` header prefers: the one of the highest
# quality, the first one without the header, and none when it accepts
# none of them (`q=0` refuses one).
rest.choose : List[String] -> Option[String] -> Option[String]

# The media ranges of an `Accept` header and their qualities:
# `"text/*;q=0.5, application/json"` is
# `[("text/*", 0.5), ("application/json", 1.0)]`.
rest.accept-ranges : String -> List[(String, F64)]

# a response with a status, a media type and a text
rest.media-text : I64 -> String -> String -> Response

# Records as CSV (`text/csv`): a header of the columns (JSON names of the
# fields), then a row per record, with each value as in a query string and
# an absent one empty.
rest.csv : List[String] -> List[r] -> String where Encode[r]

# Require credentials for a route: the first credential of the schemes
# that the request carries is passed to `verify`, whose `Ok` value is the
# principal of the call (the parameter `RestSource.Principal`). A request
# without credentials, or whose credential `verify` refuses, gets 401
# `{"error": ...}` (with `WWW-Authenticate: Bearer` for bearer tokens).
rest.secured : (String -> Result[p, String] ! {Async, IO, Network, FileIO, Error[HttpError]}) -> List[RestAuth] -> Route -> Route where Encode[p]

# the first credential of the schemes that a request carries
rest.credential : List[RestAuth] -> Request -> Option[String]

# the token of `Authorization: Bearer <token>`
rest.bearer-token : Request -> Option[String]

# Give a route's calls a time limit: a call still running then is
# cancelled, and the client gets 503 `{"error": "request timed out"}`.
rest.within : Duration -> Route -> Route

# Answer cross-origin requests: a preflight request (`OPTIONS` with
# `Access-Control-Request-Method`) from an allowed origin gets 204 with
# the methods, headers and lifetime of the policy; other requests from an
# allowed origin get `Access-Control-Allow-Origin` (and
# `Access-Control-Allow-Credentials` unless any origin is allowed) on
# their response. Requests from other origins are served as they are, and
# browsers keep their responses from the page that made them.
rest.cors : RestCors -> (Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}) -> Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}

# the origin of a request, if the policy allows it
rest.allowed-origin : RestCors -> Option[String] -> Option[String]

# no cross-origin requests
rest.no-cors : RestCors

# Serve endpoints, and the OpenAPI document at `/openapi.json`, with JSON
# error responses (`{"error": "not found"}` for unknown paths): `rest.serve`
# with no `/docs` page and no cross-origin requests.
rest.main : String -> List[Route] -> () ! {Async, IO, Network}

# Serve a REST API: its routes, `/openapi.json`, `/docs`, and CORS, with
# JSON error responses (`{"error": "not found"}` for unknown paths, and
# for the server's own errors, such as timeouts). The command line is
# `[--listen host:port] [--tls-cert file --tls-key file [--tls-client-ca
# file]] [--cors origins]
# [--openapi] [--help]`; the address defaults to `FWP_REST_ADDR`, else
# `127.0.0.1:8080`, the certificate and key (PEM files, for HTTPS) to
# `FWP_TLS_CERT` and `FWP_TLS_KEY`, and the allowed origins (separated by
# commas; they replace the API's) to `FWP_REST_CORS`.
rest.serve : RestApi -> () ! {Async, IO, Network}

# an error the server answers itself, as JSON
rest.error-response : I64 -> String -> Response

# The handler of an API: its routes, `/openapi.json` and `/docs`, with
# errors as JSON and its CORS policy.
rest.api-handler : RestApi -> Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}

# The handler of a server: the endpoints and `/openapi.json`, with errors
# (unknown routes, bad arguments) as JSON.
rest.handler-of : (String, List[Route]) -> Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}

# a response, or the JSON of an `HttpError`
rest.respond : Result[Response, HttpError] -> Response

# A call of a REST API, as the client functions that
# `fwp openapi --import` generates make them: the method, the URL, headers
# (besides `Accept: application/json`, and `Content-Type:
# application/json` unless they have one) and the body.
RestRequest = {
    method: String,
    url: String,
    headers: List[(String, String)],
    body: Option[String],
}

# The URL of a call: the base URL of the server, the path template
# (`/items/{id}`), the text of the path parameters in order, and the query
# parameters.
RestTarget = {
    base: String,
    path: String,
    params: List[String],
    query: List[(String, String)],
}

# A call that failed: the status of the response (0 if there was none)
# and its body, or what went wrong.
RestError = { status: I64, message: String }

# the URL of a call
rest.url : RestTarget -> String

# the text of each parameter of a call
rest.texts : List[a -> String] -> a -> List[String]

# the pairs (headers, query parameters) that functions of a call's
# arguments give, together
rest.pairs : List[a -> List[(String, String)]] -> a -> List[(String, String)]

# `Authorization: Bearer <token>`
rest.bearer : String -> List[(String, String)]

# one `Cookie` header of cookies (none without cookies)
rest.cookie-header : List[(String, String)] -> List[(String, String)]

# a form body (`application/x-www-form-urlencoded`) of a record's fields
rest.form-body : a -> String where Encode[a]

# The text of a path parameter: a string as it is, other values as JSON.
rest.param-text : a -> String where Encode[a]

# The query parameters of a record: its fields, each element of a list
# field, and nothing for a `None` field.
rest.query-pairs : a -> List[(String, String)] where Encode[a]

# Call a REST API and decode the JSON of a successful response; any other
# response is a `RestError` with its status and body.
rest.fetch : RestRequest -> b ! {Async, Network, Error[RestError]} where Decode[b]

# `rest.fetch`, with `None` for a 404.
rest.fetch-option : RestRequest -> Option[b] ! {Async, Network, Error[RestError]} where Decode[b]

# The HTTP request of a call: its headers with `Accept:
# application/json` and `Content-Type: application/json` unless it has
# them.
rest.request : RestRequest -> ClientRequest

# The HTTP request of a call whose body is a record sent as
# `multipart/form-data` (`rest.multipart-body`).
rest.multipart-request : a -> RestRequest -> ClientRequest where Encode[a]

# Send a request; a failed connection is a `RestError` of status 0.
rest.send : ClientRequest -> ClientResponse ! {Async, Network, Error[RestError]}

# The decoded JSON of a successful response; any other response is a
# `RestError` with its status and body.
rest.json-body : ClientResponse -> b ! {Error[RestError]} where Decode[b]

# The text of a successful response (`text/plain`, `text/csv`, ...).
rest.text-body : ClientResponse -> String ! {Error[RestError]}

# The bytes of a successful response.
rest.bytes-body : ClientResponse -> Bytes ! {Error[RestError]}

# A reader of responses with `None` for a 404.
rest.or-none : (ClientResponse -> b ! {Error[RestError]}) -> ClientResponse -> Option[b] ! {Error[RestError]}

# The boundary between the parts of the `multipart/form-data` bodies that
# clients send.
rest.boundary : String

# A record as a `multipart/form-data` body (with `rest.boundary`): a text
# part per field, a file part per `Upload`, a part per element of a list,
# and none for `None`.
rest.multipart-body : a -> Bytes where Encode[a]
```

## MCP servers

`lib/mcp.fwp`

Model Context Protocol (MCP) lets compatible clients discover and call tools
with structured arguments. JSON-RPC carries a method, parameters and reply ID;
schemas describe valid values. Annotations are hints, not permission to call.

- This implementation uses protocol version `2026-07-28` and independent requests.
- There is no session or `initialize`; requests name the version in `_meta`.
  `server/discover` describes the server.
- Transport is one message per line on standard input/output, or `POST /mcp`
  with `--listen host:port`.
- `fwp serve --mcp` and `fwp build --mcp` expose selected exported functions.

Clients must support this version and stateless behavior.
[Lesson 21](tutorials/21-mcp/README.md) shows discovery, listing and calls.

```fwp
# A tool: its name, and its call from the arguments of `tools/call` to
# its result (the JSON text of a `CallToolResult`).
McpTool = { name: String, call: Json -> String ! {Async, IO, Network, FileIO} }

# How a tool reads its arguments and writes its result.
McpToolSpec = {
    name: String,
    # the arguments' names, one per parameter; none when the one
    # parameter is a record, whose fields are the arguments
    params: List[String],
    # whether the structured result is `{"result": ...}` (a result that is
    # not a JSON object)
    wrap: Bool,
}

# A server: the results of `server/discover` and `tools/list` (JSON
# text), and its tools.
McpServer = { discover: String, tools-list: String, tools: List[McpTool] }

# A JSON-RPC error.
McpError = { code: I64, message: String, data: String }

# The protocol version.
mcp.version : String

# A tool of a function: its arguments are decoded from the arguments of
# `tools/call`, and its result (or its `Error`) is the tool's result, as
# text and as `structuredContent`. Arguments that do not decode are an
# error result (`isError`), which a model can correct.
mcp.tool : McpToolSpec -> (a -> b ! {Async, IO, Network, FileIO, Error[e]}) -> McpTool where Decode[a], Encode[b], Encode[e]

# `mcp.tool` for a function returning `Result`: `Err` is an error result,
# like a raised `Error`.
mcp.tool-result : McpToolSpec -> (a -> Result[b, x] ! {Async, IO, Network, FileIO, Error[e]}) -> McpTool where Decode[a], Encode[b], Encode[x], Encode[e]

# The result of a call: its value as text (a string as it is, other values
# as JSON) and as structured content.
mcp.success : Bool -> Json -> String

# The result of a call that failed: its error as text.
mcp.failure : Json -> String

# The answer to a message (one line of JSON), or `None` for a
# notification.
mcp.handle : McpServer -> String -> Option[String] ! {Async, IO, Network, FileIO}

# The answer to a parsed message.
mcp.handle-json : McpServer -> Json -> Option[String] ! {Async, IO, Network, FileIO}

# A JSON-RPC error response.
mcp.error-of : Json -> McpError -> String

# Serve over standard input and output: one message per line, until the
# end of the input (the stdio transport).
mcp.serve-stdio : McpServer -> () ! {Async, IO, Network, FileIO}

# Serve over HTTP at `http://addr/mcp` (the Streamable HTTP transport,
# answering each request with one JSON response).
mcp.serve-http : String -> McpServer -> () ! {Async, IO, Network}

# The answer to an HTTP request: `POST /mcp` with one message, whose
# `MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name` headers match it.
# Requests from a browser page of another host than this one (`Origin`)
# are refused.
mcp.on-request : McpServer -> Request -> Response ! {Async, IO, Network, FileIO, Error[HttpError]}

# Serve the tools: over standard input and output, or with `--listen
# host:port` over HTTP. The command line is `[--listen host:port]
# [--help]`.
mcp.serve : McpServer -> () ! {Async, IO, Network, FileIO}
```

## gRPC

`lib/grpc.fwp`

A remote procedure call (RPC) sends arguments to another process and returns
its result. gRPC carries calls over HTTP/2 using Protocol Buffers messages.

`--service` makes exported module calls remote without changing source call
notation. This module supplies statuses (`GrpcError`), metadata (named call
information) and deadlines (time limits).

Calls wait in their own task; servers handle calls concurrently. Remote calls
add encoding, transport and possible connection failure.
See [services](services.md) and [lesson 14](tutorials/14-services/README.md).

```fwp
# a failed call: a status code (`grpc.not-found`, ...) and a message. A
# served function that fails with `Error[GrpcError]` answers with that
# status; calls fail with it.
GrpcError = { code: I64, message: String }

# the status codes
grpc.ok : I64
grpc.cancelled : I64
grpc.unknown : I64
grpc.invalid-argument : I64
grpc.deadline-exceeded : I64
grpc.not-found : I64
grpc.already-exists : I64
grpc.permission-denied : I64
grpc.resource-exhausted : I64
grpc.failed-precondition : I64
grpc.aborted : I64
grpc.out-of-range : I64
grpc.unimplemented : I64
grpc.internal : I64
grpc.unavailable : I64
grpc.data-loss : I64
grpc.unauthenticated : I64

# the name of a status code: `grpc.code-name 5` is "NOT_FOUND"
grpc.code-name : I64 -> String

# fail with a status: `grpc.fail grpc.not-found "no such book"`
grpc.fail : I64 -> String -> a ! {Error[GrpcError]}

# the metadata (request headers, with lower-case names) of the call the
# current task serves; empty outside a call. The returned list and strings are
# independent copies, so keeping them does not keep the request alive.
grpc.metadata : () -> List[(String, String)] ! {Network}

# one metadata value of the call being served
grpc.header : String -> Option[String] ! {Network}

# add a header to the response of the call the current task serves: sent
# with its first message (so set it before sending any). Copies both strings,
# lowercases the name and replaces carriage returns/newlines in the value with
# spaces. The input strings are unchanged; outside a served call this does nothing.
grpc.set-header : String -> String -> () ! {Network}

# add a trailer to the response of the call the current task serves: sent
# with its status. Copies and normalizes the strings as `grpc.set-header` does.
grpc.set-trailer : String -> String -> () ! {Network}

# run a function whose calls compress their messages with gzip
# (`grpc-encoding: gzip`; servers then compress their responses too).
# Compressed messages are always accepted.
grpc.with-gzip : (() -> a ! {Network | e}) -> a ! {Network | e}

# run a function, and collect the response metadata (headers and
# trailers, with lower-case names) of the calls it makes that end
grpc.with-response-metadata : (() -> a ! {Network | e}) -> (a, List[(String, String)]) ! {Network | e}

# the subject of the client's certificate (`CN=alice,O=Example`) of the
# call the current task serves, when the server requires client
# certificates (mutual TLS); `None` otherwise. The returned text is an
# independent copy that remains usable after the call finishes.
grpc.peer-subject : () -> Option[String] ! {Network}

# run a function whose calls connect over TLS with these options: a CA
# file, no verification, a server name, a client certificate (ALPN is h2).
# Connections are kept per address and options.
grpc.with-tls : TlsOptions -> (() -> a ! {Network | e}) -> a ! {Network | e}

# run a function whose calls send this metadata as well
grpc.with-metadata : List[(String, String)] -> (() -> a ! {Network | e}) -> a ! {Network | e}

# run a function whose calls must finish within a duration, or fail with
# `grpc.deadline-exceeded`. (A task's deadline, `task.deadline` or
# `task.within`, also applies to its calls, and cancels the task.)
grpc.with-deadline : Duration -> (() -> a ! {Network | e}) -> a ! {Network | e}
```

## URLs

`lib/url.fwp`

A URL selects a scheme, host, optional port, path and query.
`https://example.test:8443/items?q=red` uses HTTPS, port 8443, path `/items`
and query `q=red`.

Percent-encoding writes reserved bytes as `%` plus two hexadecimal digits.
Form bodies hold name/value pairs. Encoding a URL or form does not send a request.

```fwp
Url = { scheme: String, host: String, port: I64, path: String, query: String }

# (scheme, host, port, path, query) of an absolute URL
url.split : String -> Option[(String, String, I64, String, String)]

# percent-encode all but unreserved characters
url.encode : String -> String

# percent-decode; `None` for malformed escapes or invalid UTF-8
url.decode : String -> Option[String]

# like url.decode, with `+` as a space (query strings and form bodies)
form.decode : String -> Option[String]
url.parse : String -> Option[Url]

# decoded name/value pairs of `a=1&b=x+y`; malformed pairs are skipped
form.parse : String -> List[(String, String)]
form.encode : List[(String, String)] -> String
```

## Logs and metrics

`lib/log.fwp`

Structured logs attach named fields to a message for filtering.
The logfmt format writes `key=value` fields, one record per line, on standard
error so normal output stays separate.

Metrics report counts or resource measurements. Process memory includes more
than stored fwp values; see [measurement terms](terminology.md#tests-and-measurements).

```fwp
# `log.event level message fields`
log.event : String -> String -> List[(String, String)] -> () ! {IO}
log.fields : (I64, (String, String, List[(String, String)])) -> String

# a logfmt value: quoted, with backslashes, quotes and line breaks escaped
log.quote : String -> String
log.info : String -> () ! {IO}
log.warn : String -> () ! {IO}
log.error : String -> () ! {IO}

# Metrics store one numeric value per name for the process or library instance.
# `metrics.add "requests" 1.0` creates a counter or adds to an existing value;
# negative amounts subtract too. `metrics.set "load" 0.5` replaces its value and
# marks it as a gauge. An observation updates names ending in `_count` and `_sum`:
# observing 2.0 then 4.0 gives count 2.0 and sum 6.0. Adding or observing an
# existing name preserves its kind. Names are complete strings, including NUL.
# Repeated updates reuse registry entries; distinct names consume more storage.
metrics.add : String -> F64 -> () ! {IO}
metrics.set : String -> F64 -> () ! {IO}
metrics.observe : String -> F64 -> () ! {IO}

# Returns copied (name, kind, value) tuples in string order. A snapshot remains
# unchanged after later updates. Its list and text are freed when no longer used;
# the registry itself lives until the process exits or the library is closed.
metrics.snapshot : () -> List[(String, String, F64)] ! {IO}
metrics.inc : String -> () ! {IO}

# Formats a snapshot as Prometheus text. Choose metric names valid for that
# protocol; this renderer does not validate or escape arbitrary registry names.
metrics.render : () -> String ! {IO}
```

## Vectors, matrices and complex numbers

`lib/numeric.fwp`

Vectors store sequences of numbers; matrices store rectangular grids;
complex numbers have real and imaginary parts. Linear algebra combines them
through dot products, multiplication and solving equations.

- `vector [1.0, 2.0]` has type `Vector[F64, 2]`.
- `matrix [[1, 2], [3, 4]]` has type `Matrix[I64, 2, 2]`.
- Dimensions participate in checking: mismatched multiplication is rejected.
- `vector.from-list : List[t] -> Vector[t, _]` produces a size known only at
  runtime, distinct for each call. `vector.same-size` checks agreement with a
  length comparison and an `Option` result.

Traits state the arithmetic an algorithm requires.
[Lesson 12](tutorials/12-numerics/README.md) works through the calculations.

```fwp
Vector[T, N] = { data: Array[T] }
Matrix[T, M, N] = { rows: I64, cols: I64, data: Array[T] }

# A vector or matrix whose sizes are hidden, so that values of different
# sizes have one type: a list may hold vectors of any lengths. `unpack`
# gives the sizes back as abstract ones, a fresh size for each value.
AnyVector[T] = { data: Array[T] }
AnyMatrix[T] = { rows: I64, cols: I64, data: Array[T] }

# The size parameter is taken from the literal argument.
vector : List[t] -> Vector[t, n]
vector.wrap : Array[t] -> Vector[t, n]

# forget the size: the result has a size of its own
vector.forget : Vector[t, n] -> Vector[t, _]

# hide the size (see `AnyVector`)
vector.pack : Vector[t, n] -> AnyVector[t]

# a packed vector with a size of its own
vector.unpack : AnyVector[t] -> Vector[t, _]

# the size is the length of the list, known when the program runs
vector.from-list : List[t] -> Vector[t, _]

# `ys | vector.same-size xs` is `ys` with the size of `xs` when their
# lengths agree
vector.same-size : Vector[a, m] -> Vector[b, n] -> Option[Vector[b, m]]
vector.to-list : Vector[t, n] -> List[t]
vector.length : Vector[t, n] -> I64
vector.get : I64 -> Vector[t, n] -> Option[t]

# `a | vector.append b` is the elements of `a`, then those of `b`: its
# size is the sum of theirs
vector.append : Vector[t, m] -> Vector[t, n] -> Vector[t, n + m]

# `v | vector.push x` is `v` with `x` at the end
vector.push : t -> Vector[t, n] -> Vector[t, n + 1]

# the first element
vector.head : Vector[t, n + 1] -> t

# the last element
vector.last : Vector[t, n + 1] -> t

# all but the first element
vector.tail : Vector[t, n + 1] -> Vector[t, n]

# all but the last element
vector.init : Vector[t, n + 1] -> Vector[t, n]

# `v | vector.non-empty` is `v` with a size of the form `_ + 1`, so that
# `vector.head` applies, when it has an element
vector.non-empty : Vector[t, n] -> Option[Vector[t, _ + 1]]

# the first k elements (all of them when there are fewer)
vector.take : I64 -> Vector[t, n] -> Vector[t, _]

# `v | vector.split w` is the first elements of `v`, as many as `w` has,
# and the rest: a size `n + m` less `m` is `n`, so splitting never runs
# out of elements
vector.split : Vector[a, m] -> Vector[t, n + m] -> (Vector[t, m], Vector[t, n])

# the elements that satisfy p
vector.filter : (t -> Bool) -> Vector[t, n] -> Vector[t, _]

# Lift an array function to vectors of the same size.
vector.via : (Array[a] -> Array[b]) -> Vector[a, n] -> Vector[b, n]
vector.map : (a -> b) -> Vector[a, n] -> Vector[b, n]

# `xs | vector.zip-with f ys` combines elements at the same position as
# `f y x` (the subject last, like zip-with): `a | vector.sub b` is a - b
vector.zip-with : (b -> a -> c) -> Vector[b, n] -> Vector[a, n] -> Vector[c, n]
vector.add : Vector[t, n] -> Vector[t, n] -> Vector[t, n] where Add[t]
vector.sub : Vector[t, n] -> Vector[t, n] -> Vector[t, n] where Sub[t]
vector.scale : t -> Vector[t, n] -> Vector[t, n] where Mul[t]
dot : Vector[t, n] -> Vector[t, n] -> t where Ring[t]
norm : Vector[a, n] -> a where Ring[a], Floating[a], Dup[a]
matrix : List[List[t]] -> Matrix[t, m, n]

# the elements row by row: an m by n matrix gives a vector of m * n
matrix.flatten : Matrix[t, m, n] -> Vector[t, m * n]

# `a | matrix.stack b` is the rows of `a`, then those of `b` (the types
# make the column counts agree)
matrix.stack : Matrix[t, k, n] -> Matrix[t, m, n] -> Matrix[t, m + k, n]

# `a | matrix.beside b` is `a` with the columns of `b` to its right (the
# types make the row counts agree)
matrix.beside : Matrix[t, m, k] -> Matrix[t, m, n] -> Matrix[t, m, n + k]

# `a | matrix.split-rows v` is the first rows of `a`, as many as `v` has
# elements, and the rows after them
matrix.split-rows : Vector[a, m] -> Matrix[t, k + m, n] -> (Matrix[t, m, n], Matrix[t, k, n])

# `a | matrix.split-columns v` is the first columns of `a`, as many as
# `v` has elements, and the columns after them
matrix.split-columns : Vector[a, m] -> Matrix[t, r, k + m] -> (Matrix[t, r, m], Matrix[t, r, k])

# the same matrix, with sizes the caller names (unchecked)
matrix.cast : Matrix[t, j, k] -> Matrix[t, m, n]

# hide the sizes (see `AnyMatrix`)
matrix.pack : Matrix[t, m, n] -> AnyMatrix[t]

# a packed matrix with sizes of its own
matrix.unpack : AnyMatrix[t] -> Matrix[t, _m, _n]

# forget the sizes: the result has sizes of its own
matrix.forget : Matrix[t, m, n] -> Matrix[t, _m, _n]

# `b | matrix.same-shape a` is `b` with the sizes of `a` when their row
# and column counts agree
matrix.same-shape : Matrix[a, m, n] -> Matrix[b, j, k] -> Option[Matrix[b, m, n]]
matrix.square : I64 -> Array[t] -> Matrix[t, n, n]
matrix.rows-of : Matrix[t, m, n] -> List[List[t]]

# `m | matrix.as-square` is `m` as a square matrix when it has as many
# rows as columns
matrix.as-square : Matrix[t, m, n] -> Option[Matrix[t, m, m]]

# the sizes are those of the rows, known when the program runs
matrix.from-rows : List[List[t]] -> Matrix[t, _m, _n]

# `m | matrix.get i j` is the element in row i, column j; None when either
# index is out of range (like `nth` and `array.get`)
matrix.get : I64 -> I64 -> Matrix[t, m, n] -> Option[t]
matrix.in-bounds : (I64, I64, Matrix[t, m, n]) -> Bool
transpose : Matrix[t, m, n] -> Matrix[t, n, m]

# `a | matmul b` is the matrix product a·b
matmul : Matrix[t, k, n] -> Matrix[t, m, k] -> Matrix[t, m, n] where Ring[t]

# `m | matrix.apply v` is the product m·v
matrix.apply : Vector[t, n] -> Matrix[t, m, n] -> Vector[t, m] where Ring[t]
bool.to-num : Bool -> t where Zero[t], One[t]
identity : I64 -> Matrix[t, _n, _n] where Zero[t], One[t]
list.transpose : List[List[a]] -> List[List[a]]
Complex[T] = { re: T, im: T }
complex : t -> t -> Complex[t]
complex.conj : Complex[t] -> Complex[t] where Neg[t]
complex.abs : Complex[a] -> a where Ring[a], Floating[a], Dup[a]
```

## Automatic differentiation

`lib/autodiff.fwp`

Automatic differentiation applies derivative rules during evaluation.
For `f(x) = x*x + 2` at `x = 3`, the value is `11` and the derivative is `6`.

| Mode | Intermediate information | Example |
|---|---|---|
| Forward: `Dual` | Value and derivative travel together | Squaring `(3, 1)` gives `(9, 6)`. |
| Reverse: `Rev` | A tape records dependencies and local derivatives | Walk backward from the output to accumulate `6` at the input. |

A gradient collects derivatives for all inputs of a scalar result. Nesting,
such as `Dual[Dual[F64]]`, computes derivatives of derivatives. Generic numeric
code states the required traits (`Field`, `Floating`, etc.). Both modes add work
and retain floating-point rounding. See [the tape walkthrough](terminology.md#tape-and-backward-pass)
and [precision/lifetime rules](numerics.md).

```fwp
Dual[T] = { re: T, eps: T }
dual : t -> t -> Dual[t]

# a constant (zero derivative) and a variable (unit derivative)
dual.const : t -> Dual[t] where Zero[t]
dual.var : t -> Dual[t] where One[t]

# Treat a value as a constant: its derivative is dropped.
stop-gradient : Dual[t] -> Dual[t] where Zero[t]

# chain rule: f(a + a'e) = f(a) + f'(a)·a'e
dual.chain : (t -> t) -> (t -> t) -> Dual[t] -> Dual[t] where Mul[t], Dup[t]

# d/dx f at x
derivative : (Dual[t] -> Dual[t]) -> t -> t where One[t]

# seed input i of a point: x_i gets derivative 1, the others 0
dual.seed-one : I64 -> (I64, t) -> Dual[t] where Zero[t], One[t]
dual.seed : I64 -> List[t] -> List[Dual[t]] where Zero[t], One[t], Dup[t]

# all partial derivatives of a scalar function at a point
gradient : (List[Dual[t]] -> Dual[t]) -> List[t] -> List[t] where Zero[t], One[t], Dup[t]

# rows are outputs, columns are inputs
jacobian : (List[Dual[t]] -> List[Dual[t]]) -> List[t] -> List[List[t]] where Zero[t], One[t], Dup[t]

# second derivatives of a scalar function (nested duals)
hessian : (List[Dual[Dual[t]]] -> Dual[Dual[t]]) -> List[t] -> List[List[t]] where Zero[t], One[t], Dup[t]
Rev[T] = { value: T, vertex: I64 }

# The scalar protocol selects its tape representation at specialization time.
# F16/BF16/F32/F64 retain F64 accumulation; F128 uses typed F128 weights.
# Nested Rev scalars evaluate backward arithmetic on the enclosing tape.
trait ReverseScalar[T] : Field[T], Neg[T], Dup[T] =
    rev._seed : List[T] -> (I64, List[Rev[T]])
    rev._push : I64 -> T -> I64 -> T -> I64
    rev._backward : I64 -> List[I64] -> List[T] -> Array[T]
    rev._backward-one : I64 -> I64 -> T -> Array[T]
    rev._inactive-zero : T -> Bool
ad.tape-owned : (t, t -> t -> t, t -> t -> t, t -> Bool) -> List[t] -> I64 where Dup[t]

# Record two parents and their derivative weights: parent-a, weight-a, parent-b,
# weight-b. Parent -1 means inactive. For example, `ad.push-owned node 1.0f128
# -1 0.0f128` records a unit derivative from node, with no second parent.
# Use within ad.scope; weights transfer to the native tape, while separately
# owned caller aliases remain valid. Both inactive parents return -1.
ad.push-owned : I64 -> t -> I64 -> t -> I64 where Dup[t]

# Return an owned array of input derivatives and retire the tape's buffers.
# Stored reverse-mode values still obey their enclosing derivative scope.
ad.backward-owned : I64 -> List[I64] -> List[t] -> Array[t] where Dup[t]

# a constant: no gradient flows through it
rev.const : t -> Rev[t]

# The value of a scalar function and its gradient at a point, in one
# forward and one backward pass.
value-and-grad : (List[Rev[t]] -> Rev[t]) -> List[t] -> (t, List[t]) where ReverseScalar[t], One[t], Dup[t]

# All partial derivatives of a scalar function at a point, using reverse mode.
# Evaluates the function once while recording operations, then traverses that
# record backwards. Recording and traversal add time and storage; this is not
# the cost of an ordinary evaluation. `gradient` uses forward mode instead.
grad : (List[Rev[t]] -> Rev[t]) -> List[t] -> List[t] where ReverseScalar[t], One[t], Dup[t]

# `grad` of a function of a vector
grad-vector : (Vector[Rev[t], n] -> Rev[t]) -> Vector[t, n] -> Vector[t, n] where ReverseScalar[t], One[t], Dup[t]

# Vector-Jacobian product: `xs | vjp f v` is vᵀ·J where J is the Jacobian
# of f at xs (one backward pass, whatever the number of outputs).
vjp : (List[Rev[t]] -> List[Rev[t]]) -> List[t] -> List[t] -> List[t] where ReverseScalar[t], Dup[t]

# The Jacobian in reverse mode, one backward pass per output (rows are
# outputs, columns are inputs, as for `jacobian`). It first evaluates f once
# to count its outputs, then once per row. Each evaluation has its own tape scope.
rev.jacobian : (List[Rev[t]] -> List[Rev[t]]) -> List[t] -> List[List[t]] where ReverseScalar[t], Zero[t], One[t], Dup[t]

# Checkpointed vector-Jacobian products for repeated pure steps. A checkpoint
# stores ordinary values, not a live tape. Backward replays each segment once.
# `steps` must be nonnegative and `every` positive; neither has an implicit
# default. Each segment accumulates adjoints in F64, then converts its input
# adjoints to t, exactly as an explicit sequence of `vjp` calls would. At a
# nested reverse level those arithmetic operations use the enclosing scalar.
Checkpoint = { steps: I64, every: I64 }
vjp-checkpointed : Checkpoint -> (List[Rev[t]] -> List[Rev[t]]) -> List[t] -> List[t] -> List[t] where ReverseScalar[t], Dup[t]
```

## Tensor expressions

`lib/tensor.fwp`

A tensor expression describes elementwise array arithmetic. A leaf supplies
an input vector; a kernel executes combined operations. Building this description
costs work/storage before elements are evaluated.

- `realize` combines supported operations without full-length intermediate arrays.
  An arbitrary `tensor.map` function runs first on the CPU and becomes an input.
- Numeric traits let generic code build these expressions; graph passes rewrite them.
- `Cpu` uses one thread; `CpuParallel n` permits up to n workers (1–256).
  Availability checks the setting, not whether worker startup will succeed.
- CPU devices/backends preserve elementwise results. Sums add 4096-element blocks
  from the left, then block sums from the left, independently of thread count.

[Lesson 20](tutorials/20-autodiff-and-devices/README.md) explains realization,
reductions and gradients; [numerics](numerics.md) defines precision limits.

```fwp
TensorExpr[N] =
    | TLeaf Vector[F64, N]
    | TFill F64
    | TAdd TensorExpr[N] TensorExpr[N]
    | TMul TensorExpr[N] TensorExpr[N]
    | TScale F64 TensorExpr[N]
    | TMap (F64 -> F64) TensorExpr[N]
    # minuend and subtrahend
    | TSub TensorExpr[N] TensorExpr[N]
    # dividend and divisor
    | TDiv TensorExpr[N] TensorExpr[N]
    | TUnary UnaryOp TensorExpr[N]

# The elementwise functions a kernel computes itself (`tensor.map` takes
# any function, but runs it on the CPU before the kernel).
UnaryOp =
    | OpNeg
    | OpSqrt
    | OpExp
    | OpLn
    | OpSin
    | OpCos
    | OpTan
    | OpAbs
tensor.lazy : Vector[F64, n] -> TensorExpr[n]
tensor.fill : F64 -> TensorExpr[n]

# data-last builders: `x | tensor.add y`
tensor.add : TensorExpr[n] -> TensorExpr[n] -> TensorExpr[n]
tensor.mul : TensorExpr[n] -> TensorExpr[n] -> TensorExpr[n]
tensor.scale : F64 -> TensorExpr[n] -> TensorExpr[n]
tensor.map : (F64 -> F64) -> TensorExpr[n] -> TensorExpr[n]

# `x | tensor.sub y` is x - y
tensor.sub : TensorExpr[n] -> TensorExpr[n] -> TensorExpr[n]

# `x | tensor.div y` is x / y
tensor.div : TensorExpr[n] -> TensorExpr[n] -> TensorExpr[n]
tensor.unary : UnaryOp -> TensorExpr[n] -> TensorExpr[n]
tensor.abs : TensorExpr[n] -> TensorExpr[n]

# one element of a unary operation
tensor.apply-unary : UnaryOp -> F64 -> F64

# element i of an expression
rec tensor.at : TensorExpr[n] -> I64 -> F64

# The number of elements, or None for an expression made only of fills
# (a fill takes the length of what it is combined with). Combining two
# operands of different lengths is a trap.
rec tensor.length : TensorExpr[n] -> Option[I64]

# Evaluate an expression (on the CPU, one thread); a trap when it is made
# only of fills, whose length is unknown.
realize : TensorExpr[n] -> Vector[F64, n]
rec graph.size : TensorExpr[n] -> I64

# Constant folding: combine constants and nested scalings.
rec graph.constant-fold : TensorExpr[n] -> TensorExpr[n]

# CPU execution policy. `CpuParallel n` permits up to n workers, including
# the calling thread; n must be between 1 and 256. Fewer work blocks use
# fewer workers. WebAssembly executes serially. No runtime code compilation.
Device =
    | Cpu
    | CpuParallel I64

# Whether the CPU worker setting is valid for execution.
device.available : Device -> Bool
device.name : Device -> String

# A fused elementwise kernel: postfix code over `length` elements, with
# the constants and the input arrays in the order the code uses them.
Kernel = {
    code: Array[I64],
    consts: Array[F64],
    inputs: List[Array[F64]],
    length: I64,
}

# The kernel of an expression over n elements.
tensor.kernel-of : I64 -> TensorExpr[n] -> Kernel

# The kernel of an expression (a trap when it is made only of fills).
tensor.kernel : TensorExpr[n] -> Kernel

# Compute the kernel's array. Invalid CPU worker counts trap before execution.
kernel.run : Device -> Kernel -> Array[F64]

# Sum in blocks of 4096 from the left, then add block sums from the left.
# Invalid CPU worker counts trap before execution.
kernel.sum : Device -> Kernel -> F64

# Evaluate an expression using the explicit CPU execution policy.
realize-on : Device -> TensorExpr[n] -> Vector[F64, n]

# Sum an expression in the fixed block order described by `kernel.sum`.
tensor.sum-on : Device -> TensorExpr[n] -> F64
tensor.sum : TensorExpr[n] -> F64

# The gradient of the sum of an expression's elements with respect to
# each of its leaves (`tensor.lazy` vectors, in order from the left), by
# reverse mode over the expression: the adjoint of each leaf is itself a
# fused expression, run on the device. `tensor.map` cannot be
# differentiated (a trap; `Floating` and the elementwise builders can);
# the derivative of `tensor.abs` at 0 is NaN.
tensor.grad-on : Device -> TensorExpr[n] -> List[Vector[F64, n]]
tensor.grad : TensorExpr[n] -> List[Vector[F64, n]]
```

## Balanced ternary

`lib/ternary.fwp`

Balanced ternary uses base three with digits −1, 0 and +1, called trits.
`TInt[N]` has N trits; `0t+-0` means `1×9 - 1×3 + 0 = 6`.

Arithmetic checks the fixed-width range. Packing five trits per byte is an
encoding, not a claim that the processor has ternary arithmetic instructions.

```fwp
trit.from-sign : I64 -> Trit
trit.to-int : Trit -> I64
tint.to-int : TInt[n] -> I64
tint.of-int : I64 -> Option[TInt[n]]

# most significant trit first
tint.trits : TInt[n] -> List[Trit]
tint.from-trits : List[Trit] -> Option[TInt[n]]
trits.pack : List[Trit] -> Bytes

# `bs | trits.unpack n`: the first n trits, but never more than the bytes
# hold (5 per byte); positions past the end are not read as trits
trits.unpack : I64 -> Bytes -> List[Trit]
trit.pos : Trit
trit.zero : Trit
trit.neg : Trit
trit.negate : Trit -> Trit

# N trits stored densely
PackedTrits[N] = { count: I64, bytes: Bytes }
packed.from-tint : TInt[n] -> PackedTrits[n]
packed.to-tint : PackedTrits[n] -> Option[TInt[n]]
packed.trits : PackedTrits[n] -> List[Trit]
```

## SIMD

`lib/simd.fwp`

SIMD means single instruction, multiple data: an operation acts on each lane.
`Vec[N, T]` stores N values of type T in an array inside a record.

- Native code emits C loops; the C compiler may vectorize eligible loops.
  Vector instructions, stack-only storage and speedups are not guaranteed.
- Integer add/subtract/multiply/sum wrap on overflow, unlike ordinary checked
  arithmetic. Division keeps its checks. Choose these rules explicitly.
- `simd.from-array` checks the lane count; direct record construction does not.
  Binary operations on manual records use their common input prefix.

```fwp
Vec[N, T] = { lanes: Array[T] }
simd.splat : t -> Vec[n, t] where Numeric[t]
simd.from-array : Array[t] -> Option[Vec[n, t]] where Numeric[t]
simd.add : Vec[n, t] -> Vec[n, t] -> Vec[n, t] where Numeric[t]
simd.sub : Vec[n, t] -> Vec[n, t] -> Vec[n, t] where Numeric[t]
simd.mul : Vec[n, t] -> Vec[n, t] -> Vec[n, t] where Numeric[t]
simd.div : Vec[n, t] -> Vec[n, t] -> Vec[n, t] where Numeric[t]
simd.min : Vec[n, t] -> Vec[n, t] -> Vec[n, t] where Numeric[t]
simd.max : Vec[n, t] -> Vec[n, t] -> Vec[n, t] where Numeric[t]
simd.sum : Vec[n, t] -> t where Numeric[t]
simd.to-array : Vec[n, t] -> Array[t]
simd.dot : Vec[n, t] -> Vec[n, t] -> t where Numeric[t]

# `c | simd.mul-add a b` is a·b + c (rounded after each step)
simd.mul-add : Vec[n, t] -> Vec[n, t] -> Vec[n, t] -> Vec[n, t] where Numeric[t]
```

## C interop

`lib/ffi.fwp`

Foreign-function interoperation (FFI) calls C from fwp:

```fwp
foreign "C" strlen : String -> USize
repr(C) DivResult = { quot: I32, rem: I32 }
foreign "C" div : I32 -> I32 -> DivResult
```

- `Ptr[T]` is an address of elements of type `T`; `Option[Ptr[T]]` can be NULL.
- `mem.alloc` takes bytes; `ptr.at` steps by elements; release raw allocations
  with `mem.free`.
- `Unsafe` marks the obligation to use valid addresses; it does not prove them valid.
- `repr(C)` requests C record layout. A callback is a function C may call.

[Lesson 9](tutorials/09-c-interop/README.md) traces allocation, sorting and release.

```fwp
Ptr[T] = builtin

# Zero-initialized bytes. Nonpositive counts allocate one byte; counts that
# exceed the target's address width trap before allocation.
mem.alloc : I64 -> Ptr[a] ! {Unsafe}
mem.free : Ptr[a] -> () ! {Unsafe}

# a NUL-terminated copy of a string, to be freed with mem.free
mem.string : String -> Ptr[U8] ! {Unsafe}
ptr.cast : Ptr[a] -> Ptr[b]

# The address of the n-th element; offsets wrap at the native pointer width.
# ISize/USize elements use ptrdiff_t/size_t storage: 4 bytes on a 32-bit target,
# 8 bytes on the maintained 64-bit targets.
ptr.at : I64 -> Ptr[a] -> Ptr[a] where Numeric[a]
ptr.read : Ptr[a] -> a ! {Unsafe} where Numeric[a]
ptr.write : a -> Ptr[a] -> () ! {Unsafe} where Numeric[a]

# the NUL-terminated string at a pointer
ptr.read-string : Ptr[a] -> String ! {Unsafe}
ptr.address : Ptr[a] -> U64
```

## Real numbers for numerical modules

`lib/real.fwp`

What numerical modules need to know about real numbers: `import real`.

    import real
    main = [3.0, 4.0] | array.from-list | real.norm 0 2 | echo

| Trait | Numbers | Adds |
|---|---|---|
| `real.Ordered` | F32, F64, F128 and `Dual` of them | comparisons, which ignore derivatives |
| `real.Real` | F32, F64, F128 | square roots, and how precise the type is |

The modules `linear` and `sparse` state these traits in their signatures. A
function that calls them for any number type repeats the trait.

```fwp
import real

trait Ordered[T] : Field[T], Neg[T], Dup[T] =
    # `x | exceeds y` tells whether the size of `x` is above that of `y`.
    exceeds : T -> T -> Bool
    # `x | above y` is `x > y`, and `x | at-most y` is `x <= y`; both are false
    # for a NaN.
    above : T -> T -> Bool
    at-most : T -> T -> Bool
    vanishes : T -> Bool
    # False for a NaN.
    positive : T -> Bool

# Numbers with the precision that iterative methods need to know when to stop.
# There is no `Dual` version: these methods do not carry derivatives.
trait Real[T] : Ordered[T], Floating[T] =
    # Half the gap between 1 and the next number.
    unit : T
    # Smaller numbers have too few correct digits left after multiplying.
    floor : T
    # A power of two. Matrices are scaled up to it, so that more numbers lie
    # above `floor`; its square times the size of a matrix does not overflow.
    headroom : T

# Why a method that approaches its answer step by step stopped.
Outcome =
    # The estimated error is within the tolerance.
    | Met
    # The steps or evaluations allowed were used up.
    | Limit
    # The number type is not precise enough to come closer.
    | Stalled
    # The function gave an infinity or a NaN.
    | Undefined
real.two : t where Ordered[t]

# The number without its sign.
real.size : t -> t where Ordered[t]

# False when an element is an infinity or a NaN.
real.finite : Array[t] -> Bool where Ordered[t]

# The largest power of two that is not above the size of `x`. Dividing by it is
# exact, except for numbers that become too small. It is 1 for zero, an infinity
# and a NaN.
real.power : t -> t where Ordered[t]

# The largest size among the elements from `first` up to `end`, passing over NaNs.
real.largest : I64 -> I64 -> Array[t] -> t where Ordered[t]

# The square root of the sum of squares of the elements from `first` up to `end`,
# also when a square would be too large or too small.
real.norm : I64 -> I64 -> Array[t] -> t where Real[t]
```

## Pseudorandom numbers

`lib/prng.fwp`

Random numbers from an explicit seed: `import prng`.

A PRNG is an ordinary value. Every draw returns the result together with
the PRNG to use next, so equal seeds give equal numbers on every platform:

    import prng
    main = 7 | prng.seed | prng.u64 | .0 | echo

| Operation | Result |
|---|---|
| `7 \| prng.seed` | a PRNG at the start of stream 0 |
| `g \| prng.child 3` | the start of the fourth independent stream of `g` |
| `g \| prng.f64` | a number from 0 up to but excluding 1, and the next PRNG |

The algorithm is Philox4x32-10. It is not suitable for secrets.

```fwp
import prng

# `position` counts the U64 numbers drawn. `spare` holds the second number of
# the current block at odd positions and zero at even ones.
Prng = { key: U64, stream: U64, position: U64, spare: U64 }

# Stream 0 of a seed. Different seeds never share a stream.
prng.seed : U64 -> Prng

# A seed from the operating system's clock or `FWP_SEED`.
prng.from-entropy : () -> Prng ! {Random}

# Child `n` of a PRNG's stream, for `n` below 2^63. It does not depend on
# how many numbers were drawn, and different `n` always give different streams.
prng.child : U64 -> Prng -> Prng

# The PRNG after `n` more `prng.u64` draws, without computing them.
prng.skip : U64 -> Prng -> Prng

# Any U64, each equally likely.
prng.u64 : Prng -> (U64, Prng)

# A multiple of 2^-53 from 0 up to but excluding 1.
prng.f64 : Prng -> (F64, Prng)

# Strictly between 0 and 1, for logarithms and quantiles.
prng.open-f64 : Prng -> (F64, Prng)

# The next `n` results of `prng.f64`.
prng.f64s : I64 -> Prng -> (Array[F64], Prng)

# From 0 up to but excluding `n`, each equally likely. Zero is a trap.
prng.below : U64 -> Prng -> (U64, Prng)

# Between `low` and `high`, including both: `g | prng.between 1 6` rolls a die.
prng.between : I64 -> I64 -> Prng -> (I64, Prng)

# All elements in a random order, each order equally likely.
prng.shuffle : Array[a] -> Prng -> (Array[a], Prng) where Dup[a]

# `count` elements at different positions, in the order they were picked.
prng.sample : I64 -> Array[a] -> Prng -> (Array[a], Prng) where Dup[a]
```

## Special functions

`lib/special.fwp`

Special functions with the same results on every platform: `import special`.

Everything here is built from exact IEEE 754 operations, never from the
platform's math library, so both engines and all targets agree bit for bit:

    import special
    main = 0.5 | special.erf | echo

| Function | Meaning |
|---|---|
| `x \| special.ln-gamma` | logarithm of the gamma function; `gamma n` is `(n - 1)!` |
| `x \| special.gamma-p a` | share of the gamma function's integral below `x` |
| `x \| special.beta-inc a b` | share of the beta function's integral below `x` |
| `x \| special.sin-pi` | sine of `x` half turns, exact at whole and half numbers; also `cos-pi` |

Inputs outside a function's domain give NaN.
[Accuracy limits](measurements/science-foundations.md) are tested.

```fwp
import special

# The natural logarithm; negative input gives NaN and zero negative infinity.
special.ln : F64 -> F64

# `e` to the power `x`.
special.exp : F64 -> F64

# The error function: the chance that a normal number with variance 1/2 lies
# within `x` of its mean.
special.erf : F64 -> F64

# `1 - erf x`, accurate also where it is tiny.
special.erfc : F64 -> F64

# The logarithm of the gamma function, for positive `x`.
special.ln-gamma : F64 -> F64

# The derivative of `ln-gamma`, for positive `x`.
special.digamma : F64 -> F64

# The logarithm of the beta function `gamma a * gamma b / gamma (a + b)`, for
# positive parameters.
special.ln-beta : F64 -> F64 -> F64

# The regularized lower incomplete gamma function: the chance that a gamma
# number with shape `a` and scale 1 is at most `x`.
special.gamma-p : F64 -> F64 -> F64

# `1 - gamma-p a x`, accurate also where it is tiny.
special.gamma-q : F64 -> F64 -> F64

# The regularized incomplete beta function: the chance that a beta number with
# parameters `a` and `b` is at most `x`.
special.beta-inc : F64 -> F64 -> F64 -> F64

# The sine of `pi * x`. Whole numbers give a zero with the sign of `x`.
special.sin-pi : F64 -> F64

# The cosine of `pi * x`. Halves of odd numbers give zero.
special.cos-pi : F64 -> F64
```

## Probability distributions

`lib/dist.fwp`

Probability distributions: `import dist`.

A distribution is a value, checked when it is made, so `None` reports wrong
parameters and nothing later can fail:

    import dist
    import prng
    main = [
        dist.normal 100.0 15.0 | option.map (dist.cumulative 130.0) | echo,
        dist.poisson 3.0
        | option.map (fn d -> 7 | prng.seed | dist.sample d | .0)
        | echo,
    ] | ignore

Every distribution has the same functions, those of `Distribution`. All
values are F64, so one function serves them all: a Poisson sample is `3.0`,
and the probability of 2.5 events is zero.

| Function | Result |
|---|---|
| `d \| dist.density x` | probability density at `x`, or the probability of `x` for whole-number distributions |
| `d \| dist.cumulative x` | probability of at most `x` |
| `d \| dist.upper-tail x` | probability of more than `x`, accurate where it is tiny |
| `d \| dist.quantile p` | smallest value whose cumulative probability reaches `p` |
| `g \| dist.sample d` | a random value, and the next PRNG |

Results are the same on every platform.
[Accuracy limits](measurements/science-foundations.md) are tested.

```fwp
import dist

trait Distribution[D] =
    density : F64 -> D -> F64
    # The logarithm of `density`, which stays finite far from the center.
    ln-density : F64 -> D -> F64
    cumulative : F64 -> D -> F64
    upper-tail : F64 -> D -> F64
    # NaN unless `p` is from 0 to 1.
    quantile : F64 -> D -> F64
    # The mean and variance are NaN where they do not exist.
    mean : D -> F64
    variance : D -> F64
    sample : D -> prng.Prng -> (F64, prng.Prng)

# Every value from `low` to `high` equally likely.
Uniform = { low: F64, high: F64 }
dist.uniform : F64 -> F64 -> Option[Uniform]

# The normal distribution with a mean and a standard deviation.
Normal = { center: F64, deviation: F64 }
dist.normal : F64 -> F64 -> Option[Normal]

# Numbers whose logarithm is normal, with the mean and the standard deviation
# of that logarithm.
LogNormal = { center: F64, deviation: F64 }
dist.log-normal : F64 -> F64 -> Option[LogNormal]

# Waiting times between independent events that happen `rate` times per unit.
Exponential = { rate: F64 }
dist.exponential : F64 -> Option[Exponential]

# The gamma distribution: for a whole `shape`, the sum of that many
# exponential numbers with mean `scale`.
Gamma = { shape: F64, scale: F64 }
dist.gamma : F64 -> F64 -> Option[Gamma]

# The sum of the squares of `degrees` standard normal numbers.
dist.chi-squared : F64 -> Option[Gamma]

# The beta distribution on 0 to 1: with `a` successes and `b` failures seen,
# where an unknown probability may lie.
Beta = { a: F64, b: F64 }
dist.beta : F64 -> F64 -> Option[Beta]

# Student's t distribution, stretched by `scale` around `center`. Its tails
# are heavier than the normal ones, most of all for few `degrees` of freedom.
StudentT = { degrees: F64, center: F64, scale: F64 }
dist.student-t : F64 -> Option[StudentT]

# The Cauchy distribution: Student's t with one degree of freedom, so wide
# that it has no mean.
dist.cauchy : F64 -> F64 -> Option[StudentT]

# Lifetimes whose rate of failure changes as a power of age: `x / scale` to the
# power `shape` is exponential.
Weibull = { shape: F64, scale: F64 }
dist.weibull : F64 -> F64 -> Option[Weibull]

# 1 with probability `p`, otherwise 0.
Bernoulli = { p: F64 }
dist.bernoulli : F64 -> Option[Bernoulli]

# The number of successes in `trials` independent attempts that each succeed
# with probability `p`.
Binomial = { trials: F64, p: F64 }
dist.binomial : I64 -> F64 -> Option[Binomial]

# The number of failures before the first success, when each attempt succeeds
# with probability `p`.
Geometric = { p: F64 }
dist.geometric : F64 -> Option[Geometric]

# The number of events in one unit of time when `rate` are expected and they
# happen independently.
Poisson = { rate: F64 }
dist.poisson : F64 -> Option[Poisson]

# The number of failures before the success number `successes`, which need not
# be whole, when each attempt succeeds with probability `p`.
NegativeBinomial = { successes: F64, p: F64 }
dist.negative-binomial : F64 -> F64 -> Option[NegativeBinomial]

# The numbers from 0 with given chances. `sums` holds the running totals and
# `total` the last one.
Categorical = { weights: Array[F64], sums: Array[F64], total: F64 }

# `[1.0, 2.0, 1.0] | dist.categorical`: weights need not add up to 1, but must
# not be negative and must not all be zero.
dist.categorical : List[F64] -> Option[Categorical]
```

## Descriptive statistics

`lib/stats.fwp`

Descriptive statistics of arrays of F64 values: `import stats`.

    import stats
    main =
        [2.0, 4.0, 4.0, 5.0, 10.0]
        | array.from-list
        | fork (stats.mean | echo) (stats.median | echo)
        | ignore

| Function | Result |
|---|---|
| `xs \| stats.mean` | the average |
| `xs \| stats.sd` | the standard deviation of a sample, with divisor `n - 1` |
| `xs \| stats.quantile 0.9` | the value that nine tenths of the data do not exceed |
| `xs \| stats.summary` | count, mean, deviation, smallest and largest value together |
| `xs \| stats.correlation ys` | how closely two columns follow a line, from -1 to 1 |

`None` means that there are too few values. A NaN among the values makes the
result NaN. Rounding errors are carried along, so results stay accurate for
long arrays and for values that differ only in their last digits, and they
are the same on every platform.
[Accuracy limits](measurements/science-foundations.md) are tested.

```fwp
import stats

# The sum, almost as accurate as one rounding of the exact sum. No values give 0.
stats.sum : Array[F64] -> F64

# The average.
stats.mean : Array[F64] -> Option[F64]

# The variance estimated from a sample: squared distances from the mean,
# added and divided by `n - 1`. It needs two values.
stats.variance : Array[F64] -> Option[F64]

# The standard deviation of a sample, the square root of `variance`.
stats.sd : Array[F64] -> Option[F64]

# The variance when the values are everything there is: the divisor is `n`.
stats.population-variance : Array[F64] -> Option[F64]

# The square root of `population-variance`.
stats.population-sd : Array[F64] -> Option[F64]

# How uneven the two sides are: 0 for symmetric data, positive with a long
# upper tail. The average cube of the distance in standard deviations; NaN if
# all values are equal.
stats.skewness : Array[F64] -> Option[F64]

# How heavy the tails are, compared with 0 for a normal distribution. The
# average fourth power of the distance in standard deviations, minus 3; NaN if
# all values are equal.
stats.kurtosis : Array[F64] -> Option[F64]

# `xs | stats.covariance ys`: the average product of the distances of `x` and
# `y` from their means, with divisor `n - 1`. Different lengths are a trap.
stats.covariance : Array[F64] -> Array[F64] -> Option[F64]

# `xs | stats.correlation ys`: 1 when the points lie on a rising line, -1 on
# a falling one, near 0 without a linear relation (Pearson's coefficient). NaN
# if all values of a column are equal. Different lengths are a trap.
stats.correlation : Array[F64] -> Array[F64] -> Option[F64]

# What `summary` returns; `sd` is NaN for a single value.
Summary = { count: I64, mean: F64, sd: F64, smallest: F64, largest: F64 }

# Count, mean, standard deviation, smallest and largest value, faster than one
# by one.
stats.summary : Array[F64] -> Option[Summary]

# `quantile` for values already in ascending order, such as the result of
# `array.sort`. Sort once when you need several quantiles.
stats.quantile-sorted : F64 -> Array[F64] -> Option[F64]

# `xs | stats.quantile p`: the value at the share `p` of the sorted data, from
# 0 for the smallest to 1 for the largest. Between two values it is on the
# straight line that joins them. NaN unless `p` is from 0 to 1.
stats.quantile : F64 -> Array[F64] -> Option[F64]

# The middle value, or the average of the two middle ones.
stats.median : Array[F64] -> Option[F64]

# Bin `i` counts the values from `edges[i]` up to but excluding `edges[i + 1]`;
# the last bin includes its upper edge. Values outside are counted too.
Histogram = {
    edges: Array[F64],
    counts: Array[I64],
    below: I64,
    above: I64,
    nan: I64,
}

# `xs | stats.histogram low high bins`: how many values fall into each of
# `bins` equally wide intervals between `low` and `high`. No rounding moves a
# value into a neighboring bin. `None` unless `low` is below `high`, both are
# within 1e290 of zero, and `bins` is from 1 to 2^31.
stats.histogram : F64 -> F64 -> I64 -> Array[F64] -> Option[Histogram]
```

## Factorizations and equations

`lib/linear.fwp`

Matrix factorizations and solving equations: `import linear`.

    import linear
    main =
        let a = matrix [[4.0, 1.0], [1.0, 3.0]]
        in linear.lu a | match
            None -> "singular" | print
            Some factors -> vector [1.0, 2.0] | linear.solve factors | echo

| Function | Result |
|---|---|
| `a \| linear.lu` | the factors of a square matrix; `None` when a pivot is zero |
| `b \| linear.solve factors` | the vector `x` with `a x = b` |
| `factors \| linear.determinant` | the determinant of `a` |
| `factors \| linear.inverse` | the inverse of `a`; to solve equations, use `linear.solve` instead |
| `a \| linear.cholesky` | lower triangular `l` with `l lᵀ = a`; `None` when `a` is not positive definite |
| `a \| linear.qr` | the factors of any matrix by Householder reflections |
| `factors \| linear.orthogonal-triangular` | `(q, r)` with `q r = a`; `linear.orthogonal` and `linear.triangular` give one of them |
| `b \| linear.least-squares factors` | the `x` that makes `a x` nearest to `b`; `None` when columns of `a` depend on each other |
| `b \| linear.least-squares-svd tolerance a` | the shortest such `x`, also when columns depend on each other |
| `a \| linear.qr-pivoted` | `factors` like those of `linear.qr`, and the `order` of the columns; `linear.rank tolerance` counts the independent ones |
| `a \| linear.condition` | how much errors can grow when solving equations; `a \| linear.condition-estimate factors` is faster and approximate |
| `a \| linear.eigen-symmetric` | `values` in ascending order and `vectors`, one column each, of a symmetric matrix |
| `a \| linear.eigen` | `values` and `vectors`, one column each, of any square matrix; both have real parts `re` and imaginary parts `im` |
| `a \| linear.svd` | singular `values` in descending order, with the columns of `left` and `right` for them |

Factoring takes most of the work, so one `linear.lu` serves any number of
right sides. The functions accept F32, F64 and F128 elements, and give the same
bits on every platform. The functions for LU, Cholesky and plain QR also
accept `Dual` elements.
[Accuracy limits](measurements/linear-algebra.md) are tested.

```fwp
import linear

# The factors of a square matrix. `data` holds U on and above the diagonal and
# the multipliers of L below it. Row `i` of the factors was row `order[i]` of
# the matrix; `odd` tells whether that took an odd number of exchanges.
Lu[T, N] = { size: I64, data: Array[T], order: Array[I64], odd: Bool }

# Gaussian elimination with partial pivoting. `None` when a pivot is zero,
# which means that the matrix is singular.
linear.lu : Matrix[t, n, n] -> Option[Lu[t, n]] where real.Ordered[t]

# `b | linear.solve factors` is the `x` with `a x = b`, for the factors of `a`.
linear.solve : Lu[t, n] -> Vector[t, n] -> Vector[t, n] where real.Ordered[t]

# The inverse of the matrix that was factored. Its columns solve `a x = b` for
# the columns `b` of the identity; whole rows are eliminated at a time.
linear.inverse : Lu[t, n] -> Matrix[t, n, n] where real.Ordered[t]

# The determinant of the matrix that was factored. A matrix without factors
# has determinant zero.
linear.determinant : Lu[t, n] -> t where real.Ordered[t]

# The lower triangular `l` with `l lᵀ = a`, for a symmetric `a`; only its lower
# triangle is read. `None` when `a` is not positive definite.
linear.cholesky : Matrix[t, n, n] -> Option[Matrix[t, n, n]] where real.Ordered[t], Floating[t]

# The factors of an m by n matrix as reflections `x - s v (v · x)`, one for each
# column up to the smaller size. `data` holds R on and above the diagonal, the
# elements of each `v` below its first one, which is 1, and a last row for
# intermediate sums. `scales` holds each `s`; it is zero for a zero column.
Qr[T, M, N] = { rows: I64, cols: I64, data: Array[T], scales: Array[T] }

# Householder reflections: `a = q r` with orthogonal columns in `q`. It answers
# for every matrix. Read the factors with `linear.orthogonal-triangular`.
linear.qr : Matrix[t, m, n] -> Qr[t, m, n] where real.Ordered[t], Floating[t]

# The orthogonal columns: as many as the smaller size of the matrix.
linear.orthogonal : Qr[t, m, n] -> Matrix[t, m, _k] where real.Ordered[t]

# The upper triangular factor, with a row for each orthogonal column.
linear.triangular : Qr[t, m, n] -> Matrix[t, _k, n] where real.Ordered[t]

# Both factors, `(q, r)`, with sizes that agree: `q | matmul r` is the matrix.
linear.orthogonal-triangular : Qr[t, m, n] -> (Matrix[t, m, _k], Matrix[t, _k, n]) where real.Ordered[t]

# `b | linear.least-squares factors` is the `x` that makes `a x` nearest to `b`,
# for the factors of `a`. `None` when the columns of `a` are not independent.
linear.least-squares : Qr[t, m, n] -> Vector[t, m] -> Option[Vector[t, n]] where real.Ordered[t]

# Eigenvalues in ascending order. Column `j` of `vectors` belongs to value `j`;
# the columns have length 1 and are orthogonal.
EigenSymmetric[T, N] = { values: Vector[T, N], vectors: Matrix[T, N, N] }

# The eigenvalues and eigenvectors of a symmetric matrix. `None` when an element
# is infinite or NaN, or when the method does not converge.
linear.eigen-symmetric : Matrix[t, n, n] -> Option[EigenSymmetric[t, n]] where real.Real[t]

# The parts of an m by n matrix `a`, with `k` the smaller size: `values` in
# descending order, and orthogonal columns of length 1 in `left` and `right`.
# `a` is the sum of `values[j]` times column `j` of `left` times column `j` of
# `right` as a row.
Svd[T, M, K, N] = {
    left: Matrix[T, M, K],
    values: Vector[T, K],
    right: Matrix[T, N, K],
}

# The singular values and vectors of any matrix. `None` when an element is
# infinite or NaN, or when the method does not converge.
linear.svd : Matrix[t, m, n] -> Option[Svd[t, m, _k, n]] where real.Real[t]

# Eigenvalues of any square matrix, in no particular order, except that the two
# of a conjugate pair are neighbors. Column `j` of `vectors` belongs to value `j`
# and has length 1. The real parts are one vector or matrix, and the imaginary
# parts another.
Eigen[T, N] = {
    values: Complex[Vector[T, N]],
    vectors: Complex[Matrix[T, N, N]],
}

# The eigenvalues and eigenvectors of a square matrix. Both are complex, also
# when the numbers happen to be real. A matrix without `n` independent vectors
# gives some of them more than once. `None` when an element is infinite or NaN,
# or when the method does not converge.
linear.eigen : Matrix[t, n, n] -> Option[Eigen[t, n]] where real.Real[t]

# The factors of a matrix whose columns were put in another order: column `j` of
# their product was column `order[j]`. The diagonal of the triangle descends in
# size.
QrPivoted[T, M, N] = { factors: Qr[T, M, N], order: Array[I64] }

# Householder reflections that take the longest remaining column first. Read the
# factors with `linear.orthogonal-triangular`. It answers for every matrix; an
# infinity or a NaN in it makes the factors NaN.
linear.qr-pivoted : Matrix[t, m, n] -> QrPivoted[t, m, n] where real.Real[t]

# `factors | linear.rank tolerance` counts the independent columns: the diagonal
# elements of the triangle above `tolerance` times the first one.
linear.rank : t -> QrPivoted[t, m, n] -> I64 where real.Real[t]

# The largest singular value divided by the smallest: how many times larger a
# relative error can become when solving equations. It is infinite when columns
# or rows depend on each other. `None` when `linear.svd` gives `None`.
linear.condition : Matrix[t, m, n] -> Option[t] where real.Real[t]

# `a | linear.condition-estimate factors`, with the factors of `a`, estimates the
# condition number in the 1-norm: the largest sum of sizes in a column of `a`
# times that of its inverse. It is usually within a factor of 3 and needs far
# less work than `linear.condition`.
linear.condition-estimate : Lu[t, n] -> Matrix[t, n, n] -> t where real.Ordered[t]

# `b | linear.least-squares-svd tolerance a` is the shortest `x` that makes `a x`
# nearest to `b`, also when columns of `a` depend on each other. Singular values
# up to `tolerance` times the largest count as zero. `None` when `linear.svd`
# gives `None`.
linear.least-squares-svd : t -> Matrix[t, m, n] -> Vector[t, m] -> Option[Vector[t, n]] where real.Real[t]
```

## Fourier transforms

`lib/fourier.fwp`

Discrete Fourier transforms of any length: `import fourier`.

    import fourier
    main =
        vector [1.0, 0.0, -1.0, 0.0]
        | fourier.forward-real
        | .re
        | echo

A transform gives the frequencies in a signal. For `n` numbers `x`, number `k`
of the result is the sum of `x[j]` times `exp (-2πi j k / n)`.

| Function | Result |
|---|---|
| `x \| fourier.forward` | the transform of complex numbers |
| `y \| fourier.inverse` | the numbers whose transform is `y` |
| `x \| fourier.forward-real` | the first `n / 2 + 1` numbers of the transform of real numbers; the others mirror them |
| `y \| fourier.inverse-real n` | the `n` real numbers with that transform |
| `x \| fourier.convolve y` | the products of all pairs, added up by the sum of their positions |

Complex numbers are a `Complex` of two vectors, the real parts `re` and the
imaginary parts `im`. Elements are F32 or F64. Lengths whose only prime factors
are 2, 3, 5 and 7 are fastest; others take several times as long. The results
have the same bits on every platform.
[Accuracy limits](measurements/linear-algebra.md) are tested.

```fwp
import fourier

# Numbers with a transform. The angles are accurate to F64 only, and derivatives
# do not pass through, so there is no F128 or `Dual` version.
trait Real[T] : Field[T], FromFloat[T], Dup[T] = {}

# The transform of complex numbers.
fourier.forward : Complex[Vector[t, n]] -> Complex[Vector[t, n]] where Real[t]

# The numbers whose transform is `y`.
fourier.inverse : Complex[Vector[t, n]] -> Complex[Vector[t, n]] where Real[t]

# The first `n / 2 + 1` numbers of the transform of `n` real numbers. Number
# `n - k` is number `k` with the opposite imaginary part.
fourier.forward-real : Vector[t, n] -> Complex[Vector[t, _k]] where Real[t]

# `y | fourier.inverse-real n` is the signal of `n` real numbers whose transform
# starts with the `n / 2 + 1` numbers `y`.
fourier.inverse-real : I64 -> Complex[Vector[t, m]] -> Vector[t, _k] where Real[t]

# `x | fourier.convolve y`: number `k` is the sum of `x[i] * y[j]` over all `i`
# and `j` with `i + j = k`, as when multiplying polynomials. Without elements in
# `x` or `y` there are none in the result.
fourier.convolve : Vector[t, m] -> Vector[t, n] -> Vector[t, _k] where Real[t]
```

## Sparse matrices

`lib/sparse.fwp`

Matrices with few elements other than zero: `import sparse`.

    import sparse
    main =
        let rows = [0, 0, 1, 1] | array.from-list
        in let columns = [0, 1, 0, 1] | array.from-list
        in [4.0, 1.0, 1.0, 3.0]
            | array.from-list
            | sparse.from-entries 2 2 rows columns
            | match
                None -> "bad entries" | print
                Some a ->
                    vector [1.0, 2.0]
                    | sparse.cg 10 1e-12 sparse.plain a
                    | .x
                    | echo

| Function | Result |
|---|---|
| `values \| sparse.from-entries m n rows columns` | the `m` by `n` matrix with `values[i]` in row `rows[i]` and column `columns[i]`; entries for one place are added |
| `a \| sparse.apply x` | the vector `a x` |
| `a \| sparse.apply-on device x` | the same on several workers, for F64 |
| `a \| sparse.transpose` | the matrix with rows and columns exchanged |
| `a \| sparse.diagonal` | the elements of a square matrix with equal row and column |
| `a \| sparse.to-dense` | the same matrix with every element stored |
| `b \| sparse.cg steps tolerance preconditioner a` | an `x` with `a x` near `b`, for a symmetric positive definite `a` |
| `b \| sparse.gmres restart steps tolerance preconditioner a` | the same for any square `a`; it keeps up to `restart + 1` vectors |
| `a \| sparse.jacobi` | the preconditioner that divides by the diagonal; `None` when that has a zero |

A solver takes at most `steps` products with `a`, and stops once the size of
`b - a x` is at most `tolerance` times that of `b`. The result has the solution
`x`, the number of `steps`, that relative `residual`, and whether it `met` the
tolerance. The residual is computed from `x` itself at the end.

The solvers accept F32, F64 and F128 elements, products also `Dual` ones.
[Accuracy limits](measurements/linear-algebra.md) are tested.

```fwp
import sparse

# Compressed rows: the elements of row `i` are those from `starts[i]` up to
# `starts[i + 1]` in `values`, and `columns` has their columns in ascending order.
Sparse[T, M, N] = {
    rows: I64,
    cols: I64,
    starts: Array[I64],
    columns: Array[I64],
    values: Array[T],
}

# The `m` by `n` matrix with `values[i]` in row `rows[i]` and column `columns[i]`.
# Entries for one place are added from the left. `None` when the three arrays
# have different lengths, or an entry lies outside the matrix.
sparse.from-entries : I64 -> I64 -> Array[I64] -> Array[I64] -> Array[t] -> Option[Sparse[t, m, n]] where Ring[t], Dup[t]

# The matrix with rows and columns exchanged.
sparse.transpose : Sparse[t, m, n] -> Sparse[t, n, m] where Ring[t], Dup[t]

# The same matrix with every element stored.
sparse.to-dense : Sparse[t, m, n] -> Matrix[t, m, n] where Ring[t], Dup[t]

# The elements of a square matrix with equal row and column.
sparse.diagonal : Sparse[t, n, n] -> Vector[t, n] where Ring[t], Dup[t]

# `a | sparse.apply x` is the vector `a x`. Each row is added from the left.
sparse.apply : Vector[t, n] -> Sparse[t, m, n] -> Vector[t, m] where Ring[t], Dup[t]

# `a | sparse.apply-on device x` is `a | sparse.apply x` with the workers that
# `device` allows, for F64 only. Each takes whole rows, so their number changes no
# bit. A worker count outside 1 to 256 traps.
sparse.apply-on : Device -> Vector[F64, n] -> Sparse[F64, m, n] -> Vector[F64, m]

# What a solver found. `residual` is the size of `b - a x` divided by that of `b`.
Solution[T, N] = { x: Vector[T, N], steps: I64, residual: T, met: Bool }

# What the solvers divide each element of a residual by, to need fewer steps.
# Without `divisors` they leave it as it is.
Preconditioner[T, N] = { divisors: Array[T] }
sparse.plain : Preconditioner[t, n]

# Divide by the diagonal of `a`. `None` when that has a zero or a NaN.
sparse.jacobi : Sparse[t, n, n] -> Option[Preconditioner[t, n]] where real.Real[t]

# Conjugate gradients, for a symmetric positive definite `a`. They stop early
# when they notice that `a` is not positive definite.
sparse.cg : I64 -> t -> Preconditioner[t, n] -> Sparse[t, n, n] -> Vector[t, n] -> Solution[t, n] where real.Real[t]

# Generalized minimal residuals, for any square `a`. After `restart` steps it
# starts again from the solution so far, which limits the storage.
sparse.gmres : I64 -> I64 -> t -> Preconditioner[t, n] -> Sparse[t, n, n] -> Vector[t, n] -> Solution[t, n] where real.Real[t]
```

## Curves through points

`lib/interpolate.fwp`

Curves through given points: `import interpolate`.

    import interpolate
    main =
        let xs = [0.0, 1.0, 2.0, 4.0] | array.from-list
        in [0.0, 1.0, 4.0, 16.0]
            | array.from-list
            | interpolate.spline interpolate.NotAKnot xs
            | option.and-then (interpolate.at 3.0)
            | echo

| Function | Result |
|---|---|
| `ys \| interpolate.linear xs` | straight lines from point to point |
| `ys \| interpolate.spline end xs` | the smooth curve of cubics whose first and second derivatives have no jumps |
| `ys \| interpolate.monotone xs` | cubics that rise only where the points rise, and fall only where they fall |
| `curve \| interpolate.at x` | the curve's value at `x` |
| `curve \| interpolate.slope x` | its derivative at `x` |

Point `i` is at `xs[i]` and has the value `ys[i]`. The positions must ascend.
The first three functions give `None` when they do not, when one is an infinity
or a NaN, when the arrays have different lengths, or with fewer than two points.
The last two give `None` outside the points: a curve is never continued.

A spline needs one more condition at each end:

| End | Condition |
|---|---|
| `interpolate.Natural` | the curve is straight at its ends: no second derivative |
| `interpolate.Slopes a b` | the derivative is `a` at the first point and `b` at the last |
| `interpolate.NotAKnot` | the first two cubics are one, and the last two too; best for most smooth data |

Elements are F32, F64, F128 or `Dual` of them, so derivatives by the position
and by the data pass through. A curve goes through its points exactly.
[Accuracy limits](measurements/numerical-methods.md) are tested.

```fwp
import interpolate

# Between two points the curve follows from their values and slopes. Without
# `slopes` it is a straight line.
Curve[T] = { positions: Array[T], values: Array[T], slopes: Array[T] }

End[T] =
    | Natural
    | Slopes T T
    | NotAKnot

# The value of the curve at `x`.
interpolate.at : t -> Curve[t] -> Option[t] where real.Ordered[t]

# The derivative of the curve at `x`. Where two straight lines meet, it is that of
# the line to the right.
interpolate.slope : t -> Curve[t] -> Option[t] where real.Ordered[t]

# Straight lines from point to point.
interpolate.linear : Array[t] -> Array[t] -> Option[Curve[t]] where real.Ordered[t]

# The spline with condition `end` at both ends. With `NotAKnot`, two points give a
# straight line and three a parabola.
interpolate.spline : End[t] -> Array[t] -> Array[t] -> Option[Curve[t]] where real.Ordered[t]

# Fritsch and Carlson's curve. At a point where the data turns, its slope is zero.
interpolate.monotone : Array[t] -> Array[t] -> Option[Curve[t]] where real.Ordered[t]
```

## Integrals

`lib/integrate.fwp`

Integrals of functions and of equally spaced values: `import integrate`.

    import integrate
    main =
        (0.0, 3.0)
        | integrate.adaptive 1000 1e-10 (fn x -> x * x)
        | option.map .value
        | echo

| Function | Result |
|---|---|
| `(a, b) \| integrate.adaptive evaluations tolerance f` | the integral of `f` from `a` to `b` |
| `(a, b) \| integrate.endpoints evaluations tolerance f` | the same when `f` is infinite, or very steep, at `a` or `b` |
| `integrate.upwards a f` | a function whose integral from 0 to 1 is that of `f` from `a` to infinity |
| `integrate.everywhere f` | a function whose integral from 0 to 1 is that of `f` over all numbers |
| `ys \| integrate.samples h` | the integral over values that lie `h` apart |

The first two call `f` at most `evaluations` times, never at `a` or `b`. They stop
once the estimated error is at most `tolerance`, an absolute size. The result has
the `value`, the estimated `error`, the number of `evaluations`, and the
`outcome`: `real.Met`, or why the tolerance was not met. They give `None` when an
end is an infinity or a NaN, or when the tolerance is negative or a NaN.

Near an end other than 0, F64 numbers lie too far apart to come close to it. The
integral of `1 / sqrt (1 - x)` up to 1 is `Stalled` at an error of 1e-8, while that
of `1 / sqrt x` from 0 has 15 correct digits. Move such an end to 0.

The estimate can be wrong for a function with narrow peaks between the evaluated
positions. [Accuracy limits](measurements/numerical-methods.md) are tested.

```fwp
import integrate

Integral = { value: F64, error: F64, evaluations: I64, outcome: real.Outcome }

# The integral of `f` from `a` to `b`. The interval with the largest estimated error
# is halved until the errors together are small enough.
integrate.adaptive : I64 -> F64 -> (F64 -> F64) -> (F64, F64) -> Option[Integral]

# Tanh-sinh: with `x` a steep function of `t`, equal steps in `t` come closer to the
# ends than any power of the step. At `t`, `x` is a share `q / (1 + q)` of the interval
# away from its end, where `q = exp (-pi sinh t)`.
#
# `f` is not called at the ends themselves. What lies beyond the outermost position
# is estimated from its value there, and counts as an error.
integrate.endpoints : I64 -> F64 -> (F64 -> F64) -> (F64, F64) -> Option[Integral]

# The two divisions by `t` stay apart, because `t * t` can be too small for F64.
# With `x = a + (1 - t) / t`, `t` from 0 to 1 covers every `x` above `a`. `f` must
# approach 0 faster than `1 / x`.
integrate.upwards : F64 -> (F64 -> F64) -> F64 -> F64

# The same in both directions from 0.
integrate.everywhere : (F64 -> F64) -> F64 -> F64

# The integral over values `h` apart, exact for cubics from three values on. Simpson's
# rule needs an odd number of values; with an even one, the last four use his rule
# with weights 1, 3, 3, 1. Two values give a trapezium, fewer `None`.
integrate.samples : t -> Array[t] -> Option[t] where real.Real[t]
```

## Zeros of functions

`lib/root.fwp`

Where a function is zero: `import root`.

    import root
    main =
        (0.0, 2.0)
        | root.bracketed 100 1e-12 (fn x -> x * x - 2.0)
        | option.map .value
        | echo

| Function | Result |
|---|---|
| `(a, b) \| root.bracketed evaluations tolerance f` | a zero of `f` between `a` and `b` |
| `(a, b) \| root.newton evaluations tolerance f` | the same, with derivatives; `f` takes and gives a `Dual` |

Both need `f a` and `f b` to have different signs, and keep an interval in which
the sign changes. They stop once it is no longer than `tolerance`, or when `f`
gives exactly 0. They call `f` at most `evaluations` times, but always at `a` and
`b`. The result has the `value`, the `error`, which is the length of that interval,
the number of `evaluations`, and the `outcome`: `real.Met`, or why the tolerance
was not met. It is `None` when the signs are equal, or when the tolerance is
negative or a NaN.

At a pole such as that of `1 / x` the sign changes without a zero. There the values
grow, and the outcome is `real.Undefined`. A jump from one side of 0 to the other
is not noticed.

A value too small for the number type is 0, so a very flat function gives 0 around
its zero too. After an exact 0 both functions therefore try the positions as far
away as the tolerance. If `f` is 0 there as well, the outcome is `real.Stalled`, and
the `error` covers the whole interval that must hold the zero.

`newton` usually needs fewer calls; each also calculates the derivative. The
functions accept F32, F64 and F128.
[Accuracy limits](measurements/numerical-methods.md) are tested.

```fwp
import root

Root[T] = { value: T, error: T, evaluations: I64, outcome: real.Outcome }

# Brent's method: a step to where a curve through the last three points is zero, or
# to the middle when such steps do not shrink fast enough. `b` is the best position
# so far, and the zero lies between `b` and `c`. `a` is the previous `b`; `d` is the
# last step and `e` the one before.
root.bracketed : I64 -> t -> (t -> t) -> (t, t) -> Option[Root[t]] where real.Real[t]

# Newton's method, or the middle of the interval when its step leaves the interval or
# is more than half as long as the one before. The last steps go a little too far, so
# that the interval closes from both sides.
root.newton : I64 -> t -> (Dual[t] -> Dual[t]) -> (t, t) -> Option[Root[t]] where real.Real[t]
```

## Minima, curve fitting and systems of equations

`lib/optimize.fwp`

The smallest value of a function, curve fitting and systems of equations:
`import optimize`.

    import optimize
    main =
        vector [3.0, -4.0]
        | optimize.simplex 1000 1.0 1e-9 (vector.to-list | map (fn x -> x * x) | sum)
        | option.map .value
        | echo

| Function | Result |
|---|---|
| `(a, b) \| optimize.minimum evaluations tolerance f` | where `f` is smallest between `a` and `b`, without derivatives |
| `start \| optimize.bfgs evaluations tolerance f` | the same for several variables, from the gradient; keeps an `n` by `n` matrix |
| `start \| optimize.l-bfgs memory evaluations tolerance f` | the same for many variables; keeps `2 memory` vectors |
| `start \| optimize.simplex evaluations size tolerance f` | the same without derivatives, for few variables; first steps have length `size` |
| `start \| optimize.least-squares evaluations tolerance f` | where the squares of the values of `f` have the smallest sum |
| `start \| optimize.system evaluations tolerance f` | where every value of `f` is 0 |

`bfgs` and `l-bfgs` call `f` with `Rev` numbers and stop once no element of the
gradient is larger than `tolerance`. `least-squares` and `system` call it with
`Dual` numbers. The first stops once no parameter changes by more than the share
`tolerance` of itself, the second once no value is larger than `tolerance`.
`minimum` and `simplex` stop once the position is known to `tolerance`.

The result has the position, the `value` there, the number of `evaluations`, and the
`outcome`: `real.Met`, or why the tolerance was not met. For `least-squares` and
`system` the value is the size of all values together, the square root of the sum of
their squares, and an evaluation gives all derivatives. The result is `None` when
the tolerance is negative or a NaN, or when the start is not finite.

These methods find a minimum near the start, which need not be the smallest of all.
[Accuracy limits](measurements/numerical-methods.md) are tested.

```fwp
import optimize

Minimum = { at: F64, value: F64, evaluations: I64, outcome: real.Outcome }

# Brent's method: a step to the lowest point of a parabola through the three best
# positions, or a fixed share of the longer side when such steps do not shrink fast
# enough. At the end one call on each side shows whether the values there are higher
# by more than their rounding errors. If not, the outcome is `real.Stalled`.
optimize.minimum : I64 -> F64 -> (F64 -> F64) -> (F64, F64) -> Option[Minimum]

Optimum[N] = {
    x: Vector[F64, N],
    value: F64,
    evaluations: I64,
    outcome: real.Outcome,
}

# A position with the value and the gradient there.
Point = { x: Array[F64], value: F64, gradient: Array[F64] }

# The method of Broyden, Fletcher, Goldfarb and Shanno. The state is an estimate of
# the inverse of the matrix of second derivatives.
optimize.bfgs : I64 -> F64 -> (Vector[Rev[F64], n] -> Rev[F64]) -> Vector[F64, n] -> Option[Optimum[n]]

# The last steps and changes of the gradient, the latest first.
Pair = { s: Array[F64], y: Array[F64], product: F64 }

# BFGS from the last `memory` steps instead of a matrix. `memory` below 1 counts as 1.
optimize.l-bfgs : I64 -> I64 -> F64 -> (Vector[Rev[F64], n] -> Rev[F64]) -> Vector[F64, n] -> Option[Optimum[n]]

# Nelder and Mead's method: a figure with one corner more than there are variables
# moves its highest corner over, or towards, the middle of the others. The shares are
# those of Gao and Han, which depend on the number of variables.
optimize.simplex : I64 -> F64 -> F64 -> (Vector[F64, n] -> F64) -> Vector[F64, n] -> Option[Optimum[n]]

# The values of `f` at `x`, and the matrix of their derivatives: one row for each
# value and one column for each variable. Each variable takes one call of `f`.
optimize.jacobian : (Vector[Dual[t], n] -> Vector[Dual[t], m]) -> Vector[t, n] -> (Vector[t, m], Matrix[t, m, n]) where Ring[t], Dup[t]

# Levenberg and Marquardt's method: steps to the minimum of the linear approximation,
# kept short by a damping that grows until a step lowers the sum of squares.
#
# The first steps are almost not damped, so that they can leave a flat region.
optimize.least-squares : I64 -> F64 -> (Vector[Dual[F64], n] -> Vector[Dual[F64], m]) -> Vector[F64, n] -> Option[Optimum[n]]

# Newton's method for as many equations as variables. A step that does not lower the
# size of the values enough is shortened.
optimize.system : I64 -> F64 -> (Vector[Dual[F64], n] -> Vector[Dual[F64], n]) -> Vector[F64, n] -> Option[Optimum[n]]
```

## Differential equations

`lib/ode.fwp`

Solving ordinary differential equations: `import ode`.

    import ode
    import real
    cooling : (F64, Vector[F64, n]) -> Vector[F64, n]
    cooling = fn (time, { data }) ->
        data | array.map (fn x -> -0.5 * x) | vector.wrap
    main =
        vector [100.0]
        | ode.adaptive 1000 1e-9 cooling (array.from-list [0.0, 1.0, 2.0])
        | option.map .values
        | echo

| Function | Method |
|---|---|
| `start \| ode.adaptive steps tolerance f times` | steps of changing length, from an estimate of the error; for most problems |
| `start \| ode.stiff steps tolerance f times` | the same for stiff problems, where fast changes die out; `f` takes and gives `Dual` numbers |
| `(time, start) \| ode.rk4 steps h f` | `steps` steps of length `h` of the classic method of Runge and Kutta, without an estimate |
| `(x, v) \| ode.leapfrog steps h f` | the same for positions and velocities; the energy of an orbit does not drift |

`f (time, x)` gives the speed at which every element of `x` changes. For
`leapfrog`, `f x` gives the acceleration at the positions `x`.

`adaptive` and `stiff` start at the first of `times` and give the values at each of
them, one row for each. The times must rise or fall throughout. They take at most
`steps` steps, whose lengths do not depend on `times`, except for the last. The
estimated error of a step is at most `tolerance`, relative to elements larger than 1;
errors of many steps can add up. Between the ends of its steps, `stiff` is less
accurate. An element that stays far smaller than 1 but still matters needs a smaller
tolerance, or another unit.

The result has the number of `steps` and `evaluations` and the `outcome`: `real.Met`
at the last time, or why it stopped earlier. Then the rows end at the last time
reached. The result is `None` when the times are not in order or not finite, or when
the tolerance is negative or a NaN.

`rk4` and `leapfrog` also stop when a value is an infinity or a NaN, with the outcome
`real.Undefined`. `rk4` accepts F32, F64, F128 and `Dual`, `leapfrog` the first three.
[Accuracy limits](measurements/numerical-methods.md) are tested.

```fwp
import ode

Fixed[T, N] = { time: T, x: Vector[T, N], steps: I64, outcome: real.Outcome }

# Runge and Kutta's method of order 4. When a value is undefined, the result is that
# of the step before.
ode.rk4 : I64 -> t -> ((t, Vector[t, n]) -> Vector[t, n]) -> (t, Vector[t, n]) -> Fixed[t, n] where real.Ordered[t]

Orbit[T, N] = {
    x: Vector[T, N],
    v: Vector[T, N],
    steps: I64,
    outcome: real.Outcome,
}

# Half a step for the velocities, a step for the positions, and the other half. When a
# value is undefined, the result is that step's.
ode.leapfrog : I64 -> t -> (Vector[t, n] -> Vector[t, n]) -> (Vector[t, n], Vector[t, n]) -> Orbit[t, n] where real.Real[t]

Path[M, N] = {
    values: Matrix[F64, M, N],
    steps: I64,
    evaluations: I64,
    outcome: real.Outcome,
}

# The lengths follow the estimated error of this step and, a little, of the last one.
ode.adaptive : I64 -> F64 -> ((F64, Vector[F64, n]) -> Vector[F64, n]) -> Array[F64] -> Vector[F64, n] -> Option[Path[m, n]]

Stiff[N] = {
    time: F64,
    h: F64,
    y: Array[F64],
    slope: Array[F64],
    slopes: Matrix[F64, N, N],
    fresh: Bool,
    last: Option[(F64, Array[F64])],
    held: Bool,
    row: I64,
    values: Array[F64],
    steps: I64,
    evaluations: I64,
}

# `f` runs once for every variable to calculate the matrix of derivatives, which later
# steps keep while Newton's method converges quickly.
ode.stiff : I64 -> F64 -> ((Dual[F64], Vector[Dual[F64], n]) -> Vector[Dual[F64], n]) -> Array[F64] -> Vector[F64, n] -> Option[Path[m, n]]
```

## Hash maps

`lib/hash-map.fwp`

Maps that find a key by its hash: `import hash-map`.

    import hash-map
    main =
        ["b", "a", "b"]
        | fold (fn m -> fn word -> m | hash-map.change word (add 1) 0) hash-map.empty
        | hash-map.to-list
        | echo                          # [("b", 2), ("a", 1)]

| | `map`, always available | `hash-map` |
|---|---|---|
| Keys need | an order, `Ord` | `Hash` and `Eq` |
| Finding a key among n | about log n comparisons | a few steps on average |
| Adding or removing one | moves up to n others | a few steps on average |
| Order of `to-list` | ascending keys | the order in which keys were added |

Use `map` for a few hundred keys, or when sorted order matters. Changing a map
that something else still uses copies it first, as with every other value.

- Replacing a value keeps the key's place in the order. Removing a key and
  adding it again moves it to the end.
- A removed key and its value stay in memory until half of the stored entries
  are removed ones, or until `compact`.
- Compare maps with `same`. They have no `==`, because it would also compare the
  order of the keys. They cannot be shown or hashed; `to-list` can.
- Keys are equal when `==` and their hashes agree: 0.0 and -0.0 are two keys.
  A NaN equals nothing, so a key that contains one is never found.
- The hash has no secret. Somebody who chooses the keys can choose many with the
  same place, which makes every operation as slow as searching a list.

```fwp
import hash-map

# Entry `e` has its hash, key and value at position `e` of three arrays, in the
# order of adding. The hash of a removed entry is 0. `slots` has a power of two of
# places, and at least half of them are empty: a place has 0, or `e + 1`. The
# search for a key starts at the place that its hash gives and goes on to the next
# one until it finds the key or an empty place.
HashMap[K, V] = {
    slots: Array[I64],
    hashes: Array[U64],
    keys: Array[K],
    values: Array[V],
    removed: I64,
    # Always `None`. A type with a function has no `==`, `show` or `hash`, which
    # would all depend on the order of adding.
    sealed: Option[() -> ()],
}
hash-map.empty : HashMap[k, v]

# The same map without the memory of removed entries.
hash-map.compact : HashMap[k, v] -> HashMap[k, v]

# `m | change k f d` applies f to the value at k (or to d if absent). When nothing
# else uses the map, f is the only owner of the old value.
hash-map.change : k -> (v -> v ! e) -> v -> HashMap[k, v] -> HashMap[k, v] ! e where Hash[k], Eq[k]
hash-map.insert : k -> v -> HashMap[k, v] -> HashMap[k, v] where Hash[k], Eq[k]
hash-map.get : k -> HashMap[k, v] -> Option[v] where Hash[k], Eq[k]
hash-map.contains : k -> HashMap[k, v] -> Bool where Hash[k], Eq[k]
hash-map.remove : k -> HashMap[k, v] -> HashMap[k, v] where Hash[k], Eq[k]
hash-map.size : HashMap[k, v] -> I64
hash-map.keys : HashMap[k, v] -> List[k]
hash-map.values : HashMap[k, v] -> List[v]
hash-map.to-list : HashMap[k, v] -> List[(k, v)]

# A later pair replaces the value of an earlier one with the same key.
hash-map.from-list : List[(k, v)] -> HashMap[k, v] where Hash[k], Eq[k]
hash-map.map-values : (v -> w ! e) -> HashMap[k, v] -> HashMap[k, w] ! e

# Whether two maps have the same keys with the same values, in any order.
hash-map.same : HashMap[k, v] -> HashMap[k, v] -> Bool where Hash[k], Eq[k], Eq[v]
```

## Hash sets

`lib/hash-set.fwp`

Sets that find a value by its hash: `import hash-set`.

    import hash-set
    main =
        ["b", "a", "b"]
        | hash-set.from-list
        | hash-set.to-list
        | echo                          # ["b", "a"]

A set is a [hash map](#hash-maps) without values, with the same properties:
values need `Hash` and `Eq`, `to-list` gives them in the order of adding, and
sets are compared with `same`. The sorted `set` is always available.

| Function | Result |
|---|---|
| `a \| union b` | `a`, then the values only `b` has |
| `a \| intersect b` | the values of `a` that `b` has too |
| `a \| diff b` | the values of `a` that `b` does not have |

```fwp
import hash-set

HashSet[T] = hash-map.HashMap[T, ()]
hash-set.empty : HashSet[a]
hash-set.insert : a -> HashSet[a] -> HashSet[a] where Hash[a], Eq[a]
hash-set.remove : a -> HashSet[a] -> HashSet[a] where Hash[a], Eq[a]
hash-set.contains : a -> HashSet[a] -> Bool where Hash[a], Eq[a]
hash-set.size : HashSet[a] -> I64
hash-set.to-list : HashSet[a] -> List[a]
hash-set.from-list : List[a] -> HashSet[a] where Hash[a], Eq[a]
hash-set.union : HashSet[a] -> HashSet[a] -> HashSet[a] where Hash[a], Eq[a]
hash-set.intersect : HashSet[a] -> HashSet[a] -> HashSet[a] where Hash[a], Eq[a]
hash-set.diff : HashSet[a] -> HashSet[a] -> HashSet[a] where Hash[a], Eq[a]

# Whether two sets have the same values, in any order.
hash-set.same : HashSet[a] -> HashSet[a] -> Bool where Hash[a], Eq[a]
```

## Deques

`lib/deque.fwp`

Queues open at both ends: `import deque`.

    import deque
    main =
        [1, 2, 3]
        | deque.from-list
        | deque.push-back 4
        | deque.pop-front
        | option.map (fn (x, rest) -> (x, rest | deque.to-list))
        | echo                          # Some (1, [2, 3, 4])

| | List | `deque` |
|---|---|---|
| Adding or taking at the start | one step | a few steps on average |
| Adding or taking at the end | copies the list | a few steps on average |
| Element number n | n steps | one step |

Use `push-back` with `pop-front` for a queue, where the element added first
leaves first. Changing a deque that something else still uses copies it first,
as with every other value.
That includes a use in the `None` branch after `pop-front` or `pop-back`: write
`deque.empty` there instead of the old deque.

Compare deques with `same`. They have no `==` and cannot be shown or hashed,
because deques with the same elements may be stored differently; `to-list` can.

```fwp
import deque

# `front` has its first element last and `back` has its last element last, so that
# both ends of the deque are ends of an array. An empty side takes half of the
# other one before it gives an element: taking all of it would move everything
# again when the next element comes from the other end.
Deque[T] = {
    front: Array[T],
    back: Array[T],
    # Always `None`. A type with a function has no `==`, `show` or `hash`, which
    # would all depend on how the elements are divided.
    sealed: Option[() -> ()],
}
deque.empty : Deque[a]
deque.size : Deque[a] -> I64
deque.push-front : a -> Deque[a] -> Deque[a]
deque.push-back : a -> Deque[a] -> Deque[a]

# The first element and a deque with the others.
deque.pop-front : Deque[a] -> Option[(a, Deque[a])]

# The last element and a deque with the others.
deque.pop-back : Deque[a] -> Option[(a, Deque[a])]

# Element number `n`, counted from 0 at the front.
deque.nth : I64 -> Deque[a] -> Option[a]
deque.first : Deque[a] -> Option[a]
deque.last : Deque[a] -> Option[a]
deque.to-list : Deque[a] -> List[a]
deque.from-list : List[a] -> Deque[a]

# Whether two deques have the same elements in the same order.
deque.same : Deque[a] -> Deque[a] -> Bool where Eq[a]
```

## Priority queues

`lib/priority-queue.fwp`

Queues that give the smallest priority first: `import priority-queue`.

    import priority-queue
    main =
        [(3, "sleep"), (1, "wake"), (2, "work")]
        | priority-queue.from-list
        | priority-queue.to-list
        | echo                 # [(1, "wake"), (2, "work"), (3, "sleep")]

Each value has a priority, of any type with `Ord`. Adding a value and taking
the one with the smallest priority need about log n comparisons for n values. A
sorted `set` moves up to n others.

- For the largest priority first, use negative numbers.
- Values with equal priorities come out in a fixed order that is not specified.
  For the order of adding, use pairs of a priority and a number that grows.
- Changing a queue that something else still uses copies it first, as with
  every other value.
  That includes a use in the `None` branch after `pop`: write
  `priority-queue.empty` there instead of the old queue.
- Queues have no `==` and cannot be shown or hashed, because queues with the
  same values may be stored differently; `to-list` can.

```fwp
import priority-queue

# A binary heap. Value `i` has priority `i`, which is not larger than priorities
# `2i + 1` and `2i + 2`, so priority 0 is the smallest.
PriorityQueue[P, T] = {
    priorities: Array[P],
    values: Array[T],
    # Always `None`. A type with a function has no `==`, `show` or `hash`, which
    # would all depend on the order of adding.
    sealed: Option[() -> ()],
}
priority-queue.empty : PriorityQueue[p, a]
priority-queue.size : PriorityQueue[p, a] -> I64

# Larger priorities above the new place move down, until it is right.
priority-queue.push : p -> a -> PriorityQueue[p, a] -> PriorityQueue[p, a] where Ord[p]

# The smallest priority and its value.
priority-queue.peek : PriorityQueue[p, a] -> Option[(p, a)]

# The smallest priority with its value, and a queue with the others.
priority-queue.pop : PriorityQueue[p, a] -> Option[((p, a), PriorityQueue[p, a])] where Ord[p]
priority-queue.from-list : List[(p, a)] -> PriorityQueue[p, a] where Ord[p]

# Priorities and values, the smallest priority first.
priority-queue.to-list : PriorityQueue[p, a] -> List[(p, a)] where Ord[p]
```
