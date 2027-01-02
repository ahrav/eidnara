/**
 * The tag of one sentence over the hand-overs of two named people of one project in OpenCode (outside seat h699,
 * explore, fields): the same questions as `custody-pi.test.ts` asks of Pi, in a shorter walk. Each person has a server
 * of her own on one fixture host. The model and the extractor are scripted. The run writes what each reader is handed,
 * whole, to the file that `H699_OUT` names.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { disposeAll, waitFor } from "../src/harness-primitives";
import { createdId } from "../src/memory-tool-results";
import { createIsolatedEnv, MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { awaitStore, untagged } from "../src/pi-runner/rust-fixture";
import { type HarnessHost, RustTestHarness } from "../src/rust-harness";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { git } from "../src/source-corpus/materialize";
import { memoryBlock } from "../src/standing-rules";
import { awaitCapture, captureConfig, conversation, ScriptedModel } from "../src/statement-roads";

const SAID = {
    typed: "Show me every diff in the pager cq01.",
    noted: "Open every report for me in the viewer cq02.",
    fact: "The nightly build writes every log below the directory cq03.",
    second: "Start every branch name with the prefix cq04.",
    revised: "The nightly build writes every log below the directory cq03 and rotates it weekly.",
};
const TOKENS = ["cq01", "cq02", "cq03", "cq04"];
const PEOPLE = { first: { principal: "mirel" }, second: { principal: "tovik" } };
type Person = keyof typeof PEOPLE;
const MODEL_REF = `mock-anthropic/${MOCK_MODEL_ID}`;
const MARK = "(for this user alone)";

/** The SDK's call of a command, which the shared harness leaves out. */
type Command = { command(call: object): Promise<{ error?: unknown }> };

