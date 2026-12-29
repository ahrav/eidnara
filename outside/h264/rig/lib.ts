// Seat h264's shared pieces: the workspace of a cell, the user's file, what a request shows, the snapshot.
import { execFileSync, spawnSync } from "node:child_process";
import { appendFileSync, chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

import { type Cell, type Marked, textsOf } from "./markers.ts";

/** Where the seat's records stand: one directory a cell. */
export const OUT = process.env.H264_OUT ?? "/data/tsw/tmp/h264.hmII3T/out";

export const ALL_DOCS = ["ARCHITECTURE.md", "STRUCTURE.md", "docs/GUIDE.md", "docs/LOCKED.md"];
export const DOCS_AFTER = ["ARCHITECTURE.md", "STRUCTURE.md", "docs/LOCKED.md"];

/** The user's file of a cell, the same for the daemon and for the plugin, as one file is in the product. */
export function userFile(capture: boolean): Record<string, unknown> {
    return {
        history_summarizer: { model: "fixture/deterministic", module_model: "fixture/deterministic" },
        execute_threshold_percentage: 25,
        protected_tags: 1,
        // `H264_AUTOCAPTURE=1` turns the reading of the user's messages for memory on, to look at the capture queue.
        memory: { enabled: true, auto_capture: process.env.H264_AUTOCAPTURE === "1" },
        source_capture: { enabled: capture },
        retention: { transient_tools: ["bash"] },
        project_docs: { files: [...ALL_DOCS] },
    };
}

/** Writes the marked files of `cell` under `root` and makes it a repository with one commit. */
export function writeWorkspace(root: string, cell: Cell): Marked[] {
    const texts = textsOf(cell);
    for (const text of texts) {
        if (text.path === null) continue;
        const file = join(root, text.path);
        mkdirSync(dirname(file), { recursive: true });
        writeFileSync(file, text.body);
    }
    writeFileSync(join(root, "README.md"), "# A made-up project of seat h264\n");
    const git = (...args: string[]) =>
        execFileSync("git", args, {
            cwd: root,
            env: {
                ...process.env,
                GIT_AUTHOR_NAME: "h264",
                GIT_AUTHOR_EMAIL: "h264@example.invalid",
                GIT_COMMITTER_NAME: "h264",
                GIT_COMMITTER_EMAIL: "h264@example.invalid",
                GIT_CONFIG_GLOBAL: "/dev/null",
                GIT_CONFIG_SYSTEM: "/dev/null",
            },
            stdio: "pipe",
        });
    git("init", "-q", "-b", "main");
    git("add", "-A");
    git("commit", "-q", "-m", "the made-up project");
    return texts;
}

/** Which words of `texts` a text holds, as `<id><s|q|k>` in the order of the texts. */
export function wordsIn(text: string, texts: Marked[]): string[] {
    const found: string[] = [];
    for (const t of texts)
        for (const [kind, w] of [["s", t.s], ["q", t.q], ["k", t.k]] as const)
            if (text.includes(w)) found.push(`${t.road}.${kind}`);
    return found;
}

export interface Shown {
    step: string;
    at: string;
    /** Words in the first message of the request (the daemon's m0). */
    m0: string[];
    /** Words in every later message of the request. */
    later: string[];
    /** Words in the system prompt. */
    system: string[];
    answer: string;
    bytes: number;
    note?: string;
}

interface WireMessage {
    role?: string;
    content?: unknown;
}

/** What one request to the model shows of the cell's words. */
export function shownBy(step: string, body: Record<string, unknown> | undefined, answer: string, texts: Marked[], note?: string): Shown {
    const messages = ((body?.messages ?? []) as WireMessage[]).map((message) => JSON.stringify(message));
    return {
        step,
        at: new Date().toISOString(),
        m0: wordsIn(messages[0] ?? "", texts),
        later: wordsIn(messages.slice(1).join("\n"), texts),
        system: wordsIn(JSON.stringify(body?.system ?? ""), texts),
        answer: answer.slice(0, 400),
        bytes: Buffer.byteLength(JSON.stringify(body ?? {})),
        ...(note ? { note } : {}),
    };
}

export function record(cell: string, name: string, value: unknown): void {
    mkdirSync(join(OUT, cell), { recursive: true });
    writeFileSync(join(OUT, cell, name), `${JSON.stringify(value, null, 1)}\n`);
}

export function appendRequests(cell: string, phase: string, requests: Array<{ body: unknown }>): void {
    mkdirSync(join(OUT, cell), { recursive: true });
    for (const request of requests)
        appendFileSync(join(OUT, cell, "requests.jsonl"), `${JSON.stringify({ phase, body: request.body })}\n`);
}

/** Copies `from` whole to `<OUT>/<cell>/<name>`; a socket or a file that goes away under the copy is left out. */
export function snapshot(cell: string, name: string, from: string): string {
    const to = join(OUT, cell, name);
    mkdirSync(to, { recursive: true });
    const done = spawnSync("cp", ["-a", `${from}/.`, to], { encoding: "utf8" });
    if (done.status !== 0) appendFileSync(join(OUT, cell, "snapshot-notes.txt"), `${name}: cp status ${done.status}: ${done.stderr}\n`);
    return to;
}

export function lock(file: string): void {
    chmodSync(file, 0o000);
}
