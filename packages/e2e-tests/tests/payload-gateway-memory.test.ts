/**
 * A gateway beside both plugins on one daemon of the built payload. The daemon is first started with no harness,
 * and an OpenCode session and a Pi session reach it through an explicit connection file and each write a memory
 * with their own tool. Unlike the payload test of fused search, which gives each harness a project of its own, both
 * sessions run in one project here: a gateway process holds one binding, and the contract's answers under the
 * mapped workspace must hold both plugins' memories. OpenCode runs at the root of a Git repository and Pi in a
 * directory under it, so both bind the repository's root, and Bind maps the workspace from Pi's own directory.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { type ChildProcessWithoutNullStreams, execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { disposeAll } from "../src/harness-primitives";
import { PiTestHarness } from "../src/pi-harness";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { missingPayloadFiles, PAYLOAD_DIR_ENV, PayloadHost } from "../src/rust-runner/payload-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const PAYLOAD_DIR = process.env[PAYLOAD_DIR_ENV];
const SUITE_TIMEOUT_MS = 600_000;
const ANSWER_TIMEOUT_MS = 30_000;
const BIND_ATTEMPTS = 50;
const BIND_RESEND_MS = 10;

/** Both memories hold the query's one word, so one Find of the mapped workspace ranks both. */
const QUERY = "lighthouse";
const OC_MEMORY = "The lighthouse deploy checklist lives in the release folder.";
const PI_MEMORY = "The lighthouse dashboard lists the flaky suites every Monday.";

function createdId(resultText: string): string {
    const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(resultText)?.[1];
    if (!id) throw new Error(`memory create returned no object: ${resultText}`);
    return id;
}

/** Whether a plugin's search answer holds the row of `objectId`. */
function holdsRow(result: string, objectId: string): boolean {
    return result.includes(` id=${objectId} `);
}

type Answer = Record<string, unknown>;

/** One gateway process, driven by the request lines this file writes on its standard input. */
class GatewaySession {
    private readonly lines: AsyncIterator<string>;
    private readonly exit: Promise<number | null>;
    private stderr = "";

    constructor(private readonly child: ChildProcessWithoutNullStreams) {
        this.lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
        child.stderr.on("data", (chunk: Buffer) => {
            this.stderr += chunk.toString();
        });
        this.exit = new Promise((resolve) => child.on("exit", (code) => resolve(code)));
    }

    /** Writes `request` as one line and returns the answer line the gateway writes for it. */
    async exchange(request: Answer): Promise<Answer> {
        this.child.stdin.write(`${JSON.stringify(request)}\n`);
        let timer: ReturnType<typeof setTimeout> | undefined;
        const timeout = new Promise<never>((_, reject) => {
            timer = setTimeout(
                () => reject(new Error(`no answer line; standard error: ${this.stderr}`)),
                ANSWER_TIMEOUT_MS,
            );
        });
        try {
            const next = await Promise.race([this.lines.next(), timeout]);
            if (next.done) throw new Error(`the gateway ended; standard error: ${this.stderr}`);
            return JSON.parse(next.value) as Answer;
        } finally {
            clearTimeout(timer);
        }
    }

    /**
     * Sends Bind with `request` and returns the handle. The plugins' two sessions hold four of the payload daemon's
     * five connections, and the daemon counts a connection that closed a few milliseconds ago, so a Bind right
     * behind a close can be refused `daemon_unreachable`, the contract's one retryable refusal. Only that refusal is
     * sent again, each time with a request id of its own. The resend stands in for the gateway's own connect retry,
     * which the Bind retry ticket (#1363) adds; the merge that brings that change removes it.
     */
    async bind(request: Answer): Promise<string> {
        for (let attempt = 1; attempt <= BIND_ATTEMPTS; attempt++) {
            const answer = await this.exchange({
                bind: { request_id: `b-${attempt}`, ...request },
            });
            if (typeof answer.handle === "string") return answer.handle;
            if (answer.refusal !== "daemon_unreachable") {
                throw new Error(`Bind was refused: ${JSON.stringify(answer)}`);
            }
            await Bun.sleep(BIND_RESEND_MS);
        }
        throw new Error(`Bind stayed daemon_unreachable; standard error: ${this.stderr}`);
    }

