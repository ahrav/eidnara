import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import {
    cpSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    unlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { createCommandLifetimes } from "@eidnara/opencode/shared/command-lifetimes";
import { getEidnaraStorageDir } from "@eidnara/opencode/shared/data-path";
import { HostCallError } from "@eidnara/opencode/shared/host-client/errors";
import { createFakePi, fakeContext } from "../__tests__/test-utils";
import {
    markFile,
    noteFile,
    noteGoneTold,
    noteOpened,
    type Place,
    unreadSessions,
} from "../opened-sessions";
import { FORGET_COMMAND, registerEidnaraForgetCommand } from "./eidnara-forget";
import type { CtxStatusEntryData } from "./pi-command-utils";

const originalDataHome = process.env.XDG_DATA_HOME;
const HEAD = "## Eidnara: Deleted Session\n\n";
const NOTHING = `${HEAD}Nothing was deleted. Only a yes, typed at the question, deletes.`;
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
        name: undefined,
        sessionId,
        projectRoot: project,
        sessionFile: fileIn(sessions, sessionId),
        ...given,
    };
    writeFileSync(place.sessionFile, "{}\n");
    noteOpened(place);
    return { ...place, resolvedFile: realpathSync(place.sessionFile) };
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
    /** What happens while the question stands. */
    meanwhile?: () => void;
}

type DeleteSession = (id: string, root: string, mayGo?: () => boolean) => Promise<void>;

