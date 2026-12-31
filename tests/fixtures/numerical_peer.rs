//! The workloads of numerical_peer.fwp, with the same algorithms and results. The
//! derivatives are written by hand, with the roundings of the calculated ones.
use std::time::Instant;

const UNIT: f64 = 0.00000000000000011102230246251565;

fn mix(check: u64, x: f64) -> u64 {
    (check ^ x.to_bits()).wrapping_mul(0x100000001b3)
}

fn mix_all(check: u64, x: &[f64]) -> u64 {
    x.iter().fold(check, |check, v| mix(check, *v))
}

fn finite(x: f64) -> bool {
    x - x == 0.0
}

fn dot(x: &[f64], y: &[f64]) -> f64 {
    let mut sum = 0.0;
    for (a, b) in x.iter().zip(y) {
        sum += a * b;
    }
    sum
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

fn norm(x: impl Iterator<Item = f64> + Clone) -> f64 {
    let mut most = 0.0;
    for v in x.clone() {
        if v.abs() > most {
            most = v.abs();
        }
    }
    let mut sum = 0.0;
    if most > 0.0 {
        for v in x {
            sum += (v / most) * (v / most);
        }
        return most * sum.sqrt();
    }
    for v in x {
        sum += v;
    }
    sum
}

// ---- the power and logarithm of lib/special.fwp

fn power_of_two(k: f64) -> f64 {
    f64::from_bits(((k as i64 + 1023) as u64) << 52)
}

fn scaled(k: f64, x: f64) -> f64 {
    if k < -1021.0 {
        x * power_of_two(k + 1000.0) * 9.332636185032189e-302
    } else if k > 1023.0 {
        x * 2.0 * power_of_two(k - 1.0)
    } else {
        x * power_of_two(k)
    }
}

fn power(x: f64) -> f64 {
    if x > 709.782712893384 {
        return f64::INFINITY;
    }
    if x < -745.1332191019411 {
        return 0.0;
    }
    if x.is_nan() {
        return x;
    }
    let k = (1.4426950408889634 * x + 0.5).floor();
    let high = x - k * 0.6931471803691238;
    let low = k * 1.9082149292705877e-10;
    let r = high - low;
    let t = r * r;
    let c = r - t
        * (0.16666666666666602
            + t * (-0.0027777777777015593
                + t * (6.613756321437934e-05
                    + t * (-1.6533902205465252e-06 + t * 4.1381367970572385e-08))));
    let value = 1.0 + high;
    scaled(k, value + (1.0 - value + high - (low - r * c / (2.0 - c))))
}

fn ln(x: f64) -> f64 {
    let (mut k, mut x) = (0.0, x);
    if x == f64::INFINITY {
        return x;
    }
    if !(x >= 2.2250738585072014e-308) {
        if !(x > 0.0) {
            return if x == 0.0 { f64::NEG_INFINITY } else { f64::NAN };
        }
        k = -54.0;
        x *= 18014398509481984.0;
    }
    let bits = x.to_bits();
    let exponent = (bits + 0x00095f6400000000) >> 52;
    let n = exponent as f64 - 1023.0 + k;
    let f = f64::from_bits(bits + 0x3ff0000000000000 - (exponent << 52)) - 1.0;
    let s = f / (2.0 + f);
    let z = s * s;
    let w = z * z;
    let half = 0.5 * f * f;
    let r = z
        * (0.6666666666666735
            + w * (0.2857142874366239 + w * (0.1818357216161805 + w * 0.14798198605116586)))
        + w * (0.3999999999940942 + w * (0.22222198432149784 + w * 0.15313837699209373));
    let rest = s * (half + r) + n * 1.9082149292705877e-10;
    n * 0.6931471803691238 - (half - rest - f)
}

fn raised(p: f64, x: f64) -> f64 {
    power(p * ln(x))
}

// ---- the sine of pi x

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
            * (-2.7557314351390663e-07
                + z * (2.087572321298175e-09 + z * -1.1359647557788195e-11));
    let half = 0.5 * z;
    let first = 1.0 - half;
    first + (1.0 - first - half + (z * s - (x * y + 0.5 * rest)))
}

fn sin_pi(x: f64) -> f64 {
    let size = x.abs();
    let y = size - 2.0 * (size * 0.5).floor();
    let n = (2.0 * y + 0.49999999999999994).floor();
    let r = y - 0.5 * n;
    let value = if n == 1.0 {
        cos_part(r)
    } else if n == 2.0 {
        0.0 - sin_part(r)
    } else if n == 3.0 {
        0.0 - cos_part(r)
    } else {
        sin_part(r)
    };
    if x.is_sign_negative() {
        -value
    } else {
        value
    }
}

// ---- splines

struct Curve<'a> {
    xs: &'a [f64],
    ys: &'a [f64],
    slopes: Vec<f64>,
}

