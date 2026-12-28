// twoworld.c: seat h215's rig. A second "world" for a process tree on a worker that allows no namespace.
// The worker's own sandbox refuses unshare(2) of a user, mount or process namespace, so this supervisor
// gives one process tree two properties of a container by seccomp user notification:
//   -H PREFIX  a path under PREFIX does not exist for the tree (ENOENT): a path of another mount namespace;
//   -P         a process outside the tree does not exist for it: kill(2) and pidfd_open(2) answer ESRCH and
//              /proc/<pid> answers ENOENT: a process of another process namespace (the numbers stay the host's);
//   -L FILE    each refusal is appended to FILE.
// Every other call runs unchanged. It is a measurement's tool and no security boundary. It changes no product code.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <poll.h>
#include <signal.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/prctl.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include <sys/un.h>
#include <time.h>
#include <unistd.h>

#define MAXPID 4194304
static const char *hidden[16];
static int nhidden, hide_pids;
static FILE *logf;
static unsigned char *seen;

// which argument holds the path: 0 = arg0, 1 = (dirfd arg0, path arg1), 2 = arg1 without dirfd, 3 = sockaddr, 4 = pid
static const struct { int nr, kind; } calls[] = {
    {SYS_open, 0}, {SYS_stat, 0}, {SYS_lstat, 0}, {SYS_access, 0}, {SYS_readlink, 0}, {SYS_chdir, 0},
    {SYS_execve, 0}, {SYS_mkdir, 0}, {SYS_statfs, 0}, {SYS_unlink, 0}, {SYS_rmdir, 0},
    {SYS_openat, 1}, {SYS_openat2, 1}, {SYS_newfstatat, 1}, {SYS_statx, 1}, {SYS_faccessat, 1},
    {SYS_faccessat2, 1}, {SYS_readlinkat, 1}, {SYS_execveat, 1}, {SYS_mkdirat, 1}, {SYS_unlinkat, 1},
    {SYS_inotify_add_watch, 2}, {SYS_connect, 3}, {SYS_bind, 3}, {SYS_kill, 4}, {SYS_pidfd_open, 4},
};
#define NCALLS (int)(sizeof calls / sizeof calls[0])

static void say(pid_t tid, int nr, const char *what, const char *answer) {
    if (!logf) return;
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    char comm[32] = "?", p[64];
    snprintf(p, sizeof p, "/proc/%d/comm", tid);
    FILE *c = fopen(p, "r");
    if (c) { if (fgets(comm, sizeof comm, c)) comm[strcspn(comm, "\n")] = 0; fclose(c); }
    fprintf(logf, "%ld.%03ld tid=%d comm=%s nr=%d %s -> %s\n", (long)ts.tv_sec, ts.tv_nsec / 1000000, tid, comm, nr, what, answer);
    fflush(logf);
}

static int read_mem(pid_t tid, unsigned long addr, char *buf, size_t n, int string) {
    char mem[64];
    snprintf(mem, sizeof mem, "/proc/%d/mem", tid);
    int fd = open(mem, O_RDONLY | O_CLOEXEC);
    if (fd < 0) return -1;
    size_t got = 0;
    while (got < n) {
        size_t chunk = 4096 - ((addr + got) & 4095);
        if (chunk > n - got) chunk = n - got;
        ssize_t r = pread(fd, buf + got, chunk, (off_t)(addr + got));
        if (r <= 0) break;
        if (string && memchr(buf + got, 0, (size_t)r)) { close(fd); return 0; }
        got += (size_t)r;
    }
    close(fd);
    if (string) { if (got == n) got = n - 1; buf[got] = 0; return got ? 0 : -1; }
    return got == n ? 0 : -1;
}

// lexical: no "//", no "/./", ".." takes the component before it
static void normalize(char *p) {
    char out[2 * PATH_MAX + 2];
    size_t o = 0;
    for (char *s = p; *s;) {
        while (*s == '/') s++;
        if (!*s) break;
        char *e = strchrnul(s, '/');
        size_t len = (size_t)(e - s);
        if (len == 1 && s[0] == '.') { s = e; continue; }
        if (len == 2 && s[0] == '.' && s[1] == '.') { while (o && out[--o] != '/') {} s = e; continue; }
        out[o++] = '/';
        memcpy(out + o, s, len);
        o += len;
        s = e;
    }
    if (!o) out[o++] = '/';
    out[o] = 0;
    strcpy(p, out);
}

static int absolute(pid_t tid, int dirfd, const char *p, char *out, size_t n) {
    if (p[0] == '/') snprintf(out, n, "%s", p);
    else {
        char link[64], base[PATH_MAX];
        if (dirfd == AT_FDCWD) snprintf(link, sizeof link, "/proc/%d/cwd", tid);
        else snprintf(link, sizeof link, "/proc/%d/fd/%d", tid, dirfd);
        ssize_t k = readlink(link, base, sizeof base - 1);
        if (k < 0) return -1;
        base[k] = 0;
        if (base[0] != '/') return -1; // a socket or a pipe, not a directory
        snprintf(out, n, "%s/%s", base, p);
    }
    normalize(out);
    return 0;
}

