import { afterEach, beforeEach, expect, it, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import {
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
import { getEidnaraStorageDir } from "./data-path";
import { sessionLog } from "./logger";
import { deleteDaemonSession } from "./session-deletions";
import { dropTyped, noteTyped, typedElsewhere } from "./typed-roots";

let top: string;
let checkout: string;
let folder: string;
const dataHome = process.env.XDG_DATA_HOME;
const notes = () => join(getEidnaraStorageDir(), "typed-roots");
const elsewhere = (root: string, id = "typed") => Object.fromEntries(typedElsewhere(id, root));
const warned = () => spyOn(sessionLog, "warn");

beforeEach(() => {
    top = realpathSync(mkdtempSync(join(tmpdir(), "typed-roots-")));
    process.env.XDG_DATA_HOME = join(top, "data");
    checkout = join(top, "checkout");
    folder = join(checkout, "app");
    mkdirSync(join(checkout, ".git"), { recursive: true });
    mkdirSync(join(folder, ".git"), { recursive: true });
});

afterEach(() => {
    if (dataHome === undefined) delete process.env.XDG_DATA_HOME;
    else process.env.XDG_DATA_HOME = dataHome;
    rmSync(top, { recursive: true, force: true });
});

it("says under which other root each message of a session was typed", () => {
    expect(elsewhere(folder)).toEqual({});
    noteTyped("typed", checkout, ["m1", "m2"]);
    noteTyped("typed", checkout, ["m3"]);
    noteTyped("other", checkout, ["m9"]);
    noteTyped("typed", folder, ["m4"]);
    expect(elsewhere(folder)).toEqual({ m1: checkout, m2: checkout, m3: checkout });
    expect(elsewhere(checkout)).toEqual({ m4: folder });
    // A root that is gone by then keeps its name.
    rmSync(checkout, { recursive: true });
    mkdirSync(join(top, "third", ".git"), { recursive: true });
    const both = { m1: checkout, m2: checkout, m3: checkout, m4: folder };
    expect(elsewhere(join(top, "third"))).toEqual(both);
});

it("goes by the daemon's word on a folder, and not by the checkout that stood for it while there was none", () => {
    noteTyped("typed", checkout, ["m1", "m2"]);
    noteTyped("typed", folder, ["m2"]);
    expect(elsewhere(folder)).toEqual({ m1: checkout });
    // With no repository in it the daemon alone can have named the folder, as one in use since before.
    rmSync(join(folder, ".git"), { recursive: true });
    expect(elsewhere(folder)).toEqual({});
});

it("keeps a note of ids alone, under a name that tells neither the session nor the root, until the session is deleted", async () => {
    noteTyped("typed", checkout, ["m1"]);
    noteTyped("other", checkout, ["m9"]);
    noteTyped("typed", folder, []);
    const sha256 = (words: string) => createHash("sha256").update(words).digest("hex");
    const name = (id: string) => `${sha256(id)}-${sha256(checkout)}`;
    const line = JSON.stringify(checkout);
    const onDisk = () =>
        readdirSync(notes()).map((file) => [file, readFileSync(join(notes(), file), "utf8")]);
    expect(Object.fromEntries(onDisk())).toEqual({
        [name("typed")]: `${line}\nm1\n`,
        [name("other")]: `${line}\nm9\n`,
    });
    const off = { deleteSession: () => Promise.reject(new Error("off")) };
    await expect(deleteDaemonSession(off, "typed", folder)).rejects.toThrow("off");
    expect(elsewhere(folder)).toEqual({ m1: checkout });
    await deleteDaemonSession({ deleteSession: async () => undefined }, "typed", folder);
    expect(elsewhere(folder)).toEqual({});
    expect(elsewhere(folder, "other")).toEqual({ m9: checkout });
});

it("says in the log what is not noted or not read, and takes nothing from a damaged note", () => {
    const warn = warned();
    try {
        dropTyped("typed");
        noteTyped("typed", checkout, ["m1"]);
        expect(warn).not.toHaveBeenCalled();
        const [name = ""] = readdirSync(notes());
        for (const damaged of ['"/else"\nm1\n', "1\nm1\n", '"/hal', ""]) {
            writeFileSync(join(notes(), name), damaged);
            expect(elsewhere(folder)).toEqual({});
        }
        expect(warn).toHaveBeenCalledTimes(4);
        // A disk that was full as a note was begun left the empty file of the last one, and it is begun again.
        noteTyped("typed", checkout, ["m2"]);
        expect(elsewhere(folder)).toEqual({ m2: checkout });

        rmSync(notes(), { recursive: true });
        writeFileSync(notes(), "a file in its place");
        noteTyped("typed", checkout, ["m3"]);
        expect(elsewhere(folder)).toEqual({});
        expect(warn.mock.calls.slice(4).map(([id, words]) => `${id}: ${words}`)).toEqual([
            "typed: the root of a typed message is not noted:",
            "typed: a note of typed messages is not read:",
        ]);
    } finally {
        warn.mockRestore();
    }
});
