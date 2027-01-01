/* The workloads of numerical_peer.fwp, with the same algorithms and results as
 * lib/interpolate.fwp, lib/integrate.fwp, lib/optimize.fwp and lib/ode.fwp. The
 * derivatives are written by hand, with the roundings of the calculated ones. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define UNIT 0.00000000000000011102230246251565

static void *space(size_t bytes) {
    void *p = malloc(bytes ? bytes : 1);
    if (!p) abort();
    return p;
}

static double *numbers(size_t count) { return space(count * sizeof(double)); }

static uint64_t bits(double x) { uint64_t b; memcpy(&b, &x, sizeof b); return b; }
static double number(uint64_t b) { double x; memcpy(&x, &b, sizeof x); return x; }

static uint64_t mix(uint64_t check, double x) { return (check ^ bits(x)) * 0x100000001b3u; }

static uint64_t mix_all(uint64_t check, int64_t count, const double *x) {
    for (int64_t i = 0; i < count; i++) check = mix(check, x[i]);
    return check;
}

static void met(int good) {
    if (!good) { fputs("not met\n", stderr); exit(1); }
}

static double low_of(double a, double b) { return a < b ? a : b; }
static double high_of(double a, double b) { return a > b ? a : b; }
static int finite_one(double x) { return x - x == 0.0; }

static double dot(const double *x, const double *y, int64_t count) {
    double sum = 0.0;
    for (int64_t i = 0; i < count; i++) sum += x[i] * y[i];
    return sum;
}

static double largest(const double *x, int64_t count) {
    double best = 0.0;
    for (int64_t i = 0; i < count; i++) if (fabs(x[i]) > best) best = fabs(x[i]);
    return best;
}

static double norm(const double *x, int64_t count) {
    double most = largest(x, count), sum = 0.0;
    if (!(most > 0.0)) {
        for (int64_t i = 0; i < count; i++) sum += x[i];
        return sum;
    }
    for (int64_t i = 0; i < count; i++) { double y = x[i] / most; sum += y * y; }
    return most * sqrt(sum);
}

/* ---- the power and logarithm of lib/special.fwp */

static double power_of_two(double k) { return number((uint64_t)((int64_t)k + 1023) << 52); }

static double scaled(double k, double x) {
    if (k < -1021.0) return x * power_of_two(k + 1000.0) * 9.332636185032189e-302;
    if (k > 1023.0) return x * 2.0 * power_of_two(k - 1.0);
    return x * power_of_two(k);
}

static double power(double x) {
    if (x > 709.782712893384) return INFINITY;
    if (x < -745.1332191019411) return 0.0;
    if (x != x) return x;
    double k = floor(1.4426950408889634 * x + 0.5);
    double high = x - k * 0.6931471803691238, low = k * 1.9082149292705877e-10;
    double r = high - low, t = r * r;
    double c = r - t * (0.16666666666666602 + t * (-0.0027777777777015593 +
               t * (6.613756321437934e-05 + t * (-1.6533902205465252e-06 +
               t * 4.1381367970572385e-08))));
    double value = 1.0 + high;
    return scaled(k, value + (1.0 - value + high - (low - r * c / (2.0 - c))));
}

static double ln(double x) {
    double k = 0.0;
    if (!(x >= 2.2250738585072014e-308)) {
        if (!(x > 0.0)) return x == 0.0 ? -INFINITY : NAN;
        k = -54.0;
        x = x * 18014398509481984.0;
    } else if (x == INFINITY) {
        return x;
    }
    uint64_t b = bits(x), exponent = (b + 0x00095f6400000000) >> 52;
    double n = (double)exponent - 1023.0 + k;
    double f = number(b + 0x3ff0000000000000 - (exponent << 52)) - 1.0;
    double s = f / (2.0 + f), z = s * s, w = z * z, half = 0.5 * f * f;
    double r = z * (0.6666666666666735 + w * (0.2857142874366239 +
               w * (0.1818357216161805 + w * 0.14798198605116586))) +
               w * (0.3999999999940942 + w * (0.22222198432149784 + w * 0.15313837699209373));
    double rest = s * (half + r) + n * 1.9082149292705877e-10;
    return n * 0.6931471803691238 - (half - rest - f);
}

static double raised(double p, double x) { return power(p * ln(x)); }

/* ---- the sine of pi x */

static double leading(double x) { return number(bits(x) & 0xffffffff00000000u); }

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

static double sin_pi(double x) {
    double size = fabs(x), y = size - 2.0 * floor(size * 0.5);
    double n = floor(2.0 * y + 0.49999999999999994), r = y - 0.5 * n;
    double value = n == 1.0 ? cos_part(r) : n == 2.0 ? 0.0 - sin_part(r)
                 : n == 3.0 ? 0.0 - cos_part(r) : sin_part(r);
    return signbit(x) ? -value : value;
}

/* ---- splines */

/* The slope of the straight line over interval `i`. */
static double rise(int64_t i, const double *xs, const double *ys) {
    return (ys[i + 1] - ys[i]) / (xs[i + 1] - xs[i]);
}

