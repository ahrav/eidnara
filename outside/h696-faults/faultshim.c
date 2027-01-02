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
static int64_t disk_mode_early(void);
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
    void *map = mmap(NULL, 24, PROT_READ, MAP_SHARED, fd, 0);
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
    if (disk_mode_early() == 3) { errno = EIO; return -1; }
    if (!real_fsync) real_fsync = dlsym(RTLD_NEXT, "fsync");
    wait_for_the_disk();
    return real_fsync(fd);
}

int fdatasync(int fd) {
    if (disk_mode_early() == 3) { errno = EIO; return -1; }
    if (!real_fdatasync) real_fdatasync = dlsym(RTLD_NEXT, "fdatasync");
    wait_for_the_disk();
    return real_fdatasync(fd);
}

// The failing disk: bytes 16 to 23 of the same file hold a mode. 1: each write to a regular file fails with ENOSPC
// ("the disk is full"); 2: each write to a regular file fails with EIO; 3: each fsync and fdatasync fails with EIO
// and syncs nothing. No byte is written and no disk is filled: the call returns -1 ahead of the kernel.
#include <sys/stat.h>
#include <sys/uio.h>
static int64_t disk_mode(void) { return offset_ns ? offset_ns[2] : 0; }
static int fails(int fd) {
    int64_t mode = disk_mode();
    struct stat st;
    if (mode != 1 && mode != 2) return 0;
    if (fstat(fd, &st) != 0 || !S_ISREG(st.st_mode)) return 0;
    errno = mode == 1 ? ENOSPC : EIO;
    return 1;
}
ssize_t write(int fd, const void *buf, size_t count) {
    static ssize_t (*real)(int, const void *, size_t);
    if (!real) real = dlsym(RTLD_NEXT, "write");
    if (fails(fd)) return -1;
    return real(fd, buf, count);
}
ssize_t pwrite(int fd, const void *buf, size_t count, off_t offset) {
    static ssize_t (*real)(int, const void *, size_t, off_t);
    if (!real) real = dlsym(RTLD_NEXT, "pwrite");
    if (fails(fd)) return -1;
    return real(fd, buf, count, offset);
}
ssize_t pwrite64(int fd, const void *buf, size_t count, off_t offset) {
    static ssize_t (*real)(int, const void *, size_t, off_t);
    if (!real) real = dlsym(RTLD_NEXT, "pwrite64");
    if (fails(fd)) return -1;
    return real(fd, buf, count, offset);
}
ssize_t writev(int fd, const struct iovec *iov, int iovcnt) {
    static ssize_t (*real)(int, const struct iovec *, int);
    if (!real) real = dlsym(RTLD_NEXT, "writev");
    if (fails(fd)) return -1;
    return real(fd, iov, iovcnt);
}
static int64_t disk_mode_early(void) { return disk_mode(); }

// Mode 4: each read of a regular file fails with EIO ("the disk cannot be read").
static int read_fails(int fd) {
    struct stat st;
    if (disk_mode() != 4) return 0;
    if (fstat(fd, &st) != 0 || !S_ISREG(st.st_mode)) return 0;
    errno = EIO;
    return 1;
}
ssize_t read(int fd, void *buf, size_t count) {
    static ssize_t (*real)(int, void *, size_t);
    if (!real) real = dlsym(RTLD_NEXT, "read");
    if (read_fails(fd)) return -1;
    return real(fd, buf, count);
}
ssize_t pread(int fd, void *buf, size_t count, off_t offset) {
    static ssize_t (*real)(int, void *, size_t, off_t);
    if (!real) real = dlsym(RTLD_NEXT, "pread");
    if (read_fails(fd)) return -1;
    return real(fd, buf, count, offset);
}
ssize_t pread64(int fd, void *buf, size_t count, off_t offset) {
    static ssize_t (*real)(int, void *, size_t, off_t);
    if (!real) real = dlsym(RTLD_NEXT, "pread64");
    if (read_fails(fd)) return -1;
    return real(fd, buf, count, offset);
}
