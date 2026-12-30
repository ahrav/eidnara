// A plant of the outside seat h318: the wall clock of a process, moved by H318_CLOCK_OFFSET_S seconds.
//   gcc -shared -fPIC -O2 -o libh318clock.so clock-shim.c -ldl
// Loaded with LD_PRELOAD into the processes of one arm. The monotonic clocks stay as they are.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdlib.h>
#include <sys/time.h>
#include <time.h>

static long offset(void) {
    static long value;
    static int read;
    if (!read) {
        const char *text = getenv("H318_CLOCK_OFFSET_S");
        value = text ? atol(text) : 0;
        read = 1;
    }
    return value;
}

int clock_gettime(clockid_t id, struct timespec *at) {
    static int (*real)(clockid_t, struct timespec *);
    if (!real) real = dlsym(RTLD_NEXT, "clock_gettime");
    int result = real(id, at);
    if (result == 0 && (id == CLOCK_REALTIME || id == CLOCK_REALTIME_COARSE)) at->tv_sec += offset();
    return result;
}

int gettimeofday(struct timeval *at, void *zone) {
    static int (*real)(struct timeval *, void *);
    if (!real) real = dlsym(RTLD_NEXT, "gettimeofday");
    int result = real(at, zone);
    if (result == 0 && at) at->tv_sec += offset();
    return result;
}

time_t time(time_t *at) {
    static time_t (*real)(time_t *);
    if (!real) real = dlsym(RTLD_NEXT, "time");
    time_t now = real(NULL) + offset();
    if (at) *at = now;
    return now;
}
