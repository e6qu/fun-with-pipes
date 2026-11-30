/* The harness substitutes the actual generated destructor names. */
static int probe_small_free(void) {
    V values[HEAP_CHUNK / 16 + 1];
    size_t initial = fwp_heap.live;
    for (unsigned cls = 0; cls < HEAP_NCLS; cls++) {
        uint32_t size = fwp_heap.slot[cls];
        uint32_t reciprocal = (uint32_t)((((uint64_t)1 << 32) + size - 1) / size);
        for (uint64_t offset = 0; offset < HEAP_CHUNK; offset++)
            if ((offset * reciprocal >> 32) != offset / size) return 244;
        for (unsigned kind = 0; kind < HEAP_KINDS; kind++) {
            size_t count = HEAP_CHUNK / size + 1;
            for (size_t i = 0; i < count; i++) {
                values[i] = fwp_rc_fresh(PTR(fwp_heap_alloc(size, kind)));
                *(uint64_t *)(uintptr_t)values[i] = i;
            }
            for (size_t i = count; i-- > 0;) {
                size_t ci;
                heap_chunk *chunk = fwp_heap_chunk_of((uintptr_t)values[i], &ci);
                size_t slot = ((uintptr_t)values[i] & (HEAP_CHUNK - 1)) / chunk->slot;
                uint8_t *counter = chunk->rc ? &chunk->rc[slot] : NULL;
                if (counter && *counter != 1) return 245;
                if (*(uint64_t *)(uintptr_t)values[i] != i) return 246;
                /* Exercise both exact-one and wide-count metadata cleanup. */
                if (counter && i == 0)
                    for (unsigned j = 0; j < 300; j++) fwp_rc_dup(values[i]);
#ifdef PROBE_BAD_RECIPROCAL
                if (counter && slot != 0) chunk->recip = 0;
#endif
                if (counter && i != 0) fwp_rc_free_last(values[i]);
                else fwp_mem_free((void *)(uintptr_t)values[i]);
                if (counter && *counter != 0) return 247;
                V reused = PTR(fwp_heap_alloc(size, kind));
                if (reused != values[i] || (counter && *counter != 0)) return 248;
                fwp_mem_free((void *)(uintptr_t)reused);
            }
            if (fwp_heap.live != initial || fwp_heap.rc_wide_len != 0) return 249;
        }
    }
    /* Big allocations keep their original count clearing/chunk-release path. */
    V big = fwp_rc_fresh(PTR(fwp_heap_alloc(HEAP_MAX_SMALL + 1, 0)));
    uint8_t *counter = fwp_rc_slot(big);
    if (!counter || *counter != 1) return 250;
    fwp_rc_free_last(big);
    if (*counter || fwp_heap.live != initial) return 251;
    return 0;
}

int main(void) {
    fwp_heap_start();
    size_t initial = fwp_heap.live;
    V pair = fwp_rc_fresh(fwp_tuple2(7, 9));
    size_t occupied = fwp_heap.live;
    for (int i = 0; i < 300; i++) fwp_rc_dup(pair);
    probe_lookups = 0;
    for (int i = 0; i < 300; i++) {
        PROBE_PAIR(pair);
        if (fwp_heap.live != occupied) return 231;
    }
    if (probe_lookups != 300 || !fwp_rc_last(pair)) return 232;
    probe_lookups = 0;
    PROBE_PAIR(pair);
    if (fwp_heap.live != initial) return 233;
    if (probe_lookups != 1) return 234;

    /* The physical allocator must clear the slot before reusing this address. */
    V reused = fwp_tuple2(11, 13);
    if (reused != pair || fwp_rc_last(reused)) return 235;
    PROBE_PAIR(reused); /* An allocated but uncounted object is not ours. */
    if (fwp_heap.live != occupied || OBJ(reused)->f[0] != 11) return 236;
    fwp_rc_fresh(reused);
    fwp_rc_dup(reused);
    fwp_rc_free_obj(reused); /* Generic callers must still check ownership. */
    if (fwp_heap.live != occupied) return 237;
    PROBE_PAIR(reused);
    PROBE_PAIR(reused);
    if (fwp_heap.live != initial) return 238;
    uint64_t unmanaged[4] = {0};
    PROBE_PAIR(PTR(unmanaged));
    PROBE_PAIR(0);
    if (fwp_heap.live != initial) return 239;

    V list = 0;
    for (int i = 0; i < 32; i++) list = fwp_rc_fresh(fwp_cons(i, list));
    probe_lookups = 0;
    PROBE_LIST(list);
    if (probe_lookups != 33 || fwp_heap.live != initial) return 240;

    V owner = fwp_rc_fresh(fwp_arr_new(32));
    for (int i = 0; i < 32; i++) ARR(owner)->d[i] = i;
    fwp_rc_dup(owner);
    fwp_array_view *view = fwp_alloc(sizeof *view);
    view->len = FWP_ARRAY_VIEW_FLAG | 16;
    view->owner = owner;
    view->data = (const unsigned char *)(ARR(owner)->d + 8);
    V slice = fwp_rc_fresh(PTR(view));
    probe_lookups = 0;
    PROBE_ARRAY(slice);
    if (probe_lookups != 2 || !fwp_rc_last(owner)) return 241;
    if (ARR(owner)->d[8] != 8) return 242;
    PROBE_ARRAY(owner);
    if (fwp_heap.live != initial) return 243;
    return probe_small_free();
}
