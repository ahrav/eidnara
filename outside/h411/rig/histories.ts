// histories.ts: seat h411's generated histories of one call delivered again. Where drift.ts lays 42 cells by hand,
// this draws them: a call under test, then zero to three changes by other hands of what it wrote, each on the
// newest version at that moment, then the same call again with its tool-call id.
//
//   bun histories.ts <data root> <plugin source dir> <label> <seed> <count>
//
// The same seed draws the same histories for every plugin source, so two builds are held to one set. What is held
// of each history, where the first send was applied:
//   told     the second delivery answers `already applied` with the first delivery's commit and memory
//   once     the rows of `decisions` that hold the call's word are as many behind the second delivery as ahead of it
// One JSON line a history, and one line of counts at the end; every answer word for word in the log beside it.
import { appendFileSync, mkdirSync } from "node:fs";

const [root, pluginSrc, label, seedText, countText] = process.argv.slice(2);
const HOME = process.env.HOME as string;
const RIG = `${HOME}/research/outside/rig`;
const S = (await Bun.file(`${HOME}/research/outside/scratch-path.txt`).text()).trim();
const OUT = `${HOME}/research/outside/results`;
const LOG = `${OUT}/histories-${label}.log`;
const conn = `${root}/eidnara/run/connection.json`;
const DAY_MS = 86_400_000;

// A generator of its own, so that a seed gives one set of histories on every run: mulberry32.
let state = Number(seedText) >>> 0;
function draw(): number {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}
const pick = <T>(items: readonly T[]): T => items[Math.floor(draw() * items.length)] as T;

type Step = Record<string, unknown>;
function tool(harness: "pi" | "opencode", steps: Step[], clockOffsetMs = 0, src = pluginSrc): string[] {
    const env: Record<string, string> = {
        PATH: "/opt/node/line-24/bin:/usr/bin:/bin",
        HOME: `${S}/home`,
        XDG_CONFIG_HOME: `${S}/cfg`,
        XDG_DATA_HOME: root,
        H411_PLUGIN_SRC: src,
    };
    if (clockOffsetMs !== 0) env.H411_CLOCK_OFFSET_MS = String(clockOffsetMs);
    // H411_PRINCIPAL: every hand of a run names this person in the user's configuration, so the memories are kept for that person alone.
    const run = Bun.spawnSync(["bun", `${RIG}/tool.ts`, conn, harness, process.env.H411_PRINCIPAL ?? "-", JSON.stringify(steps)], {
        env,
        stdout: "pipe",
        stderr: "pipe",
    });
    const lines = run.stdout.toString().trim().split("\n").filter(Boolean);
    const told = lines.map((text) => {
        const line = JSON.parse(text) as { answer?: string; threw?: string };
        return line.answer ?? `Error: ${(line.threw ?? "").replace(/^MemoryInputError: /, "")}`;
    });
    while (told.length < steps.length) told.push(`Error: driver: ${run.stderr.toString().slice(-300)}`);
    return told;
}
function rows(word: string): string {
    const db = `${root}/eidnara/context/kernel/kernel.sqlite`;
    const sql = `select count(*) || '|' || coalesce(sum(invalidated_commit_seq is null),0) from decisions where cast(decision_payload as text) like '%${word}%';`;
    return Bun.spawnSync(["sqlite3", "-readonly", db, sql]).stdout.toString().trim();
}
const log = (text: string) => appendFileSync(LOG, `${text}\n`);
const parsed = (text: string) => {
    try {
        return JSON.parse(text) as { outcome?: string; objectId?: string; commitSeq?: number };
    } catch {
        return {};
    }
};

type Action = "create" | "revise" | "merge" | "archive";
type Move = "pi-revise" | "oc-revise" | "pi-merge" | "pi-archive" | "user-stale" | "user-reject";
const tag = label.replace(/[^a-z0-9]/gi, "");
mkdirSync(OUT, { recursive: true });
log(`# histories.ts ${new Date().toISOString()} root=${root} plugin=${pluginSrc} label=${label} seed=${seedText} count=${countText}`);
const counts = { histories: 0, firstApplied: 0, told: 0, once: 0, byClass: {} as Record<string, number> };
function classOf(text: string): string {
    const answer = parsed(text);
    if (answer.outcome !== undefined) return answer.outcome;
    if (/To change it, revise/.test(text)) return "refused: revise the newer";
    if (/already reads as this call asks/.test(text)) return "the change stands";
    if (/has already written/.test(text)) return "refused: could not be matched";
    if (/operation key was already used/.test(text)) return "refused: key used";
    if (/was taken out/.test(text)) return "refused: taken out";
    if (/not found or not visible/.test(text)) return "refused: not found";
    return "refused: other";
}

