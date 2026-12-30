import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { getEidnaraStorageDir } from "./data-path";
import { HostCallError } from "./host-client/errors";
import { sessionLog } from "./logger";
import { deleteDaemonSession, isDeletionOpen, resendDeletions } from "./session-deletions";

const originalDataHome = process.env.XDG_DATA_HOME;
let project = "";

beforeEach(() => {
    project = realpathSync(mkdtempSync(join(tmpdir(), "session-deletions-")));
    process.env.XDG_DATA_HOME = join(project, "data");
});

afterEach(() => {
    if (originalDataHome === undefined) delete process.env.XDG_DATA_HOME;
    else process.env.XDG_DATA_HOME = originalDataHome;
    rmSync(project, { recursive: true, force: true });
});

function noteFiles(): string[] {
    const directory = join(getEidnaraStorageDir(), "deletions");
    return existsSync(directory) ? readdirSync(directory).map((name) => join(directory, name)) : [];
}

/** A daemon that answers a deletion by `answer`, and the calls that reached it. */
function daemon(answer: (sessionId: string) => Promise<void> = async () => undefined) {
    const deleteSession = mock((sessionId: string, _projectRoot: string) => answer(sessionId));
    const closeSession = mock((_sessionId: string) => undefined);
    const deleted = () => deleteSession.mock.calls.map(([sessionId]) => sessionId);
    return { deleteSession, closeSession, deleted };
}

const off = () =>
    daemon(async () => {
        throw new Error("the daemon is off");
    });

/** Notes the deletion of each session while the daemon is off, the first the oldest. */
async function deleteWhileOff(...sessionIds: string[]): Promise<void> {
    for (const [index, sessionId] of sessionIds.entries()) {
        const before = noteFiles();
        await expect(deleteDaemonSession(off(), sessionId, project)).rejects.toThrow("off");
        const at = new Date(Date.now() - (sessionIds.length - index) * 60_000);
        for (const file of noteFiles()) if (!before.includes(file)) utimesSync(file, at, at);
    }
}

