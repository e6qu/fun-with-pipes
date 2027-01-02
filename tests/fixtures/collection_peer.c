// The workloads of collection_peer.fwp, with the same results. Sums are checked
// for overflow, as in fwp. A map is an array of entries sorted by key.
#include <inttypes.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static _Noreturn void fail(const char *why) {
    fprintf(stderr, "%s\n", why);
    exit(1);
}

static void *space(size_t count, size_t size) {
    void *found = malloc(count * size + 1);
    if (!found) fail("out of memory");
    return found;
}

static int64_t add(int64_t a, int64_t b) {
    int64_t sum;
    if (__builtin_add_overflow(a, b, &sum)) fail("overflow");
    return sum;
}

static int64_t times(int64_t a, int64_t b) {
    int64_t product;
    if (__builtin_mul_overflow(a, b, &product)) fail("overflow");
    return product;
}

typedef struct { int64_t key, value; } entry;
typedef struct { entry *items; size_t count; } map;
typedef struct {
    size_t size;
    int64_t *numbers;
    char **texts;
    map m, other;
} input;

static map entries(size_t size, int64_t step) {
    map m = {space(size, sizeof(entry)), size};
    for (size_t i = 0; i < size; i++)
        m.items[i] = (entry){(int64_t)i * step, (int64_t)(i * 7919 % 1000003)};
    return m;
}

static int64_t get(map m, int64_t key) {
    size_t low = 0, high = m.count;
    while (low < high) {
        size_t middle = (low + high) / 2;
        if (m.items[middle].key < key) low = middle + 1;
        else high = middle;
    }
    return low < m.count && m.items[low].key == key ? m.items[low].value : 0;
}

static int64_t shown(map m) {
    int64_t answer = (int64_t)m.count + get(m, 6);
    free(m.items);
    return answer;
}

static int64_t sum(const input *in, int64_t i) {
    int64_t total = 0;
    for (size_t at = 0; at < in->size; at++) total = add(total, in->numbers[at]);
    return add(total, i);
}

static int64_t any(const input *in, int64_t i) {
    for (size_t at = 0; at < in->size; at++)
        if (in->numbers[at] == -1 - i) return 1;
    return 0;
}

static int64_t count(const input *in, int64_t i) {
    int64_t found = 0;
    for (size_t at = 0; at < in->size; at++) found += in->numbers[at] < 500000 + i;
    return found;
}

static int64_t words(const input *in, int64_t i) {
    char wanted[24];
    snprintf(wanted, sizeof wanted, "%" PRId64, i % 1000);
    int64_t found = 0;
    for (size_t at = 0; at < in->size; at++) found += strcmp(in->texts[at], wanted) == 0;
    return found;
}

static __attribute__((noinline)) int64_t *halved(const input *in, int64_t i) {
    int64_t *made = space(in->size, sizeof *made);
    for (size_t at = 0; at < in->size; at++) made[at] = add(in->numbers[at], i) / 2;
    return made;
}

static int64_t halves(const input *in, int64_t i) {
    int64_t *made = halved(in, i);
    int64_t answer = made[1];
    free(made);
    return answer;
}

static int64_t products(const input *in, int64_t i) {
    int64_t total = 0;
    for (size_t at = 0; at < in->m.count; at++)
        total = add(total, times(in->m.items[at].key, in->m.items[at].value));
    return add(total, i);
}

static void push(map *m, size_t *capacity, entry e) {
    if (m->count == *capacity) {
        *capacity = *capacity ? *capacity * 2 : 4;
        m->items = realloc(m->items, *capacity * sizeof(entry));
        if (!m->items) fail("out of memory");
    }
    m->items[m->count++] = e;
}

static int64_t filter(const input *in, int64_t i) {
    map made = {0};
    size_t capacity = 0;
    for (size_t at = 0; at < in->m.count; at++)
        if ((in->m.items[at].value + i) % 2 == 1) push(&made, &capacity, in->m.items[at]);
    return shown(made);
}

static int64_t merge(const input *in, int64_t i) {
    map a = in->m, b = in->other, made = {0};
    size_t x = 0, y = 0, capacity = 0;
    while (x < a.count || y < b.count) {
        if (y == b.count || (x < a.count && a.items[x].key < b.items[y].key)) {
            push(&made, &capacity, a.items[x++]);
        } else if (x == a.count || b.items[y].key < a.items[x].key) {
            push(&made, &capacity, b.items[y++]);
        } else {
            entry e = {a.items[x].key, add(add(a.items[x].value, b.items[y].value), i)};
            push(&made, &capacity, e);
            x++;
            y++;
        }
    }
    return shown(made);
}

static int64_t now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * INT64_C(1000000000) + t.tv_nsec;
}

int main(int argc, char **argv) {
    static const struct { const char *name; int64_t (*answer)(const input *, int64_t); } known[] = {
        {"sum", sum}, {"any", any}, {"count", count}, {"words", words},
        {"halves", halves}, {"entries", products}, {"filter", filter}, {"merge", merge},
    };
    if (argc != 4) fail("expected a workload, a size and a number of repeats");
    input in = {.size = strtoull(argv[2], NULL, 10)};
    int64_t repeats = strtoll(argv[3], NULL, 10);
    if (!strcmp(argv[1], "words")) {
        in.texts = space(in.size, sizeof *in.texts);
        for (size_t i = 0; i < in.size; i++) {
            in.texts[i] = space(8, 1);
            snprintf(in.texts[i], 8, "%zu", i * 7919 % 1000);
        }
    } else if (!strcmp(argv[1], "entries") || !strcmp(argv[1], "filter") || !strcmp(argv[1], "merge")) {
        in.m = entries(in.size, 2);
        if (!strcmp(argv[1], "merge")) in.other = entries(in.size, 3);
    } else {
        in.numbers = space(in.size, sizeof *in.numbers);
        for (size_t i = 0; i < in.size; i++) in.numbers[i] = (int64_t)(i * 7919 % 1000003);
    }
    for (size_t k = 0; k < sizeof known / sizeof *known; k++) {
        if (strcmp(argv[1], known[k].name)) continue;
        int64_t start = now();
        uint64_t check = 0;
        for (int64_t i = 0; i < repeats; i++)
            check = (check ^ (uint64_t)known[k].answer(&in, i)) * 0x100000001b3;
        printf("%" PRIu64 " %" PRId64 "\n", check, now() - start);
        return 0;
    }
    fail("unknown workload");
}
