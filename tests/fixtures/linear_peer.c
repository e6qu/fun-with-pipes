/* The workloads of linear_peer.fwp, with the same algorithms and results as
 * lib/linear.fwp, lib/fourier.fwp and lib/sparse.fwp. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static void *space(size_t bytes) {
    void *p = malloc(bytes ? bytes : 1);
    if (!p) abort();
    return p;
}

static double *numbers(size_t count) { return space(count * sizeof(double)); }

static double *zeros(size_t count) {
    double *x = numbers(count);
    memset(x, 0, count * sizeof *x);
    return x;
}

static uint64_t mix(uint64_t check, double x) {
    uint64_t bits;
    memcpy(&bits, &x, sizeof bits);
    return (check ^ bits) * 0x100000001b3u;
}

static uint64_t mix_total(uint64_t check, int64_t count, const double *x) {
    double total = 0.0;
    for (int64_t i = 0; i < count; i++) total = total + x[i];
    return mix(check, total);
}

/* ---- ranges of numbers */

static double dot(const double *x, const double *y, int64_t count) {
    double sum = 0.0;
    for (int64_t i = 0; i < count; i++) sum += x[i] * y[i];
    return sum;
}

/* x -= factor * y */
static void less(double *x, double factor, const double *y, int64_t count) {
    for (int64_t i = 0; i < count; i++) x[i] = x[i] - factor * y[i];
}

static void exchange(double *x, double *y, int64_t count) {
    if (x == y) return;
    for (int64_t i = 0; i < count; i++) { double t = x[i]; x[i] = y[i]; y[i] = t; }
}

static double largest(const double *x, int64_t count) {
    double best = 0.0;
    for (int64_t i = 0; i < count; i++) if (fabs(x[i]) > best) best = fabs(x[i]);
    return best;
}

static int finite_all(const double *x, int64_t count) {
    int good = 1;
    for (int64_t i = 0; i < count; i++) good &= x[i] - x[i] == 0.0;
    return good;
}

/* ---- LU with partial pivoting */

/* 0 for a singular matrix. `a` is replaced by the factors. */
static int lu(int64_t n, double *a, int64_t *order) {
    for (int64_t i = 0; i < n; i++) order[i] = i;
    int64_t best = 0;
    for (int64_t i = 1; i < n; i++) if (fabs(a[i * n]) > fabs(a[best * n])) best = i;
    for (int64_t k = 0; k < n; k++) {
        double pivot = a[best * n + k];
        if (pivot == 0.0) return 0;
        exchange(a + k * n, a + best * n, n);
        int64_t t = order[k]; order[k] = order[best]; order[best] = t;
        const double *above = a + k * n + k + 1;
        double most = 0.0;
        for (int64_t i = k + 1; i < n; i++) {
            double *row = a + i * n + k, factor = row[0] / pivot;
            row[0] = factor;
            less(row + 1, factor, above, n - k - 1);
            if (k + 1 < n && (i == k + 1 || fabs(row[1]) > fabs(most))) { best = i; most = row[1]; }
        }
    }
    return 1;
}

static double *solve(int64_t n, const double *a, const int64_t *order, const double *b) {
    double *x = zeros(n);
    for (int64_t i = 0; i < n; i++) {
        double rest = b[order[i]];
        for (int64_t j = 0; j < i; j++) rest = rest - x[j] * a[i * n + j];
        x[i] = rest;
    }
    for (int64_t i = n - 1; i >= 0; i--) {
        double rest = x[i];
        for (int64_t j = i + 1; j < n; j++) rest = rest - x[j] * a[i * n + j];
        x[i] = rest / a[i * n + i];
    }
    return x;
}

/* ---- symmetric eigenvalues */

#define UNIT 0.00000000000000011102230246251565
#define FLOOR 1e-291
#define HEADROOM 1267650600228229401496703205376.0

/* The largest power of two that is not above `x`, or 1 for zero. */
static double power_of(double x) {
    double power = 1.0;
    if (x == 0.0) return power;
    for (;;) {
        if (power > x) power = power / 2.0;
        else if (power * 2.0 > x) return power;
        else power = power * 2.0;
    }
}

