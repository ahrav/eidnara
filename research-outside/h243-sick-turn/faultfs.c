// Seat h243: a preloaded shim that stands in for a data root on a file system that is full or read-only.
//
// This worker gives no right to mount (no user namespace, no sudo), so no small file system of the seat's
// own could be made. The shim is loaded into the harness and through it into the daemon (LD_PRELOAD) and
// acts on paths under H243_FAULT_ROOT alone, and only while the file H243_FAULT_FLAG holds `f` (full: a
// write, truncate or allocation that makes a file longer, and a new directory, answer ENOSPC, as on a file
// system with no free block; writes inside a file's length pass) or `r` (read-only: every open for writing
// and every change answers EROFS). A stand-in: calls that the daemon makes without the C library, and
// writes through a mapping, pass it.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/types.h>
#include <sys/uio.h>
#include <unistd.h>

static const char *root;
static const char *flag;
static size_t root_len;

// The daemon is started with an environment of the launcher's own, which carries neither of the two
// variables nor the data home, so a daemon that is linked against the shim takes both places from the path
// of its own file, which lies in the data root: <data home>/eidnara/lifecycle/generations/<id>/payload/bin.
static char root_buf[4096], flag_buf[4096];
__attribute__((constructor)) static void init(void) {
    root = getenv("H243_FAULT_ROOT");
    flag = getenv("H243_FAULT_FLAG");
    if (!root || !flag) {
        char exe[4096];
        ssize_t n = syscall(SYS_readlinkat, AT_FDCWD, "/proc/self/exe", exe, sizeof exe - 1);
        if (n > 0) {
            exe[n] = 0;
            char *at = strstr(exe, "/eidnara/lifecycle/generations/");
            if (at) {
                *at = 0;
                snprintf(root_buf, sizeof root_buf, "%s/eidnara", exe);
                snprintf(flag_buf, sizeof flag_buf, "%s/../fault-flag", exe);
                root = root_buf;
                flag = flag_buf;
            }
        }
    }
    root_len = root ? strlen(root) : 0;
}

// 0 none, 1 full, 2 read-only.
static int mode(void) {
    if (!flag || !root) return 0;
    int fd = (int)syscall(SYS_openat, AT_FDCWD, flag, O_RDONLY | O_CLOEXEC);
    if (fd < 0) return 0;
    char c = 0;
    syscall(SYS_read, fd, &c, 1);
    syscall(SYS_close, fd);
    return c == 'f' ? 1 : c == 'r' ? 2 : 0;
}

static int under_path(const char *path) { return path && root && strncmp(path, root, root_len) == 0; }

static int under_fd(int fd) {
    char link[64], target[4096];
    snprintf(link, sizeof link, "/proc/self/fd/%d", fd);
    ssize_t n = syscall(SYS_readlinkat, AT_FDCWD, link, target, sizeof target - 1);
    if (n <= 0) return 0;
    target[n] = 0;
    return under_path(target);
}

static int under_at(int dirfd, const char *path) {
    if (path && path[0] == '/') return under_path(path);
    if (dirfd == AT_FDCWD) return 0;
    return under_fd(dirfd);
}

static off_t size_of(int fd) {
    struct stat st;
    return fstat(fd, &st) == 0 ? st.st_size : 0;
}

// Whether a write of `count` bytes at `offset` (or at the descriptor's place where `offset` is -1) is refused.
static int refuse_write(int fd, size_t count, off_t offset) {
    int m = mode();
    if (m == 0 || !under_fd(fd)) return 0;
    if (m == 2) return EROFS;
    off_t at = offset;
    if (at < 0) {
        int fl = fcntl(fd, F_GETFL);
        at = (fl >= 0 && (fl & O_APPEND)) ? size_of(fd) : lseek(fd, 0, SEEK_CUR);
    }
    return at + (off_t)count > size_of(fd) ? ENOSPC : 0;
}

#define NEXT(name) ((__typeof__(&name))dlsym(RTLD_NEXT, #name))
#define REFUSE(err)                                                                                        \
    do {                                                                                                   \
        errno = (err);                                                                                     \
        return -1;                                                                                         \
    } while (0)

ssize_t write(int fd, const void *buf, size_t count) {
    int e = refuse_write(fd, count, -1);
    if (e) REFUSE(e);
    return NEXT(write)(fd, buf, count);
}
ssize_t pwrite(int fd, const void *buf, size_t count, off_t offset) {
    int e = refuse_write(fd, count, offset);
    if (e) REFUSE(e);
    return NEXT(pwrite)(fd, buf, count, offset);
}
ssize_t pwrite64(int fd, const void *buf, size_t count, off64_t offset) {
    int e = refuse_write(fd, count, offset);
    if (e) REFUSE(e);
    return NEXT(pwrite64)(fd, buf, count, offset);
}
static size_t total(const struct iovec *iov, int n) {
    size_t sum = 0;
    for (int i = 0; i < n; i++) sum += iov[i].iov_len;
    return sum;
}
ssize_t writev(int fd, const struct iovec *iov, int n) {
    int e = refuse_write(fd, total(iov, n), -1);
    if (e) REFUSE(e);
    return NEXT(writev)(fd, iov, n);
}
ssize_t pwritev(int fd, const struct iovec *iov, int n, off_t offset) {
    int e = refuse_write(fd, total(iov, n), offset);
    if (e) REFUSE(e);
    return NEXT(pwritev)(fd, iov, n, offset);
}
ssize_t pwritev64(int fd, const struct iovec *iov, int n, off64_t offset) {
    int e = refuse_write(fd, total(iov, n), offset);
    if (e) REFUSE(e);
    return NEXT(pwritev64)(fd, iov, n, offset);
}

