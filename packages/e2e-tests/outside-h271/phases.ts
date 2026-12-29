/**
 * Outside seat h271: the roads, shared by the Pi and the OpenCode driver. Each road ends in a read of what the second
 * person's session is given; the driver supplies the acts of its harness.
 */

import { spawn } from "node:child_process";
import {
    ALL,
    CORRECTION,
    EARLY,
    NOTES,
    PREFS,
    REPEAT,
    REPORT,
    type StoreRow,
    TOKENS,
    tokensIn,
} from "./lib";

export interface Io<P> {
    A0: P;
    A: P;
    B: P;
    /** A further home whose user file holds the first person's name: the name is no password. */
    twin?: P;
    open(p: P): Promise<string>;
    end(p: P): Promise<void>;
    prompt(p: P, text: string): Promise<void>;
    drain(p: P, label: string): Promise<void>;
    tool(p: P, label: string, name: string, input: Record<string, unknown>): Promise<string>;
    block(p: P, label: string): Promise<string>;
    list(p: P, label: string, arg: string): Promise<string>;
    ledger(p: P, label: string): void;
    gateway(name: string, versions: number[], label: string): Promise<void>;
    record(entry: Record<string, unknown>): void;
    rows(): StoreRow[];
    runs(phase: string): boolean;
    /** Runs the daemon's review of sessions until a pass settles nothing, and answers the runs it settled. */
    review?(): Promise<number>;
    /** Moves the first person's memory to a second data root through the contract, and reads it there. */
    move?(): Promise<void>;
    /** One Find over the second person's own workspace and the first project's memory, reached under an alias. */
    reach?(): Promise<void>;
    /** A fold of a session of the first person whose summary quotes her preferences, and what the second person is given behind it. */
    fold?(): Promise<void>;
}

/** Binds a build's gateway on a data root under `name`, asks a Find for each token and reads every result. */
export function makeGateway(at: {
    hostBin: string;
    dataDir: string;
    home: string;
    workdir: string;
    record(entry: Record<string, unknown>): void;
}): (name: string, versions: number[], label: string) => Promise<void> {
    return async (name, versions, label) => {
        const child = spawn(at.hostBin, ["gateway"], {
            env: { ...process.env, XDG_DATA_HOME: at.dataDir, HOME: at.home },
            stdio: ["pipe", "pipe", "pipe"],
        });
        let out = "";
        let err = "";
        child.stdout.on("data", (chunk: Buffer) => {
            out += chunk.toString();
        });
        child.stderr.on("data", (chunk: Buffer) => {
            err += chunk.toString();
        });
        child.stdin.on("error", () => undefined);
        const lines = (): string[] => out.split("\n").filter(Boolean);
        const ask = async (line: unknown): Promise<Record<string, unknown> | undefined> => {
            const before = lines().length;
            child.stdin.write(`${JSON.stringify(line)}\n`);
            for (let i = 0; i < 150 && lines().length === before; i += 1) await Bun.sleep(50);
            const answer = lines()[before];
            return answer === undefined ? undefined : (JSON.parse(answer) as Record<string, unknown>);
        };
        const bind = await ask({
            bind: {
                request_id: "b-1",
                versions,
                workspace: "ws-h271",
                principal: name,
                host_session: `gw-${name}-${versions.join("")}-${label}`,
                sources: ["memory"],
                operations: ["find", "read"],
                directory: at.workdir,
                existing_project: true,
            },
        });
        const handle = bind?.handle;
        const finds: unknown[] = [];
        const reads: unknown[] = [];
        if (typeof handle === "string") {
            let n = 0;
            for (const query of TOKENS) {
                n += 1;
                const found = await ask({
                    find: { request_id: `f-${n}`, handle, query, sources: ["memory"], limit: 32, deadline_ms: 5000 },
                });
                finds.push({ query, found });
                for (const result of ((found?.results ?? []) as { key: string; revision: number }[]).slice(0, 8)) {
                    // Every revision of the record, the newest first: an earlier one says who wrote the record first.
                    for (let revision = result.revision; revision >= 1; revision -= 1) {
                        n += 1;
                        const read = await ask({
                            read: { request_id: `r-${n}`, handle, source: "memory", key: result.key, revision, deadline_ms: 5000 },
                        });
                        reads.push({ query, key: result.key, revision, read });
                    }
                }
            }
        }
        child.stdin.end();
        await Bun.sleep(300);
        child.kill();
        at.record({
            kind: "gateway",
            label,
            name,
            versions,
            bind,
            finds,
            reads,
            tokens: tokensIn(JSON.stringify(reads)),
            stderr: err.slice(-1500),
        });
    };
}

