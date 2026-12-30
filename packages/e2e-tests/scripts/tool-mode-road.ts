#!/usr/bin/env bun
/**
 * An outside seat's measurement (h341, explore, system): the pointer that is read again, through the gateway's
 * tool mode.
 *
 * A harness with tool access alone is given no block. What it holds of an earlier answer is a Find's pointer (key
 * and revision) and whatever it copied of a Read. A server of `eidnara-host gateway --tools` is bound, finds a
 * record that carries a made-up word and reads it. The record is then corrected, retired, erased or deleted with
 * the workspace's memory, or its `Expires at` passes, by the operator's own commands, and the same server, still
 * bound, reads the old pointer and finds the word again. The answers are printed whole.
 *
 *     bun scripts/tool-mode-road.ts --act correct|retire|erase|delete|expire --out <dir>
 *
 * Run it from `packages/e2e-tests` with `TMPDIR` set to a short directory of the run's own.
 */

import { execFile, spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs, promisify } from "node:util";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { hostBinary } from "../src/workspace-command";
import { isolate } from "./pair-memory";

type Json = Record<string, unknown>;
const run = promisify(execFile);
const ACTS = ["none", "correct", "retire", "erase", "delete", "expire"] as const;
const WORKSPACE = "ws-h341";
const RULE =
    "House rule zorvex: every ledger export of the harbour office is written under the outbox directory.";
const CORRECTED =
    "House rule quilmar: every ledger export of the harbour office is written under the dispatch directory.";

/** A rejected approach whose `Expires at` lies `inMs` ahead, in the form the contract's expiry rule reads. */
function rejected(inMs: number): string {
    return [
        "Trigger: the zorvex export is asked for",
        "Rejected strategy: write the export under the outbox directory",
        "Rejection reason: the outbox is swept at night",
        `Expires at: ${Date.now() + inMs}`,
    ].join("\n");
}

/** One server of the tool mode, bound at its launch, with its calls and answers in order. */
class ToolServer {
    private buffer = "";
    private readonly waiting = new Map<number, (answer: Json) => void>();
    private next = 1;
    readonly log: string[] = [];
    private readonly child;

    constructor(bin: string, dataDir: string, bind: Json) {
        this.child = spawn(bin, ["gateway", "--tools", JSON.stringify(bind)], {
            env: { XDG_DATA_HOME: dataDir, HOME: dataDir, PATH: process.env.PATH ?? "" },
            stdio: ["pipe", "pipe", "pipe"],
        });
        this.child.stderr.on("data", (chunk: Buffer) => this.log.push(chunk.toString("utf8")));
        this.child.stdout.on("data", (chunk: Buffer) => {
            this.buffer += chunk.toString("utf8");
            for (;;) {
                const end = this.buffer.indexOf("\n");
                if (end < 0) break;
                const line = this.buffer.slice(0, end);
                this.buffer = this.buffer.slice(end + 1);
                const answer = JSON.parse(line) as Json;
                this.waiting.get(answer.id as number)?.(answer);
            }
        });
    }

    private send(line: Json): void {
        this.child.stdin.write(`${JSON.stringify(line)}\n`);
    }

    request(method: string, params: Json): Promise<Json> {
        const id = this.next++;
        const answered = new Promise<Json>((done, fail) => {
            this.waiting.set(id, done);
            setTimeout(
                () => fail(new Error(`no answer to ${method} in 20 s: ${this.log.join("")}`)),
                20_000,
            );
        });
        this.send({ jsonrpc: "2.0", id, method, params });
        return answered;
    }

    async open(): Promise<void> {
        const client = { name: "h341", version: "1" };
        await this.request("initialize", {
            protocolVersion: "2025-11-25",
            capabilities: {},
            clientInfo: client,
        });
        this.send({ jsonrpc: "2.0", method: "notifications/initialized" });
    }

    /** The contract's answer of one tool call. */
    async call(name: string, args: Json): Promise<Json> {
        const answer = await this.request("tools/call", { name, arguments: args });
        return ((answer.result as Json | undefined)?.structuredContent ?? answer) as Json;
    }

    close(): void {
        this.child.stdin.end();
        this.child.kill("SIGTERM");
    }
}