impl<'a> Curve<'a> {
    /// The spline whose first two and last two cubics are one, for at least 4 points.
    fn new(xs: &'a [f64], ys: &'a [f64]) -> Option<Self> {
        let n = xs.len();
        if !xs.iter().all(|x| finite(*x)) || !xs.windows(2).all(|x| x[1] > x[0]) {
            return None;
        }
        let width = |i: usize| xs[i + 1] - xs[i];
        let rise = |i: usize| (ys[i + 1] - ys[i]) / width(i);
        let (mut shares, mut slopes) = (Vec::with_capacity(n), Vec::with_capacity(n));
        let (mut share, mut slope) = (0.0, 0.0);
        for i in 0..n {
            let (a, b, c, r) = if i == 0 || i == n - 1 {
                let (near, far) = if i == 0 { (0, 1) } else { (n - 2, n - 3) };
                let (h, k) = (width(near), width(far));
                let sum = h + k;
                let r = ((h + 2.0 * sum) * k * rise(near) + h * h * rise(far)) / sum;
                if i == 0 { (0.0, k, sum, r) } else { (sum, k, 0.0, r) }
            } else {
                let (h, k) = (width(i - 1), width(i));
                (k, 2.0 * (h + k), h, 3.0 * (k * rise(i - 1) + h * rise(i)))
            };
            let pivot = b - a * share;
            share = c / pivot;
            slope = (r - a * slope) / pivot;
            shares.push(share);
            slopes.push(slope);
        }
        for i in (0..n - 1).rev() {
            slopes[i] -= shares[i] * slopes[i + 1];
        }
        Some(Curve { xs, ys, slopes })
    }

    fn at(&self, x: f64) -> Option<f64> {
        let (mut i, mut high) = (0, self.xs.len() - 1);
        if !(self.xs[0] <= x && x <= self.xs[high]) {
            return None;
        }
        while high - i > 1 {
            let middle = i + (high - i) / 2;
            if self.xs[middle] <= x {
                i = middle;
            } else {
                high = middle;
            }
        }
        let h = self.xs[i + 1] - self.xs[i];
        let line = (self.ys[i + 1] - self.ys[i]) / h;
        let (left, right) = (self.slopes[i], self.slopes[i + 1]);
        let twist = left + right - 2.0 * line;
        let (from_left, from_right) = (x - self.xs[i], x - self.xs[i + 1]);
        let (y, t, m, bend) = if from_left + from_right > 0.0 {
            (self.ys[i + 1], from_right, right, right - line + twist)
        } else {
            (self.ys[i], from_left, left, line - left - twist)
        };
        let s = t / h;
        Some(y + t * (m + s * (bend + s * twist)))
    }
}

fn curve(check: u64, xs: &[f64], ys: &[f64]) -> u64 {
    let n = xs.len();
    let curve = Curve::new(xs, ys).expect("unusable points");
    let width = xs[n - 1] / n as f64;
    let mut sum = 0.0;
    for i in 0..n {
        sum += curve.at(((i * 7919 % n) as f64 + 0.35) * width).expect("outside");
    }
    mix(check, sum)
}

// ---- integrals: Gauss and Kronrod's rule with 21 positions

const NODES: [f64; 11] = [
    0.0,
    0.14887433898163122,
    0.2943928627014602,
    0.4333953941292472,
    0.5627571346686047,
    0.6794095682990244,
    0.7808177265864169,
    0.8650633666889845,
    0.9301574913557082,
    0.9739065285171717,
    0.9956571630258081,
];
const WEIGHTS: [f64; 11] = [
    0.1494455540029169,
    0.14773910490133849,
    0.14277593857706009,
    0.13470921731147334,
    0.12349197626206584,
    0.10938715880229764,
    0.0931254545836976,
    0.07503967481091996,
    0.054755896574351995,
    0.032558162307964725,
    0.011694638867371874,
];
const GAUSS_WEIGHTS: [f64; 11] = [
    0.0,
    0.29552422471475287,
    0.0,
    0.26926671930999635,
    0.0,
    0.21908636251598204,
    0.0,
    0.1494513491505806,
    0.0,
    0.06667134430868814,
    0.0,
];

#[derive(Clone, Copy)]
struct Part {
    low: f64,
    high: f64,
    value: f64,
    error: f64,
}

fn rule(f: &impl Fn(f64) -> f64, low: f64, high: f64) -> (Part, f64) {
    let half = high * 0.5 - low * 0.5;
    let middle = low * 0.5 + high * 0.5;
    let center = f(middle);
    let first = center * WEIGHTS[0];
    let (mut kronrod, mut gauss, mut whole) = (first, 0.0, first.abs());
    let mut values = [(0.0, 0.0); 11];
    for i in 1..=10 {
        let away = half * NODES[i];
        let (left, right) = (f(middle - away), f(middle + away));
        kronrod += WEIGHTS[i] * (left + right);
        gauss += GAUSS_WEIGHTS[i] * (left + right);
        whole += WEIGHTS[i] * (left.abs() + right.abs());
        values[i] = (left, right);
    }
    let mean = kronrod * 0.5;
    let mut spread = WEIGHTS[0] * (center - mean).abs();
    for i in 1..=10 {
        spread += WEIGHTS[i] * ((values[i].0 - mean).abs() + (values[i].1 - mean).abs());
    }
    let size = half.abs();
    let least = 10.0 * UNIT * whole * size;
    let apart = (kronrod - gauss).abs();
    let share = 200.0 * apart / spread;
    let error = if spread > 0.0 && share < 1.0 { spread * share * share.sqrt() } else { apart };
    (Part { low, high, value: kronrod * half, error: least.max(error * size) }, least)
}

