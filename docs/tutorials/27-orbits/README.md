# 27. Orbits

Read lessons 1–5 and 26 first. A **differential equation** does not say where something
is. It says how fast it changes. The module `ode` finds the positions from that.

| Question | Function |
|---|---|
| Where is the planet at these times, to nine digits? | `ode.adaptive` |
| Does the orbit survive many years? | `ode.leapfrog` |
| What happens after exactly this many steps? | `ode.rk4` |

All results have the same bits on every platform.

## Write down what changes

A planet moves around a star at the origin. Four numbers describe it: its position
`x`, `y` and its velocity `u`, `v`.

    x, y  change with the velocity    u, v
    u, v  change with the pull        -x / r³, -y / r³       r = distance to the star

The units are chosen so that the star's pull at distance 1 is 1. A year is then 2π.

```fwp
# The pull of a star at the origin: towards it, and weaker with the squared distance.
pull : F64 -> F64 -> (F64, F64)
pull = fn x -> fn y ->
    let square = x * x + y * y
    in let cube = square * sqrt square
    in (neg x / cube, neg y / cube)
```

The function that a solver needs gets the time and the four numbers, and gives the speed
at which each of the numbers changes. This planet does not depend on the time.

```fwp
# How fast each of the four numbers x, y, u and v changes. The position changes with
# the velocity, and the velocity with the pull.
moving : (F64, Vector[F64, 4]) -> Vector[F64, 4]
moving = fn (time, { data }) ->
    let at = fn i -> data | array.get i | option.unwrap-or 0.0
    in let (a, b) = pull (at 0) (at 1)
    in vector [at 2, at 3, a, b]
```

It starts at its closest point, where it is fastest:

```fwp
# Its position x, y and its velocity u, v there.
start : Vector[F64, 4]
start = vector [0.5, 0.0, 0.0, sqrt 3.0]
```

## Ask for positions

`ode.adaptive` chooses its own steps. It estimates the error of each one, and takes
shorter steps where the planet turns quickly and longer ones where it is slow.

| Argument | Here | Meaning |
|---|---|---|
| steps | `1000` | give up after this many steps |
| tolerance | `1e-9` | the estimated error allowed in one step |
| function | `moving` | how fast everything changes |
| times | five quarters of a year | the first one belongs to the start |

```fwp
# Where the planet is after each quarter of a year.
quarters : F64 -> () ! {IO}
quarters = fn tolerance ->
    start
    | ode.adaptive
        1000
        tolerance
        moving
        (array.generate 5 (fn i -> int.to-float i * year / 4.0))
    | match
        None -> line ["bad times or tolerance"]
        Some { values, steps, outcome } -> [
            values
            | matrix.rows-of
            | each (fn row -> row | take 2 | map (short | show) | line),
            line ["steps:", show steps, "finished:", outcome | finished | show],
        ] | ignore
```

After half a year the planet is at its farthest point, three times as far from the star.
After a whole year it is back at the start. The result holds one row for each time.

Always look at `outcome`. It is `real.Met` when the last time was reached. When the
steps run out it is `real.Limit`, and the later rows are missing.

The errors of all steps together can be larger than the tolerance, and in an orbit they
grow with time. A tolerance ten times smaller shows how many digits to trust.

## Keep the energy

The energy of the planet never changes. Here it is -0.5, which gives a way to notice
wrong results without knowing the right ones.

```fwp
# Energy of motion and of position together. It is -0.5 and must stay the same.
energy : List[F64] -> F64
energy = fn numbers ->
    numbers | match
        Cons x (Cons y (Cons u (Cons v others))) ->
            (u * u + v * v) / 2.0 - 1.0 / sqrt (x * x + y * y)
        other -> 0.0
```

Two other methods take steps of a fixed length. `ode.rk4` is the classic method of Runge
and Kutta. It is accurate for a short time, but every step adds an error to the energy,
nearly always in the same direction. `ode.leapfrog` moves the position and the velocity
in turns. A single step is less accurate, but the errors of the energy cancel.

```fwp
# The energy after many years of 40 steps, by both methods with fixed steps.
drift : I64 -> () ! {IO}
drift = fn years ->
    let (steps, h) = (40 * years, year / 40.0)
    in let classic = (0.0, start) | ode.rk4 steps h moving
    in let { x, v } =
        (vector [0.5, 0.0], vector [0.0, sqrt 3.0])
        | ode.leapfrog steps h falling
    in line [
        show years,
        "years: rk4",
        classic | .x | vector.to-list | energy | short | show,
        "leapfrog",
        x | vector.to-list | append (vector.to-list v) | energy | short | show,
    ]
```

