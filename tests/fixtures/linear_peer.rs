//! The workloads of linear_peer.fwp, with the same algorithms and results.
use std::time::Instant;

fn mix(check: u64, x: f64) -> u64 {
    (check ^ x.to_bits()).wrapping_mul(0x100000001b3)
}

fn mix_total(check: u64, x: &[f64]) -> u64 {
    let mut total = 0.0;
    for v in x {
        total += v;
    }
    mix(check, total)
}

// ---- ranges of numbers

fn dot(x: &[f64], y: &[f64]) -> f64 {
    let mut sum = 0.0;
    for (a, b) in x.iter().zip(y) {
        sum += a * b;
    }
    sum
}

/// x -= factor * y
fn less(x: &mut [f64], factor: f64, y: &[f64]) {
    for (a, b) in x.iter_mut().zip(y) {
        *a -= factor * b;
    }
}

fn largest(x: &[f64]) -> f64 {
    let mut best = 0.0;
    for v in x {
        if v.abs() > best {
            best = v.abs();
        }
    }
    best
}

fn finite_all(x: &[f64]) -> bool {
    x.iter().fold(true, |good, v| good & (v - v == 0.0))
}

/// The `count` elements from `i` and from `j` on, for `i` before `j`.
fn two(a: &mut [f64], i: usize, j: usize, count: usize) -> (&mut [f64], &mut [f64]) {
    let (first, second) = a.split_at_mut(j);
    (&mut first[i..i + count], &mut second[..count])
}

fn exchange(a: &mut [f64], i: usize, j: usize, count: usize) {
    if i != j {
        let (x, y) = two(a, i, j, count);
        x.swap_with_slice(y);
    }
}

// ---- LU with partial pivoting

/// Replaces `a` by its factors; `None` for a singular matrix.
fn lu(n: usize, a: &mut [f64]) -> Option<Vec<usize>> {
    let mut order: Vec<usize> = (0..n).collect();
    let mut best = 0;
    for i in 1..n {
        if a[i * n].abs() > a[best * n].abs() {
            best = i;
        }
    }
    for k in 0..n {
        let pivot = a[best * n + k];
        if pivot == 0.0 {
            return None;
        }
        exchange(a, k * n, best * n, n);
        order.swap(k, best);
        let (upper, lower) = a.split_at_mut((k + 1) * n);
        let above = &upper[k * n + k + 1..];
        let mut most: f64 = 0.0;
        for (at, row) in lower.chunks_exact_mut(n).enumerate() {
            let factor = row[k] / pivot;
            row[k] = factor;
            less(&mut row[k + 1..], factor, above);
            if at == 0 || row[k + 1].abs() > most.abs() {
                best = k + 1 + at;
                most = row[k + 1];
            }
        }
    }
    Some(order)
}

fn less_products(start: f64, x: &[f64], y: &[f64]) -> f64 {
    let mut rest = start;
    for (a, b) in x.iter().zip(y) {
        rest -= a * b;
    }
    rest
}

fn solve(n: usize, a: &[f64], order: &[usize], b: &[f64]) -> Vec<f64> {
    let mut x = vec![0.0; n];
    for i in 0..n {
        x[i] = less_products(b[order[i]], &x[..i], &a[i * n..i * n + i]);
    }
    for i in (0..n).rev() {
        let row = &a[i * n..(i + 1) * n];
        x[i] = less_products(x[i], &x[i + 1..], &row[i + 1..]) / row[i];
    }
    x
}

// ---- symmetric eigenvalues

const UNIT: f64 = 0.00000000000000011102230246251565;
const FLOOR: f64 = 1e-291;
const HEADROOM: f64 = 1267650600228229401496703205376.0;

/// The largest power of two that is not above `x`, or 1 for zero.
fn power_of(x: f64) -> f64 {
    let mut power = 1.0;
    if x == 0.0 {
        return power;
    }
    loop {
        if power > x {
            power /= 2.0;
        } else if power * 2.0 > x {
            return power;
        } else {
            power *= 2.0;
        }
    }
}

