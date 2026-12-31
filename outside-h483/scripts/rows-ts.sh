#!/usr/bin/env bash
# Outside seat h483: the TypeScript rows of the fault registry, each by its file and its title:
# first as `bun test tests/<file> -t "<title>"`, then with the time limit that the script `test:rust` passes.
S=$(cat ~/research/outside/scratch-path.txt)
R=~/research/outside/run-row.sh
export XDG_CACHE_HOME=$S/cache ROW_CWD=/data/tsw/checkout/packages/e2e-tests
row() { # <id> <file> <title>
  timeout 1500 $R "$1-first" bun test "tests/$2.test.ts" -t "$3"
  timeout 1500 $R "$1" bun test --timeout 600000 "tests/$2.test.ts" -t "$3"
}
row t41 rust-smoke "boots Rust mode and transforms a real session through HostModuleTransport"
row t40 pi-smoke "loads the built extension, completes one mock turn, and leaves no storage file"
row t30 cassette-replay "records a tool loop, replays it faithfully, and stops at the first miss"
row t38 opencode-own-compaction "with Eidnara disabled, OpenCode's requests behind its own compaction hold its summary"
row t15 daemon-restart-pi "gives the next session the last statement where the daemon ran throughout"
row t19 daemon-restart-pi "queues each typed statement once, the one typed while no daemon ran among them"
row t20 daemon-restart-pi "gives the next session the last statement where the daemon was away for the second"
row t16 compare-scripted "answers with the corrected value where a fact was stated and corrected in an earlier session"
row t28 compare-scripted "stops a turn at its deadline, records it as censored and keeps it in the latency count"
row t39 compare-scripted "answers and calls the model with memory turned off as the harness alone does"
row t45 standing-rules-older-store "stands in the first request behind the update, and nobody said it again"
echo ROWS_TS_DONE
