#!/usr/bin/env bun
/**
 * Outside seat h359 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. The README's first way to share a rule, with the session closed before the sentence was read
 * for memory: aun takes her name out, types the rule in a new Pi session and closes Pi while the extraction is still
 * under way, puts her name back and works on. Who reads what waits?
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H359_OUT=<file> bun scripts/outside-h359-early-close.ts
 */

import { appendFileSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import {
    memoryBlock,
    type Rule,
    requestsFor,
    scriptedCaptures,
    storedRows,
} from "../src/standing-rules";

const OUT = process.env.H359_OUT ?? join(tmpdir(), "h359-early-close.md");
const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });
const SHARED = rule("Name every scratch branch with the prefix vorl17.");
const OWN = rule("Keep my editor notes in the folder quib88.");

const out = (text: string): void => appendFileSync(OUT, `${text}\n`);
const section = (title: string): void => {
    out(`\n## ${title}\n`);
    console.log(`== ${title}`);
};
const verbatim = (label: string, text: string): void =>
    out(`**${label}**\n\n~~~text\n${text}\n~~~\n`);

type PiTalk = ReturnType<typeof piTalk>;

async function shown(
    talk: PiTalk,
    line: string,
    quietMs = 1_500,
    firstMs = 20_000,
): Promise<string> {
    const got: string[] = [];
    let last = 0;
    const stop = talk.client().onEvent((event) => {
        if (event.type !== "extension_ui_request") return;
        if (event.method !== "notify" && event.method !== "confirm") return;
        got.push(`[${String(event.method)}] ${String(event.message ?? event.title ?? "")}`);
        last = Date.now();
    });
    const began = Date.now();
    void talk
        .client()
        .sendCommand("prompt", { message: line })
        .catch(() => undefined);
    while (Date.now() - began < firstMs) {
        await Bun.sleep(100);
        if (got.length > 0 && Date.now() - last > quietMs) break;
    }
    stop();
    return got.join("\n---\n") || "(nothing was shown)";
}

async function main(): Promise<void> {
    writeFileSync(OUT, `# h359 early close, Pi, ${new Date().toISOString()}\n`);
    const product = await startBedrockProduct();
    const { live } = product.peers;
    live.says = (caller, { lastUser }) =>
        caller === "memory_capture"
            ? captureAnswer(lastUser, scriptedCaptures([SHARED, OWN]))
            : undefined;
    const hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h359e-"))));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir);
    const project = join(hostRoot, "proj");
    Bun.spawnSync(["git", "init", "--quiet", project], { env: { PATH: process.env.PATH } });
    const host = await product.startHost(dataDir, await buildDirectHostFixture());
    await awaitStore(host, project);
    const command = PI_CLI === null ? {} : { command: PI_CLI };
    const person = (name: string): { named: PiTalk; bare: PiTalk } => {
        const env: PiIsolatedEnv = { ...createPiIsolatedEnv(), workdir: project };
        noteFixtureRoot(env.baseDir);
        return {
            named: piTalk(product.peers, env, host, { ...command, principal: name }),
            bare: piTalk(product.peers, env, host, command),
        };
    };
    const aun = person("aun");
    const bex = person("bex");
    const store = async (): Promise<string> => {
        const lines: string[] = [];
        for (const principal of ["aun", "bex", undefined]) {
            const identity = {
                project_root: project,
                harness: "pi",
                session: `probe-${principal ?? "none"}`,
                ...(principal ? { principal } : {}),
            };
            const rows = await storedRows(host, identity).catch((error) => [
                { id: "(refused)", summary: String(error).slice(0, 200), visibility: "" },
            ]);
            const queue = await host
                .contextRequest(identity, {
                    method: "memory.capture.status",
                    session_id: identity.session,
                })
                .catch((error) => ({ error: String(error).slice(0, 200) }));
            lines.push(
                `a route of ${principal ?? "no name"} reads: ${rows.map(({ summary }) => summary).join(" | ") || "(nothing)"}; its queue: ${JSON.stringify(queue)}`,
            );
        }
        return lines.join("\n");
    };
    /** A new session of `talk`: its status, the block of one question, and the store a few seconds later. */
    const sit = async (talk: PiTalk, tag: string): Promise<void> => {
        const before = talk.notices.length;
        await talk.open();
        verbatim("/eidnara-status", await shown(talk, "/eidnara-status"));
        const question = `What is left to do here? (${tag})`;
        await talk.prompt(question);
        const [request] = requestsFor(talk.peer, question);
        verbatim(
            "the block of the first request",
            request ? memoryBlock(request) || "(no block)" : "(no request)",
        );
        await Bun.sleep(8_000);
        verbatim("notices of the session", talk.notices.slice(before).join("\n---\n") || "(none)");
        verbatim("/eidnara-status, eight seconds on", await shown(talk, "/eidnara-status"));
        await talk.close();
        verbatim("the store", await store());
    };

    try {
        section("0: aun, under her name, types her own rule and waits until it is stored");
        let id = await aun.named.open();
        await aun.named.prompt(OWN.typed);
        for (let waited = 0; waited < 60; waited += 1) {
            const status = await host.contextRequest(aun.named.identity(id), {
                method: "memory.capture.status",
                session_id: id,
            });
            if (status.pending === 0 && Number(status.completed) >= 1) break;
            await Bun.sleep(500);
        }
        await aun.named.close();
        verbatim("the store", await store());

        section(
            "1: the name out, a new session, the rule typed, and Pi closed while the extraction is under way",
        );
        const delayMs =
            process.env.H359_DELAY_MS === undefined ? undefined : Number(process.env.H359_DELAY_MS);
        const released = Promise.withResolvers<void>();
        let asked = 0;
        live.holds = ({ caller, request }) => {
            if (caller !== "memory_capture" || !request?.lastUser.includes(SHARED.quote))
                return undefined;
            asked += 1;
            return delayMs === undefined ? released.promise : Bun.sleep(delayMs);
        };
        id = await aun.bare.open();
        verbatim("/eidnara-status, the name out", await shown(aun.bare, "/eidnara-status"));
        await aun.bare.prompt(SHARED.typed);
        // With a delay set, Pi is closed as soon as the agent's answer is there, and the extraction answers by itself.
        for (let waited = 0; delayMs === undefined && waited < 120 && asked === 0; waited += 1)
            await Bun.sleep(250);
        out(
            `extractions asked of the sentence so far: ${asked}; delay of the extraction's answer: ${delayMs ?? "until Pi has closed"}\n`,
        );
        verbatim(
            "/eidnara-status, the sentence typed and its reading under way",
            await shown(aun.bare, "/eidnara-status"),
        );
        await aun.bare.close();
        live.holds = undefined;
        released.resolve();
        await Bun.sleep(2_000);
        verbatim("the store, Pi closed", await store());

        section("2: the name back; aun's next session under her name");
        await sit(aun.named, "2 aun");
        section("3: bex's next session under his name");
        await sit(bex.named, "3 bex");
        section("4: aun's second session under her name, a little later");
        await sit(aun.named, "4 aun");
        section("5: a session with no name is opened again (the name out once more)");
        await sit(aun.bare, "5 no name");
        section("6: bex's session behind that");
        await sit(bex.named, "6 bex");
        section("done");
    } catch (error) {
        out(`\nERROR: ${String(error instanceof Error ? error.stack : error).slice(0, 6_000)}\n`);
        throw error;
    } finally {
        for (const talk of [aun.named, aun.bare, bex.named, bex.bare])
            await talk.close().catch(() => undefined);
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

await main();
process.exit(0);
