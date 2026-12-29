// Seat h258: what the week and the acts behind each move share (after seat h253's week.ts and followup.ts).
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { homeOf, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";

export const short = (t: string, n = 1500): string => (t.length > n ? `${t.slice(0, n)} [cut at ${n} of ${t.length}]` : t);

export interface Open {
    told: string[];
    ref: string;
    stderr(): string;
    prompt(t: string): Promise<string>;
    command(t: string): Promise<string>;
    compact(): Promise<string>;
    quit(): Promise<void>;
}

export class Walk {
    readonly harness: "pi" | "opencode";
    readonly env: Record<string, string>;
    readonly home: string;
    readonly repo: string;
    readonly rec: string;
    readonly out: Record<string, unknown>;
    readonly steps: Array<Record<string, unknown>> = [];

    constructor(readonly person: string, readonly file: string, head: Record<string, unknown>) {
        this.harness = person.startsWith("p") ? "pi" : "opencode";
        this.env = personEnv(person);
        this.home = homeOf(person);
        this.repo = `${this.home}/work/shop`;
        this.rec = `${S}/out/rec/${person}`;
        mkdirSync(this.rec, { recursive: true });
        this.out = { person, harness: this.harness, ...head, began: new Date().toISOString(), steps: this.steps };
    }

    save(): void {
        writeFileSync(this.file, JSON.stringify(this.out, null, 1));
    }
    note(step: string, more: Record<string, unknown> = {}): void {
        this.steps.push({ step, at: now(), ...more });
        this.save();
    }
    sh(step: string, line: string, timeoutMs = 240_000, extraEnv: Record<string, string> = {}): { status: number | null; out: string } {
        const done = run("bash", ["-c", line], { ...this.env, ...extraEnv }, existsSync(this.repo) ? this.repo : this.home, timeoutMs);
        this.note(step, { typed: line, exit: done.status, said: short(done.out.replace(/\n\s*│\s*(?=\n)/g, ""), 6000) });
        return done;
    }

    async open(label: string, session?: string): Promise<Open> {
        setCell(this.person, label);
        if (this.harness === "pi") {
            const pi = await PiSession.open(this.repo, this.env, `${this.rec}/${label}.jsonl`, session ? `--session ${session}` : "");
            const state = (await pi.rpc("get_state")) as { data?: { sessionFile?: string } };
            return { told: pi.told, ref: state.data?.sessionFile ?? "", stderr: () => pi.stderr, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), compact: async () => JSON.stringify(await pi.rpc("compact", {}, 180_000)).slice(0, 2500), quit: () => pi.quit() };
        }
        const oc = await OcSession.open(this.repo, this.env, `${this.rec}/${label}.jsonl`, session);
        return {
            told: oc.told,
            ref: oc.id,
            stderr: () => oc.stderr,
            prompt: (t) => oc.prompt(t),
            command: (t) => {
                const [name, ...rest] = t.replace(/^\//, "").split(" ");
                return oc.command(name as string, rest.join(" "));
            },
            compact: () => oc.compact(),
            quit: () => oc.quit(),
        };
    }

    static requestOf(r: PeerRecord): Record<string, unknown> {
        return { caller: r.caller, bytes: r.bytes, messages: r.messages, marks: r.marks, eidnaraTools: (r.toolNames ?? []).filter((n) => /eidnara|todowrite/.test(n)).join(","), tools: (r.toolNames ?? []).length, agent: r.agent, reply: short(r.reply?.kind === "tool" ? `tool ${r.reply.name}` : (r.reply?.text ?? ""), 160) };
    }
    static callers(records: PeerRecord[]): Record<string, number> {
        const by: Record<string, number> = {};
        for (const r of records) by[r.caller] = (by[r.caller] ?? 0) + 1;
        return by;
    }

    /** One typed message; what the model was sent for it, what else the product asked the model, what the person was told unasked. */
    async typed(s: Open, label: string, step: string, line: string, settleMs = 1200): Promise<string> {
        const from = peerRecords(this.person, label).length;
        const toldFrom = s.told.length;
        let answer: string;
        try {
            answer = await s.prompt(line);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 900)}`;
        }
        await sleep(settleMs);
        const all = peerRecords(this.person, label).slice(from);
        const talk = ["conversation", "refused-too-long", "harness_compaction"];
        this.note(step, { typed: short(line, 300), answered: short(answer, 700), modelWasSent: all.filter((r) => talk.includes(r.caller)).map(Walk.requestOf), otherCalls: Walk.callers(all.filter((r) => !talk.includes(r.caller))), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 900)) });
        return answer;
    }

    async command(s: Open, step: string, line: string): Promise<string> {
        let said: string;
        try {
            said = await s.command(line);
        } catch (error) {
            said = `NO ANSWER: ${String(error).slice(0, 600)}`;
        }
        this.note(step, { typed: line, said: short(said, 7000) });
        return said;
    }

    /** Waits until the extractor has named a memory that holds each of `words`, in any of the cells `labels`. */
    async captured(labels: string[], words: string[], timeoutMs = 150_000): Promise<number> {
        const have = (): number => {
            const text = labels.flatMap((l) => peerRecords(this.person, l)).filter((r) => r.caller === "memory_capture").map((r) => r.reply?.text ?? "").join("\n");
            return words.filter((w) => new RegExp(`"content":"[^"]*${w}`).test(text)).length;
        };
        await waitFor(() => have() === words.length, timeoutMs, 500);
        await sleep(2500);
        this.note(`wait: the extractor named ${words.join(", ")}`, { extractorNamed: have(), of: words.length });
        return have();
    }
}
