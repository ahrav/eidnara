/**
 * The tag of one sentence over the hand-overs of two named people of one project in Pi (outside seat h699, explore,
 * fields). The model and the extractor are scripted. The run writes what each reader is handed, whole, to the file that
 * `H699_OUT` names: the block, each search's answer, the memory tool's `get` and the list.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { callerOf } from "../src/bedrock-peer/answers";
import { disposeAll, waitFor } from "../src/harness-primitives";
import { createdId } from "../src/memory-tool-results";
import { type CapturedRequest, MockProvider } from "../src/mock-provider/server";
import {
    PiRpcClient,
    type PiRpcEvent,
    requireSuccessfulResponse,
} from "../src/pi-runner/rpc-client";
import { awaitStore, textOf, untagged } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { DEFAULT_SCRIPTED_TOOL_USAGE } from "../src/scripted-tool-call";
import { git } from "../src/source-corpus/materialize";
import { memoryBlock, storedRows } from "../src/standing-rules";
import { awaitCapture, captureConfig, conversation, ScriptedModel } from "../src/statement-roads";

const SAID = {
    typed: "Show me every diff in the pager cq01.",
    noted: "Open every report for me in the viewer cq02.",
    fact: "The nightly build writes every log below the directory cq03.",
    second: "Start every branch name with the prefix cq04.",
    revised: "The nightly build writes every log below the directory cq03 and rotates it weekly.",
    changed: "From now on show me every diff in the editor cq01.",
};
const TOKENS = ["cq01", "cq02", "cq03", "cq04"];
/** Eight further sentences of each person, and three of the first person's that she then changes by typing. */
const MORE = {
    first: [
        "Keep every migration reversible cq20.",
        "Name every feature branch after its ticket cq21.",
        "Run the formatter before each commit cq22.",
        "Write the changelog in the past tense cq23.",
        "Pin every dependency to an exact version cq24.",
        "Log every request with its trace id cq25.",
        "Keep the public interface free of abbreviations cq26.",
        "Store every timestamp in UTC cq27.",
    ],
    second: [
        "Review every pull request within a day cq30.",
        "Squash every branch before it is merged cq31.",
        "Tag every release on a Tuesday cq32.",
        "Keep every function below sixty lines cq33.",
        "Write every test name as a sentence cq34.",
        "Close every issue with a link to its change cq35.",
        "Build every image from the pinned base cq36.",
        "Rotate every key at the start of a quarter cq37.",
    ],
    changes: [
        "From now on keep every migration reversible and tested cq20.",
        "From now on write the changelog in the present tense cq23.",
        "From now on store every timestamp in UTC with its offset cq27.",
    ],
};
const FILE = "release-steps.txt";
const PEOPLE = { first: { principal: "mirel" }, second: { principal: "tovik" } };
type Person = keyof typeof PEOPLE;
const MODEL = "anthropic/claude-haiku-4-5";
const TURN = { timeoutMs: 180_000 };

const piPrereqs = detectPiPrereqs();
const prereqs = piPrereqs.ok ? rustPrereqs : piPrereqs;

/**
 * The reading of a request that holds a typed change. A change names the memory shown that holds its token as the one
 * it replaces; every other message of the request is read as the scripted model reads it, by the `sentences` it holds.
 * A request with no typed change among its messages is left to the scripted model: the memories that a request shows
 * can hold the words of an earlier change.
 */