    /** Closes the input and returns the exit code. */
    async finish(): Promise<number | null> {
        this.child.stdin.end();
        return this.exit;
    }
}

describe.skipIf(!PAYLOAD_DIR)(
    "a gateway beside both plugins on a daemon of the built payload",
    () => {
        let oc: RustTestHarness<PayloadHost>;
        let pi: PiTestHarness;
        let piBase: string | undefined;

        beforeAll(async () => {
            const payload = PAYLOAD_DIR as string;
            expect(missingPayloadFiles(payload), `${PAYLOAD_DIR_ENV}=${payload}`).toEqual([]);
            expect(rustPrereqs.skipReason ?? "present").toBe("present");
            expect(detectPiPrereqs().skipReason ?? "present").toBe("present");
            oc = await RustTestHarness.createWithHost({}, async (env) => {
                execFileSync("git", ["init", "-q", env.workdir]);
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
                await disposeAll([pi, oc]);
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
                const ocSearch = async () =>
                    (
                        await runScriptedToolCall(oc, ocSession, {
                            tool: "eidnara_search",
                            input: search,
                            prompt: "Search project memory.",
                        })
                    ).resultText;
                const piSearch = () => runScriptedPiToolCall(pi, "eidnara_search", search);

                const ocId = createdId(
                    (
                        await runScriptedToolCall(oc, ocSession, {
                            tool: "eidnara_memory",
                            input: memory(OC_MEMORY),
                            prompt: "Record this project rule.",
                        })
                    ).resultText,
                );
                const piId = createdId(
                    await runScriptedPiToolCall(pi, "eidnara_memory", memory(PI_MEMORY)),
                );
                expect(holdsRow(await ocSearch(), ocId)).toBe(true);
                expect(holdsRow(await piSearch(), piId)).toBe(true);

                // The daemon was first started with no harness, so its selection names neither.
                const selectionFile = join(
                    managedSubtreePath(oc.env.dataDir),
                    "harness-closures",
                    "active-selection.json",
                );
                const selection = readFileSync(selectionFile);
                const selected = JSON.parse(selection.toString()) as Answer;
                expect(Object.keys(selected)).not.toContain("opencode");
                expect(Object.keys(selected)).not.toContain("pi");
                // The connection file's record holds the daemon id.
                const connection = readFileSync(oc.host.connectionFile);

                const gateway = new GatewaySession(oc.host.gateway());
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
                const found = await gateway.exchange({
                    find: {
                        request_id: "f-1",
                        handle,
                        query: QUERY,
                        sources: ["memory"],
                        limit: 8,
                        deadline_ms: 5_000,
                    },
                });
                expect(found.sources).toEqual([
                    { source: "memory", outcome: "complete", freshness: "current" },
                ]);
                const results = found.results as { key: string; revision: number }[];
                expect(results.map((result) => result.key).sort()).toEqual([ocId, piId].sort());
                const written = new Map([
                    [ocId, OC_MEMORY],
                    [piId, PI_MEMORY],
                ]);
                for (const [index, result] of results.entries()) {
                    const read = await gateway.exchange({
                        read: {
                            request_id: `r-${index + 1}`,
                            handle,
                            source: "memory",
                            key: result.key,
                            revision: result.revision,
                            deadline_ms: 5_000,
                        },
                    });
                    expect(read.outcome).toBe("content");
                    expect((read.content as Answer).summary).toBe(written.get(result.key));
                }
                expect(await gateway.finish()).toBe(0);

                expect(readFileSync(selectionFile)).toEqual(selection);
                expect(readFileSync(oc.host.connectionFile)).toEqual(connection);
                expect(holdsRow(await ocSearch(), ocId)).toBe(true);
                expect(holdsRow(await piSearch(), piId)).toBe(true);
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