/* Slopes of the spline whose first two and last two cubics are one; `n` is at least 4. */
static double *spline(int64_t n, const double *xs, const double *ys) {
    double *shares = numbers(n), *slopes = numbers(n), share = 0.0, slope = 0.0;
    for (int64_t i = 0; i < n; i++) {
        double a, b, c, r;
        if (i == 0) {
            double h = xs[1] - xs[0], k = xs[2] - xs[1], sum = h + k;
            a = 0.0; b = k; c = sum;
            r = ((h + 2.0 * sum) * k * rise(0, xs, ys) + h * h * rise(1, xs, ys)) / sum;
        } else if (i == n - 1) {
            double h = xs[n - 1] - xs[n - 2], k = xs[n - 2] - xs[n - 3], sum = h + k;
            a = sum; b = k; c = 0.0;
            r = ((h + 2.0 * sum) * k * rise(n - 2, xs, ys) + h * h * rise(n - 3, xs, ys)) / sum;
        } else {
            double h = xs[i] - xs[i - 1], k = xs[i + 1] - xs[i];
            a = k; b = 2.0 * (h + k); c = h;
            r = 3.0 * (k * rise(i - 1, xs, ys) + h * rise(i, xs, ys));
        }
        double pivot = b - a * share;
        share = c / pivot;
        slope = (r - a * slope) / pivot;
        shares[i] = share;
        slopes[i] = slope;
    }
    for (int64_t i = n - 2; i >= 0; i--) slopes[i] = slopes[i] - shares[i] * slopes[i + 1];
    free(shares);
    return slopes;
}

static double spline_at(int64_t n, const double *xs, const double *ys, const double *slopes, double x) {
    if (!(xs[0] <= x && x <= xs[n - 1])) abort();
    int64_t i = 0, high = n - 1;
    while (high - i > 1) {
        int64_t middle = i + (high - i) / 2;
        if (xs[middle] <= x) i = middle; else high = middle;
    }
    double h = xs[i + 1] - xs[i], line = (ys[i + 1] - ys[i]) / h;
    double left = slopes[i], right = slopes[i + 1], twist = left + right - 2.0 * line;
    double from_left = x - xs[i], from_right = x - xs[i + 1], y, t, m, bend;
    if (from_left + from_right > 0.0) {
        y = ys[i + 1]; t = from_right; m = right; bend = right - line + twist;
    } else {
        y = ys[i]; t = from_left; m = left; bend = line - left - twist;
    }
    double s = t / h;
    return y + t * (m + s * (bend + s * twist));
}

/* The checks of the points that the library makes. */
static void usable(int64_t n, const double *xs) {
    for (int64_t i = 0; i < n; i++) if (!finite_one(xs[i])) abort();
    for (int64_t i = 1; i < n; i++) if (!(xs[i] > xs[i - 1])) abort();
}

static uint64_t curve(uint64_t check, int64_t n, const double *xs, const double *ys) {
    usable(n, xs);
    double *slopes = spline(n, xs, ys), width = xs[n - 1] / (double)n, sum = 0.0;
    for (int64_t i = 0; i < n; i++)
        sum = sum + spline_at(n, xs, ys, slopes, ((double)(i * 7919 % n) + 0.35) * width);
    free(slopes);
    return mix(check, sum);
}

/* ---- integrals: Gauss and Kronrod's rule with 21 positions */

static const double nodes[11] = {
    0.0, 0.14887433898163122, 0.2943928627014602, 0.4333953941292472, 0.5627571346686047,
    0.6794095682990244, 0.7808177265864169, 0.8650633666889845, 0.9301574913557082,
    0.9739065285171717, 0.9956571630258081,
};
static const double weights[11] = {
    0.1494455540029169, 0.14773910490133849, 0.14277593857706009, 0.13470921731147334,
    0.12349197626206584, 0.10938715880229764, 0.0931254545836976, 0.07503967481091996,
    0.054755896574351995, 0.032558162307964725, 0.011694638867371874,
};
static const double gauss_weights[11] = {
    0.0, 0.29552422471475287, 0.0, 0.26926671930999635, 0.0, 0.21908636251598204, 0.0,
    0.1494513491505806, 0.0, 0.06667134430868814, 0.0,
};

static double wave(double size, double x) { return sin_pi(size * x * x); }

typedef struct { double low, high, value, error; } part;

static part rule(double size, double low, double high, double *least) {
    double half = high * 0.5 - low * 0.5, middle = low * 0.5 + high * 0.5;
    double values[21], center = wave(size, middle), first = center * weights[0];
    double kronrod = first, gauss = 0.0, whole = fabs(first);
    values[0] = center;
    for (int i = 1; i <= 10; i++) {
        double away = half * nodes[i];
        double left = wave(size, middle - away), right = wave(size, middle + away);
        kronrod = kronrod + weights[i] * (left + right);
        gauss = gauss + gauss_weights[i] * (left + right);
        whole = whole + weights[i] * (fabs(left) + fabs(right));
        values[2 * i - 1] = left;
        values[2 * i] = right;
    }
    double mean = kronrod * 0.5, spread = weights[0] * fabs(center - mean);
    for (int i = 1; i <= 10; i++)
        spread = spread + weights[i] * (fabs(values[2 * i - 1] - mean) + fabs(values[2 * i] - mean));
    double width = fabs(half), apart = fabs(kronrod - gauss), share = 200.0 * apart / spread;
    double error = spread > 0.0 && share < 1.0 ? spread * share * sqrt(share) : apart;
    *least = 10.0 * UNIT * whole * width;
    return (part){low, high, kronrod * half, high_of(*least, error * width)};
}