/// The value, its error and the evaluations. The intervals are a heap with the largest
/// error first.
fn integral(evaluations: usize, tolerance: f64, f: impl Fn(f64) -> f64, a: f64, b: f64) -> (f64, f64, usize) {
    let (first, mut least) = rule(&f, a, b);
    let (mut heap, mut used, mut error) = (vec![first], 21, first.error);
    loop {
        assert!(finite(error), "undefined");
        let exact = if error <= tolerance {
            heap.iter().fold(0.0, |sum, part| sum + part.error)
        } else {
            error
        };
        if exact <= tolerance {
            let value = heap.iter().fold(0.0, |sum, part| sum + part.value);
            return (value, exact, used);
        }
        let top = heap[0];
        let middle = top.low * 0.5 + top.high * 0.5;
        assert!(!(error <= 2.0 * least || middle == top.low || middle == top.high), "stalled");
        assert!(used + 42 <= evaluations, "too many steps");
        let (left, left_least) = rule(&f, top.low, middle);
        let (right, right_least) = rule(&f, middle, top.high);
        used += 42;
        error = exact - top.error + (left.error + right.error);
        least = least.max(left_least + right_least);
        let mut i = 0;
        loop {
            let mut next = 2 * i + 1;
            if next >= heap.len() {
                break;
            }
            if next + 1 < heap.len() && heap[next + 1].error > heap[next].error {
                next += 1;
            }
            if !(heap[next].error > left.error) {
                break;
            }
            heap[i] = heap[next];
            i = next;
        }
        heap[i] = left;
        i = heap.len();
        heap.push(right);
        while i > 0 && right.error > heap[(i - 1) / 2].error {
            heap[i] = heap[(i - 1) / 2];
            i = (i - 1) / 2;
        }
        heap[i] = right;
    }
}

// ---- BFGS

struct Point {
    x: Vec<f64>,
    gradient: Vec<f64>,
    value: f64,
}

impl Point {
    fn new(n: usize) -> Self {
        Point { x: vec![0.0; n], gradient: vec![0.0; n], value: 0.0 }
    }
}

/// Rosenbrock's valley, with its gradient.
fn valley(p: &mut Point) {
    let (x, g) = (&p.x[..], &mut p.gradient[..]);
    p.value = 0.0;
    for w in x.windows(2) {
        let (along, across) = (w[1] - w[0] * w[0], 1.0 - w[0]);
        p.value += 100.0 * along * along + across * across;
    }
    g.fill(0.0);
    for i in (0..x.len() - 1).rev() {
        let (along, across) = (x[i + 1] - x[i] * x[i], 1.0 - x[i]);
        let steep = 100.0 * along + 100.0 * along;
        g[i] = g[i] - (across + across) - steep * x[i] - steep * x[i];
        g[i + 1] += steep;
    }
}

/// A lower point from `start` in the direction `d`, in `found`.
#[allow(clippy::too_many_arguments)]
fn search(
    f: fn(&mut Point),
    start: &Point,
    d: &[f64],
    slope: f64,
    mut step: f64,
    evaluations: usize,
    used: &mut usize,
    found: &mut Point,
    trial: &mut Point,
) -> bool {
    let origin = start.value;
    let noise = 10.0 * UNIT * origin.abs();
    let (mut low, mut at_low, mut slope_low) = (0.0, origin, slope);
    let mut end: Option<(f64, f64, f64)> = None;
    let mut any = false;
    while *used < evaluations {
        for ((t, x), d) in trial.x.iter_mut().zip(&start.x).zip(d) {
            *t = x + step * d;
        }
        f(trial);
        *used += 1;
        let (value, rise) = (trial.value, dot(d, &trial.gradient));
        let usable = finite(value) && finite(rise);
        let level = usable && (value - origin).abs() <= noise;
        let lower = usable
            && (value <= origin + 0.0001 * step * slope || (level && rise <= -0.9998 * slope));
        let enough = lower && rise.abs() <= 0.9 * slope.abs();
        if enough || (lower && (!any || value < found.value)) {
            std::mem::swap(found, trial);
            any = true;
        }
        if enough {
            return true;
        }
        if !lower || (value >= at_low && low > 0.0 && !level) {
            end = Some(if usable { (step, value, rise) } else { (step, f64::INFINITY, 0.0) });
        } else {
            if end.map_or(rise >= 0.0, |(high, _, _)| rise * (high - low) >= 0.0) {
                end = Some((low, at_low, slope_low));
            }
            (low, at_low, slope_low) = (step, value, rise);
        }
        let Some((high, at_high, slope_high)) = end else {
            step *= 4.0;
            continue;
        };
        let width = high - low;
        if width.abs() <= 4.0 * UNIT * high.abs().max(low.abs()) {
            return any;
        }
        let s = slope_low + slope_high - 3.0 * (at_high - at_low) / width;
        let mut root = (s * s - slope_low * slope_high).max(0.0).sqrt();
        if !(width > 0.0) {
            root = 0.0 - root;
        }
        let t = high - width * (slope_high + root - s) / (slope_high - slope_low + 2.0 * root);
        let (one, other) = (low + 0.1 * width, high - 0.1 * width);
        step = if t >= one.min(other) && t <= one.max(other) { t } else { low + 0.5 * width };
    }
    any
}

