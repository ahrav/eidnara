/**
 * Outside seat h390: why the prototype's order does not reach a version 2 binding. Eight memories, search admission
 * installed, and one Find for question 7 under the order `any` through a version 1 and a version 2 binding, each with
 * the prototype's trace on (`EIDNARA_H390_FIND_TRACE`), whose lines on the gateway's standard error say what
 * `retrieval.query` answered that binding's route and what the read of the ranked ids gave. The trace is in the
 * working tree for this run alone and in no commit.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { join } from "node:path";
import { disposeAll } from "../../../packages/e2e-tests/src/harness-primitives";
import { createdId } from "../../../packages/e2e-tests/src/memory-tool-results";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness";
import { PayloadHost, waitForSearchCaughtUp } from "../../../packages/e2e-tests/src/rust-runner/payload-host";
import { runScriptedToolCall } from "../../../packages/e2e-tests/src/scripted-tool-call";
import { git } from "../../../packages/e2e-tests/src/source-corpus/materialize";
import { MEMORIES, QUESTIONS } from "./paraphrase-set";
import { ADMISSION_TIMEOUT_MS, CATCH_UP_TIMEOUT_MS, FOUR_OFF, Gateway, gatewayEnv, headerFor, PAYLOAD_DIR, SUITE_TIMEOUT_MS } from "./roads";

describe.skipIf(!PAYLOAD_DIR)("h390: the route's answer to a version 1 and a version 2 binding", () => {
    let oc: RustTestHarness<PayloadHost>;
    let session: string;
    const ids: string[] = [];
    const tool = async (name: string, input: Record<string, unknown>) =>
        (await runScriptedToolCall(oc, session, { tool: name, input, prompt: `Run ${name}.` })).resultText;

    beforeAll(async () => {
        oc = await RustTestHarness.createWithHost({ eidnaraConfig: FOUR_OFF }, async (env) => {
            git(env.workdir, ["init", "-q"]);
            return PayloadHost.start(env.dataDir, PAYLOAD_DIR as string);
        });
        session = await oc.createSession();
        for (const content of MEMORIES.slice(4, 12)) {
            ids.push(createdId(await tool("eidnara_memory", { action: "create", content, category: "PROJECT_RULES" })));
        }
        await oc.host.installSearchAdmission();
        await oc.host.waitForAdmitted(oc.env.workdir, session, ADMISSION_TIMEOUT_MS);
        const deadline = Date.now() + CATCH_UP_TIMEOUT_MS;
        for (const [index, content] of MEMORIES.slice(4, 12).entries()) {
            const opening = content.split(/\s+/).slice(0, 8).join(" ");
            const embedded = (text: string) => /lanes=[a-z,]*dense/.test(headerFor(text, ids[index] as string) ?? "");
            let result = await tool("eidnara_search", { query: opening, sources: ["memory"], limit: 10 });
            while (!embedded(result) && Date.now() < deadline) {
                await Bun.sleep(1_000);
                result = await tool("eidnara_search", { query: opening, sources: ["memory"], limit: 10 });
            }
        }
        await waitForSearchCaughtUp(oc.host, oc.env.workdir, session, CATCH_UP_TIMEOUT_MS);
    }, SUITE_TIMEOUT_MS);

    afterAll(async () => {
        await disposeAll([oc]);
    }, 120_000);

    it("prints the trace of each binding", async () => {
        const [question, target] = QUESTIONS[6] as readonly [string, number];
        for (const versions of [[1], [2]]) {
            const gateway = new Gateway(
                spawn(join(PAYLOAD_DIR as string, "payload/bin/eidnara-host"), ["gateway"], {
                    env: gatewayEnv(oc.env.dataDir, "any", { EIDNARA_H390_FIND_TRACE: "1" }),
                }),
            );
            try {
                const handle = await gateway.bind({
                    versions,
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
                    query: question,
                    sources: ["memory"],
                    limit: 32,
                    deadline_ms: 5_000,
                });
                const keys = (found.answer.results as { key: string }[]).map((result) => result.key);
                const trace = gateway.standardError.split("\n").filter((line) => line.includes("h390 trace"));
                console.log(
                    `[h390-trace] versions=${JSON.stringify(versions)} results=${keys.length} wanted_rank=${keys.indexOf(ids[target - 4] as string) + 1} report=${JSON.stringify(found.answer.sources)}\n${trace.join("\n")}`,
                );
            } finally {
                await gateway.dispose();
            }
        }
        expect(ids.length).toBe(8);
    }, SUITE_TIMEOUT_MS);
});