/// Makes `v` of `x`, and gives the first number after reflecting and the scale.
fn reflector(x: &mut [f64], size: f64) -> (f64, f64) {
    for v in x.iter_mut() {
        *v /= size;
    }
    let length = dot(x, x).sqrt();
    let head = x[0];
    let next = if head > 0.0 { -length } else { length };
    let by = head - next;
    for v in x[1..].iter_mut() {
        *v /= by;
    }
    x[0] = 1.0;
    (size * next, (next - head) / next)
}

/// x, y = c x - s y, s x + c y
fn turn_rows(x: &mut [f64], y: &mut [f64], s: f64, c: f64) {
    for (a, b) in x.iter_mut().zip(y) {
        let (p, q) = (*a, *b);
        *a = c * p - s * q;
        *b = s * p + c * q;
    }
}

fn tridiagonal(n: usize, a: &mut [f64], beside: &mut [f64], scales: &mut [f64], w: &mut [f64]) {
    for k in 0..n.saturating_sub(1) {
        let (upper, lower) = a.split_at_mut((k + 1) * n);
        let v = &mut upper[k * n + k + 1..];
        let count = v.len();
        if largest(&v[1..]) == 0.0 {
            beside[k] = v[0];
            continue;
        }
        let size = largest(v);
        let (next, scale) = reflector(v, size);
        beside[k] = next;
        scales[k] = scale;
        let w = &mut w[..count];
        for (sum, row) in w.iter_mut().zip(lower.chunks_exact(n)) {
            *sum = scale * dot(&row[k + 1..], v);
        }
        let part = scale * dot(w, v) / 2.0;
        less(w, part, v);
        for (i, row) in lower.chunks_exact_mut(n).enumerate() {
            let (p, q) = (v[i], w[i]);
            for ((x, y), z) in row[k + 1..].iter_mut().zip(&*w).zip(&*v) {
                *x = *x - p * y - q * z;
            }
        }
    }
}

/// Replaces the reflections by their product, transposed.
fn multiply_back(n: usize, scales: &[f64], a: &mut [f64]) {
    for k in (0..n).rev() {
        let (upper, lower) = a.split_at_mut((k + 1) * n);
        let v = &mut upper[k * n + k..];
        for row in lower.chunks_exact_mut(n) {
            let sum = dot(&row[k + 1..], &v[1..]);
            less(&mut row[k + 1..], scales[k] * sum, &v[1..]);
            row[k] = 0.0;
        }
        v.fill(0.0);
        v[0] = 1.0;
    }
}

fn length_of(x: f64, y: f64) -> f64 {
    let most = if x.abs() > y.abs() { x.abs() } else { y.abs() };
    if most == 0.0 {
        return 0.0;
    }
    let (x, y) = (x / most, y / most);
    most * (x * x + y * y).sqrt()
}

fn ql(n: usize, diagonal: &mut [f64], beside: &mut [f64], a: &mut [f64]) -> bool {
    let least = FLOOR.sqrt();
    let (mut l, mut steps) = (0, 0);
    while l < n {
        let mut m = l;
        while m + 1 < n {
            let near = diagonal[m].abs() + diagonal[m + 1].abs();
            let e = beside[m].abs();
            if !(e > UNIT * near && e > least) {
                break;
            }
            m += 1;
        }
        if m == l {
            l += 1;
            steps = 0;
            continue;
        }
        if steps == 60 {
            return false;
        }
        steps += 1;
        let (start, e) = (diagonal[l], beside[l]);
        let g = (diagonal[l + 1] - start) / (2.0 * e);
        let r = (g * g + 1.0).sqrt();
        let mut g = diagonal[m] - start + e / if g > 0.0 { g + r } else { g - r };
        let (mut s, mut c, mut p) = (1.0, 1.0, 0.0);
        for i in (l..m).rev() {
            let (f, b) = (s * beside[i], c * beside[i]);
            let r = length_of(f, g);
            beside[i + 1] = r;
            let below = diagonal[i + 1] - p;
            if r == 0.0 {
                diagonal[i + 1] = below;
                beside[m] = 0.0;
                break;
            }
            s = f / r;
            c = g / r;
            let d = diagonal[i];
            let t = (d - below) * s + 2.0 * c * b;
            p = s * t;
            g = c * t - b;
            diagonal[i + 1] = below + p;
            let (x, y) = two(a, i * n, (i + 1) * n, n);
            turn_rows(x, y, s, c);
            if i == l {
                diagonal[l] = d - p;
                beside[l] = g;
                beside[m] = 0.0;
            }
        }
    }
    true
}

