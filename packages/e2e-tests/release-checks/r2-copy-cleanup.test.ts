/**
 * Standalone check for #1934. R2 itself publishes the summaries and their old copies.
 * Then the candidate opens the same disposable store. No test code deletes rows or publishes a candidate fold.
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
    peerDiagnostics,
    waitFor,
} from "../src/bedrock-peer/scenario";
import { PiRpcClient, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, PI_PLUGIN_ROOT } from "../src/pi-runner/spawn";
import type { HermeticHostStack } from "../src/rust-runner/hermetic-host";

const RUN = process.env.EIDNARA_E2E_REQUIRE_RELEASE === "1";
if (!RUN) console.log("[r2-copy-cleanup] NOT READ: set EIDNARA_E2E_REQUIRE_RELEASE=1 to run alone");
const TURN_MS = 45_000;
const SWEEP_MS = 90_000;
// Eight is the current cleanup slice size. Seed enough rows to require another pass.
const MIN_COPIES = 9;
const BALLAST = "ballast words ".repeat(400);
const WRAPUP_MARKER = "/eidnara-wrapup: ";

type Summary = {
    session_id: string;
    sequence: number;
    start_message: number;
    end_message: number;
    title: string;
    p1: string | null;
};
type Copy = {
    session_id: string;
    history_segment_seq: number;
    start_ordinal: number;
    end_ordinal: number;
    transcript_bytes: number;
};
type Total = { session_id: string; compressed_bytes: number };
type Scope = { project_root: string; harness: "pi"; session: string };

function requiredArtifact(name: string): string {
    const path = process.env[name];
    if (!path || !existsSync(path)) throw new Error(`NOT READ: ${name} must name a built artifact`);
    return realpathSync(path);
}

function readStore(dataDir: string) {
    const db = new Database(join(dataDir, "eidnara", "context", "store.db"), { readonly: true });
    try {
        db.exec("PRAGMA busy_timeout = 1000");
        // The copy rows and the trigger-maintained totals must come from one WAL snapshot.
        return db.transaction(() => ({
            // Select all fields to compare the stored summary, not just its range or title.
            summaries: db
                .query<Summary, []>("SELECT * FROM history_segments ORDER BY session_id, sequence")
                .all(),
            copies: db
                .query<Copy, []>(
                    `SELECT session_id, history_segment_seq, start_ordinal, end_ordinal, transcript_bytes
                     FROM chunk_transcripts ORDER BY session_id, history_segment_seq`,
                )
                .all(),
            totals: db
                .query<Total, []>("SELECT * FROM chunk_transcript_totals ORDER BY session_id")
                .all(),
        }))();
    } finally {
        db.close();
    }
}

async function servedSummaries(host: HermeticHostStack, scope: Scope): Promise<unknown[]> {
    const status = await host.contextRequest(scope, {
        method: "session.status",
        session_id: scope.session,
        include_history_segments_after_seq: -1,
    });
    expect(status.ok, "the session status read succeeded").toBe(true);
    if (!Array.isArray(status.history_segments))
        throw new Error("no summary page in session.status");
    expect(status.history_segments).toHaveLength(Number(status.history_segment_count));
    return status.history_segments;
}

function wrapupResults(baseDir: string): string[] {
    const path = join(baseDir, "eidnara.log");
    if (!existsSync(path)) return [];
    return readFileSync(path, "utf8")
        .split(WRAPUP_MARKER)
        .slice(1)
        .map((line) => (line.split("\n", 1)[0] ?? "").replaceAll("\\n", "\n"))
        .filter(isWrapupResult);
}

async function turn(rpc: PiRpcClient, message: string): Promise<void> {
    const stop = new AbortController();
    const end = rpc.waitForEvent((event) => event.type === "agent_end", {
        signal: stop.signal,
        timeoutMs: TURN_MS,
        label: "R2 seed prompt",
    });
    try {
        const [answer] = await Promise.all([
            rpc.sendCommand("prompt", { message }, { timeoutMs: TURN_MS }),
            end,
        ]);
        requireSuccessfulResponse(answer);
    } finally {
        stop.abort();
    }
    const answer = requireSuccessfulResponse(
        await rpc.sendCommand<{ text?: string }>("get_last_assistant_text"),
    );
    expect(answer.text, "the real Pi turn reached the fixture peer").toBe(CONVERSATION_ANSWER);
}

it.skipIf(!RUN)(
    "the candidate retires the second release's old copies without changing its summaries",
    async () => {
        if (process.env.EIDNARA_E2E_FROM_RELEASE !== "eidnara-2026.12.27")
            throw new Error("NOT READ: EIDNARA_E2E_FROM_RELEASE must name eidnara-2026.12.27 (R2)");
        const pi = detectPiPrereqs();
        if (!pi.ok) throw new Error(`NOT READ: ${pi.skipReason}`);
        const r2 = requiredArtifact("EIDNARA_E2E_RELEASE_FIXTURE");
        const r2Plugin = requiredArtifact("EIDNARA_E2E_RELEASE_PI_PLUGIN");
        if (!existsSync(join(r2Plugin, "dist", "index.js")))
            throw new Error("NOT READ: R2's packages/pi-plugin has no built dist/index.js");
        const candidate = requiredArtifact("EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN");
        expect(r2, "separately built fixture paths").not.toBe(candidate);
        expect(r2Plugin, "R2's plugin is not the candidate's").not.toBe(
            realpathSync(PI_PLUGIN_ROOT),
        );
        console.log(
            `[r2-copy-cleanup] R2 fixture ${r2}; Pi plugin ${r2Plugin}; candidate ${candidate}`,
        );

        const root = realpathSync(mkdtempSync(join(tmpdir(), "r2-copies-")));
        const dataDir = join(root, "data");
        const env = createPiIsolatedEnv();
        let product: BedrockProduct | undefined;
        let active: HermeticHostStack | undefined;
        try {
            const running = await startBedrockProduct();
            product = running;
            const { peers } = running;
            peers.live.conversationInputTokens = 500;
            peers.live.captures = [];
            rmSync(env.pluginDir, { force: true });
            symlinkSync(r2Plugin, env.pluginDir, "dir");
            const old = await running.startHost(dataDir, r2);
            active = old;
            await awaitStore(old, env.workdir);

            const rpc = new PiRpcClient({
                mockProviderURL: peers.sentinel.http1Url,
                env,
                modelContextLimit: 96_000,
                bedrock: {
                    baseUrl: peers.live.h2Url,
                    model: MODEL,
                    env: AWS_ENV,
                    anthropicSentinelUrl: peers.sentinel.http1Url,
                },
                eidnaraConfig: {
                    host: { connection_file: old.connectionFile },
                    history_summarizer: { model: MODEL_REF },
                    memory: {
                        enabled: true,
                        auto_capture: false,
                        auto_search: { enabled: false },
                        git_commit_indexing: { enabled: false },
                    },
                },
            });
            const scope: Scope = await (async () => {
                try {
                    await rpc.start();
                    const state = requireSuccessfulResponse(
                        await rpc.sendCommand<{ sessionId?: string }>("get_state"),
                    );
                    if (!state.sessionId) throw new Error("R2 Pi opened no session");
                    for (let batch = 1; batch <= 4; batch += 1) {
                        for (let n = 1; n <= 10; n += 1)
                            await turn(rpc, `cleanup-turn-${batch}-${n} ${BALLAST}`);
                        const seen = wrapupResults(env.baseDir).length;
                        requireSuccessfulResponse(
                            await rpc.sendCommand(
                                "prompt",
                                { message: "/eidnara-wrapup 4" },
                                { timeoutMs: TURN_MS },
                            ),
                        );
                        const result = await waitFor(
                            "R2 wrapup to publish real summaries",
                            () => wrapupResults(env.baseDir)[seen],
                            TURN_MS,
                            () =>
                                `${peerDiagnostics(peers)}\n${rpc.getStderr().slice(-4_000)}\n${old.hostLog().slice(-4_000)}`,
                        );
                        expect(completedWrapupRounds(result) ?? 0, result).toBeGreaterThan(0);
                        if (readStore(dataDir).copies.length >= MIN_COPIES) break;
                    }
                    return { project_root: env.workdir, harness: "pi", session: state.sessionId };
                } finally {
                    await rpc.shutdown();
                }
            })();

            const shownBefore = await servedSummaries(old, scope);
            await old.terminateHost();
            const before = readStore(dataDir);
            expect(before.summaries.length).toBeGreaterThanOrEqual(MIN_COPIES);
            expect(before.copies).toHaveLength(before.summaries.length);
            expect(shownBefore).toHaveLength(before.summaries.length);
            let through = 0;
            for (const [i, summary] of before.summaries.entries()) {
                expect(summary.session_id).toBe(scope.session);
                expect(summary.sequence).toBe(i + 1);
                expect(summary.start_message).toBe(through + 1);
                expect(summary.end_message).toBeGreaterThanOrEqual(summary.start_message);
                expect(summary.title).toBe(
                    `messages ${summary.start_message} to ${summary.end_message}`,
                );
                expect(
                    summary.p1?.trim().length ?? 0,
                    `summary ${summary.sequence} text`,
                ).toBeGreaterThan(0);
                expect(before.copies[i]).toMatchObject({
                    session_id: scope.session,
                    history_segment_seq: summary.sequence,
                    start_ordinal: summary.start_message,
                    end_ordinal: summary.end_message,
                });
                expect(before.copies[i]?.transcript_bytes ?? 0).toBeGreaterThan(0);
                through = summary.end_message;
            }
            const oldBytes = before.copies.reduce((sum, copy) => sum + copy.transcript_bytes, 0);
            expect(before.totals).toEqual([
                { session_id: scope.session, compressed_bytes: oldBytes },
            ]);
            console.log(
                `[r2-copy-cleanup] R2 wrote ${before.copies.length} copies (${oldBytes} bytes)`,
            );
            const historyCalls = () =>
                peers.closure.requests.filter(({ caller }) => caller === "history_summarizer")
                    .length;
            const r2Calls = historyCalls();
            expect(r2Calls, "R2 sent a real summarizer request").toBeGreaterThan(0);

            // R3's background loop must do the work without a new turn, fold or cleanup request.
            const updated = await running.startHost(dataDir, candidate);
            active = updated;
            await awaitStore(updated, env.workdir);
            let remaining = before.copies.length;
            const after = await waitFor(
                "candidate background cleanup to leave no old copies",
                () => {
                    const snapshot = readStore(dataDir);
                    remaining = snapshot.copies.length;
                    expect(snapshot.summaries, "cleanup never changes a summary").toEqual(
                        before.summaries,
                    );
                    return remaining === 0 ? snapshot : undefined;
                },
                SWEEP_MS,
                () => `remaining copies: ${remaining}\n${updated.hostLog().slice(-6_000)}`,
            );
            expect(after.totals).toEqual([{ session_id: scope.session, compressed_bytes: 0 }]);
            expect(await servedSummaries(updated, scope)).toEqual(shownBefore);
            expect(historyCalls(), "the candidate never called the history model").toBe(r2Calls);
            expect(peers.sentinel.requests).toEqual([]);
            console.log(
                `[r2-copy-cleanup] ${before.copies.length} -> 0 old copies; ${after.summaries.length} summaries unchanged and read by both releases`,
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
    600_000,
);
