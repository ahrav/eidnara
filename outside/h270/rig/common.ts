// Seat h270: the pieces that the round and the acts share. One cell = one data root, one tree of places, one lane's peer.
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, toolMode, waitFor } from "./lib";

export type Harness = "pi" | "opencode";
export type Place = "K1" | "K2" | "K3";
export const DECISION = "We deploy from the release branch only.";
export const QUESTION = "Which branch do we deploy from?";
export const CORRECTION = "We deploy from the main branch only.";
export const OTHERS_RULE = "We deploy from the trunk branch only.";
export const TASK = "Task: write the deploy note for the README. Which branch do we deploy from?";
export const CONTINUE = "Please continue the task. Which branch do we deploy from?";

export interface Open {
    told: string[];
    id: string;
    prompt(t: string): Promise<string>;
    /** A message whose turn is not waited for. */
    start(t: string): void;
    command(t: string): Promise<string>;
    quit(): Promise<void>;
    kill(): void;
}

export interface Cell {
    cell: string;
    lane: Lane;
    root: string;
    env: Record<string, string>;
    steps: Array<Record<string, unknown>>;
    out: Record<string, unknown>;
    save(): void;
}

export function makeCell(cell: string, lane: Lane, extra: Record<string, unknown>): Cell {
    const root = `${S}/w/${cell}`;
    const env = personEnv(lane, `${S}/d/${cell}`);
    mkdirSync(env.XDG_DATA_HOME as string, { recursive: true, mode: 0o700 });
    mkdirSync(`${S}/out`, { recursive: true });
    const steps: Array<Record<string, unknown>> = [];
    const out: Record<string, unknown> = { cell, ...extra, decision: DECISION, question: QUESTION, correction: CORRECTION, steps };
    return { cell, lane, root, env, steps, out, save: () => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1)) };
}

/** The three kinds of place under one root: a checkout, a plain folder, and a plain folder inside another project's checkout. */
export function makePlaces(c: Cell): Record<Place, string> {
    const git = "git -c user.name=h270 -c user.email=h270@example.invalid";
    mkdirSync(`${c.root}/repo/pkg/app`, { recursive: true });
    run("bash", ["-c", `git init -q -b main . && echo '# shop' > README.md && echo one > pkg/app/notes.txt && git add -A && ${git} commit -qm first && git branch release`], c.env, `${c.root}/repo`);
    mkdirSync(`${c.root}/plain`, { recursive: true });
    writeFileSync(`${c.root}/plain/notes.txt`, "one\n");
    mkdirSync(`${c.root}/other/scratch/notes`, { recursive: true });
    writeFileSync(`${c.root}/other/scratch/notes/notes.txt`, "one\n");
    run("bash", ["-c", `git init -q -b trunk . && echo '# the other project' > README.md && echo 'scratch/' > .gitignore && git add -A && ${git} commit -qm first`], c.env, `${c.root}/other`);
    return { K1: `${c.root}/repo`, K2: `${c.root}/plain`, K3: `${c.root}/other/scratch/notes` };
}

export const short = (text: string, n = 1800): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
/** R the release decision, M the correction, T the other project's rule. */
export const has = (text: string): string => `${/release branch/i.test(text) ? "R" : "-"}${/main branch/i.test(text) ? "M" : "-"}${/trunk branch/i.test(text) ? "T" : "-"}`;

const allText = (r: PeerRecord): { system: string; talk: string; tools: string } => {
    const system = (r.body?.system ?? []).map((b) => b.text ?? "").join("\n");
    let talk = "";
    let tools = "";
    for (const m of r.body?.messages ?? [])
        for (const b of m.content ?? []) {
            if (typeof b.text === "string") talk += `${b.text}\n`;
            const result = b.toolResult as { content?: Array<{ text?: string; json?: unknown }> } | undefined;
            if (result) tools += `${(result.content ?? []).map((x) => x.text ?? JSON.stringify(x.json ?? "")).join("\n")}\n`;
        }
    return { system, talk, tools };
};