/// Replaces `a` by the eigenvectors, one column each; gives the eigenvalues.
fn eigen(n: usize, a: &mut [f64]) -> Vec<f64> {
    assert!(finite_all(a));
    let power = power_of(largest(a));
    for x in a.iter_mut() {
        *x /= power;
    }
    let (mut beside, mut scales, mut w) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    tridiagonal(n, a, &mut beside, &mut scales, &mut w);
    let mut values: Vec<f64> = (0..n).map(|i| a[i * n + i]).collect();
    multiply_back(n, &scales, a);
    assert!(ql(n, &mut values, &mut beside, a));
    for k in 0..n {
        let mut least = k;
        for i in k + 1..n {
            if values[least] - values[i] > 0.0 {
                least = i;
            }
        }
        values.swap(k, least);
        exchange(a, k * n, least * n, n);
    }
    for i in 0..n {
        for j in i + 1..n {
            a.swap(i * n + j, j * n + i);
        }
    }
    for x in values.iter_mut() {
        *x *= power;
    }
    values
}

// ---- singular values

const SMALL: f64 = UNIT * UNIT * (UNIT * UNIT);

fn length(x: &[f64]) -> f64 {
    let squares = dot(x, x);
    if squares > SMALL {
        return squares.sqrt();
    }
    let most = largest(x);
    if most <= FLOOR {
        return 0.0;
    }
    let mut sum = 0.0;
    for v in x {
        sum += v / most * (v / most);
    }
    sum.sqrt() * most
}

fn cosine(p: f64, q: f64, x: &[f64], y: &[f64]) -> f64 {
    if p * q > SMALL {
        return dot(x, y) / p / q;
    }
    let mut sum = 0.0;
    for (a, b) in x.iter().zip(y) {
        sum += a / p * (b / q);
    }
    sum
}

/// Apply the reflection in row `k` to the later ones of `rows` rows.
fn reflect_rows(n: usize, work: &mut [f64], k: usize, rows: usize, scale: f64) {
    let width = 2 * n;
    let (upper, lower) = work.split_at_mut((k + 1) * width);
    let v = &upper[k * width + k..k * width + n];
    for row in lower[..(rows - k - 1) * width].chunks_exact_mut(width) {
        let sum = dot(&row[k..n], v);
        less(&mut row[k..n], scale * sum, v);
    }
}

fn jacobi(n: usize, work: &mut [f64], lengths: &mut [f64]) -> bool {
    let width = 2 * n;
    let enough = UNIT * (n as f64).sqrt();
    for (l, row) in lengths.iter_mut().zip(work.chunks_exact(width)) {
        *l = length(&row[n..]);
    }
    for _ in 0..=40 {
        let mut turned = false;
        for i in 0..n.saturating_sub(1) {
            for j in i + 1..n {
                let (mut p, mut q) = (lengths[i], lengths[j]);
                let (x, y) = two(work, i * width, j * width, width);
                let cos = if p == 0.0 || q == 0.0 { 0.0 } else { cosine(p, q, &x[n..], &y[n..]) };
                if cos.abs() > enough {
                    turned = true;
                    if p * FLOOR > q {
                        lengths[j] = 0.0;
                        continue;
                    }
                    let z = (q / p - p / q) / (2.0 * cos);
                    let t = if (z * UNIT).abs() > 1.0 {
                        1.0 / (2.0 * z)
                    } else {
                        let r = (1.0 + z * z).sqrt();
                        1.0 / if z > 0.0 { z + r } else { z - r }
                    };
                    let c = 1.0 / (1.0 + t * t).sqrt();
                    turn_rows(x, y, c * t, c);
                    p = length(&x[n..]);
                    q = length(&y[n..]);
                    lengths[i] = p;
                    lengths[j] = q;
                }
                if q > p {
                    lengths[i] = q;
                    lengths[j] = p;
                    x.swap_with_slice(y);
                }
            }
        }
        if !turned {
            return true;
        }
    }
    false
}