/* Makes `v` of `x`, and gives the first number after reflecting and the scale. */
static double reflector(double *x, int64_t count, double size, double *scale) {
    for (int64_t i = 0; i < count; i++) x[i] = x[i] / size;
    double length = sqrt(dot(x, x, count)), head = x[0];
    double next = head > 0.0 ? -length : length, by = head - next;
    *scale = (next - head) / next;
    for (int64_t i = 1; i < count; i++) x[i] = x[i] / by;
    x[0] = 1.0;
    return size * next;
}

/* x, y = c x - s y, s x + c y */
static void turn_rows(double *x, double *y, int64_t count, double s, double c) {
    for (int64_t i = 0; i < count; i++) {
        double p = x[i], q = y[i];
        x[i] = c * p - s * q;
        y[i] = s * p + c * q;
    }
}

static void tridiagonal(int64_t n, double *a, double *beside, double *scales, double *w) {
    for (int64_t k = 0; k + 1 < n; k++) {
        double *v = a + k * n + k + 1, scale;
        int64_t count = n - k - 1;
        if (largest(v + 1, count - 1) == 0.0) { beside[k] = v[0]; continue; }
        beside[k] = reflector(v, count, largest(v, count), &scale);
        scales[k] = scale;
        for (int64_t i = 0; i < count; i++) w[i] = scale * dot(v + (i + 1) * n, v, count);
        double part = scale * dot(w, v, count) / 2.0;
        less(w, part, v, count);
        for (int64_t i = 0; i < count; i++) {
            double *row = v + (i + 1) * n, p = v[i], q = w[i];
            for (int64_t j = 0; j < count; j++) row[j] = row[j] - p * w[j] - q * v[j];
        }
    }
}

/* Replaces the reflections by their product, transposed. */
static void multiply_back(int64_t n, const double *scales, double *a) {
    for (int64_t k = n - 1; k >= 0; k--) {
        double *v = a + k * n + k + 1;
        int64_t count = n - k - 1;
        for (int64_t i = k + 1; i < n; i++) {
            double *row = a + i * n + k + 1;
            less(row, scales[k] * dot(row, v, count), v, count);
            row[-1] = 0.0;
        }
        for (int64_t j = 0; j < count; j++) v[j] = 0.0;
        v[-1] = 1.0;
    }
}

static double length_of(double x, double y) {
    double most = fabs(x) > fabs(y) ? fabs(x) : fabs(y);
    if (most == 0.0) return 0.0;
    x = x / most;
    y = y / most;
    return most * sqrt(x * x + y * y);
}

static int ql(int64_t n, double *diagonal, double *beside, double *a) {
    const double least = sqrt(FLOOR);
    int steps = 0;
    for (int64_t l = 0; l < n;) {
        int64_t m = l;
        while (m + 1 < n) {
            double near = fabs(diagonal[m]) + fabs(diagonal[m + 1]), e = fabs(beside[m]);
            if (!(e > UNIT * near && e > least)) break;
            m++;
        }
        if (m == l) { l++; steps = 0; continue; }
        if (steps == 60) return 0;
        steps++;
        double start = diagonal[l], e = beside[l];
        double g = (diagonal[l + 1] - start) / (2.0 * e), r = sqrt(g * g + 1.0);
        g = diagonal[m] - start + e / (g > 0.0 ? g + r : g - r);
        double s = 1.0, c = 1.0, p = 0.0;
        for (int64_t i = m - 1; i >= l; i--) {
            double f = s * beside[i], b = c * beside[i];
            r = length_of(f, g);
            beside[i + 1] = r;
            double below = diagonal[i + 1] - p;
            if (r == 0.0) {
                diagonal[i + 1] = below;
                beside[m] = 0.0;
                break;
            }
            s = f / r;
            c = g / r;
            double d = diagonal[i], t = (d - below) * s + 2.0 * c * b;
            p = s * t;
            g = c * t - b;
            diagonal[i + 1] = below + p;
            turn_rows(a + i * n, a + (i + 1) * n, n, s, c);
            if (i == l) {
                diagonal[l] = d - p;
                beside[l] = g;
                beside[m] = 0.0;
            }
        }
    }
    return 1;
}

