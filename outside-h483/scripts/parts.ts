// Outside seat h483: which part of the retained suite holds each end-to-end file that the fault registry names.
import { selectedTestFiles } from "/data/tsw/checkout/packages/e2e-tests/scripts/run-test-selection.ts";
const named = ["daemon-restart-pi", "compare-scripted", "cassette-replay", "opencode-own-compaction", "pi-smoke", "rust-smoke", "standing-rules-older-store"];
for (const part of ["payload", "fixture-1", "fixture-2"] as const) {
    const files = selectedTestFiles("rust", part);
    const own = files.filter((file) => named.some((name) => file === `tests/${name}.test.ts`));
    console.log(`${part}: ${files.length} files; of the registry: ${own.join(", ") || "none"}`);
}