/* The intervals are a heap with the largest error first. */
static uint64_t waves(uint64_t check, double size) {
    int64_t count = 1, used = 21, room = 8;
    double least, exact;
    part *heap = space(room * sizeof *heap);
    heap[0] = rule(size, 0.0, 1.0, &least);
    double error = heap[0].error;
    for (;;) {
        met(finite_one(error));
        exact = error;
        if (error <= 1e-10) {
            exact = 0.0;
            for (int64_t i = 0; i < count; i++) exact = exact + heap[i].error;
        }
        part top = heap[0];
        double middle = top.low * 0.5 + top.high * 0.5;
        if (exact <= 1e-10) break;
        met(!(error <= 2.0 * least || middle == top.low || middle == top.high));
        met(used + 42 <= 1000000);
        double left_least, right_least;
        part left = rule(size, top.low, middle, &left_least);
        part right = rule(size, middle, top.high, &right_least);
        used += 42;
        error = exact - top.error + (left.error + right.error);
        least = high_of(least, left_least + right_least);
        int64_t i = 0;
        for (;;) {
            int64_t next = 2 * i + 1;
            if (next >= count) break;
            if (next + 1 < count && heap[next + 1].error > heap[next].error) next++;
            if (!(heap[next].error > left.error)) break;
            heap[i] = heap[next];
            i = next;
        }
        heap[i] = left;
        if (count == room) {
            room *= 2;
            heap = realloc(heap, room * sizeof *heap);
            if (!heap) abort();
        }
        for (i = count++; i > 0 && right.error > heap[(i - 1) / 2].error; i = (i - 1) / 2)
            heap[i] = heap[(i - 1) / 2];
        heap[i] = right;
    }
    double value = 0.0;
    for (int64_t i = 0; i < count; i++) value = value + heap[i].value;
    free(heap);
    return mix(mix(mix(check, value), exact), (double)used);
}

/* ---- BFGS on Rosenbrock's valley */

typedef struct { double *x, *gradient, value; } point;

static point new_point(int64_t n) { return (point){numbers(n), numbers(n), 0.0}; }
static void discard(point p) { free(p.x); free(p.gradient); }

static void valley(int64_t n, point *p) {
    double sum = 0.0, *g = p->gradient;
    for (int64_t i = 0; i < n; i++) g[i] = 0.0;
    for (int64_t i = 0; i + 1 < n; i++) {
        double along = p->x[i + 1] - p->x[i] * p->x[i], across = 1.0 - p->x[i];
        sum = sum + (100.0 * along * along + across * across);
    }
    for (int64_t i = n - 2; i >= 0; i--) {
        double x = p->x[i], along = p->x[i + 1] - x * x, across = 1.0 - x;
        double steep = 100.0 * along + 100.0 * along;
        g[i] = g[i] - (across + across) - steep * x - steep * x;
        g[i + 1] = g[i + 1] + steep;
    }
    p->value = sum;
}

/* A lower point from `start` in the direction `d`, in `found`. */
static int search(int64_t n, const point *start, const double *d, double slope, double step,
                  int64_t *used, point *found, point *trial) {
    double origin = start->value, noise = 10.0 * UNIT * fabs(origin);
    double low = 0.0, at_low = origin, slope_low = slope, high = 0.0, at_high = 0.0, slope_high = 0.0;
    int closed = 0, any = 0;
    while (*used < 10000) {
        for (int64_t i = 0; i < n; i++) trial->x[i] = start->x[i] + step * d[i];
        valley(n, trial);
        ++*used;
        double value = trial->value, rise = dot(d, trial->gradient, n);
        int good = finite_one(value) && finite_one(rise);
        int level = good && fabs(value - origin) <= noise;
        int lower = good && (value <= origin + 0.0001 * step * slope || (level && rise <= -0.9998 * slope));
        if (lower && fabs(rise) <= 0.9 * fabs(slope)) {
            point t = *found; *found = *trial; *trial = t;
            return 1;
        }
        if (lower && (!any || value < found->value)) {
            point t = *found; *found = *trial; *trial = t;
            any = 1;
        }
        if (!lower || (value >= at_low && low > 0.0 && !level)) {
            closed = 1;
            high = step;
            at_high = good ? value : INFINITY;
            slope_high = good ? rise : 0.0;
        } else {
            if (closed ? rise * (high - low) >= 0.0 : rise >= 0.0) {
                closed = 1; high = low; at_high = at_low; slope_high = slope_low;
            }
            low = step; at_low = value; slope_low = rise;
        }
        if (!closed) { step = 4.0 * step; continue; }
        double width = high - low;
        if (fabs(width) <= 4.0 * UNIT * high_of(fabs(high), fabs(low))) return any;
        double s = slope_low + slope_high - 3.0 * (at_high - at_low) / width;
        double root = sqrt(high_of(0.0, s * s - slope_low * slope_high));
        if (!(width > 0.0)) root = 0.0 - root;
        double t = high - width * (slope_high + root - s) / (slope_high - slope_low + 2.0 * root);
        double one = low + 0.1 * width, other = high - 0.1 * width;
        step = t >= low_of(one, other) && t <= high_of(one, other) ? t : low + 0.5 * width;
    }
    return any;
}

static void apply(int64_t n, const double *h, const double *x, double *y) {
    for (int64_t i = 0; i < n; i++) y[i] = dot(x, h + i * n, n);
}