/* Replaces `a` by the eigenvectors, one column each; gives the eigenvalues. */
static double *eigen(int64_t n, double *a) {
    if (!finite_all(a, n * n)) abort();
    double power = power_of(largest(a, n * n));
    for (int64_t i = 0; i < n * n; i++) a[i] = a[i] / power;
    double *beside = zeros(n), *scales = zeros(n), *w = numbers(n), *values = numbers(n);
    tridiagonal(n, a, beside, scales, w);
    for (int64_t i = 0; i < n; i++) values[i] = a[i * n + i];
    multiply_back(n, scales, a);
    if (!ql(n, values, beside, a)) abort();
    for (int64_t k = 0; k < n; k++) {
        int64_t least = k;
        for (int64_t i = k + 1; i < n; i++) if (values[least] - values[i] > 0.0) least = i;
        exchange(values + k, values + least, 1);
        exchange(a + k * n, a + least * n, n);
    }
    for (int64_t i = 0; i < n; i++)
        for (int64_t j = i + 1; j < n; j++) exchange(a + i * n + j, a + j * n + i, 1);
    for (int64_t i = 0; i < n; i++) values[i] = values[i] * power;
    free(beside); free(scales); free(w);
    return values;
}

/* ---- singular values */

#define SMALL (UNIT * UNIT * (UNIT * UNIT))

static double length(const double *x, int64_t count) {
    double squares = dot(x, x, count);
    if (squares > SMALL) return sqrt(squares);
    double most = largest(x, count), sum = 0.0;
    if (!(most > FLOOR)) return 0.0;
    for (int64_t i = 0; i < count; i++) sum += x[i] / most * (x[i] / most);
    return sqrt(sum) * most;
}

static double cosine(double p, double q, const double *x, const double *y, int64_t count) {
    if (p * q > SMALL) return dot(x, y, count) / p / q;
    double sum = 0.0;
    for (int64_t i = 0; i < count; i++) sum += x[i] / p * (y[i] / q);
    return sum;
}

static void reflect_rows(double *v, int64_t rows, int64_t width, int64_t count, double scale) {
    for (int64_t i = 1; i <= rows; i++) {
        double *row = v + i * width;
        less(row, scale * dot(row, v, count), v, count);
    }
}

static int jacobi(int64_t n, double *work, double *lengths) {
    const int64_t width = 2 * n;
    const double enough = UNIT * sqrt((double)n);
    for (int64_t i = 0; i < n; i++) lengths[i] = length(work + i * width + n, n);
    for (int pass = 0;; pass++) {
        int turned = 0;
        for (int64_t i = 0; i + 1 < n; i++)
            for (int64_t j = i + 1; j < n; j++) {
                double p = lengths[i], q = lengths[j];
                double *x = work + i * width, *y = work + j * width;
                double cos = p == 0.0 || q == 0.0 ? 0.0 : cosine(p, q, x + n, y + n, n);
                if (fabs(cos) > enough) {
                    turned = 1;
                    if (p * FLOOR > q) { lengths[j] = 0.0; continue; }
                    double z = (q / p - p / q) / (2.0 * cos), t;
                    if (fabs(z * UNIT) > 1.0) t = 1.0 / (2.0 * z);
                    else {
                        double r = sqrt(1.0 + z * z);
                        t = z > 0.0 ? 1.0 / (z + r) : 1.0 / (z - r);
                    }
                    double c = 1.0 / sqrt(1.0 + t * t);
                    turn_rows(x, y, width, c * t, c);
                    lengths[i] = p = length(x + n, n);
                    lengths[j] = q = length(y + n, n);
                }
                if (q > p) {
                    lengths[i] = q;
                    lengths[j] = p;
                    exchange(x, y, width);
                }
            }
        if (!turned) return 1;
        if (pass == 40) return 0;
    }
}

