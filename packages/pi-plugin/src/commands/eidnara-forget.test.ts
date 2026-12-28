import { afterEach, beforeEach, describe, expect, it, mock } from "bun:test";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { createCommandLifetimes } from "@eidnara/opencode/shared/command-lifetimes";
import { getEidnaraStorageDir } from "@eidnara/opencode/shared/data-path";
import { HostCallError } from "@eidnara/opencode/shared/host-client/errors";
import { createFakePi, fakeContext } from "../__tests__/test-utils";
import { noteFile, noteOpened } from "../opened-sessions";
import { FORGET_COMMAND, registerEidnaraForgetCommand } from "./eidnara-forget";
import type { CtxStatusEntryData } from "./pi-command-utils";

const originalDataHome = process.env.XDG_DATA_HOME;
const OPEN = '\n\n"Not confirmed" means that';
const NOTHING = "\n\nNothing was deleted.";
let root = "";
let project = "";
let sessions = "";

beforeEach(() => {
    root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-forget-")));
    process.env.XDG_DATA_HOME = join(root, "data");
    project = folder("project");
    sessions = folder("sessions");
    // Another session's file, so that the folder is not empty.
    opened("stays");
});

afterEach(() => {
    if (originalDataHome === undefined) delete process.env.XDG_DATA_HOME;
    else process.env.XDG_DATA_HOME = originalDataHome;
    rmSync(root, { recursive: true, force: true });
});

function folder(name: string): string {
    const directory = join(root, name);
    mkdirSync(directory);
    return directory;
}

const fileIn = (directory: string, id: string) => join(directory, `2026-12-28_${id}.jsonl`);

/** A session that Pi has a file of, and had an answer in. */
function opened(id: string, where = project, file = fileIn(sessions, id)): string {
    writeFileSync(file, "{}\n");
    noteOpened(id, where, file);
    return file;
}

const isNoted = (id: string) => existsSync(noteFile(id));

/** What the user answers: the line of the list that has `line` in it, and then the typed word. */
interface Said {
    line?: string;
    typed?: string;
    hasUI?: boolean;
    /** What happens elsewhere while the question stands. */
    meanwhile?: () => void;
}

function forgetting(answer: (id: string, root: string) => Promise<void> = async () => undefined) {
    const deleteSession = mock(answer);
    const closeSession = mock((_id: string) => undefined);
    const fake = createFakePi();
    const entries: CtxStatusEntryData[] = [];
    const pi = {
        ...fake.pi,
        appendEntry: (_type: string, data: CtxStatusEntryData) => void entries.push(data),
    } as unknown as ExtensionAPI;
    const lifetimes = createCommandLifetimes();
    registerEidnaraForgetCommand(pi, {
        client: { deleteSession, closeSession },
        lifetimes,
        projectRoot: ({ cwd }) => (cwd === root ? undefined : cwd),
        drawsEntries: true,
    });
    const run = async (said: Said = {}, cwd = project) => {
        const { line, typed = "yes", hasUI = true, meanwhile } = said;
        const listed: string[] = [];
        const asked: string[] = [];
        const ui = {
            notify: () => undefined,
            select: async (_title: string, options: string[]) => {
                listed.push(...options);
                return options.find((option) => line !== undefined && option.includes(line));
            },
            input: async (title: string) => {
                asked.push(title);
                meanwhile?.();
                return typed;
            },
        };
        const { handler } = fake.commands.get(FORGET_COMMAND) as {
            handler: (args: string, ctx: unknown) => Promise<void>;
        };
        const before = entries.length;
        await handler("", { ...fakeContext("open-now", cwd), hasUI, ui });
        return { asked, listed, told: entries.slice(before).map(({ text }) => text) };
    };
    return { run, lifetimes, closeSession, deleted: () => deleteSession.mock.calls };
}

