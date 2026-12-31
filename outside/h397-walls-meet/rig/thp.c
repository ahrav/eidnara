/* Starts a program with the kernel's per-process flag for transparent huge pages set as named: `thp 1 <program>`
 * leaves huge pages allowed, as a shell or Node leaves them; `thp 0 <program>` turns them off, as Bun 1.3.14 does for
 * itself and so for every program it starts. The flag crosses exec. Research rig of the outside seat h397. */
#include <stdio.h>
#include <stdlib.h>
#include <sys/prctl.h>
#include <unistd.h>

int main(int argc, char **argv) {
    if (argc < 3) {
        fprintf(stderr, "usage: thp <0|1> <program> [arguments]\n");
        return 2;
    }
    if (prctl(PR_SET_THP_DISABLE, atoi(argv[1]) ? 0 : 1, 0, 0, 0) != 0) {
        perror("prctl");
        return 3;
    }
    execv(argv[2], argv + 2);
    perror("execv");
    return 4;
}