/* The parts of a square matrix without singular values of zero. */
static double *svd(int64_t n, const double *a, double *left, double *right) {
    if (!finite_all(a, n * n)) abort();
    const int64_t width = 2 * n;
    double power = power_of(largest(a, n * n));
    double *work = zeros(n * width), *diagonal = zeros(n), *scales = zeros(n);
    int64_t *order = space(n * sizeof *order);
    for (int64_t j = 0; j < n; j++)
        for (int64_t i = 0; i < n; i++) work[j * width + i] = a[i * n + j] / power * HEADROOM;
    for (int64_t i = 0; i < n; i++) order[i] = i;
    for (int64_t k = 0; k < n; k++) {
        int64_t count = n - k, best = k;
        double longest = length(work + k * width + k, count);
        for (int64_t i = k + 1; i < n; i++) {
            double l = length(work + i * width + k, count);
            if (l > longest) { best = i; longest = l; }
        }
        double *v = work + k * width + k;
        exchange(work + k * width, work + best * width, n);
        int64_t t = order[k]; order[k] = order[best]; order[best] = t;
        double size = largest(v, count);
        if (!(size > FLOOR)) abort();
        diagonal[k] = reflector(v, count, size, &scales[k]);
        reflect_rows(v, n - k - 1, width, count, scales[k]);
    }
    for (int64_t i = 0; i < n; i++) {
        for (int64_t j = 0; j < i; j++) {
            work[j * width + n + i] = work[i * width + j];
            work[i * width + j] = 0.0;
        }
        work[i * width + n + i] = diagonal[i];
    }
    for (int64_t k = n - 1; k >= 0; k--) {
        double *v = work + k * width + k;
        reflect_rows(v, n - k - 1, width, n - k, scales[k]);
        for (int64_t i = 0; i < n - k; i++) v[i] = -(scales[k] * v[i]);
        v[0] = v[0] + 1.0;
    }
    if (!jacobi(n, work, diagonal)) abort();
    for (int64_t j = 0; j < n; j++) {
        if (diagonal[j] == 0.0) abort();
        for (int64_t k = 0; k < n; k++) {
            left[k * n + j] = work[j * width + k];
            right[order[k] * n + j] = work[j * width + n + k] / diagonal[j];
        }
    }
    for (int64_t i = 0; i < n; i++) diagonal[i] = diagonal[i] / HEADROOM * power;
    free(work); free(scales); free(order);
    return diagonal;
}

typedef struct { double *re, *im; } pair;

static pair pairs(size_t count) { return (pair){numbers(count), numbers(count)}; }

static void discard(pair x) { free(x.re); free(x.im); }

/* ---- the sine and cosine of pi r, for r from -1/4 to 1/4 */

static double leading(double x) {
    uint64_t bits;
    memcpy(&bits, &x, sizeof bits);
    bits &= 0xffffffff00000000u;
    memcpy(&x, &bits, sizeof x);
    return x;
}

static double product(double a, double b, double *rest) {
    double p = a * b, c = leading(a), d = leading(b);
    *rest = (a - c) * (b - d) - (p - c * d - (a - c) * d - c * (b - d));
    return p;
}

static double half_turns(double r, double *y) {
    double x = product(r, 3.141592653589793, y);
    *y = *y + r * 1.2246467991473532e-16;
    return x;
}

static double sin_part(double r) {
    if (fabs(r) < 1.0e-9) return r * 3.141592653589793;
    double y, x = half_turns(r, &y), z = x * x, w = z * z;
    double s = 0.00833333333332249 + z * (-0.0001984126982985795 + z * 2.7557313707070068e-06) +
               z * w * (-2.5050760253406863e-08 + z * 1.58969099521155e-10);
    double v = z * x;
    return x - (z * (0.5 * y - v * s) - y - v * -0.16666666666666632);
}

static double cos_part(double r) {
    double y, rest, x = half_turns(r, &y), z = product(x, x, &rest), w = z * z;
    double s = z * (0.0416666666666666 + z * (-0.001388888888887411 + z * 2.480158728947673e-05)) +
               w * w * (-2.7557314351390663e-07 +
                        z * (2.087572321298175e-09 + z * -1.1359647557788195e-11));
    double half = 0.5 * z, first = 1.0 - half;
    return first + (1.0 - first - half + (z * s - (x * y + 0.5 * rest)));
}