/// `y = h x`.
fn apply(h: &[f64], x: &[f64], y: &mut [f64]) {
    for (y, row) in y.iter_mut().zip(h.chunks_exact(x.len())) {
        *y = dot(x, row);
    }
}

/// The lowest point and the evaluations.
fn bfgs(evaluations: usize, tolerance: f64, f: fn(&mut Point), start: &[f64]) -> (Point, usize) {
    let n = start.len();
    let (mut now, mut next, mut trial) = (Point::new(n), Point::new(n), Point::new(n));
    let (mut h, mut z) = (vec![0.0; n * n], vec![0.0; n]);
    let (mut d, mut s, mut y) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let (mut used, mut known) = (1, false);
    now.x.copy_from_slice(start);
    f(&mut now);
    loop {
        assert!(finite(now.value) && now.gradient.iter().all(|g| finite(*g)), "undefined");
        let steepest = largest(&now.gradient);
        if steepest <= tolerance {
            return (now, used);
        }
        assert!(used < evaluations, "too many steps");
        let mut first = 1.0;
        if known {
            apply(&h, &now.gradient, &mut d);
        } else {
            d.copy_from_slice(&now.gradient);
            first = (1.0 / steepest).min(1.0);
        }
        for d in &mut d {
            *d = 0.0 - *d;
        }
        let slope = dot(&now.gradient, &d);
        if !(slope < 0.0
            && search(f, &now, &d, slope, first, evaluations, &mut used, &mut next, &mut trial))
        {
            assert!(used < evaluations && known, "stalled");
            known = false;
            continue;
        }
        for i in 0..n {
            s[i] = next.x[i] - now.x[i];
            y[i] = next.gradient[i] - now.gradient[i];
        }
        let product = dot(&s, &y);
        if product > 0.0 {
            if !known {
                h.fill(0.0);
                let scale = product / dot(&y, &y);
                h.iter_mut().step_by(n + 1).for_each(|h| *h = scale);
                known = true;
            }
            apply(&h, &y, &mut z);
            let c = (1.0 + dot(&y, &z) / product) / product;
            for ((row, si), zi) in h.chunks_exact_mut(n).zip(&s).zip(&z) {
                for ((h, sj), zj) in row.iter_mut().zip(&s).zip(&z) {
                    *h += c * si * sj - (zi * sj + si * zj) / product;
                }
            }
        }
        std::mem::swap(&mut now, &mut next);
    }
}

// ---- Levenberg and Marquardt's method, for 4 parameters

type Row = [f64; 4];

/// The differences from every sample, and their derivatives.
fn differences(data: &[(f64, f64)], p: &Row, values: &mut [f64], slopes: &mut [Row]) {
    for ((&(t, y), value), slope) in data.iter().zip(values).zip(slopes) {
        let square = t * t;
        let above = p[0] + p[1] * t;
        let below = 1.0 + p[2] * t + p[3] * square;
        let whole = below * below;
        *value = above / below - y;
        *slope = [
            below / whole,
            t * below / whole,
            (0.0 - above * t) / whole,
            (0.0 - above * square) / whole,
        ];
    }
}

struct Space {
    a: Vec<Row>,
    b: Vec<f64>,
    v: Vec<f64>,
}

/// The step with the smallest sum of squares, by Householder reflections.
fn damped(damping: f64, sizes: &Row, slopes: &[Row], values: &[f64], space: &mut Space) -> Option<Row> {
    let Space { a, b, v } = space;
    let m = values.len();
    let rows = m + 4;
    let root = damping.sqrt();
    let mut scales = [0.0; 4];
    for i in 0..m {
        for j in 0..4 {
            a[i][j] = slopes[i][j] / sizes[j];
        }
        b[i] = 0.0 - values[i];
    }
    for i in 0..4 {
        a[m + i] = [0.0; 4];
        a[m + i][i] = root;
        b[m + i] = 0.0;
    }
    for k in 0..4 {
        for i in k..rows {
            v[i] = a[i][k];
        }
        let size = largest(&v[k..]);
        if size == 0.0 {
            continue;
        }
        for v in &mut v[k..] {
            *v /= size;
        }
        let length = dot(&v[k..], &v[k..]).sqrt();
        let head = v[k];
        let next = if head > 0.0 { -length } else { length };
        let by = head - next;
        let scale = (next - head) / next;
        for i in k + 1..rows {
            v[i] /= by;
            a[i][k] = v[i];
        }
        a[k][k] = size * next;
        let mut sums = a[k];
        for i in k + 1..rows {
            for j in k + 1..4 {
                sums[j] += v[i] * a[i][j];
            }
        }
        for j in k + 1..4 {
            a[k][j] -= scale * sums[j];
        }
        for i in k + 1..rows {
            let factor = scale * v[i];
            for j in k + 1..4 {
                a[i][j] -= factor * sums[j];
            }
        }
        scales[k] = scale;
    }
    if (0..4).any(|k| a[k][k] == 0.0) {
        return None;
    }
    for k in 0..4 {
        let mut sum = b[k];
        for i in k + 1..rows {
            sum += a[i][k] * b[i];
        }
        let step = scales[k] * sum;
        b[k] -= step;
        for i in k + 1..rows {
            b[i] -= step * a[i][k];
        }
    }
    for i in (0..4).rev() {
        let mut rest = b[i];
        for j in i + 1..4 {
            rest -= b[j] * a[i][j];
        }
        b[i] = rest / a[i][i];
    }
    Some(std::array::from_fn(|j| b[j] / sizes[j]))
}

