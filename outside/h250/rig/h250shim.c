// Seat h250's shim, loaded by LD_PRELOAD into the person's programs to make two conditions of a company laptop on a
// host where the seat may neither mount nor make a network namespace. It is test scaffolding and no part of the product.
//   H250_NET=loopback      connect() to an address that is not loopback fails with ENETUNREACH (port 53 stays open):
//                          the machine has no route out but through the proxy on loopback.
//   H250_BLOCK_IPS=a,b,c   connect() to one of these addresses fails with ECONNREFUSED: the public registry is closed.
//   H250_NOEXEC=/prefix    exec*() and posix_spawn*() of a file below the prefix fail with EACCES, as on a file system
//                          mounted noexec. (dlopen of a file there is not refused: the seat reads those from strace.)
//   H250_SHIM_LOG=file     each refusal is written there: pid, kind, what, the program.
// Limits: a program that is linked statically or makes the system call itself passes the shim; strace beside it shows that.
#define _GNU_SOURCE
#include <arpa/inet.h>
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <netinet/in.h>
#include <spawn.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

extern char **environ;

static int (*real_connect)(int, const struct sockaddr *, socklen_t);
static int (*real_execve)(const char *, char *const[], char *const[]);
static int (*real_spawn)(pid_t *, const char *, const posix_spawn_file_actions_t *, const posix_spawnattr_t *, char *const[], char *const[]);

__attribute__((constructor)) static void h250_init(void) {
    real_connect = dlsym(RTLD_NEXT, "connect");
    real_execve = dlsym(RTLD_NEXT, "execve");
    real_spawn = dlsym(RTLD_NEXT, "posix_spawn");
}

static const char *cfg(const char *name) {
    const char *v = getenv(name);
    return (v && *v) ? v : NULL;
}

static void note(const char *kind, const char *what) {
    const char *file = cfg("H250_SHIM_LOG");
    if (!file) return;
    int saved = errno;
    int fd = open(file, O_WRONLY | O_APPEND | O_CREAT | O_CLOEXEC, 0600);
    if (fd >= 0) {
        char line[PATH_MAX * 2 + 128];
        char exe[PATH_MAX] = "?";
        ssize_t n = readlink("/proc/self/exe", exe, sizeof exe - 1);
        if (n > 0) exe[n] = 0;
        int len = snprintf(line, sizeof line, "%d\t%s\t%s\t%s\n", (int)getpid(), kind, what, exe);
        if (len > 0) (void)!write(fd, line, (size_t)len);
        close(fd);
    }
    errno = saved;
}

static int listed(const char *list, const char *ip) {
    size_t n = strlen(ip);
    for (const char *p = list; *p;) {
        const char *end = strchrnul(p, ',');
        if ((size_t)(end - p) == n && strncmp(p, ip, n) == 0) return 1;
        if (!*end) break;
        p = end + 1;
    }
    return 0;
}

int connect(int fd, const struct sockaddr *addr, socklen_t len) {
    if (!real_connect) real_connect = dlsym(RTLD_NEXT, "connect");
    const char *mode = cfg("H250_NET");
    const char *blocked = cfg("H250_BLOCK_IPS");
    if ((mode || blocked) && addr) {
        char ip[INET6_ADDRSTRLEN] = "";
        int port = 0, loop = 1;
        if (addr->sa_family == AF_INET) {
            const struct sockaddr_in *a = (const struct sockaddr_in *)addr;
            inet_ntop(AF_INET, &a->sin_addr, ip, sizeof ip);
            port = ntohs(a->sin_port);
            loop = (ntohl(a->sin_addr.s_addr) >> 24) == 127;
        } else if (addr->sa_family == AF_INET6) {
            const struct sockaddr_in6 *a = (const struct sockaddr_in6 *)addr;
            inet_ntop(AF_INET6, &a->sin6_addr, ip, sizeof ip);
            port = ntohs(a->sin6_port);
            loop = IN6_IS_ADDR_LOOPBACK(&a->sin6_addr) || (IN6_IS_ADDR_V4MAPPED(&a->sin6_addr) && a->sin6_addr.s6_addr[12] == 127);
        }
        if (ip[0]) {
            char what[96];
            snprintf(what, sizeof what, "%s:%d", ip, port);
            if (mode && !loop && port != 53) {
                note("connect-refused", what);
                errno = ENETUNREACH;
                return -1;
            }
            if (blocked && listed(blocked, ip)) {
                note("connect-refused", what);
                errno = ECONNREFUSED;
                return -1;
            }
        }
    }
    return real_connect(fd, addr, len);
}

