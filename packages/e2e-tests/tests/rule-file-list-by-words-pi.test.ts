/**
 * Outside seat h395 (use, usability): the list by words of `/eidnara-memory-mark`, as the README's section "A rule file
 * beside memory" sends a person to it. It stands on the seat's own branch and belongs to no pull request.
 *
 * The section says: "After you change the file, `/eidnara-memory-mark list WORDS` finds memories that hold those
 * words, and `/eidnara-memory-mark mark_stale <object_id>` takes one out of the block." A person who changed a line of
 * the rule file types a word of that line. Three things then stand between the person and the memories:
 *
 * - a list by words shows three memories and names no way to a fourth, also once the three are marked stale;
 * - a number typed alone, as a port or a version is, is read as a page of the plain list;
 * - a word is looked for in the ids as well, so a short word of the letters a to f counts memories that do not hold it.
 *
 * Real Pi in RPC mode over the fixture daemon. The notes are written by the plugin's own tool body, as an agent's
 * `eidnara_memory` call writes them; the commands are typed into Pi.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    disconnectKernelTransports,
    kernelClientResolver,
} from "@eidnara/opencode/hooks/context/kernel-transport";
import { executeEidnaraMemory } from "@eidnara/opencode/tools/eidnara-memory/execute";
import { createdId } from "../src/memory-tool-results";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, type PiRpcEvent } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { git } from "../src/source-corpus/materialize";

const piPrereqs = detectPiPrereqs();
const active = rustPrereqs.ok && piPrereqs.ok;

/** Twelve notes that hold the word "tests". */
const WITH_TESTS = [
    "Run the unit tests before each commit.",
    "The integration tests need a running Postgres.",
    "Slow tests are tagged @slow and skipped in CI.",
    "Snapshot tests live beside the component they cover.",
    "Flaky tests go to the quarantine list in ci/flaky.txt.",
    "The tests of the ledger module use the in-memory clock.",
    "Load tests run nightly against the staging cluster.",
    "Contract tests pin the partner API at version 3.",
    "End-to-end tests start the service on port 18080.",
    "Property tests use a fixed seed in CI.",
    "Golden tests are regenerated with make golden.",
    "The tests directory mirrors the src directory.",
];
const PORT = "The service listens on port 8080.";
/** Two notes whose text holds "db". */
const WITH_DB = [
    "The db schema is owned by the ledger team.",
    "Every db change ships with a rollback script.",
];
const NOTES = [...WITH_TESTS, PORT, ...WITH_DB];
const HEADING = "## Eidnara Memory";

