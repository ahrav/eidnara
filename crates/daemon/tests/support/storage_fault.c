// A storage-fault library for tests of the fixture daemon. A test builds it with the C compiler and preloads it
// into the fixture process alone (LD_PRELOAD), so no file system outside that process is touched.
//
// While the file named by EIDNARA_TEST_FAULT_FLAG exists, calls on regular files whose path lies under
// EIDNARA_TEST_FAULT_ROOT fail as the word in the flag file says:
//
//   enospc      a write that would grow its file fails with ENOSPC; an overwrite in place passes
//   enospc-all  every write, truncate and allocate fails with ENOSPC
//   eio         every write fails with EIO
//   fsync       fsync and fdatasync fail with EIO and are not passed on; writes pass
//   read-eio N  the first N reads pass and every later read fails with EIO (N absent: every read fails)
//
// Each refused call adds one line, the call and the file's path, to the file named by EIDNARA_TEST_FAULT_LOG.
//
// Limits. The library sees calls made through the C library alone: a write made by a raw system call, as the
// host runtime makes for its connection file, and a read through a memory map, as the kernel store's readers make,
// pass untouched. `enospc` does not model blocks that a truncate frees, so a file that is cut and grown again is
// refused where a full disk would let it grow back.
//
// Build: cc -shared -fPIC -O1 -o libstorage_fault.so storage_fault.c -ldl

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

enum mode { OFF = 0, ENOSPC_GROW, ENOSPC_ALL, EIO_ALL, FSYNC_EIO, READ_EIO };

// For read-eio: how many reads under the root pass before every later one fails, and how many came so far.
static long read_pass = 0;
static long reads_seen = 0;
static char last_word[64];

static enum mode current_mode(void) {
    const char *flag = getenv("EIDNARA_TEST_FAULT_FLAG");
    if (!flag) return OFF;
    int fd = (int)syscall(SYS_openat, AT_FDCWD, flag, O_RDONLY | O_CLOEXEC, 0);
    if (fd < 0) return OFF;
    char word[32] = {0};
    long n = syscall(SYS_read, fd, word, sizeof word - 1);
    syscall(SYS_close, fd);
    if (n <= 0) return OFF;
    if (!strncmp(word, "read-eio", 8)) {
        if (strncmp(word, last_word, sizeof last_word) != 0) {
            memcpy(last_word, word, sizeof word < sizeof last_word ? sizeof word : sizeof last_word);
            read_pass = strtol(word + 8, 0, 10);
            reads_seen = 0;
        }
        return READ_EIO;
    }
    last_word[0] = 0;
    if (!strncmp(word, "enospc-all", 10)) return ENOSPC_ALL;
    if (!strncmp(word, "enospc", 6)) return ENOSPC_GROW;
    if (!strncmp(word, "eio", 3)) return EIO_ALL;
    if (!strncmp(word, "fsync", 5)) return FSYNC_EIO;
    return OFF;
}

// The path of fd where it is a regular file under the fault root, else 0.
static int under_root(int fd, char *path, size_t cap) {
    const char *root = getenv("EIDNARA_TEST_FAULT_ROOT");
    if (!root) return 0;
    struct stat st;
    if (fstat(fd, &st) != 0 || !S_ISREG(st.st_mode)) return 0;
    char link[64];
    snprintf(link, sizeof link, "/proc/self/fd/%d", fd);
    ssize_t n = readlink(link, path, cap - 1);
    if (n <= 0) return 0;
    path[n] = 0;
    return strncmp(path, root, strlen(root)) == 0;
}

static void note(const char *call, const char *path) {
    const char *log = getenv("EIDNARA_TEST_FAULT_LOG");
    if (!log) return;
    int fd = (int)syscall(SYS_openat, AT_FDCWD, log, O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0600);
    if (fd < 0) return;
    char line[4400];
    int n = snprintf(line, sizeof line, "%s %s\n", call, path);
    if (n > 0) syscall(SYS_write, fd, line, (size_t)n);
    syscall(SYS_close, fd);
}

// Whether a write of count bytes at offset (or at the file's position when offset is -1) is refused; sets errno.
static int refuse_write(const char *call, int fd, size_t count, off_t offset) {
    enum mode mode = current_mode();
    if (mode == OFF || mode == FSYNC_EIO || mode == READ_EIO) return 0;
    char path[4096];
    if (!under_root(fd, path, sizeof path)) return 0;
    if (mode == ENOSPC_GROW) {
        struct stat st;
        if (fstat(fd, &st) != 0) return 0;
        int flags = fcntl(fd, F_GETFL);
        off_t at = offset;
        if (at < 0) at = (flags & O_APPEND) ? st.st_size : lseek(fd, 0, SEEK_CUR);
        if (at + (off_t)count <= st.st_size) return 0;
    }
    note(call, path);
    errno = mode == EIO_ALL ? EIO : ENOSPC;
    return 1;
}

