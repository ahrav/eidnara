// Outside seat h705 (attack, faults): a library that stands between `eidnara-host` and its C library and makes one
// sync call lie once. It is linked ahead of libc (see README.md here); no source and no object of the product changes.
//
// It reads its orders from "$HOME/h705" (the daemon's launcher hands its child HOME), and does nothing but call the
// real function where "$HOME/h705/on" does not stand:
//   root    the data root; only files under it are copied and faulted
//   plan    one line "<id> <role> <mode> <ordinal> <suffix> [<offset>]": role is "daemon" or "any", mode is "eio", "lie" or
//           "none", and the fault fires at the <ordinal>-th sync call, counted from the first call that saw this id,
//           of a file under the root whose path ends with <suffix> ("*" is every path)
//   log     one line for each sync call: time, count, role, pid, call, result, size, path, note
//   shadow/ a copy of each file under the root as it stood behind its last sync that was really made, by its inode
//   lied    the path of the file whose sync answered well and did nothing
//
// eio: the call answers EIO and makes no sync; the file is given the bytes of its shadow, and zeros from the shadow's
//      end to its own end, as a file reads whose unwritten pages the kernel dropped and marked clean. A directory
//      keeps its names.
// lie: the call answers 0 and makes no sync and no copy; every later sync call of a process under these orders
//      waits and never returns. The driver ends the daemon and puts the file back to its shadow.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>

struct state { uint64_t plan_id, count, fired, lied, total, rtotal; };

// The library's own reads go by the system call: `read` below is the library's.
static ssize_t raw_read(int fd, void *buf, size_t n) { return syscall(SYS_read, fd, buf, n); }

static pthread_mutex_t mu = PTHREAD_MUTEX_INITIALIZER;
static int ready;           // 0 not looked yet, 1 on, -1 off
static char ctl[512], root[512], role[64];
static size_t root_len;
static int lock_fd = -1, log_fd = -1;
static struct state *st;

static int (*real_fsync)(int);
static int (*real_fdatasync)(int);
static int (*real_sync_file_range)(int, off64_t, off64_t, unsigned int);
static int (*real_syncfs)(int);
static void (*real_sync)(void);

static void resolve(void) {
    if (!real_fsync) real_fsync = dlsym(RTLD_NEXT, "fsync");
    if (!real_fdatasync) real_fdatasync = dlsym(RTLD_NEXT, "fdatasync");
    if (!real_sync_file_range) real_sync_file_range = dlsym(RTLD_NEXT, "sync_file_range");
    if (!real_syncfs) real_syncfs = dlsym(RTLD_NEXT, "syncfs");
    if (!real_sync) real_sync = dlsym(RTLD_NEXT, "sync");
}

static void setup(void) {
    resolve();
    const char *home = getenv("HOME");
    char p[600];
    ready = -1;
    if (!home) return;
    snprintf(ctl, sizeof ctl, "%s/h705", home);
    snprintf(p, sizeof p, "%s/on", ctl);
    if (access(p, F_OK) != 0) return;
    snprintf(p, sizeof p, "%s/root", ctl);
    int fd = open(p, O_RDONLY | O_CLOEXEC);
    if (fd < 0) return;
    ssize_t n = raw_read(fd, root, sizeof root - 1);
    close(fd);
    if (n <= 0) return;
    while (n > 0 && (root[n - 1] == '\n' || root[n - 1] == '/')) n--;
    root[n] = 0;
    root_len = (size_t)n;
    // The daemon is the process whose standard error is its log; every other process is named by its arguments.
    char link[512];
    ssize_t l = readlink("/proc/self/fd/2", link, sizeof link - 1);
    if (l > 0) link[l] = 0; else link[0] = 0;
    if (l > 12 && strcmp(link + l - 12, "/eidnara.log") == 0) {
        strcpy(role, "daemon");
    } else {
        strcpy(role, "cli");
        int cfd = open("/proc/self/cmdline", O_RDONLY | O_CLOEXEC);
        if (cfd >= 0) {
            char buf[256];
            ssize_t c = raw_read(cfd, buf, sizeof buf - 1);
            close(cfd);
            if (c > 0) {
                buf[c] = 0;
                size_t first = strlen(buf) + 1;
                if (first < (size_t)c) {
                    snprintf(role, sizeof role, "cli:%.40s", buf + first);
                    size_t second = first + strlen(buf + first) + 1;
                    if (second < (size_t)c && strlen(role) < 40) {
                        strcat(role, ":");
                        strncat(role, buf + second, 16);
                    }
                }
            }
        }
    }
    snprintf(p, sizeof p, "%s/lock", ctl);
    lock_fd = open(p, O_RDWR | O_CREAT | O_CLOEXEC, 0600);
    snprintf(p, sizeof p, "%s/log", ctl);
    log_fd = open(p, O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0600);
    snprintf(p, sizeof p, "%s/state", ctl);
    int sfd = open(p, O_RDWR | O_CREAT | O_CLOEXEC, 0600);
    snprintf(p, sizeof p, "%s/shadow", ctl);
    mkdir(p, 0700);
    if (lock_fd < 0 || log_fd < 0 || sfd < 0) return;
    if (ftruncate(sfd, sizeof(struct state)) != 0) return;
    st = mmap(NULL, sizeof(struct state), PROT_READ | PROT_WRITE, MAP_SHARED, sfd, 0);
    close(sfd);
    if (st == MAP_FAILED) return;
    ready = 1;
}

