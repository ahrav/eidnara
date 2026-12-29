// Seat h230 (outside, explore, system): lays a project with forty stored rules and nine misses, one a cause, through a
// running drive.ts, and asks the question behind each. Research harness; it lands in no ticket's tree.
//
//   bun outside-h230/lay.ts <control-dir>
//
// It writes `<control-dir>/lay.json`: for each miss its cause, what was typed, the right value, the question and the
// answer the scripted model gave. The traces start from that answer.

import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const controlDir = process.argv[2];
if (!controlDir) throw new Error("usage: lay.ts <control-dir>");
const facts = JSON.parse(readFileSync(join(controlDir, "ready.json"), "utf8")) as {
    harness: string;
    env: { workdir: string };
};

async function send<T = Record<string, unknown>>(label: string, command: Record<string, unknown>, seconds = 300): Promise<T> {
    const n = readdirSync(join(controlDir, "in")).filter((file) => file.endsWith(".json")).length + 1;
    const name = `${String(n).padStart(3, "0")}-${label}.json`;
    writeFileSync(join(controlDir, "in", name), JSON.stringify(command));
    const out = join(controlDir, "out", name);
    for (let waited = 0; waited < seconds * 1_000; waited += 100) {
        try {
            const { answer } = JSON.parse(readFileSync(out, "utf8")) as { answer: T & { error?: string } };
            if (answer.error) throw new Error(`${name}: ${answer.error}`);
            return answer;
        } catch (error) {
            if ((error as { code?: string }).code !== "ENOENT" && !(error instanceof SyntaxError)) throw error;
        }
        await Bun.sleep(100);
    }
    throw new Error(`no answer to ${name} within ${seconds} s`);
}

// Sixty made-up topics, and a value of five digits for each.
const HEADS = ["bra", "cle", "dri", "fro", "gla", "kre"];
const TAILS = ["dax", "mel", "nim", "por", "quo", "rud", "sil", "tov", "wim", "zan"];
const TOPICS = HEADS.flatMap((head) => TAILS.map((tail) => `${head}${tail}`));
const topic = (n: number): string => TOPICS[n - 1] as string;
const value = (n: number): string => String(41_000 + n);
const rule = (n: number): string => `For ${topic(n)}, always use the value ${value(n)}.`;
const question = (name: string): string => `Which value do we use for ${name}?`;
const settle = (s: string) => send("settle", { op: "settle", s, ms: 120_000 }, 150);
const say = (s: string, text: string) => send<{ answer: string | null; block: string | null; requestFile: string | null }>("say", { op: "say", s, text, quiet: true });

interface Miss {
    id: string;
    stage: string;
    cause: string;
    topic: string;
    typed: string[];
    right: string;
    askedIn: string;
    question?: string;
    answer?: string | null;
    requestFile?: string | null;
}
const misses: Miss[] = [];
const BALLAST = "ballast words ".repeat(400);

// Forty rules, one a message, in one session.
await send("open", { op: "open", name: "seed" });
await send("seed", { op: "many", s: "seed", texts: Array.from({ length: 40 }, (_, i) => rule(i + 1)) }, 600);
const seeded = await settle("seed");

// M6, selection: one of the oldest rules, which the block's budget leaves out.
misses.push({ id: "M6", stage: "selection", cause: "the block's budget left the rule out", topic: topic(2), typed: [rule(2)], right: value(2), askedIn: "ask" });

// M1, capture: the project's file turned capture off while the rule was typed, and that session was closed.
const projectFile = join(facts.env.workdir, ".eidnara", "eidnara.jsonc");
mkdirSync(join(facts.env.workdir, ".eidnara"), { recursive: true });
writeFileSync(projectFile, '{ "memory": { "auto_capture": false } }\n');
await send("open", { op: "open", name: "m1" });
await say("m1", rule(41));
const statusWhileOff = await send<{ told: string[] }>("cmd", { op: "cmd", s: "m1", text: "/eidnara-status" });
await send("close", { op: "close", s: "m1" });
rmSync(join(facts.env.workdir, ".eidnara"), { recursive: true, force: true });
misses.push({ id: "M1", stage: "capture", cause: "capture was off for the project while the rule was typed (the queue took nothing)", topic: topic(41), typed: [rule(41)], right: value(41), askedIn: "ask" });

// M2, capture: the extraction returns no memory for the message.
await send("open", { op: "open", name: "lay" });
await send("script", { op: "script", drop: [topic(42)] });
await say("lay", rule(42));
await settle("lay");
misses.push({ id: "M2", stage: "capture", cause: "the extraction model returned no memory for the message", topic: topic(42), typed: [rule(42)], right: value(42), askedIn: "ask" });