function readsChanges(
    model: ScriptedModel,
    mock: MockProvider,
    sentences: readonly string[],
): void {
    const isChange = ({ role, text }: { role: string; text: string }) =>
        role === "user" && text.startsWith("From now on");
    mock.addMatcher((body) => {
        const { system: told, messages: sent = [] } = body as CapturedRequest["body"];
        const system = textOf({ content: told });
        const lastUser = textOf(sent.filter(({ role }) => role === "user").at(-1));
        const request = { system, messages: "", lastUser };
        if (callerOf(request) !== "memory_capture") return null;
        const { messages, existing_memories } = JSON.parse(
            lastUser.slice(lastUser.indexOf("{")),
        ) as {
            messages: { id: string; role: string; text: string }[];
            existing_memories: { id: string; content: string; can_replace?: boolean }[];
        };
        if (!messages.some(isChange)) return null;
        const decisions = messages.map((message) => {
            const { id, role, text } = message;
            if (!model.offered.has(text))
                model.offered.set(
                    text,
                    existing_memories.map(({ content }) => content),
                );
            if (!isChange(message)) {
                const memories = sentences
                    .filter((sentence) => text.includes(sentence))
                    .map((quote) => ({
                        category: "PROJECT_RULES",
                        content: quote,
                        quote,
                        speaker: role === "user" ? "user" : undefined,
                        duplicate_of: existing_memories.find(({ content }) =>
                            content.includes(quote),
                        )?.id,
                    }));
                return { message_id: id, memories };
            }
            const token = /cq\d\d/.exec(text)?.[0] ?? "none";
            const held = existing_memories.find(
                ({ content, can_replace }) => can_replace && content.includes(token),
            );
            const memory = {
                category: "PROJECT_RULES",
                content: text,
                quote: text,
                speaker: "user",
                lifetime: "lasting",
                replaces: held?.id,
            };
            return { message_id: id, memories: [memory] };
        });
        return {
            text: JSON.stringify({ version: 1, decisions }),
            usage: DEFAULT_SCRIPTED_TOOL_USAGE,
        };
    });
}