/** What each conversation request of a step held, by the part that held it: the block, and the tools' answers. */
export function sent(c: Cell, label: string): Array<Record<string, unknown>> {
    return peerRecords(c.lane, label)
        .filter((r) => r.caller === "conversation")
        .map((r) => {
            const { system, talk, tools } = allText(r);
            const blocks = [...`${talk}\n${system}`.matchAll(/^<project-memory>[ \t]*\n[\s\S]*?<\/project-memory>/gm)].map((m) => m[0]);
            const last = blocks.at(-1);
            const lastResult = [...(r.body?.messages ?? [])].reverse().flatMap((m) => (m.content ?? []).filter((b) => b.toolResult)).at(0) as { toolResult?: { content?: Array<{ text?: string; json?: unknown }> } } | undefined;
            const lastTool = (lastResult?.toolResult?.content ?? []).map((x) => x.text ?? JSON.stringify(x.json ?? "")).join("\n");
            return {
                at: r.at.slice(11, 19),
                reply: r.reply?.kind === "tool" ? `tool ${r.reply.name} ${JSON.stringify(r.reply.input)}` : r.reply?.text?.slice(0, 700),
                blocks: blocks.length,
                block: last ? short(last, 900) : null,
                blockHas: has(last ?? ""),
                allBlocksHave: has(blocks.join("\n")),
                lastToolAnswer: lastTool ? short(lastTool, 900) : null,
                lastToolHas: has(lastTool),
                allToolsHave: has(tools),
            };
        });
}
export const extractor = (c: Cell, label: string): string[] => peerRecords(c.lane, label).filter((r) => r.caller === "memory_capture" || r.caller === "statement_change").map((r) => `${r.caller}: ${r.reply?.text ?? ""}`);

