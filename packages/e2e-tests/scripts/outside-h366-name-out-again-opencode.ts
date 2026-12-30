#!/usr/bin/env bun
/**
 * Outside seat h366 (explore, system; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. The lead's case "the name out again", in OpenCode: a session begins under no name and one
 * message of it is captured; the person sets the name alice, starts the server anew and types a preference in that
 * session; she takes the name out again, starts the server anew, and the session goes on.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H366_OUT=<file> bun scripts/outside-h366-name-out-again-opencode.ts
 */

import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { detectHarnessRuntimeSources, ensurePiInstall } from "../src/bedrock-peer/harness-runtime";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { createIsolatedEnv, type IsolatedEnv } from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import { type Rule, scriptedCaptures } from "../src/standing-rules";
import { awaitMark, OUT, out, queue, section, store, verbatim } from "./outside-h366-lib";
import { servers } from "./outside-h366-opencode";
import { isolate } from "./pair-memory";

const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });
const R0 = rule("Keep changelog entries under the heading vark18.");
const P1 = rule("Indent every draft with two spaces, marked nilm47.");
const NAMES = ["alice", "bex", undefined] as const;

async function main(): Promise<void> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "os-"))));
    process.env.TMPDIR = own;
    for (const key of Object.keys(process.env)) if (key.startsWith("GIT_")) delete process.env[key];
    const sources = detectHarnessRuntimeSources();
    if (!sources.ok) throw new Error(sources.reason);
    ensurePiInstall();
    isolate(own);
    delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
    writeFileSync(OUT, `# h366, the name out again, OpenCode, ${new Date().toISOString()}\n`);
    const product = await startBedrockProduct();
    product.peers.live.says = (caller, { lastUser }) =>
        caller === "memory_capture"
            ? captureAnswer(lastUser, scriptedCaptures([R0, P1]))
            : undefined;
    const hostRoot = join(own, "d");
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir, { recursive: true });
    const project = join(hostRoot, "proj");
    Bun.spawnSync(["git", "init", "--quiet", project], { env: { PATH: process.env.PATH } });
    const host = await product.startHost(dataDir, resolve(await buildDirectHostFixture()));
    await awaitStore(host, project);
    const env: IsolatedEnv = { ...createIsolatedEnv(), workdir: project };
    const { serve, logSince } = servers(product, host, env, own);
    const as = (session: string, principal?: string) => ({
        project_root: project,
        harness: "opencode",
        session,
        ...(principal ? { principal } : {}),
    });
    let open: Awaited<ReturnType<typeof serve>> | undefined;
    try {
        section("1: a session under no name; R0 is typed and captured");
        open = await serve();
        const id = await open.open();
        out(`session ${id}, project ${project}`);
        verbatim("typed R0", await open.say(id, R0.typed));
        verbatim(
            "wait on the store for vark18",
            await awaitMark(host, as("probe-none"), as(id), "vark18", 120_000),
        );
        verbatim("the store", await store(host, project, "opencode", NAMES));
        await open.end();
        verbatim("the plugin's log", logSince());

        section(
            "2: she sets the name alice, starts the server anew, and types the preference P1 in that session",
        );
        open = await serve("alice");
        verbatim("typed P1", await open.say(id, P1.typed));
        verbatim(
            "wait on the store for nilm47, read as alice",
            await awaitMark(host, as("probe-alice", "alice"), as(id, "alice"), "nilm47", 30_000),
        );
        verbatim("the session's queue, read as no name", JSON.stringify(await queue(host, as(id))));
        verbatim("the store", await store(host, project, "opencode", NAMES));
        await open.end();
        verbatim("the plugin's log", logSince());

        section("3: she takes the name out again, starts the server anew, and the session goes on");
        open = await serve();
        verbatim(
            "before she types: wait on the store for nilm47, read as no name",
            await awaitMark(host, as("probe-none"), as(id), "nilm47", 15_000),
        );
        verbatim(
            "a question in the session",
            await open.say(id, "What is left to do here? (3, the name out again)"),
        );
        verbatim(
            "wait on the store for nilm47, read as no name",
            await awaitMark(host, as("probe-none"), as(id), "nilm47", 120_000),
        );
        verbatim(
            "the session's queue, read as alice",
            JSON.stringify(await queue(host, as(id, "alice"))),
        );
        verbatim("the store", await store(host, project, "opencode", NAMES));
        await open.end();
        verbatim("the plugin's log", logSince());

        section(
            "4: another person, bex, and a person under no name, each in a new session of the project",
        );
        for (const principal of ["bex", undefined]) {
            open = await serve(principal);
            const other = await open.open();
            const asked = `What is left to do here? (4, ${principal ?? "no name"})`;
            verbatim(
                `${principal ?? "no name"} asks, session ${other}`,
                await open.say(other, asked),
            );
            await open.end();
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
        await open?.end().catch(() => undefined);
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

await main();
process.exit(0);
