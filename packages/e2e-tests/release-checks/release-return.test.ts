/**
 * Standalone release check on a disposable store, not a live downgrade procedure.
 * Set EIDNARA_E2E_REQUIRE_RELEASE=1 and EIDNARA_E2E_FROM_RELEASE to one of `RELEASES`.
 * The driver supplies a fixture and built Pi plugin from that release, and from the candidate.
 * Finish capture before changing binaries: this check does not carry queued or frozen plans across a boot.
 */

import { Database } from "bun:sqlite";
import { expect, it } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { CONVERSATION_ANSWER } from "../src/bedrock-peer/answers";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import {
    AWS_ENV,
    completedWrapupRounds,
    isWrapupResult,
    MODEL,
    MODEL_REF,
    type Peers,
    peerDiagnostics,
    waitFor,
} from "../src/bedrock-peer/scenario";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { PiRpcClient, type PiState, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_PLUGIN_ROOT,
    type PiIsolatedEnv,
} from "../src/pi-runner/spawn";
import type { HermeticHostStack } from "../src/rust-runner/hermetic-host";
import {
    type Rule,
    requestsFor,
    scriptedCaptures,
    shownAs,
    standingRules,
    storedStatements,
} from "../src/standing-rules";

const RUN = process.env.EIDNARA_E2E_REQUIRE_RELEASE === "1";
if (!RUN) console.log("[release-return] NOT READ: set EIDNARA_E2E_REQUIRE_RELEASE=1 to run alone");

const RELEASES = ["contract-release-1", "eidnara-2026.12.27", "eidnara-2026.12.27.2"] as const;

function earlierRelease(): (typeof RELEASES)[number] {
    const from = RELEASES.find((name) => name === process.env.EIDNARA_E2E_FROM_RELEASE);
    if (from === undefined)
        throw new Error(
            `NOT READ: EIDNARA_E2E_FROM_RELEASE must name one of ${RELEASES.join(", ")}`,
        );
    return from;
}
const WAIT_MS = 45_000;
const BALLAST = "ballast words ".repeat(400);
const WRAPUP_MARKER = "/eidnara-wrapup: ";
const HISTORY = /<(session-history(?:-since)?)>([\s\S]*?)<\/\1>/g;
const MARKER = /\brr-message-\d{4}\b|bedrock peer answer/g;

const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });
const FIRST = rule("Name every temporary file with the prefix rrfirst.");
const SECOND = rule("Put every experimental report in the trials directory.");
const THIRD = rule("Use one sentence for every fixture description.");
const RULES = [FIRST, SECOND, THIRD];

type Build = Readonly<{ fixture: string; plugin: string }>;
type Session = Readonly<{ id: string; file: string }>;
type Identity = { project_root: string; harness: "pi"; session: string };
interface Fold {
    sequence: number;
    start_message: number;
    end_message: number;
    start_message_id: string;
    end_message_id: string;
    title: string;
}

function requiredArtifact(name: string): string {
    const path = process.env[name];
    if (!path || !existsSync(path)) throw new Error(`NOT READ: ${name} must name a built artifact`);
    return realpathSync(path);
}

function artifacts(): { release: Build; head: Build } {
    const pi = detectPiPrereqs();
    if (!pi.ok) throw new Error(`NOT READ: ${pi.skipReason}`);
    const release = {
        fixture: requiredArtifact("EIDNARA_E2E_RELEASE_FIXTURE"),
        plugin: requiredArtifact("EIDNARA_E2E_RELEASE_PI_PLUGIN"),
    };
    const head = {
        fixture: requiredArtifact("EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN"),
        plugin: realpathSync(PI_PLUGIN_ROOT),
    };
    if (!existsSync(join(release.plugin, "dist", "index.js")))
        throw new Error("NOT READ: release Pi plugin has no built dist/index.js");
    expect(release.fixture, "two independently built fixtures").not.toBe(head.fixture);
    expect(release.plugin, "the older process does not load the head plugin").not.toBe(head.plugin);
    return { release, head };
}

const identity = (env: PiIsolatedEnv, session: string): Identity => ({
    project_root: env.workdir,
    harness: "pi",
    session,
});
const piState = async (rpc: PiRpcClient): Promise<PiState> =>
    requireSuccessfulResponse(await rpc.sendCommand<PiState>("get_state"));