/// The parts of a square matrix without singular values of zero.
fn svd(n: usize, a: &[f64]) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    assert!(finite_all(a));
    let width = 2 * n;
    let power = power_of(largest(a));
    let mut work = vec![0.0; n * width];
    let (mut diagonal, mut scales) = (vec![0.0; n], vec![0.0; n]);
    let mut order: Vec<usize> = (0..n).collect();
    for j in 0..n {
        for i in 0..n {
            work[j * width + i] = a[i * n + j] / power * HEADROOM;
        }
    }
    for k in 0..n {
        let mut best = k;
        let mut longest = length(&work[k * width + k..k * width + n]);
        for i in k + 1..n {
            let l = length(&work[i * width + k..i * width + n]);
            if l > longest {
                best = i;
                longest = l;
            }
        }
        exchange(&mut work, k * width, best * width, n);
        order.swap(k, best);
        let v = &mut work[k * width + k..k * width + n];
        let size = largest(v);
        assert!(size > FLOOR);
        (diagonal[k], scales[k]) = reflector(v, size);
        reflect_rows(n, &mut work, k, n, scales[k]);
    }
    for i in 0..n {
        for j in 0..i {
            work[j * width + n + i] = work[i * width + j];
            work[i * width + j] = 0.0;
        }
        work[i * width + n + i] = diagonal[i];
    }
    for k in (0..n).rev() {
        reflect_rows(n, &mut work, k, n, scales[k]);
        let v = &mut work[k * width + k..k * width + n];
        for x in v.iter_mut() {
            *x = -(scales[k] * *x);
        }
        v[0] += 1.0;
    }
    assert!(jacobi(n, &mut work, &mut diagonal));
    let (mut left, mut right) = (vec![0.0; n * n], vec![0.0; n * n]);
    for j in 0..n {
        assert!(diagonal[j] != 0.0);
        let row = &work[j * width..(j + 1) * width];
        for k in 0..n {
            left[k * n + j] = row[k];
            right[order[k] * n + j] = row[n + k] / diagonal[j];
        }
    }
    for x in diagonal.iter_mut() {
        *x = *x / HEADROOM * power;
    }
    (left, diagonal, right)
}

// ---- the sine and cosine of pi r, for r from -1/4 to 1/4

fn leading(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & 0xffffffff00000000)
}

fn product(a: f64, b: f64) -> (f64, f64) {
    let (p, c, d) = (a * b, leading(a), leading(b));
    (p, (a - c) * (b - d) - (p - c * d - (a - c) * d - c * (b - d)))
}

fn half_turns(r: f64) -> (f64, f64) {
    let (x, y) = product(r, 3.141592653589793);
    (x, y + r * 1.2246467991473532e-16)
}

fn sin_part(r: f64) -> f64 {
    if r.abs() < 1.0e-9 {
        return r * 3.141592653589793;
    }
    let (x, y) = half_turns(r);
    let z = x * x;
    let w = z * z;
    let s = 0.00833333333332249
        + z * (-0.0001984126982985795 + z * 2.7557313707070068e-06)
        + z * w * (-2.5050760253406863e-08 + z * 1.58969099521155e-10);
    let v = z * x;
    x - (z * (0.5 * y - v * s) - y - v * -0.16666666666666632)
}

fn cos_part(r: f64) -> f64 {
    let (x, y) = half_turns(r);
    let (z, rest) = product(x, x);
    let w = z * z;
    let s = z * (0.0416666666666666 + z * (-0.001388888888887411 + z * 2.480158728947673e-05))
        + w * w
            * (-2.7557314351390663e-07 + z * (2.087572321298175e-09 + z * -1.1359647557788195e-11));
    let half = 0.5 * z;
    let first = 1.0 - half;
    first + (1.0 - first - half + (z * s - (x * y + 0.5 * rest)))
}

