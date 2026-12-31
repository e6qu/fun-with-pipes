# 26. Linear algebra

Read lessons 1–5 and 12 first. **Linear algebra** answers questions about many unknown
numbers at once, as long as they are only added up and multiplied by known numbers.

Three library modules cover this lesson. Each is read only when a program imports it.

| Question | Module | Used here |
|---|---|---|
| Which numbers satisfy these equations? | `linear` | `linear.lu`, `linear.solve` |
| Which line is nearest to these points? | `linear` | `linear.qr`, `linear.least-squares` |
| How does this object swing? | `linear` | `linear.eigen-symmetric` |
| Which waves are in this signal? | `fourier` | `fourier.forward-real` |
| What if there are a thousand unknowns? | `sparse` | `sparse.from-entries`, `sparse.cg` |

All results have the same bits on every platform.

## Solve equations

2 apples and 1 pear cost 5; 1 apple and 3 pears cost 10. Each equation becomes a row
of a matrix, and the totals become a vector:

    2 apple + 1 pear =  5        [ 2 1 ]   [ apple ]   [  5 ]
    1 apple + 3 pear = 10        [ 1 3 ] × [ pear  ] = [ 10 ]

`linear.lu` splits the matrix into factors, which is most of the work. The factors
then solve any number of right sides. Equations that contradict or repeat each other
have no factors, so the result is an `Option`.

```fwp
# 2 apples and 1 pear cost 5; 1 apple and 3 pears cost 10.
prices : () -> String
prices = fn _ ->
    matrix [[2.0, 1.0], [1.0, 3.0]]
    | linear.lu
    | match
        None -> "no single answer"
        Some factors ->
            vector [5.0, 10.0] | linear.solve factors | numbers
```

An apple costs 1 and a pear costs 3.

## Fit a line

Five measurements give five equations, but a line has only two unknowns: its start
and its slope. No line passes through all points. **Least squares** picks the line
whose squared distances to the points add up to the least.

| Time | 0 | 1 | 2 | 3 | 4 |
|---|---:|---:|---:|---:|---:|
| Measured | 1.1 | 2.9 | 5.2 | 6.8 | 9.0 |

Each row of the matrix is `1` and the time, because a point is
`start × 1 + slope × time`.

```fwp
# The start and the slope of the straight line nearest to five measurements.
fitted : () -> String
fitted = fn _ ->
    let factors =
        matrix [[1.0, 0.0], [1.0, 1.0], [1.0, 2.0], [1.0, 3.0], [1.0, 4.0]]
        | linear.qr
    in
        vector [1.1, 2.9, 5.2, 6.8, 9.0]
        | linear.least-squares factors
        | option.map numbers
        | option.unwrap-or "no single answer"
```

The line starts at 1.06 and rises by 1.97 for each unit of time.

## Find how something swings

Two equal masses sit in a row between three equal springs. They have two simple ways
to swing: both in the same direction, or against each other. The **eigenvalues** of the
matrix of the springs are the squared speeds of these ways.

```fwp
# Two equal masses in a row, joined by three equal springs.
swings : () -> String
swings = fn _ ->
    matrix [[2.0, -1.0], [-1.0, 2.0]]
    | linear.eigen-symmetric
    | option.map (.values | numbers)
    | option.unwrap-or "no answer"
```

The result is 1 and 3. Swinging against each other is √3 ≈ 1.7 times faster,
because it also squeezes the spring in the middle. The `vectors` of the same result
tell how far each mass moves.

## Find the waves in a signal

A **Fourier transform** splits a signal into waves. This one has two:

```fwp
# `size` samples of two waves: 3 turns of height 2, and 10 turns of height 1.
waves : I64 -> Vector[F64, n]
waves = fn size ->
    let turns = fn count -> fn i ->
        special.cos-pi (2.0 * int.to-float (count * i) / int.to-float size)
    in
        array.generate size (fn i -> 2.0 * turns 3 i + turns 10 i)
        | vector.wrap
```

Number `k` of the transform belongs to the wave with `k` turns. Its size, times 2 and
divided by the number of samples, is the height of that wave.

