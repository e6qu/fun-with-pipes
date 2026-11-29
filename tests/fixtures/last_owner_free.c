/* The harness substitutes the actual generated destructor names. */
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
    fwp_heap_finish();
    return 0;
}
