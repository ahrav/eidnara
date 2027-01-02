/**
 * A session that is deleted in OpenCode while nobody hears of it (#1324): its entry is out of the settings, or the volume of
 * the store is away. Each test lays OpenCode's database as a file, lets one process of the plugin keep its sessions, and
 * asks in a later one what the daemon is told to delete.
 */
import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import {
    chmodSync,
    copyFileSync,
    cpSync,
    existsSync,
    linkSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as sessionDb from "../hooks/context/read-session-db";
import {
    addsSession,
    BORN,
    changesSession,
    deletesSession,
    inOpenCode,
    makesDatabase,
} from "../testing/opencode-database";
import { isolateEnv } from "../testing/plugin-server";
import { getEidnaraStorageDir } from "./data-path";
import { HostCallError } from "./host-client/errors";
import { log } from "./logger";
import * as regularFile from "./regular-file";
import { deleteDaemonSession, isDeletionOpen, resendDeletions } from "./session-deletions";
import { __sessionNotesTest, noteSession } from "./session-notes";
import { Database } from "./sqlite";

const isRoot = process.getuid?.() === 0;
let home = "";
let restoreEnv: () => void;
const at = (...path: string[]) => join(home, ...path);
const database = () => at("data", "opencode", "opencode.db");

/** Runs `sql` on OpenCode's database, or on another file. */
const openCode = (sql: string, file = database()) => inOpenCode(new Database(file), sql);
const adds = (id: string, directory = at("code")) => addsSession(id, directory);

/** The client of one process of the plugin, and the deletions that its daemon was asked for. */
function aProcess(its: { store?: string; person?: string; isOff?: boolean } = {}) {
    const asked: string[][] = [];
    const { person } = its;
    return {
        store: its.store ?? "managed-default",
        personOf: () => (person === undefined ? undefined : { name: person }),
        deleteSession: async (sessionId: string, projectRoot: string, mayGo?: () => boolean) => {
            if (its.isOff) throw new HostCallError("not_sent", "the daemon is off", "connect");
            if (mayGo?.() === false) throw new HostCallError("not_sent", "withdrawn", "aborted");
            asked.push([sessionId, projectRoot]);
        },
        closeSession: () => undefined,
        asked,
    };
}
/** Notes a session as ahead of a call that names it. */
const note = (client: ReturnType<typeof aProcess>, id: string) =>
    noteSession(client, id, at("code"));
const filesIn = (name: string) => {
    const directory = join(getEidnaraStorageDir(), name);
    if (!existsSync(directory)) return [];
    return readdirSync(directory).sort();
};
/** The sessions that are noted, one for each note. */
const noted = () =>
    filesIn("sessions")
        .map((name) => join(getEidnaraStorageDir(), "sessions", name))
        .map((file) => JSON.parse(readFileSync(file, "utf8")).id)
        .sort();

/** Each note whole, by the name of its file. */
const notes = () =>
    Object.fromEntries(
        filesIn("sessions").map((name) => [
            name,
            readFileSync(join(getEidnaraStorageDir(), "sessions", name), "utf8"),
        ]),
    );

/** Ends the process, with its hold of OpenCode's database, what it knows to have noted and what it told the log. */
function endProcess(): void {
    sessionDb.closeReadOnlySessionDb();
    __sessionNotesTest.endProcess();
}
/** What a later process of the plugin has the daemon delete. */
async function atTheReturn(its?: Parameters<typeof aProcess>[0]): Promise<string[][]> {
    endProcess();
    const later = aProcess(its);
    await resendDeletions(later);
    endProcess();
    return later.asked.sort();
}

beforeEach(() => {
    home = realpathSync(mkdtempSync(join(tmpdir(), "session-notes-")));
    restoreEnv = isolateEnv(["XDG_DATA_HOME", "OPENCODE_DB"]);
    process.env.XDG_DATA_HOME = at("data");
    mkdirSync(at("data", "opencode"), { recursive: true });
    // A checkout of its own, whatever lies above the temporary directory.
    mkdirSync(at("code", ".git"), { recursive: true });
    openCode(makesDatabase());
});

afterEach(() => {
    mock.restore();
    endProcess();
    restoreEnv();
    rmSync(home, { recursive: true, force: true });
});

describe("a session that OpenCode deleted while nobody heard of it", () => {
    // Rejects the build of today, which goes by what it heard, one that deletes every noted session, one that asks at the
    // session's folder or at its checkout's root alone, and one that asks for a deletion again at each start.
    test("is deleted at the return, at its folder and its checkout's root, once, and no other session is", async () => {
        mkdirSync(at("code", "sub"));
        openCode(adds("ses_gone", at("code", "sub")) + adds("ses_kept"));
        for (const id of ["ses_gone", "ses_kept"]) note(aProcess(), id);
        expect(await atTheReturn()).toEqual([]);

        openCode(deletesSession("ses_gone"));
        expect(await atTheReturn()).toEqual([
            ["ses_gone", at("code")],
            ["ses_gone", at("code", "sub")],
        ]);
        expect(await atTheReturn()).toEqual([]);
        expect(filesIn("deletions")).toEqual([]);
        expect(noted()).toEqual(["ses_kept"]);
    });

    // Rejects one that is given up where the daemon kept the session under the root of a worktree that is gone by now, and
    // one that is asked for there without the look of its own.
    test("is deleted at the root of a worktree that went with it, and not once it is back", async () => {
        openCode(adds("ses_gone", at("tree", "api")));
        note(aProcess(), "ses_gone");
        openCode(deletesSession("ses_gone"));
        endProcess();
        const later = aProcess();
        const { deleteSession } = later;
        const refused: string[] = [];
        let isBack = true;
        later.deleteSession = async (id, root, mayGo) => {
            if (root === at("tree")) return deleteSession(id, root, mayGo);
            refused.push(root);
            if (isBack) openCode(adds("ses_gone", at("tree", "api")));
            throw new HostCallError("terminal", "another root", "session_unresolved");
        };
        await resendDeletions(later);
        expect([refused, later.asked]).toEqual([[at("tree", "api")], []]);
        expect(filesIn("deletions")).toEqual([]);

        note(later, "ses_gone");
        openCode(deletesSession("ses_gone"));
        isBack = false;
        await resendDeletions(later);
        expect(later.asked).toEqual([["ses_gone", at("tree")]]);
        expect(filesIn("deletions")).toEqual([]);
    });

    // Rejects a note that holds more of a session than its deletion needs.
    test("leaves no word of it in its note", () => {
        openCode(adds("ses_kept") + changesSession("ses_kept", 7));
        note(aProcess({ person: "ana" }), "ses_kept");
        const [name = ""] = filesIn("sessions");
        const text = readFileSync(join(getEidnaraStorageDir(), "sessions", name), "utf8");
        expect(JSON.parse(text)).toEqual({
            id: "ses_kept",
            directory: at("code"),
            changedAt: BORN + 7,
            path: database(),
        });
        expect(name).toMatch(/^[0-9a-f]{64}-[0-9a-f]{64}$/);
    });

    // Rejects a build that knows the sessions of its own processes alone: an earlier release noted none.
    test("is deleted where an earlier release alone had served it", async () => {
        openCode(adds("ses_gone") + adds("ses_kept"));
        expect(await atTheReturn()).toEqual([]);
        expect(noted()).toEqual(["ses_gone", "ses_kept"]);
        openCode(deletesSession("ses_gone"));
        expect(await atTheReturn()).toEqual([["ses_gone", at("code")]]);
        expect(noted()).toEqual(["ses_kept"]);
    });

    // Rejects a look that stands beside the plugin's start alone, and one behind the round that sends.
    test("is found by a process that runs on, in the next round", async () => {
        openCode(adds("ses_gone"));
        const running = aProcess();
        note(running, "ses_gone");
        await resendDeletions(running);
        expect(running.asked).toEqual([]);
        openCode(deletesSession("ses_gone"));
        await resendDeletions(running);
        expect(running.asked).toEqual([["ses_gone", at("code")]]);
    });

    // Rejects a look that compares a note with the row as it stood ahead of it, and so takes the database for an older copy.
    test("is found while another process goes on with a session and notes that", async () => {
        openCode(adds("ses_gone") + adds("ses_kept"));
        for (const id of ["ses_gone", "ses_kept"]) note(aProcess(), id);
        openCode(deletesSession("ses_gone"));
        const { readRegularFileSync } = regularFile;
        const reads = spyOn(regularFile, "readRegularFileSync").mockImplementationOnce(
            (...args) => {
                openCode(changesSession("ses_kept", 60_000));
                note(aProcess(), "ses_kept");
                return readRegularFileSync(...args);
            },
        );
        expect(await atTheReturn()).toEqual([["ses_gone", at("code")]]);
        expect(reads).toHaveBeenCalled();
    });

    // Rejects a deletion that is sent to the store of the client that finds it: that daemon says yes to a session which it
    // never held, and the other store keeps it.
    test("waits for the store that it was noted for", async () => {
        openCode(adds("ses_gone"));
        const named = at("other", "connection.json");
        mkdirSync(at("other"));
        writeFileSync(named, "");
        note(aProcess({ store: named }), "ses_gone");
        openCode(deletesSession("ses_gone"));
        expect([await atTheReturn(), filesIn("deletions")]).toEqual([[], []]);
        expect(await atTheReturn({ store: named })).toEqual([["ses_gone", at("code")]]);
    });

    // Rejects one that lets go of a session ahead of its note, and one that takes the failure of the daemon for an answer.
    test.skipIf(isRoot)("is found again where its note could not be written", async () => {
        openCode(adds("ses_gone"));
        note(aProcess(), "ses_gone");
        openCode(deletesSession("ses_gone"));
        const notes = join(getEidnaraStorageDir(), "deletions");
        mkdirSync(notes);
        chmodSync(notes, 0o500);
        const running = aProcess();
        await resendDeletions(running);
        // Its words still wait, so nothing of the project is read for memory until then.
        expect(isDeletionOpen(running, at("code"))).toBe(true);
        expect([running.asked, noted().length]).toEqual([[], 1]);
        chmodSync(notes, 0o700);
        expect(await atTheReturn({ isOff: true })).toEqual([]);
        expect([noted(), filesIn("deletions").length]).toEqual([[], 1]);
        expect(await atTheReturn()).toEqual([["ses_gone", at("code")]]);
    });

    // Rejects one that deletes a session again at the next round which it has just deleted, and one that lets go of a
    // session whose deletion it heard of and could not note.
    test.skipIf(isRoot).each([
        ["is not asked for again behind a deletion that was heard", true],
        ["is found where the deletion that was heard could not be noted", false],
    ])("%s", async (_, isNoted) => {
        openCode(adds("ses_gone"));
        const running = aProcess({ isOff: !isNoted });
        note(running, "ses_gone");
        openCode(deletesSession("ses_gone"));
        const notes = join(getEidnaraStorageDir(), "deletions");
        mkdirSync(notes);
        if (!isNoted) chmodSync(notes, 0o500);
        await deleteDaemonSession(running, "ses_gone", at("code")).catch(() => {});
        chmodSync(notes, 0o700);
        expect(running.asked).toEqual(isNoted ? [["ses_gone", at("code")]] : []);
        expect(await atTheReturn()).toEqual(isNoted ? [] : [["ses_gone", at("code")]]);
    });

    // Rejects a look for the caller that begins a round alone: the drain of one that joins it comes next.
    test("is found for a caller that joins a round which still waits for the daemon", async () => {
        mkdirSync(at("other", ".git"), { recursive: true });
        openCode(adds("ses_slow") + adds("ses_gone", at("other")));
        for (const id of ["ses_slow", "ses_gone"]) note(aProcess(), id);
        openCode(deletesSession("ses_slow"));
        const { promise, resolve } = Promise.withResolvers<void>();
        const first = { ...aProcess(), deleteSession: () => promise };
        await resendDeletions(first, 1);
        openCode(deletesSession("ses_gone"));
        const second = aProcess();
        await resendDeletions(second, 1);
        expect(isDeletionOpen(second, at("other"))).toBe(true);
        const isOver = resendDeletions(first);
        resolve();
        await isOver;
        expect(await atTheReturn()).toEqual([["ses_gone", at("other")]]);
    });

    // Rejects a note under the name that the next route gets: a file with another name can have been read since.
    test("is noted for the person whom its route names", async () => {
        openCode(adds("ses_gone"));
        const personOf = (id: string) => ({ name: id === "" ? "ben" : "ana" });
        note({ ...aProcess(), personOf } as ReturnType<typeof aProcess>, "ses_gone");
        openCode(deletesSession("ses_gone"));
        expect(await atTheReturn({ person: "ben" })).toEqual([]);
        expect(await atTheReturn({ person: "ana" })).toEqual([["ses_gone", at("code")]]);
    });

    // Rejects a pending deletion that another person's process sends: the daemon refuses it there, and it is given up. And
    // one that holds back what that person's messages wait for.
    test("waits for the person for whom it was found, and holds up nobody else", async () => {
        openCode(adds("ses_gone"));
        note(aProcess({ person: "ana" }), "ses_gone");
        openCode(deletesSession("ses_gone"));
        expect(await atTheReturn({ person: "ana", isOff: true })).toEqual([]);
        expect(await atTheReturn({ person: "ben" })).toEqual([]);
        expect(isDeletionOpen(aProcess({ person: "ben" }), at("code"))).toBe(false);
        expect(isDeletionOpen(aProcess({ person: "ana" }), at("code"))).toBe(true);
        expect(await atTheReturn({ person: "ana" })).toEqual([["ses_gone", at("code")]]);
    });

    // Rejects a look that goes by the notes of Eidnara's own past alone: with a copy of its directory that is put back, what
    // was stored of the session is back as well.
    test("is deleted again behind a copy of Eidnara's directory from before its deletion", async () => {
        openCode(adds("ses_gone"));
        note(aProcess(), "ses_gone");
        cpSync(getEidnaraStorageDir(), at("backup"), { recursive: true });
        openCode(deletesSession("ses_gone"));
        expect(await atTheReturn()).toEqual([["ses_gone", at("code")]]);
        expect(await atTheReturn()).toEqual([]);
        rmSync(getEidnaraStorageDir(), { recursive: true });
        cpSync(at("backup"), getEidnaraStorageDir(), { recursive: true });
        expect(await atTheReturn()).toEqual([["ses_gone", at("code")]]);
    });
});

describe("a session that was not deleted", () => {
    const aside = () => at("aside.db");
    /** Has OpenCode's database stand elsewhere, as on a volume that is away, with what `lay` lays at its path. */
    const away = (lay: () => void = () => {}) => {
        renameSync(database(), aside());
        lay();
        return () => renameSync(aside(), database());
    };
    /** Changes the file of OpenCode's database, which stays the same file on the disk. */
    const changed = (sql: string) => {
        copyFileSync(database(), aside());
        openCode(sql);
        return () => copyFileSync(aside(), database());
    };
    /** A copy of the database in which the session is deleted. */
    const copy = () => {
        copyFileSync(database(), at("copy.db"));
        openCode(deletesSession("ses_gone"), at("copy.db"));
        return at("copy.db");
    };
    const empties = "DELETE FROM session; DELETE FROM migration;";

    /** Each way lays a state in which OpenCode's database does not say that it deleted the session, and answers with what
     * brings the former one back. */
    const WAYS: [string, () => () => void, string?][] = [
        ["whose database is away", () => away()],
        [
            "whose database is damaged",
            () => away(() => writeFileSync(database(), "no database".repeat(1_000))),
        ],
        [
            "whose database has another form",
            () => changed("ALTER TABLE session RENAME TO sessions; DELETE FROM sessions;"),
        ],
        [
            "in a new database at the old path, as where the volume of OpenCode's own data is away",
            () => away(() => openCode(makesDatabase(BORN + 1))),
        ],
        [
            "in a new database that has the old one's place on the disk",
            () => changed(`${empties} INSERT INTO migration VALUES ('1', ${BORN + 1});`),
        ],
        [
            "in the database that OPENCODE_DB names",
            () => {
                process.env.OPENCODE_DB = copy();
                return () => delete process.env.OPENCODE_DB;
            },
        ],
        [
            "in the same file and directory at another path, as in a snapshot of the disk",
            () => {
                copyFileSync(database(), aside());
                renameSync(at("data", "opencode"), at("moved"));
                process.env.OPENCODE_DB = at("moved", "opencode.db");
                openCode(deletesSession("ses_gone"), process.env.OPENCODE_DB);
                return () => {
                    delete process.env.OPENCODE_DB;
                    renameSync(at("moved"), at("data", "opencode"));
                    copyFileSync(aside(), database());
                };
            },
        ],
        [
            "in a copy that was moved to the old path",
            () => {
                const made = copy();
                return away(() => renameSync(made, database()));
            },
        ],
        [
            "in the same file alone, without the log that holds the latest sessions",
            () => {
                const [folder, whole] = [at("data", "opencode"), at("whole")];
                copyFileSync(database(), aside());
                renameSync(folder, whole);
                mkdirSync(folder);
                linkSync(join(whole, "opencode.db"), database());
                openCode(deletesSession("ses_gone"));
                return () => {
                    rmSync(folder, { recursive: true });
                    renameSync(whole, folder);
                    copyFileSync(aside(), database());
                };
            },
        ],
        [
            "whose messages are still there",
            () => changed(`PRAGMA foreign_keys = OFF; ${deletesSession("ses_gone")}`),
        ],
        ["for a person of another name", () => changed(deletesSession("ses_gone")), "ben"],
    ];

    // Each rejects a look without the one check that holds its case. Behind it the former database stands again and the
    // session is deleted there, and the same look finds it: nothing but the case had held the deletion back.
    test.each(WAYS)("is left alone %s", async (_, lay, person = "ana") => {
        openCode(adds("ses_gone") + adds("ses_kept"));
        for (const id of ["ses_gone", "ses_kept"]) note(aProcess({ person: "ana" }), id);
        endProcess();
        const before = notes();
        expect(Object.keys(before)).toHaveLength(2);
        spyOn(log, "warn").mockImplementation(() => {});
        const restore = lay();
        const asked = await atTheReturn({ person });
        expect([asked, filesIn("deletions")]).toEqual([[], []]);
        // A later process can note what another database holds beside them.
        expect(notes()).toMatchObject(before);

        restore();
        openCode(deletesSession("ses_gone"));
        expect(await atTheReturn({ person: "ana" })).toEqual([["ses_gone", at("code")]]);
    });

    // Rejects one that goes by whatever a call names: a daemon that two machines share is asked for the other one's too.
    test("is left alone where OpenCode's database never held it, as one of another machine", async () => {
        openCode(adds("ses_here"));
        for (const id of ["ses_far", "ses_here"]) note(aProcess(), id);
        expect(await atTheReturn()).toEqual([]);
        openCode(deletesSession("ses_here"));
        expect(await atTheReturn()).toEqual([["ses_here", at("code")]]);
    });

    /** Two sessions of an earlier day, of which one `goesOn` today, and one that begins today. Each is noted ahead of its
     * calls. Then a copy of the earlier day is written over the database. */
    async function anOlderCopy(goesOn: boolean, callsFirst = false): Promise<string[][]> {
        openCode(adds("ses_old") + adds("ses_still"));
        for (const id of ["ses_old", "ses_still"]) note(aProcess(), id);
        endProcess();
        copyFileSync(database(), aside());
        openCode(adds("ses_new") + (goesOn ? changesSession("ses_old", 60_000) : ""));
        for (const id of ["ses_old", "ses_new"]) note(aProcess(), id);
        endProcess();
        copyFileSync(aside(), database());
        if (callsFirst) note(aProcess(), "ses_old");
        return atTheReturn();
    }

    // Rejects a look that takes the sessions which the copy lacks for deleted, notes that keep the time of their first
    // writing, a look that says nothing of the copy or says it again in each round, and one that takes those sessions for
    // deleted later, once the session that told of the copy has gone on.
    test.each([
        ["", false],
        [", also behind a call of that session", true],
    ])("is left alone where an older copy was written over the database, which a session tells that had gone on%s", async (_, callsFirst) => {
        const warned = spyOn(log, "warn").mockImplementation(() => {});
        expect(await anOlderCopy(true, callsFirst)).toEqual([]);
        expect(await atTheReturn()).toEqual([]);
        const lines = warned.mock.calls.map(([words]) => String(words));
        expect(lines.filter((line) => line.includes("an older copy"))).toHaveLength(1);
        expect(noted()).toEqual(["ses_old", "ses_still"]);

        // The notes were laid anew from what stands, so a deletion behind it is found again.
        openCode(deletesSession("ses_still"));
        expect(await atTheReturn()).toEqual([["ses_still", at("code")]]);
    });

    // The one case that nothing tells from a deletion, as the README says.
    test("counts as deleted where an older copy lacks it and each session in the copy is unchanged", async () => {
        expect(await anOlderCopy(false)).toEqual([["ses_new", at("code")]]);
    });

    // Rejects a line for each call to the daemon while OpenCode's database has a form that the look does not know.
    test("is told of once in the log where the database cannot say it", () => {
        openCode("ALTER TABLE message RENAME TO messages; DROP TABLE migration;");
        const warned = spyOn(log, "warn").mockImplementation(() => {});
        for (const id of ["ses_gone", "ses_kept"]) note(aProcess(), id);
        expect(warned).toHaveBeenCalledTimes(1);
    });

    // Rejects a deletion that is sent by what the look had found, however long ago: the daemon can be off for days.
    test("is left alone where it is back by the time that the daemon answers", async () => {
        openCode(adds("ses_back"));
        note(aProcess(), "ses_back");
        openCode(deletesSession("ses_back"));
        expect(await atTheReturn({ isOff: true })).toEqual([]);
        expect(filesIn("deletions")).toHaveLength(1);
        openCode(adds("ses_back"));
        expect(await atTheReturn()).toEqual([]);
        expect(filesIn("deletions")).toEqual([]);
        openCode(deletesSession("ses_back"));
        expect(await atTheReturn()).toEqual([["ses_back", at("code")]]);
    });

    // Rejects a look that goes by its own database alone: the daemon holds one session of the id for both.
    test("is left alone where a copy of the database lacks it, while the other one stands", async () => {
        openCode(adds("ses_both"));
        expect(await atTheReturn()).toEqual([]);
        copyFileSync(database(), at("copy.db"));
        process.env.OPENCODE_DB = at("copy.db");
        expect(await atTheReturn()).toEqual([]);
        expect(noted()).toEqual(["ses_both", "ses_both"]);
        openCode(deletesSession("ses_both"), at("copy.db"));
        expect([await atTheReturn(), filesIn("deletions")]).toEqual([[], []]);
        rmSync(database());
        expect(await atTheReturn()).toEqual([["ses_both", at("code")]]);
    });

    const closes = (path: string) => {
        chmodSync(path, 0o000);
        return () => chmodSync(path, 0o700);
    };

    // Rejects a look that takes the other database for gone where it may not look for it.
    test.skipIf(isRoot)(
        "is left alone where the other database stands in a folder that is closed to it",
        async () => {
            mkdirSync(at("other"));
            openCode(adds("ses_both"));
            copyFileSync(database(), at("other", "copy.db"));
            note(aProcess(), "ses_both");
            sessionDb.closeReadOnlySessionDb();
            process.env.OPENCODE_DB = at("other", "copy.db");
            note(aProcess(), "ses_both");
            delete process.env.OPENCODE_DB;
            endProcess();
            openCode(deletesSession("ses_both"));
            const opens = closes(at("other"));
            expect([await atTheReturn({ isOff: true }), filesIn("deletions")]).toEqual([[], []]);
            opens();
            rmSync(at("other"), { recursive: true });
            expect(await atTheReturn()).toEqual([["ses_both", at("code")]]);
        },
    );

    /** Finds a deletion while the daemon is off. */
    async function found(): Promise<ReturnType<typeof aProcess>> {
        openCode(adds("ses_gone"));
        note(aProcess(), "ses_gone");
        openCode(deletesSession("ses_gone"));
        await atTheReturn({ isOff: true });
        expect(filesIn("deletions")).toHaveLength(1);
        return aProcess();
    }

    /** Behind a deletion that was found, each lays a state in which it is not to be sent, and answers with what ends that. */
    const SPARED: [string, () => () => void][] = [
        [
            "a message of it turns up",
            () => {
                openCode(
                    "PRAGMA foreign_keys = OFF; INSERT INTO message VALUES ('left', 'ses_gone');",
                );
                return () => openCode("DELETE FROM message;");
            },
        ],
        [
            "Eidnara notes it in another database",
            () => {
                openCode(makesDatabase() + adds("ses_gone"), at("copy.db"));
                sessionDb.closeReadOnlySessionDb();
                process.env.OPENCODE_DB = at("copy.db");
                note(aProcess(), "ses_gone");
                delete process.env.OPENCODE_DB;
                sessionDb.closeReadOnlySessionDb();
                return () => rmSync(at("copy.db"));
            },
        ],
    ];

    // Each rejects a send that goes by the finding alone, one that drops the deletion for good, and a hold of the project's
    // messages for as long as the state lasts.
    test.each(
        SPARED,
    )("is left alone where %s behind the finding, and is deleted once that is over", async (_, lay) => {
        const later = await found();
        const ends = lay();
        await resendDeletions(later);
        expect(later.asked).toEqual([]);
        expect(filesIn("deletions")).toHaveLength(1);
        expect(isDeletionOpen(later, at("code"))).toBe(false);
        ends();
        await resendDeletions(later);
        expect(later.asked).toEqual([["ses_gone", at("code")]]);
        expect(filesIn("deletions")).toEqual([]);
    });

    // Rejects a withdrawal that leaves the session with no note: a second deletion would be missed until the next start.
    test("is deleted at its next deletion behind a withdrawn one, in the same process", async () => {
        const its = { isOff: true };
        const running = aProcess(its);
        openCode(adds("ses_gone"));
        await resendDeletions(running);
        openCode(deletesSession("ses_gone"));
        await resendDeletions(running);
        expect(filesIn("deletions")).toHaveLength(1);
        its.isOff = false;
        openCode(adds("ses_gone"));
        await resendDeletions(running);
        expect([running.asked, filesIn("deletions"), noted()]).toEqual([[], [], ["ses_gone"]]);
        openCode(deletesSession("ses_gone"));
        await resendDeletions(running);
        expect(running.asked).toEqual([["ses_gone", at("code")]]);
    });

    // Rejects a further root that is asked with the note of whatever database stands at the path by then.
    test("keeps its note of another database that OpenCode uses by the time of the next root", async () => {
        openCode(adds("ses_gone", at("tree", "api")));
        copyFileSync(database(), at("copy.db"));
        note(aProcess(), "ses_gone");
        openCode(deletesSession("ses_gone"));
        const later = aProcess();
        const roots: string[] = [];
        later.deleteSession = async (_, root) => {
            if (roots.push(root) === 1) {
                process.env.OPENCODE_DB = at("copy.db");
                note(aProcess(), "ses_gone");
            }
            throw new HostCallError("terminal", "another root", "session_unresolved");
        };
        await resendDeletions(later);
        expect(roots).toEqual([at("tree", "api"), at("tree")]);
        expect(noted()).toEqual(["ses_gone"]);
    });

    // Rejects a hold that the look of another client ends, which found nothing of this one's.
    test.skipIf(isRoot)(
        "keeps what waits unread where its deletion could not be noted, whoever else looks",
        async () => {
            openCode(adds("ses_gone"));
            const [ana, ben] = [aProcess({ person: "ana" }), aProcess({ person: "ben" })];
            note(ana, "ses_gone");
            openCode(deletesSession("ses_gone"));
            spyOn(log, "warn").mockImplementation(() => {});
            const deletions = join(getEidnaraStorageDir(), "deletions");
            mkdirSync(deletions, { mode: 0o500 });
            await resendDeletions(ana);
            await resendDeletions(ben);
            chmodSync(deletions, 0o700);
            expect([ana, ben].map((one) => isDeletionOpen(one, at("code")))).toEqual([true, false]);
            await resendDeletions(ana);
            expect(ana.asked).toEqual([["ses_gone", at("code")]]);
            expect(isDeletionOpen(ana, at("code"))).toBe(false);
        },
    );

    // Rejects a look that goes on without a note that it may not read: the one of the session that tells of an older copy.
    test.skipIf(isRoot)(
        "is left alone where the note that tells of an older copy cannot be read",
        async () => {
            openCode(adds("ses_old"));
            note(aProcess(), "ses_old");
            endProcess();
            copyFileSync(database(), aside());
            openCode(adds("ses_new") + changesSession("ses_old", 60_000));
            note(aProcess(), "ses_old");
            const [name = ""] = filesIn("sessions");
            note(aProcess(), "ses_new");
            endProcess();
            copyFileSync(aside(), database());
            spyOn(log, "warn").mockImplementation(() => {});
            const opens = closes(join(getEidnaraStorageDir(), "sessions", name));
            expect([await atTheReturn(), filesIn("deletions")]).toEqual([[], []]);
            const later = aProcess();
            await resendDeletions(later);
            expect(isDeletionOpen(later, at("code"))).toBe(true);
            opens();
            expect([await atTheReturn(), noted()]).toEqual([[], ["ses_old"]]);
        },
    );

    // Rejects a time below zero that reads as that of an older copy, by which the notes of all that is gone would go.
    test("is found behind a session whose time was no time, once that is mended", async () => {
        openCode(adds("ses_gone") + adds("ses_odd"));
        for (const id of ["ses_gone", "ses_odd"]) note(aProcess(), id);
        openCode(`${deletesSession("ses_gone")} UPDATE session SET time_updated = -1;`);
        spyOn(log, "warn").mockImplementation(() => {});
        expect([await atTheReturn(), noted()]).toEqual([[], ["ses_gone", "ses_odd"]]);
        openCode(changesSession("ses_odd", 0));
        expect(await atTheReturn()).toEqual([["ses_gone", at("code")]]);
    });

    // Rejects a look that takes each file for a note whose name ends as one: a session that stands would have two, one of
    // which the database seems to lack.
    test("is left alone where a file of another name ends as its note does", async () => {
        openCode(`${adds("ses_kept")} DELETE FROM message;`);
        note(aProcess(), "ses_kept");
        const [name = ""] = filesIn("sessions");
        const file = (of: string) => join(getEidnaraStorageDir(), "sessions", of);
        copyFileSync(file(name), file(name.replace("-", "-x-")));
        expect([await atTheReturn({ isOff: true }), filesIn("deletions")]).toEqual([[], []]);
        expect(noted()).toEqual(["ses_kept", "ses_kept"]);
    });

    // Rejects a look that names the database by a second lookup of its path, and so takes the rows of a copy for those of
    // the database that is back in its place by then.
    test("is left alone where the file is replaced between its opening and its look", async () => {
        openCode(adds("ses_gone"));
        note(aProcess(), "ses_gone");
        endProcess();
        const made = copy();
        const restore = away(() => renameSync(made, database()));
        spyOn(log, "warn").mockImplementation(() => {});
        const { withReadOnlySessionDb } = sessionDb;
        const looked = spyOn(sessionDb, "withReadOnlySessionDb").mockImplementationOnce((read) =>
            withReadOnlySessionDb((...opened) => {
                rmSync(database());
                restore();
                return read(...opened);
            }),
        );
        // With no daemon, what the look found would stand.
        expect([await atTheReturn({ isOff: true }), filesIn("deletions")]).toEqual([[], []]);
        expect(looked).toHaveBeenCalled();
        openCode(deletesSession("ses_gone"));
        expect(await atTheReturn()).toEqual([["ses_gone", at("code")]]);
    });

    // Each rejects a reader of notes without the one check that holds its case. No message is left of any session here.
    test.each([
        ["is damaged", "{"],
        ["lacks the time of the last change", { changedAt: undefined }],
        ["names a folder by no whole path", { directory: "code" }],
        ["is of another session than its name says", { id: "ses_here" }],
    ])("is left alone by a note that %s", async (_, change) => {
        openCode(`${adds("ses_gone") + adds("ses_here")} DELETE FROM message;`);
        note(aProcess(), "ses_gone");
        const [name = ""] = filesIn("sessions");
        const file = join(getEidnaraStorageDir(), "sessions", name);
        const text = readFileSync(file, "utf8");
        const isText = typeof change === "string";
        writeFileSync(file, isText ? change : JSON.stringify({ ...JSON.parse(text), ...change }));
        openCode(deletesSession("ses_gone"));
        // With no daemon, what the look found would stand.
        expect([await atTheReturn({ isOff: true }), filesIn("deletions")]).toEqual([[], []]);
        writeFileSync(file, text);
        expect(await atTheReturn()).toEqual([["ses_gone", at("code")]]);
    });

    // Rejects a look that takes a database which it may not reach for one that is not there, and lets what waits be read.
    test.skipIf(isRoot)(
        "keeps what waits unread while the database's folder is closed to it",
        async () => {
            const warned = spyOn(log, "warn").mockImplementation(() => {});
            const running = aProcess();
            chmodSync(at("data", "opencode"), 0o000);
            try {
                for (let round = 0; round < 2; round++) await resendDeletions(running);
                expect(isDeletionOpen(running, at("code"))).toBe(true);
                expect(warned).toHaveBeenCalledTimes(1);
            } finally {
                chmodSync(at("data", "opencode"), 0o700);
            }
            await resendDeletions(running);
            expect(isDeletionOpen(running, at("code"))).toBe(false);
            // A failure that comes back behind a look that succeeded is told again.
            chmodSync(at("data", "opencode"), 0o000);
            await resendDeletions(running);
            chmodSync(at("data", "opencode"), 0o700);
            expect(warned).toHaveBeenCalledTimes(2);
        },
    );

    // Rejects a hold that the read of one row lifts, as ahead of a call, while the look itself still fails.
    test.skipIf(isRoot)("keeps what waits unread until a whole look succeeds", async () => {
        spyOn(log, "warn").mockImplementation(() => {});
        openCode(adds("ses_kept"));
        const running = aProcess();
        note(running, "ses_kept");
        const notes = join(getEidnaraStorageDir(), "sessions");
        chmodSync(notes, 0o300);
        try {
            await resendDeletions(running);
            note(running, "ses_kept");
            expect(isDeletionOpen(running, at("code"))).toBe(true);
        } finally {
            chmodSync(notes, 0o700);
        }
        await resendDeletions(running);
        expect(isDeletionOpen(running, at("code"))).toBe(false);
    });

    // Rejects a failed look that reads as one which found nothing: what a deleted session said could then be read. And a
    // hold for a database of another release, which would keep back for good what is typed.
    test("keeps what waits unread while the database cannot be read, and not for one of another form or none", async () => {
        spyOn(log, "warn").mockImplementation(() => {});
        const running = aProcess();
        const restore = away(() => writeFileSync(database(), "no database".repeat(1_000)));
        await resendDeletions(running);
        expect(isDeletionOpen(running, at("code"))).toBe(true);
        sessionDb.closeReadOnlySessionDb();
        rmSync(database());
        restore();
        await resendDeletions(running);
        expect(isDeletionOpen(running, at("code"))).toBe(false);
        // With no first migration nothing tells the database from another one, so nothing is noted for it either.
        openCode(`DELETE FROM migration; ${adds("ses_new")}`);
        await resendDeletions(running);
        note(running, "ses_new");
        expect([isDeletionOpen(running, at("code")), noted()]).toEqual([false, []]);
        openCode(`INSERT INTO migration VALUES ('first', ${BORN});`);
        note(running, "ses_new");
        expect(noted()).toEqual(["ses_new"]);
        openCode("ALTER TABLE session RENAME TO sessions;");
        await resendDeletions(running);
        expect(isDeletionOpen(running, at("code"))).toBe(false);
        sessionDb.closeReadOnlySessionDb();
        rmSync(database());
        await resendDeletions(running);
        expect(isDeletionOpen(running, at("code"))).toBe(false);
    });

    // Rejects a line for each call where a note cannot be written, whose failure names another file each time.
    test.skipIf(isRoot)("is told of once in the log where it cannot be noted", () => {
        openCode(adds("ses_one") + adds("ses_two"));
        const notes = join(getEidnaraStorageDir(), "sessions");
        mkdirSync(notes, { recursive: true });
        chmodSync(notes, 0o500);
        const warned = spyOn(log, "warn").mockImplementation(() => {});
        for (const id of ["ses_one", "ses_two"]) note(aProcess(), id);
        expect(warned).toHaveBeenCalledTimes(1);
    });
});
