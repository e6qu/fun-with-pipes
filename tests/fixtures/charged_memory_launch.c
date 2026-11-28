#define _GNU_SOURCE
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <sys/prctl.h>
#include <unistd.h>

int main(int argc, char **argv) {
    if (argc < 5) return 90;
    pid_t parent = (pid_t)strtol(argv[1], NULL, 10);
    if (prctl(PR_SET_PDEATHSIG, SIGKILL) || getppid() != parent) return 91;
    size_t bytes = strtoull(argv[3], NULL, 10);
    if (bytes) {
        volatile char *p = mmap(NULL, bytes, PROT_READ | PROT_WRITE,
                               MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
        if (p == MAP_FAILED || madvise((void *)p, bytes, MADV_NOHUGEPAGE)) return 92;
        long page = sysconf(_SC_PAGESIZE);
        if (page <= 0) return 93;
        for (size_t i = 0; i < bytes; i += (size_t)page) p[i] = 1;
    }
    int fd = open(argv[2], O_WRONLY);
    if (fd < 0) return 94;
    if (write(fd, "0", 1) != 1 || close(fd)) return 95;
    if (raise(SIGSTOP)) return 96;
    execv(argv[4], argv + 4);
    perror("execv");
    return 97;
}