static uint64_t descent(uint64_t check, int64_t n, const double *start) {
    point now = new_point(n), next = new_point(n), trial = new_point(n);
    double *h = numbers(n * n), *d = numbers(n), *s = numbers(n), *y = numbers(n), *z = numbers(n);
    int64_t used = 1;
    int known = 0;
    memcpy(now.x, start, n * sizeof *start);
    valley(n, &now);
    for (;;) {
        int good = finite_one(now.value);
        for (int64_t i = 0; i < n; i++) good &= finite_one(now.gradient[i]);
        met(good);
        double steepest = largest(now.gradient, n), first = 1.0;
        if (steepest <= 1e-8) break;
        met(used < 10000);
        if (known) {
            apply(n, h, now.gradient, d);
            for (int64_t i = 0; i < n; i++) d[i] = 0.0 - d[i];
        } else {
            for (int64_t i = 0; i < n; i++) d[i] = 0.0 - now.gradient[i];
            first = low_of(1.0, 1.0 / steepest);
        }
        double slope = dot(now.gradient, d, n);
        if (!(slope < 0.0) || !search(n, &now, d, slope, first, &used, &next, &trial)) {
            met(used < 10000 && known);
            known = 0;
            continue;
        }
        for (int64_t i = 0; i < n; i++) s[i] = next.x[i] - now.x[i];
        for (int64_t i = 0; i < n; i++) y[i] = next.gradient[i] - now.gradient[i];
        double product = dot(s, y, n);
        if (product > 0.0) {
            if (!known) {
                double scale = product / dot(y, y, n);
                for (int64_t i = 0; i < n * n; i++) h[i] = i % (n + 1) == 0 ? scale : 0.0;
                known = 1;
            }
            apply(n, h, y, z);
            double c = (1.0 + dot(y, z, n) / product) / product;
            for (int64_t i = 0; i < n; i++)
                for (int64_t j = 0; j < n; j++)
                    h[i * n + j] = h[i * n + j] + (c * s[i] * s[j] - (z[i] * s[j] + s[i] * z[j]) / product);
        }
        point t = now; now = next; next = t;
    }
    check = mix_all(mix(mix(check, now.value), (double)used), n, now.x);
    discard(now); discard(next); discard(trial);
    free(h); free(d); free(s); free(y); free(z);
    return check;
}

/* ---- Levenberg and Marquardt's method, for 4 parameters */

typedef struct { double t, y; } sample;

/* The differences from every sample, and their derivatives, one row for each. */
static void differences(int64_t m, const sample *data, const double *p, double *values, double *slopes) {
    for (int64_t i = 0; i < m; i++) {
        double t = data[i].t, square = t * t;
        double above = p[0] + p[1] * t, below = 1.0 + p[2] * t + p[3] * square, whole = below * below;
        values[i] = above / below - data[i].y;
        slopes[4 * i] = below / whole;
        slopes[4 * i + 1] = t * below / whole;
        slopes[4 * i + 2] = (0.0 - above * t) / whole;
        slopes[4 * i + 3] = (0.0 - above * square) / whole;
    }
}

/* The step with the smallest sum of squares, by Householder reflections. */
static int damped(int64_t m, double damping, const double *sizes, const double *slopes,
                  const double *values, double *a, double *b, double *v, double *p) {
    int64_t rows = m + 4;
    double root = sqrt(damping), scales[4] = {0.0, 0.0, 0.0, 0.0};
    for (int64_t i = 0; i < m; i++) {
        for (int j = 0; j < 4; j++) a[4 * i + j] = slopes[4 * i + j] / sizes[j];
        b[i] = 0.0 - values[i];
    }
    for (int64_t i = m; i < rows; i++) {
        for (int j = 0; j < 4; j++) a[4 * i + j] = i - m == j ? root : 0.0;
        b[i] = 0.0;
    }
    for (int k = 0; k < 4; k++) {
        for (int64_t i = k; i < rows; i++) v[i] = a[4 * i + k];
        double size = largest(v + k, rows - k);
        if (size == 0.0) continue;
        for (int64_t i = k; i < rows; i++) v[i] = v[i] / size;
        double length = sqrt(dot(v + k, v + k, rows - k)), head = v[k];
        double next = head > 0.0 ? -length : length, by = head - next, scale = (next - head) / next;
        for (int64_t i = k + 1; i < rows; i++) v[i] = v[i] / by;
        for (int64_t i = k + 1; i < rows; i++) a[4 * i + k] = v[i];
        a[4 * k + k] = size * next;
        double sums[4];
        for (int j = k + 1; j < 4; j++) sums[j] = a[4 * k + j];
        for (int64_t i = k + 1; i < rows; i++)
            for (int j = k + 1; j < 4; j++) sums[j] = sums[j] + v[i] * a[4 * i + j];
        for (int j = k + 1; j < 4; j++) a[4 * k + j] = a[4 * k + j] - scale * sums[j];
        for (int64_t i = k + 1; i < rows; i++) {
            double factor = scale * v[i];
            for (int j = k + 1; j < 4; j++) a[4 * i + j] = a[4 * i + j] - factor * sums[j];
        }
        scales[k] = scale;
    }
    for (int k = 0; k < 4; k++) if (a[4 * k + k] == 0.0) return 0;
    for (int k = 0; k < 4; k++) {
        double sum = b[k];
        for (int64_t i = k + 1; i < rows; i++) sum = sum + a[4 * i + k] * b[i];
        double step = scales[k] * sum;
        b[k] = b[k] - step;
        for (int64_t i = k + 1; i < rows; i++) b[i] = b[i] - step * a[4 * i + k];
    }
    for (int i = 3; i >= 0; i--) {
        double rest = b[i];
        for (int j = i + 1; j < 4; j++) rest = rest - b[j] * a[4 * i + j];
        b[i] = rest / a[4 * i + i];
    }
    for (int j = 0; j < 4; j++) p[j] = b[j] / sizes[j];
    return 1;
}

static void exchange(double **x, double **y) { double *t = *x; *x = *y; *y = t; }

