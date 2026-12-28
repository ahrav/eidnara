// Seat h210's clock: a preloaded library for the seat's OWN processes. It moves the wall clock that a process
// reads (clock_gettime of the realtime clocks, gettimeofday, time) by the number of seconds that stands in the
// file named by H210_CLOCK_FILE (a negative number reads the past). The file is read again at most once a real
// second, so every process of a run follows one clock, and the seat can let days pass by writing the file.
// The machine's clock is not touched, monotonic clocks are not touched, and no file of the product is changed.
// Build: cc -O2 -fPIC -shared -o clock.so clock.c -ldl
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <stdlib.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>

static int (*real_clock_gettime)(clockid_t, struct timespec *);
static long long cached_offset;
static time_t cached_at = -1;

static long long offset_seconds(void) {
    if (!real_clock_gettime) real_clock_gettime = dlsym(RTLD_NEXT, "clock_gettime");
    struct timespec mono;
    real_clock_gettime(CLOCK_MONOTONIC_COARSE, &mono);
    if (mono.tv_sec == cached_at) return cached_offset;
    const char *path = getenv("H210_CLOCK_FILE");
    long long value = 0;
    if (path) {
        int fd = open(path, O_RDONLY | O_CLOEXEC);
        if (fd >= 0) {
            char buf[64];
            ssize_t n = read(fd, buf, sizeof buf - 1);
            close(fd);
            if (n > 0) {
                buf[n] = 0;
                value = atoll(buf);
            }
        }
    }
    cached_offset = value;
    cached_at = mono.tv_sec;
    return value;
}

int clock_gettime(clockid_t id, struct timespec *ts) {
    if (!real_clock_gettime) real_clock_gettime = dlsym(RTLD_NEXT, "clock_gettime");
    int r = real_clock_gettime(id, ts);
    if (r == 0 && ts && (id == CLOCK_REALTIME || id == CLOCK_REALTIME_COARSE)) ts->tv_sec += offset_seconds();
    return r;
}

int gettimeofday(struct timeval *tv, void *tz) {
    struct timespec ts;
    int r = clock_gettime(CLOCK_REALTIME, &ts);
    if (r == 0 && tv) {
        tv->tv_sec = ts.tv_sec;
        tv->tv_usec = ts.tv_nsec / 1000;
    }
    (void)tz;
    return r;
}

time_t time(time_t *out) {
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    if (out) *out = ts.tv_sec;
    return ts.tv_sec;
}

// --- carried across exec -------------------------------------------------------------------------------------
// The product starts its daemon with an environment of three names, so a preload set in the harness's
// environment would end at the launcher. Each exec of a process that holds this library therefore puts the
// library back into the child's environment. No file of the product is changed; the child is the product's own
// binary, started the product's own way.
#include <spawn.h>
#include <string.h>
#ifndef H210_PRELOAD_ENTRY
#error "build with -DH210_PRELOAD_ENTRY and -DH210_CLOCK_ENTRY"
#endif
extern char **environ;
static int (*real_execve)(const char *, char *const[], char *const[]);
static int (*real_execvpe)(const char *, char *const[], char *const[]);
static int (*real_fexecve)(int, char *const[], char *const[]);
static int (*real_posix_spawn)(pid_t *, const char *, const posix_spawn_file_actions_t *, const posix_spawnattr_t *,
                               char *const[], char *const[]);
static int (*real_posix_spawnp)(pid_t *, const char *, const posix_spawn_file_actions_t *, const posix_spawnattr_t *,
                                char *const[], char *const[]);
__attribute__((constructor)) static void h210_init(void) {
    real_clock_gettime = dlsym(RTLD_NEXT, "clock_gettime");
    real_execve = dlsym(RTLD_NEXT, "execve");
    real_execvpe = dlsym(RTLD_NEXT, "execvpe");
    real_fexecve = dlsym(RTLD_NEXT, "fexecve");
    real_posix_spawn = dlsym(RTLD_NEXT, "posix_spawn");
    real_posix_spawnp = dlsym(RTLD_NEXT, "posix_spawnp");
}
#define H210_ENV_CAP 4096
static char *const *carried(char *const envp[], char **buf) {
    size_t n = 0;
    int preload = 0, file = 0;
    for (; envp && envp[n]; n++) {
        if (!strncmp(envp[n], "LD_PRELOAD=", 11)) preload = 1;
        if (!strncmp(envp[n], "H210_CLOCK_FILE=", 16)) file = 1;
    }
    if ((preload && file) || n + 3 > H210_ENV_CAP) return envp;
    for (size_t i = 0; i < n; i++) buf[i] = envp[i];
    if (!preload) buf[n++] = (char *)H210_PRELOAD_ENTRY;
    if (!file) buf[n++] = (char *)H210_CLOCK_ENTRY;
    buf[n] = NULL;
    return buf;
}
int execve(const char *path, char *const argv[], char *const envp[]) {
    char *buf[H210_ENV_CAP];
    return real_execve(path, argv, carried(envp, buf));
}
int execvpe(const char *file, char *const argv[], char *const envp[]) {
    char *buf[H210_ENV_CAP];
    return real_execvpe(file, argv, carried(envp, buf));
}
int execvp(const char *file, char *const argv[]) { return execvpe(file, argv, environ); }
int execv(const char *path, char *const argv[]) { return execve(path, argv, environ); }
int fexecve(int fd, char *const argv[], char *const envp[]) {
    char *buf[H210_ENV_CAP];
    return real_fexecve(fd, argv, carried(envp, buf));
}
int posix_spawn(pid_t *pid, const char *path, const posix_spawn_file_actions_t *fa, const posix_spawnattr_t *at,
                char *const argv[], char *const envp[]) {
    char *buf[H210_ENV_CAP];
    return real_posix_spawn(pid, path, fa, at, argv, carried(envp, buf));
}
int posix_spawnp(pid_t *pid, const char *file, const posix_spawn_file_actions_t *fa, const posix_spawnattr_t *at,
                 char *const argv[], char *const envp[]) {
    char *buf[H210_ENV_CAP];
    return real_posix_spawnp(pid, file, fa, at, argv, carried(envp, buf));
}
