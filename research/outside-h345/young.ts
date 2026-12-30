// Seat h345: the young-checkout notice as a function of the checkout's age and of the block's count (research file).
import { readGitEntry } from "/data/tsw/checkout/packages/opencode-plugin/src/features/context/project-identity";
import { youngCheckoutNotice } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/memory-project";
const root = process.argv[2] as string;
const entry = readGitEntry(root);
const now = Date.now();
const day = 24 * 60 * 60 * 1000;
console.log("readGitEntry:", JSON.stringify(entry));
for (const [label, at, rows] of [
    ["now, 1 memory in the block", now, 1],
    ["now, 0 memories in the block", now, 0],
    ["6 days 23 h later, 1 memory", now + 7 * day - 3_600_000, 1],
    ["7 days later, 1 memory", (entry?.createdAtMs ?? now) + 7 * day, 1],
    ["8 days later, 40 memories", now + 8 * day, 40],
] as const) console.log(`${label}: ${JSON.stringify(youngCheckoutNotice(entry?.createdAtMs, at, rows))}`);
