/**
 * Whose words a session is given, where the user files of two people of one project name them: see the README. The same
 * readers ask a later session of each. The model and the extractor are scripted (`src/statement-roads.ts`), so what a
 * real model would note is not judged. The fixture ranks no search, so a search here reads the stored rows. A ranked one
 * finds nothing that is kept for one person, typed or noted.
 */

import { afterAll, beforeAll, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { CapturedBedrockRequest } from "./bedrock-peer/server";
import { createdId } from "./memory-tool-results";
import { awaitStore, untagged } from "./pi-runner/rust-fixture";
import { noteFixtureRoot, removeFixtureRoot } from "./rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "./rust-runner/hermetic-host";
import { git } from "./source-corpus/materialize";
import { standingRules, storedRows } from "./standing-rules";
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
/** Typed by the first person when all else is read. */
const LAST = "Write every commit title in the present tense qn06.";
/** The rule that each of the two typed, and what is kept for the other one alone. */
const READERS = {
    first: { own: HELD.typed, others: [HELD.second] },
    second: { own: HELD.second, others: [HELD.typed, HELD.noted] },
};
const tokenOf = (text: string): string => /qn\d\d/.exec(text)?.[0] ?? "";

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

/** Brings the sentences in, each once, and returns what a later session of each person is given. */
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
    await first.read();
    const second = await begin("second");
    await second.type(said(HELD.second));
    const rows = await storedRows(host, first.identity);
    rows.push(...(await storedRows(host, second.identity)));
    // What memory does not hold is asked for under an id that no row has.
    const ids = TEXTS.map((text) => rows.find((row) => row.summary === text)?.id ?? "none");

    const givenTo = async ({ session, before, read }: typeof first) => {
        await session.prompt("What is left to do here?");
        const request = conversation(session.mock, before);
        // `standingRules` reads `request` alone.
        const rules = standingRules({ request } as CapturedBedrockRequest).sort();
        const hits: string[][] = [];
        for (const query of TEXTS.map(tokenOf))
            hits.push(hitTexts(await model.call(session, "eidnara_search", { query }), query));
        const listed = await listedTexts(session);
        const get = { action: "get", objectIds: ids };
        const answer = untagged(await model.call(session, "eidnara_memory", get));
        const { memories, missingObjectIds } = JSON.parse(answer) as {
            memories: { objectId: string; content: string }[];
            missingObjectIds: string[];
        };
        const textOf = (id: string) => memories.find(({ objectId }) => objectId === id)?.content;
        const got = ids.map((id) => (missingObjectIds.includes(id) ? [] : [textOf(id)]));
        await read();
        return { rules, hits, listed, got };
    };
    // Ahead of the first person's later session: in Pi all sessions share a mock, and `sent` runs to its end.
    const his = await givenTo(await begin("second"));
    const sent = second.session.mock.requests().slice(second.before);
    const later = await begin("first");
    const hers = await givenTo(later);
    await later.type(LAST);
    return {
        first: { ...hers, offered: model.offered.get(LAST) },
        second: { ...his, offered: model.offered.get(said(HELD.second)) },
        told: JSON.stringify(sent.map(({ body }) => body)),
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

    // The first person's tests are the arrival, by the same readers. Each of the second person's rejects a plugin that
    // knows no name, and all but the block's, which has no line for a note, a `create` that leaves the note to the project.
    for (const person of ["first", "second"] as const) {
        const { own, others } = READERS[person];
        const given = TEXTS.map((text) => (others.includes(text) ? [] : [text]));

        it(`gives the ${person} person's block the rule that person typed and the project's`, () => {
            expect(run[person].rules).toEqual([`(for this user alone) ${own}`, HELD.nameless]);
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
    });

    // Every request whole. A search repeats the token that it is asked for, so the sentences are looked for.
    it("sends the second person's model neither preference", () => {
        expect(run.told.includes(said(HELD.second))).toBe(true);
        const { others } = READERS.second;
        expect(others.filter((text) => run.told.includes(said(text)))).toEqual([]);
    });
}
