#!/usr/bin/env bun
/**
 * Outside seat h346 (use, usability): "the key taken back", on a host with tool access alone.
 *
 * Two hosts of the seat's own, written from `docs/portable-contract.md` and the README's section on the tool mode:
 * a host of version 2 that gives its binding the sharer's workspace with `reach` and takes it back with `end`, and
 * a client of the Model Context Protocol at a server of the tool mode. Each records what a Find and a Read answer
 * ahead of the taking back, in the request that the taking back lies in, behind it, and while the daemon is away.
 *
 *     bun packages/e2e-tests/outside-h346/tool-host-key-taken-back.ts <out-dir>
 */

import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const HOST_BIN = join(REPO_ROOT, "target/release/eidnara-host");
const OUT = resolve(process.argv[2] ?? ".");
const TEAM = "ws-team";
const TEXT = "The staging gate code is zorvex11.";

const log: string[] = [];
const say = (line: string): void => {
    log.push(line);
    console.log(line);
};

/** A process whose standard input takes lines and whose standard output gives lines. */
class Lines {
    private readonly waiting: Array<(line: string) => void> = [];
    private readonly got: string[] = [];
    private rest = "";
    readonly errors: string[] = [];
    readonly child;
    exit: number | null = null;

    constructor(args: string[], dataDir: string) {
        this.child = spawn(HOST_BIN, args, {
            env: { XDG_DATA_HOME: dataDir, PATH: process.env.PATH ?? "", HOME: process.env.HOME ?? "" },
            stdio: ["pipe", "pipe", "pipe"],
        });
        this.child.stdout.on("data", (chunk: Buffer) => {
            this.rest += chunk.toString("utf8");
            for (let at = this.rest.indexOf("\n"); at >= 0; at = this.rest.indexOf("\n")) {
                const line = this.rest.slice(0, at);
                this.rest = this.rest.slice(at + 1);
                const next = this.waiting.shift();
                if (next) next(line);
                else this.got.push(line);
            }
        });
        this.child.stderr.on("data", (chunk: Buffer) => this.errors.push(chunk.toString("utf8")));
        this.child.on("exit", (code) => {
            this.exit = code ?? -1;
            for (const next of this.waiting.splice(0)) next(`(the output ended, status ${this.exit})`);
        });
    }

    write(value: unknown): void {
        this.child.stdin.write(`${JSON.stringify(value)}\n`);
    }

    read(): Promise<string> {
        const line = this.got.shift();
        if (line !== undefined) return Promise.resolve(line);
        if (this.exit !== null) return Promise.resolve(`(the output ended, status ${this.exit})`);
        return new Promise((done) => {
            const timer = setTimeout(() => done("(no answer within 20 s)"), 20_000);
            this.waiting.push((got) => {
                clearTimeout(timer);
                done(got);
            });
        });
    }

    async ask(value: unknown): Promise<string> {
        this.write(value);
        return this.read();
    }

    end(): void {
        this.child.stdin.end();
        this.child.kill();
    }
}

function run(args: string[], dataDir: string): string {
    const made = spawnSync(HOST_BIN, args, {
        env: { XDG_DATA_HOME: dataDir, PATH: process.env.PATH ?? "", HOME: process.env.HOME ?? "" },
        encoding: "utf8",
        timeout: 60_000,
    });
    return `$ eidnara-host ${args.join(" ")}\n  exit ${made.status}\n  ${`${made.stdout}${made.stderr}`.trim().replaceAll("\n", "\n  ")}`;
}

/** Sent again while the store starts. */
function operator(args: string[], dataDir: string): string {
    let told = "";
    for (let turn = 1; turn <= 40; turn += 1) {
        told = run(args, dataDir);
        if (!/"state":"pending"|store_starting/.test(told)) break;
        Bun.sleepSync(500);
    }
    return told;
}
const find = (id: string, handle: string, source: string) => ({
    find: { request_id: id, handle, query: "staging gate code", sources: [source], limit: 5, deadline_ms: 5_000 },
});
const read = (id: string, handle: string, source: string, key: string, revision: number) => ({
    read: { request_id: id, handle, source, key, revision, deadline_ms: 5_000 },
});