```fwp
# The number of turns and the height of every wave that is high enough to matter.
heights : I64 -> String
heights = fn size ->
    let { re, im } = size | waves | fourier.forward-real
    in
        array.zip-with
            (fn x -> fn y -> 2.0 * sqrt (x * x + y * y) / int.to-float size)
            (re | .data)
            (im | .data)
        | array.to-list
        | enumerate
        | filter (fn (_, height) -> height > 0.5)
        | map (fn (turns, height) ->
            [show turns, "turns of height", height | short | show] | join " ")
        | join ", "
```

The program finds both waves again: 3 turns of height 2, and 10 turns of height 1.

## Solve a large system

A metal rod is held at 0 degrees at one end and at 100 at the other. How warm is it
in between? Each point is as warm as the average of its two neighbors.

With 999 points that is a matrix of 998,001 elements, nearly all of them zero. A
**sparse** matrix stores only the others. `sparse.from-entries` takes the row, the
column and the value of each one.

```fwp
# Each point of a rod is as warm as the average of its neighbors: twice its own
# temperature minus both others is zero. Row `i` has up to three elements.
rod : I64 -> Option[sparse.Sparse[F64, n, n]]
rod = fn points ->
    let count = 3 * points - 2
    in let row = fn k -> (k + 1) / 3
    in let column = fn k -> row k + (k + 1) % 3 - 1
    in
        array.generate count (fn k ->
            row k == column k | match
                True -> 2.0
                False -> -1.0)
        | sparse.from-entries
            points
            points
            (array.generate count row)
            (array.generate count column)
```

`sparse.cg`, the method of conjugate gradients, never changes the matrix. It only
multiplies with it, and improves an answer step by step. It needs a symmetric matrix
like this one, whose eigenvalues are all positive; `sparse.gmres` accepts others.

| Argument | Here | Meaning |
|---|---|---|
| steps | `2 * points` | give up after this many products |
| tolerance | `1e-10` | stop when the remaining error in the equations is this small, compared with the right side |
| preconditioner | `sparse.plain` | none; `sparse.jacobi` helps when the diagonal elements differ much |

```fwp
# One end is held at 0 degrees and the other one at 100.
heated : I64 -> List[(String, String)]
heated = fn points ->
    rod points | match
        None -> [("rod", "bad entries")]
        Some a ->
            let ends =
                array.generate points (fn i ->
                    i == points - 1 | match
                        True -> 100.0
                        False -> 0.0)
                | vector.wrap
            in let { x, steps, met } =
                ends | sparse.cg (2 * points) 1e-10 sparse.plain a
            in let middle = x | .data | array.get (points / 2)
            in [
                ("elements stored", a | .values | array.length | show),
                ("elements of the full matrix", show (points * points)),
                ("solved", show met),
                ("steps", show steps),
                (
                    "degrees in the middle",
                    middle | option.map (short | show) | option.unwrap-or "?",
                ),
            ]
```

The middle has 50 degrees, exactly between both ends. Always look at `met`: when the
steps run out, the solver still returns its last `x`, and `met` is `False`.

## Which function to use

| Matrix | Function |
|---|---|
| square, up to some thousand rows | `linear.lu` |
| symmetric with positive eigenvalues | `linear.cholesky` |
| more equations than unknowns | `linear.qr`; `linear.least-squares-svd` if some unknowns depend on each other |
| mostly zeros | `sparse.cg` or `sparse.gmres` |

`linear.condition` tells how much a small error in the input can grow in the answer.
[The tested limits](../../measurements/linear-algebra.md) list the accuracy of every
function. The [numerics guide](../../numerics.md) describes the others.

## The complete program

From the repository root:

```sh
fwp run docs/tutorials/26-linear-algebra/main.fwp
```

Expected output:

```text
apple and pear: 1.0 3.0
start and slope: 1.06 1.97
squared speeds of swinging: 1.0 3.0
waves: 3 turns of height 2.0, 10 turns of height 1.0
elements stored: 2995
elements of the full matrix: 998001
solved: True
steps: 999
degrees in the middle: 50.0
```

