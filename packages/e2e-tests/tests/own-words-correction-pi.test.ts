/**
 * A correction as a person says it, in Pi: "No, the other one." The README says of a correction that "the session says
 * behind the turn which rule it replaced, and says so too where your correction was kept for search alone and replaced
 * nothing". Here the reader of her message names the stored rule as the one that her sentence replaces, and her
 * sentence shares no word with that rule, so the daemon replaces nothing and keeps both.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { waitFor } from "../src/bedrock-peer/scenario";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { type StoredRow, storedRows } from "../src/standing-rules";

const active = rustPrereqs.ok && detectPiPrereqs().ok && detectHarnessRuntimeSources().ok;

const DECISION = "Name every temporary file with the prefix zq17.";
const CORRECTION = "No, the other one.";
const stated = (text: string): string => `User stated: ${text}`;

describe.skipIf(!active)("a correction that shares no word with the rule, in Pi", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    let dataDir: string | undefined;
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;
    /** The id under which the store kept the decision. */
    let decision = "";
    /** What the store holds behind the correction's turn. */
    let rows: StoredRow[] = [];
    /** What Pi showed unasked in the session of the correction. */
    let told: string[] = [];

    beforeAll(async () => {
        product = await startBedrockProduct();
        // The reader gives each of the two sentences that a message states, and names the decision as the rule that the
        // correction replaces: the answer of a reader that understood her.
        product.peers.live.says = (caller, { lastUser }) =>
            caller === "memory_capture"
                ? captureAnswer(lastUser, [
                      { category: "PROJECT_RULES", quote: DECISION },
                      { category: "PROJECT_RULES", quote: CORRECTION, replaces: DECISION },
                  ])
                : undefined;
        dataDir = mkdtempSync(join(tmpdir(), "eidnara-own-words-"));
        env = createPiIsolatedEnv();
        host = await product.startHost(dataDir, await buildDirectHostFixture());
        await awaitStore(host, env.workdir);
        const on = host;
        talk = piTalk(product.peers, env, host);
        const holds = async (session: string, text: string) => {
            const read = await storedRows(on, talk?.identity(session) as never);
            return read.some(({ summary }) => summary === stated(text)) ? read : undefined;
        };
        const first = await talk.open();
        await talk.prompt(DECISION);
        const said = () => talk?.diagnostics() ?? "";
        const morning = await waitFor(
            "the decision stored",
            () => holds(first, DECISION),
            120_000,
            said,
        );
        decision = morning.find(({ summary }) => summary === stated(DECISION))?.id ?? "";
        await talk.close();

        const before = talk.notices.length;
        const second = await talk.open();
        await talk.prompt(CORRECTION);
        rows = await waitFor(
            "the correction stored",
            () => holds(second, CORRECTION),
            120_000,
            said,
        );
        // The notice comes behind the turn and not with the row. Where none comes, the second case says so.
        for (let waits = 0; waits < 120 && !told.join().includes(decision); waits += 1) {
            await Bun.sleep(500);
            told = talk.notices.slice(before);
        }
    }, 600_000);

    afterAll(async () => {
        await talk?.close().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
        for (const dir of [dataDir, env?.baseDir])
            if (dir) rmSync(dir, { recursive: true, force: true });
    });

    it("leaves the first rule standing, and keeps her sentence beside it", () => {
        expect(rows.map(({ summary }) => summary).sort()).toEqual(
            [stated(DECISION), stated(CORRECTION)].sort(),
        );
    });

    it("tells the session which rule her correction did not replace", () => {
        // A build that says nothing fails here, and so does one whose notice names no rule or has none of its words.
        expect(decision).toMatch(/^mem_[0-9a-f]{32}$/);
        expect(told.join("\n")).toContain(`${decision}\n  "${DECISION}`);
    });
});
