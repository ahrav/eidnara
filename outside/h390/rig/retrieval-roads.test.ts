/**
 * Outside seat h390 (explore, system; for the source's statement O5.2): three roads to one store's memory, asked the
 * repository's own 24 paraphrased questions over its own 60 memories (`paraphrase-set.ts`).
 *
 * The roads:
 * - `plugin`: `eidnara_search` in an OpenCode session and in a Pi session in which automatic capture, context
 *   selection, summarization and history edits are all switched off, so each harness has tool access alone;
 * - `find`: the gateway's Find on a mapped Bind of the same project, as lines on its standard input;
 * - `tool`: `memory_find` of `eidnara-host gateway --tools`, the README's road for a harness with tool access alone.
 *
 * Two states of one daemon of the built payload: a standard installation, where ranked search is not set up and the
 * plugin reads the stored rows, and the same data root once search admission is installed and the projection has
 * caught up, where the plugin is served the fused route.
 *
 * Run from `packages/e2e-tests`, whose `bunfig.toml` preloads the plugin's test setup:
 *   EIDNARA_E2E_PAYLOAD_DIR=<payload> H390_OUT=<report.json> bun test ../../outside/h390/rig/retrieval-roads.test.ts
 * The file asserts what the rig needs to stand (the stores, the tools, the roads' agreement where they must agree) and
 * reports the ranks; the counts are read from the report.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { disposeAll } from "../../../packages/e2e-tests/src/harness-primitives";
import { createdId } from "../../../packages/e2e-tests/src/memory-tool-results";
import { PiTestHarness } from "../../../packages/e2e-tests/src/pi-harness";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
} from "../../../packages/e2e-tests/src/pi-runner/spawn";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness";
import {
    missingPayloadFiles,
    PAYLOAD_DIR_ENV,
    PayloadHost,
    waitForSearchCaughtUp,
} from "../../../packages/e2e-tests/src/rust-runner/payload-host";
import { rustPrereqs } from "../../../packages/e2e-tests/src/rust-scenario-support";
import { runScriptedPiToolCall } from "../../../packages/e2e-tests/src/scripted-pi-tool-call";
import { runScriptedToolCall } from "../../../packages/e2e-tests/src/scripted-tool-call";
import { git } from "../../../packages/e2e-tests/src/source-corpus/materialize";
import { MEMORIES, QUESTIONS } from "./paraphrase-set";
import {
    ADMISSION_TIMEOUT_MS,
    askFind,
    askPlugin,
    askTool,
    CATCH_UP_TIMEOUT_MS,
    FOUR_OFF,
    headerFor,
    type Json,
    OUT,
    PAYLOAD_DIR,
    type PluginRoad,
    publishedTools,
    SUITE_TIMEOUT_MS,
    timeFind,
    type ToolRoad,
} from "./roads";

describe.skipIf(!PAYLOAD_DIR)("h390: three roads to one store's memory", () => {
    let oc: RustTestHarness<PayloadHost>;
    let pi: PiTestHarness;
    let piBase: string | undefined;
    let session: string;
    const ids: string[] = [];
    const report: Json = { memories: MEMORIES.length, questions: QUESTIONS.length };

    const ocSearch = async (query: string, limit: number) =>
        (
            await runScriptedToolCall(oc, session, {
                tool: "eidnara_search",
                input: { query, sources: ["memory"], limit },
                prompt: "Search project memory.",
            })
        ).resultText;
    const piSearch = (query: string, limit: number) =>
        runScriptedPiToolCall(pi, "eidnara_search", { query, sources: ["memory"], limit });

    async function state(): Promise<Json> {
        const launcher = join(PAYLOAD_DIR as string, "payload/bin/eidnara-host");
        const find = await askFind(launcher, oc.env.dataDir, oc.env.workdir, ids);
        const tool = await askTool(launcher, oc.env.dataDir, oc.env.workdir, ids, find);
        // The prototype's orders, each a gateway process and a tool server of its own on the same store.
        const orders: Json = {};
        for (const order of ["matching", "append", "any", "behind"]) {
            const ordered = await askFind(launcher, oc.env.dataDir, oc.env.workdir, ids, order);
            const served = await askTool(
                launcher,
                oc.env.dataDir,
                oc.env.workdir,
                ids,
                ordered,
                order,
            );
            const { keys: _held, ...orderedReport } = ordered;
            orders[order] = {
                find: orderedReport,
                tool_equals_find: served.equals_find.every(Boolean),
                equals_tip: ordered.keys.map(
                    (keys, at) => JSON.stringify(keys) === JSON.stringify(find.keys[at]),
                ),
            };
        }
        // The time of a Find at limit 8 by order, five passes of the 24 questions each, the tip's order twice.
        const times: Json = {};
        for (const [name, order] of [
            ["off_a", undefined],
            ["matching", "matching"],
            ["append", "append"],
            ["any", "any"],
            ["behind", "behind"],
            ["off_b", undefined],
        ] as const) {
            times[name] = await timeFind(launcher, oc.env.dataDir, oc.env.workdir, order);
        }
        const { keys: _keys, ...findReport } = find;
        return {
            plugin_opencode_10: await askPlugin(ocSearch, ids, 10),
            plugin_opencode_32: await askPlugin(ocSearch, ids, 32),
            plugin_pi_10: await askPlugin(piSearch, ids, 10),
            find: findReport,
            tool,
            orders,
            times,
        };
    }

    function save(): void {
        if (!OUT) return;
        mkdirSync(dirname(OUT), { recursive: true });
        writeFileSync(OUT, `${JSON.stringify(report, null, 1)}\n`);
    }

    beforeAll(async () => {
        const payload = PAYLOAD_DIR as string;
        expect(missingPayloadFiles(payload), `${PAYLOAD_DIR_ENV}=${payload}`).toEqual([]);
        expect(rustPrereqs.skipReason ?? "present").toBe("present");
        expect(detectPiPrereqs().skipReason ?? "present").toBe("present");
        oc = await RustTestHarness.createWithHost({ eidnaraConfig: FOUR_OFF }, async (env) => {
            git(env.workdir, ["init", "-q"]);
            return PayloadHost.start(env.dataDir, payload);
        });
        const piEnv = createPiIsolatedEnv();
        piBase = piEnv.baseDir;
        const workdir = join(oc.env.workdir, "pi-session");
        mkdirSync(workdir);
        pi = await PiTestHarness.create({
            env: { ...piEnv, workdir },
            eidnaraConfig: { ...FOUR_OFF, host: { connection_file: oc.host.connectionFile } },
        });
        session = await oc.createSession();
        // Explicit memory with tool access alone: every memory is written by the agent's own tool, half in each harness.
        for (const [index, content] of MEMORIES.entries()) {
            const input = { action: "create", content, category: "PROJECT_RULES" };
            ids.push(
                createdId(
                    index % 2 === 0
                        ? (
                              await runScriptedToolCall(oc, session, {
                                  tool: "eidnara_memory",
                                  input,
                                  prompt: "Record this project fact.",
                              })
                          ).resultText
                        : await runScriptedPiToolCall(pi, "eidnara_memory", input),
                ),
            );
        }
        expect(new Set(ids).size).toBe(MEMORIES.length);
        report.tools_published = { opencode: publishedTools(oc.mock), pi: publishedTools(pi.mock) };
    }, SUITE_TIMEOUT_MS);

    afterAll(async () => {
        save();
        try {
            await disposeAll([pi, oc]);
        } finally {
            if (piBase) rmSync(piBase, { recursive: true, force: true });
        }
    }, 120_000);

    it(
        "asks the three roads on a standard installation, where ranked search is not set up",
        async () => {
            const standard = await state();
            report.standard = standard;
            save();
            console.log(`[h390-roads] standard ${JSON.stringify(standard)}`);
            // The rig stands only where the plugin read the stored rows for every question and the tool mode is the Find.
            expect((standard.plugin_opencode_10 as PluginRoad).not_set_up).toBe(QUESTIONS.length);
            expect((standard.tool as ToolRoad).listed).toEqual(["memory_find", "memory_read"]);
        },
        SUITE_TIMEOUT_MS,
    );

    it(
        "asks the three roads again once search admission is installed and the projection has caught up",
        async () => {
            await oc.host.installSearchAdmission();
            await oc.host.waitForAdmitted(oc.env.workdir, session, ADMISSION_TIMEOUT_MS);
            // As the repository's paraphrase test does: each memory is searched by its opening words until the dense lane ranks it.
            const deadline = Date.now() + CATCH_UP_TIMEOUT_MS;
            for (const [index, content] of MEMORIES.entries()) {
                const id = ids[index] as string;
                const opening = content.split(/\s+/).slice(0, 8).join(" ");
                const embedded = (text: string) =>
                    /lanes=[a-z,]*dense/.test(headerFor(text, id) ?? "");
                let result = await ocSearch(opening, 10);
                while (!embedded(result) && Date.now() < deadline) {
                    await Bun.sleep(1_000);
                    result = await ocSearch(opening, 10);
                }
                if (!embedded(result)) {
                    throw new Error(
                        `the dense lane never ranked memory ${index}:\n${result}\n${oc.host.hostLog()}`,
                    );
                }
            }
            const caughtUp = await waitForSearchCaughtUp(
                oc.host,
                oc.env.workdir,
                session,
                CATCH_UP_TIMEOUT_MS,
            );
            const ranked = await state();
            report.ranked = { projection: caughtUp.progress, ...ranked };
            save();
            console.log(`[h390-roads] ranked ${JSON.stringify(report.ranked)}`);
            expect((ranked.plugin_opencode_10 as PluginRoad).not_set_up).toBe(0);
            expect((ranked.plugin_opencode_10 as PluginRoad).fallback).toBe(0);
        },
        SUITE_TIMEOUT_MS,
    );
});
