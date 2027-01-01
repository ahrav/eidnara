// After seats h303 and h457, for seat h573: a clock for one process tree. LD_PRELOAD=clockshim.so H573_CLOCK_OFFSET_SECONDS=<n> moves what
// clock_gettime(CLOCK_REALTIME), gettimeofday and time answer by n seconds, in the processes that load it; the host's clock stays.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdlib.h>
#include <sys/time.h>
#include <time.h>
static long offset_seconds(void) {
    static long value = -1;
    if (value < 0) {
        const char *text = getenv("H573_CLOCK_OFFSET_SECONDS");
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

// Seat h573's addition: the tip's launchers start the daemon with a cleaned environment (HOME and one variable of the product's own),
// so the two variables of this shim are put back into the environment of each program that a process under the shim starts.
#include <spawn.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>
extern char **environ;
static char pre_entry[4096];
static char off_entry[128];
__attribute__((constructor)) static void keep_entries(void) {
    const char *pre = getenv("LD_PRELOAD");
    const char *off = getenv("H573_CLOCK_OFFSET_SECONDS");
    if (pre && off) {
        snprintf(pre_entry, sizeof pre_entry, "LD_PRELOAD=%s", pre);
        snprintf(off_entry, sizeof off_entry, "H573_CLOCK_OFFSET_SECONDS=%s", off);
    }
}
static char **with_shim(char *const envp[]) {
    if (!pre_entry[0]) return (char **)envp;
    size_t n = 0;
    if (envp) while (envp[n]) n++;
    char **out = malloc((n + 3) * sizeof *out);
    if (!out) return (char **)envp;
    size_t k = 0;
    for (size_t i = 0; i < n; i++) {
        if (strncmp(envp[i], "LD_PRELOAD=", 11) == 0 || strncmp(envp[i], "H573_CLOCK_OFFSET_SECONDS=", 26) == 0) continue;
        out[k++] = envp[i];
    }
    out[k++] = pre_entry;
    out[k++] = off_entry;
    out[k] = 0;
    return out;
}
int execve(const char *path, char *const argv[], char *const envp[]) {
    static int (*real)(const char *, char *const[], char *const[]) = 0;
    if (!real) real = dlsym(RTLD_NEXT, "execve");
    return real(path, argv, with_shim(envp));
}
int execvpe(const char *file, char *const argv[], char *const envp[]) {
    static int (*real)(const char *, char *const[], char *const[]) = 0;
    if (!real) real = dlsym(RTLD_NEXT, "execvpe");
    return real(file, argv, with_shim(envp));
}
int execvp(const char *file, char *const argv[]) {
    static int (*real)(const char *, char *const[], char *const[]) = 0;
    if (!real) real = dlsym(RTLD_NEXT, "execvpe");
    return real(file, argv, with_shim(environ));
}
int execv(const char *path, char *const argv[]) {
    static int (*real)(const char *, char *const[], char *const[]) = 0;
    if (!real) real = dlsym(RTLD_NEXT, "execve");
    return real(path, argv, with_shim(environ));
}
int posix_spawn(pid_t *pid, const char *path, const posix_spawn_file_actions_t *fa, const posix_spawnattr_t *at, char *const argv[], char *const envp[]) {
    static int (*real)(pid_t *, const char *, const posix_spawn_file_actions_t *, const posix_spawnattr_t *, char *const[], char *const[]) = 0;
    if (!real) real = dlsym(RTLD_NEXT, "posix_spawn");
    return real(pid, path, fa, at, argv, with_shim(envp ? envp : environ));
}
int posix_spawnp(pid_t *pid, const char *file, const posix_spawn_file_actions_t *fa, const posix_spawnattr_t *at, char *const argv[], char *const envp[]) {
    static int (*real)(pid_t *, const char *, const posix_spawn_file_actions_t *, const posix_spawnattr_t *, char *const[], char *const[]) = 0;
    if (!real) real = dlsym(RTLD_NEXT, "posix_spawnp");
    return real(pid, file, fa, at, argv, with_shim(envp ? envp : environ));
}
