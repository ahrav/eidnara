import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { getEidnaraStorageDir } from "./data-path";
import { dropUnconfirmed, noteUnconfirmed, unconfirmedSessions } from "./unconfirmed-sessions";

const HERE = { folder: "/project", store: "managed-default", person: undefined };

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

    it("gives a session to its own folder, store and person alone, until it is dropped", () => {
        expect(unconfirmedSessions(HERE)).toEqual([]);
        expect(noteUnconfirmed("ses_a", HERE)).toBe(true);
        expect(noteUnconfirmed("ses_a", HERE)).toBe(true);
        expect(unconfirmedSessions(HERE)).toEqual(["ses_a"]);
        for (const other of [
            { ...HERE, folder: "/other" },
            { ...HERE, store: "/run/other.json" },
            { ...HERE, person: "robin" },
        ])
            expect(unconfirmedSessions(other)).toEqual([]);
        expect(unconfirmedSessions(HERE)).toEqual(["ses_a"]);
        dropUnconfirmed("ses_a");
        expect(unconfirmedSessions(HERE)).toEqual([]);
        expect(files()).toEqual([]);
    });

    it("keeps a session's notes of two places apart, and the one that was written behind the read of it", async () => {
        const there = { ...HERE, store: "/run/other.json" };
        noteUnconfirmed("ses_a", HERE);
        noteUnconfirmed("ses_a", there);
        noteUnconfirmed("ses_b", HERE);
        dropUnconfirmed("ses_a", { from: HERE, readAt: Date.now() });
        expect(unconfirmedSessions(HERE)).toEqual(["ses_b"]);
        expect(unconfirmedSessions(there)).toEqual(["ses_a"]);
        const readAt = Date.now() - 1;
        noteUnconfirmed("ses_b", HERE);
        dropUnconfirmed("ses_b", { from: HERE, readAt });
        expect(unconfirmedSessions(HERE)).toEqual(["ses_b"]);
        noteUnconfirmed("ses_a", HERE);
        dropUnconfirmed("ses_a");
        expect([unconfirmedSessions(HERE), unconfirmedSessions(there)]).toEqual([["ses_b"], []]);
    });

    it("removes a note behind 48 hours, one of no time and a damaged one, and leaves what is none of its own", () => {
        const aged = (ms: number) => (note: object) =>
            JSON.stringify({ ...note, notedAt: Date.now() + ms });
        const hours = 60 * 60 * 1_000;
        const cases: Record<string, (note: object) => string> = {
            ses_young: aged(-47 * hours),
            // The clock was set back since.
            ses_ahead: aged(5_000),
            ses_old: aged(-48 * hours - 1_000),
            ses_far_ahead: aged(49 * hours),
            ses_no_time: (note) => JSON.stringify({ ...note, notedAt: "soon" }),
            ses_damaged: () => "{",
            ses_altered: (note) =>
                JSON.stringify({
                    ...note,
                    place: JSON.stringify(["/project", "managed-default", "sasha"]),
                }),
        };
        for (const [id, written] of Object.entries(cases)) {
            const before = new Set(existsSync(notes()) ? files() : []);
            noteUnconfirmed(id, HERE);
            const name = files().find((one) => !before.has(one)) as string;
            const note = JSON.parse(readFileSync(join(notes(), name), "utf8"));
            writeFileSync(join(notes(), name), written(note));
        }
        const others = ["being-written.json.1.tmp", "settings.json"];
        for (const name of others) writeFileSync(join(notes(), name), "{");
        // A link of a note's name is none.
        const outside = join(home, "outside.json");
        writeFileSync(outside, "{}");
        const link = `${"a".repeat(64)}.json`;
        symlinkSync(outside, join(notes(), link));
        expect(unconfirmedSessions(HERE).sort()).toEqual(["ses_ahead", "ses_young"]);
        expect(files()).toHaveLength(2 + others.length + 1);
        expect(files()).toEqual(expect.arrayContaining([...others, link]));
        expect(readFileSync(outside, "utf8")).toBe("{}");
    });

    it("says that a session could not be noted", () => {
        mkdirSync(getEidnaraStorageDir(), { recursive: true });
        writeFileSync(notes(), "");
        expect(noteUnconfirmed("ses_a", HERE)).toBe(false);
        expect(unconfirmedSessions(HERE)).toEqual([]);
    });
});