static uint64_t now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000 + (uint64_t)ts.tv_nsec / 1000000;
}

// The copy of a file is named by its device and inode: it stays with a file that is renamed behind its sync.
static void shadow_path(const struct stat *sb, char *out, size_t n) {
    snprintf(out, n, "%s/shadow/i-%llu-%llu", ctl, (unsigned long long)sb->st_dev, (unsigned long long)sb->st_ino);
}

// Copies `from` to `to` whole through a temporary name; returns the bytes copied or -1.
static long copy_file(const char *from, const char *to) {
    char tmp[700];
    snprintf(tmp, sizeof tmp, "%s.%d.%lu", to, (int)getpid(), (unsigned long)pthread_self());
    int in = open(from, O_RDONLY | O_CLOEXEC);
    if (in < 0) return -1;
    int out = open(tmp, O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, 0600);
    if (out < 0) { close(in); return -1; }
    char buf[1 << 16];
    long total = 0;
    for (;;) {
        ssize_t r = raw_read(in, buf, sizeof buf);
        if (r <= 0) break;
        if (write(out, buf, (size_t)r) != r) { total = -1; break; }
        total += r;
    }
    close(in);
    close(out);
    if (total < 0 || rename(tmp, to) != 0) { unlink(tmp); return -1; }
    return total;
}

// Gives `path` the bytes of its shadow, and zeros from the shadow's end to its own end. Returns the shadow's size,
// or -1 where no shadow stands (the file then reads as zeros over its whole length).
static long take_back(const char *path) {
    char sp[700], buf[1 << 16];
    int out = open(path, O_WRONLY | O_CLOEXEC);
    if (out < 0) return -2;
    struct stat now;
    if (fstat(out, &now) != 0) { close(out); return -2; }
    shadow_path(&now, sp, sizeof sp);
    long kept = 0;
    int in = open(sp, O_RDONLY | O_CLOEXEC);
    if (in >= 0) {
        for (;;) {
            ssize_t r = raw_read(in, buf, sizeof buf);
            if (r <= 0) break;
            if (kept + r > now.st_size) r = now.st_size - kept;
            if (r <= 0) break;
            if (pwrite(out, buf, (size_t)r, kept) != r) break;
            kept += r;
        }
        close(in);
    }
    memset(buf, 0, sizeof buf);
    for (long at = kept; at < now.st_size;) {
        long n = now.st_size - at;
        if (n > (long)sizeof buf) n = (long)sizeof buf;
        if (pwrite(out, buf, (size_t)n, at) != n) break;
        at += n;
    }
    close(out);
    return in >= 0 ? kept : -1;
}

struct plan { uint64_t id; char role[16], mode[8], suffix[256]; uint64_t ordinal; long long offset; };

static void read_plan(struct plan *pl) {
    char p[600], line[400];
    memset(pl, 0, sizeof *pl);
    strcpy(pl->mode, "none");
    snprintf(p, sizeof p, "%s/plan", ctl);
    int fd = open(p, O_RDONLY | O_CLOEXEC);
    if (fd < 0) return;
    ssize_t n = raw_read(fd, line, sizeof line - 1);
    close(fd);
    if (n <= 0) return;
    line[n] = 0;
    unsigned long long id = 0, ordinal = 0;
    long long offset = -1;
    char r[16] = "", m[8] = "", s[256] = "";
    pl->offset = -1;
    // A sixth field is the offset of the reads an order for a read counts; without it every read of the file counts.
    if (sscanf(line, "%llu %15s %7s %llu %255s %lld", &id, r, m, &ordinal, s, &offset) >= 5) {
        pl->id = id; pl->ordinal = ordinal; pl->offset = offset;
        strcpy(pl->role, r); strcpy(pl->mode, m); strcpy(pl->suffix, s);
    }
}

static int ends_with(const char *s, const char *suffix) {
    size_t a = strlen(s), b = strlen(suffix);
    return a >= b && strcmp(s + a - b, suffix) == 0;
}