async function sessionId(rpc: PiRpcClient): Promise<string> {
    const { sessionId } = await piState(rpc);
    if (!sessionId) throw new Error("Pi did not open a session");
    return sessionId;
}

async function withPi<T>(
    product: BedrockProduct,
    env: PiIsolatedEnv,
    host: HermeticHostStack,
    capture: boolean,
    saved: Session | undefined,
    steps: (rpc: PiRpcClient) => Promise<T>,
): Promise<T> {
    const { peers } = product;
    const rpc = new PiRpcClient({
        mockProviderURL: peers.sentinel.http1Url,
        env,
        // The scripted summaries can quote the ballast, so leave room without real provider work.
        modelContextLimit: 96_000,
        bedrock: {
            baseUrl: peers.live.h2Url,
            model: MODEL,
            env: AWS_ENV,
            anthropicSentinelUrl: peers.sentinel.http1Url,
        },
        eidnaraConfig: {
            host: { connection_file: host.connectionFile },
            history_summarizer: { model: MODEL_REF },
            memory: {
                enabled: true,
                auto_capture: capture,
                auto_search: { enabled: false },
                git_commit_indexing: { enabled: false },
            },
        },
    });
    try {
        await rpc.start();
        if (saved) {
            const switched = requireSuccessfulResponse(
                await rpc.sendCommand<{ cancelled?: boolean }>("switch_session", {
                    sessionPath: saved.file,
                }),
            );
            expect(switched?.cancelled).not.toBe(true);
            const current = await piState(rpc);
            expect(current.sessionId, "resume the original session, not a new one").toBe(saved.id);
            expect(current.sessionFile, "resume the original transcript file").toBe(saved.file);
        }
        return await steps(rpc);
    } finally {
        await rpc.shutdown();
    }
}

async function prompt(
    rpc: PiRpcClient,
    peers: Peers,
    text: string,
): Promise<CapturedBedrockRequest> {
    const signal = new AbortController();
    const end = rpc.waitForEvent(({ type }) => type === "agent_end", {
        signal: signal.signal,
        timeoutMs: WAIT_MS,
        label: "release return prompt",
    });
    try {
        const [reply] = await Promise.all([
            rpc.sendCommand("prompt", { message: text }, { timeoutMs: WAIT_MS }),
            end,
        ]);
        requireSuccessfulResponse(reply);
    } finally {
        signal.abort();
    }
    const answer = requireSuccessfulResponse(
        await rpc.sendCommand<{ text?: string }>("get_last_assistant_text"),
    );
    expect(answer.text, "the local peer's response reached Pi").toBe(CONVERSATION_ANSWER);
    const requests = requestsFor(peers.live, text);
    expect(requests, "the named prompt reached a real provider boundary once").toHaveLength(1);
    const request = requests[0];
    if (!request?.request || request.status !== 200)
        throw new Error(`no successful conversation request\n${peerDiagnostics(peers)}`);
    return request;
}

function storeReader(dataDir: string): Database {
    const db = new Database(join(dataDir, "eidnara", "context", "store.db"), { readonly: true });
    db.exec("PRAGMA busy_timeout = 1000");
    return db;
}

/** On a refusal, describe only queue state, never the retained prompt or frozen plan. */
function captureJobs(dataDir: string): string {
    try {
        const db = storeReader(dataDir);
        try {
            return JSON.stringify(
                db
                    .query(`SELECT session_id, message_id, role,
                       CASE WHEN commit_seq IS NOT NULL THEN 'completed'
                            WHEN abandoned_at_ms IS NOT NULL THEN 'abandoned'
                            WHEN prepared_json IS NOT NULL THEN 'prepared'
                            ELSE 'pending' END AS state,
                       attempts, failures, last_error, created_at_ms, retry_at_ms, paused_until_ms,
                       max(retry_at_ms, paused_until_ms) AS next_at_ms
                  FROM memory_capture_jobs
                 ORDER BY (commit_seq IS NULL AND abandoned_at_ms IS NULL) DESC, rowid
                 LIMIT 64`)
                    .all(),
            );
        } finally {
            db.close();
        }
    } catch (error) {
        return `could not read the fixture queue: ${String(error)}`;
    }
}

