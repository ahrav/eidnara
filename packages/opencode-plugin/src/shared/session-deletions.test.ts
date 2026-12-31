import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import {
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
import { join } from "node:path";
import { EidnaraConfigSchema } from "../config/schema/eidnara";
import { createHostModuleClient } from "../hooks/context/module-transport";
import { getEidnaraStorageDir } from "./data-path";
import { HostCallError } from "./host-client/errors";
import { resolveLifecycleDataRoot } from "./host-lifecycle/paths";
import { log, sessionLog } from "./logger";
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

/** A daemon of `store` that answers a deletion by `answer`, and the calls that reached it. */
function daemon(
    answer: (sessionId: string) => Promise<void> = async () => undefined,
    store?: string,
) {
    const deleteSession = mock((sessionId: string, _projectRoot: string) => answer(sessionId));
    const closeSession = mock((_sessionId: string) => undefined);
    const deleted = () => deleteSession.mock.calls.map(([sessionId]) => sessionId);
    return { deleteSession, closeSession, store, deleted };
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
        expect(client.deleteSession.mock.calls).toEqual([["gone", project]]);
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
        const [a, b] = [storeOf(), storeOf("/another/connection.json")];
        for (const [store, sessionId] of [
            [a, "of a"],
            [undefined, "of none"],
            [b, "of b"],
        ] as const) {
            const deletion = deleteDaemonSession(off(store), sessionId, project);
            await expect(deletion).rejects.toThrow("off");
        }
        const named = noteFiles().map((file) => JSON.parse(readFileSync(file, "utf8")).store);
        expect(named.sort()).toEqual(["/another/connection.json", "managed-default", undefined]);
        // A round that ends at the note it passes over would send none of the others.
        for (const file of noteFiles())
            if (readFileSync(file, "utf8").includes("of a")) utimesSync(file, 0, 0);
        const clients = [a, b, undefined, "of no note"].map((store) => daemon(undefined, store));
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
        const [own, other] = ["/a.json", "/b.json"].map((file) => daemon(undefined, storeOf(file)));
        await expect(deleteDaemonSession(off(storeOf("/a.json")), "gone", project)).rejects.toThrow(
            "off",
        );
        expect(isDeletionOpen(own, project)).toBe(true);
        expect(isDeletionOpen(own, "/elsewhere")).toBe(false);
        expect(isDeletionOpen(other, project)).toBe(false);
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
            expect(client.deleteSession.mock.calls).toEqual([["of-an-earlier-build", project]]);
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