/// The parameters, the size of the differences and the evaluations.
fn least_squares(evaluations: usize, tolerance: f64, data: &[(f64, f64)], start: Row) -> (Row, f64, usize) {
    let m = data.len();
    let mut x = start;
    let mut most = [0.0f64; 4];
    let (mut values, mut slopes) = (vec![0.0; m], vec![[0.0; 4]; m]);
    let (mut next_values, mut next_slopes) = (vec![0.0; m], vec![[0.0; 4]; m]);
    let mut space = Space { a: vec![[0.0; 4]; m + 4], b: vec![0.0; m + 4], v: vec![0.0; m + 4] };
    differences(data, &x, &mut values, &mut slopes);
    let mut size = norm(values.iter().copied());
    let (mut damping, mut growth, mut used) = (1e-12f64, 2.0, 1);
    loop {
        for j in 0..4 {
            most[j] = most[j].max(norm(slopes.iter().map(|row| row[j])));
        }
        assert!(finite(size), "undefined");
        let sizes = most.map(|s| if s > 0.0 { s } else { 1.0 });
        let p = damped(damping, &sizes, &slopes, &values, &mut space).expect("stalled");
        let next: Row = std::array::from_fn(|j| x[j] + p[j]);
        if damping <= 0.01 && (0..4).all(|j| p[j].abs() <= tolerance * x[j].abs()) {
            return (next, size, used);
        }
        assert!(next != x && !(damping > 1e30), "stalled");
        assert!(used < evaluations, "too many steps");
        differences(data, &next, &mut next_values, &mut next_slopes);
        used += 1;
        let next_size = norm(next_values.iter().copied());
        let expected = &mut space.v[..m];
        for ((e, row), value) in expected.iter_mut().zip(&slopes).zip(&values) {
            *e = dot(row, &p) + value;
        }
        let expected = norm(expected.iter().copied());
        let promised = (size - expected) * (size + expected);
        let gained = (size - next_size) * (size + next_size);
        let good = finite(next_size);
        let level =
            good && gained.abs() <= 1e-14 * size * size && promised <= 1e-13 * size * size;
        let lower = good && gained >= 0.0 && (promised <= 0.0 || gained > 0.0001 * promised);
        if lower {
            let share = if promised > 0.0 { 2.0 * gained / promised - 1.0 } else { 1.0 };
            damping = (damping * (1.0 - share * share * share).max(1.0 / 3.0)).max(1e-20);
        } else if level {
            damping = (damping / 3.0).max(1e-20);
        } else {
            damping *= growth;
            growth *= 2.0;
            continue;
        }
        growth = 2.0;
        x = next;
        size = next_size;
        std::mem::swap(&mut values, &mut next_values);
        std::mem::swap(&mut slopes, &mut next_slopes);
    }
}

// ---- two bodies by Dormand and Prince's method, and by Runge and Kutta's

const TURN: f64 = 6.283185307179586;
const START: [f64; 4] = [0.5, 0.0, 0.0, 1.7320508075688772];

fn orbit(x: &[f64; 4]) -> [f64; 4] {
    let square = x[0] * x[0] + x[1] * x[1];
    let cube = square * square.sqrt();
    [x[2], x[3], 0.0 - x[0] / cube, 0.0 - x[1] / cube]
}

const SHARES: [&[f64]; 7] = [
    &[],
    &[0.2],
    &[3.0 / 40.0, 9.0 / 40.0],
    &[44.0 / 45.0, -56.0 / 15.0, 32.0 / 9.0],
    &[19372.0 / 6561.0, -25360.0 / 2187.0, 64448.0 / 6561.0, -212.0 / 729.0],
    &[9017.0 / 3168.0, -355.0 / 33.0, 46732.0 / 5247.0, 49.0 / 176.0, -5103.0 / 18656.0],
    &[35.0 / 384.0, 0.0, 500.0 / 1113.0, 125.0 / 192.0, -2187.0 / 6784.0, 11.0 / 84.0],
];
const ERRORS: [f64; 7] = [
    71.0 / 57600.0,
    0.0,
    -71.0 / 16695.0,
    71.0 / 1920.0,
    -17253.0 / 339200.0,
    22.0 / 525.0,
    -0.025,
];

fn unit_of(tolerance: f64, x: f64) -> f64 {
    tolerance * x.abs().max(1.0)
}

/// The square root of the mean square of `f`.
fn mean(n: usize, f: impl Fn(usize) -> f64) -> f64 {
    let mut sum = 0.0;
    for i in 0..n {
        let x = f(i);
        sum += x * x;
    }
    (sum / n as f64).sqrt()
}

/// The sum of the slopes `k` of element `i`, each times its share.
fn mixed(shares: &[f64], k: &[[f64; 4]; 7], i: usize) -> f64 {
    let mut sum = 0.0;
    for (share, k) in shares.iter().zip(k) {
        sum += share * k[i];
    }
    sum
}