static double quarters(double x, double *r) {
    double size = fabs(x), y = size - 2.0 * floor(size * 0.5);
    double n = floor(2.0 * y + 0.49999999999999994);
    *r = y - 0.5 * n;
    return n;
}

static double sin_pi(double x) {
    double r, n = quarters(x, &r);
    double value = n == 1.0 ? cos_part(r) : n == 2.0 ? 0.0 - sin_part(r)
                 : n == 3.0 ? 0.0 - cos_part(r) : sin_part(r);
    return signbit(x) ? -value : value;
}

static double cos_pi(double x) {
    double r, n = quarters(x, &r);
    return n == 1.0 ? 0.0 - sin_part(r) : n == 2.0 ? 0.0 - cos_part(r)
         : n == 3.0 ? sin_part(r) : cos_part(r);
}

/* exp (-2 pi i k / n) */
static void turn(int64_t n, int64_t k, double *re, double *im) {
    int64_t q = (4 * k + n / 2) / n;
    double r = (double)(4 * k - q * n) / (double)(2 * n);
    double s = sin_pi(r), c = cos_pi(r);
    *re = q == 1 ? 0.0 - s : q == 2 ? 0.0 - c : q == 3 ? s : c;
    *im = q == 1 ? 0.0 - c : q == 2 ? s : q == 3 ? c : 0.0 - s;
}

static pair turns(int64_t n) {
    pair w = pairs(n);
    for (int64_t k = 0; k < n; k++) turn(n, k, &w.re[k], &w.im[k]);
    return w;
}

/* ---- Stockham's method */

static int factor(int64_t rest) {
    static const int factors[] = {4, 2, 3, 5, 7};
    for (int i = 0; i < 5; i++)
        if (rest % factors[i] == 0) return factors[i];
    return 0;
}

static int smooth(int64_t n) {
    while (n != 1) {
        int p = factor(n);
        if (!p) return 0;
        n /= p;
    }
    return 1;
}

/* Write a result, turned by `at` n-ths of a turn. */
static inline void put(pair y, int64_t out, pair w, int64_t at, double re, double im) {
    double c = w.re[at], d = w.im[at];
    y.re[out] = re * c - im * d;
    y.im[out] = re * d + im * c;
}

/* Only the factors of the measured lengths, 2 and 4, and of 2025 = 3^4 5^2, the
 * length that serves 1009. */
static void step(int p, int64_t n, int64_t s, pair w, pair x, pair y) {
    int64_t m = n / p, c = 0;
    for (int64_t at = 0; c < m; at += s)
        for (int64_t i = 0; i < s; i++, c++) {
            double ar = x.re[c], ai = x.im[c], br = x.re[c + m], bi = x.im[c + m];
            int64_t out = c + (p - 1) * at;
            if (p == 2) {
                y.re[out] = ar + br;
                y.im[out] = ai + bi;
                put(y, out + s, w, at, ar - br, ai - bi);
                continue;
            }
            double cr = x.re[c + 2 * m], ci = x.im[c + 2 * m];
            if (p == 3) {
                double sr = br + cr, si = bi + ci;
                double dr = (br - cr) * 0.8660254037844386, di = (bi - ci) * 0.8660254037844386;
                double mr = ar + sr * -0.5, mi = ai + si * -0.5;
                y.re[out] = ar + sr;
                y.im[out] = ai + si;
                put(y, out + s, w, at, mr + di, mi - dr);
                put(y, out + 2 * s, w, 2 * at, mr - di, mi + dr);
                continue;
            }
            double dr = x.re[c + 3 * m], di = x.im[c + 3 * m];
            if (p == 4) {
                double pr = ar + cr, pi = ai + ci, qr = ar - cr, qi = ai - ci;
                double rr = br + dr, ri = bi + di, sr = br - dr, si = bi - di;
                y.re[out] = pr + rr;
                y.im[out] = pi + ri;
                put(y, out + s, w, at, qr + si, qi - sr);
                put(y, out + 2 * s, w, 2 * at, pr - rr, pi - ri);
                put(y, out + 3 * s, w, 3 * at, qr - si, qi + sr);
                continue;
            }
            const double c1 = 0.30901699437494745, c2 = -0.8090169943749475;
            const double s1 = 0.9510565162951535, s2 = 0.5877852522924731;
            double er = x.re[c + 4 * m], ei = x.im[c + 4 * m];
            double pr = br + er, pi = bi + ei, qr = cr + dr, qi = ci + di;
            double ur = br - er, ui = bi - ei, vr = cr - dr, vi = ci - di;
            double fr = ar + (pr * c1 + qr * c2), fi = ai + (pi * c1 + qi * c2);
            double gr = ar + (pr * c2 + qr * c1), gi = ai + (pi * c2 + qi * c1);
            double hr = ur * s1 + vr * s2, hi = ui * s1 + vi * s2;
            double kr = ur * s2 - vr * s1, ki = ui * s2 - vi * s1;
            y.re[out] = ar + (pr + qr);
            y.im[out] = ai + (pi + qi);
            put(y, out + s, w, at, fr + hi, fi - hr);
            put(y, out + 2 * s, w, 2 * at, gr + ki, gi - kr);
            put(y, out + 3 * s, w, 3 * at, gr - ki, gi + kr);
            put(y, out + 4 * s, w, 4 * at, fr - hi, fi + hr);
        }
}

