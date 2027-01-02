# List operations on every collection: frozen contract

Third part of milestone 13. This contract was written on 2027-01-02, after a trial and
before the implementation. A limit that is missed stays recorded as missed; it is not
relaxed after seeing results.

## Why

Lists have about 40 operations: `filter`, `any`, `find`, `sum`, `take-while` and so on.
Arrays, maps, sets and bytes have only a few of them. A program can convert first, but the
conversion builds the whole list:

```text
numbers | array.to-list | any (fn x -> x < 0)
          builds 32 bytes for each element, only to read them once
```

Copying 40 functions to each type would add about 150 functions that do the same. Instead,
the compiler reads the collection directly when a list made from it is used only once. It
does this already for `range`, and for arrays of numbers in a few cases.

## Trial

Heap bytes requested for an array of 100,000 I64 numbers, without the 800,008 bytes of the
array itself. Apple ARM64, main `2a71ba61`.

| After `array.to-list` | Today | Needed |
|---|---:|---:|
| `sum`, `count`, `any`, `find`, `index-of`, `maximum` | 3,200,000 | 0 |
| `map f`, `array.from-list` | 4,800,016 | 800,008 for the result |
| `reverse`, `array.from-list` | 7,200,008 | 800,008 |
| `take-while f`, `array.from-list` | 6,000,016 | the result, as it grows |
| `enumerate`, `fold f` | 14,400,016 | 0 |

A `fold` over `map.to-list` with 100,000 keys requests 6,400,000 bytes; it needs 0.

## Design

1. **Sources.** `array.to-list`, `map.to-list`, `map.keys`, `map.values`, `set.to-list` and
   `bytes.to-list` can supply elements to a fused loop, also without a `map` or `filter`
   in between, and with elements of any type.
2. **Ends.** `array.from-list` can end a fused loop and build the array directly.
3. **Order stays.** The existing rules decide when stages may be joined: effects, traps and
   evaluation order do not change. Where they forbid it, the list is built as today.
4. **New functions only where a list cannot help:**

| Type | Why | Functions |
|---|---|---|
| Iterators | they can be endless, so they have no list | `drop`, `take-while`, `drop-while`, `zip`, `enumerate`, `scan`, `filter-map`, `flatten`, `append` |
| Arrays | they can change in place | `reverse`, `filter` |
| Maps | joining two sorted maps needs one pass | `map.merge-with`, `map.filter` |

## Limits

Measured on Linux ARM64 and AMD64 with two identical copies of each program, 20 rounds and
two sessions. A comparison qualifies if the copies differ by at most 2%.

| Quantity | Limit |
|---|---|
| Heap bytes of `sum`, `count`, `any`, `all`, `find`, `index-of`, `contains`, `maximum`, `minimum` and `fold` after each source, I64 elements | 0 |
| The same for text elements | 0 |
| Heap bytes of `map f` between `array.to-list` and `array.from-list` | At most 1.01 times the result |
| Time of `sum`, `any` and `count` on 100,000 numbers in an array | At most 1.10 times `array.fold` or a written loop |
| The same against today | At most 0.50 times |
| `map.filter` and `map.merge-with`, 100,000 keys, against going through lists | At most 0.70 times |
| Programs without these conversions: time, memory and compile time | At most 2% more |

Equivalent programs in C, Rust, Swift and Go are reported, without a limit.

## Correctness

- Each list function gives the same result after each source in the interpreter and in
  native programs, for empty collections, one element and many.
- A callback that prints or traps does so in the same order and as often as before.
- After success, traps and cancellation no heap byte stays live. A collection that
  something else holds keeps its contents.
- All nine production jobs and the documentation audit pass for the final commit.
