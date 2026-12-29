/* The workloads of science_peer.fwp, with the same algorithms and results. */
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct { uint64_t key, stream, position, spare; } prng;

static uint64_t bits(double x) { uint64_t b; memcpy(&b, &x, 8); return b; }
static double number(uint64_t b) { double x; memcpy(&x, &b, 8); return x; }
static uint64_t mix(uint64_t check, double x) { return (check ^ bits(x)) * 0x100000001b3; }

static void block(uint64_t key, uint64_t stream, uint64_t index, uint64_t *first, uint64_t *second) {
    uint32_t a = (uint32_t)index, b = (uint32_t)(index >> 32), c = (uint32_t)stream, d = (uint32_t)(stream >> 32);
    uint32_t left = (uint32_t)key, right = (uint32_t)(key >> 32);
    for (int round = 0; round < 10; round++) {
        uint64_t p = UINT64_C(0xD2511F53) * a, q = UINT64_C(0xCD9E8D57) * c;
        a = (uint32_t)(q >> 32) ^ b ^ left;
        b = (uint32_t)q;
        c = (uint32_t)(p >> 32) ^ d ^ right;
        d = (uint32_t)p;
        left += 0x9E3779B9;
        right += 0xBB67AE85;
    }
    *first = a | (uint64_t)b << 32;
    *second = c | (uint64_t)d << 32;
}

static prng seed(uint64_t key) { return (prng){key, 0, 0, 0}; }

static uint64_t next(prng *g) {
    uint64_t value;
    if (g->position & 1) {
        value = g->spare;
        g->spare = 0;
    } else {
        block(g->key, g->stream, g->position >> 1, &value, &g->spare);
    }
    g->position++;
    return value;
}

static double uniform(prng *g) { return (double)(next(g) >> 11) * 0x1p-53; }
static double open_uniform(prng *g) { return ((double)(next(g) >> 12) + 0.5) * 0x1p-52; }

static uint64_t below(uint64_t n, prng *g) {
    for (;;) {
        unsigned __int128 product = (unsigned __int128)next(g) * n;
        uint64_t low = (uint64_t)product;
        if (low >= n || low >= (0 - n) % n) return (uint64_t)(product >> 64);
    }
}

/* The natural logarithm of a positive normal number. */
static double ln(double x) {
    uint64_t b = bits(x), exponent = (b + 0x00095f6400000000) >> 52;
    double n = (double)exponent - 1023.0;
    double f = number(b + 0x3ff0000000000000 - (exponent << 52)) - 1.0;
    double s = f / (2.0 + f), z = s * s, w = z * z, half = 0.5 * f * f;
    double r = z * (0.6666666666666735 + w * (0.2857142874366239 + w * (0.1818357216161805 + w * 0.14798198605116586)))
        + w * (0.3999999999940942 + w * (0.22222198432149784 + w * 0.15313837699209373));
    double rest = s * (half + r) + n * 1.9082149292705877e-10;
    return n * 0.6931471803691238 - (half - rest - f);
}

static double normal_quantile(double p) {
    double q = p - 0.5;
    if (fabs(q) <= 0.425) {
        double r = 0.180625 - q * q;
        return (q * (3.3871328727963665 + r * (133.14166789178438 + r * (1971.5909503065513 + r * (13731.69376550946 + r * (45921.95393154987 + r * (67265.7709270087 + r * (33430.57558358813 + r * 2509.0809287301227)))))))) / (1.0 + r * (42.31333070160091 + r * (687.1870074920579 + r * (5394.196021424751 + r * (21213.794301586597 + r * (39307.89580009271 + r * (28729.085735721943 + r * 5226.495278852854)))))));
    }
    double tail = q < 0.0 ? p : 1.0 - p, s = sqrt(0.0 - ln(tail)), z;
    if (s <= 5.0) {
        double r = s - 1.6;
        z = (1.4234371107496835 + r * (4.630337846156546 + r * (5.769497221460691 + r * (3.6478483247632045 + r * (1.2704582524523684 + r * (0.2417807251774506 + r * (0.022723844989269184 + r * 0.0007745450142783414))))))) / (1.0 + r * (2.053191626637759 + r * (1.6763848301838038 + r * (0.6897673349851 + r * (0.14810397642748008 + r * (0.015198666563616457 + r * (0.0005475938084995345 + r * 1.0507500716444169e-09)))))));
    } else {
        double r = s - 5.0;
        z = (6.657904643501103 + r * (5.463784911164114 + r * (1.7848265399172913 + r * (0.29656057182850487 + r * (0.026532189526576124 + r * (0.0012426609473880784 + r * (2.7115555687434876e-05 + r * 2.0103343992922881e-07))))))) / (1.0 + r * (0.599832206555888 + r * (0.1369298809227358 + r * (0.014875361290850615 + r * (0.0007868691311456133 + r * (1.8463183175100548e-05 + r * (1.421511758316446e-07 + r * 2.0442631033899397e-15)))))));
    }
    return q < 0.0 ? 0.0 - z : z;
}

