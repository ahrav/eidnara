/**
 * Whose words a session is given, where the user files of two people of one project name them: see the README. The same
 * readers ask a later session of the first person and one of the second. The model and the extractor are scripted
 * (`src/statement-roads.ts`), so what a real model would note is not judged. The fixture ranks no search, so a search
 * here reads the stored rows. A ranked one does not find a person's note.
 */

import { afterAll, beforeAll, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { CapturedBedrockRequest } from "./bedrock-peer/server";
import { createdId } from "./memory-tool-results";
import { awaitStore, untagged } from "./pi-runner/rust-fixture";
import { noteFixtureRoot, removeFixtureRoot } from "./rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "./rust-runner/hermetic-host";
import { standingRules, storedRows } from "./standing-rules";
import {
    awaitCapture,
    captureConfig,
    conversation,
    hitTexts,
    type RoadSession,
    ScriptedModel,
} from "./statement-roads";

const SAID = {
    nameless: "Cut every release from the branch qn01.",
    typed: "Show me every diff in the pager qn02.",
    noted: "Open every report for me in the viewer qn03.",
    fact: "The nightly build writes every log below the directory qn04.",
    second: "Start every branch name with the prefix qn05.",
};
/** What memory holds of the first four: capture says who typed a sentence, and a note is stored as it was written. */
const HELD = {
    nameless: `User stated: ${SAID.nameless}`,
    typed: `User stated: ${SAID.typed}`,
    noted: SAID.noted,
    fact: SAID.fact,
};
const tokenOf = (text: string): string => /qn\d\d/.exec(text)?.[0] ?? "";
/** Which of the first person's preferences `text` tells of. */
const hersIn = (text: string) => [SAID.typed, SAID.noted].filter((s) => text.includes(tokenOf(s)));

const PEOPLE = { nobody: {}, first: { principal: "mirel" }, second: { principal: "tovik" } };
export type Person = keyof typeof PEOPLE;

export interface PersonSession extends RoadSession {
    /** What `/eidnara-memory-mark list <page>` shows in the session. */
    list(page: number): Promise<string>;
}

/** What the homes of a run are made on. */
export interface Project {
    readonly host: HermeticHostStack;
    readonly workdir: string;
    /** The directories that the run removes behind its last process. */
    readonly roots: string[];
    /** What the run sets in the user file of `person`. */
    userFile(person: Person): Record<string, unknown>;
}

/** Pi or OpenCode with the product in it, and a home for each person. */
export interface Homes {
    /** Begins a session of `person` in the project. It may end the one before. */
    open(person: Person): Promise<PersonSession>;
    close(): Promise<void>;
}

/** The text of each row on every page of the list, without its id and what the list says of it, sorted. */
async function listedTexts(session: PersonSession): Promise<string[]> {
    const texts: string[] = [];
    for (let page = 1, pages = 1; page <= pages; page += 1) {
        const list = await session.list(page);
        pages = Number(new RegExp(`, page ${page} of (\\d+)\\.$`, "m").exec(list)?.[1]);
        if (!pages) throw new Error(`no page of the list: ${list}`);
        const lines = list.split("\n");
        const rows = lines.filter((_, at) => /^- mem_[0-9a-f]{32}$/.test(lines[at - 1] ?? ""));
        texts.push(...rows.map((line) => line.replace(/^ {2}[^:]*: /, "")));
    }
    return texts.sort();
}

/** Brings the sentences in, each once, and returns what a later session of the first person and one of the second are given. */
async function live(name: "pi" | "opencode", { host, workdir }: Project, homes: Homes) {
    const model = new ScriptedModel(Object.values(SAID));
    const begin = async (person: Person) => {
        const session = await homes.open(person);
        model.install(session.mock);
        const claimed = { project_root: workdir, harness: name, session: session.id };
        const identity = { ...claimed, ...PEOPLE[person] };
        /** Waits until capture has read what was said, `text` included. */
        const read = (text?: string) => awaitCapture(model, host, identity, session, text);
        const type = async (text: string) => {
            await session.prompt(text);
            await read(text);
        };
        return { session, identity, read, type };
    };

    await (await begin("nobody")).type(SAID.nameless);
    const first = await begin("first");
    await first.type(SAID.typed);
    const note = async (content: string, more: { forProject?: true } = {}) => {
        const input = { action: "create", category: "PROJECT_RULES", content, ...more };
        const answer = await model.call(first.session, "eidnara_memory", input);
        if (!answer.includes('"outcome":"applied"')) throw new Error(`not noted: ${answer}`);
        return createdId(answer);
    };
    const noted = await note(SAID.noted);
    const fact = await note(SAID.fact, { forProject: true });
    await first.read();
    const rows = await storedRows(host, first.identity);
    const typed = rows.find(({ summary }) => summary === HELD.typed)?.id;
    if (typed === undefined) throw new Error("capture stored no typed preference");

    const givenTo = async ({ session, read }: Awaited<ReturnType<typeof begin>>) => {
        const before = session.mock.requests().length;
        await session.prompt("What is left to do here?");
        const request = conversation(session.mock, before);
        // `standingRules` reads `request` alone.
        const rules = standingRules({ request } as CapturedBedrockRequest);
        const hits: Record<string, string[]> = {};
        for (const [act, text] of Object.entries(HELD)) {
            const query = tokenOf(text);
            hits[act] = hitTexts(await model.call(session, "eidnara_search", { query }), query);
        }
        const listed = await listedTexts(session);
        const ids = { action: "get", objectIds: [typed, noted, fact] };
        const got = untagged(await model.call(session, "eidnara_memory", ids));
        await read();
        return { firstRequest: `${request.system}\n${request.messages}`, rules, hits, listed, got };
    };
    const hers = await givenTo(await begin("first"));
    const second = await begin("second");
    const his = await givenTo(second);
    await second.type(SAID.second);
    const isHeldFor = async ({ identity }: typeof first) =>
        (await storedRows(host, identity)).some(({ summary }) => summary.includes(SAID.second));
    // The second read is the first person's: where the sentence went to the project, it is stored by then.
    const heldFor = { second: await isHeldFor(second), first: await isHeldFor(first) };
    return { hers, his, offered: model.offered.get(SAID.second)?.join("\n") ?? "", heldFor };
}

/** The tests of one harness, on the homes that `start` makes. */
export function itKeepsEachPersonsWords(
    name: "pi" | "opencode",
    model: string,
    start: (project: Project) => Promise<Homes>,
): void {
    const { plugin, daemon } = captureConfig(model);
    const roots: string[] = [];
    let host: HermeticHostStack | undefined;
    let homes: Homes | undefined;
    let run: Awaited<ReturnType<typeof live>>;

    // Fails ahead of the tests where a process did not start, a note was refused or a message was not read.
    beforeAll(async () => {
        // The harness's sweep of fixtures that an ended run left reads the roots of this prefix.
        const root = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-people-")));
        roots.push(noteFixtureRoot(root));
        const workdir = join(root, "work");
        mkdirSync(workdir);
        const { status, stderr } = spawnSync("git", ["init", "-q", workdir], { encoding: "utf8" });
        if (status !== 0) throw new Error(`git began no repository: ${stderr}`);
        host = await HermeticHostStack.start({
            dataDir: join(root, "data"),
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig: daemon,
        });
        await awaitStore(host, workdir);
        const userFile = (person: Person) => ({ ...plugin, ...PEOPLE[person] });
        const project = { host, workdir, roots, userFile };
        homes = await start(project);
        run = await live(name, project, homes);
    }, 1_500_000);

    // A process that did not stop fails the file and keeps its directories.
    afterAll(async () => {
        try {
            await homes?.close();
        } finally {
            await host?.stop();
        }
        for (const root of roots) removeFixtureRoot(root);
    });

    const { nameless, typed, noted, fact } = HELD;
    const contentsOf = (got: string): string[] => {
        const { memories } = JSON.parse(got) as { memories: { content: string }[] };
        return memories.map(({ content }) => content).sort();
    };

    // The arrival, by the readers of the next four tests.
    it("gives a later session of the first person her own words and the project's", () => {
        const { rules, hits, listed, got } = run.hers;
        for (const rule of [nameless, typed]) expect(rules.join("\n")).toContain(rule);
        expect(Object.values(hits)).toEqual([[nameless], [typed], [noted], [fact]]);
        expect(listed).toEqual([nameless, typed, noted, fact].sort());
        expect(contentsOf(got)).toEqual([typed, noted, fact].sort());
    });

    // Each test below rejects a plugin that opens its routes as nobody's. The search, the list, `get` and the capture
    // request also reject a `create` that leaves the note to the project; no block has a line for a note.
    it("puts neither preference in the second person's first request", () => {
        expect(run.his.rules).toContain(nameless);
        expect(hersIn(run.his.firstRequest)).toEqual([]);
    });

    it("finds neither preference by the second person's search", () => {
        expect(run.his.hits).toEqual({ nameless: [nameless], typed: [], noted: [], fact: [fact] });
    });

    it("lists neither preference for the second person", () => {
        expect(run.his.listed).toEqual([nameless, fact].sort());
    });

    it("gives the second person the text of neither preference by its id", () => {
        expect(contentsOf(run.his.got)).toEqual([fact]);
        expect(hersIn(run.his.got)).toEqual([]);
    });

    it("shows neither preference to the extractor beside the second person's sentence", () => {
        expect(run.offered).toContain(nameless);
        expect(hersIn(run.offered)).toEqual([]);
    });

    // Rejects a second session that names nobody: that one is given none of her words either.
    it("keeps the second person's sentence for that person", () => {
        expect(run.heldFor).toEqual({ first: false, second: true });
    });
}