static uint64_t fit(uint64_t check, int64_t m, const sample *data) {
    double x[4] = {0.5, 1.0, 0.2, 0.2}, most[4] = {0.0, 0.0, 0.0, 0.0};
    double *values = numbers(m), *slopes = numbers(4 * m), *next_values = numbers(m);
    double *next_slopes = numbers(4 * m), *a = numbers(4 * (m + 4)), *b = numbers(m + 4);
    double *v = numbers(m + 4);
    differences(m, data, x, values, slopes);
    double size = norm(values, m), damping = 1e-12, growth = 2.0;
    int64_t used = 1;
    for (;;) {
        double sizes[4], p[4], next[4];
        for (int j = 0; j < 4; j++) {
            for (int64_t i = 0; i < m; i++) v[i] = slopes[4 * i + j];
            most[j] = high_of(most[j], norm(v, m));
            sizes[j] = most[j] > 0.0 ? most[j] : 1.0;
        }
        met(finite_one(size));
        met(damped(m, damping, sizes, slopes, values, a, b, v, p));
        int small = 1, same = 1;
        for (int j = 0; j < 4; j++) {
            next[j] = x[j] + p[j];
            small &= fabs(p[j]) <= 1e-10 * fabs(x[j]);
            same &= next[j] == x[j];
        }
        if (small && damping <= 0.01) { memcpy(x, next, sizeof x); break; }
        met(!same && !(damping > 1e30));
        met(used < 200);
        differences(m, data, next, next_values, next_slopes);
        used++;
        double next_size = norm(next_values, m);
        for (int64_t i = 0; i < m; i++) v[i] = dot(slopes + 4 * i, p, 4) + values[i];
        double expected = norm(v, m);
        double promised = (size - expected) * (size + expected);
        double gained = (size - next_size) * (size + next_size);
        int good = finite_one(next_size);
        int level = good && fabs(gained) <= 1e-14 * size * size && promised <= 1e-13 * size * size;
        int lower = good && gained >= 0.0 && (promised <= 0.0 || gained > 0.0001 * promised);
        if (!lower && !level) {
            damping = damping * growth;
            growth = 2.0 * growth;
            continue;
        }
        if (lower) {
            double share = promised > 0.0 ? 2.0 * gained / promised - 1.0 : 1.0;
            damping = high_of(1e-20, damping * high_of(1.0 / 3.0, 1.0 - share * share * share));
        } else {
            damping = high_of(1e-20, damping / 3.0);
        }
        growth = 2.0;
        memcpy(x, next, sizeof x);
        exchange(&values, &next_values);
        exchange(&slopes, &next_slopes);
        size = next_size;
    }
    free(values); free(slopes); free(next_values); free(next_slopes); free(a); free(b); free(v);
    return mix_all(mix(mix(check, size), (double)used), 4, x);
}

/* ---- two bodies by Dormand and Prince's method, and by Runge and Kutta's */

static const double turn = 6.283185307179586;

static void orbit(const double *x, double *k) {
    double square = x[0] * x[0] + x[1] * x[1], cube = square * sqrt(square);
    k[0] = x[2];
    k[1] = x[3];
    k[2] = 0.0 - x[0] / cube;
    k[3] = 0.0 - x[1] / cube;
}

static const double shares[7][6] = {
    {0.0},
    {0.2},
    {3.0 / 40.0, 9.0 / 40.0},
    {44.0 / 45.0, -56.0 / 15.0, 32.0 / 9.0},
    {19372.0 / 6561.0, -25360.0 / 2187.0, 64448.0 / 6561.0, -212.0 / 729.0},
    {9017.0 / 3168.0, -355.0 / 33.0, 46732.0 / 5247.0, 49.0 / 176.0, -5103.0 / 18656.0},
    {35.0 / 384.0, 0.0, 500.0 / 1113.0, 125.0 / 192.0, -2187.0 / 6784.0, 11.0 / 84.0},
};
static const double errors[7] = {
    71.0 / 57600.0, 0.0, -71.0 / 16695.0, 71.0 / 1920.0, -17253.0 / 339200.0, 22.0 / 525.0, -0.025,
};

static double unit_of(double tolerance, double x) { return tolerance * high_of(1.0, fabs(x)); }

/* The first length to try; `next` is the speed after a small step. */
static double small_step(int n, double tolerance, double span, const double *y, const double *slope) {
    double place = 0.0, speed = 0.0;
    for (int i = 0; i < n; i++) {
        double p = y[i] / unit_of(tolerance, y[i]), q = slope[i] / unit_of(tolerance, y[i]);
        place = place + p * p;
        speed = speed + q * q;
    }
    place = sqrt(place / (double)n);
    speed = sqrt(speed / (double)n);
    double small = place < 1e-5 || speed < 1e-5 ? 1e-6 : 0.01 * place / speed;
    return low_of(small, fabs(span));
}

static double first_step(int n, double tolerance, double span, double small, const double *y,
                         const double *slope, const double *next) {
    double speed = 0.0, bend = 0.0;
    for (int i = 0; i < n; i++) {
        double unit = unit_of(tolerance, y[i]), p = slope[i] / unit, q = (next[i] - slope[i]) / unit;
        speed = speed + p * p;
        bend = bend + q * q;
    }
    speed = sqrt(speed / (double)n);
    bend = sqrt(bend / (double)n) / small;
    double most = high_of(speed, bend);
    double length = most <= 1e-15 ? high_of(1e-6, small * 0.001) : raised(0.2, 0.01 / most);
    length = low_of(low_of(100.0 * small, length), fabs(span));
    return finite_one(length) && length > 0.0 ? length : small;
}

