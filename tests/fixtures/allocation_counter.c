/* Count the heap requests of any program that uses malloc (LD_PRELOAD, glibc).
 * At exit, one line on standard error: requests, requested bytes and the
 * largest number of usable bytes held at once. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <malloc.h>
#include <stdatomic.h>
#include <stddef.h>
#include <stdio.h>

extern void *__libc_malloc(size_t);
extern void *__libc_calloc(size_t, size_t);
extern void *__libc_realloc(void *, size_t);
extern void *__libc_memalign(size_t, size_t);
extern void __libc_free(void *);

static atomic_size_t requests, bytes, live, peak;

static void *record(void *memory, size_t size) {
    if (!memory) return memory;
    atomic_fetch_add(&requests, 1);
    atomic_fetch_add(&bytes, size);
    size_t usable = malloc_usable_size(memory);
    size_t now = atomic_fetch_add(&live, usable) + usable, seen = atomic_load(&peak);
    while (now > seen && !atomic_compare_exchange_weak(&peak, &seen, now)) {}
    return memory;
}

void *malloc(size_t size) { return record(__libc_malloc(size), size); }
void *calloc(size_t count, size_t size) { return record(__libc_calloc(count, size), count * size); }
void *memalign(size_t alignment, size_t size) { return record(__libc_memalign(alignment, size), size); }
void *aligned_alloc(size_t alignment, size_t size) { return memalign(alignment, size); }

int posix_memalign(void **result, size_t alignment, size_t size) {
    void *memory = memalign(alignment, size);
    if (!memory) return ENOMEM;
    *result = memory;
    return 0;
}

void free(void *memory) {
    if (memory) atomic_fetch_sub(&live, malloc_usable_size(memory));
    __libc_free(memory);
}

void *realloc(void *memory, size_t size) {
    size_t before = memory ? malloc_usable_size(memory) : 0;
    void *moved = __libc_realloc(memory, size);
    if (moved || !size) atomic_fetch_sub(&live, before);
    return record(moved, size);
}

__attribute__((destructor)) static void report(void) {
    fprintf(stderr, "allocations %zu %zu %zu\n", atomic_load(&requests), atomic_load(&bytes), atomic_load(&peak));
}