static int refuse_sync(const char *call, int fd) {
    if (current_mode() != FSYNC_EIO) return 0;
    char path[4096];
    if (!under_root(fd, path, sizeof path)) return 0;
    note(call, path);
    errno = EIO;
    return 1;
}

static int refuse_resize(const char *call, int fd) {
    enum mode mode = current_mode();
    if (mode != ENOSPC_ALL) return 0;
    char path[4096];
    if (!under_root(fd, path, sizeof path)) return 0;
    note(call, path);
    errno = ENOSPC;
    return 1;
}

#define REAL(name) ((__typeof__(&name))dlsym(RTLD_NEXT, #name))

ssize_t write(int fd, const void *buf, size_t count) {
    if (refuse_write("write", fd, count, -1)) return -1;
    return REAL(write)(fd, buf, count);
}

ssize_t pwrite(int fd, const void *buf, size_t count, off_t offset) {
    if (refuse_write("pwrite", fd, count, offset)) return -1;
    return REAL(pwrite)(fd, buf, count, offset);
}

ssize_t pwrite64(int fd, const void *buf, size_t count, off64_t offset) {
    if (refuse_write("pwrite64", fd, count, offset)) return -1;
    return REAL(pwrite64)(fd, buf, count, offset);
}

static size_t total(const struct iovec *iov, int iovcnt) {
    size_t sum = 0;
    for (int i = 0; i < iovcnt; i++) sum += iov[i].iov_len;
    return sum;
}

ssize_t writev(int fd, const struct iovec *iov, int iovcnt) {
    if (refuse_write("writev", fd, total(iov, iovcnt), -1)) return -1;
    return REAL(writev)(fd, iov, iovcnt);
}

ssize_t pwritev(int fd, const struct iovec *iov, int iovcnt, off_t offset) {
    if (refuse_write("pwritev", fd, total(iov, iovcnt), offset)) return -1;
    return REAL(pwritev)(fd, iov, iovcnt, offset);
}

int fsync(int fd) {
    if (refuse_sync("fsync", fd)) return -1;
    return REAL(fsync)(fd);
}

int fdatasync(int fd) {
    if (refuse_sync("fdatasync", fd)) return -1;
    return REAL(fdatasync)(fd);
}

int ftruncate(int fd, off_t length) {
    if (refuse_resize("ftruncate", fd)) return -1;
    return REAL(ftruncate)(fd, length);
}

int ftruncate64(int fd, off64_t length) {
    if (refuse_resize("ftruncate64", fd)) return -1;
    return REAL(ftruncate64)(fd, length);
}

int fallocate(int fd, int mode, off_t offset, off_t len) {
    if (refuse_resize("fallocate", fd)) return -1;
    return REAL(fallocate)(fd, mode, offset, len);
}

int posix_fallocate(int fd, off_t offset, off_t len) {
    char path[4096];
    if (current_mode() == ENOSPC_ALL && under_root(fd, path, sizeof path)) {
        note("posix_fallocate", path);
        return ENOSPC;
    }
    return REAL(posix_fallocate)(fd, offset, len);
}

// Whether a read on fd is refused; sets errno.
static int refuse_read(const char *call, int fd) {
    if (current_mode() != READ_EIO) return 0;
    char path[4096];
    if (!under_root(fd, path, sizeof path)) return 0;
    long seen = __sync_fetch_and_add(&reads_seen, 1);
    if (seen < read_pass) return 0;
    note(call, path);
    errno = EIO;
    return 1;
}

ssize_t read(int fd, void *buf, size_t count) {
    if (refuse_read("read", fd)) return -1;
    return REAL(read)(fd, buf, count);
}

ssize_t pread(int fd, void *buf, size_t count, off_t offset) {
    if (refuse_read("pread", fd)) return -1;
    return REAL(pread)(fd, buf, count, offset);
}

ssize_t pread64(int fd, void *buf, size_t count, off64_t offset) {
    if (refuse_read("pread64", fd)) return -1;
    return REAL(pread64)(fd, buf, count, offset);
}

ssize_t preadv(int fd, const struct iovec *iov, int iovcnt, off_t offset) {
    if (refuse_read("preadv", fd)) return -1;
    return REAL(preadv)(fd, iov, iovcnt, offset);
}