/* `values` receives the start and the end. */
static uint64_t orbits(uint64_t check, int64_t count) {
    const double tolerance = 1e-10, end = (double)count * turn;
    double values[8] = {0.5, 0.0, 0.0, 1.7320508075688772}, y[4], next[4], k[7][4];
    double time = 0.0, before = 1e-4;
    int64_t used = 0;
    int held = 0;
    memcpy(y, values, sizeof y);
    orbit(y, k[0]);
    double h = small_step(4, tolerance, end, y, k[0]);
    for (int i = 0; i < 4; i++) next[i] = y[i] + h * k[0][i];
    orbit(next, k[1]);
    h = first_step(4, tolerance, end, h, y, k[0], k[1]);
    for (;;) {
        met(used < 10000000);
        double left = end - time;
        int last = fabs(left) <= 1.01 * fabs(h);
        if (last) h = left;
        for (int s = 1; s <= 6; s++) {
            for (int i = 0; i < 4; i++) {
                double sum = 0.0;
                for (int j = 0; j < s; j++) sum = sum + shares[s][j] * k[j][i];
                next[i] = y[i] + h * sum;
            }
            orbit(next, k[s]);
        }
        double error = 0.0;
        for (int i = 0; i < 4; i++) {
            double sum = 0.0;
            for (int j = 0; j < 7; j++) sum = sum + errors[j] * k[j][i];
            double part = h * sum / unit_of(tolerance, high_of(fabs(y[i]), fabs(next[i])));
            error = error + part * part;
        }
        error = sqrt(error / 4.0);
        used++;
        double shrink = raised(0.17, error) / 0.9;
        if (error <= 1.0) {
            memcpy(y, next, sizeof y);
            if (last) break;
            time = time + h;
            double growth = error > 0.0 ? raised(0.04, before) / shrink : 10.0;
            h = h * high_of(0.2, low_of(growth, held ? 1.0 : 10.0));
            memcpy(k[0], k[6], sizeof k[0]);
            before = high_of(error, 1e-4);
            held = 0;
        } else {
            double share = finite_one(error) ? high_of(0.2, 1.0 / shrink) : 0.1;
            met(!(fabs(h * share) <= 16.0 * UNIT * high_of(fabs(time), fabs(left))));
            h = h * share;
            held = 1;
        }
    }
    memcpy(values + 4, y, sizeof y);
    return mix_all(mix(check, (double)(2 + 6 * used)), 8, values);
}

static uint64_t fixed(uint64_t check, int64_t count) {
    const double h = turn / 1000.0, half = h / 2.0, sixth = h / 6.0;
    double x[4] = {0.5, 0.0, 0.0, 1.7320508075688772}, y[4], k[4], sum[4];
    for (int64_t step = 0; step < 1000 * count; step++) {
        orbit(x, sum);
        for (int i = 0; i < 4; i++) y[i] = x[i] + half * sum[i];
        orbit(y, k);
        for (int i = 0; i < 4; i++) { sum[i] = sum[i] + 2.0 * k[i]; y[i] = x[i] + half * k[i]; }
        orbit(y, k);
        for (int i = 0; i < 4; i++) { sum[i] = sum[i] + 2.0 * k[i]; y[i] = x[i] + h * k[i]; }
        orbit(y, k);
        for (int i = 0; i < 4; i++) {
            x[i] = x[i] + sixth * (sum[i] + k[i]);
            met(finite_one(x[i]));
        }
    }
    return mix_all(check, 4, x);
}

/* ---- Robertson's reactions by the Radau IIA method of order 5 */

enum { N = 3 };
static const double root6 = 2.449489742783178;
static const double early = (4.0 - 2.449489742783178) / 10.0, late = (4.0 + 2.449489742783178) / 10.0;
static const double single = 3.6378342527444957, even = 2.6810828736277521, odd = 3.0504301992474105;

typedef struct { double a, b, c; } triple;

static triple to_stages(triple x) {
    return (triple){
        0.091232394870892942792 * x.a - 0.14125529502095420843 * x.b - 0.030029194105147424492 * x.c,
        0.24171793270710701896 * x.a + 0.20412935229379993199 * x.b + 0.38294211275726193779 * x.c,
        0.96604818261509293619 * x.a + x.b,
    };
}

static triple to_parts(triple x) {
    return (triple){
        4.3255798900631553510 * x.a + 0.33919925181580986954 * x.b + 0.54177053993587487119 * x.c,
        -4.1787185915519047273 * x.a - 0.32768282076106238708 * x.b + 0.47662355450055045196 * x.c,
        -0.50287263494578687595 * x.a + 2.5719269498556054292 * x.b - 0.59603920482822492497 * x.c,
    };
}

static void reactions(const double *x, double *k) {
    double slow = 0.04 * x[0], fast = 1e4 * x[1] * x[2], square = 3e7 * x[1] * x[1];
    k[0] = fast - slow;
    k[1] = slow - fast - square;
    k[2] = square;
}

static void reaction_slopes(const double *x, double *a) {
    double by_b = 1e4 * x[2], by_c = 1e4 * x[1], square = 3e7 * x[1] + 3e7 * x[1];
    a[0] = 0.0 - 0.04; a[1] = by_b; a[2] = by_c;
    a[3] = 0.04; a[4] = 0.0 - by_b - square; a[5] = 0.0 - by_c;
    a[6] = 0.0; a[7] = square; a[8] = 0.0;
}

