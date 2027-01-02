import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import fs, {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    statSync,
    symlinkSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { EidnaraConfigSchema } from "../config/schema/eidnara";
import { createHostModuleClient } from "../hooks/context/module-transport";
import { getEidnaraStorageDir } from "./data-path";
import { HostCallError } from "./host-client/errors";
import { resolveLifecycleDataRoot } from "./host-lifecycle/paths";
import { log, sessionLog } from "./logger";
import {
    deleteDaemonSession,
    isDeletionOpen,
    leftOutOf,
    otherStoreNotice,
    resendDeletions,
    settleDeletions,
} from "./session-deletions";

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

/** A daemon of `store` that answers a deletion by `answer`, and the calls that reached it. */
function daemon(
    answer: (sessionId: string) => Promise<void> = async () => undefined,
    store?: string,
) {
    const deleteSession = mock((sessionId: string, _projectRoot: string) => answer(sessionId));
    const closeSession = mock((_sessionId: string) => undefined);
    const asked = () => deleteSession.mock.calls.map(([...args]) => args.slice(0, 2));
    const deleted = () => deleteSession.mock.calls.map(([sessionId]) => sessionId);
    return { deleteSession, closeSession, store, asked, deleted };
}

const off = (store?: string) =>
    daemon(async () => {
        throw new Error("the daemon is off");
    }, store);

/** The store of the client that OpenCode makes with this `host.connection_file`. */
function storeOf(setting?: string): string | undefined {
    const host = setting === undefined ? undefined : { connection_file: setting };
    return createHostModuleClient(EidnaraConfigSchema.parse({ host }).host?.connection_file).store;
}

/** The connection file of a client with no setting. */
const defaultFile = (home = join(project, "data")) => join(home, "eidnara/run/connection.json");

/** A root with no checkout above it wherever the tests run, so that a refusal there is the last word on a deletion. */
const TOP = "/no-such-eidnara-project";

/** A connection file of that name below the test's own directory, as a daemon writes it. */
function standing(name: string): string {
    const file = join(project, name);
    writeFileSync(file, "");
    return file;
}

/** Notes the deletion of each session while the daemon is off, the first the oldest. */
async function deleteWhileOff(...sessionIds: string[]): Promise<void> {
    await deleteWhileOffIn(project, ...sessionIds);
}

async function deleteWhileOffIn(root: string, ...sessionIds: string[]): Promise<void> {
    for (const [index, sessionId] of sessionIds.entries()) {
        const before = noteFiles();
        await expect(deleteDaemonSession(off(), sessionId, root)).rejects.toThrow("off");
        const at = new Date(Date.now() - (sessionIds.length - index) * 60_000);
        for (const file of noteFiles()) if (!before.includes(file)) utimesSync(file, at, at);
    }
}

describe("deletions the daemon has not confirmed", () => {
    it("leaves no note once the daemon has answered", async () => {
        const client = daemon();
        await deleteDaemonSession(client, "gone", project);
        expect(client.asked()).toEqual([["gone", project]]);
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
        expect(client.asked().sort()).toEqual([
            ["first", project],
            ["second", project],
        ]);
        expect(client.closeSession.mock.calls.sort()).toEqual([["first"], ["second"]]);
        expect(noteFiles()).toEqual([]);
    });

    it("is noted ahead of the daemon's answer, by id and directory alone", async () => {
        const answer = Promise.withResolvers<void>();
        const deletion = deleteDaemonSession(
            daemon(() => answer.promise),
            "cut-off",
            project,
        );
        const notes = noteFiles().map((file) => JSON.parse(readFileSync(file, "utf8")));
        expect(notes).toEqual([
            { sessionId: "cut-off", projectRoot: project, notedAt: expect.any(Number) },
        ]);
        answer.resolve();
        await deletion;
    });

    it.each([
        ["with no code", new Error("source_retirement_failed")],
        ["of its store", new HostCallError("terminal", "closed", "store_unavailable")],
    ])("ends the round at a failure %s, keeps the note and begins the next round with the others", async (_kind, failure) => {
        await deleteWhileOff("refused", "taken");
        const client = daemon(async (sessionId) => {
            if (sessionId === "refused") throw failure;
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
            [30 * day - 60_000, answers("source_retirement_failed"), 1],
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
        await expect(deleteDaemonSession(client, "another", TOP)).rejects.toThrow(refused);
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
        const stores = new Set<unknown>();
        const deleteSession = mock(async (sessionId: string, root: string) => {
            const roots = kept[sessionId] ?? [];
            asked.push(root);
            for (const file of noteFiles())
                stores.add(JSON.parse(readFileSync(file, "utf8")).store);
            if (roots.length > 0 && !roots.includes(root))
                throw new HostCallError("terminal", "another root", "session_unresolved");
            kept[sessionId] = roots.filter((at) => at !== root);
        });
        const closeSession = mock(() => undefined);
        return { deleteSession, closeSession, store: "/a.json", asked, stores };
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
                expect(client.stores).toEqual(new Set(["/a.json"]));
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

        await both(off("/a.json"));
        const open = [folder, root].map((at) => isDeletionOpen(off("/a.json"), at));
        expect(open).toEqual([true, true]);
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
        // A round leaves the second note to the request that waits: an answer closes every route of the session.
        await resendDeletions(client, 5);
        expect(client.asked()).toEqual([["gone", project]]);
        resolve();
        await Promise.all([first, second]);
        expect(client.deleteSession.mock.calls.map(([, root]) => root)).toEqual(roots);
        expect(noteFiles()).toEqual([]);
    });

    it("is sent once more where it was refused, by the next client on the data root", async () => {
        const refused = "this session is not open on this route; start a new session.";
        const first = daemon(async () => {
            throw new HostCallError("terminal", refused, "session_unresolved");
        });
        await expect(deleteDaemonSession(first, "kept", project)).rejects.toThrow(refused);
        expect(noteFiles()).toHaveLength(1);
        const next = daemon();
        await resendDeletions(next);
        expect([first.deleted(), next.deleted()]).toEqual([["kept"], ["kept"]]);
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
        await deleteWhileOffIn(TOP, "another", "old");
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

    it("goes to the store that it names alone, and through any client where it names none", async () => {
        const [other, unnoted] = ["another.json", "of-no-note.json"].map(standing);
        const [a, b] = [storeOf(), storeOf(other)];
        for (const [store, sessionId] of [
            [a, "of a"],
            [undefined, "of none"],
            [b, "of b"],
        ] as const) {
            const deletion = deleteDaemonSession(off(store), sessionId, project);
            await expect(deletion).rejects.toThrow("off");
        }
        const named = noteFiles().map((file) => JSON.parse(readFileSync(file, "utf8")).store);
        expect(named.sort()).toEqual([other, "managed-default", undefined]);
        // A round that ends at the note it passes over would send none of the others.
        for (const file of noteFiles())
            if (readFileSync(file, "utf8").includes("of a")) utimesSync(file, 0, 0);
        const clients = [a, b, undefined, unnoted].map((store) => daemon(undefined, store));
        const [first, second, nameless] = clients;
        const openTo = () => clients.map((client) => isDeletionOpen(client, project));
        expect(openTo()).toEqual([true, true, true, true]);
        await resendDeletions(second);
        expect(second.deleted().sort()).toEqual(["of b", "of none"]);
        // The one it passed over keeps its place in the order too.
        expect(noteFiles().map((file) => statSync(file).mtimeMs)).toEqual([0]);
        expect(openTo()).toEqual([true, false, false, false]);
        await resendDeletions(nameless);
        expect(nameless.deleted()).toEqual([]);
        await resendDeletions(first);
        expect(first.deleted()).toEqual(["of a"]);
        expect(noteFiles()).toEqual([]);
        await deleteDaemonSession(first, "taken at once", project);
        expect(noteFiles()).toEqual([]);
    });

    it("names the store by the file that its client reads, however the setting spells it", async () => {
        expect(storeOf("~/c.json")).toBe(join(homedir(), "c.json"));
        expect(storeOf(join(homedir(), "c.json"))).toBe(join(homedir(), "c.json"));
        const from = process.cwd();
        try {
            const relative = createHostModuleClient("run/c.json");
            const inEach = ["one", "two"].map((name) => {
                mkdirSync(join(project, name));
                process.chdir(join(project, name));
                return relative.store;
            });
            expect(inEach).toEqual(["one", "two"].map((name) => join(project, name, "run/c.json")));
        } finally {
            process.chdir(from);
        }
        const deletion = deleteDaemonSession(off(storeOf()), "gone", project);
        await expect(deletion).rejects.toThrow("off");
        const client = daemon(undefined, storeOf(defaultFile()));
        expect(isDeletionOpen(client, project)).toBe(true);
        await resendDeletions(client);
        expect(client.deleted()).toEqual(["gone"]);
    });

    it.each([
        ["was refused and is no more", (home: string) => `${home}/../data`, (home: string) => home],
        [
            "has moved behind a link",
            (home: string) => home,
            (home: string) => {
                renameSync(home, `${home}-moved`);
                symlinkSync(`${home}-moved`, `${home}-link`);
                return `${home}-link`;
            },
        ],
    ])("is sent to the data home's own store where that home %s", async (_change, before, after) => {
        const home = join(project, "data");
        process.env.XDG_DATA_HOME = before(home);
        const deletion = deleteDaemonSession(off(storeOf()), "gone", project);
        await expect(deletion).rejects.toThrow("off");
        process.env.XDG_DATA_HOME = after(home);
        const client = daemon(undefined, storeOf());
        expect(isDeletionOpen(client, project)).toBe(true);
        await resendDeletions(client);
        expect(client.deleted()).toEqual(["gone"]);
        expect(noteFiles()).toEqual([]);
    });

    it("goes to the default store also where the setting spells it through the data home's link", async () => {
        const [home, link] = [join(project, "data"), join(project, "link")];
        mkdirSync(home);
        symlinkSync(home, link);
        process.env.XDG_DATA_HOME = link;
        const deletion = deleteDaemonSession(off(storeOf()), "gone", project);
        await expect(deletion).rejects.toThrow("off");
        const client = daemon(undefined, storeOf(defaultFile(link)));
        expect(isDeletionOpen(client, project)).toBe(true);
        await resendDeletions(client);
        expect(client.deleted()).toEqual(["gone"]);
        // Whether the link counts hangs on each directory above the tests' own as well.
        const isFollowed = resolveLifecycleDataRoot().ok;
        expect(storeOf(defaultFile(home))).toBe(isFollowed ? "managed-default" : defaultFile(home));
        // While the root is refused, its path alone tells the file.
        process.env.XDG_DATA_HOME = `${home}/../data`;
        expect(storeOf(defaultFile(home))).toBe("managed-default");
    });

    it.each([
        ["stands", true],
        ["is gone with its daemon", false],
    ])("goes to one store by each name that leads to its file, where that %s", async (_state, stands) => {
        const run = join(project, "data", "eidnara", "run");
        mkdirSync(run, { recursive: true });
        if (stands)
            for (const file of ["connection.json", "other.json"])
                writeFileSync(join(run, file), "");
        for (const link of ["one", "two"]) symlinkSync(run, join(project, link));
        const [one, two] = ["one", "two"].map((link) =>
            storeOf(join(project, link, "connection.json")),
        );
        for (const [noted, asking] of [
            [one, two],
            [one, storeOf()],
            [storeOf(), one],
        ]) {
            const deletion = deleteDaemonSession(off(noted), "gone", project);
            await expect(deletion).rejects.toThrow("off");
            const other = daemon(undefined, storeOf(join(project, "one", "other.json")));
            await resendDeletions(other);
            expect(other.deleted()).toEqual([]);
            const client = daemon(undefined, asking);
            expect(isDeletionOpen(client, project)).toBe(true);
            await resendDeletions(client);
            expect(client.deleted()).toEqual(["gone"]);
            expect(noteFiles()).toEqual([]);
        }
    });

    it("is open for its own project and its own set store alone", async () => {
        const [a, b] = [join(project, "a.json"), standing("b.json")];
        const [own, other] = [a, b].map((file) => daemon(undefined, storeOf(file)));
        const deletion = deleteDaemonSession(off(storeOf(a)), "gone", project);
        await expect(deletion).rejects.toThrow("off");
        expect(isDeletionOpen(own, project)).toBe(true);
        expect(isDeletionOpen(own, "/elsewhere")).toBe(false);
        expect(isDeletionOpen(other, project)).toBe(false);
        // So does the file of the noted store, and that one runs.
        rmSync(b);
        expect([isDeletionOpen(other, project), otherStoreNotice(other, project)]).toEqual([
            true,
            undefined,
        ]);
        for (const name of ["a.json", "b.json"]) {
            standing(name);
            expect(isDeletionOpen(other, project)).toBe(false);
            expect(otherStoreNotice(other, project)).toBeUndefined();
        }
        rmSync(a);
        const told = [project, "/elsewhere"].map((root) => otherStoreNotice(other, root)?.message);
        expect(told).toEqual([expect.stringContaining(`not running: ${a}. `), undefined]);
    });

    // Rejects a list by the project, which can be another one than that where the session's messages wait, and one by the
    // notes alone, which are gone while the request can still arrive.
    it("names each session with an open deletion for the client's store once, whatever its project, also while the request is out", async () => {
        const [a, b] = [standing("a.json"), standing("b.json")];
        for (const [id, root, file] of [
            ["twice", project, a],
            ["twice", join(project, "folder"), a],
            ["elsewhere", "/elsewhere", a],
            ["of-another-store", project, b],
        ] as const)
            await expect(deleteDaemonSession(off(storeOf(file)), id, root)).rejects.toThrow("off");
        const sent = Promise.withResolvers<void>();
        const client = daemon(() => sent.promise, storeOf(a));
        const open = () => leftOutOf(client).sessions.sort();
        expect(open()).toEqual(["elsewhere", "twice"]);
        const out = deleteDaemonSession(client, "on-its-way", project);
        for (const file of noteFiles()) rmSync(file);
        expect(open()).toEqual(["on-its-way"]);
        sent.resolve();
        await out;
        expect(open()).toEqual([]);
    });

    // The daemon refuses a claim whole that names an id which no route can have, and no deletion of one is ever confirmed.
    // Rejects a note of one, one that an earlier build left and that holds the openings of its project back for good, and a
    // length that is counted in characters. Rejects as well a list without a note that may be for the client's own store.
    it("notes and names no session that no route can name, and each that may be of the client's store", async () => {
        const unseen = ["a.json", "b.json"].map((name) => join(project, "unseen", name));
        const longest = "é".repeat(128);
        const unroutable = [`${longest}a`, "x".repeat(257), "a\0b", "\ud800", ""];
        for (const id of unroutable) {
            await deleteDaemonSession(off(unseen[0]), id, project);
            expect(noteFiles()).toEqual([]);
            const named = JSON.stringify([unseen[0], id, project]);
            const name = `${createHash("sha256").update(named).digest("hex")}.json`;
            const note = { sessionId: id, projectRoot: project, notedAt: 1, store: unseen[0] };
            mkdirSync(join(getEidnaraStorageDir(), "deletions"), { recursive: true });
            writeFileSync(join(getEidnaraStorageDir(), "deletions", name), JSON.stringify(note));
            expect([id, isDeletionOpen(off(unseen[0]), project)]).toEqual([id, false]);
            expect(noteFiles()).toEqual([]);
        }
        for (const id of [longest, "kept"])
            await expect(deleteDaemonSession(off(unseen[0]), id, project)).rejects.toThrow("off");
        const client = daemon(async () => {}, unseen[1]);
        expect(leftOutOf(client).sessions.sort()).toEqual(["kept", longest]);
    });

    // Rejects a claim that a deletion for another store sends back, one that a further deletion of a session does which it has
    // named, and one that goes by what is open alone.
    it("holds what a claim leaves out against each later deletion for its own store", async () => {
        const [a, b] = [standing("a.json"), standing("b.json")];
        const client = daemon(async () => {}, storeOf(a));
        const noted = (file: string, id: string) =>
            expect(deleteDaemonSession(off(storeOf(file)), id, project)).rejects.toThrow("off");
        await noted(a, "named");
        const claim = leftOutOf(client);
        expect(claim.sessions).toEqual(["named"]);
        await noted(a, "named");
        await noted(b, "of-another-store");
        expect(claim.isOutdated()).toBe(false);
        await noted(a, "later");
        await resendDeletions(client);
        expect(leftOutOf(client).sessions).toEqual([]);
        expect(claim.isOutdated()).toBe(true);
        expect(leftOutOf(client).isOutdated()).toBe(false);
    });

    // A mode stops nothing of root's. Rejects a confirmed deletion that is open again once nobody can look for its note.
    it.if(process.getuid?.() !== 0)("knows nothing of a note that it has removed", async () => {
        await deleteWhileOff("confirmed");
        const client = daemon();
        await resendDeletions(client);
        const directory = join(getEidnaraStorageDir(), "deletions");
        chmodSync(directory, 0);
        try {
            expect(leftOutOf(client).sessions).toEqual([]);
        } finally {
            chmodSync(directory, 0o700);
        }
        expect(client.deleted()).toEqual(["confirmed"]);
    });

    // A mode stops nothing of root's. Rejects a list without a note that this process wrote and has not read since, one that
    // keeps a note which is gone, and one that loses each other note where the directory can be listed and not looked into.
    it.if(process.getuid?.() !== 0)(
        "names what it knows of a note that cannot be read, for as long as the note is listed",
        async () => {
            const client = daemon(async () => {}, undefined);
            for (const id of ["first", "second"]) await deleteWhileOff(id);
            for (const file of noteFiles()) chmodSync(file, 0);
            expect(leftOutOf(client).sessions.sort()).toEqual(["first", "second"]);
            const [gone = ""] = noteFiles();
            rmSync(gone);
            const directory = dirname(gone);
            chmodSync(directory, 0o400);
            try {
                expect(leftOutOf(client).sessions).toHaveLength(1);
            } finally {
                chmodSync(directory, 0o700);
            }
        },
    );

    it("ends the round at a failure of the daemon also where the deletion was noted anew meanwhile", async () => {
        await deleteWhileOff("twice", "next");
        const client = daemon(async () => {
            const clock = spyOn(Date, "now").mockReturnValue(1);
            await deleteWhileOff("twice").finally(() => clock.mockRestore());
            throw new Error("the daemon is off");
        });
        await resendDeletions(client);
        expect(client.deleted()).toEqual(["twice"]);
        expect(noteFiles()).toHaveLength(2);
    });

    // A mode stops nothing of root's.
    it.if(process.getuid?.() !== 0)(
        "holds its own project alone once it is confirmed and its note cannot be removed",
        async () => {
            await deleteWhileOff("gone");
            const directory = join(getEidnaraStorageDir(), "deletions");
            chmodSync(directory, 0o500);
            try {
                const client = daemon();
                await resendDeletions(client);
                expect(client.deleted()).toEqual(["gone"]);
                expect(open()).toEqual([true, false]);
            } finally {
                chmodSync(directory, 0o700);
            }
        },
    );

    it("goes on behind a refused one whose place among the notes cannot be set", async () => {
        await deleteWhileOff("refused", "next");
        const client = daemon(async (sessionId) => {
            if (sessionId === "refused")
                throw new HostCallError("terminal", "refused", "source_retirement_failed");
        });
        const real = { ...fs };
        // What is no function throws where it is called.
        mock.module("node:fs", () => ({ ...real, default: real, utimesSync: undefined }));
        try {
            await resendDeletions(client);
        } finally {
            mock.module("node:fs", () => ({ ...real, default: real }));
        }
        expect(client.deleted()).toEqual(["refused", "next"]);
        expect(noteFiles()).toHaveLength(1);
    });

    // A session has a note for each root that it was deleted under, so both are asked. A round asks the note that was
    // untouched for longest first: here the newest deletion's, which `deleteWhileOff` dates a minute back.
    it("goes to the project of its newest event, and to the root that an older one named and that is not confirmed", async () => {
        const older = deleteDaemonSession(off(), "twice", join(project, "launch"));
        await expect(older).rejects.toThrow("off");
        await deleteWhileOff("twice");
        const client = daemon();
        await resendDeletions(client);
        expect(client.asked()).toEqual([
            ["twice", project],
            ["twice", join(project, "launch")],
        ]);
    });

    it("names the default store's file to a project whose deletion waits for that one", async () => {
        const deletion = deleteDaemonSession(off(storeOf()), "gone", project);
        await expect(deletion).rejects.toThrow("off");
        const notice = otherStoreNotice(daemon(undefined, standing("set.json")), project);
        expect(notice?.message).toContain(`not running: ${defaultFile()}. `);
    });

    // Rejects a request that goes out for a session which has come back behind another process's answer.
    it("goes out only while its note stands as it was read, and where none could be written", async () => {
        await deleteWhileOff("gone", "next");
        const asked: boolean[] = [];
        const deleteSession = async (id: string, _root: string, mayGo?: () => boolean) => {
            asked.push(mayGo?.() === true);
            for (const file of noteFiles())
                if (readFileSync(file, "utf8").includes(`"${id}"`)) rmSync(file);
            asked.push(mayGo?.() === true);
            throw new Error("withdrawn unsent");
        };
        // The one that another process has confirmed holds none of the others up.
        await resendDeletions({ deleteSession });
        expect(asked.splice(0)).toEqual([true, false, true, false]);
        const first = () => deleteDaemonSession({ deleteSession }, "gone", project);
        await first();
        expect(asked.splice(0)).toEqual([true, false]);
        rmSync(getEidnaraStorageDir(), { recursive: true });
        writeFileSync(getEidnaraStorageDir(), "");
        await expect(first()).rejects.toThrow("withdrawn");
        expect(asked).toEqual([true, true]);
    });

    it("is read and sent by any client where an earlier build wrote it", async () => {
        const directory = join(getEidnaraStorageDir(), "deletions");
        mkdirSync(directory, { recursive: true });
        const note = { sessionId: "of-an-earlier-build", projectRoot: project };
        // The SHA-256 of the id, and that of the store and the id as a JSON array.
        for (const [name, named] of [
            ["27d4e21f49fd40bbf18ea0f70033f2aca9ef661176cb12bc154c22207a4f2480", {}],
            [
                "32cde9f7befca0130e0e14ce0d80800076bb4120096b97cebfe3329d2b0d3044",
                { store: storeOf() },
            ],
        ] as const) {
            const text = JSON.stringify({ ...note, notedAt: Date.now(), ...named });
            writeFileSync(join(directory, `${name}.json`), text);
            const client = daemon(undefined, storeOf());
            expect(isDeletionOpen(client, project)).toBe(true);
            await resendDeletions(client);
            expect(client.asked()).toEqual([["of-an-earlier-build", project]]);
            expect(noteFiles()).toEqual([]);
        }
    });

    it("is sent from the directory it was found in, also where the data home changes meanwhile", async () => {
        await deleteWhileOff("first", "second");
        const answer = Promise.withResolvers<void>();
        const client = daemon(() => answer.promise);
        const round = resendDeletions(client);
        const found = noteFiles();
        process.env.XDG_DATA_HOME = join(project, "moved");
        answer.resolve();
        await round;
        expect(client.deleted()).toEqual(["first", "second"]);
        expect(found.filter((file) => existsSync(file))).toEqual([]);
    });

    it.each([
        ["its file is named by another session", { sessionId: "another" }],
        ["its file is named without its store", { store: "/a.json" }],
        ["its file is named by another root", { projectRoot: "/elsewhere" }],
    ])("is dropped as damaged, with nothing sent, where %s", async (_fault, altered) => {
        await deleteWhileOff("named");
        for (const file of noteFiles()) {
            const note = JSON.parse(readFileSync(file, "utf8"));
            writeFileSync(file, JSON.stringify({ ...note, ...altered }));
        }
        const client = daemon();
        const warned = spyOn(log, "warn");
        try {
            await resendDeletions(client);
            expect(client.deleted()).toEqual([]);
            expect(noteFiles()).toEqual([]);
            expect(warned.mock.calls).toEqual([
                ["a noted deletion of a session is damaged and dropped"],
            ]);
        } finally {
            warned.mockRestore();
        }
    });

    it.each([
        ["is confirmed", undefined],
        ["is given up as another project's", "session_unresolved"],
        ["is given up behind thirty days", "source_retirement_failed"],
    ])("stays where it was noted anew while the older one %s", async (_end, code) => {
        const clock = spyOn(Date, "now").mockReturnValue(Date.now() - 31 * 24 * 60 * 60 * 1_000);
        await deleteWhileOffIn(TOP, "twice");
        clock.mockRestore();
        const answer = Promise.withResolvers<void>();
        const client = daemon(() => answer.promise);
        const round = resendDeletions(client);
        await deleteWhileOffIn(TOP, "twice");
        const newer = noteFiles().map((file) => readFileSync(file, "utf8"));
        if (code) answer.reject(new HostCallError("terminal", code, code));
        else answer.resolve();
        await round;
        expect(client.deleted()).toEqual(["twice"]);
        expect(noteFiles().map((file) => readFileSync(file, "utf8"))).toEqual(newer);
        const next = daemon();
        await resendDeletions(next);
        expect(next.deleted()).toEqual(["twice"]);
        expect(noteFiles()).toEqual([]);
    });

    it("stands for each store where one session is deleted in two, also behind the other one's answer", async () => {
        for (const store of ["/a.json", "/b.json"]) {
            const deletion = deleteDaemonSession(off(store), "twice", project);
            await expect(deletion).rejects.toThrow("off");
        }
        const other = daemon(undefined, "/b.json");
        await resendDeletions(other);
        expect(other.deleted()).toEqual(["twice"]);
        expect(noteFiles()).toHaveLength(1);
        const answer = Promise.withResolvers<void>();
        const second = daemon(() => answer.promise, "/b.json");
        const inSecond = deleteDaemonSession(second, "twice", project);
        // A request that is out to one store holds none up that is for the other.
        const first = daemon(undefined, "/a.json");
        await resendDeletions(first);
        expect(first.deleted()).toEqual(["twice"]);
        answer.resolve();
        await inSecond;
        expect(noteFiles()).toEqual([]);
    });

    it("stays where it was noted anew while the first request is out", async () => {
        const clock = spyOn(Date, "now").mockReturnValue(Date.now() - 1);
        const answer = Promise.withResolvers<void>();
        const first = deleteDaemonSession(
            daemon(() => answer.promise),
            "twice",
            project,
        );
        clock.mockRestore();
        await deleteWhileOffIn(TOP, "twice");
        answer.resolve();
        await first;
        expect(noteFiles()).toHaveLength(1);
    });

    const open = () => [project, "/elsewhere"].map((root) => isDeletionOpen(daemon(), root));

    it("is open for its own project until it is confirmed", async () => {
        expect(open()).toEqual([false, false]);
        await deleteWhileOff("gone");
        expect(open()).toEqual([true, false]);
        // The daemon keeps one queue for a folder, also where a link names it.
        symlinkSync(project, join(project, "link"));
        expect(isDeletionOpen(daemon(), join(project, "link"))).toBe(true);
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
            const deletion = deleteDaemonSession(off("/a.json"), "gone", project);
            await expect(deletion).rejects.toThrow("off");
            const other = daemon(undefined, "/b.json");
            const directory = join(getEidnaraStorageDir(), "deletions");
            for (const [path, mode] of [
                ...noteFiles().map((file) => [file, 0] as const),
                [directory, 0],
                // It can be listed, and none of its files looked up.
                [directory, 0o400],
                [getEidnaraStorageDir(), 0],
            ] as const) {
                chmodSync(path, mode);
                try {
                    expect(open()).toEqual([true, true]);
                    expect(isDeletionOpen(other, "/elsewhere")).toBe(true);
                } finally {
                    chmodSync(path, 0o700);
                }
            }
        },
    );

    it.if(process.getuid?.() !== 0)(
        "stays where it cannot be removed, and holds up neither the round nor the answer to an opening",
        async () => {
            await deleteWhileOff("first", "second");
            const directory = join(getEidnaraStorageDir(), "deletions");
            writeFileSync(join(directory, "damaged.json"), "{");
            chmodSync(directory, 0o500);
            try {
                const client = daemon();
                await resendDeletions(client);
                expect(client.deleted()).toEqual(["first", "second"]);
                expect(open()).toEqual([true, true]);
            } finally {
                chmodSync(directory, 0o700);
            }
            expect(noteFiles()).toHaveLength(3);
        },
    );

    it("is open for no project where a file stands in the way of the notes", () => {
        const storage = getEidnaraStorageDir();
        mkdirSync(join(storage, ".."), { recursive: true });
        writeFileSync(storage, "");
        expect(open()).toEqual([false, false]);
    });

    it("is open while the round that sends it is still out", async () => {
        await deleteWhileOff("gone");
        const answer = Promise.withResolvers<void>();
        await resendDeletions(
            daemon(() => answer.promise),
            0,
        );
        expect(isDeletionOpen(daemon(), project)).toBe(true);
        answer.resolve();
        await resendDeletions(daemon());
        expect(isDeletionOpen(daemon(), project)).toBe(false);
    });
});

/** A bound that no test lives to see. */
const NEVER_MS = 600_000;

describe("the wait of an instance's end for its deletions", () => {
    it("lasts until each that its client has under way is over, also one that is sent again and one that fails", async () => {
        await deleteWhileOff("noted");
        const answers = new Map<string, PromiseWithResolvers<void>>();
        const client = daemon((sessionId) => {
            const answer = Promise.withResolvers<void>();
            answers.set(sessionId, answer);
            return answer.promise;
        });
        void resendDeletions(client);
        const failing = deleteDaemonSession(client, "failing", project);
        let isOver = false;
        const wait = settleDeletions(client, NEVER_MS).then((over) => {
            isOver = over;
        });
        answers.get("failing")?.reject(new Error("the daemon is off"));
        await expect(failing).rejects.toThrow("off");
        await Bun.sleep(0);
        // The one that is sent again holds the wait alone.
        expect(isOver).toBe(false);
        answers.get("noted")?.resolve();
        await wait;
        expect(isOver).toBe(true);
        expect(client.deleted()).toEqual(["noted", "failing"]);
        const left = noteFiles().map((file) => JSON.parse(readFileSync(file, "utf8")).sessionId);
        expect(left).toEqual(["failing"]);
    });

    // Rejects a wait for the requests that are out at that instant alone: the one to a session's second root goes out behind
    // the answer to the first, and an instance that ends between the two would cut it.
    it("waits for the request to a session's second root too, which goes out behind a first that is refused", async () => {
        const roots = [join(project, "below"), project];
        const answered: string[] = [];
        const deleteSession = async (_id: string, root: string) => {
            await Bun.sleep(1);
            answered.push(root);
            if (root === roots[0])
                throw new HostCallError("terminal", "another root", "session_unresolved");
        };
        const client = { deleteSession };
        const first = deleteDaemonSession(client, "gone", roots[0] ?? "");
        const second = deleteDaemonSession(client, "gone", roots[1] ?? "", first);
        first.catch(() => undefined);
        expect([await settleDeletions(client, NEVER_MS), answered]).toEqual([true, roots]);
        await second;
    });

    it("lasts no longer than its bound where the daemon never answers, and leaves the note", async () => {
        const answer = Promise.withResolvers<void>();
        const client = daemon(() => answer.promise);
        const deletion = deleteDaemonSession(client, "unanswered", project);
        expect(await settleDeletions(client, 20)).toBe(false);
        expect(client.deleted()).toEqual(["unanswered"]);
        expect(noteFiles()).toHaveLength(1);
        answer.resolve();
        await deletion;
    });

    it("is over at once and sends nothing where its client has none under way, beside a note and another client's", async () => {
        await deleteWhileOff("of an earlier process");
        const answer = Promise.withResolvers<void>();
        const others = deleteDaemonSession(
            daemon(() => answer.promise),
            "of another client",
            project,
        );
        const client = daemon();
        expect(await settleDeletions(client, NEVER_MS)).toBe(false);
        expect(client.deleted()).toEqual([]);
        expect(noteFiles()).toHaveLength(2);
        answer.resolve();
        await others;
        expect(await settleDeletions(client, NEVER_MS)).toBe(true);
    });

    it("lasts for a deletion whose session another client has deleted meanwhile", async () => {
        const answer = Promise.withResolvers<void>();
        const client = daemon(() => answer.promise);
        const own = deleteDaemonSession(client, "twice", project);
        await deleteDaemonSession(daemon(), "twice", project);
        let isOver = false;
        const wait = settleDeletions(client, NEVER_MS).then(() => {
            isOver = true;
        });
        await Bun.sleep(0);
        expect(isOver).toBe(false);
        answer.resolve();
        await Promise.all([own, wait]);
    });
});
