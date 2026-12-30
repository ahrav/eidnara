#!/usr/bin/env bun
/**
 * Outside seat h366 (explore, system; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. The lead's case "the name out again", in Pi: a session begins under no name and one message of
 * it is captured; the person sets the name alice, reloads and types a preference in that session; she takes the name
 * out again, reloads, and the session goes on. Then: whose is the preference, and what does another person's block hold.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H366_OUT=<file> bun scripts/outside-h366-name-out-again.ts
 */

import { mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import { memoryBlock, type Rule, requestsFor, scriptedCaptures } from "../src/standing-rules";
import { awaitMark, OUT, out, queue, section, store, verbatim } from "./outside-h366-lib";
import { RELOADER, shown, typed } from "./outside-h366-pi";

const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });
const R0 = rule("Keep changelog entries under the heading vark18.");
const P1 = rule("Indent every draft with two spaces, marked nilm47.");
const NAMES = ["alice", "bex", undefined] as const;

async function main(): Promise<void> {
    writeFileSync(OUT, `# h366, the name out again, Pi, ${new Date().toISOString()}\n`);
    const product = await startBedrockProduct();
    const { live } = product.peers;
    live.says = (caller, { lastUser }) =>
        caller === "memory_capture"
            ? captureAnswer(lastUser, scriptedCaptures([R0, P1]))
            : undefined;
    const hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h366n-"))));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir);
    const project = join(hostRoot, "proj");
    Bun.spawnSync(["git", "init", "--quiet", project], { env: { PATH: process.env.PATH } });
    const host = await product.startHost(dataDir, await buildDirectHostFixture());
    await awaitStore(host, project);
    const command = PI_CLI === null ? {} : { command: PI_CLI };
    const person = (principal?: string) => {
        const env: PiIsolatedEnv = { ...createPiIsolatedEnv(), workdir: project };
        noteFixtureRoot(env.baseDir);
        writeFileSync(join(env.agentDir, "extensions", "reloader.ts"), RELOADER);
        return {
            env,
            talk: piTalk(product.peers, env, host, {
                ...command,
                ...(principal ? { principal } : {}),
            }),
        };
    };
    const she = person();
    const file = join(she.env.configDir, "eidnara", "eidnara.jsonc");
    const name = (principal?: string): void => {
        const { principal: _taken, ...rest } = JSON.parse(readFileSync(file, "utf8"));
        writeFileSync(file, JSON.stringify(principal ? { ...rest, principal } : rest));
    };
    const as = (session: string, principal?: string) => ({
        project_root: project,
        harness: "pi",
        session,
        ...(principal ? { principal } : {}),
    });
    const block = (talk: ReturnType<typeof piTalk>, text: string): string => {
        const [request] = requestsFor(talk.peer, text).slice(-1);
        return request ? memoryBlock(request) || "(no block)" : "(no request)";
    };
    const others: ReturnType<typeof person>[] = [];
    try {
        section("1: a session under no name; R0 is typed and captured");
        const id = await she.talk.open();
        out(`session ${id}, project ${project}`);
        verbatim("typed R0: what Pi told her", await typed(she.talk, R0.typed));
        verbatim(
            "wait on the store for vark18",
            await awaitMark(host, as("probe-none"), as(id), "vark18", 120_000),
        );
        verbatim("/eidnara-status", await shown(she.talk, "/eidnara-status"));
        verbatim("the store", await store(host, project, "pi", NAMES));

        section(
            "2: she sets the name alice, reloads inside the session, and types the preference P1",
        );
        name("alice");
        verbatim("/test-reload", await shown(she.talk, "/test-reload", 3_000, 15_000));
        verbatim("/eidnara-status", await shown(she.talk, "/eidnara-status"));
        verbatim("typed P1: what Pi told her", await typed(she.talk, P1.typed));
        verbatim(
            "wait on the store for nilm47, read as alice",
            await awaitMark(host, as("probe-alice", "alice"), as(id, "alice"), "nilm47", 30_000),
        );
        verbatim("the session's queue, read as no name", JSON.stringify(await queue(host, as(id))));
        verbatim("/eidnara-status, behind P1", await shown(she.talk, "/eidnara-status"));
        verbatim("the store", await store(host, project, "pi", NAMES));

        section("3: she takes the name out again, reloads, and the session goes on");
        name();
        verbatim("/test-reload", await shown(she.talk, "/test-reload", 3_000, 15_000));
        verbatim("/eidnara-status", await shown(she.talk, "/eidnara-status"));
        verbatim(
            "before she types: wait on the store for nilm47, read as no name",
            await awaitMark(host, as("probe-none"), as(id), "nilm47", 15_000),
        );
        const question = "What is left to do here? (3, the name out again)";
        verbatim("a question: what Pi told her", await typed(she.talk, question));
        verbatim(
            "wait on the store for nilm47, read as no name",
            await awaitMark(host, as("probe-none"), as(id), "nilm47", 120_000),
        );
        verbatim(
            "the session's queue, read as alice",
            JSON.stringify(await queue(host, as(id, "alice"))),
        );
        verbatim("/eidnara-status, behind the question", await shown(she.talk, "/eidnara-status"));
        verbatim("the store", await store(host, project, "pi", NAMES));
        verbatim("the block of her own next request", block(she.talk, question));

        section(
            "4: another person, bex, and a person under no name, each in a new session of the project",
        );
        for (const principal of ["bex", undefined]) {
            const other = person(principal);
            others.push(other);
            await other.talk.open();
            const asked = `What is left to do here? (4, ${principal ?? "no name"})`;
            verbatim(
                `${principal ?? "no name"} asks: what Pi told them`,
                await typed(other.talk, asked),
            );
            verbatim(
                `the block of the request of ${principal ?? "no name"}`,
                block(other.talk, asked),
            );
        }
        const lines = host.hostLog().split("\n");
        const told = lines.filter(
            (line) => /memory capture|refus/i.test(line) && !line.includes("eidnara-pass-timing"),
        );
        verbatim(
            "the host's log, its lines on capture or a refusal",
            [...new Set(told)].slice(-30).join("\n") || "(no such line)",
        );
        section("done");
    } catch (error) {
        out(`\nERROR: ${String(error instanceof Error ? error.stack : error).slice(0, 6_000)}\n`);
        throw error;
    } finally {
        for (const { talk } of [she, ...others]) await talk.close().catch(() => undefined);
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

await main();
process.exit(0);
