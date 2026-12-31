/* The matrix and Fourier workloads of linear_peer.c by LAPACK and FFTW. Their
 * algorithms and last digits differ, so only times are printed:
 * `linear_reference WORKLOAD SIZE REPEATS` gives the nanoseconds taken. */
#include <fftw3.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

void dgesv_(int *, int *, double *, int *, int *, double *, int *, int *);
void dsyevd_(char *, char *, int *, double *, int *, double *, double *, int *, int *, int *, int *);
void dgesdd_(char *, int *, int *, double *, int *, double *, double *, int *, double *, int *,
             double *, int *, int *, int *);

static void *space(size_t bytes) {
    void *p = malloc(bytes ? bytes : 1);
    if (!p) abort();
    return p;
}

static int64_t now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (int64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}

/* The routines first tell how much space they need, as every caller must ask. */
static void eigen(int n, double *a) {
    int info, ask = -1, lints;
    double *values = space(n * sizeof *values), size;
    dsyevd_("V", "U", &n, a, &n, values, &size, &ask, &lints, &ask, &info);
    int count = (int)size;
    double *work = space(count * sizeof *work);
    int *ints = space(lints * sizeof *ints);
    dsyevd_("V", "U", &n, a, &n, values, work, &count, ints, &lints, &info);
    if (info) abort();
    free(values); free(work); free(ints);
}

static void svd(int n, double *a) {
    int info, ask = -1;
    size_t square = (size_t)n * n * sizeof(double);
    double *values = space(n * sizeof *values), *u = space(square), *v = space(square), size;
    int *ints = space(8 * n * sizeof *ints);
    dgesdd_("S", &n, &n, a, &n, values, u, &n, v, &n, &size, &ask, ints, &info);
    int count = (int)size;
    double *work = space(count * sizeof *work);
    dgesdd_("S", &n, &n, a, &n, values, u, &n, v, &n, work, &count, ints, &info);
    if (info) abort();
    free(values); free(u); free(v); free(work); free(ints);
}

int main(int argc, char **argv) {
    if (argc != 4) return 2;
    int n = atoi(argv[2]), repeats = atoi(argv[3]);
    int64_t start;
    if (!strcmp(argv[1], "fourier")) {
        start = now();
        for (int i = 0; i < repeats; i++) {
            fftw_complex *x = fftw_malloc(n * sizeof *x);
            if (!x) abort();
            /* Like the library, prepare the tables for each transform. */
            fftw_plan plan = fftw_plan_dft_1d(n, x, x, FFTW_FORWARD, FFTW_ESTIMATE);
            for (int64_t k = 0; k < n; k++) {
                x[k][0] = (double)((31 * k + 17 * (k % 101) + i % 7) % 1009);
                x[k][1] = (double)((31 * k + 17 * (k % 101) + 5) % 1009);
            }
            fftw_execute(plan);
            fftw_destroy_plan(plan);
            fftw_cleanup();
            fftw_free(x);
        }
    } else {
        int symmetric = argv[1][0] == 'e';
        size_t square = (size_t)n * n * sizeof(double);
        double *a = space(square);
        for (int64_t i = 0; i < n; i++)
            for (int64_t j = 0; j < n; j++) {
                int64_t k = symmetric && j < i ? j * n + i : i * n + j, r = k % 1009;
                a[j * n + i] = (double)((31 * r * r * r + 17 * r + k / 1009) % 1009);
            }
        start = now();
        for (int i = 0; i < repeats; i++) {
            double *copy = space(square);
            memcpy(copy, a, square);
            if (symmetric) eigen(n, copy);
            else if (argv[1][0] == 's') svd(n, copy);
            else {
                int one = 1, info, *order = space(n * sizeof *order);
                double *x = space(n * sizeof *x);
                for (int k = 0; k < n; k++) x[k] = (double)(k % 11 + 1);
                dgesv_(&n, &one, copy, &n, order, x, &n, &info);
                if (info) abort();
                free(order); free(x);
            }
            free(copy);
        }
        free(a);
    }
    printf("%lld\n", (long long)(now() - start));
    return 0;
}
