// Seat h370, after seat h342 (use, usability): a stage that keeps sessions open while the operator types commands in another shell.
// A small HTTP control server over the rig of seats h288/h299/h339 (lib.ts, peer.ts): POST one JSON object {op, ...}.
// Run: bun stage.ts <port>
import { type ChildProcess, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, cpSync, existsSync, mkdirSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { type Lane, OcSession, type PeerRecord, peerDir, peerRecords, personEnv, PiSession, run, S, setCell, waitFor } from "./lib";

type Env = Record<string, string>;
interface LaneState { lane: Lane; env: Env; home: string; root: string; peer: ChildProcess }
const lanes = new Map<string, LaneState>();
const sessions = new Map<string, { kind: "pi" | "oc"; s: PiSession | OcSession; lane: string }>();
const pending = new Map<string, Promise<string>>();
let nextPort = 18700;
const sha = (t: string): string => createHash("sha256").update(t).digest("hex").slice(0, 16);
const journal = `${S}/out/stage-2304.jsonl`;
mkdirSync(`${S}/out`, { recursive: true });
mkdirSync(`${S}/rec2`, { recursive: true });

function makeHome(home: string): void {
    rmSync(home, { recursive: true, force: true });
    mkdirSync(home, { recursive: true });
    cpSync(`${S}/hb2/.config`, `${home}/.config`, { recursive: true, filter: (source) => !source.endsWith("/opencode/node_modules") });
    if (existsSync(`${S}/hb2/.config/opencode/node_modules`)) symlinkSync(`${S}/hb2/.config/opencode/node_modules`, `${home}/.config/opencode/node_modules`);
    mkdirSync(`${home}/.cache`, { recursive: true });
    if (existsSync(`${S}/hb2/.cache/opencode`)) cpSync(`${S}/hb2/.cache/opencode`, `${home}/.cache/opencode`, { recursive: true });
    cpSync(`${S}/hb2/.pi`, `${home}/.pi`, { recursive: true });
    rmSync(`${home}/.pi/agent/sessions`, { recursive: true, force: true });
}

async function makeLane(name: string, home: string, root: string): Promise<LaneState> {
    const held = lanes.get(name);
    if (held) {
        held.env = personEnv(held.lane, root, home);
        held.home = home;
        held.root = root;
        return held;
    }
    const lane: Lane = { name, port: nextPort++ };
    rmSync(peerDir(lane), { recursive: true, force: true });
    mkdirSync(peerDir(lane), { recursive: true });
    const peer = spawn("/usr/bin/bun", [`${S}/rig/peer.ts`, peerDir(lane), String(lane.port)], { stdio: "ignore" });
    if (!(await waitFor(() => existsSync(`${peerDir(lane)}/ready`), 30_000))) throw new Error(`the peer of ${name} did not come up`);
    const state: LaneState = { lane, env: personEnv(lane, root, home), home, root, peer };
    lanes.set(name, state);
    return state;
}

const texts = (r: PeerRecord): { system: string; talk: string; tools: string; lastUser: string } => {
    const system = (r.body?.system ?? []).map((b) => b.text ?? "").join("\n");
    let talk = "";
    let tools = "";
    let lastUser = "";
    for (const m of r.body?.messages ?? []) {
        let own = "";
        for (const b of m.content ?? []) {
            if (typeof b.text === "string") {
                talk += `${b.text}\n`;
                own += `${b.text}\n`;
            }
            const result = b.toolResult as { content?: Array<{ text?: string; json?: unknown }> } | undefined;
            if (result) tools += `${(result.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")}\n`;
        }
        if (m.role === "user" && own) lastUser = own;
    }
    return { system, talk, tools, lastUser };
};
const BLOCK = /<project-memory>[ \t]*\n[\s\S]*?<\/project-memory>/m;

function need<T>(v: T | undefined, what: string): T {
    if (v === undefined) throw new Error(`no ${what}`);
    return v;
}

async function act(q: Record<string, unknown>): Promise<unknown> {
    const op = String(q.op);
    const laneOf = (): LaneState => need(lanes.get(String(q.lane)), `lane ${String(q.lane)}`);
    const sess = () => need(sessions.get(String(q.label)), `session ${String(q.label)}`);
    switch (op) {
        case "home":
            makeHome(String(q.home));
            return { home: q.home };
        case "lane": {
            const made = await makeLane(String(q.name), String(q.home), String(q.root));
            return { name: q.name, port: made.lane.port, env: made.env };
        }
        case "cell":
            setCell(laneOf().lane, String(q.cell));
            return { ok: true };
        case "hold": {
            const file = `${peerDir(laneOf().lane)}/hold-${String(q.kind)}`;
            if (q.on) writeFileSync(file, "");
            else if (existsSync(file)) unlinkSync(file);
            return { held: Boolean(q.on) };
        }
        case "pi": {
            const l = laneOf();
            setCell(l.lane, String(q.cell ?? q.label));
            const s = await PiSession.open(String(q.place), l.env, `${S}/rec2/${String(q.label)}.jsonl`, String(q.extra ?? ""));
            sessions.set(String(q.label), { kind: "pi", s, lane: String(q.lane) });
            return { opened: q.label, told: s.told };
        }
        case "oc": {
            const l = laneOf();
            setCell(l.lane, String(q.cell ?? q.label));
            const s = await OcSession.open(String(q.place), l.env, `${S}/rec2/${String(q.label)}.jsonl`, q.session ? String(q.session) : undefined);
            sessions.set(String(q.label), { kind: "oc", s, lane: String(q.lane) });
            return { opened: q.label, id: s.id };
        }
        case "say": {
            const { s } = sess();
            const p = s.prompt(String(q.text), Number(q.timeoutMs ?? 180_000)).catch((e: unknown) => `THREW: ${String(e instanceof Error ? e.message : e).slice(0, 600)}`);
            if (q.wait === false) {
                pending.set(String(q.label), p);
                return { started: true };
            }
            return { reply: await p };
        }
        case "result": {
            const p = need(pending.get(String(q.label)), `pending ${String(q.label)}`);
            pending.delete(String(q.label));
            return { reply: await p };
        }
        case "cmd": {
            const { kind, s } = sess();
            if (kind === "pi") return { answer: await (s as PiSession).command(String(q.text), Number(q.quietMs ?? 4000)) };
            return { answer: await (s as OcSession).command(String(q.name), String(q.args ?? "")) };
        }
        case "told":
            return { told: sess().s.told };
        case "stderr":
            return { stderr: sess().s.stderr.slice(-3000) };
        case "new": {
            const { kind, s } = sess();
            return { made: kind === "pi" ? await (s as PiSession).newSession() : await (s as OcSession).newSession() };
        }
        case "quit": {
            const { s } = sess();
            await s.quit();
            sessions.delete(String(q.label));
            return { quit: q.label };
        }
        case "kill": {
            sess().s.kill();
            sessions.delete(String(q.label));
            return { killed: q.label };
        }
        case "reqs": {
            const records = peerRecords(laneOf().lane, String(q.cell));
            return records.map((r, i) => {
                const t = texts(r);
                const block = BLOCK.exec(`${t.talk}\n${t.system}`)?.[0] ?? "";
                return { i, at: r.at.slice(11, 23), caller: r.caller, block: block ? `${sha(block)}/${block.length}` : "-", last: t.lastUser.replace(BLOCK, "<block>").trim().slice(-200), reply: (r.reply?.text ?? JSON.stringify(r.reply ?? "")).slice(0, 160) };
            });
        }
        case "block": {
            const records = peerRecords(laneOf().lane, String(q.cell)).filter((r) => r.caller === "conversation");
            const r = records[Number(q.i ?? 0)];
            if (!r) return { block: null, requests: records.length };
            const t = texts(r);
            const block = BLOCK.exec(`${t.talk}\n${t.system}`)?.[0] ?? "";
            if (q.save) writeFileSync(String(q.save), block);
            return { block, sha: block ? sha(block) : "-", bytes: block.length };
        }
        case "grep": {
            // every request of a label that holds the needle anywhere in what the model was sent
            const records = peerRecords(laneOf().lane, String(q.cell));
            return records.map((r, i) => ({ i, caller: r.caller, holds: JSON.stringify(r.body ?? {}).includes(String(q.needle)) })).filter((r) => r.holds);
        }
        case "sh": {
            const l = laneOf();
            const argv = q.argv as string[];
            const done = run(argv[0] as string, argv.slice(1), l.env, String(q.cwd ?? `${S}/i`), Number(q.timeoutMs ?? 120_000));
            return done;
        }
        case "env":
            return laneOf().env;
        case "list":
            return { lanes: [...lanes.keys()], sessions: [...sessions.entries()].map(([k, v]) => `${k}:${v.kind}@${v.lane}`), pending: [...pending.keys()] };
        case "end": {
            for (const [, v] of sessions) await v.s.quit().catch(() => undefined);
            for (const [, l] of lanes) l.peer.kill("SIGTERM");
            setTimeout(() => process.exit(0), 300);
            return { ended: true };
        }
        default:
            throw new Error(`no op ${op}`);
    }
}

const port = Number(process.argv[2] ?? 18501);
Bun.serve({
    port,
    hostname: "127.0.0.1",
    idleTimeout: 255,
    async fetch(req) {
        const raw = await req.text();
        let q: Record<string, unknown> = {};
        let out: unknown;
        const t0 = Date.now();
        try {
            q = JSON.parse(raw) as Record<string, unknown>;
            out = await act(q);
        } catch (error) {
            out = { error: String(error instanceof Error ? error.message : error).slice(0, 2000) };
        }
        appendFileSync(journal, `${JSON.stringify({ at: new Date().toISOString().slice(11, 19), ms: Date.now() - t0, q, out })}\n`);
        return new Response(`${JSON.stringify(out, null, 1)}\n`, { headers: { "content-type": "application/json" } });
    },
});
writeFileSync(`${S}/stage2.ready`, `port ${port} pid ${process.pid}\n`);
console.log(`stage ready on ${port}`);
