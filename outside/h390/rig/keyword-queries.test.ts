/**
 * Outside seat h390: the roads asked by words. The three sets of `keyword-queries.ts`, one query for each of the 60
 * memories, through the plugin's `eidnara_search` (OpenCode, the four capabilities off, limit 10) and the gateway's
 * Find at limit 32 under the tip's order and the prototype's three orders, on a standard installation and again with
 * search admission installed and the projection caught up. The paraphrased questions say what an order by the search
 * route gains; this file says what it does to the query that the tool mode's own description asks a model for.
 *
 * Run from `packages/e2e-tests`:
 *   EIDNARA_E2E_PAYLOAD_DIR=<payload> H390_OUT=<report.json> bun test ../../outside/h390/rig/keyword-queries.test.ts
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { disposeAll } from "../../../packages/e2e-tests/src/harness-primitives";
import { createdId } from "../../../packages/e2e-tests/src/memory-tool-results";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness";
import {
    missingPayloadFiles,
    PAYLOAD_DIR_ENV,
    PayloadHost,
    waitForSearchCaughtUp,
} from "../../../packages/e2e-tests/src/rust-runner/payload-host";
import { rustPrereqs } from "../../../packages/e2e-tests/src/rust-scenario-support";
import { runScriptedToolCall } from "../../../packages/e2e-tests/src/scripted-tool-call";
import { git } from "../../../packages/e2e-tests/src/source-corpus/materialize";
import { KEYWORD_SETS } from "./keyword-queries";
import { MEMORIES } from "./paraphrase-set";
import {
    ADMISSION_TIMEOUT_MS,
    askFind,
    askPlugin,
    CATCH_UP_TIMEOUT_MS,
    FOUR_OFF,
    headerFor,
    type Json,
    OUT,
    PAYLOAD_DIR,
    SUITE_TIMEOUT_MS,
} from "./roads";

describe.skipIf(!PAYLOAD_DIR)("h390: the roads asked by words", () => {
    let oc: RustTestHarness<PayloadHost>;
    let session: string;
    const ids: string[] = [];
    const report: Json = { memories: MEMORIES.length };
    const launcher = () => join(PAYLOAD_DIR as string, "payload/bin/eidnara-host");

    const tool = async (name: string, input: Json) =>
        (await runScriptedToolCall(oc, session, { tool: name, input, prompt: `Run ${name}.` }))
            .resultText;
    const search = (query: string, limit: number) =>
        tool("eidnara_search", { query, sources: ["memory"], limit });

    function save(): void {
        if (!OUT) return;
        mkdirSync(dirname(OUT), { recursive: true });
        writeFileSync(OUT, `${JSON.stringify(report, null, 1)}\n`);
    }

    /** Each set through the plugin and through a Find under each of `orders`. */
    async function state(orders: readonly (string | undefined)[]): Promise<Json> {
        const sets: Json = {};
        for (const [name, queries] of Object.entries(KEYWORD_SETS)) {
            const plugin = await askPlugin(search, ids, 10, queries);
            const finds: Json = {};
            for (const order of orders) {
                const road = await askFind(
                    launcher(),
                    oc.env.dataDir,
                    oc.env.workdir,
                    ids,
                    order,
                    [1],
                    queries,
                );
                finds[order ?? "tip"] = {
                    ranks: road.ranks,
                    results: road.results,
                    reports: road.reports,
                };
            }
            sets[name] = {
                plugin_10: {
                    ranks: plugin.ranks,
                    not_set_up: plugin.not_set_up,
                    fallback: plugin.fallback,
                },
                find: finds,
            };
        }
        return sets;
    }

    beforeAll(async () => {
        const payload = PAYLOAD_DIR as string;
        expect(missingPayloadFiles(payload), `${PAYLOAD_DIR_ENV}=${payload}`).toEqual([]);
        expect(rustPrereqs.skipReason ?? "present").toBe("present");
        oc = await RustTestHarness.createWithHost({ eidnaraConfig: FOUR_OFF }, async (env) => {
            git(env.workdir, ["init", "-q"]);
            return PayloadHost.start(env.dataDir, payload);
        });
        session = await oc.createSession();
        for (const content of MEMORIES) {
            ids.push(
                createdId(
                    await tool("eidnara_memory", {
                        action: "create",
                        content,
                        category: "PROJECT_RULES",
                    }),
                ),
            );
        }
    }, SUITE_TIMEOUT_MS);

    afterAll(async () => {
        save();
        await disposeAll([oc]);
    }, 120_000);

    it(
        "asks by words on a standard installation",
        async () => {
            report.standard = await state([undefined, "any", "behind"]);
            save();
        },
        SUITE_TIMEOUT_MS,
    );

    it(
        "asks by words once search admission is installed and the projection has caught up",
        async () => {
            await oc.host.installSearchAdmission();
            await oc.host.waitForAdmitted(oc.env.workdir, session, ADMISSION_TIMEOUT_MS);
            const deadline = Date.now() + CATCH_UP_TIMEOUT_MS;
            for (const [index, content] of MEMORIES.entries()) {
                const id = ids[index] as string;
                const opening = content.split(/\s+/).slice(0, 8).join(" ");
                const embedded = (text: string) =>
                    /lanes=[a-z,]*dense/.test(headerFor(text, id) ?? "");
                let result = await search(opening, 10);
                while (!embedded(result) && Date.now() < deadline) {
                    await Bun.sleep(1_000);
                    result = await search(opening, 10);
                }
                if (!embedded(result)) throw new Error(`the dense lane never ranked memory ${index}`);
            }
            const caughtUp = await waitForSearchCaughtUp(
                oc.host,
                oc.env.workdir,
                session,
                CATCH_UP_TIMEOUT_MS,
            );
            report.ranked = {
                projection: caughtUp.progress,
                ...(await state([undefined, "matching", "append", "any", "behind"])),
            };
            save();
        },
        SUITE_TIMEOUT_MS,
    );
});