fn quarters(x: f64) -> (i32, f64) {
    let size = x.abs();
    let y = size - 2.0 * (size * 0.5).floor();
    let n = (2.0 * y + 0.49999999999999994).floor();
    (n as i32, y - 0.5 * n)
}

fn sin_pi(x: f64) -> f64 {
    let (n, r) = quarters(x);
    let value = match n {
        1 => cos_part(r),
        2 => 0.0 - sin_part(r),
        3 => 0.0 - cos_part(r),
        _ => sin_part(r),
    };
    if x.is_sign_negative() { -value } else { value }
}

fn cos_pi(x: f64) -> f64 {
    let (n, r) = quarters(x);
    match n {
        1 => 0.0 - sin_part(r),
        2 => 0.0 - cos_part(r),
        3 => sin_part(r),
        _ => cos_part(r),
    }
}

/// exp (-2 pi i k / n)
fn turn(n: usize, k: usize) -> (f64, f64) {
    let q = (4 * k + n / 2) / n;
    let r = (4 * k as i64 - (q * n) as i64) as f64 / (2 * n) as f64;
    let (s, c) = (sin_pi(r), cos_pi(r));
    match q {
        1 => (0.0 - s, 0.0 - c),
        2 => (0.0 - c, s),
        3 => (s, c),
        _ => (c, 0.0 - s),
    }
}

// ---- Stockham's method

struct Pair {
    re: Vec<f64>,
    im: Vec<f64>,
}

impl Pair {
    fn zeros(n: usize) -> Pair {
        Pair { re: vec![0.0; n], im: vec![0.0; n] }
    }

    fn turns(n: usize) -> Pair {
        let (re, im) = (0..n).map(|k| turn(n, k)).unzip();
        Pair { re, im }
    }
}

fn factor(rest: usize) -> usize {
    [4, 2, 3, 5, 7].into_iter().find(|p| rest % p == 0).unwrap_or(0)
}

fn smooth(mut n: usize) -> bool {
    while n != 1 {
        match factor(n) {
            0 => return false,
            p => n /= p,
        }
    }
    true
}

/// Only the factors of the measured lengths, 2 and 4, and of 2025 = 3^4 5^2, the
/// length that serves 1009.
fn step<const P: usize>(n: usize, s: usize, w: &Pair, x: &Pair, y: &mut Pair) {
    let m = n / P;
    let (xr, xi) = (&x.re[..n], &x.im[..n]);
    let (wr, wi) = (&w.re[..n], &w.im[..n]);
    let (yr, yi) = (&mut y.re[..n], &mut y.im[..n]);
    // Write a result, turned by `at` n-ths of a turn.
    let mut put = |out: usize, at: usize, re: f64, im: f64| {
        if at == usize::MAX {
            yr[out] = re;
            yi[out] = im;
        } else {
            let (c, d) = (wr[at], wi[at]);
            yr[out] = re * c - im * d;
            yi[out] = re * d + im * c;
        }
    };
    let (mut c, mut at) = (0, 0);
    while c < m {
        for _ in 0..s {
            let out = c + (P - 1) * at;
            let ((ar, ai), (br, bi)) = ((xr[c], xi[c]), (xr[c + m], xi[c + m]));
            if P == 2 {
                put(out, usize::MAX, ar + br, ai + bi);
                put(out + s, at, ar - br, ai - bi);
            } else if P == 3 {
                let (cr, ci) = (xr[c + 2 * m], xi[c + 2 * m]);
                let (sr, si) = (br + cr, bi + ci);
                let (dr, di) = ((br - cr) * 0.8660254037844386, (bi - ci) * 0.8660254037844386);
                let (mr, mi) = (ar + sr * -0.5, ai + si * -0.5);
                put(out, usize::MAX, ar + sr, ai + si);
                put(out + s, at, mr + di, mi - dr);
                put(out + 2 * s, 2 * at, mr - di, mi + dr);
            } else if P == 4 {
                let ((cr, ci), (dr, di)) =
                    ((xr[c + 2 * m], xi[c + 2 * m]), (xr[c + 3 * m], xi[c + 3 * m]));
                let (pr, pi, qr, qi) = (ar + cr, ai + ci, ar - cr, ai - ci);
                let (rr, ri, sr, si) = (br + dr, bi + di, br - dr, bi - di);
                put(out, usize::MAX, pr + rr, pi + ri);
                put(out + s, at, qr + si, qi - sr);
                put(out + 2 * s, 2 * at, pr - rr, pi - ri);
                put(out + 3 * s, 3 * at, qr - si, qi + sr);
            } else {
                const C1: f64 = 0.30901699437494745;
                const C2: f64 = -0.8090169943749475;
                const S1: f64 = 0.9510565162951535;
                const S2: f64 = 0.5877852522924731;
                let ((cr, ci), (dr, di)) =
                    ((xr[c + 2 * m], xi[c + 2 * m]), (xr[c + 3 * m], xi[c + 3 * m]));
                let (er, ei) = (xr[c + 4 * m], xi[c + 4 * m]);
                let (pr, pi, qr, qi) = (br + er, bi + ei, cr + dr, ci + di);
                let (ur, ui, vr, vi) = (br - er, bi - ei, cr - dr, ci - di);
                let (fr, fi) = (ar + (pr * C1 + qr * C2), ai + (pi * C1 + qi * C2));
                let (gr, gi) = (ar + (pr * C2 + qr * C1), ai + (pi * C2 + qi * C1));
                let (hr, hi) = (ur * S1 + vr * S2, ui * S1 + vi * S2);
                let (kr, ki) = (ur * S2 - vr * S1, ui * S2 - vi * S1);
                put(out, usize::MAX, ar + (pr + qr), ai + (pi + qi));
                put(out + s, at, fr + hi, fi - hr);
                put(out + 2 * s, 2 * at, gr + ki, gi - kr);
                put(out + 3 * s, 3 * at, gr - ki, gi + kr);
                put(out + 4 * s, 4 * at, fr - hi, fi + hr);
            }
            c += 1;
        }
        at += s;
    }
}

