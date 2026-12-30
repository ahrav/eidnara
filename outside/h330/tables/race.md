| fault | arm | delay ms | hand-ins answered before the kill or the hold | doors of capture whose word stood in a file at the door's own kill or hold | other doors whose word stood at their own kill or hold | words in files at the cell's end |
| --- | --- | --- | --- | --- | --- | --- |
| hold (SIGSTOP) | `capoff` | 0 | 0 of 20 | none | none | as, nt, ss |
| hold (SIGSTOP) | `capoff` | 3 | 2 of 20 | none | none | as, nt, ss |
| hold (SIGSTOP) | `capoff` | 8 | 10 of 20 | none | as: store.db-wal; nt: store.db-wal | as, nt, ss |
| hold (SIGSTOP) | `capoff` | 25 | 19 of 20 | none | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, nt, ss |
| hold (SIGSTOP) | `memoff` | 0 | 0 of 20 | none | none | as, nt, ss |
| hold (SIGSTOP) | `memoff` | 3 | 2 of 20 | none | none | as, nt, ss |
| hold (SIGSTOP) | `memoff` | 8 | 10 of 20 | none | as: store.db-wal; nt: store.db-wal; td: store.db-wal | as, nt, ss |
| hold (SIGSTOP) | `memoff` | 25 | 18 of 20 | none | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, nt, ss |
| hold (SIGSTOP) | `on` | 0 | 0 of 21 | none | none | as, nt, ss, tc |
| hold (SIGSTOP) | `on` | 3 | 0 of 21 | none | none | as, nt, ss, tc |
| hold (SIGSTOP) | `on` | 8 | 6 of 21 | ta: store.db-wal | as: store.db-wal; nt: store.db-wal; td: store.db-wal | as, nt, ss, tc |
| hold (SIGSTOP) | `on` | 25 | 18 of 21 | ta: store.db-wal; da: store.db-wal | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, nt, ss, tc |
| hold (SIGSTOP) | `projoff` | 0 | 0 of 20 | none | none | as, nt, ss, tr |
| hold (SIGSTOP) | `projoff` | 3 | 1 of 20 | none | none | as, nt, ss, tr |
| hold (SIGSTOP) | `projoff` | 8 | 10 of 20 | none | as: store.db-wal; nt: store.db-wal; td: store.db-wal | as, nt, ss, tr |
| hold (SIGSTOP) | `projoff` | 25 | 18 of 20 | none | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, nt, ss, tr |
| hold (SIGSTOP) | `unread` | 0 | 0 of 20 | none | none | as, nt, ss |
| hold (SIGSTOP) | `unread` | 3 | 0 of 20 | none | none | as, nt, ss |
| hold (SIGSTOP) | `unread` | 8 | 6 of 20 | none | as: store.db-wal; nt: store.db-wal; td: store.db-wal | as, nt, ss |
| hold (SIGSTOP) | `unread` | 25 | 19 of 20 | none | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, nt, ss |
| kill (SIGKILL) | `capoff` | 0 | 0 of 20 | none | none | none |
| kill (SIGKILL) | `capoff` | 8 | 14 of 20 | none | none | none |
| kill (SIGKILL) | `capoff` | 25 | 14 of 20 | none | none | none |
| kill (SIGKILL) | `capoff` | 60 | 14 of 20 | none | none | none |
| kill (SIGKILL) | `capoff` | 100 | 15 of 20 | none | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, nt, ss |
| kill (SIGKILL) | `flip` | 0 | 0 of 23 | none | none | none |
| kill (SIGKILL) | `flip` | 8 | 15 of 23 | none | none | none |
| kill (SIGKILL) | `flip` | 25 | 15 of 23 | none | none | none |
| kill (SIGKILL) | `flip` | 60 | 15 of 23 | tc: store.db-wal; ta: store.db-wal | nt: store.db-wal | nt, ta |
| kill (SIGKILL) | `flip` | 100 | 21 of 23 | tc: store.db-wal; ta: store.db-wal | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, nt, ss, ta, tc |
| kill (SIGKILL) | `flipmem` | 0 | 0 of 23 | none | none | none |
| kill (SIGKILL) | `flipmem` | 8 | 15 of 23 | none | none | none |
| kill (SIGKILL) | `flipmem` | 25 | 15 of 23 | none | none | none |
| kill (SIGKILL) | `flipmem` | 60 | 15 of 23 | tc: store.db-wal; ta: store.db-wal | none | ta, tc |
| kill (SIGKILL) | `flipmem` | 100 | 20 of 23 | tc: store.db-wal; ta: store.db-wal | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, nt, ss, ta, tc |
| kill (SIGKILL) | `memoff` | 0 | 0 of 20 | none | none | none |
| kill (SIGKILL) | `memoff` | 8 | 13 of 20 | none | none | none |
| kill (SIGKILL) | `memoff` | 25 | 15 of 20 | none | none | none |
| kill (SIGKILL) | `memoff` | 60 | 14 of 20 | none | none | none |
| kill (SIGKILL) | `memoff` | 100 | 16 of 20 | none | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, nt, ss |
| kill (SIGKILL) | `on` | 40 | 8 of 20 | none | none | none |
| kill (SIGKILL) | `on` | 50 | 8 of 20 | none | none | none |
| kill (SIGKILL) | `on` | 55 | 9 of 20 | tr: store.db-wal | none | tr |
| kill (SIGKILL) | `on` | 60 | 9 of 20 | tc: store.db-wal; ta: store.db-wal; da: store.db-wal | none | ta, tc |
| kill (SIGKILL) | `on` | 65 | 13 of 21 | tc: store.db-wal; ta: store.db-wal | none | ta, tc |
| kill (SIGKILL) | `on` | 70 | 14 of 21 | tc: store.db-wal; ta: store.db-wal; da: store.db-wal | as: store.db-wal; td: store.db-wal; ss: store.db-wal | ss, ta, tc |
| kill (SIGKILL) | `on` | 80 | 16 of 21 | tc: store.db-wal; ta: store.db-wal; da: store.db-wal; dd: store.db-wal | as: store.db-wal; td: store.db-wal; ss: store.db-wal | as, dd, ss, ta, tc |
| kill (SIGKILL) | `on` | 100 | 17 of 21 | tc: store.db-wal; ta: store.db-wal; da: store.db-wal; dd: store.db-wal | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, dd, nt, ss, ta, tc |
| kill (SIGKILL) | `on` | 150 | 20 of 21 | tc: store.db-wal; ta: store.db-wal; da: store.db-wal; dd: store.db-wal | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, dd, nt, ss, ta, tc |
| kill (SIGKILL) | `projoff` | 0 | 0 of 20 | none | none | none |
| kill (SIGKILL) | `projoff` | 8 | 12 of 20 | none | none | none |
| kill (SIGKILL) | `projoff` | 25 | 14 of 20 | none | none | none |
| kill (SIGKILL) | `projoff` | 60 | 13 of 20 | none | none | none |
| kill (SIGKILL) | `projoff` | 100 | 16 of 20 | tr: store.db-wal | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, nt, ss, tr |
| kill (SIGKILL) | `unread` | 0 | 0 of 20 | none | none | none |
| kill (SIGKILL) | `unread` | 8 | 13 of 20 | none | none | none |
| kill (SIGKILL) | `unread` | 25 | 14 of 20 | none | none | none |
| kill (SIGKILL) | `unread` | 60 | 14 of 20 | none | none | none |
| kill (SIGKILL) | `unread` | 100 | 20 of 20 | none | as: store.db-wal; nt: store.db-wal; td: store.db-wal; ss: store.db-wal | as, nt, ss |