for (let n = 1; n <= Number(countText); n += 1) {
    // The draws of one history, all taken before any call, so that an answer changes no later draw.
    const action = pick<Action>(["create", "create", "revise", "revise", "revise", "merge", "merge", "archive"]);
    const anti = action !== "merge" && action !== "archive" && draw() < 0.25;
    const day = anti && draw() < 0.5;
    const length = action === "archive" ? 0 : Math.floor(draw() * 4);
    const drawn: Move[] = [];
    for (let i = 0; i < 3; i += 1)
        drawn.push(
            pick<Move>(
                anti
                    ? ["pi-revise", "oc-revise", "pi-archive", "user-stale", "user-reject"]
                    : ["pi-revise", "oc-revise", "pi-merge", "pi-archive", "user-stale", "user-reject"],
            ),
        );
    const moves = drawn.slice(0, length);
    const [W, B] = [`hw${tag}${n}x`, `hb${tag}${n}x`];
    const project = `${S}/proj/${tag}/${n}`;
    mkdirSync(project, { recursive: true });
    const memory = (session: string, toolCallId: string, act: string, args: Step): Step => ({
        project,
        session,
        kind: "memory",
        toolCallId,
        action: act,
        args,
    });
    const antiOf = (word: string, extra: Step = {}) => ({
        antiMemory: {
            trigger: `${word} deploying on a friday`,
            rejectedStrategy: "push at five",
            rejectionReason: "nobody is on call",
            ...extra,
        },
    });
    const words = (word: string, what: string) =>
        anti ? antiOf(word, { expiresAt: 4102444800000 }) : { content: `${word} ${what}` };
    const base = anti
        ? { category: "REJECTED_APPROACH", ...antiOf(B, { expiresAt: 4102444800000 }) }
        : { category: "CONSTRAINTS", content: `${B} the gate opens at five` };
    const setup = tool("opencode", [
        memory("ses-setup", "s1", "create", base),
        memory("ses-setup", "s2", "create", { category: "CONSTRAINTS", content: `${B} the gate closes at nine` }),
    ]);
    const [T, T2] = setup.map((text) => parsed(text).objectId);
    let args: Step;
    if (action === "create")
        args = anti
            ? { category: "REJECTED_APPROACH", ...antiOf(W) }
            : { category: "CONSTRAINTS", content: `${W} the gate opens at six` };
    else if (action === "revise")
        args = anti ? { objectId: T, ...antiOf(W) } : { objectId: T, content: `${W} the gate opens at six` };
    else if (action === "merge")
        args = { objectIds: [T, T2], category: "CONSTRAINTS", content: `${W} the gate opens at six and closes at nine` };
    else args = { objectId: T, reason: `${W} superseded` };
    const word = action === "archive" ? B : W;
    // H411_FIRST_SRC: the plugin source of the first send alone, for a call that one build delivers first and another again.
    const first = tool("opencode", [memory("ses-a", "c1", action, args)], 0, process.env.H411_FIRST_SRC ?? pluginSrc)[0] as string;
    const firstAnswer = parsed(first);
    // The other hands, each on the newest version at its moment; a version that is archived or rejected ends the chain.
    let head = firstAnswer.objectId;
    const moved: string[] = [];
    let i = 0;
    for (const move of moves) {
        i += 1;
        if (head === undefined) break;
        const M = `hm${tag}${n}m${i}x`;
        let said: string;
        if (move === "pi-revise" || move === "oc-revise") {
            const harness = move === "pi-revise" ? "pi" : "opencode";
            said = tool(harness, [memory(`ses-${move}`, `m${i}`, "revise", { objectId: head, ...words(M, "the gate opens at seven") })])[0] as string;
            head = parsed(said).objectId ?? head;
        } else if (move === "pi-merge") {
            const other = tool("pi", [memory("ses-pi-merge", `o${i}`, "create", { category: "CONSTRAINTS", content: `${B} another rule of the gate ${i}` })])[0] as string;
            said = tool("pi", [memory("ses-pi-merge", `m${i}`, "merge", { objectIds: [head, parsed(other).objectId], category: "CONSTRAINTS", content: `${M} one rule for the gate` })])[0] as string;
            head = parsed(said).objectId ?? head;
        } else if (move === "pi-archive") {
            said = tool("pi", [memory("ses-pi-archive", `m${i}`, "archive", { objectId: head, reason: "no longer true" })])[0] as string;
            if (parsed(said).outcome === "applied") head = undefined;
        } else {
            const event = move === "user-stale" ? "mark_stale" : "explicit_reject";
            said = tool("pi", [{ project, session: "ses-user", kind: "mark", line: `${event} ${head}` }])[0] as string;
            if (move === "user-reject") head = undefined;
        }
        moved.push(`${move}: ${said}`);
    }
    const rowsBefore = rows(word);
    const retry = tool("opencode", [memory("ses-a", "c1", action, args)], day ? DAY_MS : 0)[0] as string;
    const rowsAfter = rows(word);
    const retryAnswer = parsed(retry);
    const applied = firstAnswer.outcome === "applied";
    const told =
        retryAnswer.outcome === "already applied" &&
        retryAnswer.commitSeq === firstAnswer.commitSeq &&
        retryAnswer.objectId === firstAnswer.objectId;
    const once = rowsBefore === rowsAfter;
    const cls = classOf(retry);
    counts.histories += 1;
    if (applied) {
        counts.firstApplied += 1;
        if (told) counts.told += 1;
        if (once) counts.once += 1;
        counts.byClass[cls] = (counts.byClass[cls] ?? 0) + 1;
    }
    const name = `${action}${anti ? "-anti" : ""}${day ? "+day" : ""} / ${moves.join(", ") || "nothing"}`;
    console.log(JSON.stringify({ build: label, n, history: name, first: classOf(first), retry: cls, told, once, rows: `${rowsBefore} -> ${rowsAfter}` }));
    log(`## ${n}: ${name} (project ${project}; word ${W})`);
    log(`call under test: ${action} ${JSON.stringify(args)}`);
    log(`first: ${first}`);
    for (const text of moved) log(`moved: ${text}`);
    log(`retry [${rowsBefore} -> ${rowsAfter}]: ${retry}`);
    log("");
}
console.log(JSON.stringify({ build: label, seed: seedText, ...counts }));
