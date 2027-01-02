/**
 * Whose words a session is given, where the user files of two people of one project name them: see the README. The same
 * readers ask a later session of each. The model and the extractor are scripted (`src/statement-roads.ts`), so what a
 * real model would note is not judged. The fixture ranks no search, so a search here reads the stored rows. A ranked one
 * finds nothing that is kept for one person, typed or noted.
 */

import { afterAll, beforeAll, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { CapturedBedrockRequest } from "./bedrock-peer/server";
import { createdId } from "./memory-tool-results";
import { awaitStore, untagged } from "./pi-runner/rust-fixture";
import { noteFixtureRoot, removeFixtureRoot } from "./rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "./rust-runner/hermetic-host";
import { git } from "./source-corpus/materialize";
import { memoryBlock, standingRules, storedRows } from "./standing-rules";
import {
    awaitCapture,
    captureConfig,
    conversation,
    hitTexts,
    type RoadSession,
    ScriptedModel,
} from "./statement-roads";

/** What memory holds: capture says who typed a sentence, and a note of the memory tool is stored as it was written. */
const HELD = {
    nameless: "User stated: Cut every release from the branch qn01.",
    typed: "User stated: Show me every diff in the pager qn02.",
    noted: "Open every report for me in the viewer qn03.",
    fact: "The nightly build writes every log below the directory qn04.",
    second: "User stated: Start every branch name with the prefix qn05.",
};
const TEXTS = Object.values(HELD);
const said = (text: string): string => text.replace("User stated: ", "");
/** Typed by the first person behind the reads of her later session. */
const LAST = "Write every commit title in the present tense qn06.";
/** The file that a message of the first person's first session names and Pi then reads. Pi's sessions alone note one. */
const FILE = "release-steps.txt";
/**
 * The rule that each reader typed for itself, and what is kept for another alone. The new person is the second one in
 * the first session of that name, ahead of its own rule; the unnamed one is a later session of the home that names nobody.
 */
const READERS = {
    first: { own: [HELD.typed], others: [HELD.second] },
    second: { own: [HELD.second], others: [HELD.typed, HELD.noted] },
    new: { own: [], others: [HELD.typed, HELD.noted, HELD.second] },
    unnamed: { own: [], others: [HELD.typed, HELD.noted, HELD.second] },
};
const tokenOf = (text: string): string => /qn\d\d/.exec(text)?.[0] ?? "";
/** Each reader's first message. The new person's is read first, so what the extractor was shown beside it is hers. */
const ASKED = "What is left to do here?";

const PEOPLE = { nobody: {}, first: { principal: "mirel" }, second: { principal: "tovik" } };
export type Person = keyof typeof PEOPLE;

export interface PersonSession extends RoadSession {
    /** What `/eidnara-memory-mark list <page>` shows in the session. */
    list(page: number): Promise<string>;
    /** Goes on with the session behind a new start of the harness, whose user file names nobody by then. */
    goOnWithoutName(): Promise<PersonSession>;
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

/** Brings the sentences in, each once, and returns what the session of each reader is given. */
async function live(name: "pi" | "opencode", { host, workdir }: Project, homes: Homes) {
    const model = new ScriptedModel([...TEXTS.map(said), LAST]);
    const begin = async (person: Person) => {
        const session = await homes.open(person);
        model.install(session.mock);
        const claimed = { project_root: workdir, harness: name, session: session.id };
        const identity = { ...claimed, ...PEOPLE[person] };
        /** Waits until capture offered the extractor `text`, where one is given, and has nothing more in its queue. */
        const read = (text?: string) => awaitCapture(model, host, identity, session, text);
        const type = async (text: string) => {
            await session.prompt(text);
            await read(text);
        };
        return { session, before: session.mock.requests().length, identity, read, type };
    };

    await (await begin("nobody")).type(said(HELD.nameless));
    const first = await begin("first");
    await first.type(said(HELD.typed));
    const note = async (content: string, more: { forProject?: true } = {}) => {
        const input = { action: "create", category: "PROJECT_RULES", content, ...more };
        // Throws with the answer where nothing was written.
        createdId(await model.call(first.session, "eidnara_memory", input));
    };
    await note(HELD.noted);
    await note(HELD.fact, { forProject: true });
    if (name === "pi")
        await model.call(first.session, "read", { path: FILE }, `Read ${FILE} first.`);
    await first.read();
    const second = await begin("second");

    const givenTo = async ({ session, before, read }: typeof first) => {
        // Ahead of the session's first message: until capture has read one, nothing is written for a new person.
        const listed = await listedTexts(session);
        await session.prompt(ASKED);
        const request = conversation(session.mock, before);
        // `standingRules` reads `request` alone.
        const rules = standingRules({ request } as CapturedBedrockRequest).sort();
        const isFileListed = memoryBlock({ request }).includes(FILE);
        // A route of each person is bound for the ids and closed. Behind them the route that the daemon bound last was
        // the first person's, whoever reads.
        const rows = await storedRows(host, second.identity);
        rows.push(...(await storedRows(host, first.identity)));
        // What memory does not hold is asked for under an id that no row has.
        const ids = TEXTS.map((text) => rows.find((row) => row.summary === text)?.id ?? "none");
        const hits: string[][] = [];
        for (const query of TEXTS.map(tokenOf))
            hits.push(hitTexts(await model.call(session, "eidnara_search", { query }), query));
        const get = { action: "get", objectIds: ids };
        const answer = untagged(await model.call(session, "eidnara_memory", get));
        const { memories, missingObjectIds } = JSON.parse(answer) as {
            memories: { objectId: string; content: string }[];
            missingObjectIds: string[];
        };
        const textOf = (id: string) => memories.find(({ objectId }) => objectId === id)?.content;
        const got = ids.map((id) => (missingObjectIds.includes(id) ? [] : [textOf(id)]));
        await read();
        return { rules, isFileListed, hits, listed, got };
    };
    const fresh = await givenTo(second);
    await second.type(said(HELD.second));
    // Ahead of the first person's later session: in Pi all sessions share a mock, and `sent` runs to its end.
    const his = await givenTo(await begin("second"));
    const sent = second.session.mock.requests().slice(second.before);
    const later = await begin("first");
    const hers = await givenTo(later);
    await later.type(LAST);
    const nobody = await begin("nobody");
    const unnamed = await givenTo(nobody);
    const toldNobody = JSON.stringify(nobody.session.mock.requests().slice(nobody.before));
    // Her name leaves her file, her session goes on, and the agent asks for her note again, without and with the word.
    const without = await later.session.goOnWithoutName();
    const askedAgain: { answer: string; isEverybodys: boolean }[] = [];
    for (const more of [{}, { forProject: true }]) {
        const input = { action: "create", category: "PROJECT_RULES", content: HELD.noted, ...more };
        const answer = await model.call(without, "eidnara_memory", input);
        const rows = await storedRows(host, nobody.identity);
        const isEverybodys = rows.some(({ summary }) => summary === HELD.noted);
        askedAgain.push({ answer, isEverybodys });
    }
    return {
        first: { ...hers, offered: model.offered.get(LAST) },
        second: { ...his, offered: model.offered.get(said(HELD.second)) },
        new: { ...fresh, offered: model.offered.get(ASKED) },
        unnamed,
        told: JSON.stringify(sent.map(({ body }) => body)),
        toldNobody,
        askedAgain,
    };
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
        writeFileSync(join(workdir, FILE), "Tag the release first.\n");
        git(workdir, ["init", "-q"]);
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

    // The first person's tests are the arrival, by the same readers. Each of the others rejects a plugin that knows no
    // name, and all but the two of the block, which has no line for a note, a `create` that leaves the note to the
    // project. The one of the file rejects a daemon that keeps its record for the project.
    for (const person of ["first", "second", "new", "unnamed"] as const) {
        const { own, others } = READERS[person];
        const given = TEXTS.map((text) => (others.includes(text) ? [] : [text]));

        it(`gives the ${person} person's block the rule that person typed and the project's`, () => {
            const kept = own.map((rule) => `(for this user alone) ${rule}`);
            expect(run[person].rules).toEqual([...kept, HELD.nameless]);
        });

        if (name === "pi")
            it(`${person === "first" ? "lists" : "does not list"} the first person's file for the ${person} person`, () => {
                expect(run[person].isFileListed).toBe(person === "first");
            });

        it(`finds nothing of the other's by the ${person} person's search`, () => {
            expect(run[person].hits).toEqual(given);
        });

        it(`lists nothing of the other's for the ${person} person`, () => {
            expect(run[person].listed).toEqual(given.flat().sort());
        });

        it(`gives the ${person} person nothing of the other's by its id`, () => {
            expect(run[person].got).toEqual(given);
        });
    }

    it("shows the extractor her preferences beside the first person's sentence, and not beside the second's", () => {
        const { others } = READERS.second;
        expect(run.first.offered).toEqual(expect.arrayContaining(others));
        expect(run.second.offered).toEqual(expect.arrayContaining([HELD.nameless, HELD.fact]));
        expect(run.second.offered?.filter((text) => others.includes(text))).toEqual([]);
        // Ahead of the new person's first message nothing is written for her.
        expect(run.new.offered).toEqual(expect.arrayContaining([HELD.nameless, HELD.fact]));
        expect(run.new.offered?.filter((text) => others.includes(text))).toEqual([]);
    });

    // Rejects a daemon that takes the note in her session as the project's once her name is gone, and a harness that drops the word.
    it("keeps the first person's note hers where her name leaves her file and her session asks for it again", () => {
        const [asked, withWord] = run.askedAgain;
        expect(asked?.answer).toContain("This session went by another name than it goes by now");
        expect(asked?.isEverybodys).toBe(false);
        expect(withWord?.answer).toContain('"outcome":"applied"');
        expect(withWord?.isEverybodys).toBe(true);
    });

    // Every request whole. A search repeats the token that it is asked for, so the sentences are looked for.
    it("sends the second person's model neither preference", () => {
        expect(run.told.includes(said(HELD.second))).toBe(true);
        const { others } = READERS.second;
        expect(others.filter((text) => run.told.includes(said(text)))).toEqual([]);
    });

    if (name === "pi")
        it("sends the first person's file to neither the second person's model nor the one with no name", () => {
            expect(run.told.includes(FILE)).toBe(false);
            expect(run.toldNobody.includes(ASKED)).toBe(true);
            expect(run.toldNobody.includes(FILE)).toBe(false);
        });
}
