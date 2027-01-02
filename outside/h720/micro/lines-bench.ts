// Outside seat h720: what the prototype's line key costs inside the plugin, without the daemon: the read of the
// marks at a new leaf (once for each entry that a turn appends) and the look at a known leaf (every other call).
// Run: bun outside/h720/micro/lines-bench.ts  (from the checkout's root)
import { createPiLines } from "../../../packages/pi-plugin/src/transform/pi-lines.ts";

for (const count of [100, 1_000, 10_000, 100_000]) {
    const entries = Array.from({ length: count }, (_, k) => ({ id: `e${k}`, parentId: k === 0 ? null : `e${k - 1}` }));
    // One step back in the middle: the second half hangs on a second child.
    const half = count >> 1;
    const side = Array.from({ length: half }, (_, k) => ({ id: `s${k}`, parentId: k === 0 ? `e${half}` : `s${k - 1}` }));
    const all = [...entries, ...side];
    const branch = [...entries.slice(0, half + 1), ...side];
    let leaf = side.at(-1)?.id as string;
    const reader = { getLeafId: () => leaf, getBranch: () => branch, getEntries: () => all };
    const lines = createPiLines();
    await lines.choose("s", reader, async () => []);
    const rounds = count >= 100_000 ? 20 : 200;
    let began = performance.now();
    for (let round = 0; round < rounds; round += 1) {
        leaf = `x${round}`; // a new leaf: the marks are read again
        lines.keyOf("s", reader);
    }
    const fresh = (performance.now() - began) / rounds;
    began = performance.now();
    for (let round = 0; round < 100_000; round += 1) lines.keyOf("s", reader);
    const known = (performance.now() - began) / 100_000;
    console.log(`${count + half} entries: ${fresh.toFixed(3)} ms at a new leaf, ${(known * 1000).toFixed(2)} microseconds at a known leaf`);
}