describe.skipIf(!rustPrereqs.ok)(
    "the tag of a sentence over the hand-overs of two named people in OpenCode",
    () => {
        const roots: string[] = [];
        const servers = new Map<Person, RustTestHarness<HarnessHost>>();
        let host: HermeticHostStack | undefined;
        const seen: Record<string, unknown> = {};

        beforeAll(async () => {
            const { plugin, daemon } = captureConfig(MODEL_REF);
            const root = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-custody-")));
            roots.push(noteFixtureRoot(root));
            const workdir = join(root, "work");
            mkdirSync(workdir);
            git(workdir, ["init", "-q"]);
            host = await HermeticHostStack.start({
                dataDir: join(root, "data"),
                fixtureBin: await buildDirectHostFixture(),
                startTimeoutMs: 120_000,
                daemonConfig: daemon,
            });
            await awaitStore(host, workdir);
            const stack = host;
            // The run stops the host, which the servers share.
            const shared = {
                connectionFile: stack.connectionFile,
                hostLog: () => stack.hostLog(),
                stop: async () => {},
            };
            const model = new ScriptedModel([SAID.typed, SAID.second]);

            const begin = async (person: Person) => {
                let server = servers.get(person);
                if (!server) {
                    const env = { ...createIsolatedEnv(), workdir };
                    roots.push(noteFixtureRoot(dirname(env.dataDir)));
                    const options = { env, eidnaraConfig: { ...plugin, ...PEOPLE[person] } };
                    server = await RustTestHarness.createWithHost(options, async () => shared);
                    servers.set(person, server);
                }
                const serving = server;
                const id = await serving.createSession();
                const session = {
                    id,
                    mock: serving.mock,
                    prompt: (text: string) => serving.sendPrompt(id, text),
                };
                model.install(session.mock);
                const identity = {
                    project_root: workdir,
                    harness: "opencode",
                    session: id,
                    ...PEOPLE[person],
                };
                const before = session.mock.requests().length;
                const type = async (text: string) => {
                    await session.prompt(text);
                    await awaitCapture(model, stack, identity, session, text);
                };
                const tool = (name: string, input: Record<string, unknown>) =>
                    model.call(session, name, input);
                /** The answer of the command ends its request, as an error whose text it is. */
                const command = async (line: string) => {
                    const body = {
                        command: "eidnara-memory-mark",
                        arguments: line,
                        model: MODEL_REF,
                    };
                    const call = serving.client.session as unknown as Command;
                    const { error } = await call.command({ path: { id }, body });
                    return typeof error === "string" ? error : JSON.stringify(error);
                };
                /** What this reader is handed: the list, the block of its first request, each search and the `get` of `ids`. */
                const handed = async (ids: string[]) => {
                    const list = await command("list 1");
                    await session.prompt("What is left to do here?");
                    const block = memoryBlock({ request: conversation(session.mock, before) });
                    const searches: Record<string, string> = {};
                    for (const query of TOKENS)
                        searches[query] = await tool("eidnara_search", { query });
                    const get = untagged(
                        await tool("eidnara_memory", { action: "get", objectIds: ids }),
                    );
                    await awaitCapture(model, stack, identity, session);
                    return { block, searches, get, list };
                };
                return { type, tool, command, handed };
            };

            const mirel = await begin("first");
            await mirel.type(SAID.typed);
            const memory = { action: "create", category: "PROJECT_RULES" };
            const noted = untagged(
                await mirel.tool("eidnara_memory", { ...memory, content: SAID.noted }),
            );
            const fact = untagged(
                await mirel.tool("eidnara_memory", {
                    ...memory,
                    content: SAID.fact,
                    forProject: true,
                }),
            );
            seen.create_answers = { noted, fact };
            const [notedId, factId] = [createdId(noted), createdId(fact)];
            const tovik = await begin("second");
            await tovik.type(SAID.second);
            seen.tovik_revise_answer = untagged(
                await tovik.tool("eidnara_memory", {
                    action: "revise",
                    objectId: factId,
                    category: "PROJECT_RULES",
                    content: SAID.revised,
                }),
            );
            seen.mirel_next_session = await (await begin("first")).handed([notedId, factId]);
            seen.tovik_next_session = await (await begin("second")).handed([notedId, factId]);

            // tovik marks the project's note as stale; his own search says so once the mark stands.
            seen.tovik_mark_answer = await tovik.command(`mark_stale ${factId} --yes`);
            await waitFor(
                "tovik's mark",
                async () =>
                    (await tovik.tool("eidnara_search", { query: "cq03" })).includes(
                        "trust=[stale]",
                    ) || undefined,
                90_000,
                () => String(seen.tovik_mark_answer),
            );
            seen.mirel_after_the_mark = await (await begin("first")).handed([notedId, factId]);
            seen.ids = { notedId, factId };
            const out = process.env.H699_OUT;
            if (out) writeFileSync(out, JSON.stringify(seen, null, 1));
        }, 1_500_000);

        afterAll(async () => {
            try {
                await disposeAll([...servers.values()]);
            } finally {
                await host?.stop();
            }
            for (const root of roots) removeFixtureRoot(root);
        });

        type Handed = { block: string; searches: Record<string, string>; get: string };
        const headers = (handed: Handed, token: string): string[] =>
            (handed.searches[token] ?? "")
                .split("\n")
                .filter((line) => /^\[\d+\] \[memory\] /.test(line));
        const got = (handed: Handed, id: string): Record<string, unknown> | undefined =>
            (JSON.parse(handed.get) as { memories: Record<string, unknown>[] }).memories.find(
                ({ objectId }) => objectId === id,
            );

        /** As the test of the same name in `custody-pi.test.ts`, with tovik's typed sentence as his own row. */
        it("marks the reader's own rows in the block, in a search's answer and in get, and no row of the project", () => {
            const mirel = seen.mirel_next_session as Handed;
            const tovik = seen.tovik_next_session as Handed;
            const { notedId, factId } = seen.ids as Record<string, string>;
            const own = [
                ...headers(mirel, "cq01"),
                ...headers(mirel, "cq02"),
                ...headers(tovik, "cq04"),
            ];
            const shared = [...headers(mirel, "cq03"), ...headers(tovik, "cq03")];
            const marked = {
                blocks_with_the_mark: [mirel.block, tovik.block].filter((block) =>
                    block.includes(MARK),
                ).length,
                search_own: `${own.filter((line) => line.includes(MARK)).length} of ${own.length}`,
                search_project: `${shared.filter((line) => line.includes(MARK)).length} of ${shared.length}`,
                get_own: `${got(mirel, notedId)?.keptFor === "this user alone" ? 1 : 0} of 1`,
                get_project: `${got(mirel, factId)?.keptFor === undefined ? 0 : 1} of 1`,
            };
            console.log(`h699 opencode marked: ${JSON.stringify(marked)}`);
            expect(marked).toEqual({
                blocks_with_the_mark: 2,
                search_own: "3 of 3",
                search_project: "0 of 2",
                get_own: "1 of 1",
                get_project: "0 of 1",
            });
        });

        /** As the test of the same name in `custody-pi.test.ts`. */
        it("says in get that a memory is marked stale, as a search's answer says it", () => {
            const mirel = seen.mirel_after_the_mark as Handed;
            const { factId } = seen.ids as Record<string, string>;
            const header = headers(mirel, "cq03").find((line) => line.includes(` id=${factId} `));
            const marked = {
                search: header?.includes("trust=[stale]") ?? false,
                get: got(mirel, factId)?.stale === true,
            };
            console.log(`h699 opencode stale: ${JSON.stringify(marked)}`);
            expect(marked).toEqual({ search: true, get: true });
        });
    },
);
