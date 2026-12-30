/* Exercise ownership separately from algorithm timing. Injected traps occur only after scratch/results have acquired a cleanup owner. */
static jmp_buf la_failure;
static int la_events, la_fail_at;
static int la_recover(void) { return 1; }
static void la_event(void) {
    if (++la_events == la_fail_at) fwp_trap("solver allocation probe");
}
static V la_input(const double *values, size_t count) {
    V array = fwp_rc_fresh(fwp_arr_new(count));
    for (size_t i = 0; i < count; i++) ARR(array)->d[i] = fwp_from_f64(values[i]);
    return array;
}
static V la_call(V matrix, V rhs) {
    return fwp_p_cg(8, fwp_from_f64(0.000001), 2, matrix, rhs);
}
int main(void) {
    fwp_heap_start();
    fwp_fns = fwp_fn_table;
    fwp_init_consts();
    size_t baseline = fwp_heap.live;
    const double diagonal[] = {4, 0, 0, 9}, vector[] = {8, 18};
    V matrix = la_input(diagonal, 4), rhs = la_input(vector, 2);
    size_t live_bytes = fwp_heap.live;
    for (int iteration = 0; iteration < 256; iteration++) {
        la_events = 0;
        V result = la_call(matrix, rhs);
        if (fabs(fwp_f64(ARR(result)->d[0]) - 2.0) > 1e-9 ||
            fabs(fwp_f64(ARR(result)->d[1]) - 2.0) > 1e-9) return 221;
        fwp_rc_free_arr(result);
        if (fwp_heap.live != live_bytes) return 222;
    }
    int allocations = la_events;
    if (allocations != 6) return 229;
    fwp_trap_recover = la_recover;
    fwp_trap_jb = &la_failure;
    fwp_trap_cleanup = fwp_cleanups;
    for (int step = 1; step <= allocations; step++) {
        la_events = 0; la_fail_at = step;
        if (!setjmp(la_failure)) { (void)la_call(matrix, rhs); return 223; }
        if (fwp_cleanups != fwp_trap_cleanup ||
            (fwp_heap.live != live_bytes)) return 224;
        if (*fwp_rc_slot(matrix) != 1 || *fwp_rc_slot(rhs) != 1) return 225;
    }
    la_fail_at = 0;
    fwp_trap_recover = 0; fwp_trap_jb = 0; fwp_trap_cleanup = 0;
    for (size_t i = 0; i < 4; i++)
        if (fwp_f64(ARR(matrix)->d[i]) != diagonal[i]) return 227;
    fwp_rc_free_arr(matrix); fwp_rc_free_arr(rhs);
    if (fwp_heap.live != baseline) return 228;
    return 0;
}
