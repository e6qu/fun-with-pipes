# 25. Monte Carlo simulation

Read lessons 1–5 first. A **Monte Carlo** simulation answers a question by running a
random experiment many times and counting. It helps when an exact formula is
unknown or too much work.

Three library modules cover the steps. Each is read only when a program imports it.

| Step | Module | Used here |
|---|---|---|
| Draw random numbers | `prng` | `prng.seed`, `prng.child`, `prng.f64` |
| Shape them | `dist` | `dist.gamma`, `dist.log-normal`, `dist.uniform` |
| Describe the results | `stats` | `stats.summary`, `stats.quantile`, `stats.histogram` |

## Random numbers are values

A PRNG (pseudorandom number generator) is an ordinary immutable value. Drawing
returns a pair: the number, and the PRNG to use next. Nothing is hidden, so the
same seed gives the same results on every run and every platform.

    seed 1 ──f64──> (0.89…, next PRNG) ──f64──> (0.71…, next PRNG) ──> …

## Estimate π

Throw points at the square from 0 to 1. A quarter circle with radius 1 covers π/4 of
it, so that share of the points lands inside. Scoring 4 for a hit makes the average
an estimate of π itself.

```fwp
import dist
import prng
import stats

# One random point of the unit square: 4 inside the quarter circle, else 0.
quarter-circle : prng.Prng -> F64
quarter-circle = fn before ->
    let (x, middle) = before | prng.f64
    in let (y, _) = middle | prng.f64
    in x * x + y * y < 1.0 | match
        True -> 4.0
        False -> 0.0
```

`simulate` repeats an experiment. `prng.child i` starts stream number `i`, whose
numbers are independent of the other streams. One run can therefore draw as many
numbers as it likes without changing the next run.

```fwp
# The results of `count` runs. Each run gets its own child stream.
simulate : I64 -> (prng.Prng -> F64) -> prng.Prng -> Array[F64]
simulate = fn count -> fn experiment -> fn state ->
    array.generate count (fn i ->
        state | prng.child (i | int.convert | option.unwrap-or 0) | experiment)
```

## How far off is it?

The average of random results is itself random. Its typical error is the standard
deviation of one result divided by the square root of the number of runs.
About 95 of 100 intervals of 1.96 such errors contain the exact value.

```fwp
# Three decimals are enough to read.
short : F64 -> F64
short = mul 1000.0 | round | div 1000.0

# The average of the results, and how far off it may be: about 95 of 100 such
# intervals contain the exact value.
estimate : Array[F64] -> String
estimate = fn results ->
    results | stats.summary | match
        None -> "no results"
        Some { count, mean, sd } ->
            let margin = 1.96 * sd / sqrt (int.to-float count)
            in [mean, margin] | map (short | show) | join " +- "
```

The program prints:

```
pi from 100 points: 3.2 +- 0.315
pi from 10000 points: 3.166 +- 0.032
pi from 1000000 points: 3.141 +- 0.003
```

A hundred times more points make the interval ten times narrower. That is the price
of the method: one more correct digit costs a hundred times more work.

## Plan a project

A project starts with a design, then two parts are built at the same time, then
testing follows. Nobody knows the exact days, only how likely each number is:

| Step | Distribution | Average |
|---|---|---|
| Design | gamma, shape 4 and scale 1.5: never negative, sometimes long | 6 days |
| Each part | log-normal: usually about a week, occasionally much longer | 8.4 days |
| Testing | uniform: anything from 2 to 5 days | 3.5 days |

A distribution with wrong parameters, such as a negative scale, is `None`. After
that check, sampling cannot fail.

```fwp
# Days for a project of three steps: design, then two parts built at the same
# time, then testing.
Project = { design: dist.Gamma, part: dist.LogNormal, testing: dist.Uniform }

project : () -> Option[Project]
project = fn _ ->
    dist.gamma 4.0 1.5
    | option.and-then (fn design ->
        dist.log-normal 2.0 0.5
        | option.and-then (fn part ->
            dist.uniform 2.0 5.0
            | option.map (fn testing ->
                Project { design = design, part = part, testing = testing })))
```

One run adds the days. The slower of the two parts decides when testing starts, so
`max` joins them.

```fwp
duration : Project -> prng.Prng -> F64
duration = fn { design, part, testing } -> fn start ->
    let (design-days, start) = start | dist.sample design
    in let (first-days, start) = start | dist.sample part
    in let (second-days, start) = start | dist.sample part
    in let (testing-days, _) = start | dist.sample testing
    in design-days + max first-days second-days + testing-days
```

Adding the averages of the table gives 17.9 days. The simulation shows a longer
average, because the slower of two parts takes longer than an average part. It also
gives what a single average cannot: how likely a late finish is.