function captureStatus(host: HermeticHostStack, scope: Identity): Promise<Record<string, unknown>> {
    return host.contextRequest(scope, {
        method: "memory.capture.status",
        session_id: scope.session,
    });
}

async function drained(
    host: HermeticHostStack,
    scope: Identity,
    dataDir: string,
    step: string,
): Promise<void> {
    let last: Record<string, unknown> | undefined;
    const diagnostics = () =>
        `status=${JSON.stringify(last)} now_ms=${Date.now()}\nmemory_capture_jobs=${captureJobs(dataDir)}\n${host.hostLog().slice(-4_000)}`;
    await waitFor(
        `${step}: no capture job or prepared plan crosses the version boundary`,
        async () => {
            const status = await captureStatus(host, scope);
            last = status;
            if (status.state !== "available" || status.failed !== 0)
                throw new Error(`${step}: capture cannot drain\n${diagnostics()}`);
            return status.pending === 0 && status.prepared === 0 ? true : undefined;
        },
        WAIT_MS,
        diagnostics,
    );
}

async function writeRule(
    product: BedrockProduct,
    env: PiIsolatedEnv,
    host: HermeticHostStack,
    dataDir: string,
    fact: Rule,
): Promise<void> {
    product.peers.live.captures = scriptedCaptures([fact]);
    try {
        await withPi(product, env, host, true, undefined, async (rpc) => {
            const scope = identity(env, await sessionId(rpc));
            await prompt(rpc, product.peers, fact.typed);
            await waitFor(
                `approval of ${fact.typed}`,
                async () => {
                    const stored = await storedStatements(host, scope).catch(() => undefined);
                    return stored?.get(shownAs(fact)) === "visible" ? true : undefined;
                },
                WAIT_MS,
                () => `${peerDiagnostics(product.peers)}\n${host.hostLog().slice(-4_000)}`,
            );
            await drained(host, scope, dataDir, `rule writer (${fact.typed})`);
        });
    } finally {
        product.peers.live.captures = [];
    }
}

async function folds(host: HermeticHostStack, scope: Identity): Promise<Fold[]> {
    const status = await host.contextRequest(scope, {
        method: "session.status",
        session_id: scope.session,
        include_history_segments_after_seq: -1,
    });
    if (!Array.isArray(status.history_segments))
        throw new Error("the daemon did not read its folds");
    const rows = (status.history_segments as Fold[]).map(
        ({ sequence, start_message, end_message, start_message_id, end_message_id, title }) => ({
            sequence,
            start_message,
            end_message,
            start_message_id,
            end_message_id,
            title,
        }),
    );
    expect(rows).toHaveLength(Number(status.history_segment_count));
    return rows;
}

function cacheRow(dataDir: string, session: string) {
    const db = storeReader(dataDir);
    try {
        const row = db
            .query<{ version: number; runs: string | null }, [string]>(
                `SELECT row_version AS version, json_extract(meta, '$.history_identity_runs') AS runs
               FROM cache_state WHERE session_id=?`,
            )
            .get(session);
        if (row === null)
            throw new Error(`the daemon did not persist the continuing session ${session}`);
        expect(row.version).toBeGreaterThan(0);
        return row;
    } finally {
        db.close();
    }
}

function assertFoldIdentity(json: string | null, rows: readonly Fold[], label: string): void {
    if (json === null) throw new Error(`${label}: no durable fold identity runs`);
    const runs = JSON.parse(json) as [number, number][];
    expect(runs.length, `${label}: durable identity runs are not empty`).toBeGreaterThan(0);
    for (const { sequence } of rows)
        expect(
            runs.some(([first, last]) => first <= sequence && sequence <= last),
            `${label}: fold ${sequence} has a durable identity proof`,
        ).toBe(true);
}

function wrapupResults(env: PiIsolatedEnv): string[] {
    const log = join(env.baseDir, "eidnara.log");
    if (!existsSync(log)) return [];
    return readFileSync(log, "utf8")
        .split(WRAPUP_MARKER)
        .slice(1)
        .map((entry) => (entry.split("\n", 1)[0] ?? "").replaceAll("\\n", "\n"))
        .filter(isWrapupResult);
}

