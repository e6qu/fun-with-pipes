# Deque and priority queue: frozen contract

Second part of milestone 13. This contract was written on 2027-01-02, after a trial and
before the library modules. A limit that is missed stays recorded as missed; it is not
relaxed after seeing results.

## Why

A list is quick only at its start: adding at the end copies it. A sorted `set` moves every
later element when one is added or removed. Two common needs therefore take time
proportional to the number of elements held:

| Need | Today | New module |
|---|---|---|
| Take the oldest element, add a new one | `append` to a list: proportional to n | `deque`: constant on average, at both ends |
| Take the smallest element, add a new one | a sorted `set`: proportional to n | `priority-queue`: proportional to log n |

A **deque** is a double-ended queue. A **priority queue** always gives the element with the
smallest priority next.

## Design

Both modules are written once, in fwp, on ordinary arrays.

```text
deque           front: first element last   back: last element last
                an empty side takes half of the other one before it gives an element
priority queue  a binary heap: element i is not larger than elements 2i + 1 and 2i + 2
```

- **One new primitive,** `array.truncate n`, keeps the first `n` elements. It shortens an
  array in place when nothing else holds it, and copies a shared one. `array.slice` cannot
  do this: it always makes a view or a copy.
- Removed elements are released at once; no placeholder values are stored.
- A deque takes half, not all, of the other side. Taking elements from both ends in turn
  then also takes constant time on average.
- Two deques with the same elements can be divided differently, so `==`, `show` and `hash`
  are compile errors, as for hash maps. `same` compares deques.
- Elements with equal priorities come out in an unspecified but fixed order, equal in the
  interpreter, native programs and WebAssembly. A pair of priority and number gives the
  order of adding.

## Trial

Prototypes on one Apple ARM64 computer, one run, I64 elements. A step takes one element
and adds one.

| Workload | Elements held | Today | Prototype | C |
|---|---:|---:|---:|---:|
| Queue | 10 | 119 ns | 33 ns | |
| | 1,000 | 8,369 ns | 23 ns | |
| | 1,000,000 | | 30 ns | |
| Take from both ends until empty | 1,000,000 | | 28 ns | |
| Priority queue | 1,000 | 7,033 ns | 65 ns | 26 ns |
| | 1,000,000 | | 177 ns | 76 ns |

The queue prototype requests 64 bytes for each step. That misses the limit below.

## Limits

Measured on Linux ARM64 and AMD64 with two identical copies of each program, 20 rounds
and two sessions. A comparison qualifies if the copies differ by at most 2%.

| Quantity | Limit |
|---|---|
| Queue step with 10 elements held | At most 0.50 times a list |
| The same, 1,000 held | At most 0.01 times a list |
| Queue step, 1,000,000 against 1,000 held | At most 3 times |
| Taking from both ends in turn, for each element, 1,000,000 against 10,000 | At most 3 times |
| Priority queue step with 1,000 held | At most 0.03 times a sorted `set` |
| The same, 1,000,000 against 1,000 held | At most 8 times; the larger heap no longer fits in the cache |
| Heap bytes requested for each step, with a constant number of I64 elements held | 0, for both modules |
| Peak live heap bytes while adding 1,000,000 I64 elements | At most 32 for each element in a deque, 64 in a priority queue with I64 values |
| Time and memory of programs that import neither module, and their compile time | At most 2% more |

C, Rust, Swift and Go peers do the same steps, with their usual library types where they
have them. They are reported, without a limit.

## Correctness

- Random sequences of operations agree with a list and a sorted `set`, in the interpreter
  and in native programs, with one and with several owners. Earlier copies keep their
  contents.
- `array.truncate` is tested with plain, small, wide and boxed elements, with shared arrays
  and views, and with counts below 0 and above the length.
- After success, traps and cancellation no heap byte stays live, and a removed element is
  released when it is removed.
- A deliberately wrong version that compares a parent with only one child must be detected.
- The primitive inventory passes with the new contract. WebAssembly gives the same results.
- All nine production jobs and the documentation audit pass for the final commit.