| Years | `ode.rk4` | `ode.leapfrog` |
|---:|---:|---:|
| 1 | -0.501 | -0.464 |
| 10 | -0.515 | -0.491 |
| 100 | -0.663 | -0.465 |

With only 40 steps a year, both are rough. After one year `ode.rk4` is much better. After
100 years its energy is wrong by a third: its planet has moved closer to the star.
The energy of `ode.leapfrog` still swings around the right value.

## Which function to use

| Problem | Function |
|---|---|
| most problems | `ode.adaptive` |
| some parts change a thousand times faster than the others and die out, as in chemical reactions | `ode.stiff`; its function takes `Dual` numbers |
| planets or springs over a very long time | `ode.leapfrog` |
| a fixed cost, or derivatives by the start or a parameter | `ode.rk4` |

When `ode.adaptive` needs far more steps than the picture of the solution suggests, try
`ode.stiff`. [The tested limits](../../measurements/numerical-methods.md) list the
accuracy of every function.

## The complete program

From the repository root:

```sh
fwp run docs/tutorials/27-orbits/main.fwp
```

Expected output:

```text
0.5 0.0
-0.935131 0.779741
-1.5 0.0
-0.935131 -0.779741
0.5 -0.0
steps: 125 finished: True
1 years: rk4 -0.501438 leapfrog -0.463997
10 years: rk4 -0.514795 leapfrog -0.490662
100 years: rk4 -0.662938 leapfrog -0.464592
```

[`main.fwp`](main.fwp):

```fwp
import ode
import real

# Six decimals are enough to read.
short : F64 -> F64
short = mul 1000000.0 | round | div 1000000.0

line : List[String] -> () ! {IO}
line = join " " | print

# The pull of a star at the origin: towards it, and weaker with the squared distance.
pull : F64 -> F64 -> (F64, F64)
pull = fn x -> fn y ->
    let square = x * x + y * y
    in let cube = square * sqrt square
    in (neg x / cube, neg y / cube)

# How fast each of the four numbers x, y, u and v changes. The position changes with
# the velocity, and the velocity with the pull.
moving : (F64, Vector[F64, 4]) -> Vector[F64, 4]
moving = fn (time, { data }) ->
    let at = fn i -> data | array.get i | option.unwrap-or 0.0
    in let (a, b) = pull (at 0) (at 1)
    in vector [at 2, at 3, a, b]

# The same for `ode.leapfrog`, which keeps positions and velocities apart.
falling : Vector[F64, 2] -> Vector[F64, 2]
falling = fn { data } ->
    let at = fn i -> data | array.get i | option.unwrap-or 0.0
    in let (a, b) = pull (at 0) (at 1)
    in vector [a, b]

# The planet starts at its closest point and is back after a year of 2 pi.
year : F64
year = 2.0 * 3.141592653589793

# Its position x, y and its velocity u, v there.
start : Vector[F64, 4]
start = vector [0.5, 0.0, 0.0, sqrt 3.0]

# Where the planet is after each quarter of a year.
quarters : F64 -> () ! {IO}
quarters = fn tolerance ->
    start
    | ode.adaptive
        1000
        tolerance
        moving
        (array.generate 5 (fn i -> int.to-float i * year / 4.0))
    | match
        None -> line ["bad times or tolerance"]
        Some { values, steps, outcome } -> [
            values
            | matrix.rows-of
            | each (fn row -> row | take 2 | map (short | show) | line),
            line ["steps:", show steps, "finished:", outcome | finished | show],
        ] | ignore

finished : real.Outcome -> Bool
finished = fn outcome ->
    outcome | match
        real.Met -> True
        other -> False

# Energy of motion and of position together. It is -0.5 and must stay the same.
energy : List[F64] -> F64
energy = fn numbers ->
    numbers | match
        Cons x (Cons y (Cons u (Cons v others))) ->
            (u * u + v * v) / 2.0 - 1.0 / sqrt (x * x + y * y)
        other -> 0.0

# The energy after many years of 40 steps, by both methods with fixed steps.
drift : I64 -> () ! {IO}
drift = fn years ->
    let (steps, h) = (40 * years, year / 40.0)
    in let classic = (0.0, start) | ode.rk4 steps h moving
    in let { x, v } =
        (vector [0.5, 0.0], vector [0.0, sqrt 3.0])
        | ode.leapfrog steps h falling
    in line [
        show years,
        "years: rk4",
        classic | .x | vector.to-list | energy | short | show,
        "leapfrog",
        x | vector.to-list | append (vector.to-list v) | energy | short | show,
    ]

main = [quarters 1e-9, [1, 10, 100] | each drift] | ignore
```
