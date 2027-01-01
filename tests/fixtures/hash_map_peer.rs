// The workloads of hash_map_peer.fwp, with the same results.
use std::collections::HashMap;
use std::hash::Hash;
use std::time::Instant;

fn mix(check: u64, x: u64) -> u64 {
    (check ^ x).wrapping_mul(0x100000001b3)
}

fn keys_of(count: u64, different: u64) -> Vec<u64> {
    (0..count).map(|k| (k * 7919 + 13) % different * 1000003).collect()
}

fn counted<K: Hash + Eq + Copy>(keys: &[K]) -> HashMap<K, u64> {
    let mut found = HashMap::new();
    for key in keys {
        *found.entry(*key).or_insert(0) += 1;
    }
    found
}

fn timed(repeats: u64, first: u64, step: impl Fn() -> usize) {
    let start = Instant::now();
    let check = (0..repeats).fold(first, |check, _| mix(check, step() as u64));
    let elapsed = start.elapsed().as_nanos();
    println!("{check} {elapsed}");
}

fn count<K: Hash + Eq + Copy>(repeats: u64, keys: &[K], number: impl Fn(K) -> u64) {
    let first = counted(keys)
        .iter()
        .fold(0u64, |sum, (key, count)| sum.wrapping_add(number(*key).wrapping_mul(count * count)));
    timed(repeats, first, || counted(keys).len());
}

fn collected(count: u64) -> usize {
    let mut found: HashMap<u64, Vec<u64>> = HashMap::new();
    for value in 0..count {
        found.entry(1).or_default().push(value);
    }
    found.get(&1).map_or(0, Vec::len)
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let [_, workload, size, repeats] = &arguments[..] else {
        panic!("expected a workload, a size and a number of repeats");
    };
    let size: u64 = size.parse().unwrap();
    let repeats: u64 = repeats.parse().unwrap();
    match workload.as_str() {
        "integers" => count(repeats, &keys_of(100000, size), |key| key),
        "grow" => count(repeats, &keys_of(2 * size, size), |key| key),
        "text" => {
            let texts: Vec<String> = keys_of(100000, size).iter().map(u64::to_string).collect();
            let keys: Vec<&str> = texts.iter().map(String::as_str).collect();
            count(repeats, &keys, |key| key.len() as u64);
        }
        "collect" => timed(repeats, 0, || collected(size)),
        _ => panic!("unknown workload"),
    }
}