static void logline(uint64_t idx, const char *call, const char *result, long size, const char *path, const char *note) {
    char line[1100];
    int n = snprintf(line, sizeof line, "%llu %llu %s %d %s %s %ld %s %s\n", (unsigned long long)now_ms(),
                     (unsigned long long)idx, role, (int)getpid(), call, result, size, path[0] ? path : "-", note);
    if (n > 0 && log_fd >= 0) { ssize_t w = write(log_fd, line, (size_t)n); (void)w; }
}

static void look(void) {
    if (ready == 0) {
        pthread_mutex_lock(&mu);
        if (ready == 0) setup();
        pthread_mutex_unlock(&mu);
    }
}

static void path_of(int fd, char *path, size_t n) {
    char link[64];
    snprintf(link, sizeof link, "/proc/self/fd/%d", fd);
    ssize_t l = readlink(link, path, n - 1);
    path[l < 0 ? 0 : l] = 0;
}

static int on_sync(const char *call, int fd, int (*real)(int)) {
    look();
    if (ready < 0) return real(fd);
    char path[600], note[200] = "-", fire[8] = "";
    path_of(fd, path, sizeof path);
    struct stat sb;
    int known = fstat(fd, &sb) == 0;
    int is_reg = known && S_ISREG(sb.st_mode);
    long size = known ? (long)sb.st_size : -1;
    int under = root_len && strncmp(path, root, root_len) == 0 && path[root_len] == '/';
    struct plan pl;
    pthread_mutex_lock(&mu);
    flock(lock_fd, LOCK_EX);
    read_plan(&pl);
    if (pl.id != st->plan_id) { st->plan_id = pl.id; st->count = 0; st->fired = 0; }
    int held = st->lied != 0;
    uint64_t idx = ++st->total;
    if (!held && under && strcmp(pl.mode, "none") != 0 && pl.mode[0] != 'r' && !st->fired
        && (strcmp(pl.role, "any") == 0 || strncmp(role, pl.role, strlen(pl.role)) == 0)
        && (strcmp(pl.suffix, "*") == 0 || ends_with(path, pl.suffix))) {
        st->count++;
        if (st->count == pl.ordinal) {
            strcpy(fire, pl.mode);
            st->fired = 1;
            if (strcmp(fire, "lie") == 0) st->lied = 1;
        }
    }
    flock(lock_fd, LOCK_UN);
    pthread_mutex_unlock(&mu);
    if (held) {
        logline(idx, call, "held", size, path, "-");
        for (;;) pause();
    }
    if (strcmp(fire, "eio") == 0) {
        long kept = is_reg ? take_back(path) : -3;
        snprintf(note, sizeof note, "plan=%llu;shadow=%ld", (unsigned long long)pl.id, kept);
        logline(idx, call, "EIO", size, path, note);
        errno = EIO;
        return -1;
    }
    if (strcmp(fire, "lie") == 0) {
        char p[600];
        snprintf(p, sizeof p, "%s/lied", ctl);
        int lfd = open(p, O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, 0600);
        if (lfd >= 0) { ssize_t w = write(lfd, path, strlen(path)); (void)w; close(lfd); }
        snprintf(note, sizeof note, "plan=%llu;%s", (unsigned long long)pl.id, is_reg ? "file" : "dir");
        logline(idx, call, "LIE", size, path, note);
        return 0;
    }
    int r = real(fd);
    int e = errno;
    if (r == 0 && under && is_reg) {
        char sp[700];
        shadow_path(&sb, sp, sizeof sp);
        long copied = copy_file(path, sp);
        snprintf(note, sizeof note, "copied=%ld", copied);
    } else if (known && S_ISDIR(sb.st_mode)) {
        strcpy(note, "dir");
    }
    logline(idx, call, r == 0 ? "ok" : "err", size, path, note);
    errno = e;
    return r;
}

int fsync(int fd) { resolve(); return on_sync("fsync", fd, real_fsync); }
int fdatasync(int fd) { resolve(); return on_sync("fdatasync", fd, real_fdatasync); }

// The calls below are passed on and written down; none of them is made to lie.
int sync_file_range(int fd, off64_t offset, off64_t nbytes, unsigned int flags) {
    resolve();
    look();
    if (ready > 0) { char path[600]; path_of(fd, path, sizeof path); logline(0, "sync_file_range", "passed", -1, path, "-"); }
    return real_sync_file_range(fd, offset, nbytes, flags);
}
int syncfs(int fd) {
    resolve();
    look();
    if (ready > 0) { char path[600]; path_of(fd, path, sizeof path); logline(0, "syncfs", "passed", -1, path, "-"); }
    return real_syncfs(fd);
}
void sync(void) {
    resolve();
    look();
    if (ready > 0) logline(0, "sync", "passed", -1, "", "-");
    real_sync();
}

