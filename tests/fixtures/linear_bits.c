/* Expected output of tests/run/linear_bits.fwp, from textbook loops that share no
 * code with lib/linear.fwp. They do its rounded operations in the same order.
 *
 *     cc -O2 -ffp-contract=off -Wall -Wextra -Werror tests/fixtures/linear_bits.c -o linear-bits -lm
 *     ./linear-bits > tests/run/linear_bits.out
 */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { MOST = 25 };
typedef double grid[MOST][MOST];

static double number(uint64_t seed, uint64_t i) {
    return (double)((31 * i * i * i + 17 * i + seed) % 1009);
}

static uint64_t mix(uint64_t check, double x) {
    uint64_t bits;
    memcpy(&bits, &x, sizeof bits);
    return (check ^ bits) * 0x100000001b3u;
}

static void show(size_t rows, size_t cols, grid a) {
    uint64_t check = 0;
    for (size_t i = 0; i < rows; i++)
        for (size_t j = 0; j < cols; j++) check = mix(check, a[i][j]);
    printf(" %llu", (unsigned long long)check);
}

static void fill(size_t rows, size_t cols, grid a) {
    for (size_t i = 0; i < rows; i++)
        for (size_t j = 0; j < cols; j++) a[i][j] = number(13, i * cols + j);
}

/* Eliminate the columns of `a` and `x` together: solve for all columns of `x`. */
static double eliminate(size_t n, size_t cols, grid a, grid x) {
    double determinant = 1.0;
    int odd = 0;
    for (size_t k = 0; k < n; k++) {
        size_t p = k;
        for (size_t i = k + 1; i < n; i++)
            if (fabs(a[i][k]) > fabs(a[p][k])) p = i;
        if (a[p][k] == 0.0) abort();
        for (size_t j = 0; p != k && j < n; j++) {
            double t = a[k][j]; a[k][j] = a[p][j]; a[p][j] = t;
        }
        for (size_t j = 0; p != k && j < cols; j++) {
            double t = x[k][j]; x[k][j] = x[p][j]; x[p][j] = t;
        }
        odd ^= p != k;
        determinant *= a[k][k];
        for (size_t i = k + 1; i < n; i++) {
            double factor = a[i][k] / a[k][k];
            for (size_t j = k; j < n; j++) a[i][j] -= factor * a[k][j];
            for (size_t j = 0; j < cols; j++) x[i][j] -= factor * x[k][j];
        }
    }
    for (size_t i = n; i-- > 0;)
        for (size_t j = 0; j < cols; j++) {
            for (size_t r = i + 1; r < n; r++) x[i][j] -= a[i][r] * x[r][j];
            x[i][j] /= a[i][i];
        }
    return odd ? -determinant : determinant;
}

static void equations(size_t n) {
    static grid a, x;
    fill(n, n, a);
    for (size_t i = 0; i < n; i++) x[i][0] = number(5, i);
    double determinant = eliminate(n, 1, a, x);
    show(n, 1, x);
    printf(" %llu", (unsigned long long)mix(0, determinant));
    fill(n, n, a);
    for (size_t i = 0; i < n; i++)
        for (size_t j = 0; j < n; j++) x[i][j] = i == j;
    eliminate(n, n, a, x);
    show(n, n, x);
}

static void triangle(size_t n) {
    static grid m, l;
    fill(n, n, m);
    memset(l, 0, sizeof l);
    for (size_t i = 0; i < n; i++)
        for (size_t j = 0; j <= i; j++) {
            double rest = 0.0;
            for (size_t k = 0; k < n; k++) rest += m[i][k] * m[j][k];
            for (size_t k = 0; k < j; k++) rest -= l[i][k] * l[j][k];
            if (i == j && rest <= 0.0) abort();
            l[i][j] = i == j ? sqrt(rest) : rest / l[j][j];
        }
    show(n, n, l);
}

/* x - scale v (v . x), for column `j` of `x`, where v[k] is one. */
static void reflect(size_t rows, size_t k, const double *v, double scale, grid x, size_t j) {
    double sum = x[k][j];
    for (size_t i = k + 1; i < rows; i++) sum += v[i] * x[i][j];
    x[k][j] -= scale * sum;
    for (size_t i = k + 1; i < rows; i++) x[i][j] -= scale * v[i] * sum;
}

static void reflections(size_t rows, size_t cols) {
    static grid a, q, x, v;
    double scales[MOST];
    fill(rows, cols, a);
    for (size_t k = 0; k < cols; k++) {
        double size = 0.0, sum = 0.0;
        for (size_t i = k; i < rows; i++) size = fmax(size, fabs(a[i][k]));
        scales[k] = 0.0;
        for (size_t i = k; i < rows; i++) v[k][i] = 0.0;
        if (size == 0.0) continue;
        for (size_t i = k; i < rows; i++) {
            v[k][i] = a[i][k] / size;
            sum += v[k][i] * v[k][i];
        }
        double length = sqrt(sum), head = v[k][k];
        double diagonal = head > 0.0 ? -length : length;
        scales[k] = (diagonal - head) / diagonal;
        for (size_t i = k + 1; i < rows; i++) v[k][i] /= head - diagonal;
        a[k][k] = size * diagonal;
        for (size_t i = k + 1; i < rows; i++) a[i][k] = 0.0;
        for (size_t j = k + 1; j < cols; j++) reflect(rows, k, v[k], scales[k], a, j);
    }
    for (size_t j = 0; j < cols; j++) {
        for (size_t i = 0; i < rows; i++) q[i][j] = i == j;
        for (size_t k = cols; k-- > 0;) reflect(rows, k, v[k], scales[k], q, j);
    }
    show(rows, cols, q);
    show(cols, cols, a);
    for (size_t i = 0; i < rows; i++) x[i][0] = number(5, i);
    /* The library multiplies the scale and the sum first for a single vector. */
    for (size_t k = 0; k < cols; k++) {
        double sum = x[k][0];
        for (size_t i = k + 1; i < rows; i++) sum += v[k][i] * x[i][0];
        double step = scales[k] * sum;
        x[k][0] -= step;
        for (size_t i = k + 1; i < rows; i++) x[i][0] -= step * v[k][i];
    }
    for (size_t i = cols; i-- > 0;) {
        for (size_t r = i + 1; r < cols; r++) x[i][0] -= a[i][r] * x[r][0];
        if (a[i][i] == 0.0) abort();
        x[i][0] /= a[i][i];
    }
    show(cols, 1, x);
}

int main(void) {
    const size_t sizes[] = {1, 2, 3, 8, 20};
    for (size_t s = 0; s < sizeof sizes / sizeof *sizes; s++) {
        size_t n = sizes[s];
        printf("%zu", n);
        equations(n);
        triangle(n);
        reflections(n, n);
        reflections(n + 5, n);
        printf("\n");
    }
    return 0;
}