static int field_of(pid_t pid, const char *key) {
    char p[64], line[256];
    snprintf(p, sizeof p, "/proc/%d/status", pid);
    FILE *f = fopen(p, "r");
    if (!f) return -1;
    int value = -1;
    size_t k = strlen(key);
    while (fgets(line, sizeof line, f))
        if (!strncmp(line, key, k)) { value = atoi(line + k); break; }
    fclose(f);
    return value;
}

static void note(pid_t tid) {
    if (tid <= 0 || tid >= MAXPID || seen[tid]) return;
    seen[tid] = 1;
    int tgid = field_of(tid, "Tgid:");
    if (tgid > 0 && tgid < MAXPID) seen[tgid] = 1;
}

// a process of this world has made a watched call, or is the child of one that has (a child probed before its exec)
static int member(long pid) {
    if (pid <= 0 || pid >= MAXPID) return 0;
    if (seen[pid]) return 1;
    long up = pid;
    for (int hop = 0; hop < 6; hop++) {
        int parent = field_of((pid_t)up, "PPid:");
        if (parent <= 1) return 0;
        if (seen[parent]) { seen[pid] = 1; return 1; }
        up = parent;
    }
    return 0;
}

static int refuse_path(pid_t tid, int nr, const char *abs) {
    for (int i = 0; i < nhidden; i++) {
        size_t len = strlen(hidden[i]);
        if (!strncmp(abs, hidden[i], len) && (abs[len] == '/' || abs[len] == 0)) { say(tid, nr, abs, "ENOENT (hidden path)"); return ENOENT; }
    }
    if (hide_pids && !strncmp(abs, "/proc/", 6) && abs[6] >= '1' && abs[6] <= '9') {
        char *end;
        long pid = strtol(abs + 6, &end, 10);
        if ((*end == '/' || *end == 0) && !member(pid)) { say(tid, nr, abs, "ENOENT (process of another world)"); return ENOENT; }
    }
    return 0;
}

static int decide(const struct seccomp_notif *req) {
    pid_t tid = (pid_t)req->pid;
    int nr = req->data.nr, kind = -1;
    note(tid);
    for (int i = 0; i < NCALLS; i++) if (calls[i].nr == nr) kind = calls[i].kind;
    char path[PATH_MAX + 1], abs[2 * PATH_MAX + 2];
    if (kind == 4) {
        long target = (long)(int)req->data.args[0];
        if (!hide_pids || target <= 0 || member(target)) return 0;
        snprintf(abs, sizeof abs, "pid %ld signal %d", target, nr == SYS_kill ? (int)req->data.args[1] : -1);
        say(tid, nr, abs, "ESRCH (process of another world)");
        return ESRCH;
    }
    if (kind == 3) {
        struct sockaddr_un sa;
        size_t len = (size_t)req->data.args[2];
        memset(&sa, 0, sizeof sa);
        if (len < sizeof(sa_family_t) + 1) return 0;
        if (len > sizeof sa) len = sizeof sa;
        if (read_mem(tid, req->data.args[1], (char *)&sa, len, 0) || sa.sun_family != AF_UNIX || sa.sun_path[0] == 0) return 0;
        char name[sizeof sa.sun_path + 1];
        memcpy(name, sa.sun_path, sizeof sa.sun_path);
        name[sizeof sa.sun_path] = 0;
        if (absolute(tid, AT_FDCWD, name, abs, sizeof abs)) return 0;
        return refuse_path(tid, nr, abs);
    }
    unsigned long addr = kind == 0 ? req->data.args[0] : req->data.args[1];
    int dirfd = kind == 1 ? (int)req->data.args[0] : AT_FDCWD;
    if (!addr || read_mem(tid, addr, path, sizeof path, 1)) return 0;
    if (!path[0] && dirfd == AT_FDCWD) return 0;
    if (absolute(tid, dirfd, path, abs, sizeof abs)) return 0;
    return refuse_path(tid, nr, abs);
}

static void supervise(int nfd) {
    struct seccomp_notif_sizes sz;
    if (syscall(SYS_seccomp, SECCOMP_GET_NOTIF_SIZES, 0, &sz)) _exit(3);
    struct seccomp_notif *req = calloc(1, sz.seccomp_notif);
    struct seccomp_notif_resp *resp = calloc(1, sz.seccomp_notif_resp);
    for (;;) {
        struct pollfd p = {nfd, POLLIN, 0};
        if (poll(&p, 1, -1) < 0) { if (errno == EINTR) continue; break; }
        if (p.revents & (POLLHUP | POLLERR)) break; // every process of the world is gone
        memset(req, 0, sz.seccomp_notif);
        if (ioctl(nfd, SECCOMP_IOCTL_NOTIF_RECV, req) < 0) { if (errno == EINTR || errno == ENOENT) continue; break; }
        memset(resp, 0, sz.seccomp_notif_resp);
        resp->id = req->id;
        int err = decide(req);
        if (err) resp->error = -err; else resp->flags = SECCOMP_USER_NOTIF_FLAG_CONTINUE;
        ioctl(nfd, SECCOMP_IOCTL_NOTIF_SEND, resp); // ENOENT where the caller is gone
    }
    if (logf) { fprintf(logf, "the world is empty; supervisor ends\n"); fclose(logf); }
}

