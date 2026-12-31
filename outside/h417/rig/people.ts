// Seat h339: the people of the isolation set's stories. A person is a home directory with a user configuration of
// their own (which names them, or not), a scripted model behind a proxy of their own, and a data root that they share
// with others or have for themselves. After the rigs of seats h288 and h299.
import { type ChildProcess, spawn } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { type Env } from "./gw";
import { type Lane, OcSession, type PeerRecord, peerDir, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";

export interface Person {
    name: string;
    principal: string | null;
    home: string;
    lane: Lane;
    root: string;
    env: Env;
}

const peers = new Map<string, ChildProcess>();
/** Every session of the playing with what it told its person. */
export const SESSIONS: Array<{ label: string; told: string[] }> = [];
let nextPort = Number(process.env.H339_PORT0 ?? 18400);

export function rootDir(name: string): string {
    const dir = `${S}/d/${name}`;
    mkdirSync(dir, { recursive: true, mode: 0o700 });
    return dir;
}

export function writeUserFile(home: string, principal: string | null, more: Record<string, unknown> = {}): void {
    const file: Record<string, unknown> = {
        $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
        history_summarizer: { model: "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },
        memory: { pasted_text: { enabled: false } },
        context_researcher: { disable: true },
        ...(principal === null ? {} : { principal }),
        ...more,
    };
    mkdirSync(`${home}/.config/eidnara`, { recursive: true });
    writeFileSync(`${home}/.config/eidnara/eidnara.jsonc`, `${JSON.stringify(file, null, 2)}\n`);
}

/** A person: `id` names the home and the peer, `principal` is what their user file says (null: no name). */
export async function person(id: string, principal: string | null, root: string, more: Record<string, unknown> = {}): Promise<Person> {
    const home = `${S}/h-${id}`;
    const lane: Lane = { name: id, port: nextPort++ };
    rmSync(home, { recursive: true, force: true });
    mkdirSync(home, { recursive: true });
    cpSync(`${S}/hb/.config`, `${home}/.config`, { recursive: true, filter: (source) => !source.endsWith("/opencode/node_modules") });
    symlinkSync(`${S}/hb/.config/opencode/node_modules`, `${home}/.config/opencode/node_modules`);
    mkdirSync(`${home}/.cache`, { recursive: true });
    cpSync(`${S}/hb/.cache/opencode`, `${home}/.cache/opencode`, { recursive: true });
    cpSync(`${S}/hb/.pi`, `${home}/.pi`, { recursive: true });
    rmSync(`${home}/.pi/agent/sessions`, { recursive: true, force: true });
    writeUserFile(home, principal, more);
    rmSync(peerDir(lane), { recursive: true, force: true });
    mkdirSync(peerDir(lane), { recursive: true });
    const peer = spawn("/usr/bin/bun", [`${S}/rig/peer.ts`, peerDir(lane), String(lane.port)], { stdio: "ignore" });
    peers.set(id, peer);
    if (!(await waitFor(() => existsSync(`${peerDir(lane)}/ready`), 30_000))) throw new Error(`the peer of ${id} did not come up`);
    return { name: id, principal, home, lane, root, env: personEnv(lane, root, home) };
}

/** The same person at another data root. */
export function at(p: Person, root: string): Person {
    return { ...p, root, env: personEnv(p.lane, root, p.home) };
}

export function endPeers(): void {
    for (const [, peer] of peers) peer.kill("SIGTERM");
    peers.clear();
}

/** A checkout: a Git repository with one commit at `dir`. */
export function checkout(dir: string, env: Env): string {
    mkdirSync(dir, { recursive: true });
    if (!existsSync(`${dir}/.git`)) run("bash", ["-c", "git init -q -b main . && echo '# walk' > README.md && git add -A && git -c user.name=h339 -c user.email=h339@example.invalid commit -qm first"], env, dir);
    return dir;
}

const texts = (r: PeerRecord): { system: string; talk: string; tools: string } => {
    const system = (r.body?.system ?? []).map((b) => b.text ?? "").join("\n");
    let talk = "";
    let tools = "";
    for (const m of r.body?.messages ?? [])
        for (const b of m.content ?? []) {
            if (typeof b.text === "string") talk += `${b.text}\n`;
            const result = b.toolResult as { content?: Array<{ text?: string; json?: unknown }> } | undefined;
            if (result) tools += `${(result.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")}\n`;
        }
    return { system, talk, tools };
};

/** Every byte of text that the person's model was sent under a label: system, talk and tool results of each request. */
export function sentTo(p: Person, label: string, caller = "conversation"): string {
    return peerRecords(p.lane, label)
        .filter((r) => caller === "*" || r.caller === caller)
        .map((r) => {
            const t = texts(r);
            return `${t.system}\n${t.talk}\n${t.tools}`;
        })
        .join("\n=====\n");
}

/** The memory block of the first conversation request under a label, or "" where the request had none. */
export function blockOf(p: Person, label: string): string {
    const first = peerRecords(p.lane, label).find((r) => r.caller === "conversation");
    if (!first) return "(no request)";
    const t = texts(first);
    return /<project-memory>[ \t]*\n[\s\S]*?<\/project-memory>/m.exec(`${t.talk}\n${t.system}`)?.[0] ?? "";
}

/** What the daemon's own model calls that reached this person's peer held, by caller. */
export function daemonCalls(p: Person, label: string): Array<{ caller: string; text: string; reply: string }> {
    return peerRecords(p.lane, label)
        .filter((r) => r.caller !== "conversation" && r.caller !== "title")
        .map((r) => ({ caller: r.caller, text: JSON.stringify(r.body?.messages ?? []), reply: r.reply?.text ?? "" }));
}

export async function pi(p: Person, place: string, label: string, extra = ""): Promise<PiSession> {
    setCell(p.lane, label);
    mkdirSync(`${S}/rec`, { recursive: true });
    const session = await PiSession.open(place, p.env, `${S}/rec/${label}.jsonl`, extra);
    SESSIONS.push({ label, told: session.told });
    return session;
}

export async function oc(p: Person, place: string, label: string, session?: string): Promise<OcSession> {
    setCell(p.lane, label);
    mkdirSync(`${S}/rec`, { recursive: true });
    const opened = await OcSession.open(place, p.env, `${S}/rec/${label}.jsonl`, session);
    SESSIONS.push({ label, told: opened.told });
    return opened;
}

/** Waits until some peer of `people` has answered a capture that holds `mark`. */
export async function captured(people: Person[], mark: string, timeoutMs = 40_000): Promise<boolean> {
    const holds = (): boolean =>
        people.some((p) => {
            const dir = `${peerDir(p.lane)}/logs`;
            if (!existsSync(dir)) return false;
            const done = Bun.spawnSync(["grep", "-l", "-r", "--include=*.jsonl", `"caller":"memory_capture"`, dir]);
            return done.stdout
                .toString()
                .split("\n")
                .filter(Boolean)
                .some((file) => readFileSync(file, "utf8").split("\n").some((l) => l.includes('"caller":"memory_capture"') && (JSON.parse(l) as PeerRecord).reply?.text?.includes(mark)));
        });
    const ok = await waitFor(holds, timeoutMs, 500);
    if (ok) await sleep(1500);
    return ok;
}

export { sleep, waitFor, run, S };
