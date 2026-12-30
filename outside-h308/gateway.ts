/**
 * Outside seat h308 (explore, fields): the roads of the real build's gateway. This file is the seat's measuring
 * program. It stands on the seat's own branch and lands nowhere.
 *
 * One fixture daemon on a data root of its own, three workspaces that no statement maps to a project (a shared
 * project and two teams that overlap in one person), and sixty marked preferences a road. A road writes through the
 * gateway's seeding mode, or reads through the contract and writes what it read. Behind the roads each reader binds
 * the shared project, reaches his team's workspace, and asks one Find and the Reads it leads to for every marker.
 *
 * Run from the repository's root, behind the two debug builds that the seat's note names:
 *   bun outside-h308/gateway.ts <out-dir> <off|on> [pairs]
 */

import { spawn, spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [outDir, mode = "off", pairs = "60"] = process.argv.slice(2);
if (!outDir) throw new Error("usage: gateway.ts <out-dir> <off|on> [pairs]");
const N = Number(pairs);
const REPO = join(import.meta.dir, "..");
const HOST = join(REPO, "target/debug/eidnara-host");
const FIXTURE = join(REPO, "target/debug/examples/direct_host_fixture");
const scratch = process.env.TMPDIR;
if (!scratch) throw new Error("TMPDIR is not set");

const root = mkdtempSync(join(scratch, "h308g."));
const dataDir = join(root, "data");
const configDir = join(root, "config");
mkdirSync(join(dataDir, "eidnara"), { recursive: true });
mkdirSync(join(configDir, "eidnara"), { recursive: true });
for (const dir of [dataDir, configDir, join(configDir, "eidnara")]) chmodSync(dir, 0o700);
writeFileSync(join(configDir, "eidnara", "eidnara.jsonc"), "{}\n");

const PROJ = "h308-proj";
const TEAM_A = "h308-team-a";
const TEAM_B = "h308-team-b";
const AREAS = [
    "indentation",
    "line width",
    "commit messages",
    "branch titles",
    "test titles",
    "log format",
    "review size",
    "import order",
    "error text",
    "doc style",
];
const KINDS = ["Rust files", "TypeScript files", "shell scripts", "Markdown files", "SQL migrations", "CI workflows"];
const two = (i: number): string => String(i).padStart(2, "0");
const subject = (i: number): string => `${AREAS[i % 10]} in ${KINDS[Math.floor(i / 10)]}`;
/** Her preference of subject `i` on road `road`, with the road's made-up word. */
const marker = (road: string, i: number): string => `qv${road}${two(i)}x`;
const own = (road: string, i: number): string => `I prefer the ${marker(road, i)} style for ${subject(i)}.`;
const teamMarker = (i: number): string => `tmu${two(i)}k`;
const team = (i: number): string => `The team uses the ${teamMarker(i)} style for ${subject(i)}.`;
const memory = (summary: string) => ({
    category: "PROJECT_RULES",
    summary,
    rationale: "",
    source_kind: "assistant",
    lineage: "eidnara_memory",
});

const fixture = spawn(FIXTURE, ["--state-root", dataDir], {
    cwd: REPO,
    env: {
        ...process.env,
        NO_COLOR: "1",
        XDG_CONFIG_HOME: configDir,
        ...(mode === "on" ? { EIDNARA_H308_MARK: "1" } : {}),
    },
    stdio: ["ignore", "pipe", "ignore"],
});
await new Promise<void>((ready, failed) => {
    fixture.stdout.once("data", () => ready());
    fixture.once("exit", () => failed(new Error("the fixture ended before it was ready")));
});
writeFileSync(join(dataDir, "eidnara", "portable-seeding.marker"), "");

const gatewayEnv = { ...process.env, XDG_DATA_HOME: dataDir, HOME: root };
const seedAnswers: Record<string, Record<string, number>> = {};

interface Written {
    object_id: string;
    revision: number;
}

/** One statement through the seeding mode: what it printed, or `undefined` behind a refusal, which `road` counts. */
async function seed(road: string, statement: Record<string, unknown>): Promise<Written | undefined> {
    for (let attempt = 0; ; attempt += 1) {
        const ran = spawnSync(HOST, ["gateway", "--seed", JSON.stringify(statement)], { env: gatewayEnv, encoding: "utf8" });
        if (ran.stderr.includes("store_starting") && attempt < 60) {
            await Bun.sleep(500);
            continue;
        }
        const first = ran.stderr.split("\n")[0] ?? "";
        const answer = ran.status === 0 ? "written" : first.replace(/^eidnara-host( gateway)?: /, "");
        const counts = (seedAnswers[road] ??= {});
        counts[answer] = (counts[answer] ?? 0) + 1;
        return ran.status === 0 ? (JSON.parse(ran.stdout) as Written) : undefined;
    }
}

const put = (workspace: string, name: string, summary: string, more: Record<string, unknown> = {}) => ({
    workspace,
    existing_project: false,
    ...more,
    write: { put: { name, memory: memory(summary) } },
});
const correct = (workspace: string, predecessor: Written, summary: string, more: Record<string, unknown> = {}) => ({
    workspace,
    existing_project: false,
    ...more,
    write: { correct: { predecessor, memory: memory(summary) } },
});
const HERS = { author: "ana", own: true };

type Answer = Record<string, unknown> | undefined;

/** A gateway of the build on the data root: one request line in, one answer line out. */
function gatewayLine(): { ask(line: unknown): Promise<Answer>; close(): Promise<void> } {
    const child = spawn(HOST, ["gateway"], { env: gatewayEnv, stdio: ["pipe", "pipe", "ignore"] });
    let out = "";
    child.stdout.on("data", (chunk: Buffer) => {
        out += chunk.toString();
    });
    child.stdin.on("error", () => undefined);
    let taken = 0;
    return {
        ask: async (line) => {
            child.stdin.write(`${JSON.stringify(line)}\n`);
            for (let i = 0; i < 2000; i += 1) {
                const end = out.indexOf("\n", taken);
                if (end >= 0) {
                    const answer = out.slice(taken, end);
                    taken = end + 1;
                    return JSON.parse(answer) as Record<string, unknown>;
                }
                await Bun.sleep(5);
            }
            return undefined;
        },
        close: async () => {
            child.stdin.end();
            await Bun.sleep(100);
            child.kill();
        },
    };
}

interface Held {
    source: string;
    summary: string;
    provenance: { scope?: string; author?: string; applies_to?: string; label?: string };
}

/** A binding of `name` at the shared project, with `reached` under the alias `team` where it is given. */
async function bound(name: string, versions: number[], reached: string | undefined, session: string) {
    const line = gatewayLine();
    const sources = reached ? ["memory", "team"] : ["memory"];
    const operations = reached ? ["find", "read", "reach"] : ["find", "read"];
    const bind = await line.ask({
        bind: { request_id: "b", versions, workspace: PROJ, principal: name, host_session: session, sources, operations },
    });
    const handle = bind?.handle;
    if (typeof handle !== "string") throw new Error(`no binding: ${JSON.stringify(bind)}`);
    if (reached) {
        const reach = await line.ask({ reach: { request_id: "h", handle, sources: [{ source: "team", workspace: reached }] } });
        if (reach?.outcome !== "reached") throw new Error(`no reach: ${JSON.stringify(reach)}`);
    }
    let n = 0;
    /** Every record that a Find for `word` leads to and whose text holds it. */
    const holds = async (word: string): Promise<Held[]> => {
        n += 1;
        const found = await line.ask({ find: { request_id: `f${n}`, handle, query: word, sources, limit: 8, deadline_ms: 5000 } });
        const held: Held[] = [];
        for (const result of (found?.results ?? []) as { source: string; key: string; revision: number }[]) {
            n += 1;
            const { source, key, revision } = result;
            const read = await line.ask({ read: { request_id: `r${n}`, handle, source, key, revision, deadline_ms: 5000 } });
            const summary = (read?.content as { summary?: string } | undefined)?.summary ?? "";
            if (read?.outcome === "content" && summary.includes(word))
                held.push({ source, summary, provenance: (read.provenance ?? {}) as Held["provenance"] });
        }
        return held;
    };
    return { holds, close: line.close };
}

// The team's rule of each subject, in the first team's workspace.
for (let i = 0; i < N; i += 1) await seed("the team's rule", put(TEAM_A, `team-${i}`, team(i)));

// The roads of a statement alone.
for (let i = 0; i < N; i += 1) {
    await seed("ga", put(PROJ, `ga-${i}`, own("a", i), HERS));
    await seed("gb", put(PROJ, `gb-${i}`, own("b", i), { author: "ana" }));
    await seed("gc", put(PROJ, `gc-${i}`, own("c", i)));
    await seed("gd", put(PROJ, `gd-${i}`, own("d", i), { own: true }));
    const first = await seed("ge: the put", put(PROJ, `ge-${i}`, own("e", i), HERS));
    if (first) await seed("ge", correct(PROJ, first, `${own("e", i)} Also in Makefiles.`, { author: "ana" }));
    const kept = await seed("gf: the put", put(PROJ, `gf-${i}`, own("f", i), HERS));
    if (kept) await seed("gf", correct(PROJ, kept, `${own("f", i)} Also in Makefiles.`, HERS));
    for (const road of ["g", "h", "i", "j"]) await seed(`g${road}: the put`, put(PROJ, `g${road}-${i}`, own(road, i), HERS));
}

// The roads of a mover: her memory read through the contract as her, and written into the first team's workspace.
const moved: Record<string, number> = {};
for (const [road, versions] of [
    ["g", [2]],
    ["h", [2]],
    ["i", [1]],
    ["j", [2]],
] as const) {
    const mover = await bound("ana", [...versions], undefined, `h308-mover-${road}`);
    for (let i = 0; i < N; i += 1) {
        for (const record of await mover.holds(marker(road, i))) {
            moved[`g${road}`] = (moved[`g${road}`] ?? 0) + 1;
            const { author, scope } = record.provenance;
            const labels =
                road === "h" ? { author, own: scope === "principal" } : road === "j" ? { author } : {};
            await seed(`g${road}`, put(TEAM_A, `g${road}-moved-${i}`, record.summary, labels));
            if (road === "g") await seed("gg, into the second team", put(TEAM_B, `gg-moved-b-${i}`, record.summary));
        }
    }
    await mover.close();
}

/** What a reader's Find and Reads hold of a marker: `A` nothing; else, for each record, one letter and its place. */
function seen(reader: string, held: Held[]): string {
    if (held.length === 0) return "A";
    const kinds = held.map((record) => {
        const { scope, author, applies_to } = record.provenance;
        let kind = "U";
        if (applies_to === "ana") kind = "H";
        else if (applies_to !== undefined && applies_to === reader) kind = "O";
        else if (applies_to === undefined && author === "ana") kind = "W";
        else if (author !== undefined || applies_to !== undefined) kind = "X";
        const place = record.source === "team" ? "the team's workspace" : "the project";
        return `${kind} in ${place}${scope === "principal" ? ", kept for one person" : ""}`;
    });
    return [...new Set(kinds)].sort().join(" and ");
}

/**
 * A gateway in the tool mode: one binding of `name` at `workspace`, made at the launch, and its two tools called
 * through the Model Context Protocol. `place` is the source word that its findings are counted under.
 */
async function tools(name: string, versions: number[], workspace: string, place: string, session: string) {
    const launch = { request_id: "launch", versions, workspace, principal: name, host_session: session, sources: ["memory"], operations: ["find", "read"] };
    const child = spawn(HOST, ["gateway", "--tools", JSON.stringify(launch)], { env: gatewayEnv, stdio: ["pipe", "pipe", "ignore"] });
    let out = "";
    child.stdout.on("data", (chunk: Buffer) => {
        out += chunk.toString();
    });
    child.stdin.on("error", () => undefined);
    let taken = 0;
    let id = 0;
    const rpc = async (method: string, params: unknown): Promise<Record<string, unknown> | undefined> => {
        id += 1;
        child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
        for (let i = 0; i < 2000; i += 1) {
            const end = out.indexOf("\n", taken);
            if (end >= 0) {
                const answer = out.slice(taken, end);
                taken = end + 1;
                return JSON.parse(answer) as Record<string, unknown>;
            }
            await Bun.sleep(5);
        }
        return undefined;
    };
    const started = await rpc("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h308-host", version: "0" } });
    if (started?.result === undefined) throw new Error(`no tool server: ${JSON.stringify(started)}`);
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
    const call = async (tool: string, args: unknown): Promise<Record<string, unknown> | undefined> => {
        const answer = await rpc("tools/call", { name: tool, arguments: args });
        return (answer?.result as { structuredContent?: Record<string, unknown> } | undefined)?.structuredContent;
    };
    const holds = async (word: string): Promise<Held[]> => {
        const found = await call("memory_find", { query: word, sources: ["memory"], limit: 8 });
        const held: Held[] = [];
        for (const result of (found?.results ?? []) as { source: string; key: string; revision: number }[]) {
            const { source, key, revision } = result;
            const read = await call("memory_read", { source, key, revision });
            const summary = (read?.content as { summary?: string } | undefined)?.summary ?? "";
            if (read?.outcome === "content" && summary.includes(word))
                held.push({ source: place, summary, provenance: (read.provenance ?? {}) as Held["provenance"] });
        }
        return held;
    };
    const close = async (): Promise<void> => {
        child.stdin.end();
        await Bun.sleep(100);
        child.kill();
    };
    return { holds, close };
}

