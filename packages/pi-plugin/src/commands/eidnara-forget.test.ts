import { afterEach, beforeEach, describe, expect, it, mock } from "bun:test";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    realpathSync,
    renameSync,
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
import { noteFile, noteOpened, type Place } from "../opened-sessions";
import { FORGET_COMMAND, registerEidnaraForgetCommand } from "./eidnara-forget";
import type { CtxStatusEntryData } from "./pi-command-utils";

const originalDataHome = process.env.XDG_DATA_HOME;
const HEAD = "## Eidnara: Deleted Session\n\n";
const NOTHING = `${HEAD}Nothing was deleted. Only a yes, typed at the question in Pi's terminal, deletes.`;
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
    mkdirSync(directory, { recursive: true });
    return directory;
}

const fileIn = (directory: string, id: string) => join(directory, `2026-12-28_${id}.jsonl`);

/** A session that Pi has a file of, and ended a turn in. */
function opened(sessionId: string, given: Partial<Place> = {}): Place {
    const place = {
        sessionId,
        projectRoot: project,
        sessionFile: fileIn(sessions, sessionId),
        ...given,
    };
    writeFileSync(place.sessionFile, "{}\n");
    noteOpened(place);
    return place;
}

/** The same, and Pi has removed the file since. */
function gone(sessionId: string, given: Partial<Place> = {}): Place {
    const place = opened(sessionId, given);
    rmSync(place.sessionFile);
    return place;
}

const notes = () => readdirSync(join(getEidnaraStorageDir(), "opened-pi"));

/** What the user answers: the place of a line in the list, and then the typed word. */
interface Said {
    at?: number;
    typed?: string;
    /** Where Pi has no terminal, as in print mode, each of its questions answers nothing. */
    hasUI?: boolean;
}

type DeleteSession = (id: string, root: string, mayGo?: () => boolean) => Promise<void>;

/** `answer` is the daemon's. The request goes out where the command lets it, as the transport asks it. */
function forgetting(answer: () => Promise<void> = async () => undefined) {
    const sent: [string, string][] = [];
    /** What happens elsewhere behind the yes, while the call waits for its lane and its route. */
    const wait = mock(() => undefined as unknown);
    const deleteSession: DeleteSession = async (id, where, mayGo) => {
        wait();
        if (mayGo?.() !== true) throw new Error("withdrawn unsent");
        sent.push([id, where]);
        await answer();
    };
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
    const run = async ({ at, typed = "yes", hasUI = true }: Said = {}, cwd = project) => {
        let listed: string[] = [];
        let asked: string | undefined;
        const ui = {
            notify: () => undefined,
            select: async (_title: string, options: string[]) => {
                listed = options;
                return at === undefined ? undefined : options[at];
            },
            input: async (title: string) => {
                asked = title;
                return hasUI ? typed : undefined;
            },
        };
        const { handler } = fake.commands.get(FORGET_COMMAND) as {
            handler: (args: string, ctx: unknown) => Promise<void>;
        };
        const before = entries.length;
        await handler("", { ...fakeContext("open-now", cwd), hasUI, ui });
        return { asked, listed, told: entries.at(before)?.text };
    };
    return { run, lifetimes, closeSession, sent, wait };
}

/** The line of the question that names what a yes deletes. */
const named = (asked: string | undefined) => asked?.split("\n")[1];