/* 0 for a singular matrix. `a` is replaced by the factors. */
static int lu(int n, double *a, int *order) {
    for (int i = 0; i < n; i++) order[i] = i;
    int best = 0;
    for (int i = 1; i < n; i++) if (fabs(a[i * n]) > fabs(a[best * n])) best = i;
    for (int k = 0; k < n; k++) {
        double pivot = a[best * n + k], most = 0.0;
        if (pivot == 0.0) return 0;
        if (best != k) {
            for (int j = 0; j < n; j++) { double t = a[k * n + j]; a[k * n + j] = a[best * n + j]; a[best * n + j] = t; }
            int t = order[k]; order[k] = order[best]; order[best] = t;
        }
        for (int i = k + 1; i < n; i++) {
            double factor = a[i * n + k] / pivot;
            a[i * n + k] = factor;
            for (int j = k + 1; j < n; j++) a[i * n + j] = a[i * n + j] - factor * a[k * n + j];
            if (i == k + 1 || fabs(a[i * n + k + 1]) > fabs(most)) { best = i; most = a[i * n + k + 1]; }
        }
    }
    return 1;
}

static void solve(int n, const double *a, const int *order, const double *b, double *x) {
    for (int i = 0; i < n; i++) {
        double rest = b[order[i]];
        for (int j = 0; j < i; j++) rest = rest - x[j] * a[i * n + j];
        x[i] = rest;
    }
    for (int i = n - 1; i >= 0; i--) {
        double rest = x[i];
        for (int j = i + 1; j < n; j++) rest = rest - x[j] * a[i * n + j];
        x[i] = rest / a[i * n + i];
    }
}

typedef struct { double small[N * N], large[4 * N * N]; int small_order[N], large_order[2 * N]; } systems;

static int factored(double h, const double *slopes, systems *f) {
    for (int i = 0; i < N * N; i++) f->small[i] = i % (N + 1) == 0 ? single / h - slopes[i] : 0.0 - slopes[i];
    for (int row = 0; row < 2 * N; row++)
        for (int col = 0; col < 2 * N; col++) {
            int i = row % N, j = col % N;
            f->large[row * 2 * N + col] =
                (row < N) == (col < N) ? (i == j ? even / h - slopes[i * N + j] : 0.0 - slopes[i * N + j])
                : row == col + N ? odd / h : col == row + N ? 0.0 - odd / h : 0.0;
        }
    return lu(N, f->small, f->small_order) && lu(2 * N, f->large, f->large_order);
}

static double curved(triple x, double s) {
    double last = (x.b - x.c) / (late - 1.0), between = (x.a - x.b) / (early - late);
    double bend = (between - last) / (early - 1.0);
    double twist = bend - (between - x.a / early) / late;
    return s * (last + (s - (late - 1.0)) * (bend + (s - (early - 1.0)) * twist));
}

/* Newton's method for the stages; 0 when it does not converge. */
static int newton(double precise, const double *unit, double h, const double *y, const systems *f,
                  triple *stages, double *rate, int *rounds) {
    triple parts[N];
    double before = 0.0;
    *rate = 0.0;
    for (int i = 0; i < N; i++) parts[i] = to_parts(stages[i]);
    for (int k = 1;; k++) {
        double x[N], first[N], second[N], third[N], one[N], two[2 * N], wanted_one[N], wanted_two[2 * N];
        *rounds = k;
        for (int i = 0; i < N; i++) x[i] = y[i] + stages[i].a;
        reactions(x, first);
        for (int i = 0; i < N; i++) x[i] = y[i] + stages[i].b;
        reactions(x, second);
        for (int i = 0; i < N; i++) x[i] = y[i] + stages[i].c;
        reactions(x, third);
        for (int i = 0; i < N; i++) {
            triple w = to_parts((triple){first[i], second[i], third[i]}), p = parts[i];
            wanted_one[i] = w.a - single * p.a / h;
            wanted_two[i] = w.b - (even * p.b - odd * p.c) / h;
            wanted_two[N + i] = w.c - (even * p.c + odd * p.b) / h;
        }
        solve(N, f->small, f->small_order, wanted_one, one);
        solve(2 * N, f->large, f->large_order, wanted_two, two);
        double change = 0.0;
        for (int i = 0; i < N; i++) { double c = one[i] / unit[i]; change = change + c * c; }
        for (int i = 0; i < 2 * N; i++) { double c = two[i] / unit[i % N]; change = change + c * c; }
        change = sqrt(change / (double)(3 * N));
        *rate = k == 1 ? 0.0 : k == 2 ? change / before : sqrt(*rate * (change / before));
        double left = k == 1 ? change : *rate / (1.0 - *rate) * change;
        int settled = change <= 0.01 * precise || (k > 1 && *rate < 0.99 && left <= precise);
        if (!finite_one(change) || (k > 1 && !settled &&
            (*rate >= 0.99 || left * raised((double)(7 - k), *rate) > precise))) return 0;
        for (int i = 0; i < N; i++) {
            parts[i] = (triple){parts[i].a + one[i], parts[i].b + two[i], parts[i].c + two[N + i]};
            stages[i] = to_stages(parts[i]);
        }
        if (settled) return 1;
        if (k >= 7) return 0;
        before = change;
    }
}

static double mean_of(const double *x, const double *unit) {
    double sum = 0.0;
    for (int i = 0; i < N; i++) { double y = x[i] / unit[i]; sum = sum + y * y; }
    return sqrt(sum / (double)N);
}