async function publishFold(
    rpc: PiRpcClient,
    env: PiIsolatedEnv,
    host: HermeticHostStack,
    scope: Identity,
    before: readonly Fold[],
): Promise<Fold[]> {
    const seen = wrapupResults(env).length;
    requireSuccessfulResponse(
        await rpc.sendCommand("prompt", { message: "/eidnara-wrapup 4" }, { timeoutMs: WAIT_MS }),
    );
    const result = await waitFor(
        "a settled wrapup",
        () => wrapupResults(env)[seen],
        WAIT_MS,
        () => host.hostLog().slice(-4_000),
    );
    expect(completedWrapupRounds(result) ?? 0, result).toBeGreaterThan(0);
    const after = await folds(host, scope);
    expect(after.length, "this build wrote new fold rows").toBeGreaterThan(before.length);
    expect(after.slice(0, before.length), "no older fold was replaced").toEqual([...before]);
    return after;
}

const marks = (text: string): string[] => text.match(MARKER) ?? [];

/** One numbered interval a local model call actually read, independent of its rendered summary. */
function sourceReads(call: CapturedBedrockRequest): Map<number, string> {
    const read = new Map<number, string>();
    if (call.caller !== "history_summarizer" || call.status !== 200) return read;
    const input = /<new_messages>([\s\S]*?)<\/new_messages>/.exec(
        call.request?.messages ?? "",
    )?.[1];
    for (const [, start, end, text] of (input ?? "").matchAll(
        /^\[(\d+)(?:-(\d+))?\] [^:\n]*: (.*)$/gm,
    )) {
        const first = Number(start);
        const last = end === undefined ? first : Number(end);
        const held = marks(text ?? "");
        if (held.length !== last - first + 1) continue;
        for (const [offset, value] of held.entries()) read.set(first + offset, value);
    }
    return read;
}