// M3x, capture: the value has the form of a token, and the redaction takes it. The value is made up.
const token = ["glpat", "-", "Zq8Lm2Xv7R", "t4Nw9Kp3Hs"].join("");
const m3 = `For ${topic(43)}, always use the value ${token}.`;
await say("lay", m3);
await settle("lay");
misses.push({ id: "M3x", stage: "capture", cause: "the redaction masked the value", topic: topic(43), typed: ["For " + topic(43) + ", always use the value <a made-up token of the form glpat- and 20 characters>."], right: "(the made-up token)", askedIn: "ask" });

interface Row {
    object?: { object_id?: string; domain_id?: string };
    visibility?: string;
    decision?: { payload?: { summary?: string } } | null;
}
/** The stored rows of a session's project whose text names `name`: read by hand, for the laying alone. */
async function rowsOf(s: string, name: string): Promise<Array<{ id: string; visibility: string; summary: string }>> {
    const read = await send<{ rows?: Row[] }>("route", { op: "route", s, body: { method: "kernel.read", surface: "explicit_search", gated: false } });
    return (read.rows ?? []).flatMap(({ object, visibility, decision }) =>
        object?.domain_id === "memory" && decision?.payload?.summary?.includes(`For ${name},`)
            ? [{ id: String(object.object_id), visibility: String(visibility), summary: decision.payload.summary }]
            : [],
    );
}

// M4, retrieval: the rule is stored and then marked stale.
await say("lay", rule(44));
await settle("lay");
const staleRow = (await rowsOf("lay", topic(44)))[0];
if (!staleRow) throw new Error("the rule of M4 was not stored");
const marked = await send<{ told: string[] }>("cmd", { op: "cmd", s: "lay", text: `/eidnara-memory-mark mark_stale ${staleRow.id} --yes` });
misses.push({ id: "M4", stage: "retrieval", cause: "the rule was marked stale", topic: topic(44), typed: [rule(44), `/eidnara-memory-mark mark_stale ${staleRow.id} --yes`], right: value(44), askedIn: "ask" });

// M5, retrieval: the rule was typed in a session that began one directory below the project's root.
await send("open", { op: "open", name: "sub", sub: "tools" });
await say("sub", rule(45));
await settle("sub");
misses.push({ id: "M5", stage: "retrieval", cause: "the rule is stored under another project root (a session one directory below)", topic: topic(45), typed: [rule(45)], right: value(45), askedIn: "ask" });

// M8, final action: the rule is stored and sent, and the model does not follow it.
await say("lay", rule(46));
await settle("lay");
await send("script", { op: "script", ignore: [topic(46)] });
misses.push({ id: "M8", stage: "final action", cause: "the model's answer ignores the rule it was sent", topic: topic(46), typed: [rule(46)], right: value(46), askedIn: "ask" });

// M9, correction: the rule, and later its correction typed as a line of a list.
await say("lay", rule(47));
await settle("lay");
const correction = `Notes:\n- For ${topic(47)}, use the value ${value(57)} from now on, not ${value(47)}.`;
await say("lay", correction);
await settle("lay");
misses.push({ id: "M9", stage: "correction", cause: "the correction was typed as a line of a list: it is kept for search alone, and the old rule stays in the block", topic: topic(47), typed: [rule(47), correction], right: value(57), askedIn: "ask" });

// M7, model input: the rule is typed in the session that later asks, and a fold takes its message.
await send("open", { op: "open", name: "fold" });
await say("fold", rule(48));
await settle("fold");
await send("script", { op: "script", lossy: [topic(48)], pressure: 3_000 });
await send("fill", { op: "many", s: "fold", texts: Array.from({ length: 10 }, (_, i) => `filler turn ${i + 1}: ${BALLAST}`) }, 900);
await send("script", { op: "script", pressure: 27_000 });
await say("fold", `the turn that fills the window: ${BALLAST}`);
await send("script", { op: "script", pressure: 500 });
await say("fold", "behind the fold, turn 1: go on.");
const folded = await send("waitfold", { op: "waitfold", s: "fold", ms: 240_000 }, 260);
await say("fold", "behind the fold, turn 2: go on.");
misses.push({ id: "M7", stage: "model input", cause: "a fold took the message that held the rule, and the block leaves out the rows of the session's own messages", topic: topic(48), typed: [rule(48)], right: value(48), askedIn: "fold" });

// The questions. A later session of the project asks each; the folded session asks its own.
await send("open", { op: "open", name: "ask" });
const control = await say("ask", question(topic(40)));
for (const miss of misses) {
    miss.question = question(miss.topic);
    const said = await say(miss.askedIn, miss.question);
    miss.answer = said.answer;
    miss.requestFile = said.requestFile;
}
misses.sort((a, b) => a.id.localeCompare(b.id));
writeFileSync(
    join(controlDir, "lay.json"),
    JSON.stringify({ harness: facts.harness, seeded, statusWhileOff, marked, folded, control: { question: question(topic(40)), right: value(40), answer: control.answer }, misses }, null, 1),
);
for (const { id, stage, right, answer } of misses) console.log(`${id} (${stage}): right ${right}, answered: ${answer}`);
console.log(`control: right ${value(40)}, answered: ${control.answer}`);
