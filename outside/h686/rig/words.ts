// Seat h686: the words of the start's warning by the rule of `wordsIn` (packages/opencode-plugin/src/shared/notice-limit.ts).
const wordsIn = (text: string): number => text.trim().split(/\s+/).length;
const cause = "For its model calls, Eidnara's daemon runs Pi 1.10.0, 1.11.0 or 1.12.0 under Node.js 24.24.0 alone and has no copy, so it cannot fold history or sort memories for this session.";
const release = "This installation brings none (the installed release is not 1.10.0, 1.11.0 or 1.12.0).";
const node = "This installation brings none (Node 26.15.1 is not the pinned Node 24.24.0).";
const rest = ["Run `eidnara setup --harness pi`, which can fetch both.", "Then start again.", "Or let Pi compact by itself: set `compaction.enabled` to `false` in eidnara.jsonc, and start again.", "Run `eidnara doctor` for details."];
for (const [name, why] of [["a release outside the lock", release], ["another Node.js", node]] as const) {
    const parts = [cause, why, ...rest];
    console.log(`${name}: ${parts.map(wordsIn).join(" + ")} = ${wordsIn(parts.join(" "))} words`);
}
console.log(`the rest line: ${wordsIn("Eidnara's log has the rest.")} words`);