static int refuse_grow(int fd, off_t length) {
    int m = mode();
    if (m == 0 || !under_fd(fd)) return 0;
    if (m == 2) return EROFS;
    return length > size_of(fd) ? ENOSPC : 0;
}
int ftruncate(int fd, off_t length) {
    int e = refuse_grow(fd, length);
    if (e) REFUSE(e);
    return NEXT(ftruncate)(fd, length);
}
int ftruncate64(int fd, off64_t length) {
    int e = refuse_grow(fd, length);
    if (e) REFUSE(e);
    return NEXT(ftruncate64)(fd, length);
}
int fallocate(int fd, int how, off_t offset, off_t len) {
    int e = refuse_grow(fd, offset + len);
    if (e) REFUSE(e);
    return NEXT(fallocate)(fd, how, offset, len);
}
int fallocate64(int fd, int how, off64_t offset, off64_t len) {
    int e = refuse_grow(fd, offset + len);
    if (e) REFUSE(e);
    return NEXT(fallocate64)(fd, how, offset, len);
}
int posix_fallocate(int fd, off_t offset, off_t len) {
    int e = refuse_grow(fd, offset + len);
    if (e) return e;
    return NEXT(posix_fallocate)(fd, offset, len);
}
int posix_fallocate64(int fd, off64_t offset, off64_t len) {
    int e = refuse_grow(fd, offset + len);
    if (e) return e;
    return NEXT(posix_fallocate64)(fd, offset, len);
}

// An open for writing on a read-only root is refused; on a full one it passes, and its writes are judged.
static int refuse_open(int dirfd, const char *path, int flags) {
    if (mode() != 2 || !under_at(dirfd, path)) return 0;
    return (flags & (O_WRONLY | O_RDWR | O_CREAT | O_TRUNC | O_APPEND)) ? EROFS : 0;
}
#define OPEN_BODY(call)                                                                                    \
    mode_t perm = 0;                                                                                       \
    if (flags & (O_CREAT | O_TMPFILE)) {                                                                   \
        va_list ap;                                                                                        \
        va_start(ap, flags);                                                                               \
        perm = va_arg(ap, mode_t);                                                                         \
        va_end(ap);                                                                                        \
    }                                                                                                      \
    return call;
int open(const char *path, int flags, ...) {
    int e = refuse_open(AT_FDCWD, path, flags);
    if (e) REFUSE(e);
    OPEN_BODY(NEXT(open)(path, flags, perm))
}
int open64(const char *path, int flags, ...) {
    int e = refuse_open(AT_FDCWD, path, flags);
    if (e) REFUSE(e);
    OPEN_BODY(NEXT(open64)(path, flags, perm))
}
int openat(int dirfd, const char *path, int flags, ...) {
    int e = refuse_open(dirfd, path, flags);
    if (e) REFUSE(e);
    OPEN_BODY(NEXT(openat)(dirfd, path, flags, perm))
}
int openat64(int dirfd, const char *path, int flags, ...) {
    int e = refuse_open(dirfd, path, flags);
    if (e) REFUSE(e);
    OPEN_BODY(NEXT(openat64)(dirfd, path, flags, perm))
}

// A change of names: refused on a read-only root; a new directory is refused on a full one as well.
static int refuse_change(int dirfd, const char *path, int full_too) {
    int m = mode();
    if (m == 0 || !under_at(dirfd, path)) return 0;
    if (m == 2) return EROFS;
    return full_too ? ENOSPC : 0;
}
int mkdir(const char *path, mode_t perm) {
    int e = refuse_change(AT_FDCWD, path, 1);
    if (e) REFUSE(e);
    return NEXT(mkdir)(path, perm);
}
int mkdirat(int dirfd, const char *path, mode_t perm) {
    int e = refuse_change(dirfd, path, 1);
    if (e) REFUSE(e);
    return NEXT(mkdirat)(dirfd, path, perm);
}
int unlink(const char *path) {
    int e = refuse_change(AT_FDCWD, path, 0);
    if (e) REFUSE(e);
    return NEXT(unlink)(path);
}
int unlinkat(int dirfd, const char *path, int flags) {
    int e = refuse_change(dirfd, path, 0);
    if (e) REFUSE(e);
    return NEXT(unlinkat)(dirfd, path, flags);
}
int rmdir(const char *path) {
    int e = refuse_change(AT_FDCWD, path, 0);
    if (e) REFUSE(e);
    return NEXT(rmdir)(path);
}
int rename(const char *from, const char *to) {
    int e = refuse_change(AT_FDCWD, to, 0);
    if (e) REFUSE(e);
    return NEXT(rename)(from, to);
}
int renameat(int fromfd, const char *from, int tofd, const char *to) {
    int e = refuse_change(tofd, to, 0);
    if (e) REFUSE(e);
    return NEXT(renameat)(fromfd, from, tofd, to);
}
int renameat2(int fromfd, const char *from, int tofd, const char *to, unsigned int flags) {
    int e = refuse_change(tofd, to, 0);
    if (e) REFUSE(e);
    return NEXT(renameat2)(fromfd, from, tofd, to, flags);
}