```fwp
line : (String, String) -> () ! {IO}
line = fn (name, value) -> [name, value] | join ": " | print

plan : Project -> () ! {IO}
plan = fn project ->
    let days = 2 | prng.seed | simulate 20000 (duration project)
    in [
        ("average days", estimate days),
        ("half of the runs end within", quantile 0.5 days),
        ("nine of ten runs end within", quantile 0.9 days),
        ("runs of 0-10, 10-20, 20-30, 30-40, 40-50 days", bars days),
    ] | each line

quantile : F64 -> Array[F64] -> String
quantile =
    fn p -> stats.quantile p | option.map (short | show) | option.unwrap-or "?"

bars : Array[F64] -> String
bars =
    stats.histogram 0.0 50.0 5
    | option.map (.counts | array.to-list | show)
    | option.unwrap-or "?"

main =
    [100, 10000, 1000000]
    | each (fn count ->
        1
        | prng.seed
        | simulate count quarter-circle
        | estimate
        | (fn result -> (join " " ["pi from", show count, "points"], result))
        | line)
    | project
    | match
        None -> "invalid distribution" | print
        Some project -> plan project
```

```
average days: 20.176 +- 0.08
half of the runs end within: 19.342
nine of ten runs end within: 27.52
runs of 0-10, 10-20, 20-30, 30-40, 40-50 days: [104, 10946, 7799, 1026, 100]
```

A **quantile** is the value that a given share of the results do not exceed. A
**histogram** counts the results in intervals of equal width. The five counts add up to
19,975 of 20,000 runs: the other 25 took longer than 50 days.

## Accuracy

- The mean, the deviation and the quantiles carry their rounding errors along; the
  simulation's own randomness is by far the larger error.
- [The tested limits](../../measurements/science-foundations.md) list the accuracy of
  each function and the statistical checks of the samplers.
- `prng` numbers are predictable by design. Never use them for passwords or keys.

## The complete program

From the repository root:

```sh
fwp run docs/tutorials/25-monte-carlo/main.fwp
```

Expected output:

```text
pi from 100 points: 3.2 +- 0.315
pi from 10000 points: 3.166 +- 0.032
pi from 1000000 points: 3.141 +- 0.003
average days: 20.176 +- 0.08
half of the runs end within: 19.342
nine of ten runs end within: 27.52
runs of 0-10, 10-20, 20-30, 30-40, 40-50 days: [104, 10946, 7799, 1026, 100]
```

Change the seed to see how much the estimates move. [`main.fwp`](main.fwp):

```fwp
import dist
import prng
import stats

# One random point of the unit square: 4 inside the quarter circle, else 0.
quarter-circle : prng.Prng -> F64
quarter-circle = fn before ->
    let (x, middle) = before | prng.f64
    in let (y, _) = middle | prng.f64
    in x * x + y * y < 1.0 | match
        True -> 4.0
        False -> 0.0

# The results of `count` runs. Each run gets its own child stream.
simulate : I64 -> (prng.Prng -> F64) -> prng.Prng -> Array[F64]
simulate = fn count -> fn experiment -> fn state ->
    array.generate count (fn i ->
        state | prng.child (i | int.convert | option.unwrap-or 0) | experiment)

# Three decimals are enough to read.
short : F64 -> F64
short = mul 1000.0 | round | div 1000.0

# The average of the results, and how far off it may be: about 95 of 100 such
# intervals contain the exact value.
estimate : Array[F64] -> String
estimate = fn results ->
    results | stats.summary | match
        None -> "no results"
        Some { count, mean, sd } ->
            let margin = 1.96 * sd / sqrt (int.to-float count)
            in [mean, margin] | map (short | show) | join " +- "

# Days for a project of three steps: design, then two parts built at the same
# time, then testing.
Project = { design: dist.Gamma, part: dist.LogNormal, testing: dist.Uniform }

project : () -> Option[Project]
project = fn _ ->
    dist.gamma 4.0 1.5
    | option.and-then (fn design ->
        dist.log-normal 2.0 0.5
        | option.and-then (fn part ->
            dist.uniform 2.0 5.0
            | option.map (fn testing ->
                Project { design = design, part = part, testing = testing })))

duration : Project -> prng.Prng -> F64
duration = fn { design, part, testing } -> fn start ->
    let (design-days, start) = start | dist.sample design
    in let (first-days, start) = start | dist.sample part
    in let (second-days, start) = start | dist.sample part
    in let (testing-days, _) = start | dist.sample testing
    in design-days + max first-days second-days + testing-days

line : (String, String) -> () ! {IO}
line = fn (name, value) -> [name, value] | join ": " | print

plan : Project -> () ! {IO}
plan = fn project ->
    let days = 2 | prng.seed | simulate 20000 (duration project)
    in [
        ("average days", estimate days),
        ("half of the runs end within", quantile 0.5 days),
        ("nine of ten runs end within", quantile 0.9 days),
        ("runs of 0-10, 10-20, 20-30, 30-40, 40-50 days", bars days),
    ] | each line

quantile : F64 -> Array[F64] -> String
quantile =
    fn p -> stats.quantile p | option.map (short | show) | option.unwrap-or "?"

bars : Array[F64] -> String
bars =
    stats.histogram 0.0 50.0 5
    | option.map (.counts | array.to-list | show)
    | option.unwrap-or "?"

main =
    [100, 10000, 1000000]
    | each (fn count ->
        1
        | prng.seed
        | simulate count quarter-circle
        | estimate
        | (fn result -> (join " " ["pi from", show count, "points"], result))
        | line)
    | project
    | match
        None -> "invalid distribution" | print
        Some project -> plan project
```
