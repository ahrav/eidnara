// Seat h570's shared parts, on seat h525's lib.ts (its corpus, its remote with a state at any instant, its gateway
// child and its model of the build's terms): the seat's paths, the remote's position, the mark, and the hand-in.
import { readFileSync } from "node:fs";

export const HOME = "/home/tsw/research/outside";
export const SCRATCH = readFileSync(`${HOME}/scratch-path`, "utf8").trim();
export const WORKSPACE = process.env.H570_WORKSPACE ?? "ws-h570";
export const ENV = { PATH: "/usr/bin:/bin", HOME: `${SCRATCH}/home`, XDG_CONFIG_HOME: `${SCRATCH}/cfg`, XDG_DATA_HOME: process.env.H570_DATA ?? `${SCRATCH}/d1` };
export const T1 = Date.parse("2027-01-01T00:00:00Z") / 1000;

export type Memory = { name: string; summary: string; rationale: string };
export type Rec = { key: string; number: number; title: string; merged_at: number; commits: { at: number; subject: string }[] };
export type Question = { id: string; family: string; from: string; query: string };
export const memories: Memory[] = JSON.parse(readFileSync(`${HOME}/corpus/memories.json`, "utf8"));
export const records: Rec[] = JSON.parse(readFileSync(`${HOME}/corpus/records.json`, "utf8"));
export const questions: Question[] = JSON.parse(readFileSync(`${HOME}/corpus/queries.json`, "utf8"));

// The remote at an instant (seconds). A record exists from its first commit on and is `open` until its merge.
export const openedAt = (record: Rec) => (record.commits.length > 0 ? Math.min(record.commits[0].at, record.merged_at) : record.merged_at);
export type Copy = { key: string; number: number; revision: number; meta: string[]; content: string };
// What the remote holds of `record` at `instant`, or null where the record is not there yet. `meta` is what a host may
// hand in as a reference's fields (the title and the state, no content); `content` is the subjects of the commits made
// by then, which a live candidate carries beside them.
export function copyAt(record: Rec, instant: number): Copy | null {
    if (openedAt(record) > instant) return null;
    const made = record.commits.filter((one) => one.at <= instant);
    const merged = record.merged_at <= instant;
    let content = "";
    for (const one of made) {
        if (content.length + 1 + one.subject.length > 3500) break;
        content += content.length > 0 ? `\n${one.subject}` : one.subject;
    }
    return { key: record.key, number: record.number, revision: 1 + made.length + (merged ? 1 : 0), meta: [record.title, `state: ${merged ? "merged" : "open"}`], content };
}
export const liveFields = (copy: Copy) => (copy.content.length > 0 ? [...copy.meta, copy.content] : copy.meta);

// The remote's position at an instant, as a tracker's change feed numbers it for a host that keeps titles and states:
// one step for each record that came to be and one for each merge, by then. Two instants with one position hold the
// same titles and states, so an index handed in at the one is level at the other.
export function position(instant: number): number {
    let steps = 0;
    for (const record of records) {
        if (openedAt(record) <= instant) steps += 1;
        if (openedAt(record) <= instant && record.merged_at <= instant) steps += 1;
    }
    return steps;
}
// The mark: one reference of the host's own whose key is one word that no record and no question holds, whose `revision` is the remote's position at
// the last hand-in that was settled, and whose one field is that word.
export const MARK_KEY = "zqlevelmarkh570";
export const MARK_WORD = "zqlevelmarkh570";

// The terms of this build for an ASCII query, and a record's count of them (seat h495's terms.ts).
export const OMITTED = new Set("an and are as at be but by for if in into is it no not of on or such that the their then there these they this to was will with".split(" "));
export function refTerms(query: string): string[] {
    const all: string[] = [];
    for (const piece of query.toLowerCase().split(/[^a-z0-9_]+/)) if (piece.length >= 2 && !all.includes(piece)) all.push(piece);
    return all;
}
export function docTerms(query: string): string[] {
    const all = refTerms(query);
    const kept = all.filter((term) => !OMITTED.has(term));
    return kept.length === 0 || kept.join(" ").length > 4096 ? all : kept;
}
export function count(fields: string[], terms: string[]): number {
    const lowered = fields.map((field) => field.toLowerCase());
    let held = 0;
    for (const term of terms) if (lowered.some((field) => field.includes(term))) held += 1;
    return held;
}

// One gateway as a child: a line out, a line back.
export class Gateway {
    child: ReturnType<typeof Bun.spawn>;
    errors: Promise<string>;
    private pending = "";
    private reader: ReadableStreamDefaultReader<Uint8Array>;
    private decoder = new TextDecoder();
    constructor(program: string, extra: Record<string, string> = {}, args: string[] = []) {
        this.child = Bun.spawn([program, "gateway", ...args], { env: { ...ENV, ...extra }, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
        this.errors = new Response(this.child.stderr as ReadableStream).text();
        this.reader = (this.child.stdout as ReadableStream<Uint8Array>).getReader();
    }
    private async line(): Promise<string> {
        for (;;) {
            const at = this.pending.indexOf("\n");
            if (at >= 0) {
                const line = this.pending.slice(0, at);
                this.pending = this.pending.slice(at + 1);
                return line;
            }
            const got = await this.reader.read();
            if (got.done) throw new Error(`the gateway's output ended; pending ${this.pending.length} bytes`);
            this.pending += this.decoder.decode(got.value, { stream: true });
        }
    }
    // Sends one line and gives its answer as text and the milliseconds between the two.
    async raw(line: string): Promise<[string, number]> {
        const sent = performance.now();
        (this.child.stdin as any).write(line);
        await (this.child.stdin as any).flush();
        const got = await this.line();
        return [got, performance.now() - sent];
    }
    async send(request: unknown): Promise<[any, number]> {
        const [got, ms] = await this.raw(`${JSON.stringify(request)}\n`);
        return [JSON.parse(got), ms];
    }
    async bind(principal: string, session: string, sources: string[], operations: string[], versions = [2]): Promise<any> {
        const [bound] = await this.send({ bind: { request_id: "b1", versions, workspace: WORKSPACE, principal, host_session: session, sources, operations } });
        if (typeof bound.handle !== "string") throw new Error(`no binding: ${JSON.stringify(bound)}`);
        return bound;
    }
    async end(): Promise<string> {
        (this.child.stdin as any).end();
        await this.child.exited;
        return this.errors;
    }
}