[`main.fwp`](main.fwp):

```fwp
import fourier
import linear
import sparse
import special

# Three decimals are enough to read.
short : F64 -> F64
short = mul 1000.0 | round | div 1000.0

numbers : Vector[F64, n] -> String
numbers = .data | array.to-list | map (short | show) | join " "

line : (String, String) -> () ! {IO}
line = fn (name, value) -> [name, value] | join ": " | print

# 2 apples and 1 pear cost 5; 1 apple and 3 pears cost 10.
prices : () -> String
prices = fn _ ->
    matrix [[2.0, 1.0], [1.0, 3.0]]
    | linear.lu
    | match
        None -> "no single answer"
        Some factors ->
            vector [5.0, 10.0] | linear.solve factors | numbers

# The start and the slope of the straight line nearest to five measurements.
fitted : () -> String
fitted = fn _ ->
    let factors =
        matrix [[1.0, 0.0], [1.0, 1.0], [1.0, 2.0], [1.0, 3.0], [1.0, 4.0]]
        | linear.qr
    in
        vector [1.1, 2.9, 5.2, 6.8, 9.0]
        | linear.least-squares factors
        | option.map numbers
        | option.unwrap-or "no single answer"

# Two equal masses in a row, joined by three equal springs.
swings : () -> String
swings = fn _ ->
    matrix [[2.0, -1.0], [-1.0, 2.0]]
    | linear.eigen-symmetric
    | option.map (.values | numbers)
    | option.unwrap-or "no answer"

# `size` samples of two waves: 3 turns of height 2, and 10 turns of height 1.
waves : I64 -> Vector[F64, n]
waves = fn size ->
    let turns = fn count -> fn i ->
        special.cos-pi (2.0 * int.to-float (count * i) / int.to-float size)
    in
        array.generate size (fn i -> 2.0 * turns 3 i + turns 10 i)
        | vector.wrap

# The number of turns and the height of every wave that is high enough to matter.
heights : I64 -> String
heights = fn size ->
    let { re, im } = size | waves | fourier.forward-real
    in
        array.zip-with
            (fn x -> fn y -> 2.0 * sqrt (x * x + y * y) / int.to-float size)
            (re | .data)
            (im | .data)
        | array.to-list
        | enumerate
        | filter (fn (_, height) -> height > 0.5)
        | map (fn (turns, height) ->
            [show turns, "turns of height", height | short | show] | join " ")
        | join ", "

# Each point of a rod is as warm as the average of its neighbors: twice its own
# temperature minus both others is zero. Row `i` has up to three elements.
rod : I64 -> Option[sparse.Sparse[F64, n, n]]
rod = fn points ->
    let count = 3 * points - 2
    in let row = fn k -> (k + 1) / 3
    in let column = fn k -> row k + (k + 1) % 3 - 1
    in
        array.generate count (fn k ->
            row k == column k | match
                True -> 2.0
                False -> -1.0)
        | sparse.from-entries
            points
            points
            (array.generate count row)
            (array.generate count column)

# One end is held at 0 degrees and the other one at 100.
heated : I64 -> List[(String, String)]
heated = fn points ->
    rod points | match
        None -> [("rod", "bad entries")]
        Some a ->
            let ends =
                array.generate points (fn i ->
                    i == points - 1 | match
                        True -> 100.0
                        False -> 0.0)
                | vector.wrap
            in let { x, steps, met } =
                ends | sparse.cg (2 * points) 1e-10 sparse.plain a
            in let middle = x | .data | array.get (points / 2)
            in [
                ("elements stored", a | .values | array.length | show),
                ("elements of the full matrix", show (points * points)),
                ("solved", show met),
                ("steps", show steps),
                (
                    "degrees in the middle",
                    middle | option.map (short | show) | option.unwrap-or "?",
                ),
            ]

main =
    [
        ("apple and pear", prices ()),
        ("start and slope", fitted ()),
        ("squared speeds of swinging", swings ()),
        ("waves", heights 64),
    ]
    | append (heated 999)
    | each line
```
