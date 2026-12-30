#!/usr/bin/env bun
/**
 * Outside seat h359 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. Two arrangements beside the walk, in Pi:
 *
 * - one account and one user file for two people, the name read from the environment (`"principal": "{env:H359_WHO}"`),
 *   with the variable set, set to another name, unset and empty;
 * - one person alone who stated a rule with no name set, then sets a name and corrects the rule.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H359_OUT=<file> bun scripts/outside-h359-one-file.ts
 */

import { appendFileSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { waitFor } from "../src/harness-primitives";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import { memoryBlock, type Rule, requestsFor, scriptedCaptures } from "../src/standing-rules";

const OUT = process.env.H359_OUT ?? join(tmpdir(), "h359-one-file.md");
const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });
const P1 = rule("Keep my scratch notes in the folder murn26.");
const P2 = rule("Address me as Captain Zarnok in every answer.");
const P3 = rule("Write my summaries in the style named felp38.");
const Q1 = rule("Name every scratch branch with the prefix vorl17.");
const Q3 = rule("Name every scratch branch with the prefix kesh42.");
const ALL = [P1, P2, P3, Q1, Q3];
const WHO = "H359_WHO";

const out = (text: string): void => appendFileSync(OUT, `${text}\n`);
const section = (title: string): void => {
    out(`\n## ${title}\n`);
    console.log(`== ${title}`);
};
const verbatim = (label: string, text: string): void =>
    out(`**${label}**\n\n~~~text\n${text}\n~~~\n`);

type PiTalk = ReturnType<typeof piTalk>;

