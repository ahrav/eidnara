import { afterEach, beforeEach, expect, it, setSystemTime, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import {
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { getEidnaraStorageDir } from "./data-path";
import { sessionLog } from "./logger";
import { deleteDaemonSession } from "./session-deletions";
import { dropTyped, noteTyped, typedElsewhere, UNREAD } from "./typed-roots";

let top: string;
let checkout: string;
let folder: string;
const dataHome = process.env.XDG_DATA_HOME;
const notes = () => join(getEidnaraStorageDir(), "typed-roots");
const sha256 = (words: string) => createHash("sha256").update(words).digest("hex");
const nameOf = (id: string, session = "typed") => `${sha256(session)}-${sha256(id)}`;
const elsewhere = (root: string, session = "typed") =>
    Object.fromEntries(typedElsewhere(session, root));
/** What {@link elsewhere} answers where each message of `roots` was typed under its root. */
const named = (roots: Record<string, string>, session = "typed") =>
    Object.fromEntries(Object.entries(roots).map(([id, root]) => [nameOf(id, session), root]));

beforeEach(() => {
    top = realpathSync(mkdtempSync(join(tmpdir(), "typed-roots-")));
    process.env.XDG_DATA_HOME = join(top, "data");
    checkout = join(top, "checkout");
    folder = join(checkout, "app");
    mkdirSync(join(checkout, ".git"), { recursive: true });
    mkdirSync(folder);
});

afterEach(() => {
    setSystemTime();
    if (dataHome === undefined) delete process.env.XDG_DATA_HOME;
    else process.env.XDG_DATA_HOME = dataHome;
    rmSync(top, { recursive: true, force: true });
});

it("says under which other root each message of a session was typed", () => {
    expect(elsewhere(folder)).toEqual({});
    noteTyped("typed", ["m1", "m2"], checkout);
    noteTyped("other", ["m9"], checkout);
    noteTyped("typed", ["m4"], folder);
    // Also where the folder is no repository, and the daemon has named it as one in use.
    expect(elsewhere(folder)).toEqual(named({ m1: checkout, m2: checkout }));
    expect(elsewhere(checkout)).toEqual(named({ m4: folder }));
    // A root that is gone by then keeps its name.
    rmSync(checkout, { recursive: true });
    expect(elsewhere(join(top, "third"))).toEqual(
        named({ m1: checkout, m2: checkout, m4: folder }),
    );
});

it("goes by the daemon's word on a folder, and by its checkout in any other while there is none", () => {
    noteTyped("typed", ["open", "said", "used"], checkout, folder);
    noteTyped("typed", ["said"], checkout);
    // Another process, to which no daemon has said anything yet.
    noteTyped("typed", ["said"], checkout, folder);
    expect(elsewhere(folder)).toEqual(named({ said: checkout }));
    expect(elsewhere(checkout)).toEqual({});
    const third = join(top, "third");
    expect(elsewhere(third)).toEqual(named({ open: checkout, said: checkout, used: checkout }));
    noteTyped("typed", ["used"], folder);
    expect(elsewhere(third)).toEqual(named({ open: checkout, said: checkout, used: folder }));
    // A repository that was made in the folder since is no word of the daemon's, also where a process goes by it.
    mkdirSync(join(folder, ".git"));
    noteTyped("typed", ["open"], folder);
    expect(elsewhere(folder)).toEqual(named({ open: checkout, said: checkout }));
});

it("keeps a root alone, under a name that tells neither the session nor the message, until the session is deleted", async () => {
    noteTyped("typed", ["m1"], checkout);
    noteTyped("other", ["m9"], checkout);
    const onDisk = readdirSync(notes()).map((file) => [
        file,
        readFileSync(join(notes(), file), "utf8"),
    ]);
    const holds = JSON.stringify([checkout]);
    expect(Object.fromEntries(onDisk)).toEqual({
        [nameOf("m1")]: holds,
        [nameOf("m9", "other")]: holds,
    });
    const off = { deleteSession: () => Promise.reject(new Error("off")) };
    await expect(deleteDaemonSession(off, "typed", folder)).rejects.toThrow("off");
    expect(elsewhere(folder)).toEqual(named({ m1: checkout }));
    await deleteDaemonSession({ deleteSession: async () => undefined }, "typed", folder);
    expect(elsewhere(folder)).toEqual({});
    expect(elsewhere(folder, "other")).toEqual(named({ m9: checkout }, "other"));
});

it("takes a note away behind a week, of a session that nobody deletes too", () => {
    noteTyped("typed", ["kept", "gone"], checkout);
    const now = Date.now();
    const day = 24 * 60 * 60 * 1_000;
    for (const [id, days] of Object.entries({ kept: 6, gone: 8 })) {
        const at = new Date(now - days * day);
        utimesSync(join(notes(), nameOf(id)), at, at);
    }
    // A process looks once an hour, as it notes a message.
    setSystemTime(now + 2 * 60 * 60 * 1_000);
    noteTyped("typed", ["next"], checkout);
    expect(elsewhere(folder)).toEqual(named({ kept: checkout, next: checkout }));
});

it("names a message whose note cannot be read, and says so in the log", () => {
    const warn = spyOn(sessionLog, "warn");
    try {
        dropTyped("typed");
        noteTyped("typed", ["whole"], checkout);
        expect(warn).not.toHaveBeenCalled();
        // Another process can have noted the daemon's word since, and a disk can lose what this one has read.
        writeFileSync(join(notes(), nameOf("whole")), JSON.stringify([folder]));
        expect(elsewhere(checkout)).toEqual(named({ whole: folder }));
        const damaged = {
            whole: "",
            number: "1",
            none: "null",
            words: '"/else"',
            folder: '["/else", 42]',
            part: '["else"]',
            long: `["/else"]${" ".repeat(70_000)}`,
            cut: '["/hal',
            list: "[]",
        };
        for (const [id, words] of Object.entries(damaged))
            writeFileSync(join(notes(), nameOf(id)), words);
        const unread = Object.fromEntries(Object.keys(damaged).map((id) => [id, UNREAD]));
        expect(elsewhere(folder)).toEqual(named(unread));
        expect(warn).toHaveBeenCalledTimes(9);

        // A directory that cannot be looked into is not one that stands nowhere.
        for (const directory of [notes(), getEidnaraStorageDir()]) {
            warn.mockClear();
            rmSync(directory, { recursive: true });
            writeFileSync(directory, "a file in its place");
            noteTyped("typed", ["m3"], checkout);
            dropTyped("typed");
            expect(() => typedElsewhere("typed", folder)).toThrow("ENOTDIR");
            expect(warn.mock.calls.map(([id, words]) => `${id}: ${words}`)).toEqual([
                "typed: the root of a typed message is not noted:",
                "typed: the notes of typed messages are not removed:",
            ]);
        }
    } finally {
        warn.mockRestore();
    }
});
