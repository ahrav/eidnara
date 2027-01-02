/**
 * A gateway beside both plugins on one daemon of the built payload. The daemon is first started with no harness,
 * and an OpenCode session and a Pi session reach it through an explicit connection file and each write a memory
 * with their own tool. Unlike the payload test of fused search, which gives each harness a project of its own, both
 * sessions run in one project here: a gateway process holds one binding, and the contract's answers under the
 * mapped workspace must hold both plugins' memories. OpenCode runs at the root of a Git repository and Pi in a
 * directory under it, so both bind the repository's root, and Bind maps the workspace from Pi's own directory. A
 * memory of another workspace holds the query's word too, seeded through the launcher beside the plugins' own, so
 * the mapped workspace's Find has a row to leave out.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { type ChildProcessWithoutNullStreams, spawnSync } from "node:child_process";
import {
    closeSync,
    constants,
    existsSync,
    fstatSync,
    mkdirSync,
    openSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { disposeAll, waitFor } from "../src/harness-primitives";
import { createdId, rowFor } from "../src/memory-tool-results";
import { PiTestHarness } from "../src/pi-harness";
import { attachStrictJsonlReader } from "../src/pi-runner/rpc-client";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { waitForChildExit } from "../src/process-exit";
import { RustTestHarness } from "../src/rust-harness";
import { missingPayloadFiles, PAYLOAD_DIR_ENV, PayloadHost } from "../src/rust-runner/payload-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";
import { runScriptedToolCall } from "../src/scripted-tool-call";
import { git } from "../src/source-corpus/materialize";

const PAYLOAD_DIR = process.env[PAYLOAD_DIR_ENV];
const SUITE_TIMEOUT_MS = 600_000;
const ANSWER_TIMEOUT_MS = 30_000;
const BIND_ATTEMPTS = 50;
const BIND_RESEND_MS = 10;
/**
 * The gateway's standard error is kept for failure messages alone, as its last 16,384 UTF-16 code units; the file
 * asserts nothing on it, so a longer log loses its head and no assertion reads the shortened text.
 */
const STDERR_TAIL = 16 * 1024;

/**
 * Every memory holds the query's one word: one Find of the mapped workspace ranks both plugins' memories, and the
 * other workspace's memory would rank beside them if that Find served it.
 */
const QUERY = "lighthouse";
const OC_MEMORY = "The lighthouse deploy checklist lives in the release folder.";
const PI_MEMORY = "The lighthouse dashboard lists the flaky suites every Monday.";
const FOREIGN_MEMORY = "The lighthouse keeper of another workspace wrote this note.";
const FOREIGN_WORKSPACE = "ws-elsewhere";
/** The whole standard error of a seeding run that found no connection free at the daemon. */
const SEED_UNREACHABLE =
    "eidnara-host gateway: seeding refused with daemon_unreachable; nothing was written\n";

type Json = Record<string, unknown>;

/** One gateway process, driven by the request lines this file writes on its standard input. */
class GatewaySession {
    private readonly lines: string[] = [];
    private ended = false;
    private wake: (() => void) | undefined;
    private stderr = "";

    constructor(private readonly child: ChildProcessWithoutNullStreams) {
        // The package's strict reader splits at line feeds alone; `readline` also splits at U+2028 and U+2029.
        attachStrictJsonlReader(child.stdout, (line) => {
            this.lines.push(line);
            this.wake?.();
        });
        child.stdout.on("end", () => this.end());
        child.stderr.on("data", (chunk: Buffer) => {
            this.stderr = (this.stderr + chunk.toString()).slice(-STDERR_TAIL);
        });
        child.on("error", (error) => {
            this.stderr = `${this.stderr}spawn failed: ${error.message}`.slice(-STDERR_TAIL);
            this.end();
        });
        // A gateway that exited early fails the next answer with its standard error, not with a pipe error.
        child.stdin.on("error", () => undefined);
    }

    /** Writes `{ [operation]: body }` as one line and returns the answer, which must carry the body's request id. */
    async exchange(operation: string, body: Json): Promise<Json> {
        this.child.stdin.write(`${JSON.stringify({ [operation]: body })}\n`);
        const answer = await this.nextLine(ANSWER_TIMEOUT_MS);
        if (answer === null) throw new Error(`the gateway ended; standard error: ${this.stderr}`);
        const parsed = JSON.parse(answer) as Json;
        expect(parsed.request_id).toBe(body.request_id);
        return parsed;
    }

