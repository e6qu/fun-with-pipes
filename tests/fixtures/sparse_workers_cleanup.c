static jmp_buf kernel_jump;
static int kernel_recover(void) {return 1;}
static V sparse_indices(size_t n, const int64_t *values) {
    V a=fwp_rc_fresh(fwp_arr_new(n));
    for(size_t i=0;i<n;i++) ARR(a)->d[i]=(V)(values ? values[i] : (int64_t)i);
    return a;
}
int main(void) {
    fwp_heap_start();fwp_fns=fwp_fn_table;fwp_init_consts();
    size_t initial=fwp_heap.live;
    const size_t n=1025;
    /* A diagonal matrix. */
    V starts=sparse_indices(n+1,NULL),columns=sparse_indices(n,NULL);
    V values=fwp_rc_fresh(fwp_arr_new(n)),x=fwp_rc_fresh(fwp_arr_new(n));
    for(size_t i=0;i<n;i++) {ARR(values)->d[i]=fwp_from_f64(0.5);ARR(x)->d[i]=fwp_from_f64((double)i);}
    size_t live_bytes=fwp_heap.live;
    for(int threads=1;threads<=4;threads+=3) {
        kernel_requests=0;kernel_managed_requests=kernel_thread_attempts=kernel_thread_started=kernel_thread_joined=0;
        V result=fwp_p_device_sparse(threads,starts,columns,values,x);
        if(ARR(result)->len!=n)return 247;
        for(size_t i=0;i<n;i++) if(fwp_f64(ARR(result)->d[i])!=(double)i*0.5)return 247;
        fwp_rc_free_arr(result);
        /* Only the result is allocated, and workers need no scratch storage. */
        if(fwp_heap.live!=live_bytes || atomic_load(&kernel_requests) || kernel_managed_requests!=1 ||
           kernel_thread_started!=threads-1 || kernel_thread_joined!=threads-1)return 248;
    }
    /* 0: result allocation; 1: starting a worker; 2 to 5: columns and starts out of
     * range, in the last and the first worker's rows; 6 to 9: wrong lengths and counts. */
    for(int which=0;which<10;which++) {
        kernel_managed_requests=kernel_thread_attempts=kernel_thread_started=kernel_thread_joined=0;
        int64_t old=0;
        V *slot=which==2 ? &ARR(columns)->d[n-1] : which==3 ? &ARR(columns)->d[0]
               : which==4 ? &ARR(starts)->d[n] : which==5 ? &ARR(starts)->d[1] : NULL;
        if(slot) {old=(int64_t)*slot;*slot=(V)(which==3 ? -1 : which==5 ? INT64_MIN : (int64_t)n+1);}
        V empty=fwp_rc_fresh(fwp_arr_new(0));
        size_t before=fwp_heap.live;
        kernel_managed_left=which==0 ? 1:0;
        kernel_thread_fail=which==1 ? 2:0;
        fwp_trap_recover=kernel_recover;fwp_trap_jb=&kernel_jump;fwp_trap_cleanup=fwp_cleanups;
        if(!setjmp(kernel_jump)) {
            fwp_p_device_sparse(which==8 ? 0 : which==9 ? 257 : 4, which==6 ? empty : starts,
                                which==7 ? empty : columns, values, x);
            return 247;
        }
        kernel_managed_left=kernel_thread_fail=0;
        fwp_trap_recover=NULL;fwp_trap_jb=NULL;
        if(fwp_cleanups || fwp_heap.live!=before)return 248;
        if(kernel_thread_started!=kernel_thread_joined)return 249;
        if(which==1 && kernel_thread_started!=1)return 249;
        if(which>=2 && which<=5 && kernel_thread_started!=3)return 249;
        if(slot) *slot=(V)old;
        fwp_rc_free_arr(empty);
    }
    fwp_rc_free_arr(x);fwp_rc_free_arr(values);fwp_rc_free_arr(columns);fwp_rc_free_arr(starts);
    if(fwp_heap.live!=initial)return 248;
    puts("sparse products: every failure joined its workers and released the result");
    return 0;
}
