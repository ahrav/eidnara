/**
 * Outside seat h720: the driver. For each cell it starts a daemon of its own on a fresh data root, writes a Pi session
 * file, runs Pi as a child process (and a second one where the cell has a second terminal), starts a child anew where
 * one ended itself or handed on, and keeps what each side held. `analyse.ts` reads the records.
 *
 * Run from packages/e2e-tests: bun outside-h720/driver.ts <out-dir> <scratch-dir> [name-filter] [jobs]
 */
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { awaitStore, userConfig } from "../src/pi-runner/rust-fixture";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { CELLS, type Cell } from "./cells";
import type { Spec, Step } from "./child-pi";
import { type Json, MARK, readEvents, SENTENCE, sha, writeSession } from "./lib";

const OUT = process.argv[2] as string;
const SCRATCH = process.argv[3] as string;
const FILTER = process.argv[4] ? new RegExp(process.argv[4]) : undefined;
const JOBS = Number(process.argv[5] ?? 6);
const COUNT = 80;
const TOKENS = 400;
const WINDOW = 200_000;
mkdirSync(join(OUT, "cells"), { recursive: true });

async function daemonView(stack: HermeticHostStack, identity: { project_root: string; harness: string; session: string }): Promise<Json> {
    const segments: Json[] = [];
    let status: Json = {};
    for (let after = -1; ; ) {
        status = (await stack.contextRequest(identity, {
            method: "session.status",
            session_id: identity.session,
            include_history_segments_after_seq: after,
        })) as Json;
        const rows = (status.history_segments ?? []) as Json[];
        for (const row of rows) {
            after = row.sequence as number;
            segments.push({
                seq: row.sequence,
                a: row.start_message,
                b: row.end_message,
                from: row.start_message_id,
                to: row.end_message_id,
            });
        }
        if (rows.length === 0) break;
    }
    const { anchors = [] } = (await stack.contextRequest(identity, {
        method: "transform.boundary",
        session_id: identity.session,
    })) as { anchors?: { mid: string; sequence: number }[] };
    const run = status.history_summarizer as Json | undefined;
    const view = {
        coverage: status.coverage_ordinal,
        boundaryPresent: status.boundary_present,
        maxSequence: status.max_sequence,
        pendingDrops: status.pending_drop_count,
        segments,
        rendered: anchors[0] ?? null,
        runAlive: run?.run_alive,
        counters: run?.counters,
        // Every call of the summarizer's model since the daemon's start, whatever key it was made for.
        backend: await stack.backendCounters().catch(() => undefined),
    };
    return { sha: sha(view), ...view };
}

const fixtureBin = await buildDirectHostFixture();