describe.skipIf(!prereqs.ok)(
    "the tag of a sentence over the hand-overs of two named people in Pi",
    () => {
        const roots: string[] = [];
        let host: HermeticHostStack | undefined;
        let rpc: PiRpcClient | undefined;
        let closing: Promise<void> | undefined;
        const mock = new MockProvider();
        const seen: Record<string, unknown> = {};

        beforeAll(async () => {
            const { plugin, daemon } = captureConfig(MODEL);
            const root = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-custody-")));
            roots.push(noteFixtureRoot(root));
            const workdir = join(root, "work");
            mkdirSync(workdir);
            writeFileSync(join(workdir, FILE), "Tag the release first.\n");
            git(workdir, ["init", "-q"]);
            host = await HermeticHostStack.start({
                dataDir: join(root, "data"),
                fixtureBin: await buildDirectHostFixture(),
                startTimeoutMs: 120_000,
                daemonConfig: daemon,
            });
            await awaitStore(host, workdir);
            const stack = host;
            const home = () => {
                const env = { ...createPiIsolatedEnv(), workdir };
                roots.push(noteFixtureRoot(env.baseDir));
                return env;
            };
            const homes = { first: home(), second: home() };
            const { baseURL } = await mock.start();
            const sentences = [SAID.typed, SAID.second, ...MORE.first, ...MORE.second];
            const model = new ScriptedModel(sentences);
            readsChanges(model, mock, sentences);
            model.install(mock);

            const begin = async (person: Person) => {
                closing = rpc?.shutdown();
                await closing;
                const pi = new PiRpcClient({
                    env: homes[person],
                    mockProviderURL: baseURL,
                    eidnaraConfig: {
                        ...plugin,
                        ...PEOPLE[person],
                        host: { connection_file: stack.connectionFile },
                    },
                });
                rpc = pi;
                await pi.start();
                const { data } = await pi.sendCommand<{ sessionId?: string }>("get_state");
                if (data?.sessionId === undefined) throw new Error("Pi began no session");
                const send = async (message: string, isEnd: (event: PiRpcEvent) => boolean) => {
                    const end = pi.waitForEvent(isEnd, { ...TURN, label: message });
                    end.catch(() => undefined);
                    requireSuccessfulResponse(await pi.sendCommand("prompt", { message }, TURN));
                    return end;
                };
                const session = {
                    id: data.sessionId,
                    mock,
                    prompt: (text: string) => send(text, ({ type }) => type === "agent_end"),
                };
                const identity = {
                    project_root: workdir,
                    harness: "pi",
                    session: session.id,
                    ...PEOPLE[person],
                };
                const before = mock.requests().length;
                const type = async (text: string) => {
                    await session.prompt(text);
                    await awaitCapture(model, stack, identity, session, text);
                };
                const tool = (name: string, input: Record<string, unknown>, message?: string) =>
                    model.call(session, name, input, message);
                /** What this reader is handed: the block of its first request, each search, the `get` of `ids`, the list. */
                const handed = async (ids: string[]) => {
                    const list = await send("/eidnara-memory-mark list 1", (event) =>
                        String(event.message).startsWith("## Eidnara Memory"),
                    );
                    await session.prompt("What is left to do here?");
                    const request = conversation(mock, before);
                    const block = memoryBlock({ request });
                    const searches: Record<string, string> = {};
                    for (const query of TOKENS)
                        searches[query] = await tool("eidnara_search", { query });
                    const get = untagged(
                        await tool("eidnara_memory", { action: "get", objectIds: ids }),
                    );
                    const rows = await storedRows(stack, identity);
                    await awaitCapture(model, stack, identity, session);
                    return { block, searches, get, list: String(list.message), rows };
                };
                return { session, identity, type, tool, handed, pi };
            };

            // Hand-over 1: mirel's sentence is read and stored; her agent notes one thing for her and one for the project.
            const mirel1 = await begin("first");
            await mirel1.type(SAID.typed);
            // A file that her message names and Pi reads: the block of a later session of hers then lists it.
            await mirel1.tool("read", { path: FILE }, `Read ${FILE} first.`);
            const noted = await mirel1.tool("eidnara_memory", {
                action: "create",
                category: "PROJECT_RULES",
                content: SAID.noted,
            });
            const fact = await mirel1.tool("eidnara_memory", {
                action: "create",
                category: "PROJECT_RULES",
                content: SAID.fact,
                forProject: true,
            });
            // Each answer says whom the memory is kept for.
            seen.create_answers = { noted: untagged(noted), fact: untagged(fact) };
            const notedId = createdId(noted);
            const factId = createdId(fact);
            await awaitCapture(model, stack, mirel1.identity, mirel1.session);
            const typedId =
                (await storedRows(stack, mirel1.identity)).find(({ summary }) =>
                    summary.includes("cq01"),
                )?.id ?? "none";
            const ids = [typedId, notedId, factId];
            seen.ids = { typedId, notedId, factId };

            // Hand-overs 4 and 5: what mirel's next session and tovik's first session are handed.
            seen.mirel_next_session = await (await begin("first")).handed(ids);
            const tovik1 = await begin("second");
            seen.tovik_first_session = await tovik1.handed(ids);

            // Hand-over 2: tovik's agent revises the project's note, and tovik types a rule of his own.
            seen.tovik_revise_answer = untagged(
                await tovik1.tool("eidnara_memory", {
                    action: "revise",
                    objectId: factId,
                    category: "PROJECT_RULES",
                    content: SAID.revised,
                }),
            );
            seen.tovik_revise_for_project_answer = untagged(
                await tovik1.tool("eidnara_memory", {
                    action: "revise",
                    objectId: factId,
                    category: "PROJECT_RULES",
                    content: SAID.revised,
                    forProject: true,
                }),
            );
            await tovik1.type(SAID.second);
            // tovik marks the project's note as stale; his own search says so once the mark stands.
            const revisedId = (
                JSON.parse(String(seen.tovik_revise_for_project_answer)) as { objectId: string }
            ).objectId;
            seen.revisedId = revisedId;
            requireSuccessfulResponse(
                await tovik1.pi.sendCommand(
                    "prompt",
                    { message: `/eidnara-memory-mark mark_stale ${revisedId} --yes` },
                    TURN,
                ),
            );
            await waitFor(
                "tovik's mark",
                async () =>
                    (await tovik1.tool("eidnara_search", { query: "cq03" })).includes(
                        "trust=[stale]",
                    ) || undefined,
                90_000,
                () => "",
            );
            const mirel3 = await begin("first");
            seen.mirel_after_tovik_revised = await mirel3.handed([...ids, revisedId]);
            seen.mirel_revise_own_answer = untagged(
                await mirel3.tool("eidnara_memory", {
                    action: "revise",
                    objectId: notedId,
                    category: "PROJECT_RULES",
                    content: "Open every report for me in the browser cq02.",
                }),
            );

            // mirel changes her own sentence by typing.
            const mirel4 = await begin("first");
            await mirel4.type(SAID.changed);
            seen.mirel_after_own_change = await (await begin("first")).handed(ids);
            seen.tovik_last_session = await (await begin("second")).handed(ids);

            // A merge of mirel's own note with a note of the project, as her agent could try it, and what tovik then finds.
            const merging = await begin("first");
            const memory = (input: Record<string, unknown>) =>
                merging.tool("eidnara_memory", { category: "PROJECT_RULES", ...input });
            const hers = createdId(
                await memory({
                    action: "create",
                    content: "Print every table for me in the landscape format cq08.",
                }),
            );
            const theirs = createdId(
                await memory({
                    action: "create",
                    content: "The release branch is cut every second Tuesday cq09.",
                    forProject: true,
                }),
            );
            const both = {
                action: "merge",
                objectIds: [hers, theirs],
                content:
                    "Print every table in the landscape format cq08; the release branch is cut every second Tuesday cq09.",
            };
            seen.merge = {
                mixed: untagged(await memory(both)),
                mixed_for_project: untagged(await memory({ ...both, forProject: true })),
            };
            const after = await begin("second");
            seen.tovik_after_merge = {
                cq08: await after.tool("eidnara_search", { query: "cq08" }),
                cq09: await after.tool("eidnara_search", { query: "cq09" }),
            };

            // Sixteen further sentences, eight of each person, and three changes: what the block of each then holds.
            const stating = async (person: Person, texts: readonly string[]) => {
                const session = await begin(person);
                for (const text of texts) await session.type(text);
            };
            await stating("first", MORE.first);
            await stating("second", MORE.second);
            await stating("first", MORE.changes);
            seen.more = {
                mirel: await (await begin("first")).handed(ids),
                tovik: await (await begin("second")).handed(ids),
            };

            // What `/eidnara-memory-mark show` says to mirel of the source of her typed sentence (by its first id, which a
            // typed change replaced), of her agent's note and of the project's note that tovik revised and marked.
            const asking = await begin("first");
            const shown = async (line: string, ms: number): Promise<string[]> => {
                const messages: string[] = [];
                const all = asking.pi.waitForEvent(
                    (event) => {
                        if (event.type === "extension_ui_request")
                            messages.push(`${event.method}: ${String(event.message)}`);
                        return false;
                    },
                    { timeoutMs: ms, label: line },
                );
                void asking.pi.sendCommand("prompt", { message: line }).catch(() => undefined);
                await all.catch(() => undefined);
                return messages;
            };
            // The session's first prompt brings the notices of its start, so one goes ahead.
            await shown("/eidnara-memory-mark list 1", 5_000);
            const sources: Record<string, string[]> = {};
            for (const id of [typedId, notedId, revisedId])
                sources[id] = await shown(`/eidnara-memory-mark show ${id}`, 4_000);
            seen.show = sources;
            const out = process.env.H699_OUT;
            if (out) writeFileSync(out, JSON.stringify(seen, null, 1));
        }, 1_500_000);

        afterAll(async () => {
            try {
                await disposeAll([
                    { dispose: async () => closing },
                    { dispose: async () => rpc?.shutdown() },
                    { dispose: () => mock.stop() },
                ]);
            } finally {
                await host?.stop();
            }
            for (const root of roots) removeFixtureRoot(root);
        });

        it("ran every hand-over", () => {
            expect(Object.keys(seen)).toContain("tovik_last_session");
        });

        /**
         * The block marks a line that is kept for its reader alone, and the person's list says "yours". A search's answer
         * and the memory tool's `get` hand the same row to the model, so they say it too. Rejects a search or a `get` that
         * hands a row of the reader's own and a row of the whole project over in one form.
         */
        const MARK = "(for this user alone)";
        type Handed = { block: string; searches: Record<string, string>; get: string };
        /** The header of each result of each search of `handed`, by the token that was searched. */
        const headers = (handed: Handed, token: string): string[] =>
            (handed.searches[token] ?? "")
                .split("\n")
                .filter((line) => /^\[\d+\] \[memory\] /.test(line));
        const got = (handed: Handed, id: string): Record<string, unknown> | undefined =>
            (JSON.parse(handed.get) as { memories: Record<string, unknown>[] }).memories.find(
                ({ objectId }) => objectId === id,
            );

        it("marks the reader's own rows in the block, in a search's answer and in get, and no row of the project", () => {
            const mirel = seen.mirel_next_session as Handed;
            const tovik = seen.tovik_last_session as Handed;
            const { typedId, notedId, factId } = seen.ids as Record<string, string>;
            const own = [
                ...headers(mirel, "cq01"),
                ...headers(mirel, "cq02"),
                ...headers(tovik, "cq04"),
            ];
            const shared = [...headers(mirel, "cq03"), ...headers(tovik, "cq03")];
            const ownGot = [got(mirel, typedId), got(mirel, notedId)];
            const marked = {
                block_lines_of_own_statements: [mirel.block, tovik.block].filter((block) =>
                    block.includes(MARK),
                ).length,
                search_own: `${own.filter((line) => line.includes(MARK)).length} of ${own.length}`,
                search_project: `${shared.filter((line) => line.includes(MARK)).length} of ${shared.length}`,
                get_own: `${ownGot.filter((memory) => memory?.keptFor === "this user alone").length} of ${ownGot.length}`,
                get_project: `${got(mirel, factId)?.keptFor === undefined ? 0 : 1} of 1`,
            };
            console.log(`h699 marked: ${JSON.stringify(marked)}`);
            expect(marked).toEqual({
                block_lines_of_own_statements: 2,
                search_own: "3 of 3",
                search_project: "0 of 2",
                get_own: "2 of 2",
                get_project: "0 of 1",
            });
        });

        /**
         * tovik marked the project's note as stale. The list and a search's answer say so to mirel; `get`, by which the
         * tool's own text has the model read a memory, says it too. Rejects a `get` that hands a memory that a person
         * marked stale over as it hands one that stands.
         */
        it("says in get that a memory is marked stale, as a search's answer says it", () => {
            const mirel = seen.mirel_after_tovik_revised as Handed;
            const id = String(seen.revisedId);
            const header = headers(mirel, "cq03").find((line) => line.includes(` id=${id} `));
            const marked = {
                search: header?.includes("trust=[stale]") ?? false,
                get: got(mirel, id)?.stale === true,
            };
            console.log(`h699 stale: ${JSON.stringify(marked)}`);
            expect(marked).toEqual({ search: true, get: true });
        });

        /**
         * Nine sentences of each person by then. The block of each holds that person's own, each behind the mark and the
         * words "User stated:", with the three changes in the place of what they replaced, and none of the other's.
         * Rejects a block that leaves a sentence out, keeps a replaced one, or holds one of another person.
         */
        it("gives each person's block that person's sentences, each marked, and none of the other's", () => {
            const { mirel, tovik } = seen.more as { mirel: Handed; tovik: Handed };
            const lines = (block: string): string[] =>
                block
                    .split("\n")
                    .filter((line) => /^mem_[0-9a-f]{32}/.test(line))
                    .map((line) => line.replace(/^\S+(?: \[[^\]]*\])?: /, ""))
                    .sort();
            const changed = (text: string): string =>
                MORE.changes.find((change) => change.endsWith(text.slice(-5))) ?? text;
            const own = (texts: readonly string[]): string[] =>
                texts.map((text) => `${MARK} User stated: ${text}`).sort();
            const hers = own([SAID.changed, ...MORE.first.map(changed)]);
            const his = own([SAID.second, ...MORE.second]);
            const held = (got: string[], want: string[]) =>
                `${got.filter((line) => want.includes(line)).length} of ${want.length}`;
            console.log(
                `h699 blocks: ${JSON.stringify({
                    mirel: held(lines(mirel.block), hers),
                    tovik: held(lines(tovik.block), his),
                    lines: [lines(mirel.block).length, lines(tovik.block).length],
                    of_the_other:
                        lines(mirel.block).filter((line) => his.includes(line)).length +
                        lines(tovik.block).filter((line) => hers.includes(line)).length,
                })}`,
            );
            expect(lines(mirel.block)).toEqual(hers);
            expect(lines(tovik.block)).toEqual(his);
        });
    },
);