/* Takes `x` and returns the transform in it or in a second pair. */
static pair steps(int64_t n, pair w, pair x) {
    pair y = pairs(n);
    for (int64_t s = 1, rest = n; rest > 1;) {
        int p = factor(rest);
        if (p == 7) abort();
        /* A constant factor in each call lets the compiler drop the other cases. */
        if (p == 4) step(4, n, s, w, x, y);
        else if (p == 2) step(2, n, s, w, x, y);
        else if (p == 3) step(3, n, s, w, x, y);
        else step(5, n, s, w, x, y);
        pair other = x;
        x = y;
        y = other;
        s *= p;
        rest /= p;
    }
    discard(y);
    return x;
}

static pair bluestein(int64_t n, pair x) {
    int64_t m = 2 * n - 1;
    while (!smooth(m)) m++;
    pair chirp = pairs(n), w = turns(m), a = pairs(m), b = pairs(m);
    for (int64_t k = 0; k < n; k++) turn(2 * n, k * k % (2 * n), &chirp.re[k], &chirp.im[k]);
    for (int64_t k = 0; k < m; k++) {
        int64_t j = k < m - k ? k : m - k;
        b.re[k] = j < n ? chirp.re[j] : 0.0;
        b.im[k] = j < n ? 0.0 - chirp.im[j] : 0.0;
        a.re[k] = k < n ? x.re[k] * chirp.re[k] - x.im[k] * chirp.im[k] : 0.0;
        a.im[k] = k < n ? x.re[k] * chirp.im[k] + x.im[k] * chirp.re[k] : 0.0;
    }
    b = steps(m, w, b);
    a = steps(m, w, a);
    for (int64_t k = 0; k < m; k++) {
        double p = a.re[k], q = a.im[k], c = b.re[k], d = b.im[k];
        a.re[k] = p * c - q * d;
        a.im[k] = p * d + q * c;
    }
    /* Exchanging both parts before and after gives the inverse. */
    a = steps(m, w, (pair){a.im, a.re});
    for (int64_t k = 0; k < n; k++) {
        double p = a.im[k] / (double)m, q = a.re[k] / (double)m;
        double c = chirp.re[k], d = chirp.im[k];
        x.re[k] = p * c - q * d;
        x.im[k] = p * d + q * c;
    }
    discard(chirp); discard(w); discard(a); discard(b);
    return x;
}

static pair forward(int64_t n, pair x) {
    if (n < 2) return x;
    if (!smooth(n)) return bluestein(n, x);
    pair w = turns(n);
    x = steps(n, w, x);
    discard(w);
    return x;
}

/* ---- compressed rows */

typedef struct { int64_t rows, *starts, *columns; double *values; } sparse;