async function main(): Promise<void> {
    mkdirSync(OUT, { recursive: true });
    const dataDir = mkdtempSync(join(tmpdir(), "h346-th-"));
    let host: HermeticHostStack | undefined;
    const open: Lines[] = [];
    try {
        host = await HermeticHostStack.start({ dataDir, fixtureBin: await buildDirectHostFixture(), startTimeoutMs: 180_000 });
        say(`data root ${dataDir} (${dataDir.length} bytes)`);
        writeFileSync(join(dataDir, "eidnara", "portable-seeding.marker"), "");
        const statement = {
            workspace: TEAM,
            existing_project: false,
            write: { put: { name: "gate", memory: { category: "FACT", summary: TEXT, rationale: "", source_kind: "user", lineage: "seed" } } },
        };
        const seeded = operator(["gateway", "--seed", JSON.stringify(statement)], dataDir);
        say(seeded);
        const key = /"object_id":"([^"]+)"/.exec(seeded)?.[1] ?? "";
        const revision = Number(/"revision":(\d+)/.exec(seeded)?.[1] ?? 1);

        say("\n## A host of version 2: `reach`, then `end` of the source");
        const bind = (id: string) => ({
            bind: {
                request_id: id,
                versions: [2],
                workspace: "ws-colleague",
                principal: "colleague",
                host_session: `host-${id}`,
                sources: ["memory", "team"],
                operations: ["find", "read", "reach", "end"],
            },
        });
        const gateway = new Lines(["gateway"], dataDir);
        open.push(gateway);
        const bound = JSON.parse(await gateway.ask(bind("b-1")));
        const handle = String(bound.handle);
        say(`bind: version ${bound.version}, handle of ${handle.length} bytes`);
        say(`reach: ${await gateway.ask({ reach: { request_id: "h-1", handle, sources: [{ source: "team", workspace: TEAM }] } })}`);
        say(`find ahead: ${await gateway.ask(find("f-1", handle, "team"))}`);
        say(`read ahead: ${await gateway.ask(read("r-1", handle, "team", key, revision))}`);
        say("the three lines `find`, `end`, `read` written in one write, the taking back between a Find and its Read:");
        gateway.write(find("f-2", handle, "team"));
        gateway.write({ end: { request_id: "e-1", handle, source: "team" } });
        gateway.write(read("r-2", handle, "team", key, revision));
        for (let line = 1; line <= 3; line += 1) say(`  ${await gateway.read()}`);
        say(`find behind: ${await gateway.ask(find("f-3", handle, "team"))}`);
        say(`read behind: ${await gateway.ask(read("r-3", handle, "team", key, revision))}`);
        say(`reach again: ${await gateway.ask({ reach: { request_id: "h-2", handle, sources: [{ source: "team", workspace: TEAM }] } })}`);

        say("\n## A host of version 2: `end` while the daemon is away");
        const second = new Lines(["gateway"], dataDir);
        open.push(second);
        const other = String(JSON.parse(await second.ask(bind("b-2"))).handle);
        say(`reach: ${await second.ask({ reach: { request_id: "h-3", handle: other, sources: [{ source: "team", workspace: TEAM }] } })}`);
        say(`read ahead: ${await second.ask(read("r-4", other, "team", key, revision))}`);
        await host.terminateHost();
        say("(the daemon is stopped)");
        say(`end, daemon away: ${await second.ask({ end: { request_id: "e-2", handle: other, source: "team" } })}`);
        say(`read, daemon away: ${await second.ask(read("r-5", other, "team", key, revision))}`);
        say(`the operator's archive, daemon away:\n${run(["workspace", "archive", "--workspace", TEAM, "--operator", "sharer"], dataDir)}`);
        await host.restartHost();
        say("(the daemon is started again)");
        say(`read, daemon back: ${await second.ask(read("r-6", other, "team", key, revision))}`);
        say(`the gateway's log:\n  ${second.errors.join("").trim().split("\n").slice(-6).join("\n  ").slice(0, 1500)}`);

        say(`(the store is up again: ${operator(["workspace", "show", "--workspace", TEAM], dataDir).split("\n").slice(1).join(" ").slice(0, 200)})`);
        say("\n## The tool mode's server, as a harness with tool access alone holds it");
        const launch = { request_id: "launch", versions: [1], workspace: TEAM, principal: "colleague", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"] };
        const server = new Lines(["gateway", "--tools", JSON.stringify(launch)], dataDir);
        open.push(server);
        let rpc = 0;
        const call = async (method: string, params: unknown): Promise<string> => {
            rpc += 1;
            return (await server.ask({ jsonrpc: "2.0", id: rpc, method, params })).slice(0, 900);
        };
        say(`initialize: ${(await call("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h346", version: "0" } })).slice(0, 200)}`);
        server.write({ jsonrpc: "2.0", method: "notifications/initialized" });
        const toolFind = () => call("tools/call", { name: "memory_find", arguments: { query: "staging gate code", sources: ["memory"], limit: 5 } });
        const toolRead = () => call("tools/call", { name: "memory_read", arguments: { source: "memory", key, revision } });
        say(`memory_find ahead: ${await toolFind()}`);
        say(`memory_read ahead: ${await toolRead()}`);
        say(`the registration is taken out of the harness's configuration; the server that runs is asked again:`);
        say(`memory_read, registration gone, server running: ${await toolRead()}`);
        say(`the sharer archives:\n${operator(["workspace", "archive", "--workspace", TEAM, "--operator", "sharer"], dataDir)}`);
        say(`memory_find behind: ${await toolFind()}`);
        say(`memory_read behind: ${await toolRead()}`);
        say(`the sharer restores:\n${operator(["workspace", "restore", "--workspace", TEAM, "--operator", "sharer"], dataDir)}`);
        say(`memory_read, restored: ${await toolRead()}`);
        await host.terminateHost();
        say("(the daemon is stopped)");
        say(`memory_read, daemon away: ${await toolRead()}`);
        await Bun.sleep(500);
        say(`the server's exit status: ${server.exit}`);
    } catch (error) {
        say(`!! the run ended early: ${error instanceof Error ? error.stack : String(error)}`);
    } finally {
        for (const lines of open) lines.end();
        writeFileSync(join(OUT, "tool-host.log"), `${log.join("\n")}\n`);
        await host?.stop().catch(() => undefined);
        rmSync(dataDir, { recursive: true, force: true });
    }
}

await main();
process.exit(0);
