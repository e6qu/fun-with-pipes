/* QR by Householder reflections with the formulas and loop order of
 * lib/linear.fwp: `linear_qr_speed SIZE REPEATS` prints a check of the bits of
 * both factors and the nanoseconds taken. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static double *numbers(size_t count) {
    double *x = malloc((count ? count : 1) * sizeof *x);
    if (!x) abort();
    return x;
}

/* Reflect the columns from `first` on, below row `k`. */
static void reflect(size_t rows, size_t cols, size_t k, size_t first,
                    const double *restrict v, double scale, double *restrict a,
                    double *restrict sums) {
    double *top = a + k * cols;
    for (size_t j = first; j < cols; j++) sums[j] = top[j];
    for (size_t i = k + 1; i < rows; i++) {
        const double *row = a + i * cols;
        double factor = v[i];
        for (size_t j = first; j < cols; j++) sums[j] = sums[j] + factor * row[j];
    }
    for (size_t j = first; j < cols; j++) top[j] = top[j] - scale * sums[j];
    for (size_t i = k + 1; i < rows; i++) {
        double *row = a + i * cols;
        double factor = scale * v[i];
        for (size_t j = first; j < cols; j++) row[j] = row[j] - factor * sums[j];
    }
}

/* The factors of `a`, in new arrays. */
static void qr(size_t n, const double *a, double **q_out, double **r_out) {
    double *data = numbers(n * n), *q = numbers(n * n), *r = numbers(n * n);
    double *scales = numbers(n), *v = numbers(n), *sums = numbers(n);
    memcpy(data, a, n * n * sizeof *a);
    for (size_t k = 0; k < n; k++) {
        double size = 0.0, sum = 0.0;
        scales[k] = 0.0;
        for (size_t i = k; i < n; i++)
            if (fabs(data[i * n + k]) > size) size = fabs(data[i * n + k]);
        if (size == 0.0) continue;
        for (size_t i = k; i < n; i++) {
            double x = data[i * n + k] / size;
            sum = sum + x * x;
        }
        double length = sqrt(sum), head = data[k * n + k] / size;
        double diagonal = head > 0.0 ? -length : length;
        double scale = (diagonal - head) / diagonal, by = head - diagonal;
        for (size_t i = k + 1; i < n; i++)
            v[i] = data[i * n + k] = data[i * n + k] / size / by;
        data[k * n + k] = size * diagonal;
        reflect(n, n, k, k + 1, v, scale, data, sums);
        scales[k] = scale;
    }
    for (size_t i = 0; i < n; i++)
        for (size_t j = 0; j < n; j++) {
            q[i * n + j] = i == j ? 1.0 : 0.0;
            r[i * n + j] = j < i ? 0.0 : data[i * n + j];
        }
    for (size_t k = n; k-- > 0;) {
        for (size_t i = k + 1; i < n; i++) v[i] = data[i * n + k];
        reflect(n, n, k, k, v, scales[k], q, sums);
    }
    free(data); free(scales); free(v); free(sums);
    *q_out = q; *r_out = r;
}

static uint64_t mix(uint64_t check, size_t count, const double *x) {
    double total = 0.0;
    for (size_t i = 0; i < count; i++) total = total + x[i];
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
    size_t n = strtoull(argv[1], NULL, 10), repeats = strtoull(argv[2], NULL, 10);
    double *a = numbers(n * n);
    uint64_t state = 20261229, check = 0;
    for (size_t i = 0; i < n * n; i++) { /* the first numbers of `prng` */
        uint64_t z = state += 0x9E3779B97F4A7C15u;
        z = (z ^ z >> 30) * 0xBF58476D1CE4E5B9u;
        z = (z ^ z >> 27) * 0x94D049BB133111EBu;
        a[i] = (double)((z ^ z >> 31) >> 11) * 0x1p-53;
    }
    int64_t start = now();
    for (size_t i = 0; i < repeats; i++) {
        double *q, *r;
        a[0] = (double)(i % 7 + 1);
        qr(n, a, &q, &r);
        check = mix(mix(check, n * n, q), n * n, r);
        free(q); free(r);
    }
    int64_t stop = now();
    printf("%llu %lld\n", (unsigned long long)check, (long long)(stop - start));
    free(a);
    return 0;
}