/* Second differences on a grid with `width` points in a row. */
static sparse grid(int64_t n, int64_t width) {
    sparse a = {n, space((n + 1) * sizeof(int64_t)), space(5 * n * sizeof(int64_t)), numbers(5 * n)};
    int64_t to = 0;
    a.starts[0] = 0;
    for (int64_t i = 0; i < n; i++) {
        const int64_t at[5] = {i - width, i - 1, i, i + 1, i + width};
        const int there[5] = {i >= width, i % width > 0, 1, i % width < width - 1, i + width < n};
        for (int k = 0; k < 5; k++)
            if (there[k]) {
                a.columns[to] = at[k];
                a.values[to++] = k == 2 ? 4.0 : -1.0;
            }
        a.starts[i + 1] = to;
    }
    return a;
}

static double *apply(sparse a, const double *x) {
    double *y = zeros(a.rows);
    for (int64_t i = 0; i < a.rows; i++) {
        double sum = 0.0;
        for (int64_t k = a.starts[i]; k < a.starts[i + 1]; k++) sum += a.values[k] * x[a.columns[k]];
        y[i] = sum;
    }
    return y;
}

/* ---- workloads */

static double entry(int64_t k) {
    int64_t r = k % 1009;
    return (double)((31 * r * r * r + 17 * r + k / 1009) % 1009);
}

static int64_t now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (int64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}

int main(int argc, char **argv) {
    if (argc != 4) return 2;
    const char *workload = argv[1];
    int64_t n = strtoll(argv[2], NULL, 10), repeats = strtoll(argv[3], NULL, 10), start;
    uint64_t check = 0;
    if (!strcmp(workload, "lu") || !strcmp(workload, "eigen") || !strcmp(workload, "svd")) {
        int symmetric = workload[0] == 'e';
        double *a = numbers(n * n), *b = numbers(n);
        for (int64_t i = 0; i < n; i++) {
            b[i] = (double)(i % 11 + 1);
            for (int64_t j = 0; j < n; j++) a[i * n + j] = entry(symmetric && j < i ? j * n + i : i * n + j);
        }
        start = now();
        for (int64_t i = 0; i < repeats; i++) {
            double *copy = numbers(n * n), *found;
            if (workload[0] == 's') {
                double *right = numbers(n * n);
                found = svd(n, a, copy, right);
                check = mix_total(mix_total(mix_total(check, n * n, copy), n, found), n * n, right);
                free(right);
            } else {
                memcpy(copy, a, n * n * sizeof *copy);
                if (symmetric) {
                    found = eigen(n, copy);
                    check = mix_total(mix_total(check, n, found), n * n, copy);
                } else {
                    int64_t *order = space(n * sizeof *order);
                    if (!lu(n, copy, order)) abort();
                    found = solve(n, copy, order, b);
                    check = mix_total(check, n, found);
                    free(order);
                }
            }
            free(found); free(copy);
        }
    } else if (!strcmp(workload, "fourier")) {
        start = now();
        for (int64_t i = 0; i < repeats; i++) {
            pair x = pairs(n);
            for (int64_t k = 0; k < n; k++) x.re[k] = (double)((31 * k + 17 * (k % 101) + i % 7) % 1009);
            for (int64_t k = 0; k < n; k++) x.im[k] = (double)((31 * k + 17 * (k % 101) + 5) % 1009);
            x = forward(n, x);
            check = mix_total(mix_total(check, n, x.re), n, x.im);
            discard(x);
        }
    } else if (!strcmp(workload, "sparse")) {
        sparse a = grid(n, n < 1000000 ? 40 : 1000);
        double *x = numbers(n);
        for (int64_t i = 0; i < n; i++) x[i] = (double)(i % 11 + 1);
        start = now();
        for (int64_t i = 0; i < repeats; i++) {
            x[i % n] = (double)i;
            double *y = apply(a, x);
            check = mix(check, y[i % n]);
            free(y);
        }
    } else {
        return 2;
    }
    int64_t stop = now();
    printf("%llu %lld\n", (unsigned long long)check, (long long)(stop - start));
    return 0;
}