describe.skipIf(!active)("the list by words that the rule-file section names, in Pi", () => {
    let root: string | undefined;
    let host: HermeticHostStack | undefined;
    let mock: MockProvider | undefined;
    let pi: PiRpcClient | undefined;
    /** The id of each note, by its text. */
    const ids = new Map<string, string>();

    /** What Pi shows under Eidnara's heading for `line`, typed as a person types it: a notice, or an entry of the session. */
    const typed = async (line: string): Promise<string> => {
        if (!pi) throw new Error("Pi was not started");
        const isNotice = (event: PiRpcEvent) => String(event.message).startsWith(HEADING);
        const shown = pi.waitForEvent(
            (event: PiRpcEvent) =>
                isNotice(event) || JSON.stringify(event).includes(`${HEADING}: `),
            { timeoutMs: 120_000, label: line },
        );
        shown.catch(() => undefined);
        await pi.sendCommand("prompt", { message: line }, { timeoutMs: 120_000 });
        const event = await shown;
        if (isNotice(event)) return String(event.message);
        // The entry's text as its JSON holds it, from the heading to the quote that ends that string.
        const text = JSON.stringify(event);
        const at = text.indexOf(HEADING);
        let until = at;
        while (until < text.length && text[until] !== '"') until += text[until] === "\\" ? 2 : 1;
        return JSON.parse(`"${text.slice(at, until)}"`);
    };

    beforeAll(async () => {
        root = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-h395-"))));
        const workdir = join(root, "work");
        mkdirSync(workdir);
        git(workdir, ["init", "-q"]);
        host = await HermeticHostStack.start({
            dataDir: join(root, "data"),
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
        });
        await awaitStore(host, workdir);
        const agent = kernelClientResolver({ host: { connection_file: host.connectionFile } })({
            sessionId: "ses-agent",
            projectRoot: workdir,
        });
        const write = async (content: string, call: number): Promise<string> => {
            const answer = await executeEidnaraMemory({
                client: agent,
                action: "create",
                args: { action: "create", content, category: "PROJECT_RULES" },
                identity: { sessionId: "ses-agent", toolCallId: `call-h395-${call}` },
                actor: "agent:opencode",
                disputeAdmitted: false,
            });
            return createdId(answer);
        };
        let call = 0;
        for (const note of NOTES) ids.set(note, await write(note, call++));
        // Notes on other matters, until the id of one holds the letters "db": an id is 32 hexadecimal characters.
        for (
            let n = 0;
            n < 200 && ![...ids].some(([text, id]) => !text.includes("db") && id.includes("db"));
            n++
        )
            ids.set(
                `Pagination uses opaque cursors, rule ${n}.`,
                await write(`Pagination uses opaque cursors, rule ${n}.`, call++),
            );

        mock = new MockProvider();
        const { baseURL } = await mock.start();
        const env = { ...createPiIsolatedEnv(), workdir };
        noteFixtureRoot(env.baseDir);
        pi = new PiRpcClient({
            env,
            mockProviderURL: baseURL,
            eidnaraConfig: { host: { connection_file: host.connectionFile } },
        });
        await pi.start();
    }, 900_000);

    afterAll(async () => {
        try {
            await pi?.shutdown();
        } finally {
            disconnectKernelTransports();
            try {
                await mock?.stop();
            } finally {
                await host?.stop();
            }
        }
        if (pi) removeFixtureRoot(pi.env.baseDir);
        if (root) removeFixtureRoot(root);
    });

    it("leads to every memory that holds the word, by the commands its answers name", async () => {
        const wanted = new Set(WITH_TESTS.map((note) => ids.get(note)));
        const reached = new Set<string>();
        let line: string | undefined = "/eidnara-memory-mark list tests";
        const answers: string[] = [];
        // Each answer's own next command is followed: the plain list prints one under "Next page:".
        for (let step = 0; line !== undefined && step < 12; step++) {
            const answer = await typed(line);
            answers.push(answer);
            for (const id of answer.match(/mem_[0-9a-f]{32}/g) ?? [])
                if (wanted.has(id)) reached.add(id);
            const lines = answer.split("\n");
            const at = lines.indexOf("Next page:");
            line = at < 0 ? undefined : lines[at + 1];
        }
        expect(answers[0]).toContain(`12 of ${ids.size} memories`);
        expect(reached.size, `the answers:\n${answers.join("\n---\n")}`).toBe(12);
    }, 300_000);

    it("goes on to the next three once the person has marked the first three stale", async () => {
        const first = await typed("/eidnara-memory-mark list tests");
        const rows = (answer: string) => answer.match(/^- mem_[0-9a-f]{32}$/gm) ?? [];
        expect(rows(first)).toHaveLength(3);
        for (const row of rows(first))
            expect(await typed(`/eidnara-memory-mark mark_stale ${row.slice(2)}`)).toContain(
                "Applied",
            );
        const again = await typed("/eidnara-memory-mark list tests");
        // A person who has dealt with three is shown the next three of the twelve, or the command for them.
        const isSame = rows(again).join() === rows(first).join();
        expect(!isSame || again.includes("Next page:"), again).toBe(true);
    }, 300_000);

    it("looks for a number typed alone, or says that it read a page", async () => {
        const answer = await typed("/eidnara-memory-mark list 8080");
        const saysPage = /8080[^\n]*page|page[^\n]*8080/.test(answer);
        expect(answer.includes(PORT) || saysPage, answer).toBe(true);
    }, 300_000);

    it("counts the memories whose text holds the word", async () => {
        const inText = [...ids.keys()].filter((text) => text.toLowerCase().includes("db")).length;
        const answer = await typed("/eidnara-memory-mark list db");
        const counted = Number(/^(\d+) of \d+ memor/m.exec(answer.slice(HEADING.length))?.[1]);
        expect(counted, answer).toBe(inText);
    }, 300_000);
});
