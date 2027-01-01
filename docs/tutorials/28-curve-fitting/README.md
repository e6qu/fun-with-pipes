# 28. Curve fitting

Read lessons 1–5 and 26 first. Lesson 26 fits a straight line, for which one solution of
some equations is enough. The numbers of most curves must be searched for. The module
`optimize` does that.

## Measurements and a curve

A cup of coffee cools down. Eight measurements:

| Minutes | 0 | 5 | 10 | 15 | 20 | 30 | 45 | 60 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Degrees | 90.2 | 74.6 | 62.7 | 53.6 | 46.2 | 36.5 | 27.9 | 24.0 |

Hot things cool quickly at first and slowly later, until they are as warm as the room:

    degrees = room + hotter × exp (-time / minutes)

Three numbers are unknown: the temperature of the `room`, how much `hotter` the coffee
is at the start, and the `minutes` in which that difference falls to about a third.

```fwp
# The room's degrees, how much hotter the coffee starts, and the minutes in which that
# difference falls to about a third.
coffee : List[Dual[F64]] -> F64 -> Dual[F64]
coffee = fn parameters -> fn time ->
    parameters | match
        Cons room (Cons hotter (Cons minutes others)) ->
            room + hotter * exp-of (dual.const (neg time) / minutes)
        other -> dual.const 0.0
```

The type `Dual[F64]` is a number that carries its derivative: how much it changes when an
unknown number changes. `+`, `*` and `/` calculate both. The search uses the derivatives
to decide where to look next, so nobody has to work them out by hand. Only `exp` needs a
definition here:

```fwp
# `special.exp` for numbers that carry a derivative. The derivative of exp is exp.
exp-of : Dual[F64] -> Dual[F64]
exp-of = fn { re, eps } -> let y = special.exp re in dual y (y * eps)
```

## Search

The search needs one number for each measurement: how far the curve misses it.

```fwp
# How far the curve is from each measurement.
misses : Vector[Dual[F64], n] -> Vector[Dual[F64], m]
misses = fn parameters ->
    let curve = parameters | vector.to-list | coffee
    in
        measured
        | map (fn (time, degrees) -> curve time - dual.const degrees)
        | array.from-list
        | vector.wrap
```

`optimize.least-squares` changes the three numbers until the squares of all misses add
up to the least.

| Argument | Here | Meaning |
|---|---|---|
| evaluations | `100` | give up after trying this many curves |
| tolerance | `1e-10` | stop when no number changes by more than this share of itself |
| function | `misses` | the distances to the measurements |
| start | `10`, `50`, `10` | a rough guess |

```fwp
show-fit : Option[optimize.Optimum[n]] -> () ! {IO}
show-fit = fn found ->
    found | match
        None -> line ["bad start or tolerance"]
        Some { x, value, evaluations, outcome } -> line [
            why outcome,
            "after",
            show evaluations,
            "evaluations:",
            x | vector.to-list | map (short | show) | join " ",
            "size of all misses:",
            value | short | show,
        ]
```

After 13 curves it finds a room of 20.56 degrees, coffee that starts 69.5 degrees hotter,
and 20.12 minutes. The misses of all eight measurements together have the size 0.42, the
square root of the sum of their squares. That is about 0.15 degrees for each one, so the
curve describes the coffee well.

## Look at the outcome

The program searches a second time with only 3 evaluations. The numbers look reasonable,
but they are not the answer yet, and the outcome says so:

```fwp
why : real.Outcome -> String
why = fn outcome ->
    outcome | match
        real.Met -> "found"
        real.Limit -> "too few evaluations"
        real.Stalled -> "no further progress"
        real.Undefined -> "not a number"
```

A search finds the best place near its start. Some curves have several such places. If
the misses stay large, try another start before you give up the curve.

## Which function to use

| Problem | Function |
|---|---|
| a curve through measurements | `optimize.least-squares` |
| the smallest value, with derivatives | `optimize.bfgs`; `optimize.l-bfgs` for hundreds of unknown numbers |
| the smallest value of a function without derivatives | `optimize.minimum` for one number, `optimize.simplex` for a few |
| where several functions are zero | `optimize.system` |
| where one function is zero | `root.bracketed` or `root.newton` |

[The tested limits](../../measurements/numerical-methods.md) list the accuracy of every
function.

## The complete program

From the repository root:

```sh
fwp run docs/tutorials/28-curve-fitting/main.fwp
```

Expected output:

```text
found after 13 evaluations: 20.56 69.5 20.12 size of all misses: 0.42
too few evaluations after 3 evaluations: 20.78 69.26 20.06 size of all misses: 0.5
```

[`main.fwp`](main.fwp):

```fwp
import optimize
import real
import special

# Two decimals are enough to read.
short : F64 -> F64
short = mul 100.0 | round | div 100.0

line : List[String] -> () ! {IO}
line = join " " | print

# Minutes, and the degrees of a cup of coffee.
measured : List[(F64, F64)]
measured = [
    (0.0, 90.2),
    (5.0, 74.6),
    (10.0, 62.7),
    (15.0, 53.6),
    (20.0, 46.2),
    (30.0, 36.5),
    (45.0, 27.9),
    (60.0, 24.0),
]

# `special.exp` for numbers that carry a derivative. The derivative of exp is exp.
exp-of : Dual[F64] -> Dual[F64]
exp-of = fn { re, eps } -> let y = special.exp re in dual y (y * eps)

# The room's degrees, how much hotter the coffee starts, and the minutes in which that
# difference falls to about a third.
coffee : List[Dual[F64]] -> F64 -> Dual[F64]
coffee = fn parameters -> fn time ->
    parameters | match
        Cons room (Cons hotter (Cons minutes others)) ->
            room + hotter * exp-of (dual.const (neg time) / minutes)
        other -> dual.const 0.0

# How far the curve is from each measurement.
misses : Vector[Dual[F64], n] -> Vector[Dual[F64], m]
misses = fn parameters ->
    let curve = parameters | vector.to-list | coffee
    in
        measured
        | map (fn (time, degrees) -> curve time - dual.const degrees)
        | array.from-list
        | vector.wrap

why : real.Outcome -> String
why = fn outcome ->
    outcome | match
        real.Met -> "found"
        real.Limit -> "too few evaluations"
        real.Stalled -> "no further progress"
        real.Undefined -> "not a number"

show-fit : Option[optimize.Optimum[n]] -> () ! {IO}
show-fit = fn found ->
    found | match
        None -> line ["bad start or tolerance"]
        Some { x, value, evaluations, outcome } -> line [
            why outcome,
            "after",
            show evaluations,
            "evaluations:",
            x | vector.to-list | map (short | show) | join " ",
            "size of all misses:",
            value | short | show,
        ]

main = [
    vector [10.0, 50.0, 10.0]
    | optimize.least-squares 100 1e-10 misses
    | show-fit,
    vector [10.0, 50.0, 10.0] | optimize.least-squares 3 1e-10 misses | show-fit,
] | ignore
```
