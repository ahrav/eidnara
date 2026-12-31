/**
 * Outside seat h390: a second set, the repository's own. The world that the standing comparison generates
 * (`packages/e2e-tests/src/ab-eval/world.ts`, `buildWorld(1, "s")`): the user's 38 statements of fact as memories,
 * written by `eidnara_memory` in an OpenCode session with the four capabilities off, and its probes as queries, each
 * without the frame the generator puts around it ("Quick question about this project: " ahead, " Answer with just the
 * value (or UNKNOWN if we never settled it)." and " Give the incident ID." behind). A probe whose fact no turn states
 * (a fact of the repository's files, a fact that was never settled) has no memory to find and is left out. The target
 * of a probe is the newest statement of its fact.
 *
 * The roads: the plugin's `eidnara_search` at limit 10 and the gateway's Find at limit 32 under the tip's order and
 * the prototype's four orders, on a standard installation and with search admission installed.
 *
 * Run from `packages/e2e-tests`:
 *   EIDNARA_E2E_PAYLOAD_DIR=<payload> H390_OUT=<report.json> bun test ../../outside/h390/rig/comparison-world.test.ts
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { buildWorld } from "../../../packages/e2e-tests/src/ab-eval/world";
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
import {
    ADMISSION_TIMEOUT_MS,
    askFind,
    askPlugin,
    CATCH_UP_TIMEOUT_MS,
    FOUR_OFF,
    Gateway,
    gatewayEnv,
    headerFor,
    type Json,
    OUT,
    PAYLOAD_DIR,
    SUITE_TIMEOUT_MS,
} from "./roads";

const HEAD = "Quick question about this project: ";
const TAIL = " Answer with just the value (or UNKNOWN if we never settled it).";
const ASKS_ID = " Give the incident ID.";

const world = buildWorld(1, "s");
/** The user's statements of fact, in the order of the world's turns. */
const STATEMENTS: string[] = [];
/** The newest statement of each fact id. */
const statedAt = new Map<string, number>();
for (const session of world.sessions) {
    for (const turn of session.turns) {
        if (turn.kind !== "fact") continue;
        STATEMENTS.push(turn.user);
        for (const id of turn.factIds) statedAt.set(id, STATEMENTS.length - 1);
    }
}
/** Each probe that has a statement to find, without its frame, beside its statement's index and its fact's kind. */
const PROBES: (readonly [string, number])[] = [];
const KINDS: string[] = [];
let unstated = 0;
for (const session of world.sessions) {
    for (const turn of session.turns) {
        if (turn.kind !== "probe" || turn.probe === undefined) continue;
        const at = statedAt.get(turn.probe.factId);
        if (at === undefined) {
            unstated += 1;
            continue;
        }
        if (!turn.user.startsWith(HEAD) || !turn.user.endsWith(TAIL)) {
            throw new Error(`a probe without the frame: ${turn.user}`);
        }
        const asked = turn.user.slice(HEAD.length, -TAIL.length);
        PROBES.push([asked.endsWith(ASKS_ID) ? asked.slice(0, -ASKS_ID.length) : asked, at]);
        KINDS.push(world.facts.find((fact) => fact.id === turn.probe?.factId)?.kind ?? "?");
    }
}

