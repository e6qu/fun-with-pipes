/* Complex transforms with the formulas and order of operations of
 * lib/fourier.fwp and lib/special.fwp: `fourier_speed SIZE REPEATS` prints a check
 * of the bits of the results and the nanoseconds taken. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct { double *re, *im; } pair;

static double *numbers(size_t count) {
    double *x = malloc((count ? count : 1) * sizeof *x);
    if (!x) abort();
    return x;
}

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

static uint64_t mix(uint64_t check, int64_t count, const double *x) {
    double total = 0.0;
    for (int64_t i = 0; i < count; i++) total = total + x[i];
    uint64_t bits;
    memcpy(&bits, &total, sizeof bits);
    return (check ^ bits) * 0x100000001b3u;
}

static int64_t now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (int64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}

int main(int argc, char **argv) {
    if (argc != 3) return 2;
    int64_t n = strtoll(argv[1], NULL, 10), repeats = strtoll(argv[2], NULL, 10);
    uint64_t check = 0;
    int64_t start = now();
    for (int64_t i = 0; i < repeats; i++) {
        pair x = pairs(n);
        for (int64_t k = 0; k < n; k++) x.re[k] = (double)((31 * k + 17 * (k % 101) + i % 7) % 1009);
        for (int64_t k = 0; k < n; k++) x.im[k] = (double)((31 * k + 17 * (k % 101) + 5) % 1009);
        x = forward(n, x);
        check = mix(mix(check, n, x.re), n, x.im);
        discard(x);
    }
    int64_t stop = now();
    printf("%llu %lld\n", (unsigned long long)check, (long long)(stop - start));
    return 0;
}
