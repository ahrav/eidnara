import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { getEidnaraStorageDir } from "./data-path";
import { dropUnconfirmed, noteUnconfirmed, unconfirmedSessions } from "./unconfirmed-sessions";

const HERE = { projectRoot: "/project", store: "managed-default", person: undefined };

describe("the notes of sessions that the daemon has not confirmed", () => {
    const before = process.env.XDG_DATA_HOME;
    let home: string;
    const notes = () => join(getEidnaraStorageDir(), "unconfirmed");
    const files = () => readdirSync(notes());

    beforeEach(() => {
        home = mkdtempSync(join(tmpdir(), "unconfirmed-"));
        process.env.XDG_DATA_HOME = home;
    });

    afterEach(() => {
        if (before === undefined) delete process.env.XDG_DATA_HOME;
        else process.env.XDG_DATA_HOME = before;
        rmSync(home, { recursive: true, force: true });
    });

    it("gives a session to its own project, store and person alone, until it is dropped", () => {
        expect(unconfirmedSessions(HERE)).toEqual([]);
        expect(noteUnconfirmed("ses_a", HERE)).toBe(true);
        expect(noteUnconfirmed("ses_a", HERE)).toBe(true);
        expect(unconfirmedSessions(HERE)).toEqual(["ses_a"]);
        for (const other of [
            { ...HERE, projectRoot: "/other" },
            { ...HERE, store: "/run/other.json" },
            { ...HERE, person: "robin" },
        ])
            expect(unconfirmedSessions(other)).toEqual([]);
        expect(unconfirmedSessions(HERE)).toEqual(["ses_a"]);
        dropUnconfirmed("ses_a");
        expect(unconfirmedSessions(HERE)).toEqual([]);
        expect(files()).toEqual([]);
    });

    it("removes a note behind 48 hours and a damaged one, and leaves one that is being written", () => {
        for (const id of ["ses_old", "ses_young", "ses_bad"]) noteUnconfirmed(id, HERE);
        const hours = 60 * 60 * 1_000;
        for (const name of files()) {
            const file = join(notes(), name);
            const note = JSON.parse(readFileSync(file, "utf8")) as { sessionId: string };
            const age = note.sessionId === "ses_old" ? 48 * hours + 1_000 : 47 * hours;
            const aged = JSON.stringify({ ...note, notedAt: Date.now() - age });
            writeFileSync(file, note.sessionId === "ses_bad" ? "{" : aged);
        }
        writeFileSync(join(notes(), "being-written.json.1.tmp"), "{");
        expect(unconfirmedSessions(HERE)).toEqual(["ses_young"]);
        expect(files()).toHaveLength(2);
    });
});
