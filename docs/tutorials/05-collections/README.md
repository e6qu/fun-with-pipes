# 5. Collections and strings

Prerequisites: [lessons 1–4](../README.md), particularly `map`, tuples and
`Option`. A **collection** holds several values. A list keeps them in order;
a map associates keys with values; a set keeps distinct values. Arrays provide
indexed storage. Strings hold text, while byte strings hold raw bytes.

All are immutable values: operations return results without changing the
meaning of an earlier value. “Map” has two meanings here: `map f` transforms
list elements, while `Map[K, V]` is a key/value collection. Names such as
`map.get` operate on the latter.

## Following the text transformations

The sample splits a sentence into words. Its lines then:

- map each word to its length and add those lengths;
- count equal words with `frequencies`, then look up `"the"`; `Some 3` means
  the key exists with count three, while a missing key would produce `None`;
- keep distinct words with `unique`, sort them alphabetically, and take three;
- keep even integers (`rem 2` is the remainder after division by two), then
  multiply them by ten.

`format` replaces `{}` placeholders with values from a tuple or record. Other
useful text operations are `lines` (split at line endings), `split`/`join`,
`trim` (remove surrounding whitespace) and `replace`.

## Values produced on demand

An **iterator** supplies successive values when asked. The `iter.` functions
are **lazy**: they can describe a sequence without constructing its whole list.
`iter.iterate (mul 2)` starts from its input and repeatedly doubles it;
`iter.take 5` limits consumption; `iter.to-list` collects the five results.
The program therefore produces `[1, 2, 4, 8, 16]` without constructing an infinite
list. Some producers prepare a successor when stepped; this is not a guarantee
that every producer performs no lookahead.

`iterate 5 (mul 2)` instead describes a finite list of five values, including
the initial `1`. Adding `| last` asks for its final item: `Some 16`. `Some` means
an item exists; a count of zero would give `None`. For this numeric pipeline the
compiler can keep just the current value while doubling it four times. If the
program also uses the history list, that list must remain available. Ordinary
`last` walks a list without making a reversed copy.

The `score` function handles both possible results with `match`. For `Some 16`,
it binds `value` to 16 and returns 26. For an empty list, `last` gives `None`, so
`score` returns 0. The result is an ordinary integer; the `Some`/`None` choice
has been handled. `nth 0` similarly returns the first item, or `None` if absent.

### Follow one list through a pipe

```text
[1, 2, 3, 4, 5, 6]
  | filter (rem 2 | eq 0)  → [2, 4, 6]
  | map (mul 10)          → [20, 40, 60]
```

`filter` chooses elements; `map` changes each chosen element. Neither changes
the original list. For the iterator example, changing `iter.take 5` to
`iter.take 3` would collect `[1, 2, 4]`.

## List operations on other collections

Arrays, maps, sets and bytes have few functions of their own, because a list made from
them can use all those of lists. `array.to-list`, `map.to-list`, `map.keys`, `map.values`,
`set.to-list` and `bytes.to-list` make that list. [`prices.fwp`](prices.fwp) uses some:

```fwp
main =
    let prices = [("fig", 3), ("pear", 5), ("plum", 2)] | map.from-list
    in let more = [("fig", 1), ("kiwi", 4)] | map.from-list
    in [
        prices | map.values | sum | show,
        prices | map.keys | find (starts-with "p") | show,
        prices | map.filter (fn name -> fn price -> price > 2) | show,
        prices | map.merge-with add more | show,
        [4, 1, 3] | array.from-list | array.to-list | maximum | show,
        1
        | iter.count-from
        | iter.scan add 0
        | iter.take-while (lt 20)
        | iter.to-list
        | show,
    ] | each print
```

```console
$ fwp run prices.fwp
10
Some "pear"
map{"fig": 3, "pear": 5}
map{"fig": 4, "kiwi": 4, "pear": 5, "plum": 2}
Some 4
[0, 1, 3, 6, 10, 15]
```

When the list is used at once and only there, the compiler builds no list: its loop reads
the collection itself. So `prices | map.values | sum` needs no memory for the values. This
also holds with a `map` or `filter` between, and when `array.from-list` ends the pipe:

```text
written:  map.values → list [3, 5, 2] → sum → 10
runs as:  read 3, 5 and 2 from the map, adding each → 10
```

`map.filter` and `map.merge-with` make a new map in one pass over the sorted keys. For
`fig`, which both maps have, `map.merge-with add` adds 3 and 1. An iterator may be
endless, so it has its own functions, such as `iter.scan` and `iter.take-while`.

## Which map to choose

`map` and `set` keep their keys sorted. That is useful for printing and quick for
up to a few hundred keys, but each new key moves the ones after it. For many keys,
import [`hash-map`](../../stdlib.md#hash-maps) or
[`hash-set`](../../stdlib.md#hash-sets). They calculate a key's place from the key
itself, so that a large map takes about as long for each key as a small one.
[`counts.fwp`](counts.fwp) counts words:

```fwp
import hash-map

main =
    ["b", "a", "b"]
    | fold
        (fn m -> fn word -> m | hash-map.change word (add 1) 0)
        hash-map.empty
    | hash-map.to-list
    | echo
```

```console
$ fwp run counts.fwp
[("b", 2), ("a", 1)]
```

The result has the keys in the order in which they were added, not sorted.

## Queues

A list is quick only at its start. For work that waits in line, import
[`deque`](../../stdlib.md#deques): it adds and takes elements at both ends. When the
most urgent work comes first, import
[`priority-queue`](../../stdlib.md#priority-queues): it always gives the smallest
priority next.

```text
deque            1, 2, 3  | push-back 4  → 1, 2, 3, 4   | pop-front → 1 and the rest
priority-queue   (3, "sleep") (1, "wake") (2, "work")   | pop       → (1, "wake") and the rest
```

Taking an element can fail, because a queue may be empty. So `pop-front` and `pop`
give an `Option`: `None`, or `Some` with the element and a queue of the others.
[`queues.fwp`](queues.fwp) uses both:

```fwp
import deque
import priority-queue

# The first of the line goes to its end.
turn : deque.Deque[String] -> deque.Deque[String]
turn = deque.pop-front | match
    None -> deque.empty
    Some (first, others) -> others | deque.push-back first

main = [
    ["Ada", "Ben", "Cy"] | deque.from-list | turn | deque.to-list | echo,
    [(3, "sleep"), (1, "wake"), (2, "work")]
    | priority-queue.from-list
    | priority-queue.push 0 "alarm"
    | priority-queue.pop
    | option.map .0
    | echo,
] | ignore
```

```console
$ fwp run queues.fwp
["Ben", "Cy", "Ada"]
Some (0, "alarm")
```

## The program

[`main.fwp`](main.fwp):

```fwp
text = "the quick brown fox jumps over the lazy dog the end"

score : Option[I64] -> I64
score = match
    Some value -> value + 10
    None -> 0

main = [
    text | words | map string.length | sum | echo,
    text | words | frequencies | map.get "the" | echo,
    text | words | unique | sort | take 3 | echo,
    [1, 2, 3, 4, 5, 6] | filter (rem 2 | eq 0) | map (mul 10) | echo,
    1 | iter.iterate (mul 2) | iter.take 5 | iter.to-list | echo,
    1 | iterate 5 (mul 2) | last | echo,
    1 | iterate 5 (mul 2) | last | score | echo,
    [] | last | score | echo,
    ("apples", 12) | format "{}: {}" | print,
] | ignore
```

Run `fwp run docs/tutorials/05-collections/main.fwp`. Expected [`main.out`](main.out):

```
41
Some 3
["brown", "dog", "end"]
[20, 40, 60]
[1, 2, 4, 8, 16]
Some 16
26
0
apples: 12
```

See [lists](../../../lib/list.fwp), [strings](../../../lib/string.fwp),
[maps and sets](../../../lib/collections.fwp) and [iterators](../../../lib/iter.fwp)
for the complete set; each file ends with its tests, which
double as examples.

---

Previous: [Effects](../04-effects/README.md) · Next: [Tasks and channels](../06-tasks-and-channels/README.md) · [All tutorials](../README.md)