/** `answer` is the daemon's. The request goes out where the command lets it, as the transport asks it. */
function forgetting(
    answer: () => Promise<void> = async () => undefined,
    isNamedDaemon = false,
    name?: string,
    isNameUnread = false,
) {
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
        client: {
            deleteSession,
            closeSession,
            personOf: (id, where) =>
                name !== undefined && id === "open-now" && where === project
                    ? { name, file: "", readAtMs: 0 }
                    : undefined,
        },
        isNamedDaemon,
        isNameUnread,
        lifetimes,
        projectRoot: ({ cwd }) => (cwd === root ? undefined : cwd),
        drawsEntries: true,
    });
    const run = async (
        { at, typed = "yes", hasUI = true, meanwhile }: Said = {},
        cwd = project,
    ) => {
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
                meanwhile?.();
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

/** The files in the line of the question that names what a yes deletes, without the line's number. */
const named = (asked: string | undefined) => asked?.split("\n")[1]?.replace(/^\d+\. /, "");

describe("/eidnara-forget", () => {
    it("deletes what is stored of a session whose file is gone, on a typed yes alone", async () => {
        const { sessionFile } = opened("one");
        const { run, sent, closeSession } = forgetting();
        const before = await run();
        expect(before.asked).toBeUndefined();
        expect(before.told).toContain("no session of this project whose file is gone");

        rmSync(sessionFile);
        const unread = () => unreadSessions(project, undefined);
        for (const typed of ["", "y", "yes please", "no please"]) {
            const { asked, told } = await run({ typed });
            expect(named(asked)).toBe(sessionFile);
            expect(asked).toEndWith("\nType yes to delete, or no:");
            expect(told).toBe(NOTHING);
        }
        expect([sent, unread()]).toEqual([[], ["one"]]);
        expect(notes()).toHaveLength(2);
        // A no is an answer too. Rejects one that leaves the session's messages unread, or that takes it off the list.
        expect((await run({ typed: " No " })).told).toBe(
            `${HEAD}Nothing was deleted. What still waits of this session is read for memory again: 1. ${sessionFile}`,
        );
        expect([sent, unread()]).toEqual([[], []]);
        // Its file was back, so an answer of before holds no more.
        writeFileSync(sessionFile, "{}\n");
        opened("one");
        rmSync(sessionFile);
        expect(unread()).toEqual(["one"]);

        // A message behind an opening that told of the session left its mark, which goes with the notes.
        noteGoneTold(project, "open-now", undefined, ["one"]);
        expect(notes()).toHaveLength(3);

        const { told } = await run({ typed: " YES " });
        expect(sent).toEqual([["one", project]]);
        expect(closeSession.mock.calls).toEqual([["one"]]);
        expect(told).toBe(`${HEAD}Deleted: 1. ${sessionFile}`);
        expect(notes()).toHaveLength(1);
        // A message that comes behind the yes marks nothing: the session has no note any more.
        noteGoneTold(project, "open-now", undefined, ["one"]);
        expect(notes()).toHaveLength(1);
        expect((await run()).asked).toBeUndefined();
    });

    // Rejects a no that is kept for a deletion that the question did not show.
    it("keeps no answer where the session's file came back while the question stood", async () => {
        const { sessionFile } = gone("one");
        const unread = () => unreadSessions(project, undefined);
        const { told } = await forgetting().run({
            typed: "no",
            meanwhile: () => writeFileSync(sessionFile, "{}\n"),
        });
        expect(told).toStartWith(`${HEAD}Left alone: 1. ${sessionFile}`);
        rmSync(sessionFile);
        expect(unread()).toEqual(["one"]);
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
        // Each has its mark, as behind a message that followed an opening's notice. A yes takes its session's alone.
        noteGoneTold(project, "open-now", undefined, ids);
        const marked = () => ids.filter((id) => existsSync(markFile(id, undefined)));

        const { run, sent } = forgetting();
        const { listed, asked, told } = await run();
        const numbered = (all: string[]) => all.map((file, at) => `${at + 1}. ${file}`);
        expect(listed).toEqual(numbered(files));
        expect([asked, told, marked()]).toEqual([undefined, NOTHING, ids]);

        const one = await run({ at: 17 });
        expect(sent).toEqual([["gone-07", project]]);
        expect(marked()).toEqual(ids.filter((id) => id !== "gone-07"));
        expect(named(one.asked)).toBe(files[17]);
        expect((await run()).listed).toEqual(numbered(files.filter((_, at) => at !== 17)));
        expect(named((await run({}, other)).asked)).toBe(fileIn(sessions, "elsewhere"));
    });

    // Rejects a choice by the text of a line that sessions share: Pi gives a reused path a session with a new id.
    it("tells sessions of one path apart by the number of the line, and names the chosen one's id", async () => {
        const sessionFile = fileIn(sessions, "same");
        const ids = ["first", "second", "third"];
        for (const id of ids) gone(id, { sessionFile });
        const { run, sent } = forgetting();
        const { listed } = await run();
        expect(listed).toEqual([1, 2, 3].map((number) => `${number}. ${sessionFile}`));
        const idAt = async (at: number) =>
            /^The session's id is (.*)\.$/m.exec((await run({ at, typed: "no" })).asked ?? "")?.[1];
        const shown = [await idAt(0), await idAt(1), await idAt(2)];
        expect(shown.toSorted()).toEqual(ids);
        const { asked, told } = await run({ at: 1 });
        expect(sent).toEqual([[shown[1] as string, project]]);
        expect(asked?.split("\n")[1]).toBe(listed[1] as string);
        expect(told).toBe(`${HEAD}Deleted: ${listed[1]}`);
    });

    // The end of the path is what is shown, so these two clipped lines differ by their numbers alone.
    it("keeps apart two long paths with one end", async () => {
        const deep = (top: string) =>
            fileIn(folder(join(top, ...Array.from({ length: 5 }, () => "d".repeat(100)))), "same");
        for (const top of ["a", "b"]) gone(top, { sessionFile: deep(top) });
        const { listed } = await forgetting().run();
        expect(new Set(listed.map((line) => line.replace(/^\d+/, ""))).size).toBe(1);
        expect(new Set(listed).size).toBe(2);
    });

    // Rejects a look at the path alone that Pi reports: behind a link that leads elsewhere now, its folder is empty.
    it("offers no session whose file is still where a link led as it was noted", async () => {
        const link = join(root, "link");
        const point = (to: string) => {
            rmSync(link, { force: true });
            symlinkSync(folder(to), link);
        };
        const sessionFile = fileIn(link, "linked");
        point("one");
        opened("linked", { sessionFile });
        point("two");
        const { run } = forgetting();
        expect((await run()).asked).toBeUndefined();
        // The file was moved to where the link leads now.
        const first = fileIn(join(root, "one"), "linked");
        renameSync(first, sessionFile);
        expect((await run()).asked).toBeUndefined();
        renameSync(sessionFile, first);
        // The same path leads to a second file, and each of the two holds the session back.
        opened("linked", { sessionFile });
        point("three");
        rmSync(first);
        expect((await run()).asked).toBeUndefined();
        rmSync(fileIn(join(root, "two"), "linked"));
        expect(named((await run()).asked)).toBe(sessionFile);
        expect(notes()).toHaveLength(1);
    });

    // Rejects a deletion in a store that several data folders share: their notes are not here.
    it("deletes nothing where the configuration names the daemon, and says why", async () => {
        gone("one");
        const { run, sent } = forgetting(undefined, true);
        const { asked, told } = await run();
        expect([asked, sent]).toEqual([undefined, []]);
        expect(told).toStartWith(`${HEAD}Nothing was deleted: your configuration names a daemon`);
        expect(told).toContain("host.connection_file");
        expect(notes()).toHaveLength(2);
    });

    it("says that the records of failed commands stay, which can quote what a command printed", async () => {
        gone("one");
        const { asked } = await forgetting().run({ typed: "no" });
        const [, stays] = asked?.split("What stays: ") ?? [];
        expect(stays).toContain("with source capture on also the records of failed commands");
    });

    it("offers a session only where each noted place of its id is gone, and names them all", async () => {
        // The place that was noted under no name holds back a session with a name too.
        const copy = opened("twice", { sessionFile: fileIn(sessions, "copy") });
        const own = opened("twice", { name: "mira" });
        const { run, sent } = forgetting(undefined, false, "mira");
        rmSync(own.sessionFile);
        expect((await run()).asked).toBeUndefined();
        rmSync(copy.sessionFile);
        const { asked } = await run();
        const files = [copy.sessionFile, own.sessionFile];
        expect(named(asked)?.split(" and ").sort()).toEqual(files);
        expect(sent).toEqual([["twice", project]]);
        expect(notes()).toHaveLength(1);
    });

    describe("where two people of one data home each go by a name", () => {
        const as = (name?: string) => forgetting(undefined, false, name);
        /** The daemon says yes also where it took the waiting messages of the asking name and of none alone. */
        const under = (by: string) =>
            `\n\nThis was done under ${by}. A message of it that still waits to be read for memory under another name can be left.`;
        const numbered = (...places: Place[]) =>
            places.map(({ sessionFile }, at) => `${at + 1}. ${sessionFile}`);

        it("shows each what the other did not note, and a session with no name all of it", async () => {
            const hers = gone("hers", { name: "mira" });
            const his = gone("his", { name: "otto" });
            const nobodys = gone("nobodys");
            // A note under no name is, byte for byte, what the build before names wrote.
            const { sessionId, projectRoot, sessionFile, resolvedFile } = nobodys;
            expect(readFileSync(noteFile(nobodys), "utf8")).toBe(
                JSON.stringify({ sessionId, projectRoot, sessionFile, resolvedFile }),
            );
            expect((await as("mira").run()).listed).toEqual(numbered(nobodys, hers));
            expect((await as("otto").run()).listed).toEqual(numbered(nobodys, his));
            expect((await as().run()).listed).toEqual(numbered(nobodys, his, hers));

            for (const name of ["mira", "otto"])
                noteGoneTold(project, "open-now", name, ["nobodys"]);
            const { run, sent } = as("mira");
            expect((await run({ at: 0 })).told).toBe(
                `${HEAD}Deleted: 1. ${sessionFile}${under("the name mira")}`,
            );
            expect((await as().run({ at: 0 })).told).toBe(
                `${HEAD}Deleted: 1. ${his.sessionFile}${under("no name")}`,
            );
            expect(sent).toEqual([["nobodys", project]]);
            // A yes under no name takes the notes of every name, as before. Hers is there to be taken, and stays.
            const noted = [nobodys, his, hers].map((place) => existsSync(noteFile(place)));
            expect(noted).toEqual([false, false, true]);
            const marks = ["mira", "otto"].map((name) => existsSync(markFile("nobodys", name)));
            expect(marks).toEqual([false, true]);
            gone("odd", { name: "mi\nra" });
            expect((await as("mi\nra").run()).told).toEndWith(under("the name mi\\u000ara"));
        });

        // The daemon takes a name byte for byte. Rejects a comparison of names that folds the case of a letter, drops a
        // blank at an end, or reads the beginning of a name alone.
        it("shows her nothing that a name like hers noted", async () => {
            const [hers, nobodys] = [gone("hers", { name: "mira" }), gone("nobodys")];
            const like = ["Mira", "mira2", "mir", "mira "].map((name, at) =>
                gone(`like-${at}`, { name }),
            );
            expect((await as("mira").run()).listed).toEqual(numbered(nobodys, hers));
            expect((await as("mir").run()).listed).toEqual(numbered(nobodys, like[2] as Place));
            // Each of the six is there to be shown.
            expect((await as().run()).listed).toHaveLength(6);
            // Nor does the mark of such a name stand for hers.
            noteGoneTold(project, "open-now", "Mira", ["nobodys"]);
            const marks = ["Mira", "mira"].map((name) => existsSync(markFile("nobodys", name)));
            expect(marks).toEqual([true, false]);
        });

        // Pi takes any id by `--session-id`. Rejects a look at each file of the id, whoever noted it.
        it("offers her a session of hers while his file of the same id still stands", async () => {
            const [hers, his] = [folder("pi-mira"), folder("pi-otto")];
            const own = gone("standup", { name: "mira", sessionFile: fileIn(hers, "standup") });
            const other = opened("standup", {
                name: "otto",
                sessionFile: fileIn(his, "standup"),
            });
            // Whoever has no name is held back by a file of any name.
            expect((await as().run()).asked).toBeUndefined();
            const { run, sent } = as("mira");
            const { asked, told } = await run();
            expect(named(asked)).toBe(own.sessionFile);
            expect(told).toBe(`${HEAD}Deleted: 1. ${own.sessionFile}${under("the name mira")}`);
            expect(sent).toEqual([["standup", project]]);
            expect([own, other].map((place) => existsSync(noteFile(place)))).toEqual([false, true]);
        });

        // Rejects a run that goes by no name since it could not read one: it would be shown the sessions of every name.
        it("shows and deletes nothing where the run could not read whose it is", async () => {
            gone("his", { name: "otto" });
            const { run, sent } = forgetting(undefined, false, undefined, true);
            const { asked, told } = await run();
            expect([asked, sent]).toEqual([undefined, []]);
            expect(told).toStartWith(
                `${HEAD}Nothing was deleted: your user file could not be read`,
            );
            expect((await as().run({ typed: "no" })).asked).toBeDefined();
        });

        it("says ahead of the yes, to whoever has a name, that what waits under another can stay", async () => {
            gone("nobodys");
            const asked = async (name?: string) => (await as(name).run({ typed: "no" })).asked;
            const STAYS = "goes with them. One that waits under another name can stay. It does";
            expect(await asked("mira")).toContain(STAYS);
            expect(await asked()).toBe(
                (await asked("mira"))?.replace(STAYS, "goes with them. It does"),
            );
            gone("nobodys", { name: "otto", sessionFile: fileIn(sessions, "his") });
            expect(await asked()).toContain("goes with them. It does");
        });

        // Rejects a name that is none read as another person's, whose file holds nothing back from her.
        it("takes a note whose name is no name for one that it cannot read", async () => {
            const own = gone("standup", { name: "mira" });
            const other = opened("standup", { sessionFile: fileIn(sessions, "still-there") });
            for (const name of [null, 7, ""]) {
                writeFileSync(noteFile(other), JSON.stringify({ ...other, name }));
                expect((await as("mira").run()).asked).toBeUndefined();
            }
            noteOpened({ ...other, name: "otto" });
            expect(named((await as("mira").run({ typed: "no" })).asked)).toBe(own.sessionFile);
        });

        // Rejects a removal in the order of the notes' file names: one that ends between two leaves the older note alone.
        it("shows another name nothing of a session whose notes went in part", async () => {
            // Two files whose notes go by name in the other order than the removal has to.
            const places = [fileIn(sessions, "a"), fileIn(sessions, "b")].map((sessionFile) => ({
                ...{ sessionId: "half", projectRoot: project, sessionFile },
                resolvedFile: sessionFile,
            }));
            const [first, second] = places.sort((a, b) => (noteFile(a) < noteFile(b) ? -1 : 1));
            for (const by of ["mira", undefined]) {
                const own = gone("half", { name: "mira", sessionFile: first?.sessionFile });
                const older = gone("half", { sessionFile: second?.sessionFile });
                const removals = spyOn(fs, "rmSync").mockImplementation((file) => {
                    if (!existsSync(noteFile(older)) || !existsSync(noteFile(own)))
                        throw new Error("the second removal failed");
                    unlinkSync(file);
                });
                await as(by)
                    .run()
                    .finally(() => removals.mockRestore());
                const left = [older, own].map((place) => existsSync(noteFile(place)));
                expect(left).toEqual([false, true]);
                expect((await as("otto").run()).asked).toBeUndefined();
            }
            // A name on any of its notes is a name in use, and not on the first alone.
            await as("mira").run();
            gone("mixed", { sessionFile: first?.sessionFile });
            gone("mixed", { name: "otto", sessionFile: second?.sessionFile });
            expect((await as().run()).told).toEndWith(under("no name"));
        });

        // Rejects a look past his note alone, which leaves the older one of his session to be shown to her.
        it("shows her no session that he noted under his name behind a note under none", async () => {
            const before = gone("his");
            const { sessionFile } = opened("his", {
                name: "otto",
                sessionFile: fileIn(folder("pi-otto"), "his"),
            });
            const asked = async (name: string) => (await as(name).run({ typed: "no" })).asked;
            expect(await asked("mira")).toBeUndefined();
            rmSync(sessionFile);
            expect(await asked("mira")).toBeUndefined();
            const files = [before.sessionFile, sessionFile];
            const shown = [files.join(" and "), files.toReversed().join(" and ")];
            expect(shown).toContain(named(await asked("otto")) as string);
            // Nor is it counted where he used it in another project too.
            gone("his", { name: "otto", projectRoot: folder("other") });
            expect((await as("otto").run()).told).toContain("in another project too: 1.");
            expect((await as("mira").run()).told).not.toContain("Left out");
            // Nor for a note of hers that is of another project alone.
            gone("his", { name: "mira", projectRoot: folder("third") });
            expect((await as("mira").run()).told).not.toContain("Left out");
        });
    });

    // Rejects a deletion by the root of this project, or by both: the daemon deletes most rows by the id alone.
    it("leaves out what was used in another project too, and says of how many", async () => {
        const other = folder("other");
        // One that two names noted, and one that no name noted, as each note was before notes held a name.
        for (const [id, here, there] of [
            ["both", "mira", "otto"],
            ["too", undefined, undefined],
        ] as const) {
            gone(id, { name: here });
            const elsewhere = { projectRoot: other, sessionFile: fileIn(sessions, `${id}-there`) };
            gone(id, { ...elsewhere, name: there });
        }
        const { run, sent } = forgetting();
        const LEFT_OUT = "\n\nLeft out, since they were used in another project too: 2. ";
        for (const cwd of [project, other]) {
            const { asked, told } = await run({}, cwd);
            expect(asked).toBeUndefined();
            expect(told).toContain(LEFT_OUT);
        }
        // Whoever noted it there.
        const { asked, told: toMira } = await forgetting(undefined, false, "mira").run();
        expect(asked).toBeUndefined();
        expect(toMira).toContain(LEFT_OUT);
        gone("one");
        expect((await run({ typed: "no" })).told).toContain(LEFT_OUT);
        const { told } = await run();
        expect(told).toStartWith(`${HEAD}Deleted: 1. ${fileIn(sessions, "one")}${LEFT_OUT}`);
        expect(sent).toEqual([["one", project]]);
    });

    // OpenCode 1.19.6 takes `ses` with nothing behind it for its own too (`packages/schema/src/session-id.ts:5`).
    // The gateway's ids are `gw-` and a digest (`crates/portable-gateway/src/identity.rs#internal_session`).
    it("notes no id that can be OpenCode's or the gateway's, and offers none that was noted", async () => {
        const count = notes().length;
        const others = [
            "ses_0f1e2d3c4b5aAbCdEfGhIjKlMn",
            "ses",
            "session",
            `gw-${"0a".repeat(32)}`,
        ];
        for (const id of others) {
            const place = gone(id);
            expect(existsSync(noteFile(place))).toBe(false);
            writeFileSync(noteFile(place), JSON.stringify(place));
        }
        expect(notes()).toHaveLength(count + 4);
        expect((await forgetting().run()).asked).toBeUndefined();
        const place = gone("0199-ses-gw-");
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
        gone("damaged", { name: "mira" });
        const lost = opened("damaged", { sessionFile: fileIn(sessions, "still-there") });
        writeFileSync(noteFile(lost), "");
        // Rejects a read that follows a link or has no bound, which a FIFO or a large file in a note's place holds up.
        const linked = gone("linked-note");
        renameSync(noteFile(linked), join(root, "elsewhere.json"));
        symlinkSync(join(root, "elsewhere.json"), noteFile(linked));
        const large = gone("large-note");
        writeFileSync(noteFile(large), JSON.stringify(large).padEnd(64 * 1024 + 1));
        // A note under the name of another one.
        const renamed = gone("renamed");
        renameSync(noteFile(renamed), noteFile({ ...renamed, sessionId: "other-name" }));
        const { run, sent } = forgetting();
        const { asked, told } = await run();
        expect(asked).toBeUndefined();
        expect(told).not.toContain("Left out");
        expect(sent).toEqual([]);
        expect((await forgetting(undefined, false, "mira").run()).asked).toBeUndefined();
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
            expect(told).toStartWith(
                `${HEAD}Left alone: 1. ${place.sessionFile}\n\nA file of it is`,
            );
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
        noteGoneTold(project, "open-now", "mira", ["one"]);
        for (const failure of [
            new HostCallError("terminal", "another root", "session_unresolved"),
            new HostCallError("outcome_unknown", "the connection was lost"),
        ]) {
            const fails = async () => {
                throw failure;
            };
            const { run, sent, closeSession } = forgetting(fails, false, "mira");
            const { told } = await run();
            expect(told).toStartWith(`${HEAD}Not confirmed: 1. ${sessionFile}\n\n`);
            expect(told).not.toContain("This was done under");
            expect(told).toContain("Nothing is sent again by itself.");
            expect([sent, closeSession.mock.calls]).toEqual([[["one", project]], [["one"]]]);
            expect(named((await run({ typed: "no" })).asked)).toBe(sessionFile);
        }
        expect(existsSync(markFile("one", "mira"))).toBe(true);
        expect(readdirSync(getEidnaraStorageDir())).toEqual(["opened-pi"]);
    });

    // Rejects a record of the deletion kept outside the directory that a person copies: the rows would be back, and no list would show the session.
    it("shows a deleted session again once an older copy of the store is put back", async () => {
        const { sessionFile } = opened("one");
        const [store, copy] = [join(root, "data", "eidnara", "context"), join(root, "copy")];
        cpSync(store, copy, { recursive: true });
        rmSync(sessionFile);
        const { run, sent } = forgetting();
        expect((await run()).told).toContain("Deleted: ");
        expect((await run()).asked).toBeUndefined();

        rmSync(store, { recursive: true });
        cpSync(copy, store, { recursive: true });
        expect(named((await run()).asked)).toBe(sessionFile);
        expect(sent).toEqual([
            ["one", project],
            ["one", project],
        ]);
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
    // The build before names takes a note for unreadable where its file's name is any other.
    it("has the same file name with a name in it and without one", () => {
        const digest = (...parts: string[]) =>
            createHash("sha256").update(JSON.stringify(parts)).digest("hex");
        symlinkSync(sessions, join(root, "link"));
        const sessionFile = fileIn(join(root, "link"), "one");
        const file = `${digest("one")}-${digest(project, sessionFile, fileIn(sessions, "one"))}.json`;
        expect(markFile("one", undefined)).toEndWith(`/${digest("one")}.told`);
        for (const name of ["mira", undefined]) {
            const note = join(getEidnaraStorageDir(), "opened-pi", file);
            // The first name that a place was noted under stays, whatever name or none a later turn there goes by.
            for (const by of [name, "otto", undefined]) {
                opened("one", { name: by, sessionFile });
                expect(notes()).toContain(file);
                // Its members are the place and that name, and nothing else.
                expect(JSON.parse(readFileSync(note, "utf8"))).toStrictEqual({
                    ...{ sessionId: "one", projectRoot: project, sessionFile },
                    resolvedFile: fileIn(sessions, "one"),
                    ...(name === undefined ? {} : { name }),
                });
            }
            rmSync(note);
        }
    });

    // Rejects one file for each id, which the later of two writers replaces: each has read it ahead of the other's.
    it("begins once Pi has made the file, and stands beside those of other places", () => {
        const count = notes().length;
        const sessionFile = fileIn(sessions, "grows");
        noteOpened({ sessionId: "grows", projectRoot: project, sessionFile, name: undefined });
        expect(notes()).toHaveLength(count);
        for (let turn = 0; turn < 2; turn += 1) opened("grows");
        expect(notes()).toHaveLength(count + 1);
        const files = [
            opened("grows"),
            opened("grows", { sessionFile: fileIn(sessions, "grown") }),
            opened("grows", { projectRoot: folder("other") }),
            opened("other-id", { sessionFile }),
        ].map(noteFile);
        expect(new Set(files).size).toBe(4);
        for (const file of files) expect(existsSync(file)).toBe(true);
        expect(notes()).toHaveLength(count + 4);
    });

    // Rejects a mark for a session that no opening told of, one for a session whose file is back, and one that stays
    // where Pi has a file of its session again: the next deletion of that session would be read with no word.
    it("marks those alone that were told of and are still gone, until Pi has a file of one again", () => {
        const ids = ["back", "told", "untold"];
        const marked = () => ids.filter((id) => existsSync(markFile(id, undefined)));
        for (const id of ids) gone(id);
        writeFileSync(fileIn(sessions, "back"), "{}\n");
        noteGoneTold(project, "open-now", undefined, ["back", "told"]);
        expect(marked()).toEqual(["told"]);
        // Another name has a queue and a mark of its own, which a turn's end under that name takes.
        noteGoneTold(project, "open-now", "mira", ["told"]);
        expect(existsSync(markFile("told", "mira"))).toBe(true);
        opened("told", { name: "mira" });
        expect(existsSync(markFile("told", "mira"))).toBe(false);
        expect(marked()).toEqual(["told"]);
        // Pi has the file of the marked one again and ends a turn in it.
        opened("told");
        expect(marked()).toEqual([]);
    });
});
