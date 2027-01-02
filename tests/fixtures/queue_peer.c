// The workloads of queue_peer.fwp, with the same results.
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

static uint64_t next(uint64_t random) {
    return random * 6364136223846793005 + 1442695040888963407;
}

static void *resized(void *old, size_t count, size_t size) {
    void *found = realloc(old, count * size);
    if (!found) fail("out of memory");
    return found;
}

// A ring: `count` elements from place `first`; the capacity is a power of two.
typedef struct { uint64_t *items; size_t capacity, first, count; } queue;

static void push_back(queue *q, uint64_t x) {
    if (q->count == q->capacity) {
        size_t old = q->capacity;
        q->capacity = old ? old * 2 : 8;
        q->items = resized(q->items, q->capacity, sizeof *q->items);
        if (q->first) memcpy(q->items + old, q->items, q->first * sizeof *q->items);
    }
    q->items[(q->first + q->count++) & (q->capacity - 1)] = x;
}

static uint64_t pop_front(queue *q) {
    uint64_t x = q->items[q->first];
    q->first = (q->first + 1) & (q->capacity - 1);
    q->count--;
    return x;
}

static uint64_t pop_back(queue *q) {
    return q->items[(q->first + --q->count) & (q->capacity - 1)];
}

typedef struct { uint64_t priority, value; } entry;
typedef struct { entry *items; size_t capacity, count; } heap;

static void push(heap *h, entry e) {
    if (h->count == h->capacity) {
        h->capacity = h->capacity ? h->capacity * 2 : 8;
        h->items = resized(h->items, h->capacity, sizeof *h->items);
    }
    size_t i = h->count++;
    while (i && h->items[(i - 1) / 2].priority > e.priority) {
        h->items[i] = h->items[(i - 1) / 2];
        i = (i - 1) / 2;
    }
    h->items[i] = e;
}

static entry pop(heap *h) {
    entry first = h->items[0], e = h->items[--h->count];
    size_t i = 0;
    for (;;) {
        size_t child = 2 * i + 1;
        if (child + 1 < h->count && h->items[child + 1].priority < h->items[child].priority) child++;
        if (child >= h->count || h->items[child].priority >= e.priority) break;
        h->items[i] = h->items[child];
        i = child;
    }
    h->items[i] = e;
    return first;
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
    int64_t start = 0, stop = 0;
    if (!strcmp(workload, "queue")) {
        queue q = {0};
        for (uint64_t i = 0; i < size; i++) push_back(&q, i);
        start = now();
        for (uint64_t r = 0; r < repeats; r++)
            for (uint64_t i = 0; i < size; i++) {
                uint64_t x = pop_front(&q);
                check = mix(check, x);
                push_back(&q, x + i);
            }
        stop = now();
        free(q.items);
    } else if (!strcmp(workload, "ends")) {
        start = now();
        for (uint64_t r = 0; r < repeats; r++) {
            queue q = {0};
            for (uint64_t i = 0; i < size; i++) push_back(&q, i);
            while (q.count) {
                check = mix(check, pop_front(&q));
                if (q.count) check = mix(check, pop_back(&q));
            }
            free(q.items);
        }
        stop = now();
    } else if (!strcmp(workload, "priority")) {
        heap h = {0};
        for (uint64_t i = 0; i < size; i++) {
            uint64_t p = i * 2654435761 % 4294967296;
            push(&h, (entry){p, p / 2});
        }
        start = now();
        for (uint64_t r = 0; r < repeats; r++) {
            uint64_t random = next(r + 1);
            for (uint64_t i = 0; i < size; i++) {
                entry e = pop(&h);
                check = mix(check, e.priority + e.value);
                random = next(random);
                uint64_t later = e.priority + (random >> 32);
                push(&h, (entry){later, later / 2});
            }
        }
        stop = now();
        free(h.items);
    } else
        fail("unknown workload");
    printf("%" PRIu64 " %" PRId64 "\n", check, stop - start);
    return 0;
}
