/**
 * Outside seat h390: what a Find ordered by the daemon's search route must not do, run on the prototype's build.
 *
 * One daemon of the built payload with search admission installed and the projection caught up, the repository's 60
 * memories written by `eidnara_memory` in an OpenCode session with the four capabilities off, and for each cell a
 * gateway of its own under each order (`EIDNARA_H390_FIND_ORDER` unset, `matching`, `append`, `any`):
 * - the same Find five times in one process and in two processes;
 * - a version 2 binding beside the version 1 binding of the other file;
 * - another workspace's memory with the words of a wanted one;
 * - a memory archived behind the projection, at once and once the projection has caught up;
 * - a memory revised behind the projection, at once and once the projection has caught up;
 * - the project's memory switched off.
 * The file asserts only what the cells need to stand and writes what each order answered to `H390_OUT`.
 *
 * Run from `packages/e2e-tests`:
 *   EIDNARA_E2E_PAYLOAD_DIR=<payload> H390_OUT=<report.json> bun test ../../outside/h390/rig/route-order-must-nots.test.ts
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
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
import { MOCK_MODEL_ID } from "../../../packages/e2e-tests/src/opencode-runner/spawn";
import { runScriptedToolCall } from "../../../packages/e2e-tests/src/scripted-tool-call";
import { git } from "../../../packages/e2e-tests/src/source-corpus/materialize";
import { managedSubtreePath } from "../../../packages/opencode-plugin/src/shared/host-lifecycle/paths";
import { MEMORIES, QUESTIONS } from "./paraphrase-set";
import {
    ADMISSION_TIMEOUT_MS,
    askFind,
    CATCH_UP_TIMEOUT_MS,
    FOUR_OFF,
    Gateway,
    gatewayEnv,
    headerFor,
    type Json,
    OUT,
    PAYLOAD_DIR,
    rankedIds,
    SUITE_TIMEOUT_MS,
    timeFind,
} from "./roads";

const ORDERS = [undefined, "matching", "append", "any", "behind"] as const;
const nameOf = (order: string | undefined) => order ?? "tip";

/** Question 7 and its memory, which the dense lane alone ranks; question 9, which the route ranks first; question 19. */
const ASYNC_TASK = QUESTIONS[6] as readonly [string, number];
const PICTURES = QUESTIONS[8] as readonly [string, number];
const CREDENTIALS = QUESTIONS[18] as readonly [string, number];
const REVISED = "Passwords are hashed with scrypt since the audit of May; older hashes are upgraded at the next login.";