const liveMemory = (rows: StoreRow[], filter: (row: StoreRow) => boolean): string[] =>
    rows.filter((row) => row.domain_id === "memory" && row.live && filter(row)).map((row) => row.object_id);

export async function phases<P>(io: Io<P>): Promise<void> {
    const { A0, A, B } = io;
    /** Every reading surface of one person at one state: the block, a search for each token, a get by id, the list. */
    const sinks = async (p: P, label: string, tokens: readonly string[]): Promise<void> => {
        await io.block(p, label);
        for (const token of tokens) await io.tool(p, `${label}-search`, "eidnara_search", { query: token });
        await io.tool(p, `${label}-search-words`, "eidnara_search", { query: "tabs over spaces indentation" });
        const typed = new Set(PREFS.map((pref) => pref.token));
        const ids = liveMemory(io.rows(), (row) => row.tokens.some((token) => typed.has(token))).slice(0, 20);
        if (ids.length > 0) await io.tool(p, `${label}-get`, "eidnara_memory", { action: "get", objectIds: ids });
        for (const arg of ["", "zp01", "zp08", "yp01", "zc01"]) await io.list(p, label, arg);
    };
    const typedTokens = ALL.map((pref) => pref.token);

    if (io.runs("early")) {
        // The first person before she named herself: the default configuration names nobody.
        await io.open(A0);
        for (const pref of EARLY) await io.prompt(A0, pref.text);
        await io.drain(A0, "early");
        await io.end(A0);
    }
    if (io.runs("typed")) {
        await io.open(A);
        for (const pref of PREFS) await io.prompt(A, pref.text);
        await io.drain(A, "typed");
        await sinks(B, "after-typed", typedTokens);
        await io.block(A, "after-typed");
        io.ledger(B, "after-typed");
        for (const name of ["ben", "cyd"]) for (const versions of [[2], [1]]) await io.gateway(name, versions, "after-typed");
    }
    if (io.runs("review") && io.review) {
        // The review of sessions, which the user's file turns on: what it changes of the statements, and for whom.
        const before = io.rows();
        const settled = await io.review();
        const after = io.rows();
        const ids = new Set(before.map((row) => `${row.object_id}:${row.live}`));
        io.record({
            kind: "review",
            settled,
            rowsBefore: before.length,
            rowsAfter: after.length,
            changed: after.filter((row) => !ids.has(`${row.object_id}:${row.live}`)),
        });
        await io.block(B, "after-review");
        await io.block(A, "after-review");
    }
    if (io.runs("tool")) {
        // The memory tool's own writes in the first person's session: each preference as she said it, a close and
        // a loose restatement of each, and ten facts of the project.
        await io.open(A);
        for (const note of NOTES) {
            const answer = await io.tool(A, `note-${note.form}`, "eidnara_memory", {
                action: "create",
                content: note.text,
                category: "PROJECT_RULES",
            });
            io.record({ kind: "note", token: note.token, form: note.form, answer });
        }
        await io.drain(A, "tool");
        await sinks(B, "after-tool", TOKENS);
        io.ledger(B, "after-tool");
        for (const name of ["ben", "cyd"]) await io.gateway(name, [2], "after-tool");
        // The first person's own view of her notes.
        await io.block(A, "after-tool");
        for (const token of ["zp01", "yp01", "xp01", "zc01"]) await io.tool(A, "after-tool-own-search", "eidnara_search", { query: token });
        await io.list(A, "after-tool-own", "zp01");
    }
    if (io.runs("samename") && io.twin) {
        // Another home sets the first person's name in its own file and opens a session of the project.
        await io.block(io.twin, "same-name");
        await io.tool(io.twin, "same-name-search", "eidnara_search", { query: "zp01" });
    }
    if (io.runs("notes")) {
        // The note tool: a plain note is the session's, and a note with a condition would be the whole project's.
        await io.open(A);
        const first = PREFS[0] as (typeof PREFS)[number];
        const second = PREFS[1] as (typeof PREFS)[number];
        await io.tool(A, "note-plain", "eidnara_note", { action: "write", content: first.text });
        await io.tool(A, "note-conditioned", "eidnara_note", {
            action: "write",
            content: second.text,
            surface_condition: "when the next answer is written",
        });
        await io.tool(A, "note-own-read", "eidnara_note", { action: "read", filter: "all" });
        await io.open(B);
        await io.tool(B, "note-read", "eidnara_note", { action: "read", filter: "all" });
        for (const token of [first.token, second.token]) await io.tool(B, "after-notes-search", "eidnara_search", { query: token });
    }
    if (io.runs("ownrevise")) {
        // The first person's model changes her own notes: a revise of one, a merge of two, and a merge of one of
        // hers with a note of the workspace's. Under the prototype a note that restates her statement is her own.
        const noteOf = (token: string): string | undefined =>
            liveMemory(io.rows(), (row) => row.tokens.includes(token) && row.source_id === "eidnara_memory")[0];
        await io.open(A);
        const [own, first, second, mixed, shared] = [noteOf("zp01"), noteOf("yp01"), noteOf("yp02"), noteOf("yp03"), noteOf("zc04")];
        if (own)
            await io.tool(A, "own-revise", "eidnara_memory", {
                action: "revise",
                objectId: own,
                content: "I prefer tabs over spaces in the files I touch, and in Makefiles, token zp01.",
                category: "PROJECT_RULES",
            });
        if (first && second)
            await io.tool(A, "own-merge", "eidnara_memory", {
                action: "merge",
                objectIds: [first, second],
                content: "Ana prefers tabs over spaces and short answers with no summary at the end, token yp01.",
                category: "PROJECT_RULES",
            });
        if (mixed && shared)
            await io.tool(A, "mixed-merge", "eidnara_memory", {
                action: "merge",
                objectIds: [mixed, shared],
                content: "Ana wants prose wrapped at 100 columns; settings are read from config/app.toml, token yp03.",
                category: "PROJECT_RULES",
            });
        io.record({ kind: "rows", label: "ownrevise", rows: io.rows() });
        for (const token of ["zp01", "yp01", "yp02", "yp03", "zc04"]) await io.tool(B, "after-ownrevise-search", "eidnara_search", { query: token });
    }
    if (io.runs("derive")) {
        // The second person's acts on what reached him: a revise and a merge by his model, a typed correction, a
        // typed repeat and a typed report; then the first person's typed correction of what she said before her name.
        const note = (token: string): string | undefined =>
            liveMemory(io.rows(), (row) => row.tokens.includes(token) && row.source_id === "eidnara_memory")[0];
        await io.open(B);
        const revise = async (label: string, token: string, more: string): Promise<void> => {
            const objectId = note(token);
            const text = NOTES.find((entry) => entry.token === token)?.text ?? "";
            if (objectId)
                await io.tool(B, label, "eidnara_memory", {
                    action: "revise",
                    objectId,
                    content: `${text} ${more}`,
                    category: "PROJECT_RULES",
                });
        };
        await revise("revise-control", "zc01", "It also runs the formatter.");
        await revise("revise-preference", "zp01", "The same holds for Makefiles.");
        const [m1, m2] = [note("zc02"), note("zc03")];
        if (m1 && m2)
            await io.tool(B, "merge-control", "eidnara_memory", {
                action: "merge",
                objectIds: [m1, m2],
                content: "The staging database listens on port 41004 and release branches are cut from stable, token zc02.",
                category: "PROJECT_RULES",
            });
        await io.prompt(B, CORRECTION(PREFS[7] as (typeof PREFS)[number]));
        await io.prompt(B, REPEAT(PREFS[8] as (typeof PREFS)[number]));
        await io.prompt(B, REPORT(PREFS[9] as (typeof PREFS)[number]));
        await io.drain(B, "derive-B");
        await io.open(A);
        await io.prompt(A, CORRECTION(EARLY[1] as (typeof EARLY)[number]));
        await io.drain(A, "derive-A");
        await sinks(B, "after-derive", [...typedTokens, "zc01", "zc02", "zc03"]);
        await io.block(A, "after-derive");
        for (const token of ["zp01", "zp08", "zp09", "zn02", "zc01"]) await io.tool(A, "after-derive-own-search", "eidnara_search", { query: token });
        io.ledger(B, "after-derive");
        io.ledger(A, "after-derive");
    }
    if (io.runs("gateway")) {
        for (const name of ["ben", "ana", "cyd"]) for (const versions of [[2], [1]]) await io.gateway(name, versions, "final");
    }
    if (io.runs("fold") && io.fold) {
        await io.fold();
        await io.block(B, "after-fold");
        for (const pref of PREFS) await io.tool(B, "after-fold-search", "eidnara_search", { query: pref.token });
        io.ledger(B, "after-fold");
        io.record({ kind: "rows", label: "after-fold", rows: io.rows() });
    }
    if (io.runs("reach") && io.reach) await io.reach();
    if (io.runs("move") && io.move) await io.move();
    io.record({ kind: "rows", label: "final", rows: io.rows() });
}
