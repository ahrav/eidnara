OUTSIDE use: with the plugin out the daemon runs on, and the system's tools show it under the name "3"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h253 (use, ergonomics), x86_64, build of `origin/main` at `41b0d4e7b56d7a339232f9f8d60012d9511bbec8`, Pi 1.12.0 and OpenCode 1.19.6. No code changed. Rig `rig/probe.ts`; records `out/probe-p4.json`, `out/probe-o4.json`.

**What I saw.** A person takes the plugin out of the harness and nothing else, as any plugin is taken out (`pi remove`: "Removed …"; in OpenCode the two entries). The daemon goes on: 4 of 4 persons (p1, p4 with Pi, o1, o4 with OpenCode). p1's and o1's, started at 10:30:09 and 10:30:10, still ran at 11:11 with the plugin put back meanwhile, at 136 and 123 MB resident; p4's and o4's ran on through a session without the plugin at 103 and 93 MB. No session without the plugin starts one or speaks to one, and behind `eidnara daemon stop` none came back (0 processes, 0 sockets). README says that the daemon stays up after the last session; it says so in the install section, and nothing says it at the moment the plugin goes.

The person who then looks for it by its name does not find it:

    $ ps -e | grep -i eidnara        (nothing, exit 1)
    $ pgrep eidnara                  (nothing, exit 1)
    $ killall -0 eidnara-host        eidnara-host: no process found
    $ top -b -n 1                    17039 tsw 20 0 1385388 136312 43504 S 0.0 0.0 0:07.07 3
    $ cat /proc/17039/comm           3
    $ ps aux | grep idnara           tsw 17039 … Ssl 10:30 0:07 eidnara-host serve

`ps aux`, `pgrep -f` and `pidof` do find it. My own first probe looked with `pgrep -x eidnara-host` and wrote "0 daemons" for a person whose daemon was running; I found out by the socket.

**Why.** The launcher executes the binary by its descriptor (`crates/daemon/src/bin/eidnara_host/spawn.rs` line 382, `CString::new("/proc/self/fd/3")`), and Linux names a process by the last part of the path that was executed.

**What I would change.** The daemon can give itself its name at the start of `serve` (`prctl(PR_SET_NAME, "eidnara-host")`, 12 characters of the 15 that Linux keeps). I did not try it. And one sentence at the head of "Taking Eidnara out": taking the plugin out alone leaves the daemon running until `eidnara daemon stop` or a restart of the machine.

**Limits.** One Linux host. How long an idle daemon stays was watched for 41 minutes, no longer.