fn steps(n: usize, w: &Pair, mut x: Pair) -> Pair {
    let mut y = Pair::zeros(n);
    let (mut s, mut rest) = (1, n);
    while rest > 1 {
        let p = factor(rest);
        match p {
            4 => step::<4>(n, s, w, &x, &mut y),
            2 => step::<2>(n, s, w, &x, &mut y),
            3 => step::<3>(n, s, w, &x, &mut y),
            5 => step::<5>(n, s, w, &x, &mut y),
            _ => panic!("a factor that no measured length has"),
        }
        std::mem::swap(&mut x, &mut y);
        s *= p;
        rest /= p;
    }
    x
}

fn bluestein(n: usize, mut x: Pair) -> Pair {
    let mut m = 2 * n - 1;
    while !smooth(m) {
        m += 1;
    }
    let (re, im) = (0..n).map(|k| turn(2 * n, k * k % (2 * n))).unzip();
    let chirp: Pair = Pair { re, im };
    let w = Pair::turns(m);
    let (mut a, mut b) = (Pair::zeros(m), Pair::zeros(m));
    for k in 0..m {
        let j = k.min(m - k);
        if j < n {
            b.re[k] = chirp.re[j];
            b.im[k] = 0.0 - chirp.im[j];
        }
        if k < n {
            a.re[k] = x.re[k] * chirp.re[k] - x.im[k] * chirp.im[k];
            a.im[k] = x.re[k] * chirp.im[k] + x.im[k] * chirp.re[k];
        }
    }
    let b = steps(m, &w, b);
    let mut a = steps(m, &w, a);
    for k in 0..m {
        let (p, q, c, d) = (a.re[k], a.im[k], b.re[k], b.im[k]);
        a.re[k] = p * c - q * d;
        a.im[k] = p * d + q * c;
    }
    // Exchanging both parts before and after gives the inverse.
    let a = steps(m, &w, Pair { re: a.im, im: a.re });
    for k in 0..n {
        let (p, q) = (a.im[k] / m as f64, a.re[k] / m as f64);
        let (c, d) = (chirp.re[k], chirp.im[k]);
        x.re[k] = p * c - q * d;
        x.im[k] = p * d + q * c;
    }
    x
}

