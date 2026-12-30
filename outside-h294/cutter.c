// cutter: runs a command under seccomp + ptrace, counts the file-changing system calls it makes on paths under a root
// once an arm file stands, and stops the whole process tree with SIGKILL behind the N-th of them (outside seat h294).
//
//   cutter --root DIR --arm FILE --log FILE [--cut N | --hold N --held FILE --release FILE --hold-ms MS [--resume]]
//          [--skip SUBSTR]... -- command args...
//
// Every thread and child of the command is traced. A call counts when a path it names, or the file of the descriptor it
// names, lies under DIR and holds no SUBSTR. Classes: w (write, pwrite64, writev, pwritev, pwritev2), t (ftruncate,
// truncate, fallocate), r (rename*), u (unlink*, rmdir), c (open* with O_CREAT or O_TRUNC, mkdir*, link*, symlink*)
// change what a later process finds and are cut points; s (fsync, fdatasync, sync_file_range) is logged and is no cut
// point, since a killed process leaves the page cache whole.
// --cut N: behind the exit of cut point N the process group is killed. Exit status 3. With --hold K beside it, the
// thread of point K is held and the kill comes behind point N of the other threads. --cut-match SUBSTR --nth K cuts
// behind the K-th cut point whose path holds SUBSTR, and --hold-match SUBSTR --nth K holds there.
// --hold N: the thread that made cut point N is kept stopped at the call's exit, FILE of --held is created, and the
// other threads run on; once FILE of --release stands or MS have passed, the group is killed (exit 3), or with
// --resume the thread runs on and the command ends by itself.
// Without either, the calls are logged alone. Exit status 0 where the command exited 0, 4 otherwise.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <signal.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/ptrace.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include <sys/types.h>
#include <sys/uio.h>
#include <sys/user.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static const char *root, *arm_file, *log_file, *held_file, *release_file;
static const char *skips[16];
static int nskips, resume_after_hold, hold_ms_given;
static long cut_at, hold_at, hold_ms = 3000;
static const char *cut_match;
static long cut_nth = 1, matched;
static FILE *logf;
static long seq, cutseq;
static int armed;
static pid_t child;

struct call { int nr; const char *name; char class; int kind; };
// kind: 0 fd in arg0; 1 path in arg0; 2 dirfd arg0 + path arg1; 3 rename(old,new); 4 renameat(od,old,nd,new);
// 5 link(old,new) path arg1; 6 linkat path at (arg2,arg3); 7 symlink(target,link) path arg1; 8 symlinkat(target,dirfd,link)
static const struct call calls[] = {
    {SYS_write, "write", 'w', 0}, {SYS_pwrite64, "pwrite64", 'w', 0}, {SYS_writev, "writev", 'w', 0},
    {SYS_pwritev, "pwritev", 'w', 0}, {SYS_pwritev2, "pwritev2", 'w', 0},
    {SYS_fsync, "fsync", 's', 0}, {SYS_fdatasync, "fdatasync", 's', 0}, {SYS_sync_file_range, "sync_file_range", 's', 0},
    {SYS_ftruncate, "ftruncate", 't', 0}, {SYS_fallocate, "fallocate", 't', 0}, {SYS_truncate, "truncate", 't', 1},
    {SYS_rename, "rename", 'r', 3}, {SYS_renameat, "renameat", 'r', 4}, {SYS_renameat2, "renameat2", 'r', 4},
    {SYS_unlink, "unlink", 'u', 1}, {SYS_unlinkat, "unlinkat", 'u', 2}, {SYS_rmdir, "rmdir", 'u', 1},
    {SYS_open, "open", 'c', 1}, {SYS_openat, "openat", 'c', 2}, {SYS_creat, "creat", 'c', 1},
    {SYS_mkdir, "mkdir", 'c', 1}, {SYS_mkdirat, "mkdirat", 'c', 2},
    {SYS_link, "link", 'c', 5}, {SYS_linkat, "linkat", 'c', 6}, {SYS_symlink, "symlink", 'c', 7},
    {SYS_symlinkat, "symlinkat", 'c', 8},
};
#define NCALLS (sizeof calls / sizeof calls[0])

static void die(const char *what) { perror(what); exit(2); }

