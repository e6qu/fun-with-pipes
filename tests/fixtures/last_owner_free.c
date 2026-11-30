/* The harness substitutes the actual generated destructor names. */
static int probe_children(void) {
    size_t initial = fwp_heap.live;
    for (int round = 0; round < 64; round++) {
        V text = fwp_rc_fresh(fwp_cstr("child"));
        size_t child_live = fwp_heap.live;
        V parent = fwp_rc_fresh(fwp_tuple2(text, 42));
        size_t occupied = fwp_heap.live;
        fwp_rc_dup(parent);
        probe_lookups = 0;
        PROBE_MIXED(parent);
        if (probe_lookups != 1 || fwp_heap.live != occupied) return 201;
        fwp_rc_dup(text);
        probe_lookups = 0;
        PROBE_MIXED(parent);
        if (fwp_heap.live != child_live || STR(text)->len != 5 ||
                memcmp(STR(text)->d, "child", 5)) return 202;
        if (probe_lookups != 3) return 204;
        PROBE_STRING(text);
        if (fwp_heap.live != initial) return 203;

        text = fwp_rc_fresh(fwp_cstr("child"));
        parent = fwp_rc_fresh(fwp_tuple2(text, 42));
        probe_parent = parent;
        probe_child = text;
        probe_child_freed = 0;
        probe_lookups = 0;
        PROBE_MIXED(parent);
        probe_parent = probe_child = 0;
        if (probe_lookups != 3 || !probe_child_freed || fwp_heap.live != initial) return 205;
    }
    uint64_t unmanaged[4] = {0};
    PROBE_MIXED(PTR(unmanaged));
    PROBE_MIXED(0);
    if (fwp_heap.live != initial) return 206;

    V text = fwp_rc_fresh(fwp_cstr("shared"));
    V array = fwp_rc_fresh(fwp_arr_new(4));
    for (int i = 0; i < 4; i++) { fwp_rc_dup(text); ARR(array)->d[i] = text; }
    fwp_rc_dup(array);
    fwp_array_view *view = fwp_alloc(sizeof *view);
    view->len = FWP_ARRAY_VIEW_FLAG | 2;
    view->owner = array;
    view->data = (const unsigned char *)(ARR(array)->d + 1);
    V slice = fwp_rc_fresh(PTR(view));
    probe_lookups = 0;
    PROBE_TEXTS(slice);
    if (probe_lookups != 3 || !fwp_rc_last(array)) return 207;
    probe_lookups = 0;
    PROBE_TEXTS(array);
    if (probe_lookups != 6 || !fwp_rc_last(text) || STR(text)->len != 6) return 208;
    PROBE_STRING(text);
    if (fwp_heap.live != initial) return 209;

    for (unsigned columns = 1; columns <= 2; columns++) {
        text = fwp_rc_fresh(fwp_cstr("key"));
        fwp_map *map = fwp_alloc(sizeof *map + 2 * columns * sizeof(V));
        map->len = 2;
        for (unsigned i = 0; i < 2; i++) {
            if (i == 0) { fwp_rc_dup(text); map->d[0] = text; }
            else map->d[columns * i] = fwp_rc_fresh(fwp_cstr("second"));
            if (columns == 2) map->d[columns * i + 1] = i;
        }
        V value = fwp_rc_fresh(PTR(map));
        probe_lookups = 0;
        if (columns == 1) PROBE_KEYS(value); else PROBE_HEADERS(value);
        if (probe_lookups != 4 || !fwp_rc_last(text)) return 210;
        PROBE_STRING(text);
        if (fwp_heap.live != initial) return 211;
    }

    V next = 0;
    V chain = fwp_rc_fresh(fwp_record(1, &next));
    for (int i = 0; i < 32; i++) {
        next = fwp_rc_fresh(fwp_some(chain));
        chain = fwp_rc_fresh(fwp_record(1, &next));
    }
    probe_lookups = 0;
    PROBE_CHAIN(chain);
    if (probe_lookups != 131 || fwp_heap.live != initial) return 212;

    for (int expired = 0; expired <= 1; expired++) {
        fwp_chan *channel = fwp_mem_alloc(sizeof *channel);
        memset(channel, 0, sizeof *channel);
        V strong = fwp_rc_fresh(PTR(channel));
        V weak = fwp_p_channel_downgrade(strong);
        if (expired) fwp_channel_drop(strong);
        size_t metadata_live = fwp_heap.live;
        text = fwp_rc_fresh(fwp_cstr("weak"));
        V parent = fwp_rc_fresh(fwp_tuple2(weak, text));
        PROBE_WEAK(parent);
        if (!expired) {
            if (fwp_heap.live != metadata_live || channel->weak->target != strong ||
                    !fwp_rc_last(strong) || !fwp_rc_last(weak)) return 213;
            fwp_channel_drop(strong);
        }
        if (fwp_heap.live != initial) return 214;
    }
    return 0;
}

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
    int children = probe_children();
    return children ? children : probe_small_free();
}
