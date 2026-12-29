// Seat h293: which tool outputs left a session's requests, by whom. bun left.ts <cell> [lines]
// Reads the request bodies that the lane's scripted model kept (flag keepbodies). An output "stands" in a request while
// its text is longer than 400 characters. At each request of the conversation the outputs that stood in the request
// before and do not stand in this one are split three ways: behind a call of the harness's own compaction; asked for
// (the command ends in " a", which is what the half-drop agent names; in a day without that flag the agent names every
// output or none, and the cell's name says which); not asked for (the command ends in " b").
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
const S = "/data/tsw/tmp/h293.fyB2Cg";
const cell = process.argv[2] as string;
const lines = process.argv[3] === "lines";
const record = JSON.parse(readFileSync(`${S}/out/${cell}.json`, "utf8")) as { lane: string };
const dir = `${S}/peer-${record.lane}/bodies/${cell}-s1`;
const files = readdirSync(dir).filter((f) => f.endsWith(".json")).sort();
type Body = { messages: Array<{ role: string; content: Array<Record<string, any>> }> };
const whole = (body: Body): Map<string, number> => {
    const calls = new Map<string, string>();
    const out = new Map<string, number>();
    for (const m of body.messages) {
        for (const c of m.content) {
            if (c.toolUse) {
                const input = c.toolUse.input ?? {};
                const command = typeof input.command === "string" ? input.command : typeof input.summary === "string" ? (JSON.parse(input.summary).command ?? "") : "";
                calls.set(c.toolUse.toolUseId, c.toolUse.name === "bash" ? String(command).replace("./gen.sh ", "") : c.toolUse.name);
            }
            if (c.toolResult) {
                const text = (c.toolResult.content ?? []).map((x: any) => x.text ?? "").join("");
                if (text.length > 400) out.set(`${calls.get(c.toolResult.toolUseId) ?? "?"}@${c.toolResult.toolUseId}`, Math.round(text.length / 4));
            }
        }
    }
    return out;
};
const sum = { asked: 0, askedTokens: 0, unasked: 0, unaskedTokens: 0, compacted: 0, compactedTokens: 0, passes: 0, compactions: 0 };
let before: Map<string, number> | undefined;
let n = 0;
let compactionSince = false;
for (const f of files) {
    if (/compaction/.test(f)) {
        compactionSince = true;
        continue;
    }
    if (!f.endsWith("conversation.json")) continue;
    n += 1;
    const now = whole(JSON.parse(readFileSync(join(dir, f), "utf8")) as Body);
    if (before) {
        const gone = [...before.entries()].filter(([k]) => !now.has(k));
        if (gone.length > 0) {
            const tokens = (list: Array<[string, number]>): number => list.reduce((s, [, t]) => s + t, 0);
            const names = (list: Array<[string, number]>): string => list.map(([k]) => k.split("@")[0]).join(", ");
            if (compactionSince) {
                sum.compacted += gone.length;
                sum.compactedTokens += tokens(gone);
                sum.compactions += 1;
                if (lines) console.log(`request ${n}: behind the harness's compaction ${gone.length} left [${names(gone)}]`);
            } else {
                const a = gone.filter(([k]) => / a@/.test(k));
                const b = gone.filter(([k]) => !/ a@/.test(k));
                sum.asked += a.length;
                sum.askedTokens += tokens(a);
                sum.unasked += b.length;
                sum.unaskedTokens += tokens(b);
                sum.passes += 1;
                if (lines) console.log(`request ${n}: by a pass of Eidnara's ${gone.length} left: part a [${names(a)}] part b [${names(b)}]`);
            }
        }
    }
    compactionSince = false;
    before = now;
}
console.log(`${cell} | ${sum.passes} | ${sum.asked} (${sum.askedTokens}) | ${sum.unasked} (${sum.unaskedTokens}) | ${sum.compactions} | ${sum.compacted} (${sum.compactedTokens})`);