static void install_filter(void) {
    // arch check, then one compare a call; open and openat are traced only with O_CREAT or O_TRUNC in their flags.
    struct sock_filter prog[8 + 2 * NCALLS + 16];
    int n = 0;
    prog[n++] = (struct sock_filter)BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, arch));
    prog[n++] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, AUDIT_ARCH_X86_64, 1, 0);
    prog[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW);
    prog[n++] = (struct sock_filter)BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, nr));
    // open: flags in args[1]; openat: flags in args[2]
    prog[n++] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_open, 0, 4);
    prog[n++] = (struct sock_filter)BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, args[1]));
    prog[n++] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JSET | BPF_K, O_CREAT | O_TRUNC, 0, 1);
    prog[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_TRACE);
    prog[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW);
    prog[n++] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_openat, 0, 4);
    prog[n++] = (struct sock_filter)BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, args[2]));
    prog[n++] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JSET | BPF_K, O_CREAT | O_TRUNC, 0, 1);
    prog[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_TRACE);
    prog[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW);
    for (size_t i = 0; i < NCALLS; i++) {
        if (calls[i].nr == SYS_open || calls[i].nr == SYS_openat) continue;
        prog[n++] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, calls[i].nr, 0, 1);
        prog[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_TRACE);
    }
    prog[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW);
    struct sock_fprog fprog = {.len = (unsigned short)n, .filter = prog};
    if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0)) die("no_new_privs");
    if (prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &fprog)) die("seccomp");
}

static int read_string(pid_t tid, unsigned long addr, char *out, size_t cap) {
    struct iovec local = {out, cap - 1}, remote = {(void *)addr, cap - 1};
    ssize_t got = process_vm_readv(tid, &local, 1, &remote, 1, 0);
    if (got <= 0) {
        // The string may end near a page's end: read up to that end.
        size_t to_end = 4096 - (addr & 4095);
        if (to_end > cap - 1) to_end = cap - 1;
        local.iov_len = remote.iov_len = to_end;
        got = process_vm_readv(tid, &local, 1, &remote, 1, 0);
        if (got <= 0) return -1;
    }
    out[got] = 0;
    return 0;
}

static void fd_path(pid_t tid, long fd, char *out, size_t cap) {
    char link[64];
    if ((int)fd == AT_FDCWD) snprintf(link, sizeof link, "/proc/%d/cwd", tid);
    else snprintf(link, sizeof link, "/proc/%d/fd/%d", tid, (int)fd);
    ssize_t got = readlink(link, out, cap - 1);
    out[got < 0 ? 0 : got] = 0;
}

static void at_path(pid_t tid, long dirfd, unsigned long addr, char *out, size_t cap) {
    char name[PATH_MAX];
    out[0] = 0;
    if (read_string(tid, addr, name, sizeof name)) return;
    if (name[0] == '/') { snprintf(out, cap, "%s", name); return; }
    char dir[PATH_MAX];
    fd_path(tid, dirfd, dir, sizeof dir);
    snprintf(out, cap, "%s/%s", dir, name);
}

static int counted(const char *path) {
    size_t n = strlen(root);
    if (strncmp(path, root, n) != 0 || (path[n] != '/' && path[n] != 0)) return 0;
    for (int i = 0; i < nskips; i++) if (strstr(path, skips[i])) return 0;
    return 1;
}

static void kill_all(void) {
    kill(-child, SIGKILL);
    kill(child, SIGKILL);
    int status;
    while (waitpid(-1, &status, __WALL) > 0 || errno == EINTR) {}
}

static void on_alarm(int sig) { (void)sig; }

static long now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec * 1000L + ts.tv_nsec / 1000000L;
}

