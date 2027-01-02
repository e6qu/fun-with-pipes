// The workloads of collection_peer.fwp, with the same results. Sums are checked
// for overflow, as in fwp. Maps are the standard library's ordered ones.
use std::collections::BTreeMap;
use std::time::Instant;

type Map = BTreeMap<i64, i64>;

fn add(a: i64, b: i64) -> i64 {
    a.checked_add(b).expect("overflow")
}

fn entries(size: i64, step: i64) -> Map {
    (0..size).map(|i| (i * step, i * 7919 % 1000003)).collect()
}

fn shown(m: Map) -> i64 {
    m.len() as i64 + m.get(&6).copied().unwrap_or(0)
}

/// Both maps in one pass over them.
fn merged(m: &Map, other: &Map, i: i64) -> Map {
    let (mut xs, mut ys) = (m.iter().peekable(), other.iter().peekable());
    std::iter::from_fn(|| match (xs.peek(), ys.peek()) {
        (None, None) => None,
        (Some((k, _)), Some((l, _))) if k == l => {
            let ((k, x), (_, y)) = (xs.next()?, ys.next()?);
            Some((*k, add(add(*x, *y), i)))
        }
        (Some((k, _)), Some((l, _))) if l < k => ys.next().map(|(k, v)| (*k, *v)),
        (None, _) => ys.next().map(|(k, v)| (*k, *v)),
        _ => xs.next().map(|(k, v)| (*k, *v)),
    })
    .collect()
}

#[inline(never)]
fn halved(xs: &[i64], i: i64) -> Vec<i64> {
    xs.iter().map(|x| add(*x, i) / 2).collect()
}

fn timed(repeats: i64, answer: impl Fn(i64) -> i64) {
    let start = Instant::now();
    let check = (0..repeats).fold(0u64, |check, i| {
        (check ^ answer(i) as u64).wrapping_mul(0x100000001b3)
    });
    let elapsed = start.elapsed().as_nanos();
    println!("{check} {elapsed}");
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let [_, workload, size, repeats] = &arguments[..] else {
        panic!("expected a workload, a size and a number of repeats");
    };
    let size: i64 = size.parse().unwrap();
    let repeats: i64 = repeats.parse().unwrap();
    let numbers = || -> Vec<i64> { (0..size).map(|i| i * 7919 % 1000003).collect() };
    match workload.as_str() {
        "sum" => {
            let xs = numbers();
            timed(repeats, |i| add(xs.iter().fold(0, |s, x| add(s, *x)), i));
        }
        "any" => {
            let xs = numbers();
            timed(repeats, |i| xs.iter().any(|x| *x == -1 - i) as i64);
        }
        "count" => {
            let xs = numbers();
            timed(repeats, |i| {
                xs.iter().filter(|x| **x < 500000 + i).count() as i64
            });
        }
        "words" => {
            let xs: Vec<String> = (0..size).map(|i| (i * 7919 % 1000).to_string()).collect();
            timed(repeats, |i| {
                let wanted = (i % 1000).to_string();
                xs.iter().filter(|x| **x == wanted).count() as i64
            });
        }
        "halves" => {
            let xs = numbers();
            timed(repeats, |i| halved(&xs, i)[1]);
        }
        "entries" => {
            let m = entries(size, 2);
            timed(repeats, |i| {
                let product = |(k, v): (&i64, &i64)| k.checked_mul(*v).expect("overflow");
                add(m.iter().map(product).fold(0, add), i)
            });
        }
        "filter" => {
            let m = entries(size, 2);
            timed(repeats, |i| {
                let odd = m.iter().filter(|(_, v)| (**v + i) % 2 == 1);
                shown(odd.map(|(k, v)| (*k, *v)).collect())
            });
        }
        "merge" => {
            let (m, other) = (entries(size, 2), entries(size, 3));
            timed(repeats, |i| shown(merged(&m, &other, i)));
        }
        _ => panic!("unknown workload"),
    }
}