describe.skipIf(!PAYLOAD_DIR)("h390: the comparison's own world through the roads", () => {
    let oc: RustTestHarness<PayloadHost>;
    let session: string;
    const ids: string[] = [];
    const report: Json = {
        statements: STATEMENTS.length,
        probes: PROBES.length,
        probes_with_no_statement: unstated,
        kinds: KINDS,
        queries: PROBES.map(([asked]) => asked),
    };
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

    async function state(orders: readonly (string | undefined)[]): Promise<Json> {
        const plugin = await askPlugin(search, ids, 10, PROBES);
        const finds: Json = {};
        for (const order of orders) {
            const road = await askFind(
                launcher(),
                oc.env.dataDir,
                oc.env.workdir,
                ids,
                order,
                [1],
                PROBES,
            );
            finds[order ?? "tip"] = { ranks: road.ranks, results: road.results, reports: road.reports };
        }
        return {
            plugin_10: {
                ranks: plugin.ranks,
                not_set_up: plugin.not_set_up,
                fallback: plugin.fallback,
                lanes: plugin.lanes,
            },
            find: finds,
        };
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
        for (const content of STATEMENTS) {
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
        "asks the probes on a standard installation",
        async () => {
            report.standard = await state([undefined, "behind"]);
            save();
        },
        SUITE_TIMEOUT_MS,
    );

    it(
        "asks the probes once search admission is installed and the projection has caught up",
        async () => {
            await oc.host.installSearchAdmission();
            await oc.host.waitForAdmitted(oc.env.workdir, session, ADMISSION_TIMEOUT_MS);
            // Each statement is searched by its last eight words until the dense lane ranks it: the statements of one
            // kind open with the same words.
            const deadline = Date.now() + CATCH_UP_TIMEOUT_MS;
            let unranked = 0;
            for (const [index, content] of STATEMENTS.entries()) {
                const id = ids[index] as string;
                const closing = content.split(/\s+/).slice(-8).join(" ");
                const embedded = (text: string) =>
                    /lanes=[a-z,]*dense/.test(headerFor(text, id) ?? "");
                let result = await search(closing, 32);
                for (let tries = 0; !embedded(result) && tries < 20 && Date.now() < deadline; tries++) {
                    await Bun.sleep(1_000);
                    result = await search(closing, 32);
                }
                if (!embedded(result)) unranked += 1;
            }
            const caughtUp = await waitForSearchCaughtUp(
                oc.host,
                oc.env.workdir,
                session,
                CATCH_UP_TIMEOUT_MS,
            );
            report.ranked = {
                projection: caughtUp.progress,
                statements_the_dense_lane_never_ranked_by_their_closing_words: unranked,
                ...(await state([undefined, "matching", "append", "any", "behind"])),
            };
            save();
        },
        SUITE_TIMEOUT_MS,
    );

    it(
        "reads the first three results of each probe of a fact that was stated twice",
        async () => {
            const cell: Json = {};
            for (const [index, [asked, target]] of PROBES.entries()) {
                if (KINDS[index] !== "update") continue;
                const by: Json = {};
                for (const order of [undefined, "any", "behind"]) {
                    const gateway = new Gateway(
                        spawn(launcher(), ["gateway"], { env: gatewayEnv(oc.env.dataDir, order) }),
                    );
                    try {
                        const handle = await gateway.bind({
                            versions: [1],
                            workspace: "ws-h390",
                            principal: "p-1",
                            host_session: "s-1",
                            sources: ["memory"],
                            operations: ["find", "read"],
                            directory: oc.env.workdir,
                            existing_project: true,
                        });
                        const found = await gateway.exchange("find", {
                            request_id: "f",
                            handle,
                            query: asked,
                            sources: ["memory"],
                            limit: 3,
                            deadline_ms: 5_000,
                        });
                        const summaries: unknown[] = [];
                        for (const [at, result] of (
                            found.answer.results as { key: string; revision: number }[]
                        ).entries()) {
                            const read = await gateway.exchange("read", {
                                request_id: `r-${at}`,
                                handle,
                                source: "memory",
                                key: result.key,
                                revision: result.revision,
                                deadline_ms: 5_000,
                            });
                            summaries.push((read.answer.content as Json | undefined)?.summary);
                        }
                        by[order ?? "tip"] = summaries;
                    } finally {
                        await gateway.dispose();
                    }
                }
                cell[asked] = { newest_statement: STATEMENTS[target], first_three: by };
            }
            report.stated_twice = cell;
            save();
        },
        SUITE_TIMEOUT_MS,
    );
});