// Reads the call that `tid` stands at the entry of. Answers 1 where it is the cut point or the hold point.
static int handle_call(pid_t tid) {
    struct user_regs_struct regs;
    if (ptrace(PTRACE_GETREGS, tid, 0, &regs)) return 0;
    long nr = (long)regs.orig_rax;
    unsigned long a0 = regs.rdi, a1 = regs.rsi, a2 = regs.rdx, a3 = regs.r10;
    const struct call *call = NULL;
    for (size_t i = 0; i < NCALLS; i++) if (calls[i].nr == nr) call = &calls[i];
    if (!call) return 0;
    char path[2 * PATH_MAX], other[2 * PATH_MAX];
    path[0] = other[0] = 0;
    switch (call->kind) {
    case 0: fd_path(tid, (long)a0, path, sizeof path); break;
    case 1: at_path(tid, AT_FDCWD, a0, path, sizeof path); break;
    case 2: at_path(tid, (long)(int)a0, a1, path, sizeof path); break;
    case 3: at_path(tid, AT_FDCWD, a0, other, sizeof other); at_path(tid, AT_FDCWD, a1, path, sizeof path); break;
    case 4: at_path(tid, (long)(int)a0, a1, other, sizeof other); at_path(tid, (long)(int)a2, a3, path, sizeof path); break;
    case 5: at_path(tid, AT_FDCWD, a1, path, sizeof path); break;
    case 6: at_path(tid, (long)(int)a2, a3, path, sizeof path); break;
    case 7: at_path(tid, AT_FDCWD, a1, path, sizeof path); break;
    case 8: at_path(tid, (long)(int)a1, a2, path, sizeof path); break;
    }
    if (!counted(path) && !(other[0] && counted(other))) return 0;
    if (nr == SYS_open || nr == SYS_openat) {
        // An open that creates nothing and cuts nothing changes no file.
        unsigned long flags = nr == SYS_open ? a1 : a2;
        struct stat st;
        if (!(flags & O_TRUNC) && stat(path, &st) == 0) return 0;
    }
    if (!armed) {
        if (access(arm_file, F_OK) != 0) return 0;
        armed = 1;
    }
    seq++;
    int is_point = call->class != 's';
    if (is_point) cutseq++;
    size_t skip = strlen(root);
    fprintf(logf, "%ld %ld %c %s %d %s", seq, is_point ? cutseq : 0, call->class, call->name, tid, path + (counted(path) ? skip : 0));
    if (other[0]) fprintf(logf, " <- %s", other + (counted(other) ? skip : 0));
    if (nr == SYS_pwrite64) fprintf(logf, " off=%lu len=%lu", a3, a2);
    else if (nr == SYS_write) fprintf(logf, " len=%lu", a2);
    else if (nr == SYS_ftruncate) fprintf(logf, " to=%lu", a1);
    fputc('\n', logf);
    fflush(logf);
    if (is_point && cut_match && (strstr(path, cut_match) || strstr(other, cut_match)) && ++matched == cut_nth) {
        if (hold_ms_given) hold_at = cutseq; else cut_at = cutseq;
    }
    if (is_point && hold_at && cutseq == hold_at) return 2;
    return is_point && cut_at && cutseq == cut_at;
}