static int install(void) {
    struct sock_filter f[4 + 2 * NCALLS + 1];
    int n = 0;
    f[n++] = (struct sock_filter)BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, arch));
    f[n++] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, AUDIT_ARCH_X86_64, 1, 0);
    f[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW);
    f[n++] = (struct sock_filter)BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, nr));
    for (int i = 0; i < NCALLS; i++) {
        f[n++] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, (unsigned)calls[i].nr, 0, 1);
        f[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_USER_NOTIF);
    }
    f[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW);
    struct sock_fprog prog = {(unsigned short)n, f};
    return (int)syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER, SECCOMP_FILTER_FLAG_NEW_LISTENER, &prog);
}

static void pass_fd(int sock, int fd, int send) {
    char byte = 'x', ctl[CMSG_SPACE(sizeof(int))];
    struct iovec io = {&byte, 1};
    struct msghdr msg = {0};
    msg.msg_iov = &io; msg.msg_iovlen = 1; msg.msg_control = ctl; msg.msg_controllen = sizeof ctl;
    if (send) {
        struct cmsghdr *c = CMSG_FIRSTHDR(&msg);
        c->cmsg_level = SOL_SOCKET; c->cmsg_type = SCM_RIGHTS; c->cmsg_len = CMSG_LEN(sizeof(int));
        memcpy(CMSG_DATA(c), &fd, sizeof(int));
        if (sendmsg(sock, &msg, 0) < 0) { perror("twoworld: sendmsg"); _exit(125); }
    }
}

static int take_fd(int sock) {
    char byte, ctl[CMSG_SPACE(sizeof(int))];
    struct iovec io = {&byte, 1};
    struct msghdr msg = {0};
    msg.msg_iov = &io; msg.msg_iovlen = 1; msg.msg_control = ctl; msg.msg_controllen = sizeof ctl;
    if (recvmsg(sock, &msg, 0) <= 0) return -1;
    struct cmsghdr *c = CMSG_FIRSTHDR(&msg);
    int fd = -1;
    if (c && c->cmsg_type == SCM_RIGHTS) memcpy(&fd, CMSG_DATA(c), sizeof(int));
    return fd;
}

int main(int argc, char **argv) {
    const char *logpath = NULL;
    int i = 1;
    for (; i < argc && strcmp(argv[i], "--"); i++) {
        if (!strcmp(argv[i], "-H") && i + 1 < argc && nhidden < 16) hidden[nhidden++] = argv[++i];
        else if (!strcmp(argv[i], "-P")) hide_pids = 1;
        else if (!strcmp(argv[i], "-L") && i + 1 < argc) logpath = argv[++i];
        else { fprintf(stderr, "usage: twoworld [-H PREFIX]... [-P] [-L FILE] -- COMMAND...\n"); return 125; }
    }
    if (i + 1 >= argc) { fprintf(stderr, "twoworld: no command\n"); return 125; }
    int sp[2];
    if (socketpair(AF_UNIX, SOCK_STREAM, 0, sp)) { perror("twoworld: socketpair"); return 125; }
    pid_t sup = fork();
    if (sup < 0) { perror("twoworld: fork"); return 125; }
    if (sup == 0) {
        close(sp[1]);
        setsid();
        signal(SIGHUP, SIG_IGN); signal(SIGINT, SIG_IGN); signal(SIGPIPE, SIG_IGN); signal(SIGTERM, SIG_IGN);
        int null = open("/dev/null", O_RDWR);
        dup2(null, 0); dup2(null, 1); dup2(null, 2);
        for (int fd = 3; fd < 256; fd++) if (fd != sp[0]) close(fd);
        seen = calloc(MAXPID, 1);
        if (logpath) logf = fopen(logpath, "a");
        int nfd = take_fd(sp[0]);
        close(sp[0]);
        if (nfd < 0 || !seen) _exit(2);
        supervise(nfd);
        _exit(0);
    }
    close(sp[0]);
    prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0);
    int nfd = install();
    if (nfd < 0) { perror("twoworld: seccomp"); return 125; }
    pass_fd(sp[1], nfd, 1);
    close(nfd);
    close(sp[1]);
    execvp(argv[i + 1], argv + i + 1);
    perror("twoworld: exec");
    return 127;
}