static int below_noexec(const char *path) {
    const char *prefix = cfg("H250_NOEXEC");
    if (!prefix || !path) return 0;
    char real[PATH_MAX];
    if (!realpath(path, real)) return 0;
    size_t n = strlen(prefix);
    return strncmp(real, prefix, n) == 0 && (real[n] == '/' || real[n] == 0);
}

int execve(const char *path, char *const argv[], char *const envp[]) {
    if (!real_execve) real_execve = dlsym(RTLD_NEXT, "execve");
    if (below_noexec(path)) {
        note("exec-refused", path);
        errno = EACCES;
        return -1;
    }
    return real_execve(path, argv, envp);
}

int execv(const char *path, char *const argv[]) { return execve(path, argv, environ); }

int execvpe(const char *file, char *const argv[], char *const envp[]) {
    if (!file || !*file) {
        errno = ENOENT;
        return -1;
    }
    if (strchr(file, '/')) return execve(file, argv, envp);
    const char *path = getenv("PATH");
    if (!path) path = "/usr/local/bin:/bin:/usr/bin";
    int denied = 0;
    char candidate[PATH_MAX];
    for (const char *p = path;;) {
        const char *end = strchrnul(p, ':');
        if (end == p) snprintf(candidate, sizeof candidate, "./%s", file);
        else snprintf(candidate, sizeof candidate, "%.*s/%s", (int)(end - p), p, file);
        execve(candidate, argv, envp);
        if (errno == EACCES) denied = 1;
        else if (errno != ENOENT && errno != ENOTDIR && errno != ESTALE && errno != ENODEV && errno != ETIMEDOUT) return -1;
        if (!*end) break;
        p = end + 1;
    }
    errno = denied ? EACCES : ENOENT;
    return -1;
}

int execvp(const char *file, char *const argv[]) { return execvpe(file, argv, environ); }

#define COLLECT(first)                                         \
    char *args[256];                                           \
    int count = 0;                                             \
    va_list ap;                                                \
    va_start(ap, first);                                       \
    args[count++] = (char *)first;                             \
    while (count < 255 && args[count - 1] != NULL) args[count++] = va_arg(ap, char *)

int execl(const char *path, const char *arg, ...) {
    COLLECT(arg);
    va_end(ap);
    return execve(path, args, environ);
}
int execlp(const char *file, const char *arg, ...) {
    COLLECT(arg);
    va_end(ap);
    return execvpe(file, args, environ);
}
int execle(const char *path, const char *arg, ...) {
    COLLECT(arg);
    char **envp = va_arg(ap, char **);
    va_end(ap);
    return execve(path, args, envp);
}

int posix_spawn(pid_t *pid, const char *path, const posix_spawn_file_actions_t *fa, const posix_spawnattr_t *attr, char *const argv[], char *const envp[]) {
    if (!real_spawn) real_spawn = dlsym(RTLD_NEXT, "posix_spawn");
    if (below_noexec(path)) {
        note("spawn-refused", path);
        return EACCES;
    }
    return real_spawn(pid, path, fa, attr, argv, envp);
}

int posix_spawnp(pid_t *pid, const char *file, const posix_spawn_file_actions_t *fa, const posix_spawnattr_t *attr, char *const argv[], char *const envp[]) {
    if (!file || !*file) return ENOENT;
    if (strchr(file, '/')) return posix_spawn(pid, file, fa, attr, argv, envp);
    const char *path = getenv("PATH");
    if (!path) path = "/usr/local/bin:/bin:/usr/bin";
    int denied = 0;
    char candidate[PATH_MAX];
    for (const char *p = path;;) {
        const char *end = strchrnul(p, ':');
        if (end == p) snprintf(candidate, sizeof candidate, "./%s", file);
        else snprintf(candidate, sizeof candidate, "%.*s/%s", (int)(end - p), p, file);
        if (access(candidate, X_OK) == 0) {
            if (below_noexec(candidate)) {
                note("spawn-refused", candidate);
                denied = 1;
            } else return real_spawn(pid, candidate, fa, attr, argv, envp);
        }
        if (!*end) break;
        p = end + 1;
    }
    return denied ? EACCES : ENOENT;
}
