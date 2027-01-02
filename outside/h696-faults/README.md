# Outside seat h696 (attack, faults): the lease of version 2's `capture` under stops, restarts and a moved clock

These files are the programs of one outside seat's bet of 2 January 2027 on the default branch at
`783bd2e8447933736f00f369b6013d214721622c`. They are no part of the product and no ticket lands them.

- `host.ts`: a host of its own for `eidnara-host gateway`. It starts a daemon under a data root of its own, speaks the
  contract's JSON lines, plays the host's model by a script, and can stop, continue and kill what it started.
- `cases.ts`, `cases-clock.ts`, `run-tail.ts`: the cases. `go.sh <case>...` joins the three and runs each case.
- `clockshim.c`: a library that adds an offset to each reading of the system clock of the process that loads it, and
  leaves the elapsed clocks alone. `slowshim.c` is the same library with an `fsync` and an `fdatasync` that wait first.
- `cc-shim`, `cc-slow`: the linker wrappers that put one of the two libraries ahead of libc.

To run them, by the README's Install block and then:

```bash
cc -O2 -fPIC -shared -o clockshim.so clockshim.c -ldl
cargo rustc --release -p daemon --bin eidnara-host --locked -- -C linker=$PWD/cc-shim   # the same objects, one more library
cp target/release/eidnara-host ./eidnara-host-shim
cargo build --release -p daemon --bin eidnara-host --locked                              # the plain program is back
bun scripts/build-host-payload.ts --release --out <dir>/pshim --launcher ./eidnara-host-shim
```

The paths and the two payload digests at the head of `host.ts` and in the two wrappers are those of the seat's worker:
set them to yours. The daemon's launcher hands its child `HOME` and `XDG_CONFIG_HOME` alone, so the library reads its
offset from `$HOME/h696-clock`, which `host.ts` writes for each case. No run touches the machine's own clock.
