// Seat h706 (attack, load): a small C helper that keeps one process of the seat's own from running.
// It signals only the process ids it is given, and the seat gives it only processes that the seat started.
//
//   starve duty  <period_us> <run_us> <seconds> <pid>   every period the process may run for run_us, whatever it does
//   starve quota <period_us> <run_us> <seconds> <pid>   every period the process may use run_us of CPU time (all its
//                                                       threads together, by its CPU clock), as a control group's
//                                                       cpu.max would hold it; it is stopped for the rest of the period
//
// At its end, and on SIGTERM or SIGINT, it sends SIGCONT and prints how often it stopped the process.
#define _GNU_SOURCE
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

static volatile sig_atomic_t quit = 0;
static void on_term(int s) { (void)s; quit = 1; }

static long long now_ns(clockid_t c) {
    struct timespec t;
    if (clock_gettime(c, &t) != 0) return -1;
    return (long long)t.tv_sec * 1000000000LL + t.tv_nsec;
}
static void sleep_until(long long at) {
    struct timespec t = { at / 1000000000LL, at % 1000000000LL };
    while (!quit && clock_nanosleep(CLOCK_MONOTONIC, TIMER_ABSTIME, &t, NULL) == EINTR) {}
}

int main(int argc, char **argv) {
    if (argc != 6) { fprintf(stderr, "usage: starve duty|quota <period_us> <run_us> <seconds> <pid>\n"); return 2; }
    int quota = strcmp(argv[1], "quota") == 0;
    long long period = atoll(argv[2]) * 1000LL, run = atoll(argv[3]) * 1000LL;
    double seconds = atof(argv[4]);
    pid_t pid = (pid_t)atoi(argv[5]);
    signal(SIGTERM, on_term); signal(SIGINT, on_term);
    clockid_t cpu;
    if (quota && clock_getcpuclockid(pid, &cpu) != 0) { fprintf(stderr, "starve: no CPU clock for %d\n", pid); return 1; }
    long long start = now_ns(CLOCK_MONOTONIC), end = start + (long long)(seconds * 1e9);
    long long stops = 0, periods = 0, stopped_ns = 0;
    long long at = start;
    while (!quit && at < end) {
        periods++;
        long long next = at + period;
        if (!quota) {
            sleep_until(at + run);
            if (kill(pid, SIGSTOP) != 0) break;
            stops++; stopped_ns += next - (at + run);
            sleep_until(next);
            if (kill(pid, SIGCONT) != 0) break;
        } else {
            long long used0 = now_ns(cpu);
            if (used0 < 0) break;
            for (;;) {
                long long t = now_ns(CLOCK_MONOTONIC);
                if (quit || t >= next) break;
                long long used = now_ns(cpu);
                if (used < 0) { quit = 1; break; }
                if (used - used0 >= run) {
                    if (kill(pid, SIGSTOP) != 0) { quit = 1; break; }
                    stops++; stopped_ns += next - t;
                    sleep_until(next);
                    kill(pid, SIGCONT);
                    break;
                }
                long long nap = t + 50000; // look every 50 microseconds
                sleep_until(nap < next ? nap : next);
            }
        }
        at = next;
    }
    kill(pid, SIGCONT);
    printf("{\"mode\":\"%s\",\"pid\":%d,\"periods\":%lld,\"stops\":%lld,\"stopped_ms\":%lld}\n", argv[1], (int)pid, periods, stops, stopped_ns / 1000000LL);
    return 0;
}