    /**
     * Sends Bind with `request` and returns the handle. The daemon can still count a connection that has just closed.
     * The gateway's own connect retry carries a Bind right behind a close inside its window and answers `daemon_busy`
     * past it. The contract names two refusals as retryable, `daemon_unreachable` and `daemon_busy`: only those are
     * sent again, each time with a request id of its own, which covers a host slower than that window.
     */
    async bind(request: Json): Promise<string> {
        let refusal: unknown;
        for (let attempt = 1; attempt <= BIND_ATTEMPTS; attempt++) {
            const answer = await this.exchange("bind", { ...request, request_id: `b-${attempt}` });
            if (answer.refusal === undefined && typeof answer.handle === "string")
                return answer.handle;
            refusal = answer.refusal;
            if (refusal !== "daemon_unreachable" && refusal !== "daemon_busy") {
                throw new Error(`Bind was refused: ${JSON.stringify(answer)}`);
            }
            await Bun.sleep(BIND_RESEND_MS);
        }
        throw new Error(`Bind stayed ${refusal}; standard error: ${this.stderr}`);
    }

    /** Closes the input and returns the exit code once the gateway has exited with no answer line left unread. */
    async finish(): Promise<number | null> {
        this.child.stdin.end();
        expect(await this.nextLine(ANSWER_TIMEOUT_MS)).toBeNull();
        expect(await waitForChildExit(this.child, ANSWER_TIMEOUT_MS)).toBe(true);
        return this.child.exitCode;
    }

    /** Ends a gateway the test left running, as after a failed step, and kills it once the bound passes. */
    async dispose(): Promise<void> {
        // A child that never spawned has no process to end, and Bun emits no exit for it.
        if (this.child.pid === undefined) return;
        this.child.stdin.end();
        if (await waitForChildExit(this.child, ANSWER_TIMEOUT_MS)) return;
        this.child.kill("SIGKILL");
        if (!(await waitForChildExit(this.child, ANSWER_TIMEOUT_MS))) {
            throw new Error(`the gateway outlived SIGKILL; standard error: ${this.stderr}`);
        }
    }

    /** The next answer line, or `null` once standard output has ended. */
    private async nextLine(timeoutMs: number): Promise<string | null> {
        const deadline = Date.now() + timeoutMs;
        while (this.lines.length === 0 && !this.ended) {
            const left = deadline - Date.now();
            if (left <= 0) throw new Error(`no answer line; standard error: ${this.stderr}`);
            await new Promise<void>((resolve) => {
                const timer = setTimeout(resolve, left);
                this.wake = () => {
                    clearTimeout(timer);
                    resolve();
                };
            });
            this.wake = undefined;
        }
        return this.lines.shift() ?? null;
    }

    private end(): void {
        this.ended = true;
        this.wake?.();
    }
}

/**
 * The bytes of a regular file and the identity of the inode that holds them, so a rewrite with equal bytes still
 * differs. The open follows no link, so a link in the file's place fails it.
 */
function snapshot(path: string): { bytes: Buffer; ino: bigint; mtimeNs: bigint } {
    const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
    try {
        const stat = fstatSync(fd, { bigint: true });
        expect(stat.isFile(), `${path} is a regular file`).toBe(true);
        return { bytes: readFileSync(fd), ino: stat.ino, mtimeNs: stat.mtimeNs };
    } finally {
        closeSync(fd);
    }
}

/**
 * Writes `FOREIGN_MEMORY` under a workspace of its own, which no directory maps, in the plugins' category, through
 * the launcher's seeding mode, and returns its object id. The mode takes one of the daemon's connections as a Bind
 * does, and connects once: where a daemon has no connection to give, the mode is refused `daemon_unreachable` at
 * once, with none of a Bind's retry. So only an exit 1 whose standard error is that refusal alone is sent again, where
 * `GatewaySession.bind` sends a Bind again on `daemon_unreachable` and on `daemon_busy`.
 */
