# Hash maps and sets: frozen contract

First part of milestone 13. This contract was written on 2027-01-01, before the library
module. A limit that is missed stays recorded as missed; it is not relaxed after seeing
results.

**Result (2027-01-01):** [one limit missed](hash-maps-2027-01-01/README.md), for 1,000
different I64 keys in one AMD64 session: 0.69 against 0.60. The requirement of the same
generated C is not met as written, because the compiler was repaired as well. All other
limits are met. The function called `update` below is `change`, because `update` is a
keyword. In the trial, the 8 ms for `map` came from one slow run; about 3 ms is usual.

## Why

`map` and `set` keep their keys in one sorted array. Finding a key takes a binary search,
and adding one moves every later key, so building a map takes time proportional to the
square of its size. A **hash map** calculates where a key belongs from the key itself.

| | `map` (sorted, stays) | Hash map (new) |
|---|---|---|
| Needs | `Ord` keys | `Hash` and `Eq` keys |
| Find | proportional to log n | constant on average |
| Add, replace or remove, with one owner | proportional to n | constant on average |
| The same with several owners | proportional to n: a copy | proportional to n: a copy |
| Order of `to-list` | ascending keys | the order in which keys were first added |

Both stay, because sorted order and quick lookup are different needs.

## Design

The module is written once, in fwp, on ordinary arrays. It adds no C code, no separate
interpreter version and no primitive ownership contract.

```text
slots    a power of two of places; each is empty or has the number of an entry
entries  hashes, keys and values, in the order of adding
find     hash → place → follow places until the key or an empty place
```

- Equal hashes are compared before keys, so text is rarely compared without need.
- At most half of the places are in use.
- The order never depends on hashes, so native programs, the interpreter and WebAssembly
  print the same.
- Two maps are equal when they have the same keys and values, in any order.
- Keys with many equal hashes make every operation slower, up to proportional to n. The
  hash has no secret seed: the documentation must say that it does not resist keys that
  are chosen to collide.

## Trial

A prototype with only `update`, on one Apple ARM64 computer, one run for each case, 100,000
updates. The limits below were set after seeing it.

| Different keys | `map`, I64 | Prototype, I64 | `map`, text | Prototype, text |
|---|---|---|---|---|
| 1,000 | 8 ms | 2 ms | 12 ms | 4 ms |
| 20,000 | 24 ms | 3 ms | 45 ms | 5 ms |
| 100,000 | 568 ms | 5 ms | 608 ms | 6 ms |

## Limits

Measured on Linux ARM64 and AMD64 with two identical copies of each program, 20 rounds
and two sessions. A comparison qualifies if the copies differ by at most 2%.

| Quantity | Limit |
|---|---|
| Counting 100,000 keys, 1,000 different, I64 and text | At most 0.60 times `map` |
| The same, 20,000 different | At most 0.30 times `map` |
| The same, 100,000 different | At most 0.05 times `map` |
| Time for each update, 1,000,000 against 10,000 different I64 keys | At most 8 times; the larger map no longer fits in the cache |
| Peak live heap bytes with 100,000 I64 keys and values | At most 3 times `map` |
| Collecting 100,000 values under one key with `update` and `array.push` | Time for each value at 100,000 at most 2 times that at 10,000: the function must receive the old value as its only owner |
| Programs that do not import the module | Same generated C |

C, Rust, Swift and Go peers count the same keys in their usual hash tables. They are
reported, without a limit.

## Correctness

- Random sequences of operations agree with `map` after sorting, in the interpreter and in
  native programs, with one and with several owners. Earlier copies keep their contents.
- Tests cover keys with equal hashes, removal followed by adding, growth, empty maps, and
  keys of type I64, text, tuple and list.
- After success, traps and cancellation no heap byte stays live.
- A deliberately wrong version that loses a place on removal must be detected.
- WebAssembly gives the same results.
- All nine production jobs and the documentation audit pass for the final commit.