/// The first length to try, for times that rise.
fn beginning<const N: usize>(
    f: impl Fn(&[f64; N]) -> [f64; N],
    tolerance: f64,
    span: f64,
    y: &[f64; N],
    slope: &[f64; N],
) -> f64 {
    let unit = y.map(|y| unit_of(tolerance, y));
    let place = mean(N, |i| y[i] / unit[i]);
    let speed = mean(N, |i| slope[i] / unit[i]);
    let small = if place < 1e-5 || speed < 1e-5 { 1e-6 } else { 0.01 * place / speed };
    let small = small.min(span.abs());
    let next = f(&std::array::from_fn(|i| y[i] + small * slope[i]));
    let bend = mean(N, |i| (next[i] - slope[i]) / unit[i]) / small;
    let most = speed.max(bend);
    let long = if most <= 1e-15 { (small * 0.001).max(1e-6) } else { raised(0.2, 0.01 / most) };
    let long = (100.0 * small).min(long).min(span.abs());
    if finite(long) && long > 0.0 {
        long
    } else {
        small
    }
}

/// The values at the end and the evaluations.
fn adaptive(steps: usize, tolerance: f64, end: f64, start: [f64; 4]) -> ([f64; 4], usize) {
    let (mut time, mut y, mut before, mut held) = (0.0f64, start, 1e-4, false);
    let mut k = [[0.0; 4]; 7];
    k[0] = orbit(&y);
    let mut h = beginning(orbit, tolerance, end, &y, &k[0]);
    for used in 1..=steps {
        let left = end - time;
        let last = left.abs() <= 1.01 * h.abs();
        if last {
            h = left;
        }
        let mut next = y;
        for s in 1..=6 {
            next = std::array::from_fn(|i| y[i] + h * mixed(SHARES[s], &k, i));
            k[s] = orbit(&next);
        }
        let error = mean(4, |i| {
            h * mixed(&ERRORS, &k, i) / unit_of(tolerance, y[i].abs().max(next[i].abs()))
        });
        let shrink = raised(0.17, error) / 0.9;
        if error <= 1.0 {
            if last {
                return (next, 2 + 6 * used);
            }
            time += h;
            y = next;
            let growth = if error > 0.0 { raised(0.04, before) / shrink } else { 10.0 };
            h *= growth.min(if held { 1.0 } else { 10.0 }).max(0.2);
            k[0] = k[6];
            before = error.max(1e-4);
            held = false;
        } else {
            let share = if finite(error) { (1.0 / shrink).max(0.2) } else { 0.1 };
            assert!((h * share).abs() > 16.0 * UNIT * time.abs().max(left.abs()), "stalled");
            h *= share;
            held = true;
        }
    }
    panic!("too many steps");
}

fn rk4(steps: usize, h: f64, start: [f64; 4]) -> [f64; 4] {
    let (half, sixth) = (h / 2.0, h / 6.0);
    let mut x = start;
    for _ in 0..steps {
        let first = orbit(&x);
        let second = orbit(&std::array::from_fn(|i| x[i] + half * first[i]));
        let third = orbit(&std::array::from_fn(|i| x[i] + half * second[i]));
        let last = orbit(&std::array::from_fn(|i| x[i] + h * third[i]));
        x = std::array::from_fn(|i| {
            x[i] + sixth * (first[i] + 2.0 * second[i] + 2.0 * third[i] + last[i])
        });
        assert!(x.iter().all(|x| finite(*x)), "undefined");
    }
    x
}

// ---- Robertson's reactions by the Radau IIA method of order 5

const ROOT6: f64 = 2.449489742783178;
const EARLY: f64 = (4.0 - ROOT6) / 10.0;
const LATE: f64 = (4.0 + ROOT6) / 10.0;
const SINGLE: f64 = 3.6378342527444957;
const EVEN: f64 = 2.6810828736277521;
const ODD: f64 = 3.0504301992474105;

fn to_stages([a, b, c]: [f64; 3]) -> [f64; 3] {
    [
        0.091232394870892942792 * a - 0.14125529502095420843 * b - 0.030029194105147424492 * c,
        0.24171793270710701896 * a + 0.20412935229379993199 * b + 0.38294211275726193779 * c,
        0.96604818261509293619 * a + b,
    ]
}

fn to_parts([a, b, c]: [f64; 3]) -> [f64; 3] {
    [
        4.3255798900631553510 * a + 0.33919925181580986954 * b + 0.54177053993587487119 * c,
        -4.1787185915519047273 * a - 0.32768282076106238708 * b + 0.47662355450055045196 * c,
        -0.50287263494578687595 * a + 2.5719269498556054292 * b - 0.59603920482822492497 * c,
    ]
}

fn reactions(x: &[f64; 3]) -> [f64; 3] {
    let (slow, fast) = (0.04 * x[0], 1e4 * x[1] * x[2]);
    let square = 3e7 * x[1] * x[1];
    [fast - slow, slow - fast - square, square]
}

fn reaction_slopes(x: &[f64; 3]) -> [[f64; 3]; 3] {
    let (by_b, by_c, square) = (1e4 * x[2], 1e4 * x[1], 3e7 * x[1] + 3e7 * x[1]);
    [[0.0 - 0.04, by_b, by_c], [0.04, 0.0 - by_b - square, 0.0 - by_c], [0.0, square, 0.0]]
}

struct Lu<const N: usize> {
    a: [[f64; N]; N],
    order: [usize; N],
}