describe("/eidnara-forget", () => {
    it("deletes what is stored of a session whose file is gone, on a typed yes alone", async () => {
        const file = opened("one");
        const { run, deleted, closeSession } = forgetting();
        const before = await run();
        expect(before.asked).toEqual([]);
        expect(before.told[0]).toContain("no session of this project whose file is gone");

        rmSync(file);
        for (const typed of ["", "y", "no", "yes please"]) {
            const { asked, told } = await run({ typed });
            expect(asked).toHaveLength(1);
            expect(asked[0]).toStartWith(`Pi has no file any more at:\n${file}\nThe daemon that`);
            expect(asked[0]).toContain(" of this session in this project: the summaries,");
            expect(asked[0]).toEndWith("Type yes to delete:");
            expect(told[0]).toEndWith(NOTHING);
        }
        expect(deleted()).toEqual([]);

        const { told } = await run({ typed: " YES " });
        expect(deleted()).toEqual([["one", project]]);
        expect(closeSession.mock.calls).toEqual([["one"]]);
        expect(told[0]).toEndWith(`\n\n- deleted: ${file}`);
        expect([isNoted("one"), isNoted("stays")]).toEqual([false, true]);
        expect((await run()).asked).toEqual([]);
    });

    it("lists each one that is gone and no other, and names in the question each one that a yes takes", async () => {
        const ids = Array.from({ length: 25 }, (_, at) => `gone-${String(at).padStart(2, "0")}`);
        const files = ids.map((id) => opened(id));
        for (const file of files) rmSync(file);
        rmSync(opened("open-now"));
        const other = folder("other");
        rmSync(opened("elsewhere", other));

        const { run, deleted } = forgetting();
        const { listed, asked, told } = await run();
        // The newest name first, and no line for those that are not listed.
        expect(listed).toEqual([...files.toReversed(), "All 25 of them"]);
        expect([asked, told[0]?.endsWith(NOTHING)]).toEqual([[], true]);

        const one = await run({ line: "gone-07" });
        expect(deleted()).toEqual([["gone-07", project]]);
        expect(one.asked[0]).toContain(files[7] as string);
        expect(one.asked[0]).not.toContain("gone-08");
        const all = await run({ line: "All 24" });
        const named = all.asked[0]?.split("\n").filter((line) => line.endsWith(".jsonl"));
        expect(named).toEqual(files.filter((_, at) => at !== 7).toReversed());
        expect(all.told[0]?.split("\n").slice(2)).toEqual(
            named?.map((file) => `- deleted: ${file}`) as string[],
        );
        expect(new Set(deleted().map(([id]) => id))).toEqual(new Set(ids));
        expect((await run({}, other)).asked[0]).toContain("elsewhere");
    });

    it("keeps the end of a long path, which has the name of the file", async () => {
        const deep = join(root, ...Array.from({ length: 6 }, () => "d".repeat(100)));
        mkdirSync(deep, { recursive: true });
        rmSync(opened("deep", project, fileIn(deep, "deep")));
        const { asked } = await forgetting().run({ typed: "no" });
        expect(asked[0]).toContain("/2026-12-28_deep.jsonl\n");
        expect(asked[0]).not.toContain(root);
    });

    it("looks once more behind the yes, and leaves a session alone that has a file again or another place", async () => {
        const [back, moved, gone] = ["back", "moved", "gone"].map((id) => opened(id));
        for (const file of [back, moved, gone]) rmSync(file as string);
        const { run, deleted } = forgetting();
        const { told } = await run({
            line: "All 3",
            meanwhile: () => {
                writeFileSync(back as string, "{}\n");
                const now = opened("moved", project, fileIn(sessions, "moved-to"));
                // Gone as well by the time that the command looks, but nobody was asked for it.
                rmSync(now);
            },
        });
        expect(deleted()).toEqual([["gone", project]]);
        expect(told[0]).toContain(
            `\n\n- left alone: ${moved}\n- deleted: ${gone}\n- left alone: ${back}${OPEN}`,
        );
        expect([isNoted("back"), isNoted("moved"), isNoted("gone")]).toEqual([true, true, false]);
    });

    it("takes a session for gone only where each noted place of its id is, in whichever project", async () => {
        const other = folder("other");
        const copy = opened("twice", project, fileIn(sessions, "copy"));
        const own = opened("twice");
        const elsewhere = opened("twice", other, fileIn(sessions, "elsewhere"));
        const { run, deleted } = forgetting();
        for (const file of [own, copy]) {
            rmSync(file);
            expect((await run()).asked).toEqual([]);
        }
        rmSync(elsewhere);
        const { asked } = await run();
        const files = `${copy}\n${own}\n${elsewhere}, in the project ${other}`;
        expect(asked[0]).toStartWith(`Pi has no file any more at:\n${files}\nThe daemon`);
        expect(asked[0]).toContain(
            " of this session in this project and in each one that is named beside a file: ",
        );
        expect(deleted()).toEqual([
            ["twice", project],
            ["twice", other],
        ]);
        expect(isNoted("twice")).toBe(false);
    });

    it("leaves out what it cannot look at, and says of an empty folder what that can mean", async () => {
        const unmounted = folder("unmounted");
        opened("on-a-disk", project, fileIn(unmounted, "on-a-disk"));
        rmSync(unmounted, { recursive: true });
        // A part of the way that is no directory answers with another error than a file that is not there.
        const blocked = folder("blocked");
        opened("behind-a-file", project, fileIn(blocked, "behind-a-file"));
        rmSync(blocked, { recursive: true });
        writeFileSync(blocked, "");
        // A note that cannot be read, and one under the name of another session's.
        rmSync(opened("damaged"));
        writeFileSync(noteFile("damaged"), "{");
        rmSync(opened("renamed"));
        writeFileSync(noteFile("other-name"), readFileSync(noteFile("renamed")));
        rmSync(noteFile("renamed"));
        const { run, deleted } = forgetting();
        expect((await run()).asked).toEqual([]);

        const mounted = folder("mounted");
        rmSync(opened("maybe-there", project, fileIn(mounted, "maybe-there")));
        const { asked } = await run({ typed: "no" });
        expect(asked[0]).toContain(
            `\nThe folder ${mounted} is empty. If it is on a disk that is not mounted now, answer no.\n`,
        );
        expect(deleted()).toEqual([]);
    });

    it("says of what the daemon did not confirm that it is open, notes nothing of it, and shows it again", async () => {
        const [a, b, c] = ["a", "b", "c"].map((id) => opened(id));
        for (const file of [a, b, c]) rmSync(file as string);
        let failure: Error = new HostCallError("terminal", "another root", "session_unresolved");
        const { run, deleted } = forgetting(async (id) => {
            if (id !== "a") throw failure;
        });
        const refused = await run({ line: "All 3" });
        expect(deleted().map(([id]) => id)).toEqual(["c", "b", "a"]);
        expect(refused.told[0]).toContain(
            `\n\n- not confirmed: ${c}\n- not confirmed: ${b}\n- deleted: ${a}${OPEN}`,
        );
        expect(refused.told[0]).toEndWith("One that it does not show can still be stored.");

        // One that has not answered at all is not asked for the next.
        failure = new HostCallError("outcome_unknown", "the connection was lost");
        const lost = await run({ line: "All 2" });
        expect(deleted().slice(3)).toEqual([["c", project]]);
        expect(lost.told[0]).toContain(`\n\n- not confirmed: ${c}\n- left alone: ${b}${OPEN}`);
        expect((await run({ typed: "no" })).listed).toHaveLength(3);
        expect(readdirSync(getEidnaraStorageDir())).toEqual(["opened-pi"]);
    });

    it("asks for no other session once the one that asked is over, and answers it nothing", async () => {
        for (const id of ["a", "b"]) rmSync(opened(id));
        const forgets = forgetting(async () => forgets.lifetimes.end("open-now"));
        const { told } = await forgets.run({ line: "All 2" });
        expect([told, forgets.deleted()]).toEqual([[], [["b", project]]]);
    });

    it("deletes nothing without a terminal, or without a project", async () => {
        rmSync(opened("one"));
        const { run, deleted } = forgetting();
        expect((await run({ hasUI: false })).told[0]).toContain("in Pi's terminal");
        expect((await run({}, root)).told[0]).toContain("has no project for this session");
        expect(deleted()).toEqual([]);
    });
});

describe("the note of where Pi keeps a session", () => {
    const placesOf = (id: string) => JSON.parse(readFileSync(noteFile(id), "utf8")).places;

    it("begins once Pi has made the file, and has each place once", () => {
        const file = fileIn(sessions, "grows");
        noteOpened("grows", project, file);
        expect(isNoted("grows")).toBe(false);
        for (let turn = 0; turn < 2; turn += 1) opened("grows");
        expect(placesOf("grows")).toEqual([{ projectRoot: project, sessionFile: file }]);
        // Another session of Pi's with the file at a new place does not take the first one away.
        const moved = opened("grows", project, fileIn(sessions, "grown"));
        opened("grows");
        expect(placesOf("grows")).toEqual([
            { projectRoot: project, sessionFile: file },
            { projectRoot: project, sessionFile: moved },
        ]);
    });
});
