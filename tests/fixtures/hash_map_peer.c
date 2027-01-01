// The workloads of hash_map_peer.fwp, with the same results.
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static void fail(const char *why) {
    fprintf(stderr, "%s\n", why);
    exit(1);
}

static uint64_t mix(uint64_t check, uint64_t x) {
    return (check ^ x) * 0x100000001b3;
}

static void *reserve(size_t count, size_t size) {
    void *found = calloc(count, size);
    if (!found) fail("out of memory");
    return found;
}

// A key is a number or a text, which the table borrows.
typedef struct { uint64_t number; const char *data; size_t size; } key;
typedef struct { key key; uint64_t hash, count; } entry;
typedef struct { entry *entries; size_t capacity, used; } table;

static uint64_t hash_of(const key *k) {
    uint64_t hash = 0xcbf29ce484222325;
    if (k->data)
        for (size_t i = 0; i < k->size; i++) hash = mix(hash, (unsigned char)k->data[i]);
    else
        for (int i = 0; i < 8; i++) hash = mix(hash, k->number >> 8 * i & 255);
    return hash ^ hash >> 32;
}

static int same(const key *a, const key *b) {
    return a->data ? a->size == b->size && !memcmp(a->data, b->data, a->size) : a->number == b->number;
}

static entry *find(const table *t, const key *k, uint64_t hash) {
    size_t i = hash & (t->capacity - 1);
    while (t->entries[i].count && !(t->entries[i].hash == hash && same(&t->entries[i].key, k)))
        i = (i + 1) & (t->capacity - 1);
    return &t->entries[i];
}

static table counted(const key *keys, size_t count) {
    table t = {reserve(8, sizeof(entry)), 8, 0};
    for (size_t k = 0; k < count; k++) {
        uint64_t hash = hash_of(&keys[k]);
        entry *found = find(&t, &keys[k], hash);
        if (found->count++) continue;
        found->key = keys[k];
        found->hash = hash;
        if (++t.used * 2 <= t.capacity) continue;
        table larger = {reserve(t.capacity * 2, sizeof(entry)), t.capacity * 2, t.used};
        for (size_t i = 0; i < t.capacity; i++)
            if (t.entries[i].count)
                *find(&larger, &t.entries[i].key, t.entries[i].hash) = t.entries[i];
        free(t.entries);
        t = larger;
    }
    return t;
}

static uint64_t digest(const key *keys, size_t count) {
    table t = counted(keys, count);
    uint64_t sum = 0;
    for (size_t i = 0; i < t.capacity; i++) {
        const entry *e = &t.entries[i];
        if (e->count) sum += (e->key.data ? e->key.size : e->key.number) * (e->count * e->count);
    }
    free(t.entries);
    return sum;
}

static size_t collected(size_t count) {
    key one = {1, 0, 0};
    uint64_t hash = hash_of(&one);
    table t = {reserve(8, sizeof(entry)), 8, 0};
    uint64_t *values = 0;
    size_t capacity = 0;
    for (size_t k = 0; k < count; k++) {
        entry *found = find(&t, &one, hash);
        if (!found->count) { found->key = one; found->hash = hash; }
        if (found->count == capacity) {
            capacity = capacity ? capacity * 2 : 4;
            values = realloc(values, capacity * sizeof *values);
            if (!values) fail("out of memory");
        }
        values[found->count++] = k;
    }
    size_t size = find(&t, &one, hash)->count;
    if (size && values[size - 1] != size - 1) fail("wrong values");
    free(values);
    free(t.entries);
    return size;
}

static int64_t now(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) fail("no clock");
    return (int64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}

int main(int count, char **arguments) {
    if (count != 4) fail("expected a workload, a size and a number of repeats");
    const char *workload = arguments[1];
    uint64_t size = strtoull(arguments[2], 0, 10), repeats = strtoull(arguments[3], 0, 10), check = 0;
    if (!strcmp(workload, "collect")) {
        int64_t start = now();
        for (uint64_t i = 0; i < repeats; i++) check = mix(check, collected(size));
        printf("%" PRIu64 " %" PRId64 "\n", check, now() - start);
        return 0;
    }
    int text = !strcmp(workload, "text");
    if (!text && strcmp(workload, "integers") && strcmp(workload, "grow")) fail("unknown workload");
    size_t length = strcmp(workload, "grow") ? 100000 : 2 * size;
    key *keys = reserve(length, sizeof *keys);
    char *texts = text ? reserve(length, 24) : 0;
    for (size_t k = 0; k < length; k++) {
        keys[k].number = (k * 7919 + 13) % size * 1000003;
        if (!text) continue;
        keys[k].data = texts + 24 * k;
        keys[k].size = (size_t)snprintf(texts + 24 * k, 24, "%" PRIu64, keys[k].number);
    }
    check = digest(keys, length);
    int64_t start = now();
    for (uint64_t i = 0; i < repeats; i++) {
        table t = counted(keys, length);
        check = mix(check, t.used);
        free(t.entries);
    }
    int64_t stop = now();
    printf("%" PRIu64 " %" PRId64 "\n", check, stop - start);
    free(keys);
    free(texts);
    return 0;
}