fn lu<const N: usize>(mut a: [[f64; N]; N]) -> Option<Lu<N>> {
    let mut order = std::array::from_fn(|i| i);
    let mut best = 0;
    for i in 1..N {
        if a[i][0].abs() > a[best][0].abs() {
            best = i;
        }
    }
    for k in 0..N {
        let (pivot, mut most) = (a[best][k], 0.0f64);
        if pivot == 0.0 {
            return None;
        }
        a.swap(k, best);
        order.swap(k, best);
        let above = a[k];
        for i in k + 1..N {
            let factor = a[i][k] / pivot;
            a[i][k] = factor;
            for j in k + 1..N {
                a[i][j] -= factor * above[j];
            }
            if i == k + 1 || a[i][k + 1].abs() > most.abs() {
                (best, most) = (i, a[i][k + 1]);
            }
        }
    }
    Some(Lu { a, order })
}

impl<const N: usize> Lu<N> {
    fn solve(&self, b: &[f64; N]) -> [f64; N] {
        let mut x = [0.0; N];
        for i in 0..N {
            x[i] = b[self.order[i]];
            for j in 0..i {
                x[i] -= x[j] * self.a[i][j];
            }
        }
        for i in (0..N).rev() {
            for j in i + 1..N {
                x[i] -= x[j] * self.a[i][j];
            }
            x[i] /= self.a[i][i];
        }
        x
    }
}

fn systems(h: f64, slopes: &[[f64; 3]; 3]) -> Option<(Lu<3>, Lu<6>)> {
    let less = |by: f64, i: usize, j: usize| if i == j { by / h - slopes[i][j] } else { 0.0 - slopes[i][j] };
    let small = std::array::from_fn(|i| std::array::from_fn(|j| less(SINGLE, i, j)));
    let large = std::array::from_fn(|row| {
        std::array::from_fn(|col| {
            if (row < 3) == (col < 3) {
                less(EVEN, row % 3, col % 3)
            } else if row == col + 3 {
                ODD / h
            } else if col == row + 3 {
                0.0 - ODD / h
            } else {
                0.0
            }
        })
    });
    Some((lu(small)?, lu(large)?))
}

fn curved([a, b, c]: [f64; 3], s: f64) -> f64 {
    let last = (b - c) / (LATE - 1.0);
    let between = (a - b) / (EARLY - LATE);
    let bend = (between - last) / (EARLY - 1.0);
    let twist = bend - (between - a / EARLY) / LATE;
    s * (last + (s - (LATE - 1.0)) * (bend + (s - (EARLY - 1.0)) * twist))
}

/// Newton's method for the stages: also how fast it converged, and in how many rounds.
fn newton(
    precise: f64,
    unit: &[f64; 3],
    h: f64,
    y: &[f64; 3],
    (small, large): &(Lu<3>, Lu<6>),
    mut stages: [[f64; 3]; 3],
) -> (Option<[[f64; 3]; 3]>, f64, usize) {
    let mut parts = stages.map(to_parts);
    let (mut before, mut rate) = (0.0, 0.0f64);
    for k in 1..=7 {
        let speeds: [[f64; 3]; 3] =
            std::array::from_fn(|s| reactions(&std::array::from_fn(|i| y[i] + stages[i][s])));
        let (mut one, mut two) = ([0.0; 3], [0.0; 6]);
        for i in 0..3 {
            let [a, b, c] = to_parts([speeds[0][i], speeds[1][i], speeds[2][i]]);
            let [p, q, r] = parts[i];
            one[i] = a - SINGLE * p / h;
            two[i] = b - (EVEN * q - ODD * r) / h;
            two[3 + i] = c - (EVEN * r + ODD * q) / h;
        }
        let (one, two) = (small.solve(&one), large.solve(&two));
        let change = mean(9, |i| if i < 3 { one[i] / unit[i] } else { two[i - 3] / unit[i % 3] });
        rate = match k {
            1 => 0.0,
            2 => change / before,
            _ => (rate * (change / before)).sqrt(),
        };
        let left = if k == 1 { change } else { rate / (1.0 - rate) * change };
        let settled = change <= 0.01 * precise || (k > 1 && rate < 0.99 && left <= precise);
        let hopeless = k > 1
            && !settled
            && (rate >= 0.99 || left * raised((7 - k) as f64, rate) > precise);
        if !finite(change) || hopeless {
            return (None, rate, k);
        }
        for i in 0..3 {
            let [p, q, r] = parts[i];
            parts[i] = [p + one[i], q + two[i], r + two[3 + i]];
            stages[i] = to_stages(parts[i]);
        }
        if settled {
            return (Some(stages), rate, k);
        }
        before = change;
    }
    (None, rate, 7)
}