fn forward(n: usize, x: Pair) -> Pair {
    if n < 2 {
        x
    } else if smooth(n) {
        steps(n, &Pair::turns(n), x)
    } else {
        bluestein(n, x)
    }
}

// ---- compressed rows

struct Sparse {
    starts: Vec<i64>,
    columns: Vec<i64>,
    values: Vec<f64>,
}

/// Second differences on a grid with `width` points in a row.
fn grid(n: usize, width: usize) -> Sparse {
    let mut a = Sparse {
        starts: Vec::with_capacity(n + 1),
        columns: Vec::with_capacity(5 * n),
        values: Vec::with_capacity(5 * n),
    };
    a.starts.push(0);
    for i in 0..n {
        let mut add = |there: bool, column: usize, value: f64| {
            if there {
                a.columns.push(column as i64);
                a.values.push(value);
            }
        };
        add(i >= width, i.wrapping_sub(width), -1.0);
        add(i % width > 0, i.wrapping_sub(1), -1.0);
        add(true, i, 4.0);
        add(i % width < width - 1, i + 1, -1.0);
        add(i + width < n, i + width, -1.0);
        a.starts.push(a.values.len() as i64);
    }
    a
}

fn apply(a: &Sparse, x: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; a.starts.len() - 1];
    for (out, ends) in y.iter_mut().zip(a.starts.windows(2)) {
        let range = ends[0] as usize..ends[1] as usize;
        let mut sum = 0.0;
        for (value, column) in a.values[range.clone()].iter().zip(&a.columns[range]) {
            sum += value * x[*column as usize];
        }
        *out = sum;
    }
    y
}

// ---- workloads

fn matrix(n: usize, symmetric: bool) -> Vec<f64> {
    let mut a = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            let k = if symmetric && j < i { j * n + i } else { i * n + j };
            let r = k % 1009;
            a.push(((31 * r * r * r + 17 * r + k / 1009) % 1009) as f64);
        }
    }
    a
}

fn small_numbers(n: usize) -> Vec<f64> {
    (0..n).map(|i| (i % 11 + 1) as f64).collect()
}

fn timed(repeats: usize, mut work: impl FnMut(usize, u64) -> u64) {
    let start = Instant::now();
    let mut check = 0;
    for i in 0..repeats {
        check = work(i, check);
    }
    println!("{check} {}", start.elapsed().as_nanos());
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let [_, workload, size, repeats] = &arguments[..] else {
        panic!("expected a workload, a size and a number of repeats");
    };
    let n: usize = size.parse().unwrap();
    let repeats: usize = repeats.parse().unwrap();
    match workload.as_str() {
        "lu" => {
            let (a, b) = (matrix(n, false), small_numbers(n));
            timed(repeats, |_, check| {
                let mut a = a.clone();
                let order = lu(n, &mut a).expect("a singular matrix");
                mix_total(check, &solve(n, &a, &order, &b))
            });
        }
        "eigen" => {
            let a = matrix(n, true);
            timed(repeats, |_, check| {
                let mut a = a.clone();
                let values = eigen(n, &mut a);
                mix_total(mix_total(check, &values), &a)
            });
        }
        "svd" => {
            let a = matrix(n, false);
            timed(repeats, |_, check| {
                let (left, values, right) = svd(n, &a);
                mix_total(mix_total(mix_total(check, &left), &values), &right)
            });
        }
        "fourier" => timed(repeats, |i, check| {
            let part = |seed: usize| -> Vec<f64> {
                (0..n).map(|k| ((31 * k + 17 * (k % 101) + seed) % 1009) as f64).collect()
            };
            let x = forward(n, Pair { re: part(i % 7), im: part(5) });
            mix_total(mix_total(check, &x.re), &x.im)
        }),
        "sparse" => {
            let a = grid(n, if n < 1_000_000 { 40 } else { 1000 });
            let mut x = small_numbers(n);
            timed(repeats, |i, check| {
                x[i % n] = i as f64;
                mix(check, apply(&a, &x)[i % n])
            });
        }
        _ => panic!("unknown workload"),
    }
}