int main(int argc, char **argv) {
    int at = 1;
    for (; at < argc && strcmp(argv[at], "--") != 0; at++) {
        const char *name = argv[at];
        if (!strcmp(name, "--resume")) { resume_after_hold = 1; continue; }
        if (at + 1 >= argc) { fprintf(stderr, "%s takes a value\n", name); return 2; }
        const char *value = argv[++at];
        if (!strcmp(name, "--root")) root = value;
        else if (!strcmp(name, "--arm")) arm_file = value;
        else if (!strcmp(name, "--log")) log_file = value;
        else if (!strcmp(name, "--cut")) cut_at = atol(value);
        else if (!strcmp(name, "--hold")) hold_at = atol(value);
        else if (!strcmp(name, "--held")) held_file = value;
        else if (!strcmp(name, "--release")) release_file = value;
        else if (!strcmp(name, "--hold-ms")) hold_ms = atol(value);
        else if (!strcmp(name, "--cut-match")) cut_match = value;
        else if (!strcmp(name, "--hold-match")) { cut_match = value; hold_ms_given = 1; }
        else if (!strcmp(name, "--nth")) cut_nth = atol(value);
        else if (!strcmp(name, "--skip") && nskips < 16) skips[nskips++] = value;
        else { fprintf(stderr, "unknown argument %s\n", name); return 2; }
    }
    if (!root || !arm_file || !log_file || at + 1 >= argc || ((hold_at || hold_ms_given) && (!held_file || !release_file))) {
        fprintf(stderr, "cutter --root DIR --arm FILE --log FILE [--cut N | --hold N --held FILE --release FILE] -- command\n");
        return 2;
    }
    logf = fopen(log_file, "w");
    if (!logf) die("log");
    child = fork();
    if (child < 0) die("fork");
    if (child == 0) {
        setpgid(0, 0);
        if (ptrace(PTRACE_TRACEME, 0, 0, 0)) die("traceme");
        raise(SIGSTOP);
        install_filter();
        execvp(argv[at + 1], argv + at + 1);
        die("exec");
    }
    int status;
    if (waitpid(child, &status, 0) != child || !WIFSTOPPED(status)) die("first stop");
    long options = PTRACE_O_TRACESECCOMP | PTRACE_O_TRACECLONE | PTRACE_O_TRACEFORK | PTRACE_O_TRACEVFORK
        | PTRACE_O_TRACESYSGOOD | PTRACE_O_EXITKILL | PTRACE_O_TRACEEXEC;
    if (ptrace(PTRACE_SETOPTIONS, child, 0, options)) die("setoptions");
    ptrace(PTRACE_CONT, child, 0, 0);
    struct sigaction action = {.sa_handler = on_alarm};
    sigaction(SIGALRM, &action, NULL);
    struct itimerval tick = {{0, 20000}, {0, 20000}};
    setitimer(ITIMER_REAL, &tick, NULL);

    pid_t followed = 0, held = 0;
    int followed_holds = 0;
    long held_since = 0;
    int exit_status = -1;
    for (;;) {
        pid_t tid = waitpid(-1, &status, __WALL);
        int waited = errno;
        if (held) {
            int released = access(release_file, F_OK) == 0;
            if (released || now_ms() - held_since > hold_ms) {
                fprintf(logf, "RELEASE released=%d after_ms=%ld\n", released, now_ms() - held_since);
                fflush(logf);
                if (resume_after_hold && released) {
                    ptrace(PTRACE_CONT, held, 0, 0);
                    held = 0;
                    hold_at = 0;
                } else {
                    kill_all();
                    return 3;
                }
            }
        }
        if (tid < 0) {
            if (waited == EINTR) continue;
            if (waited == ECHILD) break;
            die("waitpid");
        }
        if (WIFEXITED(status) || WIFSIGNALED(status)) {
            if (tid == child) exit_status = WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
            continue;
        }
        if (!WIFSTOPPED(status)) continue;
        int sig = WSTOPSIG(status), event = status >> 16;
        if (event == PTRACE_EVENT_SECCOMP) {
            int point = handle_call(tid);
            if (point) {
                followed_holds = point == 2;
                followed = tid;
                ptrace(PTRACE_SYSCALL, tid, 0, 0);
            } else {
                ptrace(PTRACE_CONT, tid, 0, 0);
            }
            continue;
        }
        if (sig == (SIGTRAP | 0x80)) {
            if (tid == followed) {
                followed = 0;
                struct user_regs_struct regs;
                long result = ptrace(PTRACE_GETREGS, tid, 0, &regs) ? -1 : (long)regs.rax;
                if (!followed_holds) {
                    fprintf(logf, "CUT behind point %ld result=%ld\n", cutseq, result);
                    fflush(logf);
                    kill_all();
                    return 3;
                }
                held = tid;
                held_since = now_ms();
                fprintf(logf, "HELD behind point %ld tid=%d result=%ld\n", cutseq, tid, result);
                fflush(logf);
                int fd = open(held_file, O_CREAT | O_WRONLY, 0644);
                if (fd >= 0) close(fd);
            } else {
                ptrace(PTRACE_CONT, tid, 0, 0);
            }
            continue;
        }
        if (event) {
            ptrace(PTRACE_CONT, tid, 0, 0);
            continue;
        }
        ptrace(PTRACE_CONT, tid, 0, sig == SIGSTOP || sig == SIGTRAP ? 0 : sig);
    }
    fprintf(logf, "END exit=%d points=%ld calls=%ld\n", exit_status, cutseq, seq);
    fflush(logf);
    return exit_status == 0 ? 0 : 4;
}