// ---- One read that lies once. Orders: mode "rzero" (the bytes read are zeros), "rold" (the bytes are those of the
// file's copy under "$HOME/h705/yesterday/", zeros past its end) or "reio" (the read answers EIO), at the
// <ordinal>-th read of a file under the root whose path ends with <suffix>. Where "$HOME/h705/rlog" stands, each read
// of a file under the root is written to the log. A file read through a mapping is not seen.
static ssize_t (*real_pread64)(int, void *, size_t, off64_t);
static ssize_t (*real_read)(int, void *, size_t);
static uint64_t r_checked_ms;
static int r_armed, r_log;

static ssize_t on_read(const char *call, int fd, void *buf, off64_t off, ssize_t r) {
    look();
    if (ready < 0 || r <= 0) return r;
    uint64_t t = now_ms();
    if (t - r_checked_ms >= 10) {
        struct plan pl;
        char p[600];
        read_plan(&pl);
        r_armed = pl.mode[0] == 'r';
        snprintf(p, sizeof p, "%s/rlog", ctl);
        r_log = access(p, F_OK) == 0;
        r_checked_ms = t;
    }
    if (!r_armed && !r_log) return r;
    char path[600], note[200], fire[8] = "";
    path_of(fd, path, sizeof path);
    if (!(root_len && strncmp(path, root, root_len) == 0 && path[root_len] == '/')) return r;
    struct plan pl;
    pthread_mutex_lock(&mu);
    flock(lock_fd, LOCK_EX);
    read_plan(&pl);
    if (pl.id != st->plan_id) { st->plan_id = pl.id; st->count = 0; st->fired = 0; }
    uint64_t idx = ++st->rtotal;
    if (pl.mode[0] == 'r' && !st->fired && (pl.offset < 0 || pl.offset == (long long)off)
        && (strcmp(pl.role, "any") == 0 || strncmp(role, pl.role, strlen(pl.role)) == 0)
        && (strcmp(pl.suffix, "*") == 0 || ends_with(path, pl.suffix))) {
        st->count++;
        if (st->count == pl.ordinal) { strcpy(fire, pl.mode); st->fired = 1; }
    }
    flock(lock_fd, LOCK_UN);
    pthread_mutex_unlock(&mu);
    snprintf(note, sizeof note, "off=%lld;plan=%llu", (long long)off, (unsigned long long)pl.id);
    if (strcmp(fire, "rzero") == 0) {
        memset(buf, 0, (size_t)r);
        logline(idx, call, "RZERO", (long)r, path, note);
    } else if (strcmp(fire, "rold") == 0) {
        char yp[700];
        int at = snprintf(yp, sizeof yp, "%s/yesterday/", ctl);
        for (const char *c = path; *c && (size_t)at + 2 < sizeof yp; c++) yp[at++] = *c == '/' ? '%' : *c;
        yp[at] = 0;
        ssize_t got = 0;
        int yfd = open(yp, O_RDONLY | O_CLOEXEC);
        if (yfd >= 0) { got = real_pread64(yfd, buf, (size_t)r, off); close(yfd); }
        if (got < 0) got = 0;
        if (got < r) memset((char *)buf + got, 0, (size_t)(r - got));
        snprintf(note, sizeof note, "off=%lld;plan=%llu;old=%ld", (long long)off, (unsigned long long)pl.id, (long)got);
        logline(idx, call, "ROLD", (long)r, path, note);
    } else if (strcmp(fire, "reio") == 0) {
        logline(idx, call, "REIO", (long)r, path, note);
        errno = EIO;
        return -1;
    } else if (r_log) {
        logline(idx, call, "r", (long)r, path, note);
    }
    return r;
}

ssize_t pread64(int fd, void *buf, size_t n, off64_t off) {
    if (!real_pread64) real_pread64 = dlsym(RTLD_NEXT, "pread64");
    ssize_t r = real_pread64(fd, buf, n, off);
    int e = errno;
    r = on_read("pread", fd, buf, off, r);
    if (r >= 0) errno = e;
    return r;
}
ssize_t pread(int fd, void *buf, size_t n, off_t off) { return pread64(fd, buf, n, off); }
ssize_t read(int fd, void *buf, size_t n) {
    if (!real_read) real_read = dlsym(RTLD_NEXT, "read");
    if (!real_pread64) real_pread64 = dlsym(RTLD_NEXT, "pread64");
    ssize_t r = real_read(fd, buf, n);
    if (r <= 0 || ready < 0) return r;
    int e = errno;
    off64_t end = lseek64(fd, 0, SEEK_CUR);
    r = on_read("read", fd, buf, end < 0 ? -1 : end - r, r);
    if (r >= 0) errno = e;
    return r;
}