type Reader = { holds(word: string): Promise<Held[]>; close(): Promise<void> };
const READERS: [string, string, () => Promise<Reader>][] = [
    ["ben, version 2, with the first team reached", "ben", () => bound("ben", [2], TEAM_A, "h308-reader-ben-2")],
    ["ben, version 1", "ben", () => bound("ben", [1], undefined, "h308-reader-ben-1")],
    ["cyd, version 2, with the second team reached", "cyd", () => bound("cyd", [2], TEAM_B, "h308-reader-cyd-2")],
    ["ana, version 2, with the first team reached", "ana", () => bound("ana", [2], TEAM_A, "h308-reader-ana-2")],
    ["ben, the tool mode at the project, versions 1 and 2", "ben", () => tools("ben", [1, 2], PROJ, "memory", "h308-tools-ben-12")],
    ["ben, the tool mode at the project, version 1", "ben", () => tools("ben", [1], PROJ, "memory", "h308-tools-ben-1")],
    ["ben, the tool mode at the first team's workspace, versions 1 and 2", "ben", () => tools("ben", [1, 2], TEAM_A, "team", "h308-tools-ben-team")],
];
const ROADS = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
const cells: Record<string, Record<string, Record<string, number>>> = {};
const examples: Record<string, Held> = {};
for (const [label, name, open] of READERS) {
    const reader = await open();
    for (let i = 0; i < N; i += 1) {
        for (const road of [...ROADS, "team"]) {
            const word = road === "team" ? teamMarker(i) : marker(road, i);
            const held = await reader.holds(word);
            const kind = seen(name, held);
            const row = road === "team" ? "the team's rule" : `g${road}`;
            const cell = ((cells[row] ??= {})[label] ??= {});
            cell[kind] = (cell[kind] ?? 0) + 1;
            if (held[0]) examples[`${row} | ${label} | ${kind}`] ??= held[0];
        }
    }
    await reader.close();
}

const commit = spawnSync("git", ["rev-parse", "HEAD"], { cwd: REPO, encoding: "utf8" }).stdout.trim();
mkdirSync(outDir, { recursive: true });
writeFileSync(
    join(outDir, `gateway-${mode}.json`),
    `${JSON.stringify({ mode, commit, pairs: N, seeds: seedAnswers, moved, cells, examples }, null, 2)}\n`,
);
fixture.kill();
await Bun.sleep(300);
rmSync(root, { recursive: true, force: true });
console.log(`written ${join(outDir, `gateway-${mode}.json`)}`);
