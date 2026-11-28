#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <unistd.h>

static size_t bytes;

static void *allocate(int touch) {
    volatile char *p = mmap(NULL, bytes, PROT_READ | PROT_WRITE,
                           MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    if (p == MAP_FAILED || madvise((void *)p, bytes, MADV_NOHUGEPAGE)) exit(80);
    long page = sysconf(_SC_PAGESIZE);
    if (page <= 0) exit(81);
    if (touch) for (size_t i = 0; i < bytes; i += (size_t)page) p[i] = 1;
    return (void *)p;
}

static void release(void *p) { if (munmap(p, bytes)) exit(82); }
static void *worker(void *unused) { (void)unused; release(allocate(1)); return NULL; }

int main(int argc, char **argv) {
    if (argc != 3) return 83;
    bytes = strtoull(argv[2], NULL, 10);
    if (!bytes || bytes > 64 * 1024 * 1024) return 84;
    if (!strcmp(argv[1], "sleep")) { sleep(60); return 0; }
    if (!strcmp(argv[1], "fail")) return 7;
    if (!strcmp(argv[1], "signal")) { raise(SIGTERM); return 85; }
    if (!strcmp(argv[1], "oom")) {
        bytes = 64 * 1024 * 1024;
        for (int i = 0; i < 5; i++) (void)allocate(1);
        return 93;
    }
    if (!strcmp(argv[1], "tasklimit")) {
        pid_t children[40];
        int count = 0, limited = 0;
        for (; count < 40; count++) {
            pid_t pid = fork();
            if (!pid) { sleep(60); _exit(0); }
            if (pid < 0) { limited = errno == EAGAIN; break; }
            children[count] = pid;
        }
        for (int i = 0; i < count; i++) if (kill(children[i], SIGKILL)) return 95;
        for (int i = 0; i < count; i++) if (waitpid(children[i], NULL, 0) != children[i]) return 96;
        return limited ? 0 : 97;
    }
    if (!strcmp(argv[1], "fork-sleep")) {
        pid_t pid = fork();
        if (pid < 0) return 86;
        if (!pid) { if (setsid() < 0) _exit(94); sleep(60); _exit(0); }
        sleep(60);
        return 0;
    }
    if (!strcmp(argv[1], "thread")) {
        pthread_t thread;
        if (pthread_create(&thread, NULL, worker, NULL) || pthread_join(thread, NULL)) return 87;
    } else if (!strcmp(argv[1], "fork")) {
        int ready[2], finish[2];
        if (pipe(ready) || pipe(finish)) return 88;
        pid_t pid = fork();
        if (pid < 0) return 86;
        if (!pid) {
            void *p = allocate(1);
            char c;
            if (write(ready[1], "r", 1) != 1 || read(finish[0], &c, 1) != 1) _exit(89);
            release(p);
            _exit(0);
        }
        char c;
        if (read(ready[0], &c, 1) != 1) return 89;
        void *p = allocate(1);
        if (write(finish[1], "f", 1) != 1) return 89;
        int status;
        if (waitpid(pid, &status, 0) != pid || status) return 90;
        release(p);
        close(ready[0]); close(ready[1]); close(finish[0]); close(finish[1]);
    } else if (!strcmp(argv[1], "touch") || !strcmp(argv[1], "reserve") || !strcmp(argv[1], "exec")) {
        void *p = allocate(strcmp(argv[1], "reserve") != 0);
        if (!strcmp(argv[1], "exec")) {
            printf("control exec %zu\n", bytes);
            fflush(stdout);
            execl("/bin/true", "/bin/true", (char *)NULL);
            return 91;
        }
        release(p);
    } else return 92;
    printf("control %s %zu\n", argv[1], bytes);
    return 0;
}