/// The values at the end, the steps and the evaluations.
fn stiff(steps: usize, tolerance: f64, end: f64, start: [f64; 3]) -> ([f64; 3], usize, usize) {
    let inner = 0.1 * raised(2.0 / 3.0, tolerance);
    let precise = (10.0 * UNIT / inner).max(inner.sqrt().min(0.03));
    let (mut time, mut y, mut slope, mut slopes) =
        (0.0f64, start, reactions(&start), reaction_slopes(&start));
    let (mut last, mut fresh, mut held, mut evaluations) = (None, true, false, 4);
    let mut h = beginning(reactions, inner, end, &y, &slope);
    for used in 1..=steps {
        assert!(h.abs() > 16.0 * UNIT * time.abs().max((end - time).abs()), "stalled");
        let left = end - time;
        let done = left.abs() <= 1.01 * h.abs();
        if done {
            h = left;
        }
        let unit = y.map(|y| unit_of(inner, y));
        let guess = match last {
            None => [[0.0; 3]; 3],
            Some((length, stages)) => {
                let ratio = h / length;
                let stages: [[f64; 3]; 3] = stages;
                stages.map(|s| [curved(s, EARLY * ratio), curved(s, LATE * ratio), curved(s, ratio)])
            }
        };
        let factors = systems(h, &slopes);
        let (found, rate, rounds) = match &factors {
            None => (None, 1.0, 0),
            Some(factors) => newton(precise, &unit, h, &y, factors, guess),
        };
        evaluations += 3 * rounds;
        let (Some((small, _)), Some(stages)) = (&factors, found) else {
            if fresh {
                h *= 0.5;
            } else {
                (slope, slopes) = (reactions(&y), reaction_slopes(&y));
                evaluations += 3;
            }
            (fresh, held) = (true, true);
            continue;
        };
        let rest: [f64; 3] = std::array::from_fn(|i| {
            let [a, b, c] = stages[i];
            ((-7.0 * ROOT6 - 13.0) * a + (7.0 * ROOT6 - 13.0) * b - c) / (3.0 * h)
        });
        let missed = small.solve(&std::array::from_fn(|i| rest[i] + slope[i]));
        let mut error = mean(3, |i| missed[i] / unit[i]);
        if error >= 1.0 && (held || last.is_none()) {
            let speeds = reactions(&std::array::from_fn(|i| y[i] + missed[i]));
            let missed = small.solve(&std::array::from_fn(|i| rest[i] + speeds[i]));
            error = mean(3, |i| missed[i] / unit[i]);
            evaluations += 1;
        }
        let safe = 0.9 * 15.0 / (14.0 + rounds as f64);
        let growth = if !(error > 0.0) {
            8.0
        } else if finite(error) {
            (safe / raised(0.25, error)).min(8.0).max(0.2)
        } else {
            0.1
        };
        if !(error < 1.0) {
            h *= growth.min(0.9);
            held = true;
            continue;
        }
        y = std::array::from_fn(|i| y[i] + stages[i][2]);
        time = if done { end } else { time + h };
        let keep = rate <= 0.001 && rounds <= 2;
        slope = reactions(&y);
        if !keep {
            slopes = reaction_slopes(&y);
        }
        evaluations += if keep { 1 } else { 3 };
        if done {
            return (y, used, evaluations);
        }
        last = Some((h, stages));
        h *= if held { growth.min(1.0) } else { growth };
        (fresh, held) = (!keep, false);
    }
    panic!("too many steps");
}

fn timed(repeats: usize, work: impl Fn(u64) -> u64) {
    let start = Instant::now();
    let mut check = 0;
    for _ in 0..repeats {
        check = work(check);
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
    let size = n as f64;
    match workload.as_str() {
        "spline" => {
            let xs: Vec<f64> = (0..n).map(|i| i as f64 + (i * i % 7) as f64 * 0.1).collect();
            let ys: Vec<f64> = (0..n).map(|i| ((31 * i + 17 * (i % 101)) % 1009) as f64).collect();
            timed(repeats, |check| curve(check, &xs, &ys));
        }
        "integral" => timed(repeats, |check| {
            let wave = |x: f64| sin_pi(size * x * x);
            let (value, error, used) = integral(1_000_000, 1e-10, wave, 0.0, 1.0);
            mix_all(check, &[value, error, used as f64])
        }),
        "bfgs" => {
            let start: Vec<f64> = (0..n).map(|i| if i % 2 == 0 { -1.2 } else { 1.0 }).collect();
            timed(repeats, |check| {
                let (point, used) = bfgs(10000, 1e-8, valley, &start);
                mix_all(mix_all(check, &[point.value, used as f64]), &point.x)
            });
        }
        "fit" => {
            let sample = |i: usize| {
                let t = 10.0 * i as f64 / size;
                let y = (1.0 + 2.0 * t) / (1.0 + 0.5 * t + 0.1 * (t * t));
                (t, y + ((i * 37 % 101) as f64 - 50.0) * 0.0002)
            };
            let data: Vec<(f64, f64)> = (0..n).map(sample).collect();
            timed(repeats, |check| {
                let (x, value, used) = least_squares(200, 1e-10, &data, [0.5, 1.0, 0.2, 0.2]);
                mix_all(mix_all(check, &[value, used as f64]), &x)
            });
        }
        "adaptive" => timed(repeats, |check| {
            let (y, used) = adaptive(10_000_000, 1e-10, size * TURN, START);
            mix_all(mix_all(mix(check, used as f64), &START), &y)
        }),
        "rk4" => timed(repeats, |check| mix_all(check, &rk4(1000 * n, TURN / 1000.0, START))),
        "stiff" => timed(repeats, |check| {
            let start = [1.0, 0.0, 0.0];
            let (y, steps, used) = stiff(100_000, 1e-6, size, start);
            mix_all(mix_all(mix_all(check, &[steps as f64, used as f64]), &start), &y)
        }),
        _ => panic!("unknown workload"),
    }
}