async function main(): Promise<void> {
    const { values } = parseArgs({ options: { act: { type: "string" }, out: { type: "string" } } });
    const act = ACTS.find((known) => known === values.act);
    if (!act || !values.out) {
        throw new Error(`usage: bun scripts/tool-mode-road.ts --act ${ACTS.join("|")} --out <dir>`);
    }
    const out = resolve(values.out);
    mkdirSync(out, { recursive: true });
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "tm-"))));
    isolate(own);
    const bin = await hostBinary();
    const dataDir = join(own, "host");
    const stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: resolve(await buildDirectHostFixture()),
        daemonConfig: {},
    });
    const steps: Json[] = [];
    const note = (what: string, told: unknown) => {
        steps.push({ at: Date.now(), what, told });
    };
    let server: ToolServer | undefined;
    try {
        await awaitStore(stack, own);
        writeFileSync(join(dataDir, "eidnara", "portable-seeding.marker"), "");
        const host = async (...args: string[]) => {
            const given = await run(bin, args, { env: { XDG_DATA_HOME: dataDir } }).catch(
                (error) => error,
            );
            return `exit ${given.code ?? 0}: ${given.stdout ?? ""}${given.stderr ?? ""}`.trim();
        };
        const seed = (write: Json) =>
            host(
                "gateway",
                "--seed",
                JSON.stringify({ workspace: WORKSPACE, existing_project: false, write }),
            );
        const memory = (category: string, summary: string) => ({
            category,
            summary,
            rationale: "",
            source_kind: "user",
            lineage: "eidnara_memory",
        });
        // The record: a rule, or for the expiry a rejected approach that runs out three seconds on.
        const first =
            act === "expire"
                ? memory("REJECTED_APPROACH", rejected(3_000))
                : memory("PROJECT_RULES", RULE);
        const put = await seed({ put: { name: "rule-1", memory: first } });
        note("seeding put", put);
        const stored = /"object_id":"([^"]+)","revision":(\d+)/.exec(put);
        if (!stored) throw new Error(`the put printed no key: ${put}`);
        const [, key, revision] = stored;
        const bind = {
            request_id: "launch",
            versions: [1],
            workspace: WORKSPACE,
            principal: "me",
            host_session: "tools-h341",
            sources: ["memory"],
            operations: ["find", "read"],
        };
        server = new ToolServer(bin, dataDir, bind);
        await server.open();
        const find = () =>
            server?.call("memory_find", { query: "zorvex", sources: ["memory"], limit: 5 });
        const read = (r: number) =>
            server?.call("memory_read", { source: "memory", key, revision: r });
        note("find before the act", await find());
        note("read before the act", await read(Number(revision)));
        const pointer = { object_id: key, revision: Number(revision) };
        if (act === "correct") {
            const told = await seed({
                correct: { predecessor: pointer, memory: memory("PROJECT_RULES", CORRECTED) },
            });
            note("seeding correct", told);
        }
        if (act === "retire") note("seeding retire", await seed({ retire: { memory: pointer } }));
        if (act === "erase") {
            const erase = [
                "workspace",
                "erase-record",
                "--workspace",
                WORKSPACE,
                "--key",
                String(key),
            ];
            for (let tries = 0; tries < 20; tries += 1) {
                const told = await host(...erase, "--operator", "harbour");
                note("workspace erase-record", told);
                if (told.includes('"state":"done"')) break;
                await Bun.sleep(1_000);
            }
        }
        if (act === "delete") {
            for (let tries = 0; tries < 20; tries += 1) {
                const told = await host(
                    "workspace",
                    "delete-memory",
                    "--workspace",
                    WORKSPACE,
                    "--operator",
                    "harbour",
                );
                note("workspace delete-memory", told);
                if (told.includes('"state":"done"')) break;
                await Bun.sleep(1_000);
            }
        }
        if (act === "expire") {
            await Bun.sleep(4_000);
            note("the record's Expires at has passed", "4 s waited");
        }
        // The same server, bound before the act, with the pointer it was given before the act.
        note("read of the old pointer behind the act", await read(Number(revision)));
        note("find behind the act", await find());
        const answers = JSON.stringify(
            steps.filter((step) => String(step.what).includes("behind")),
        );
        const summary = {
            act,
            key,
            revision: Number(revision),
            oldWordBehindTheAct: answers.includes("zorvex"),
            steps,
        };
        writeFileSync(join(out, "summary.json"), `${JSON.stringify(summary, null, 2)}\n`);
        console.log(JSON.stringify(summary, null, 2));
    } finally {
        server?.close();
        writeFileSync(join(out, "server.log"), server?.log.join("") ?? "");
        await stack.stop();
    }
}

if (import.meta.main) {
    await main();
    process.exit(0);
}
