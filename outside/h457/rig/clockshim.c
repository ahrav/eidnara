// After seat h303, for seat h457: a clock for one process tree. LD_PRELOAD=clockshim.so H457_CLOCK_OFFSET_SECONDS=<n> moves what
// clock_gettime(CLOCK_REALTIME), gettimeofday and time answer by n seconds, in the processes that load it; the host's clock stays.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdlib.h>
#include <sys/time.h>
#include <time.h>
static long offset_seconds(void) {
    static long value = -1;
    if (value < 0) {
        const char *text = getenv("H457_CLOCK_OFFSET_SECONDS");
        value = text ? atol(text) : 0;
    }
    return value;
}
int clock_gettime(clockid_t id, struct timespec *ts) {
    static int (*real)(clockid_t, struct timespec *) = 0;
    if (!real) real = dlsym(RTLD_NEXT, "clock_gettime");
    int result = real(id, ts);
    if (result == 0 && (id == CLOCK_REALTIME || id == CLOCK_REALTIME_COARSE)) ts->tv_sec += offset_seconds();
    return result;
}
int gettimeofday(struct timeval *tv, void *tz) {
    static int (*real)(struct timeval *, void *) = 0;
    if (!real) real = dlsym(RTLD_NEXT, "gettimeofday");
    int result = real(tv, tz);
    if (result == 0 && tv) tv->tv_sec += offset_seconds();
    return result;
}
time_t time(time_t *out) {
    static time_t (*real)(time_t *) = 0;
    if (!real) real = dlsym(RTLD_NEXT, "time");
    time_t now = real(0) + offset_seconds();
    if (out) *out = now;
    return now;
}