/** Each message is either in a fold whose producer read it or in the exact raw suffix. */
function checkHistory(
    label: string,
    request: CapturedBedrockRequest,
    expected: readonly string[],
    stored: readonly Fold[],
    reads: readonly Map<number, string>[],
): number {
    const text = request.request?.messages ?? "";
    const rendered = [...text.matchAll(HISTORY)].flatMap((wrapper) => [
        ...(wrapper[2] ?? "").matchAll(/^## (\d+)-(\d+) · [^\n]*?messages (\d+) to (\d+)\s*$/gm),
    ]);
    expect(rendered.length, `${label}: a fold is on the provider request`).toBeGreaterThan(0);
    // A request over the history's budget leaves the oldest summaries out. Those stay in the store, whole and in order.
    const left = Number(rendered[0]?.[1] ?? 1) - 1;
    let through = 0;
    for (const row of [...stored].sort((a, b) => a.start_message - b.start_message)) {
        if (row.end_message > left) break;
        expect(row.start_message, `${label}: a stored fold for each message left out`).toBe(
            through + 1,
        );
        through = row.end_message;
    }
    expect(through, `${label}: stored folds cover what the request leaves out`).toBe(left);
    if (left > 0)
        console.log(`[release return] ${label}: messages 1-${left} stand in stored folds alone`);
    for (const [, start, end, titleStart, titleEnd] of rendered) {
        const first = Number(start);
        const last = Number(end);
        expect(first, `${label}: no repeated or missing covered ordinal`).toBe(through + 1);
        expect(last).toBeGreaterThanOrEqual(first);
        expect(last, `${label}: the current prompt remains raw`).toBeLessThan(expected.length);
        expect([titleStart, titleEnd]).toEqual([start, end]);
        expect(
            stored.some(
                (row) =>
                    row.start_message === first &&
                    row.end_message === last &&
                    row.title === `messages ${first} to ${last}`,
            ),
            `${label}: the rendered range was durable before the request`,
        ).toBe(true);
        expect(
            reads.some((read) =>
                expected
                    .slice(first - 1, last)
                    .every((mark, offset) => read.get(first + offset) === mark),
            ),
            `${label}: a prior model read all rows of ${first}-${last}`,
        ).toBe(true);
        through = last;
    }
    expect(marks(text.replace(HISTORY, "")), `${label}: the exact raw suffix`).toEqual(
        expected.slice(through),
    );
    return through;
}

function assertRules(
    label: string,
    request: CapturedBedrockRequest,
    present: readonly Rule[],
): void {
    const shown = standingRules(request);
    for (const fact of RULES) {
        expect(
            shown.filter((entry) => entry === shownAs(fact)),
            `${label}: ${fact.typed}`,
        ).toHaveLength(present.includes(fact) ? 1 : 0);
    }
}

it.skipIf(!RUN)(
    "the selected prior release reopens and writes the same store after the candidate",
    async () => {
        const from = earlierRelease();
        const { release, head } = artifacts();
        console.log(`[release return] ${from} -> candidate -> ${from} -> candidate`);
        console.log(
            `[release return] prior fixture ${release.fixture}; Pi plugin ${release.plugin}`,
        );
        console.log(`[release return] candidate fixture ${head.fixture}; Pi plugin ${head.plugin}`);
        const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-")));
        const dataDir = join(root, "data");
        const env = createPiIsolatedEnv();
        let product: BedrockProduct | undefined;
        let active: HermeticHostStack | undefined;
        try {
            const running = await startBedrockProduct();
            product = running;
            const { peers } = running;
            peers.live.conversationInputTokens = 500;
            const boot = async (build: Build): Promise<HermeticHostStack> => {
                await active?.terminateHost();
                rmSync(env.pluginDir, { force: true });
                symlinkSync(build.plugin, env.pluginDir, "dir");
                const host = await running.startHost(dataDir, build.fixture);
                active = host;
                await awaitStore(host, env.workdir);
                return host;
            };
            const history: string[] = [];
            const turn = async (rpc: PiRpcClient, padding: string) => {
                const marker = `rr-message-${String(history.length + 1).padStart(4, "0")}`;
                const request = await prompt(rpc, peers, `${marker} ${padding}`);
                const expected = [...history, marker];
                history.push(marker, CONVERSATION_ANSWER);
                return { request, expected };
            };
            const check = async (
                rpc: PiRpcClient,
                label: string,
                known: readonly Fold[],
                present: readonly Rule[],
            ) => {
                const read = peers.closure.requests.map(sourceReads);
                const { request, expected } = await turn(rpc, "Continue the same conversation.");
                assertRules(label, request, present);
                return checkHistory(label, request, expected, known, read);
            };
            const fill = async (rpc: PiRpcClient) => {
                for (let i = 0; i < 10; i += 1) await turn(rpc, BALLAST);
            };

            // Write a rule in one session and a fold in another. Keep Pi's actual file.
            const old = await boot(release);
            await writeRule(running, env, old, dataDir, FIRST);
            const fromRelease = await withPi(running, env, old, false, undefined, async (rpc) => {
                const id = await sessionId(rpc);
                const scope = identity(env, id);
                await fill(rpc);
                const known = await publishFold(rpc, env, old, scope, []);
                await check(rpc, `${from} before upgrade`, known, [FIRST]);
                const state = await piState(rpc);
                expect(state.sessionId).toBe(id);
                if (!state.sessionFile || !existsSync(state.sessionFile))
                    throw new Error("Pi did not save the transcript");
                const file = realpathSync(state.sessionFile);
                if (!file.startsWith(`${env.baseDir}/`))
                    throw new Error("the transcript is not in the isolated Pi home");
                return { saved: { id, file }, known };
            });
            const { saved } = fromRelease;
            const scope = identity(env, saved.id);
            const handoff = async (host: HermeticHostStack, step: string): Promise<void> => {
                const status = await captureStatus(host, scope);
                if (
                    status.state === "available" &&
                    status.failed === 0 &&
                    (Number(status.pending) > 0 || Number(status.prepared) > 0)
                ) {
                    // A paused history session can have queued assistant rows. Wake the drain in a
                    // separate capture-enabled session to keep the conversation and rule oracle fixed.
                    peers.live.captures = [];
                    await withPi(running, env, host, true, undefined, async (rpc) => {
                        expect(await sessionId(rpc)).not.toBe(saved.id);
                        await prompt(rpc, peers, `Queue wake for ${step}.`);
                        await drained(host, scope, dataDir, `${step} after waking capture`);
                    });
                }
                // Check again after closing the Pi process; no frozen plan may cross the boot.
                await drained(host, scope, dataDir, step);
            };
            await handoff(old, `${from} to candidate`);
            const oldRow = cacheRow(dataDir, saved.id);
            if (from === "contract-release-1") {
                expect(oldRow.runs, "release 1 predates the durable fold identity runs").toBeNull();
            } else {
                assertFoldIdentity(oldRow.runs, fromRelease.known, from);
            }
            console.log(`[release return] ${from}: rule, fold and continued transcript proved`);

            // Head: first read the release's history, then write a rule and a new proved fold.
            const upgraded = await boot(head);
            expect(await folds(upgraded, scope)).toEqual(fromRelease.known);
            await withPi(running, env, upgraded, false, saved, (rpc) =>
                check(rpc, `candidate opens ${from}`, fromRelease.known, [FIRST]),
            );
            await writeRule(running, env, upgraded, dataDir, SECOND);
            const fromHead = await withPi(running, env, upgraded, false, saved, async (rpc) => {
                const before = await folds(upgraded, scope);
                expect(before).toEqual(fromRelease.known);
                await fill(rpc);
                const known = await publishFold(rpc, env, upgraded, scope, before);
                // Publication does not advance the rendered boundary at low pressure. Request
                // the same soft refresh as /eidnara-flush and observe it at the provider.
                const flush = await upgraded.contextRequest(scope, {
                    method: "session.flush",
                    session_id: scope.session,
                });
                expect(flush, "the live session is armed for one refresh").toMatchObject({
                    ok: true,
                    armed: true,
                });
                const through = await check(rpc, "head after writing", known, [FIRST, SECOND]);
                expect(through, "the head used a fold it wrote").toBeGreaterThan(
                    before.at(-1)?.end_message ?? 0,
                );
                return known;
            });
            await handoff(upgraded, `candidate to ${from}`);
            const headRow = cacheRow(dataDir, saved.id);
            expect(headRow.version).toBeGreaterThan(oldRow.version);
            assertFoldIdentity(headRow.runs, fromHead.slice(fromRelease.known.length), "candidate");
            console.log(
                "[release return] candidate: read prior history, wrote rule and proved fold",
            );

            // No copy or refeed. The prior release reads both rules and the same history.
            console.log(`[release return] rollback begins: ${from} opens the candidate's store`);
            const returned = await boot(release);
            expect(cacheRow(dataDir, saved.id).version).toBeGreaterThanOrEqual(headRow.version);
            expect(await folds(returned, scope)).toEqual(fromHead);
            await withPi(running, env, returned, false, saved, (rpc) =>
                check(rpc, `${from} reopens candidate`, fromHead, [FIRST, SECOND]),
            );
            await writeRule(running, env, returned, dataDir, THIRD);
            expect(await folds(returned, scope)).toEqual(fromHead);
            await handoff(returned, `${from} to candidate again`);
            const returnRow = cacheRow(dataDir, saved.id);
            expect(returnRow.version, `${from} updated the continuing session`).toBeGreaterThan(
                headRow.version,
            );
            console.log(`[release return] ${from} again: history covered; third rule written`);

            if (from !== "contract-release-1") {
                assertFoldIdentity(returnRow.runs, fromHead, `${from} after return`);
            }

            // Head again: the same transcript and the rule written after the rollback both stand.
            const reopened = await boot(head);
            expect(await folds(reopened, scope)).toEqual(fromHead);
            await withPi(running, env, reopened, false, saved, (rpc) =>
                check(rpc, `candidate reopens ${from} writes`, fromHead, RULES),
            );
            expect(cacheRow(dataDir, saved.id).version).toBeGreaterThan(returnRow.version);
            await handoff(reopened, "head final drain");
            expect(peers.sentinel.requests).toEqual([]);
            console.log(
                `[release return] ${from}: 4 clean boots, 3 rule writes, ${fromHead.length} durable fold rows, ${history.length} transcript rows`,
            );
        } finally {
            try {
                await active?.stop();
                rmSync(root, { recursive: true, force: true });
            } finally {
                await product?.stop();
                rmSync(env.baseDir, { recursive: true, force: true });
            }
        }
    },
    300_000,
);