describe("/eidnara-forget", () => {
    it("deletes what is stored of a session whose file is gone, on a typed yes alone", async () => {
        const { sessionFile } = opened("one");
        const { run, sent, closeSession } = forgetting();
        const before = await run();
        expect(before.asked).toBeUndefined();
        expect(before.told).toContain("no session of this project whose file is gone");

        rmSync(sessionFile);
        for (const typed of ["", "y", "no", "yes please"]) {
            const { asked, told } = await run({ typed });
            expect(named(asked)).toBe(sessionFile);
            expect(asked).toEndWith("\nType yes to delete:");
            expect(told).toBe(NOTHING);
        }
        expect(sent).toEqual([]);
        expect(notes()).toHaveLength(2);

        const { told } = await run({ typed: " YES " });
        expect(sent).toEqual([["one", project]]);
        expect(closeSession.mock.calls).toEqual([["one"]]);
        expect(told).toBe(`${HEAD}Deleted: ${sessionFile}`);
        expect(notes()).toHaveLength(1);
        expect((await run()).asked).toBeUndefined();
    });

    // Rejects a question that names the disk for an empty folder alone. This one holds another session's file.
    it("says in each question that a disk which is not mounted looks the same", async () => {
        gone("one");
        expect((await forgetting().run({ typed: "no" })).asked).toContain(
            "so does one on a disk that is not mounted now. If it can be either, answer no.",
        );
    });

    it("lists each one that is gone and no other, the newest name first, and deletes the chosen one alone", async () => {
        const ids = Array.from({ length: 25 }, (_, at) => `gone-${String(at).padStart(2, "0")}`);
        const files = ids.map((id) => gone(id).sessionFile).toReversed();
        gone("open-now");
        const other = folder("other");
        gone("elsewhere", { projectRoot: other });

        const { run, sent } = forgetting();
        const { listed, asked, told } = await run();
        expect(listed).toEqual(files);
        expect([asked, told]).toEqual([undefined, NOTHING]);

        const one = await run({ at: 17 });
        expect(sent).toEqual([["gone-07", project]]);
        expect(named(one.asked)).toBe(files[17]);
        expect((await run()).listed).toEqual(files.filter((_, at) => at !== 17));
        expect(named((await run({}, other)).asked)).toBe(fileIn(sessions, "elsewhere"));
    });

    // Rejects a choice by the text of a line that two sessions share: Pi gives a reused path a session with a new id.
    it("tells sessions apart whose paths read alike, and asks and answers by the line that was chosen", async () => {
        const deep = (top: string) =>
            fileIn(folder(join(top, ...Array.from({ length: 5 }, () => "d".repeat(100)))), "same");
        const sessionFile = deep("a");
        for (const id of ["first", "second"]) gone(id, { sessionFile });
        // The shown end of this longer path is the same as that of the others.
        gone("third", { sessionFile: deep("b") });
        const { run, sent } = forgetting();
        const { listed } = await run();
        expect(new Set(listed).size).toBe(3);
        const at = listed.findIndex((line) => line.endsWith("(session second)"));
        const { asked, told } = await run({ at });
        expect(sent).toEqual([["second", project]]);
        expect(named(asked)).toBe(listed[at]);
        expect(told).toBe(`${HEAD}Deleted: ${listed[at]}`);
    });

    it("offers a session only where each noted place of its id is gone, and names them all", async () => {
        const copy = opened("twice", { sessionFile: fileIn(sessions, "copy") });
        const own = opened("twice");
        const { run, sent } = forgetting();
        rmSync(own.sessionFile);
        expect((await run()).asked).toBeUndefined();
        rmSync(copy.sessionFile);
        const { asked } = await run();
        const files = [copy.sessionFile, own.sessionFile];
        expect(named(asked)?.split(" and ").sort()).toEqual(files);
        expect(sent).toEqual([["twice", project]]);
        expect(notes()).toHaveLength(1);
    });

    // Rejects a deletion by the root of this project, or by both: the daemon deletes most rows by the id alone.
    it("leaves out what was used in another project too, and says of how many", async () => {
        const other = folder("other");
        for (const id of ["both", "too"]) {
            gone(id);
            gone(id, { projectRoot: other, sessionFile: fileIn(sessions, `${id}-there`) });
        }
        const { run, sent } = forgetting();
        const LEFT_OUT = "\n\nLeft out, since they were used in another project too: 2. ";
        for (const cwd of [project, other]) {
            const { asked, told } = await run({}, cwd);
            expect(asked).toBeUndefined();
            expect(told).toContain(LEFT_OUT);
        }
        gone("one");
        expect((await run({ typed: "no" })).told).toContain(LEFT_OUT);
        const { told } = await run();
        expect(told).toStartWith(`${HEAD}Deleted: ${fileIn(sessions, "one")}${LEFT_OUT}`);
        expect(sent).toEqual([["one", project]]);
    });

    // OpenCode 1.19.6 takes `ses` with nothing behind it for its own too (`packages/schema/src/session-id.ts:5`).
    it("notes no id that can be OpenCode's, and offers none that was noted", async () => {
        const count = notes().length;
        for (const id of ["ses_0f1e2d3c4b5aAbCdEfGhIjKlMn", "ses", "session"]) {
            const place = gone(id);
            expect(existsSync(noteFile(place))).toBe(false);
            writeFileSync(noteFile(place), JSON.stringify(place));
        }
        expect(notes()).toHaveLength(count + 3);
        expect((await forgetting().run()).asked).toBeUndefined();
        const place = gone("0199-ses");
        expect(named((await forgetting().run()).asked)).toBe(place.sessionFile);
    });

    it("leaves out a session with a place or a note that it cannot look at", async () => {
        const unmounted = folder("unmounted");
        opened("on-a-disk", { sessionFile: fileIn(unmounted, "on-a-disk") });
        rmSync(unmounted, { recursive: true });
        // A part of the way that is no directory answers with another error than a file that is not there.
        const blocked = folder("blocked");
        opened("behind-a-file", { sessionFile: fileIn(blocked, "behind-a-file") });
        rmSync(blocked, { recursive: true });
        writeFileSync(blocked, "");
        // One of its two notes says nothing, so the file of that place can still be there.
        gone("damaged");
        const lost = opened("damaged", { sessionFile: fileIn(sessions, "still-there") });
        writeFileSync(noteFile(lost), "");
        // A note under the name of another one.
        const renamed = gone("renamed");
        renameSync(noteFile(renamed), noteFile({ ...renamed, sessionId: "other-name" }));
        const { run, sent } = forgetting();
        const { asked, told } = await run();
        expect(asked).toBeUndefined();
        expect(told).not.toContain("Left out");
        expect(sent).toEqual([]);
        // The next turn there writes the damaged note anew.
        noteOpened(lost);
        rmSync(lost.sessionFile);
        expect(named((await run({ typed: "no" })).asked)).toContain("still-there");
    });

    // Rejects a look at the yes alone: the request goes out behind a wait for its lane and its route.
    it("asks once more as the request goes out, and leaves a session alone that has changed by then", async () => {
        const changes: [string, (place: Place) => void][] = [
            ["its file is back", ({ sessionFile }) => writeFileSync(sessionFile, "{}\n")],
            // Gone as well by then, but nobody was asked for that place.
            ["another place", () => void gone("one", { sessionFile: fileIn(sessions, "moved") })],
            ["another project", () => void gone("one", { projectRoot: folder("other") })],
        ];
        for (const [what, change] of changes) {
            const place = gone("one");
            const { run, sent, wait } = forgetting();
            wait.mockImplementation(() => change(place));
            const count = notes().length;
            const { told } = await run();
            expect([what, sent]).toEqual([what, []]);
            expect(told).toStartWith(`${HEAD}Left alone: ${place.sessionFile}\n\nA file of it is`);
            expect(notes().length).toBeGreaterThanOrEqual(count);
            for (const name of notes())
                rmSync(join(getEidnaraStorageDir(), "opened-pi", name), { force: true });
        }
    });

    // Rejects a clean-up of all that is noted for the id: the session has been opened anew behind the deletion.
    it("keeps the notes of a session that was noted anew while its deletion ran", async () => {
        gone("one");
        const later = { sessionFile: fileIn(sessions, "later") };
        const { run, sent } = forgetting(async () => void opened("one", later));
        expect((await run()).told).toContain("Deleted: ");
        expect(sent).toHaveLength(1);
        expect(notes()).toHaveLength(3);
        rmSync(later.sessionFile);
        expect(named((await run({ typed: "no" })).asked)).toContain("later");
    });

    it("says of what the daemon did not confirm that it is open, sends it no more, and shows it again", async () => {
        const { sessionFile } = gone("one");
        for (const failure of [
            new HostCallError("terminal", "another root", "session_unresolved"),
            new HostCallError("outcome_unknown", "the connection was lost"),
        ]) {
            const { run, sent, closeSession } = forgetting(async () => {
                throw failure;
            });
            const { told } = await run();
            expect(told).toStartWith(`${HEAD}Not confirmed: ${sessionFile}\n\n`);
            expect(told).toContain("Nothing is sent again by itself.");
            expect([sent, closeSession.mock.calls]).toEqual([[["one", project]], [["one"]]]);
            expect(named((await run({ typed: "no" })).asked)).toBe(sessionFile);
        }
        expect(readdirSync(getEidnaraStorageDir())).toEqual(["opened-pi"]);
    });

    it("sends nothing once the session that asked is over, and answers it nothing", async () => {
        gone("one");
        const { run, sent, wait, lifetimes } = forgetting();
        wait.mockImplementation(() => lifetimes.end("open-now"));
        expect((await run()).told).toBeUndefined();
        expect(sent).toEqual([]);
        expect(notes()).toHaveLength(2);
    });

    it("deletes nothing without a terminal, or without a project", async () => {
        gone("one");
        const { run, sent } = forgetting();
        expect((await run({ hasUI: false })).told).toBe(NOTHING);
        expect((await run({}, root)).told).toContain("has no project for this session");
        expect(sent).toEqual([]);
    });
});

describe("the note of where Pi keeps a session", () => {
    // Rejects one file for each id, which the later of two writers replaces: each has read it ahead of the other's.
    it("begins once Pi has made the file, and stands beside those of other places", () => {
        const count = notes().length;
        const place = {
            sessionId: "grows",
            projectRoot: project,
            sessionFile: fileIn(sessions, "grows"),
        };
        noteOpened(place);
        expect(notes()).toHaveLength(count);
        for (let turn = 0; turn < 2; turn += 1) opened("grows");
        expect(notes()).toHaveLength(count + 1);
        const files = [
            place,
            opened("grows", { sessionFile: fileIn(sessions, "grown") }),
            opened("grows", { projectRoot: folder("other") }),
            opened("other-id", { sessionFile: place.sessionFile }),
        ].map(noteFile);
        expect(new Set(files).size).toBe(4);
        for (const file of files) expect(existsSync(file)).toBe(true);
        expect(notes()).toHaveLength(count + 4);
    });
});
