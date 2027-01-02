// Seat h696: a library between one process and libc that moves the system clock that the process reads.
// It adds a signed 64-bit count of nanoseconds, held in the first 8 bytes of a file, to every reading of the
// system clock (CLOCK_REALTIME, CLOCK_REALTIME_COARSE, gettimeofday, time). The file is the one that H696_CLOCK
// names, or $HOME/h696-clock where that variable is not set (the daemon's launcher hands its child HOME and
// XDG_CONFIG_HOME alone). With no file the clock is the worker's own.
// The elapsed clocks (CLOCK_MONOTONIC, CLOCK_BOOTTIME) pass unchanged, as over a suspension or a set date.
// The worker's own clock is never touched: only a process that loads this library reads the offset.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>

static volatile const int64_t *offset_ns;
#include <errno.h>
static int (*real_fsync)(int);
static int (*real_fdatasync)(int);
static int (*real_clock_gettime)(clockid_t, struct timespec *);

__attribute__((constructor)) static void h696_init(void) {
    char home_path[4096];
    const char *path = getenv("H696_CLOCK");
    real_clock_gettime = dlsym(RTLD_NEXT, "clock_gettime");
    if (!path) {
        const char *home = getenv("HOME");
        if (!home || snprintf(home_path, sizeof home_path, "%s/h696-clock", home) >= (int)sizeof home_path) return;
        path = home_path;
    }
    int fd = open(path, O_RDONLY | O_CLOEXEC);
    if (fd < 0) return;
    void *map = mmap(NULL, 16, PROT_READ, MAP_SHARED, fd, 0);
    close(fd);
    if (map != MAP_FAILED) offset_ns = map;
}

static int64_t offset(void) { return offset_ns ? *offset_ns : 0; }

static int real_gettime(clockid_t id, struct timespec *ts) {
    if (real_clock_gettime) return real_clock_gettime(id, ts);
    return (int)syscall(SYS_clock_gettime, id, ts);
}

int clock_gettime(clockid_t id, struct timespec *ts) {
    int rc = real_gettime(id, ts);
    if (rc == 0 && ts && (id == CLOCK_REALTIME || id == CLOCK_REALTIME_COARSE)) {
        int64_t ns = (int64_t)ts->tv_sec * 1000000000LL + ts->tv_nsec + offset();
        ts->tv_sec = ns / 1000000000LL;
        ts->tv_nsec = ns % 1000000000LL;
        if (ts->tv_nsec < 0) { ts->tv_nsec += 1000000000LL; ts->tv_sec -= 1; }
    }
    return rc;
}

int gettimeofday(struct timeval *tv, void *tz) {
    struct timespec ts;
    (void)tz;
    if (clock_gettime(CLOCK_REALTIME, &ts) != 0) return -1;
    if (tv) { tv->tv_sec = ts.tv_sec; tv->tv_usec = ts.tv_nsec / 1000; }
    return 0;
}

time_t time(time_t *out) {
    struct timespec ts;
    if (clock_gettime(CLOCK_REALTIME, &ts) != 0) return (time_t)-1;
    if (out) *out = ts.tv_sec;
    return ts.tv_sec;
}

// The slow disk: each fsync and fdatasync of the process first waits the count of nanoseconds held in bytes 8 to 15
// of the same file (0 where the file holds 8 bytes alone). The data is then synced as the process asked.
static void wait_for_the_disk(void) {
    int64_t ns = offset_ns ? offset_ns[1] : 0;
    if (ns <= 0) return;
    struct timespec left = { ns / 1000000000LL, ns % 1000000000LL };
    while (nanosleep(&left, &left) != 0 && errno == EINTR) {}
}

int fsync(int fd) {
    if (!real_fsync) real_fsync = dlsym(RTLD_NEXT, "fsync");
    wait_for_the_disk();
    return real_fsync(fd);
}

int fdatasync(int fd) {
    if (!real_fdatasync) real_fdatasync = dlsym(RTLD_NEXT, "fdatasync");
    wait_for_the_disk();
    return real_fdatasync(fd);
}
