// h282clock: a preloaded wall clock for the child processes of one experiment (seat h282, after h103's
// stepped_clock.c). CLOCK_REALTIME, its coarse twin, gettimeofday() and time() read the host's clock
// plus a signed count of milliseconds that stands as ASCII in the first 24 bytes of the file that
// H282_CLOCK_FILE names. The file is mapped once and read at every call, so a writer that overwrites
// the bytes in place (no truncation) steps the clock of every process that maps it. The monotonic
// clocks pass through: the wall clock steps while elapsed time keeps its pace, which is what a resume
// from sleep, a time server's correction or `date -s` does to a running process. Absolute waits on
// the wall clock (pthread_cond_timedwait and its kin) get the step taken out again, so that a waiter
// sleeps as long as it meant to. The host's clock is never set. The stamps that the file system
// writes on the child's files stay the host's.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <pthread.h>
#include <semaphore.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>

#define WIDTH 24
static int (*real_clock_gettime)(clockid_t, struct timespec *);
static int (*real_cond_timedwait)(pthread_cond_t *, pthread_mutex_t *, const struct timespec *);
static int (*real_cond_clockwait)(pthread_cond_t *, pthread_mutex_t *, clockid_t, const struct timespec *);
static int (*real_sem_timedwait)(sem_t *, const struct timespec *);
static int (*real_clock_nanosleep)(clockid_t, int, const struct timespec *, struct timespec *);
static const volatile char *words;
static const char none[WIDTH] = "0";

static void load(void) {
    if (real_clock_gettime) return;
    // The default version by name: a plain dlsym can answer with the compat symbol of the old condvar layout.
    real_cond_timedwait = dlvsym(RTLD_NEXT, "pthread_cond_timedwait", "GLIBC_2.3.2");
    if (!real_cond_timedwait) real_cond_timedwait = dlsym(RTLD_NEXT, "pthread_cond_timedwait");
    real_cond_clockwait = dlsym(RTLD_NEXT, "pthread_cond_clockwait");
    real_sem_timedwait = dlsym(RTLD_NEXT, "sem_timedwait");
    real_clock_nanosleep = dlsym(RTLD_NEXT, "clock_nanosleep");
    words = none;
    const char *path = getenv("H282_CLOCK_FILE");
    if (path) {
        int fd = open(path, O_RDONLY | O_CLOEXEC);
        if (fd >= 0) {
            void *map = mmap(NULL, WIDTH, PROT_READ, MAP_SHARED, fd, 0);
            close(fd);
            if (map != MAP_FAILED) words = map;
        }
    }
    real_clock_gettime = dlsym(RTLD_NEXT, "clock_gettime");
}

static int64_t step_ms(void) {
    char copy[WIDTH + 1];
    for (int i = 0; i < WIDTH; i++) copy[i] = words[i];
    copy[WIDTH] = 0;
    return strtoll(copy, NULL, 10);
}

static void shift(struct timespec *t, int64_t ms) {
    int64_t nanos = (int64_t)t->tv_nsec + (ms % 1000) * 1000000;
    int64_t secs = (int64_t)t->tv_sec + ms / 1000;
    if (nanos < 0) { nanos += 1000000000; secs -= 1; }
    if (nanos >= 1000000000) { nanos -= 1000000000; secs += 1; }
    t->tv_sec = secs;
    t->tv_nsec = nanos;
}

int clock_gettime(clockid_t clock, struct timespec *out) {
    load();
    int result = real_clock_gettime(clock, out);
    if (result == 0 && (clock == CLOCK_REALTIME || clock == CLOCK_REALTIME_COARSE)) shift(out, step_ms());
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

// An absolute time on the wall clock is past 2001 (10^9 s); one on a monotonic clock is the host's uptime.
static int on_wall_clock(const struct timespec *t) { return t && t->tv_sec > 1000000000; }

int pthread_cond_timedwait(pthread_cond_t *c, pthread_mutex_t *m, const struct timespec *until) {
    load();
    if (!on_wall_clock(until)) return real_cond_timedwait(c, m, until);
    struct timespec host = *until;
    shift(&host, -step_ms());
    return real_cond_timedwait(c, m, &host);
}

int pthread_cond_clockwait(pthread_cond_t *c, pthread_mutex_t *m, clockid_t clock, const struct timespec *until) {
    load();
    if (clock != CLOCK_REALTIME || !on_wall_clock(until)) return real_cond_clockwait(c, m, clock, until);
    struct timespec host = *until;
    shift(&host, -step_ms());
    return real_cond_clockwait(c, m, clock, &host);
}

int sem_timedwait(sem_t *s, const struct timespec *until) {
    load();
    if (!on_wall_clock(until)) return real_sem_timedwait(s, until);
    struct timespec host = *until;
    shift(&host, -step_ms());
    return real_sem_timedwait(s, &host);
}

int clock_nanosleep(clockid_t clock, int flags, const struct timespec *t, struct timespec *left) {
    load();
    if (clock != CLOCK_REALTIME || !(flags & TIMER_ABSTIME) || !on_wall_clock(t))
        return real_clock_nanosleep(clock, flags, t, left);
    struct timespec host = *t;
    shift(&host, -step_ms());
    return real_clock_nanosleep(clock, flags, &host, left);
}