static void *allocate(size_t count) {
    void *memory = malloc(count * 8);
    if (!memory) { fputs("out of memory\n", stderr); exit(1); }
    return memory;
}

static double *uniforms(size_t size, prng *g) {
    double *xs = allocate(size);
    for (size_t i = 0; i < size; i++) xs[i] = uniform(g);
    return xs;
}

static uint64_t fill(size_t size, uint64_t repeats) {
    uint64_t check = 0;
    for (uint64_t i = 0; i < repeats; i++) {
        prng g = seed(i);
        double *xs = uniforms(size, &g);
        check = mix(check, xs[size - 1]);
        free(xs);
    }
    return check;
}

static uint64_t normal_sum(size_t size, uint64_t repeats) {
    uint64_t check = 0;
    for (uint64_t i = 0; i < repeats; i++) {
        prng g = seed(i);
        double total = 0.0;
        for (size_t j = 0; j < size; j++) total += normal_quantile(open_uniform(&g));
        check = mix(check, total);
    }
    return check;
}

static uint64_t shuffle(int64_t *items, size_t size, uint64_t repeats) {
    prng g = seed(7);
    for (uint64_t i = 0; i < repeats; i++) {
        for (size_t last = size - 1; last >= 1; last--) {
            uint64_t pick = below(last + 1, &g);
            int64_t x = items[pick];
            items[pick] = items[last];
            items[last] = x;
        }
    }
    uint64_t check = 0;
    for (size_t i = 0; i < size; i++) check = mix(check, (double)items[i]);
    return check;
}

typedef struct { double value, rest; } sum;

static void add(sum *s, double x) {
    double total = s->value + x, moved = total - s->value;
    s->rest += (s->value - (total - moved)) + (x - moved);
    s->value = total;
}

/* Without the second pass of `stats` for extreme values, which stops here. */
static uint64_t summarize(const double *xs, size_t size, uint64_t check) {
    double smallest = INFINITY, largest = -INFINITY;
    for (size_t i = 0; i < size; i++) {
        double x = xs[i];
        if (x < smallest || x != x) smallest = x;
        if (x > largest || x != x) largest = x;
    }
    sum all = {0.0, 0.0}, squares = {0.0, 0.0};
    for (size_t i = 0; i < size; i++) add(&all, xs[i]);
    double count = (double)size, mean = (all.value + all.rest) / count, first = 0.0;
    for (size_t i = 0; i < size; i++) {
        double d = xs[i] - mean;
        first += d;
        add(&squares, d * d);
    }
    double second = squares.value + squares.rest;
    if (!(second > 1e-60 * count && second < 1e60 * count)) { fputs("extreme values\n", stderr); exit(1); }
    double sd = sqrt((second - first * first / count) / (count - 1.0));
    return mix(mix(mix(mix(check, mean), sd), smallest), largest);
}

static uint64_t summary(double *xs, size_t size, uint64_t repeats) {
    uint64_t check = 0;
    for (uint64_t i = 0; i < repeats; i++) {
        xs[i % size] = (double)i;
        check = summarize(xs, size, check);
    }
    return check;
}

static int64_t now(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) { perror("clock_gettime"); exit(1); }
    return (int64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}

int main(int count, char **arguments) {
    if (count != 4) { fputs("expected a workload, a size and a number of repeats\n", stderr); return 1; }
    const char *workload = arguments[1];
    size_t size = strtoull(arguments[2], 0, 10);
    uint64_t repeats = strtoull(arguments[3], 0, 10), check;
    int64_t start, stop;
    if (!strcmp(workload, "fill")) {
        start = now();
        check = fill(size, repeats);
        stop = now();
    } else if (!strcmp(workload, "normal")) {
        start = now();
        check = normal_sum(size, repeats);
        stop = now();
    } else if (!strcmp(workload, "shuffle")) {
        int64_t *items = allocate(size);
        for (size_t i = 0; i < size; i++) items[i] = (int64_t)i;
        start = now();
        check = shuffle(items, size, repeats);
        stop = now();
        free(items);
    } else if (!strcmp(workload, "summary")) {
        prng g = seed(11);
        double *xs = uniforms(size, &g);
        start = now();
        check = summary(xs, size, repeats);
        stop = now();
        free(xs);
    } else {
        fputs("unknown workload\n", stderr);
        return 1;
    }
    printf("%" PRIu64 " %" PRId64 "\n", check, stop - start);
    return 0;
}