function seedForeignMemory(host: PayloadHost): string {
    const memory = {
        category: "PROJECT_RULES",
        summary: FOREIGN_MEMORY,
        rationale: "",
        source_kind: "assistant",
        lineage: "eidnara_memory",
    };
    const statement = { workspace: FOREIGN_WORKSPACE, write: { put: { name: "foreign", memory } } };
    for (let attempt = 1; attempt <= BIND_ATTEMPTS; attempt++) {
        const seeded = host.seed(statement);
        if (seeded.status === 0) {
            const receipt = JSON.parse(seeded.stdout) as { object_id: string; revision: number };
            expect(receipt).toEqual({
                object_id: expect.stringMatching(/^mem_[0-9a-f]{32}$/),
                revision: 1,
            });
            return receipt.object_id;
        }
        if (seeded.status !== 1 || seeded.stderr !== SEED_UNREACHABLE) {
            throw new Error(
                `the foreign memory was not seeded: exit ${seeded.status}: ${seeded.stderr.trim()}`,
            );
        }
        Bun.sleepSync(BIND_RESEND_MS);
    }
    throw new Error("seeding the foreign memory stayed daemon_unreachable");
}

describe.skipIf(!PAYLOAD_DIR)(
    "a gateway beside both plugins on a daemon of the built payload",
    () => {
        let oc: RustTestHarness<PayloadHost>;
        let pi: PiTestHarness;
        let piBase: string | undefined;
        let gateway: GatewaySession | undefined;

        beforeAll(async () => {
            const payload = PAYLOAD_DIR as string;
            expect(missingPayloadFiles(payload), `${PAYLOAD_DIR_ENV}=${payload}`).toEqual([]);
            expect(rustPrereqs.skipReason ?? "present").toBe("present");
            expect(detectPiPrereqs().skipReason ?? "present").toBe("present");
            oc = await RustTestHarness.createWithHost({}, async (env) => {
                // Git with a cleared environment, so no variable of the runner's moves the repository elsewhere.
                git(env.workdir, ["init", "-q"]);
                expect(existsSync(join(env.workdir, ".git"))).toBe(true);
                return PayloadHost.start(env.dataDir, payload);
            });
            const piEnv = createPiIsolatedEnv();
            piBase = piEnv.baseDir;
            const workdir = join(oc.env.workdir, "pi-session");
            mkdirSync(workdir);
            pi = await PiTestHarness.create({
                env: { ...piEnv, workdir },
                eidnaraConfig: { host: { connection_file: oc.host.connectionFile } },
            });
        }, SUITE_TIMEOUT_MS);

        afterAll(async () => {
            try {
                await disposeAll([gateway, pi, oc]);
            } finally {
                if (piBase) rmSync(piBase, { recursive: true, force: true });
            }
        }, 120_000);

        it(
            "finds and reads both plugins' memories through the contract and leaves the daemon and both sessions as they were",
            async () => {
                const ocSession = await oc.createSession();
                const memory = (content: string) => ({
                    action: "create",
                    content,
                    category: "PROJECT_RULES",
                });
                const search = { query: QUERY, sources: ["memory"] };
                // A plugin finds a memory where its search result holds the memory's row with the text as written.
                const ocFinds = async (objectId: string, content: string) =>
                    rowFor(
                        (
                            await runScriptedToolCall(oc, ocSession, {
                                tool: "eidnara_search",
                                input: search,
                                prompt: "Search project memory.",
                            })
                        ).resultText,
                        objectId,
                    )?.body === content;
                const piFinds = async (objectId: string, content: string) =>
                    rowFor(await runScriptedPiToolCall(pi, "eidnara_search", search), objectId)
                        ?.body === content;

                const ocWrites = async (content: string) =>
                    createdId(
                        (
                            await runScriptedToolCall(oc, ocSession, {
                                tool: "eidnara_memory",
                                input: memory(content),
                                prompt: "Record this project rule.",
                            })
                        ).resultText,
                    );
                const piWrites = async (content: string) =>
                    createdId(await runScriptedPiToolCall(pi, "eidnara_memory", memory(content)));

                const ocId = await ocWrites(OC_MEMORY);
                const piId = await piWrites(PI_MEMORY);
                expect(await ocFinds(ocId, OC_MEMORY)).toBe(true);
                expect(await piFinds(piId, PI_MEMORY)).toBe(true);

                // The daemon was first started with no harness, so its selection names neither.
                const selectionFile = join(
                    managedSubtreePath(oc.env.dataDir),
                    "harness-closures",
                    "active-selection.json",
                );
                const selection = snapshot(selectionFile);
                const selected = JSON.parse(selection.bytes.toString()) as Json;
                expect(Object.keys(selected)).not.toContain("opencode");
                expect(Object.keys(selected)).not.toContain("pi");
                // The connection file's record holds the daemon id.
                const connection = snapshot(oc.host.connectionFile);

                // The seeding gateway runs behind the two snapshots, so they cover it as well as the serving one.
                writeFileSync(
                    join(managedSubtreePath(oc.env.dataDir), "portable-seeding.marker"),
                    "",
                );
                const foreignId = seedForeignMemory(oc.host);
                expect([ocId, piId]).not.toContain(foreignId);

                // An unmapped Bind of the foreign memory's own workspace finds it, so the mapped Find below leaves
                // out a row that a Find serves.
                gateway = new GatewaySession(oc.host.gateway());
                const elsewhere = await gateway.bind({
                    versions: [1],
                    workspace: FOREIGN_WORKSPACE,
                    principal: "p-1",
                    host_session: "s-1",
                    sources: ["memory"],
                    operations: ["find", "read"],
                });
                const foreign = await gateway.exchange("find", {
                    request_id: "f-0",
                    handle: elsewhere,
                    query: QUERY,
                    sources: ["memory"],
                    limit: 8,
                    deadline_ms: 5_000,
                });
                expect((foreign.results as { key: string }[]).map(({ key }) => key)).toEqual([
                    foreignId,
                ]);
                expect(await gateway.finish()).toBe(0);

                gateway = new GatewaySession(oc.host.gateway());
                const handle = await gateway.bind({
                    versions: [1],
                    workspace: "ws-gateway",
                    principal: "p-1",
                    host_session: "s-1",
                    sources: ["memory"],
                    operations: ["find", "read"],
                    directory: pi.env.workdir,
                    existing_project: true,
                });
                const found = await gateway.exchange("find", {
                    request_id: "f-1",
                    handle,
                    query: QUERY,
                    sources: ["memory"],
                    limit: 8,
                    deadline_ms: 5_000,
                });
                // No message waits by now, and a look that came late does not know.
                const waiting = { outcome: expect.stringMatching(/^(none|unknown)$/) };
                expect(found.sources).toEqual([
                    { source: "memory", outcome: "complete", freshness: "current", waiting },
                ]);
                const results = found.results as {
                    source: string;
                    key: string;
                    revision: number;
                }[];
                expect(results.map((result) => result.key).sort()).toEqual([ocId, piId].sort());
                const written = new Map([
                    [ocId, OC_MEMORY],
                    [piId, PI_MEMORY],
                ]);
                for (const [index, result] of results.entries()) {
                    const read = await gateway.exchange("read", {
                        request_id: `r-${index + 1}`,
                        handle,
                        source: result.source,
                        key: result.key,
                        revision: result.revision,
                        deadline_ms: 5_000,
                    });
                    expect(read.outcome).toBe("content");
                    expect((read.content as Json).summary).toBe(written.get(result.key));
                }
                expect(await gateway.finish()).toBe(0);

                expect(snapshot(selectionFile)).toEqual(selection);
                // The connection file holds the daemon's key, so its bytes never reach a matcher, whose failure would
                // print them; only whether they are equal does.
                const connectionAfter = snapshot(oc.host.connectionFile);
                expect(connectionAfter.bytes.equals(connection.bytes)).toBe(true);
                expect([connectionAfter.ino, connectionAfter.mtimeNs]).toEqual([
                    connection.ino,
                    connection.mtimeNs,
                ]);
                expect(await ocFinds(ocId, OC_MEMORY)).toBe(true);
                expect(await piFinds(piId, PI_MEMORY)).toBe(true);
                // Each plugin still writes and finds a memory on the daemon the gateway used.
                const ocLaterText = "The lighthouse runbook names the on-call rotation.";
                const piLaterText = "The lighthouse alerts page the release channel.";
                const ocLater = await ocWrites(ocLaterText);
                const piLater = await piWrites(piLaterText);
                expect(await ocFinds(ocLater, ocLaterText)).toBe(true);
                expect(await piFinds(piLater, piLaterText)).toBe(true);
                // The later writes made memories of their own and left each first memory's text as it was.
                expect(new Set([ocId, piId, ocLater, piLater]).size).toBe(4);
                expect(await ocFinds(ocId, OC_MEMORY)).toBe(true);
                expect(await piFinds(piId, PI_MEMORY)).toBe(true);
            },
            SUITE_TIMEOUT_MS,
        );

        it(
            "reaches and deletes what a folder kept under its own path once the folder is a repository of its own, and not before",
            async () => {
                const checkout = join(realpathSync(join(oc.env.workdir, "..")), "shop");
                const folder = join(checkout, "api");
                mkdirSync(folder, { recursive: true });
                // An earlier release kept a folder's memory under the folder's own path. A folder is such a project until
                // the checkout gets its `.git`. Each call is a session of its own, since a session keeps its first root.
                const call = async (tool: string, input: Json) => {
                    const session = await oc.createSession(folder);
                    return (
                        await runScriptedToolCall(oc, session, { tool, input, prompt: "Go on." })
                    ).resultText;
                };
                const content = "The harbour crane is serviced on Fridays.";
                const category = "PROJECT_RULES";
                const id = createdId(
                    await call("eidnara_memory", { action: "create", content, category }),
                );
                const search = { query: "harbour", sources: ["memory"] };
                const isFound = async () => {
                    const found = await call("eidnara_search", search);
                    expect(rowFor(found, id)?.body).toBe(content);
                };
                const isMissedIn = async (root: string) => {
                    const missed = await call("eidnara_search", search);
                    expect(missed).toContain(
                        `No results found for "harbour" in the memories of ${root}.`,
                    );
                    expect(missed).not.toContain(id);
                };
                const deleteMemory = (directory: string) => {
                    const launcher = join(PAYLOAD_DIR as string, "payload/bin/eidnara-host");
                    const named = ["--workspace", "unread", "--directory", directory];
                    const args = ["workspace", "delete-memory", ...named, "--operator", "e2e"];
                    const env = { XDG_DATA_HOME: oc.env.dataDir };
                    return spawnSync(launcher, args, { encoding: "utf8", env, timeout: 30_000 });
                };
                // A delete whose copies for search still stand is `pending`, and the same command goes on with it.
                const waitUntilDeleted = async (directory: string) => {
                    let last: ReturnType<typeof deleteMemory> | undefined;
                    await waitFor(
                        "a delete that is done",
                        async () => {
                            last = deleteMemory(directory);
                            if (last.status !== 0)
                                expect(last.stdout).toContain('"state":"pending"');
                            return last.status === 0 || undefined;
                        },
                        60_000,
                        () => JSON.stringify(last),
                    );
                };
                /** What a gateway bound at the folder finds, and its answer to a Read of the folder's own memory. */
                const throughGateway = async (workspace: string) => {
                    gateway = new GatewaySession(oc.host.gateway());
                    const handle = await gateway.bind({
                        versions: [1],
                        workspace,
                        principal: "p-1",
                        host_session: "s-1",
                        sources: ["memory"],
                        operations: ["find", "read"],
                        directory: folder,
                        existing_project: true,
                    });
                    const asked = { handle, deadline_ms: 5_000 };
                    const find = { ...asked, query: "harbour", sources: ["memory"], limit: 8 };
                    const found = await gateway.exchange("find", { ...find, request_id: "f-1" });
                    const row = { source: "memory", key: id, revision: 1 };
                    const read = await gateway.exchange("read", {
                        ...asked,
                        ...row,
                        request_id: "r-1",
                    });
                    expect(await gateway.finish()).toBe(0);
                    const keys = (found.results as { key: string }[]).map(({ key }) => key);
                    return [keys, read.outcome];
                };
                await isFound();
                git(checkout, ["init", "-q"]);
                await isMissedIn(checkout);
                const rootsContent = "The harbour pilot boards at dawn.";
                const rootsId = createdId(
                    await call("eidnara_memory", {
                        action: "create",
                        content: rootsContent,
                        category,
                    }),
                );
                expect(await throughGateway("ws-below-a-root")).toEqual([[rootsId], "missing"]);
                expect(deleteMemory(folder)).toMatchObject({
                    status: 1,
                    stdout: "",
                    stderr: expect.stringContaining(`${folder} is inside ${checkout}`),
                });
                await waitUntilDeleted(checkout);

                git(folder, ["init", "-q"]);
                await isFound();
                expect(await throughGateway("ws-of-its-own")).toEqual([[id], "content"]);
                await waitUntilDeleted(folder);
                await isMissedIn(folder);
            },
            SUITE_TIMEOUT_MS,
        );
    },
);

describe.skipIf(Boolean(PAYLOAD_DIR))("a gateway beside both plugins skip visibility", () => {
    it("prints why it skips", () => {
        console.log(`[payload-e2e] SKIPPED: ${PAYLOAD_DIR_ENV} names no built payload package`);
    });
});
