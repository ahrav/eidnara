// A preloaded wall clock for one child process: CLOCK_REALTIME (and the coarse one, time() and
// gettimeofday()) read the host's clock plus the signed count of milliseconds held in the file that
// STEPCLOCK_FILE names. The monotonic clocks are passed through, so the child's wall clock steps while
// its monotonic time keeps its pace. The host's clock is never set.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>

static int (*real_clock_gettime)(clockid_t, struct timespec *);
static volatile int64_t *step_ms;
static int64_t none;

static void load(void) {
    if (real_clock_gettime) return;
    real_clock_gettime = dlsym(RTLD_NEXT, "clock_gettime");
    step_ms = &none;
    const char *path = getenv("STEPCLOCK_FILE");
    if (!path) return;
    int fd = open(path, O_RDONLY | O_CLOEXEC);
    if (fd < 0) return;
    void *map = mmap(NULL, sizeof(int64_t), PROT_READ, MAP_SHARED, fd, 0);
    close(fd);
    if (map != MAP_FAILED) step_ms = map;
}

int clock_gettime(clockid_t clock, struct timespec *out) {
    load();
    int result = real_clock_gettime(clock, out);
    if (result == 0 && (clock == CLOCK_REALTIME || clock == CLOCK_REALTIME_COARSE)) {
        int64_t step = *step_ms;
        int64_t nanos = (int64_t)out->tv_nsec + (step % 1000) * 1000000;
        int64_t secs = (int64_t)out->tv_sec + step / 1000;
        if (nanos < 0) { nanos += 1000000000; secs -= 1; }
        if (nanos >= 1000000000) { nanos -= 1000000000; secs += 1; }
        out->tv_sec = secs;
        out->tv_nsec = nanos;
    }
    return result;
}

int gettimeofday(struct timeval *restrict out, void *restrict zone) {
    (void)zone;
    struct timespec now;
    if (clock_gettime(CLOCK_REALTIME, &now) != 0) return -1;
    if (out) { out->tv_sec = now.tv_sec; out->tv_usec = now.tv_nsec / 1000; }
    return 0;
}

time_t time(time_t *out) {
    struct timespec now;
    clock_gettime(CLOCK_REALTIME, &now);
    if (out) *out = now.tv_sec;
    return now.tv_sec;
}
