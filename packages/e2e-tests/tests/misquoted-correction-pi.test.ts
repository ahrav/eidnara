/**
 * A correction whose reading for memory fails on the model's answer, in Pi. The README says: "When a call for memory
 * fails, Pi with a UI says so at the first one and OpenCode at a project's third, each once per process, with the kind
 * of cause". Here the reader of her messages answers each one well but the correction, which it gives back with one word
 * of its own ("temp" for her "temporary"), so the daemon refuses that answer for the correction and counts a failed try.
 *
 * A test of the outside seat h713 (use, usability; for the source's statement O5.5), on a branch of its own and no part
 * of a ticket. At the default branch's tip the daemon counts the failed try, Pi shows no notice, its status line reads
 * `Memory capture: pending`, and her next session opens with the first rule and no word: the second and the third case
 * below fail there. They pass with the two prototypes that stand on this branch behind this file, in which the daemon's
 * answers count the source that could not be read and the sources that rest. The finding is the request
 * `OUTSIDE-use-unusable-answer-rests-unsaid`.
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
import { storedRows } from "../src/standing-rules";

const active = rustPrereqs.ok && detectPiPrereqs().ok && detectHarnessRuntimeSources().ok;

const DECISION = "Name every temporary file with the prefix zq17.";
const CORRECTION = "Name every temporary file with the prefix kw83.";
/** The correction as the reader gives it back: one word is the reader's own. */
const MISQUOTED = CORRECTION.replace("temporary", "temp");
const stated = (text: string): string => `User stated: ${text}`;

describe.skipIf(!active)("a correction that the reader misquotes, in Pi", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    let dataDir: string | undefined;
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;
    /** What the daemon's queue counts behind the correction's turn. */
    let queue: Record<string, unknown> = {};
    /** What the store holds of the two rules then. */
    let rules: string[] = [];
    /** What Pi showed unasked in the session of the correction. */
    let told: string[] = [];
    /** What Pi showed unasked in her next session, which opened behind the third failed try, and the rules that stood. */
    let toldNext: string[] = [];
    let rulesNext: string[] = [];

    beforeAll(async () => {
        product = await startBedrockProduct();
        product.peers.live.says = (caller, { lastUser }) => {
            if (caller !== "memory_capture") return undefined;
            const answer = captureAnswer(lastUser, [
                { category: "PROJECT_RULES", quote: DECISION },
                { category: "PROJECT_RULES", quote: CORRECTION, replaces: DECISION },
            ]);
            // Her sentence stands in the answer as the quotation alone, since the prompt's own copy is not the answer's.
            return answer.replaceAll(`"quote":"${CORRECTION}"`, `"quote":"${MISQUOTED}"`);
        };
        dataDir = mkdtempSync(join(tmpdir(), "eidnara-misquoted-"));
        env = createPiIsolatedEnv();
        host = await product.startHost(dataDir, await buildDirectHostFixture());
        await awaitStore(host, env.workdir);
        const on = host;
        talk = piTalk(product.peers, env, host);
        const said = () => talk?.diagnostics() ?? "";
        const summaries = async (session: string) =>
            (await storedRows(on, talk?.identity(session) as never)).map(({ summary }) => summary);
        const first = await talk.open();
        await talk.prompt(DECISION);
        await waitFor(
            "the decision stored",
            async () => (await summaries(first)).includes(stated(DECISION)) || undefined,
            120_000,
            said,
        );
        await talk.close();

        const before = talk.notices.length;
        const second = await talk.open();
        await talk.prompt(CORRECTION);
        const identity = talk.identity(second);
        const status = { method: "memory.capture.status", session_id: second };
        queue = await waitFor(
            "a failed try of the correction counted",
            async () => {
                const counts = await on.contextRequest(identity as never, status);
                return Number(counts.failed) > 0 ? counts : undefined;
            },
            120_000,
            said,
        );
        // A notice of a failed call comes behind the turn; the walks of this seat saw it within a second where one came.
        await Bun.sleep(5_000);
        told = talk.notices.slice(before);
        rules = (await summaries(second)).filter((summary) => summary.includes("temporary file"));

        // Two more turns, each behind the wait of the try before it, bring the third failed try and the rest with it.
        for (const text of ["Go on with step 1.", "Go on with step 2."]) {
            await Bun.sleep(5_000);
            await talk.prompt(text);
        }
        await Bun.sleep(2_000);
        await talk.close();
        const beforeNext = talk.notices.length;
        const third = await talk.open();
        await talk.prompt("What is left to do here?");
        await Bun.sleep(5_000);
        toldNext = talk.notices.slice(beforeNext);
        rulesNext = (await summaries(third)).filter((summary) =>
            summary.includes("temporary file"),
        );
    }, 600_000);

    afterAll(async () => {
        await talk?.close().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
        for (const dir of [dataDir, env?.baseDir])
            if (dir) rmSync(dir, { recursive: true, force: true });
    });

    it("counts a failed try and leaves the first rule standing alone", () => {
        expect(Number(queue.pending)).toBeGreaterThan(0);
        expect(rules).toEqual([stated(DECISION)]);
    });

    it("tells the session at the first failed reading that her last messages could not be read", () => {
        // The README's sentence on a call for memory that fails. A build that says nothing fails here, and so does one
        // whose notice does not say that a reading for memory failed.
        expect(told.join("\n")).toMatch(/could not read your last messages for memory/);
    });

    it("tells her next session that a message rests and until when, while the first rule still stands alone", () => {
        // The sentence that the prototype adds to the README behind the six hours' rest. A build that opens the next
        // session with the old rule and no word fails here.
        expect(rulesNext).toEqual([stated(DECISION)]);
        expect(toldNext.join("\n")).toMatch(
            /1 message of this project rests after failed tries to read for memory, until /,
        );
    });
});