async function runCell(cell: Cell): Promise<void> {
    const root = realpathSync(mkdtempSync(join(SCRATCH, "c-")));
    const dataDir = join(root, "d");
    mkdirSync(dataDir);
    // For the cells of the cut both the plugin and the daemon go by the same two settings, as in an install, where they
    // read one file: one newest output is protected, and every request counts as one behind a pause.
    const cutConfig = cell.shipped ? {} : { protected_tags: 1, cache_ttl: "0" };
    const stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin,
        startTimeoutMs: 120_000,
        // The daemon's half of the seat's second prototype: cuts go by the requests that the window shows.
        ...(process.env.H720_CUTS ? { daemonEnv: { EIDNARA_H720_CUTS: "1" } } : {}),
        ...(cell.cut
            ? { daemonConfig: { history_summarizer: { module_model: "fixture/deterministic" }, memory: { auto_capture: false }, ...cutConfig } }
            : {}),
    });
    const session = "s";
    const project = join(root, "proj");
    const configHome = join(root, "config");
    const file = join(root, `${session}.jsonl`);
    const events = join(OUT, "cells", `${cell.name}.events.jsonl`);
    rmSync(events, { force: true });
    const base = (label: string, steps: Step[], startStep: number, current: string, forkedFrom?: string): Spec => ({
        rpc: "",
        events,
        session,
        project,
        file: current,
        configHome,
        label,
        steps,
        startStep,
        ...(forkedFrom ? { forkedFrom } : {}),
        window: WINDOW,
        tokens: TOKENS,
        ...(cell.otherWindow ? { otherWindow: cell.otherWindow } : {}),
        ...(cell.cut ? { cut: true } : {}),
    });
    const spawnChild = (spec: Spec) =>
        Bun.spawn(["bun", "outside-h720/child-pi.ts"], {
            env: { ...process.env, H720_SPEC: JSON.stringify(spec) },
            stdout: "ignore",
            stderr: Bun.file(join(OUT, "cells", `${cell.name}.stderr.txt`)),
        });
    let current = file;
    let detached: Promise<number> | undefined;
    const server = Bun.serve({
        port: 0,
        hostname: "127.0.0.1",
        idleTimeout: 240,
        async fetch(request) {
            const body = (await request.json()) as { op: string; session?: string; steps?: Step[]; detach?: boolean };
            const { op } = body;
            try {
                if (op === "script") await stack.scriptCases(Array.from({ length: 8 }, () => `filler:${process.env.H720_ROWS ?? "1"}`));
                else if (op === "block") await stack.blockNextBackendCall();
                else if (op === "blocked") {
                    for (const end = Date.now() + 20_000; (await stack.backendCounters()).blocked !== 1; await Bun.sleep(10))
                        if (Date.now() > end) throw new Error("no call of the summarizer's model was held");
                } else if (op === "release") return Response.json({ released: await stack.releaseBlockedBackendCall() });
                else if (op === "settled") {
                    for (const end = Date.now() + 60_000; await stack.historySummarizerLive(); await Bun.sleep(5))
                        if (Date.now() > end) throw new Error("a summary did not end");
                } else if (op === "daemon")
                    return Response.json(
                        await daemonView(stack, { project_root: project, harness: "pi", session: body.session ?? session }),
                    );
                else if (op === "crash") await stack.crashHost();
                else if (op === "restart") {
                    await stack.restartHost();
                    await awaitStore(stack, root);
                } else if (op === "second") {
                    // A second terminal: another Pi process on the same session file, while the first stays open.
                    const second = spawnChild({ ...base("second", body.steps ?? [], 0, current), rpc: `http://127.0.0.1:${server.port}/` });
                    if (body.detach) {
                        detached = second.exited;
                        return Response.json({ started: true });
                    }
                    return Response.json({ exit: await second.exited });
                } else if (op === "join") {
                    return Response.json({ exit: await detached });
                } else throw new Error(`no op ${op}`);
                return Response.json({ ok: true });
            } catch (error) {
                return Response.json({ error: String(error).slice(0, 400) });
            }
        },
    });
    const url = `http://127.0.0.1:${server.port}/`;
    try {
        await awaitStore(stack, root);
        mkdirSync(project, { recursive: true });
        userConfig(configHome, stack.connectionFile, cell.cut ? cutConfig : {});
        if (cell.cut) writeFileSync(join(project, "out-1.txt"), `${MARK} ${SENTENCE.repeat(60)}\n`.repeat(4));
        writeSession(file, session, project, COUNT, TOKENS, cell.stored ?? 172_000, process.env.H720_TOOL_AT ? Number(process.env.H720_TOOL_AT) : undefined);
        let startStep = 0;
        let forkedFrom: string | undefined;
        for (let phase = 1; phase <= 8 && startStep < cell.steps.length; phase += 1) {
            const child = spawnChild({ ...base("main", cell.steps, startStep, current, forkedFrom), rpc: url });
            const exit = await Promise.race([child.exited, Bun.sleep(150_000).then(() => "timeout" as const)]);
            if (exit === "timeout") child.kill("SIGKILL");
            const seen = readEvents(events);
            const last = seen.filter((event) => event.who === "main").at(-1) ?? {};
            if (exit === 0) break;
            if (exit === 42 || exit === 43) {
                if (exit === 42) {
                    const forked = seen.findLast((event) => event.ev === "forked") as Json;
                    forkedFrom = String(forked.from);
                    current = String(forked.file);
                } else forkedFrom = undefined;
                startStep = Number(last.next);
                continue;
            }
            const killed = seen.findLast((event) => event.ev === "killed" && event.who === "main");
            if (exit !== "timeout" && killed && Number(killed.step) >= startStep) {
                forkedFrom = undefined;
                startStep = Number(killed.step) + 1;
                continue;
            }
            writeFileSync(join(OUT, "cells", `${cell.name}.broken.txt`), `phase ${phase} exit ${String(exit)}\n`);
            break;
        }
        copyFileSync(file, join(OUT, "cells", `${cell.name}.session.jsonl`));
        if (current !== file && existsSync(current)) copyFileSync(current, join(OUT, "cells", `${cell.name}.fork.jsonl`));
    } finally {
        server.stop(true);
        await stack.stop().catch(() => undefined);
        // The cell's own room alone: a directory that this run made under the seat's scratch directory.
        if (root.startsWith(`${realpathSync(SCRATCH)}/c-`) && root.length > SCRATCH.length + 4) {
            console.log(`removing ${root}`);
            rmSync(root, { recursive: true, force: true });
        }
    }
}

const wanted = CELLS.filter((cell) => !FILTER || FILTER.test(cell.name));
console.log(`${wanted.length} cells, ${JOBS} at once`);
let next = 0;
await Promise.all(
    Array.from({ length: JOBS }, async () => {
        for (;;) {
            const cell = wanted[next];
            next += 1;
            if (!cell) return;
            const began = Date.now();
            try {
                await runCell(cell);
                console.log(`${cell.name}: ${Date.now() - began} ms`);
            } catch (error) {
                console.log(`${cell.name}: FAILED ${String(error).slice(0, 300)}`);
            }
        }
    }),
);
process.exit(0);