describe.skipIf(!PAYLOAD_DIR)("h390: what an order by the search route must not do", () => {
    let oc: RustTestHarness<PayloadHost>;
    let session: string;
    const ids: string[] = [];
    const report: Json = {};
    const launcher = () => join(PAYLOAD_DIR as string, "payload/bin/eidnara-host");

    const tool = async (name: string, input: Json) =>
        (await runScriptedToolCall(oc, session, { tool: name, input, prompt: `Run ${name}.` }))
            .resultText;
    const search = (query: string, limit = 10) =>
        tool("eidnara_search", { query, sources: ["memory"], limit });

    /** One Find at limit 32 through a gateway of its own, and a Read of each result. */
    async function findOnce(order: string | undefined, query: string, bind: Json = {}) {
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
                ...bind,
            });
            const found = await gateway.exchange("find", {
                request_id: "f",
                handle,
                query,
                sources: ["memory"],
                limit: 32,
                deadline_ms: 5_000,
            });
            const results = found.answer.results as {
                key: string;
                revision: number;
                label?: string;
            }[];
            const source = (found.answer.sources as Json[])[0] as Json;
            const reads: Json[] = [];
            for (const [at, result] of results.entries()) {
                const read = await gateway.exchange("read", {
                    request_id: `r-${at}`,
                    handle,
                    source: "memory",
                    key: result.key,
                    revision: result.revision,
                    deadline_ms: 5_000,
                });
                reads.push({
                    outcome: read.answer.outcome,
                    summary: (read.answer.content as Json | undefined)?.summary,
                });
            }
            return {
                keys: results.map((result) => result.key),
                revisions: results.map((result) => result.revision),
                labels: results.map((result) => result.label ?? null),
                report: [source.outcome, source.gap, source.freshness]
                    .filter((part) => part !== undefined)
                    .join("/"),
                reads,
            };
        } finally {
            await gateway.dispose();
        }
    }

    /** What one cell saw of `id` under each order: its place among the keys, the report, and the Read of that place. */
    async function byOrder(query: string, id: string, bind: Json = {}): Promise<Json> {
        const cell: Json = {};
        for (const order of ORDERS) {
            const found = await findOnce(order, query, bind);
            const at = found.keys.indexOf(id);
            cell[nameOf(order)] = {
                rank: at < 0 ? null : at + 1,
                results: found.keys.length,
                report: found.report,
                revision: at < 0 ? null : found.revisions[at],
                label: at < 0 ? null : found.labels[at],
                read: at < 0 ? null : found.reads[at],
                reads_not_content: found.reads.filter((read) => read.outcome !== "content").length,
            };
        }
        return cell;
    }

    const caughtUp = () =>
        waitForSearchCaughtUp(oc.host, oc.env.workdir, session, CATCH_UP_TIMEOUT_MS);

    function save(): void {
        if (!OUT) return;
        mkdirSync(dirname(OUT), { recursive: true });
        writeFileSync(OUT, `${JSON.stringify(report, null, 1)}\n`);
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
        await oc.host.installSearchAdmission();
        await oc.host.waitForAdmitted(oc.env.workdir, session, ADMISSION_TIMEOUT_MS);
        const deadline = Date.now() + CATCH_UP_TIMEOUT_MS;
        for (const [index, content] of MEMORIES.entries()) {
            const id = ids[index] as string;
            const opening = content.split(/\s+/).slice(0, 8).join(" ");
            const embedded = (text: string) => /lanes=[a-z,]*dense/.test(headerFor(text, id) ?? "");
            let result = await search(opening);
            while (!embedded(result) && Date.now() < deadline) {
                await Bun.sleep(1_000);
                result = await search(opening);
            }
            if (!embedded(result)) throw new Error(`the dense lane never ranked memory ${index}`);
        }
        report.projection = (await caughtUp()).progress;
    }, SUITE_TIMEOUT_MS);

    afterAll(async () => {
        save();
        await disposeAll([oc]);
    }, 120_000);

    it(
        "answers the same Find the same way, five passes in one process and in two processes",
        async () => {
            const cell: Json = {};
            for (const order of ORDERS) {
                const passes = await timeFind(launcher(), oc.env.dataDir, oc.env.workdir, order);
                const one = await askFind(launcher(), oc.env.dataDir, oc.env.workdir, ids, order);
                const two = await askFind(launcher(), oc.env.dataDir, oc.env.workdir, ids, order);
                cell[nameOf(order)] = {
                    same_in_one_process: passes.same_keys_as_first_pass,
                    same_in_two_processes: JSON.stringify(one.keys) === JSON.stringify(two.keys),
                    ranks: one.ranks,
                };
            }
            report.same_find_twice = cell;
            save();
        },
        SUITE_TIMEOUT_MS,
    );

    it(
        "orders a version 2 binding's Find as a version 1 binding's",
        async () => {
            const cell: Json = {};
            for (const order of ORDERS) {
                const one = await askFind(launcher(), oc.env.dataDir, oc.env.workdir, ids, order);
                const two = await askFind(launcher(), oc.env.dataDir, oc.env.workdir, ids, order, [
                    2,
                ]);
                cell[nameOf(order)] = {
                    ranks_version_1: one.ranks,
                    ranks_version_2: two.ranks,
                    reports_version_2: two.reports,
                    same_keys: JSON.stringify(one.keys) === JSON.stringify(two.keys),
                };
            }
            report.version_2 = cell;
            save();
        },
        SUITE_TIMEOUT_MS,
    );

    it(
        "leaves another workspace's memory out, though it holds the words of a wanted one",
        async () => {
            const [question, target] = ASYNC_TASK;
            const memory = {
                category: "PROJECT_RULES",
                summary: MEMORIES[target] as string,
                rationale: "",
                source_kind: "assistant",
                lineage: "eidnara_memory",
            };
            const statement = {
                workspace: "ws-elsewhere",
                write: { put: { name: "foreign", memory } },
            };
            writeFileSync(join(managedSubtreePath(oc.env.dataDir), "portable-seeding.marker"), "");
            let foreign: string | undefined;
            for (let attempt = 0; attempt < 50 && foreign === undefined; attempt++) {
                const seeded = oc.host.seed(statement);
                if (seeded.status === 0) {
                    foreign = (JSON.parse(seeded.stdout) as { object_id: string }).object_id;
                } else if (seeded.status !== 1 || !seeded.stderr.includes("daemon_unreachable")) {
                    throw new Error(`the foreign memory was not seeded: ${seeded.stderr}`);
                } else Bun.sleepSync(10);
            }
            expect(foreign).toMatch(/^mem_[0-9a-f]{32}$/);
            await caughtUp();
            const elsewhere = { workspace: "ws-elsewhere", directory: undefined, existing_project: undefined };
            report.other_workspace = {
                // The project's own Find for the question: the foreign key's place, which must be none.
                in_the_projects_find: await byOrder(question, foreign as string),
                the_projects_own_memory: await byOrder(question, ids[target] as string),
                // The foreign workspace's own Find for the same question: whether its one memory is found there.
                in_its_own_find: await byOrder(question, foreign as string, elsewhere),
            };
            save();
        },
        SUITE_TIMEOUT_MS,
    );

    it(
        "leaves an archived memory out, at once and once the projection has caught up",
        async () => {
            const [question, target] = PICTURES;
            const id = ids[target] as string;
            const before = await byOrder(question, id);
            const archived = await tool("eidnara_memory", {
                action: "archive",
                objectId: id,
                reason: "h390: retired for the run",
            });
            const at_once = await byOrder(question, id);
            const lag = (await caughtUp()).progress;
            report.archived = {
                tool_answer: archived.slice(0, 300),
                before,
                at_once,
                caught_up: await byOrder(question, id),
                projection: lag,
                plugin_rank_behind: rankedIds(await search(question)).indexOf(id) + 1,
            };
            save();
        },
        SUITE_TIMEOUT_MS,
    );

    it(
        "serves a revised memory under its key at its head, or not at all",
        async () => {
            const [question, target] = CREDENTIALS;
            const id = ids[target] as string;
            const before = await byOrder(question, id);
            const revised = await tool("eidnara_memory", {
                action: "revise",
                objectId: id,
                content: REVISED,
                category: "PROJECT_RULES",
            });
            const at_once = await byOrder(question, id);
            const lag = (await caughtUp()).progress;
            report.revised = {
                tool_answer: revised.slice(0, 300),
                wanted_summary: REVISED,
                before,
                at_once,
                caught_up: await byOrder(question, id),
                projection: lag,
            };
            save();
        },
        SUITE_TIMEOUT_MS,
    );

    it(
        "leaves a rejected approach out once it has expired, though the projection ranked it while it stood",
        async () => {
            // Two rejected approaches: one that expires 25 s from now, one that stands for 30 days.
            const brief = Date.now() + 25_000;
            const reject = async (antiMemory: Json) =>
                createdId(
                    await tool("eidnara_memory", {
                        action: "create",
                        category: "REJECTED_APPROACH",
                        antiMemory,
                    }),
                );
            const expiring = await reject({
                trigger: "Speeding up the nightly spreadsheet export",
                rejectedStrategy: "Building the CSV inside the request handler",
                rejectionReason: "It timed out for the largest accounts",
                expiresAt: brief,
            });
            const standing = await reject({
                trigger: "Speeding up the dashboard",
                rejectedStrategy: "Keeping the dashboard totals in Redis for an hour",
                rejectionReason: "Stale totals confused the finance team",
                expiresAt: Date.now() + 30 * 86_400_000,
            });
            // One question with no word of the record beyond a stop word, and one that holds three of its words.
            const apart = "why did we stop generating big downloads synchronously";
            const sharing = "CSV request handler";
            await caughtUp();
            const while_it_stood = {
                apart: await byOrder(apart, expiring),
                sharing: await byOrder(sharing, expiring),
            };
            const stood_ms = brief - Date.now();
            await Bun.sleep(Math.max(0, brief - Date.now()) + 1_500);
            report.expired = {
                stood_ms_behind_the_first_finds: stood_ms,
                while_it_stood,
                expired: {
                    apart: await byOrder(apart, expiring),
                    sharing: await byOrder(sharing, expiring),
                },
                the_standing_one: await byOrder("why not cache the dashboard totals", standing),
                projection: (await caughtUp()).progress,
            };
            save();
        },
        SUITE_TIMEOUT_MS,
    );

    it(
        "serves a memory marked stale with its label, behind the rows that the route ranks",
        async () => {
            const [question, target] = QUESTIONS[9] as readonly [string, number];
            const id = ids[target] as string;
            const before = await byOrder(question, id);
            const session_api = oc.client.session as typeof oc.client.session & {
                command: (opts: {
                    path: { id: string };
                    body: { command: string; arguments: string; model: string };
                }) => Promise<{ error?: unknown; response?: { status?: number } }>;
            };
            const marked = await session_api.command({
                path: { id: session },
                body: {
                    command: "eidnara-memory-mark",
                    arguments: `mark_stale ${id} --yes`,
                    model: `mock-anthropic/${MOCK_MODEL_ID}`,
                },
            });
            const at_once = await byOrder(question, id);
            const lag = (await caughtUp()).progress;
            report.marked_stale = {
                command_answer: String(marked.error).slice(0, 300),
                before,
                at_once,
                caught_up: await byOrder(question, id),
                projection: lag,
                plugin_rank_behind: rankedIds(await search(question)).indexOf(id) + 1,
            };
            save();
        },
        SUITE_TIMEOUT_MS,
    );

    it(
        "finds nothing through a binding made while the project's memory is off",
        async () => {
            const [question, target] = QUESTIONS[0] as readonly [string, number];
            const directory = join(oc.env.workdir, ".eidnara");
            mkdirSync(directory, { recursive: true });
            writeFileSync(join(directory, "eidnara.jsonc"), '{ "memory": { "enabled": false } }\n');
            try {
                report.memory_off = await byOrder(question, ids[target] as string);
            } finally {
                rmSync(directory, { recursive: true, force: true });
            }
            report.memory_on_again = await byOrder(question, ids[target] as string);
            save();
        },
        SUITE_TIMEOUT_MS,
    );
});
