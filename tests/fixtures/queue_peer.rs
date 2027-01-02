// The workloads of queue_peer.fwp, with the same results.
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::time::Instant;

fn mix(check: u64, x: u64) -> u64 {
    (check ^ x).wrapping_mul(0x100000001b3)
}

fn next(random: u64) -> u64 {
    random
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407)
}

fn timed(repeats: u64, mut step: impl FnMut(u64, u64) -> u64) {
    let start = Instant::now();
    let check = (0..repeats).fold(0, |check, repeat| step(repeat, check));
    let elapsed = start.elapsed().as_nanos();
    println!("{check} {elapsed}");
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let [_, workload, size, repeats] = &arguments[..] else {
        panic!("expected a workload, a size and a number of repeats");
    };
    let size: u64 = size.parse().unwrap();
    let repeats: u64 = repeats.parse().unwrap();
    match workload.as_str() {
        "queue" => {
            let mut queue = VecDeque::new();
            (0..size).for_each(|i| queue.push_back(i));
            timed(repeats, |_, mut check| {
                for i in 0..size {
                    let x = queue.pop_front().expect("empty");
                    check = mix(check, x);
                    queue.push_back(x + i);
                }
                check
            });
        }
        "ends" => timed(repeats, |_, mut check| {
            let mut queue = VecDeque::new();
            (0..size).for_each(|i| queue.push_back(i));
            while let Some(x) = queue.pop_front() {
                check = mix(check, x);
                if let Some(y) = queue.pop_back() {
                    check = mix(check, y);
                }
            }
            check
        }),
        "priority" => {
            let mut queue = BinaryHeap::new();
            for i in 0..size {
                let priority = i * 2654435761 % 4294967296;
                queue.push(Reverse((priority, priority / 2)));
            }
            timed(repeats, |repeat, mut check| {
                let mut random = next(repeat + 1);
                for _ in 0..size {
                    let Reverse((priority, value)) = queue.pop().expect("empty");
                    check = mix(check, priority + value);
                    random = next(random);
                    let later = priority + (random >> 32);
                    queue.push(Reverse((later, later / 2)));
                }
                check
            });
        }
        _ => panic!("unknown workload"),
    }
}