describe("deletions the daemon has not confirmed", () => {
    it("leaves no note once the daemon has answered", async () => {
        const client = daemon();
        await deleteDaemonSession(client, "gone", project);
        expect(client.deleteSession.mock.calls).toEqual([["gone", project]]);
        expect(client.closeSession.mock.calls).toEqual([["gone"]]);
        expect(noteFiles()).toEqual([]);
    });

    it("sends each again until the daemon takes it, under its own project, and closes its route", async () => {
        await deleteWhileOff("first", "second");
        const still = off();
        await resendDeletions(still);
        expect(still.deleted()).toEqual(["first"]);
        expect(noteFiles()).toHaveLength(2);
        const client = daemon();
        await resendDeletions(client);
        await resendDeletions(client);
        expect(client.deleteSession.mock.calls.sort()).toEqual([
            ["first", project],
            ["second", project],
        ]);
        expect(client.closeSession.mock.calls.sort()).toEqual([["first"], ["second"]]);
        expect(noteFiles()).toEqual([]);
    });

    it("is noted ahead of the daemon's answer, by id and directory alone", () => {
        void deleteDaemonSession(
            daemon(() => new Promise(() => undefined)),
            "cut-off",
            project,
        );
        const notes = noteFiles().map((file) => JSON.parse(readFileSync(file, "utf8")));
        expect(notes).toEqual([
            { sessionId: "cut-off", projectRoot: project, notedAt: expect.any(Number) },
        ]);
    });

    it("ends the round at a failure, keeps the note and begins the next round with the others", async () => {
        await deleteWhileOff("refused", "taken");
        const client = daemon(async (sessionId) => {
            if (sessionId === "refused") throw new Error("source_retirement_failed");
        });
        await resendDeletions(client);
        expect(client.deleted()).toEqual(["refused"]);
        await resendDeletions(client);
        expect(client.deleted()).toEqual(["refused", "taken", "refused"]);
        expect(noteFiles()).toHaveLength(1);
    });

    it("waits no longer than its round, and lets it go on by itself with nothing beside it", async () => {
        await deleteWhileOff("slow", "next");
        const answer = Promise.withResolvers<void>();
        const client = daemon(() => answer.promise);
        await resendDeletions(client, 20);
        expect(client.deleted()).toEqual(["slow"]);
        const second = daemon();
        await resendDeletions(second, 20);
        expect(second.deleted()).toEqual([]);
        expect(noteFiles()).toHaveLength(2);
        answer.resolve();
        await Bun.sleep(0);
        expect(client.deleted()).toEqual(["slow", "next"]);
        expect(noteFiles()).toEqual([]);
    });

    it("passes over a deletion whose first request is still out", async () => {
        const answer = Promise.withResolvers<void>();
        const first = deleteDaemonSession(
            daemon(() => answer.promise),
            "still-out",
            project,
        );
        const client = daemon();
        await resendDeletions(client);
        expect(client.deleted()).toEqual([]);
        answer.resolve();
        await first;
        expect(noteFiles()).toEqual([]);
    });

    it("gives a deletion up that the daemon refuses once more behind thirty days", async () => {
        const day = 24 * 60 * 60 * 1_000;
        const answers = (code: string) =>
            daemon(async () => {
                throw new HostCallError("terminal", code, code);
            });
        for (const [age, client, left] of [
            [29 * day, answers("source_retirement_failed"), 1],
            [31 * day, answers("source_retirement_failed"), 0],
            [31 * day, answers("store_unavailable"), 1],
            [31 * day, off(), 1],
            [31 * day, daemon(), 0],
        ] as const) {
            const clock = spyOn(Date, "now").mockReturnValue(Date.now() - age);
            await deleteWhileOff("old");
            clock.mockRestore();
            await resendDeletions(client);
            expect(client.deleted()).toEqual(["old"]);
            expect(noteFiles()).toHaveLength(left);
        }
    });

    it("gives a deletion up at once that the daemon answers is another project's", async () => {
        const refused = "this session is not open on this route; start a new session.";
        const client = daemon(async (sessionId) => {
            if (sessionId === "another")
                throw new HostCallError("terminal", refused, "session_unresolved");
        });
        await expect(deleteDaemonSession(client, "another", project)).rejects.toThrow(refused);
        await deleteWhileOff("own");
        for (const file of noteFiles()) {
            const { sessionId } = JSON.parse(readFileSync(file, "utf8"));
            if (sessionId === "another") utimesSync(file, 0, 0);
        }
        const warned = spyOn(sessionLog, "warn");
        try {
            for (let turn = 0; turn < 3; turn++) await resendDeletions(client);
            expect(client.deleted()).toEqual(["another", "another", "own"]);
            expect(noteFiles()).toEqual([]);
            expect(warned.mock.calls).toEqual([
                ["another", "its deletion is given up: another project's"],
            ]);
        } finally {
            warned.mockRestore();
        }
    });

    /** A daemon that keeps each session under the roots of `kept`. As the real one, it refuses a root where another one
     * alone keeps the session, and refuses none where no root does. */
    function keeper(kept: Record<string, string[]>) {
        const asked: string[] = [];
        const deleteSession = mock(async (sessionId: string, root: string) => {
            const roots = kept[sessionId] ?? [];
            asked.push(root);
            if (roots.length > 0 && !roots.includes(root))
                throw new HostCallError("terminal", "another root", "session_unresolved");
            kept[sessionId] = roots.filter((at) => at !== root);
        });
        return { deleteSession, closeSession: mock(() => undefined), asked };
    }

    it("asks the folders above where a session's root was a checkout or is gone, the nearest first, and none once it is deleted", async () => {
        const outside = realpathSync(mkdtempSync(join(tmpdir(), "session-deletions-link-")));
        const [checkout, inner, folder] = ["co", "co/inner", "co/inner/folder"].map((path) =>
            join(project, path),
        ) as [string, string, string];
        for (const at of [join(checkout, ".git"), join(inner, ".git"), folder])
            mkdirSync(at, { recursive: true });
        symlinkSync(folder, join(outside, "link"));
        const worktree = join(outside, "worktree");
        try {
            for (const [root, keeps, asked] of [
                [folder, folder, [folder]],
                [folder, inner, [folder, folder, inner]],
                [folder, checkout, [folder, folder, inner, inner, checkout]],
                [
                    join(worktree, "api"),
                    worktree,
                    [join(worktree, "api"), join(worktree, "api"), worktree],
                ],
                [
                    join(outside, "link", "gone"),
                    inner,
                    [join(outside, "link", "gone"), join(outside, "link", "gone"), inner],
                ],
            ] as const) {
                const client = keeper({ moved: [keeps] });
                await deleteDaemonSession(client, "moved", root).catch(() => undefined);
                for (let turn = 0; turn < 3; turn++) await resendDeletions(client);
                expect(client.asked).toEqual([...asked]);
                expect(noteFiles()).toEqual([]);
            }
        } finally {
            rmSync(outside, { recursive: true });
        }
    });

    it("keeps a note for each root of a session, and asks a root that refused again once another one has deleted it", async () => {
        const [folder, root] = [join(project, "folder"), project];
        const both = async (client: Parameters<typeof deleteDaemonSession>[0]) => {
            const first = deleteDaemonSession(client, "both", folder);
            const second = deleteDaemonSession(client, "both", root, first);
            const noted = noteFiles().length;
            await Promise.allSettled([first, second]);
            return noted;
        };
        const client = keeper({ both: [root] });
        expect(await both(client)).toBe(2);
        expect(client.asked).toEqual([folder, root]);
        expect(noteFiles()).toHaveLength(1);
        await resendDeletions(client);
        expect(client.asked).toEqual([folder, root, folder]);
        expect(noteFiles()).toEqual([]);

        await both(off());
        expect([folder, root].map(isDeletionOpen)).toEqual([true, true]);
        const later = keeper({ both: [folder, root] });
        await resendDeletions(later);
        expect(later.asked.sort()).toEqual([root, folder].sort());
        expect(noteFiles()).toEqual([]);
    });

    it("notes each root of a session at once, and asks the second behind the answer of the first", async () => {
        const { promise, resolve } = Promise.withResolvers<void>();
        const client = daemon(() => promise);
        const roots = [project, join(project, "below")];
        const first = deleteDaemonSession(client, "gone", project);
        const second = deleteDaemonSession(client, "gone", join(project, "below"), first);
        await Bun.sleep(0);
        expect(noteFiles()).toHaveLength(2);
        expect(client.deleteSession.mock.calls).toEqual([["gone", project]]);
        resolve();
        await Promise.all([first, second]);
        expect(client.deleteSession.mock.calls.map(([, root]) => root)).toEqual(roots);
        expect(noteFiles()).toEqual([]);
    });

    it("goes on in one round behind each deletion that it gives up", async () => {
        const client = daemon(async (sessionId) => {
            const code = { another: "session_unresolved", old: "source_retirement_failed" }[
                sessionId
            ];
            if (code) throw new HostCallError("terminal", code, code);
        });
        const clock = spyOn(Date, "now").mockReturnValue(Date.now() - 31 * 24 * 60 * 60 * 1_000);
        await deleteWhileOff("another", "old");
        clock.mockRestore();
        await deleteWhileOff("own");
        await resendDeletions(client);
        expect(client.deleted()).toEqual(["another", "old", "own"]);
        expect(noteFiles()).toEqual([]);
    });

    it("drops a damaged note and sends the others", async () => {
        await deleteWhileOff("whole");
        writeFileSync(join(getEidnaraStorageDir(), "deletions", "damaged.json"), '{"sessionId":');
        const client = daemon();
        await resendDeletions(client);
        expect(client.deleted()).toEqual(["whole"]);
        expect(noteFiles()).toEqual([]);
    });

    const open = () => [project, "/elsewhere"].map(isDeletionOpen);

    it("is open for its own project until it is confirmed", async () => {
        expect(open()).toEqual([false, false]);
        await deleteWhileOff("gone");
        expect(open()).toEqual([true, false]);
        // The daemon keeps one queue for a folder, also where a link names it.
        symlinkSync(project, join(project, "link"));
        expect(isDeletionOpen(join(project, "link"))).toBe(true);
        await resendDeletions(daemon());
        expect(open()).toEqual([false, false]);
        const deletion = deleteDaemonSession(off(), "by-link", join(project, "link"));
        await expect(deletion).rejects.toThrow("off");
        expect(open()).toEqual([true, false]);
    });

    // A mode stops no read of root's.
    it.if(process.getuid?.() !== 0)(
        "is open for each project while it cannot be read",
        async () => {
            await deleteWhileOff("gone");
            for (const path of [...noteFiles(), join(getEidnaraStorageDir(), "deletions")]) {
                chmodSync(path, 0);
                try {
                    expect(open()).toEqual([true, true]);
                } finally {
                    chmodSync(path, 0o700);
                }
            }
        },
    );

    it("is open while the round that sends it is still out", async () => {
        await deleteWhileOff("gone");
        const answer = Promise.withResolvers<void>();
        await resendDeletions(
            daemon(() => answer.promise),
            0,
        );
        expect(isDeletionOpen(project)).toBe(true);
        answer.resolve();
        await resendDeletions(daemon());
        expect(isDeletionOpen(project)).toBe(false);
    });
});