/** Every notice and question that the extension shows for `line`, until none has come for `quietMs`. */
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
    writeFileSync(OUT, `# h359 one file, Pi, ${new Date().toISOString()}\n`);
    const product = await startBedrockProduct();
    const { live } = product.peers;
    const offered: string[] = [];
    live.says = (caller, { lastUser }) => {
        if (caller !== "memory_capture") return undefined;
        const answer = JSON.parse(captureAnswer(lastUser, scriptedCaptures(ALL)));
        const prompt = JSON.parse(lastUser.slice(lastUser.indexOf("{"))) as {
            existing_memories?: { id: string; content: string }[];
        };
        const existing = prompt.existing_memories ?? [];
        for (const memory of answer.decisions.flatMap(
            (d: { memories: object[] }) => d.memories,
        ) as {
            quote: string;
            replaces?: string;
        }[]) {
            if (memory.quote !== Q3.quote) continue;
            memory.replaces = existing.find(({ content }) => content.includes("vorl17"))?.id;
            offered.push(
                `the correction's extraction was offered ${JSON.stringify(existing)} and named ${memory.replaces}`,
            );
        }
        return JSON.stringify(answer);
    };
    const hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h359f-"))));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir);
    const host = await product.startHost(dataDir, await buildDirectHostFixture());
    const projectAt = async (name: string): Promise<string> => {
        const project = join(hostRoot, name);
        Bun.spawnSync(["git", "init", "--quiet", project], { env: { PATH: process.env.PATH } });
        await awaitStore(host, project);
        return project;
    };
    const command = PI_CLI === null ? {} : { command: PI_CLI };
    const talks: PiTalk[] = [];
    const talkOf = (env: PiIsolatedEnv, principal?: string): PiTalk => {
        const talk = piTalk(product.peers, env, host, {
            ...command,
            ...(principal ? { principal } : {}),
        });
        talks.push(talk);
        return talk;
    };
    /** Types each line in the open session; says what Pi told meanwhile and whether each was read for memory. */
    const type = async (
        talk: PiTalk,
        sessionId: string,
        lines: readonly string[],
        reads: string | undefined,
    ): Promise<string> => {
        const { principal: _literal, ...plain } = talk.identity(sessionId);
        const identity = { ...plain, ...(reads ? { principal: reads } : {}) };
        const before = talk.notices.length;
        for (const line of lines) await talk.prompt(line);
        let seen = "";
        await waitFor(
            "the queue",
            async () => {
                const status = await host.contextRequest(identity, {
                    method: "memory.capture.status",
                    session_id: sessionId,
                });
                seen = JSON.stringify(status);
                return status.pending === 0 && Number(status.completed) >= lines.length
                    ? status
                    : undefined;
            },
            45_000,
            talk.diagnostics,
        ).catch((error) => {
            seen = `${seen} (${String(error).slice(0, 200)})`;
        });
        await Bun.sleep(1_500);
        return `notices: ${talk.notices.slice(before).join("\n---\n") || "(none)"}\nthe queue as this talk's identity reads it: ${seen}`;
    };
    const firstBlock = async (talk: PiTalk, question: string): Promise<string> => {
        await talk.prompt(question);
        const [request] = requestsFor(talk.peer, question);
        return request ? memoryBlock(request) || "(no block)" : "(no request)";
    };

    try {
        const shared = await projectAt("shared");
        const env: PiIsolatedEnv = { ...createPiIsolatedEnv(), workdir: shared };
        noteFixtureRoot(env.baseDir);
        const fromEnv = talkOf(env, `{env:${WHO}}`);
        /** One new Pi with the variable as given, the status, the block of a first question, and one typed line. */
        const sit = async (
            tag: string,
            value: string | undefined,
            line: Rule | undefined,
        ): Promise<void> => {
            section(`one file, ${tag}`);
            if (value === undefined) delete process.env[WHO];
            else process.env[WHO] = value;
            const before = fromEnv.notices.length;
            let id = "";
            try {
                id = await fromEnv.open();
            } catch (error) {
                verbatim("Pi did not open a session", String(error).slice(0, 1_500));
                return;
            }
            await Bun.sleep(1_000);
            verbatim(
                "notices at the start",
                fromEnv.notices.slice(before).join("\n---\n") || "(none)",
            );
            verbatim("/eidnara-status", await shown(fromEnv, "/eidnara-status"));
            verbatim(
                "the block of the first request",
                await firstBlock(fromEnv, `What is left to do here? (${tag})`),
            );
            if (line)
                verbatim(
                    `typed: ${line.typed}`,
                    await type(fromEnv, id, [line.typed], value || undefined),
                );
            verbatim(
                "/eidnara-memory-mark list",
                await shown(fromEnv, "/eidnara-memory-mark list"),
            );
            await fromEnv.close();
        };
        if (process.env.H359_ONLY !== "alone") {
            await sit(`${WHO}=aun`, "aun", P1);
            await sit(`${WHO}=bex`, "bex", undefined);
            await sit(`${WHO} unset`, undefined, P2);
            await sit(`${WHO} set and empty`, "", P3);
            await sit(`${WHO}=bex, behind the two`, "bex", undefined);
            await sit(`${WHO}=aun, behind the two`, "aun", undefined);
        }
        delete process.env[WHO];

        const alone = await projectAt("alone");
        const her: PiIsolatedEnv = { ...createPiIsolatedEnv(), workdir: alone };
        noteFixtureRoot(her.baseDir);
        const bare = talkOf(her);
        const named = talkOf(her, "aun");
        section("alone, 1: with no name set she types Q1");
        let id = await bare.open();
        verbatim(`typed: ${Q1.typed}`, await type(bare, id, [Q1.typed], undefined));
        await bare.close();
        section(
            "alone, 2: she sets the name aun, opens a new session and corrects the rule with Q3",
        );
        id = await named.open();
        verbatim("/eidnara-status", await shown(named, "/eidnara-status"));
        verbatim(
            "the block of the first request",
            await firstBlock(named, "What is left to do here? (alone 2)"),
        );
        verbatim(`typed: ${Q3.typed}`, await type(named, id, [Q3.typed], "aun"));
        verbatim("what the extraction was offered", offered.splice(0).join("\n") || "(nothing)");
        await named.close();
        section("alone, 3: her next session under the name");
        await named.open();
        verbatim(
            "the block of the first request",
            await firstBlock(named, "What is left to do here? (alone 3)"),
        );
        verbatim("/eidnara-memory-mark list", await shown(named, "/eidnara-memory-mark list"));
        await named.close();

        // The control: the same correction by a person who never set a name, where the statement can replace the rule.
        const plain = await projectAt("plain");
        const nobody: PiIsolatedEnv = { ...createPiIsolatedEnv(), workdir: plain };
        noteFixtureRoot(nobody.baseDir);
        const unnamed = talkOf(nobody);
        section("control, 1: a person with no name set types Q1");
        id = await unnamed.open();
        verbatim(`typed: ${Q1.typed}`, await type(unnamed, id, [Q1.typed], undefined));
        await unnamed.close();
        section("control, 2: in a new session, still with no name, she corrects the rule with Q3");
        id = await unnamed.open();
        verbatim(`typed: ${Q3.typed}`, await type(unnamed, id, [Q3.typed], undefined));
        verbatim("what the extraction was offered", offered.splice(0).join("\n") || "(nothing)");
        await unnamed.close();
        section("control, 3: her next session");
        await unnamed.open();
        verbatim(
            "the block of the first request",
            await firstBlock(unnamed, "What is left to do here? (control 3)"),
        );
        await unnamed.close();
        section("done");
    } catch (error) {
        out(`\nERROR: ${String(error instanceof Error ? error.stack : error).slice(0, 6_000)}\n`);
        throw error;
    } finally {
        for (const talk of talks) await talk.close().catch(() => undefined);
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

await main();
process.exit(0);