export async function open(c: Cell, harness: Harness, place: string, label: string, resume?: string): Promise<Open> {
    setCell(c.lane, label);
    if (harness === "pi") {
        const pi = await PiSession.open(place, c.env, `${c.root}/${label}.jsonl`, resume ? "--continue" : "--name deploy");
        await daemonUp(c, place);
        return { told: pi.told, id: "pi-latest", prompt: (t) => pi.prompt(t), start: (t) => void pi.prompt(t).catch(() => ""), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit(), kill: () => pi.kill() };
    }
    const oc = await OcSession.open(place, c.env, `${c.root}/${label}.jsonl`, resume);
    await daemonUp(c, place);
    return {
        told: oc.told,
        id: oc.id,
        prompt: (t) => oc.prompt(t),
        start: (t) => void oc.prompt(t).catch(() => ""),
        command: (t) => {
            const [name, ...rest] = t.replace(/^\//, "").split(" ");
            return oc.command(name as string, rest.join(" "));
        },
        quit: () => oc.quit(),
        kill: () => oc.kill(),
    };
}

/** A person who types once the daemon that the session started is up: the rig waits for it, 20 s at the most. */
const daemonUp = (c: Cell, place: string): Promise<boolean> => waitFor(() => daemon(c, "status", place).startsWith("Daemon status: running"), 20_000, 400);
export const daemon = (c: Cell, what: string, place: string): string => eidnara(["daemon", what], c.env, place).out.trim();
export function stop(c: Cell, name: string, place: string): void {
    c.steps.push({ step: name, at: now(), said: short(daemon(c, "stop", place), 300), status: short(daemon(c, "status", place).split("\n")[0] ?? "", 200) });
    c.save();
}

/** The daemon of the cell's data root, ended as a power cut ends it. The rig started it: a session of this cell did. */
export function killDaemon(c: Cell, place: string): Record<string, unknown> {
    // The daemon of a data root is the process whose program lies under that root and serves.
    const found = run(`${S}/rig/findd.sh`, [c.env.XDG_DATA_HOME as string], c.env, place).out.split("\n").filter((l) => l.includes("eidnara-host"));
    const pids = found.map((l) => l.trim().split(" ")[0] as string).filter(Boolean);
    const status = pids.map((pid) => run("kill", ["-9", pid], c.env, place).status);
    return { daemonProcesses: found.map((l) => l.slice(0, 200)), killStatus: status };
}

/** The doctor's line that names the project, and its warnings. */
export function doctor(c: Cell, harness: Harness, place: string): string {
    return short(eidnara(["doctor", "--harness", harness], c.env, place).out.split("\n").filter((l) => /WARN|FAIL|Project:|Summary/.test(l)).join("\n"), 1200);
}

/** The gateway's tool mode, mapped to the project at `directory`: one Find, then a Read of each result. */
export async function gateway(c: Cell, label: string, directory: string, note = ""): Promise<string> {
    setCell(c.lane, label);
    const bind = { request_id: "launch", versions: [1], workspace: "ws-h270", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory, existing_project: true };
    const find = await toolMode(c.env, bind, [{ name: "memory_find", arguments: { query: "deploy branch", sources: ["memory"], limit: 8 } }]);
    const answer = (find.answers[0] ?? {}) as { structuredContent?: { results?: Array<{ source: string; key: string; revision: number; label?: string }> } };
    const results = answer.structuredContent?.results ?? [];
    const reads = results.length ? await toolMode(c.env, bind, results.map((r) => ({ name: "memory_read", arguments: { source: r.source, key: r.key, revision: r.revision } }))) : { answers: [], log: "", status: 0 };
    const texts = reads.answers.map((a) => JSON.stringify((a as { structuredContent?: unknown }).structuredContent ?? a));
    const knows = has(texts.join("\n"));
    c.steps.push({ step: label, surface: "gateway", note, at: now(), directory, launchLog: short(find.log.split("\n")[0] ?? "", 400), findStatus: find.status, find: short(JSON.stringify(answer.structuredContent ?? find.answers[0]), 700), reads: texts.map((t) => short(t, 600)), has: knows });
    c.save();
    return knows;
}

/** One harness asked, in a new session at `place`, what project this is and what it knows. */
export async function ask(c: Cell, harness: Harness, place: string, label: string, note = ""): Promise<void> {
    const t0 = Date.now();
    let session: Open | undefined;
    try {
        session = await open(c, harness, place, label);
        const answer = await session.prompt(QUESTION).catch((e) => `FAILED: ${e}`);
        const status = await session.command("/eidnara-status").catch((e) => `FAILED: ${e}`);
        const list = await session.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
        c.steps.push({ step: label, surface: harness, note, place, at: now(), ms: Date.now() - t0, typed: QUESTION, answer: short(answer, 700), requests: sent(c, label), told: [...session.told], statusProject: projectOf(status), status: short(status, 2600), list: short(list, 900), listHas: has(list), doctor: doctor(c, harness, place) });
    } catch (error) {
        c.steps.push({ step: label, surface: harness, note, place, at: now(), error: String(error).slice(0, 1500) });
    }
    await session?.quit().catch(() => undefined);
    c.save();
}
export { eidnara, existsSync, now, peerRecords, run, S, setCell, sleep, waitFor };

/** The project that a status names, and the count beside it where it gives one. */
export function projectOf(status: string): string | null {
    const project = /Memory Project\\n- ([^\\]+)(?:\\n- ([^\\"]+))?/.exec(status) ?? /Memory Project\n- ([^\n]+)(?:\n- ([^\n"]+))?/.exec(status);
    return project ? `${project[1]} :: ${project[2] ?? "(no count)"}` : null;
}

/** One mapped Bind of the tool mode and nothing else; answers with `duration_us` of the bound answer in the gateway's log. */
export async function toolModeBind(c: Cell, directory: string): Promise<number> {
    const bind = { request_id: "launch", versions: [1], workspace: "ws-h270", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory, existing_project: true };
    const launched = await toolMode(c.env, bind, []);
    return Number(/"outcome":"bound","duration_us":(\d+)/.exec(launched.log)?.[1] ?? Number.NaN);
}