static double missed(const double *unit, double h, const double *y, const double *slope,
                     const systems *f, int careful, const triple *stages, int64_t *evaluations) {
    double rest[N], right[N], error[N], x[N];
    for (int i = 0; i < N; i++) {
        triple s = stages[i];
        rest[i] = ((-7.0 * root6 - 13.0) * s.a + (7.0 * root6 - 13.0) * s.b - s.c) / (3.0 * h);
        right[i] = rest[i] + slope[i];
    }
    solve(N, f->small, f->small_order, right, error);
    double size = mean_of(error, unit);
    if (!(size >= 1.0 && careful)) return size;
    for (int i = 0; i < N; i++) x[i] = y[i] + error[i];
    reactions(x, right);
    for (int i = 0; i < N; i++) right[i] = rest[i] + right[i];
    solve(N, f->small, f->small_order, right, error);
    ++*evaluations;
    return mean_of(error, unit);
}

static uint64_t stiff(uint64_t check, double end) {
    const double inner = 0.1 * raised(2.0 / 3.0, 1e-6);
    const double precise = high_of(10.0 * UNIT / inner, low_of(0.03, sqrt(inner)));
    double values[2 * N] = {1.0, 0.0, 0.0}, y[N] = {1.0, 0.0, 0.0}, next[N], slope[N], slopes[N * N];
    double time = 0.0, length = 0.0;
    triple last[N], stages[N];
    int fresh = 1, held = 0, any = 0;
    int64_t used = 0, evaluations = N + 1;
    reactions(y, slope);
    reaction_slopes(y, slopes);
    double h = small_step(N, inner, end, y, slope), speed[N];
    for (int i = 0; i < N; i++) next[i] = y[i] + h * slope[i];
    reactions(next, speed);
    h = first_step(N, inner, end, h, y, slope, speed);
    for (;;) {
        met(used < 100000);
        met(!(fabs(h) <= 16.0 * UNIT * high_of(fabs(time), fabs(end - time))));
        double left = end - time, unit[N], rate = 1.0;
        int final = fabs(left) <= 1.01 * fabs(h), rounds = 0;
        systems factors;
        if (final) h = left;
        used++;
        for (int i = 0; i < N; i++) {
            unit[i] = unit_of(inner, y[i]);
            double ratio = any ? h / length : 0.0;
            stages[i] = any ? (triple){curved(last[i], early * ratio), curved(last[i], late * ratio),
                                       curved(last[i], ratio)} : (triple){0.0, 0.0, 0.0};
        }
        int found = factored(h, slopes, &factors) &&
                    newton(precise, unit, h, y, &factors, stages, &rate, &rounds);
        evaluations += 3 * rounds;
        if (!found) {
            held = 1;
            if (fresh) { h = h * 0.5; continue; }
            reaction_slopes(y, slopes);
            reactions(y, slope);
            fresh = 1;
            evaluations += N;
            continue;
        }
        double error = missed(unit, h, y, slope, &factors, held || !any, stages, &evaluations);
        double safe = 0.9 * 15.0 / (14.0 + (double)rounds);
        double growth = !(error > 0.0) ? 8.0 : !finite_one(error) ? 0.1
                      : high_of(0.2, low_of(8.0, safe / raised(0.25, error)));
        if (!(error < 1.0)) { h = h * low_of(growth, 0.9); held = 1; continue; }
        for (int i = 0; i < N; i++) y[i] = y[i] + stages[i].c;
        time = final ? end : time + h;
        if (held) growth = low_of(growth, 1.0);
        int keep = rate <= 0.001 && rounds <= 2;
        reactions(y, slope);
        if (!keep) reaction_slopes(y, slopes);
        evaluations += keep ? 1 : N;
        fresh = !keep;
        memcpy(last, stages, sizeof last);
        any = 1;
        held = 0;
        length = h;
        h = h * growth;
        if (final) break;
    }
    memcpy(values + N, y, sizeof y);
    return mix_all(mix(mix(check, (double)used), (double)evaluations), 2 * N, values);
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
    if (!strcmp(workload, "spline")) {
        double *xs = numbers(n), *ys = numbers(n);
        for (int64_t i = 0; i < n; i++) {
            xs[i] = (double)i + (double)(i * i % 7) * 0.1;
            ys[i] = (double)((31 * i + 17 * (i % 101)) % 1009);
        }
        start = now();
        for (int64_t i = 0; i < repeats; i++) check = curve(check, n, xs, ys);
    } else if (!strcmp(workload, "integral")) {
        start = now();
        for (int64_t i = 0; i < repeats; i++) check = waves(check, (double)n);
    } else if (!strcmp(workload, "bfgs")) {
        double *x = numbers(n);
        for (int64_t i = 0; i < n; i++) x[i] = i % 2 == 0 ? -1.2 : 1.0;
        start = now();
        for (int64_t i = 0; i < repeats; i++) check = descent(check, n, x);
    } else if (!strcmp(workload, "fit")) {
        sample *data = space(n * sizeof *data);
        for (int64_t i = 0; i < n; i++) {
            double t = 10.0 * (double)i / (double)n;
            double y = (1.0 + 2.0 * t) / (1.0 + 0.5 * t + 0.1 * (t * t));
            data[i] = (sample){t, y + (double)(i * 37 % 101 - 50) * 0.0002};
        }
        start = now();
        for (int64_t i = 0; i < repeats; i++) check = fit(check, n, data);
    } else if (!strcmp(workload, "adaptive")) {
        start = now();
        for (int64_t i = 0; i < repeats; i++) check = orbits(check, n);
    } else if (!strcmp(workload, "rk4")) {
        start = now();
        for (int64_t i = 0; i < repeats; i++) check = fixed(check, n);
    } else if (!strcmp(workload, "stiff")) {
        start = now();
        for (int64_t i = 0; i < repeats; i++) check = stiff(check, (double)n);
    } else {
        return 2;
    }
    int64_t stop = now();
    printf("%llu %lld\n", (unsigned long long)check, (long long)(stop - start));
    return 0;
}
