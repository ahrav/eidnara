/**
 * A session that is deleted in OpenCode while the plugin is loaded and off (#2384): its event hook notes the deletion as a
 * plugin with Eidnara on does whose daemon does not answer, and asks no daemon. Each test loads the plugin anew.
 */
import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as identity from "./features/context/project-identity";
import { HostModuleTransport } from "./hooks/context/module-transport";
import { getDataDir } from "./shared/data-path";
import { defaultConnectionFilePath } from "./shared/host-lifecycle/paths";
import * as logger from "./shared/logger";
import * as rpcServer from "./shared/rpc-server";
import { noteSessionRoot } from "./shared/session-deletions";
import * as plugin from "./testing/plugin-server";

const client = {
    config: { providers: async () => ({ data: { providers: [{ id: "made", models: {} }] } }) },
    session: { list: async () => [], messages: async () => ({ data: [] }) },
};
const DCP = { plugin: ["@tarquinen/opencode-dcp"] };
/** OpenCode deletes a subagent's session with its parent's, and reports each. */
const DELETED = [{ id: "ses_gone" }, { id: "ses_child", parentID: "ses_gone" }];
const isRoot = process.getuid?.() === 0;
const STORE = "data/eidnara/context";
const digestOf = (words: string) => createHash("sha256").update(words).digest("hex");

describe("a session deleted in OpenCode while the plugin is off", () => {
    let home = "";
    let restoreEnv: () => void;
    let spies: ReturnType<typeof spyOn>[];
    const at = (...path: string[]) => join(home, ...path);
    /** The sessions' directory lies below its checkout's root, so a deletion is asked for at both. */
    const folder = () => at("checkout", "services", "api");
    /** The connection file of a daemon whose data root is `other`, and the user's file that names it. */
    const file = () => at("other", "eidnara", "run", "connection.json");
    const named = () => ({ host: { connection_file: file() } });
    /** A directory that a daemon leaves under `data`: its store's, or that of its connection file. */
    const lay = (path: string) => fs.mkdirSync(at(path), { recursive: true });
    const configure = (user: object, project?: object) => {
        fs.writeFileSync(at("config", "eidnara", "eidnara.jsonc"), JSON.stringify(user));
        if (project) fs.writeFileSync(at("checkout", "opencode.json"), JSON.stringify(project));
        else fs.rmSync(at("checkout", "opencode.json"), { force: true });
    };
    /** Loads the plugin for `directory`, hands it a session of `lies` that is made and changed, then the deletions of
     * two there and one that names no session, and ends it. */
    async function hear(directory = at("checkout"), lies = folder()): Promise<void> {
        const hooks = await (await plugin.freshPluginServer())({ directory, client });
        const send = hooks.event as (input: unknown) => Promise<void>;
        const record = (session: object) => ({ info: { ...session, directory: lies } });
        for (const type of ["session.created", "session.updated"])
            await send({ event: { type, properties: record({ id: "ses_kept" }) } });
        for (const session of [...DELETED, { id: "" }])
            await send({ event: { type: "session.deleted", properties: record(session) } });
        await plugin.disposeInstance(hooks, directory);
    }
    /** What is noted under the data home, each with its file's name and without its time; none is left behind. */
    function takeNotes(): Record<string, unknown>[] {
        const directory = at(STORE, "deletions");
        const names = fs.existsSync(directory) ? fs.readdirSync(directory).sort() : [];
        const read = (name: string) => JSON.parse(fs.readFileSync(join(directory, name), "utf8"));
        const notes = names.map((name) => ({ ...read(name), name, notedAt: 0 }));
        fs.rmSync(directory, { recursive: true, force: true });
        return notes;
    }
    /** The notes of both deleted sessions at the folder and at its checkout's root, for `store`. */
    const own = (store: string) =>
        DELETED.flatMap(({ id }) =>
            [folder(), at("checkout")].map((root) => `${id} ${root} ${store}`),
        ).sort();
    const said = (notes: Record<string, unknown>[]) =>
        notes.map((note) => `${note.sessionId} ${note.projectRoot} ${note.store}`).sort();
    const asked = () => spies.map((spy) => spy.mock.calls.length);

    beforeEach(() => {
        home = fs.realpathSync(fs.mkdtempSync(join(tmpdir(), "eidnara-deleted-off-")));
        for (const made of ["config/eidnara", "checkout/.git", "checkout/services/api"]) lay(made);
        restoreEnv = plugin.isolateEnv(plugin.HOST_CONFIG_ENV);
        process.env.XDG_CONFIG_HOME = at("config");
        process.env.XDG_DATA_HOME = at("data");
        const off = new Error("the daemon is off");
        spies = [
            spyOn(HostModuleTransport.prototype, "deleteSession").mockRejectedValue(off),
            spyOn(HostModuleTransport.prototype, "call").mockRejectedValue(off),
            spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockResolvedValue(undefined),
        ];
    });

    afterEach(() => {
        for (const spy of spies) spy.mockRestore();
        identity.__setProjectIdentityTestHooks({});
        restoreEnv();
        fs.rmSync(home, { recursive: true, force: true });
    });

    // Rejects a plugin that hears of no deletion while it is off by either cause, one that notes a session which is
    // only made or changed or an event that names none, the root of its launch directory alone, the user's own session
    // alone or another store than its configuration names, one that takes the default store's directory alone for its
    // sign, one that looks on the disk for a store which the user's file names, one that leaves a home directory out
    // which the user's file allows, and one that asks or starts a daemon for it.
    test.each<[string, string, { host?: true; home?: true; conflict?: true }]>([
        ["the user's file", STORE, {}],
        ["a conflict that it found at its start", "data/eidnara/run", { conflict: true }],
        ["the user's file, for a named daemon of which nothing stands", "", { host: true }],
        ["the user's file, in a home directory that it allows", STORE, { home: true }],
    ])("is noted as with Eidnara on, and no daemon is asked: off by %s", async (_, laid, its) => {
        const user = { ...(its.host && named()), ...(its.home && { allow_home_project: true }) };
        if (its.home)
            identity.__setProjectIdentityTestHooks({ homeDirectory: () => at("checkout") });
        lay(laid);
        configure(its.conflict ? user : { ...user, enabled: false }, its.conflict && DCP);
        await hear();
        expect(asked()).toEqual([0, 0, 0]);
        const noted = takeNotes();
        expect(said(noted)).toEqual(own(its.host ? file() : "managed-default"));
        // The plugin with Eidnara on, whose daemon does not answer, leaves the same notes under the same names.
        configure(user);
        await hear();
        expect(spies[0]?.mock.calls.length).toBeGreaterThan(0);
        expect(takeNotes()).toEqual(noted);
    });

    // Rejects a plugin that notes wherever it is loaded, and one that takes a data root which is refused for a store
    // that stands.
    test.each([
        ["no store stands in the data home", false],
        ["none stands under a data root that is refused", true],
    ])("writes no file, makes no directory and asks no daemon where %s", async (_, isRefused) => {
        configure({ enabled: false });
        if (isRefused) process.env.XDG_DATA_HOME = `${at("data")}/up/..`;
        expect(defaultConnectionFilePath(getDataDir) === null).toBe(isRefused);
        const tree = () => fs.readdirSync(home, { recursive: true }).sort();
        const before = tree();
        await hear();
        expect(tree()).toEqual(before);
        expect(asked()).toEqual([0, 0, 0]);
    });

    // Rejects a guard that goes by the launch directory alone, a plugin with Eidnara on that hears nothing where it has
    // no hook, and a guard or roots that go by what the user's file says of the home today: Eidnara keeps a checkout's
    // session wherever it is deleted, and can have stored a home's under the home's root while the file allowed it.
    test.each([
        ["off, from a home that is no project", { enabled: false }, "home"],
        ["on, from a home that is no project", {}, "home"],
        ["off, in a home that is a checkout and is not allowed", { enabled: false }, "checkout"],
        ["on, in a home that is a checkout and is not allowed", {}, "checkout"],
    ])("is noted at its folder and at its checkout's root with Eidnara %s", async (_, user, homeAt) => {
        for (const made of ["home", STORE]) lay(made);
        identity.__setProjectIdentityTestHooks({ homeDirectory: () => at(homeAt) });
        configure(user);
        await hear(at(homeAt));
        expect([said(takeNotes()), asked()]).toEqual([own("managed-default"), [0, 0, 0]]);
    });

    // Rejects a guard that goes by the session's directory alone: a checkout's instance asks for a home's session with
    // Eidnara on as well.
    test("is noted from a checkout's instance for a session of a home directory that is no project", async () => {
        for (const made of ["home", STORE]) lay(made);
        identity.__setProjectIdentityTestHooks({ homeDirectory: () => at("home") });
        configure({ enabled: false });
        await hear(at("checkout"), at("home"));
        expect(takeNotes().map((note) => note.projectRoot)).toEqual([at("home"), at("home")]);
    });

    // Rejects a look that finds no store where the data root is refused and names no connection file.
    test("is noted in the notes' own directory where the data root is refused", async () => {
        lay(STORE);
        process.env.XDG_DATA_HOME = `${at("data")}/up/..`;
        configure({ enabled: false });
        expect(defaultConnectionFilePath(getDataDir)).toBeNull();
        await hear();
        expect(said(takeNotes())).toEqual(own("managed-default"));
    });

    // Rejects a look that takes a refused lookup for a store that is absent, and a line of the log that says of a lost
    // deletion that it is sent. Root passes every lookup, so it cannot run it.
    test.skipIf(isRoot)("says that a deletion is lost whose note cannot be written", async () => {
        lay(STORE);
        configure({ enabled: false });
        const warned = spyOn(logger.sessionLog, "warn");
        fs.chmodSync(at("data"), 0);
        await hear().finally(() => fs.chmodSync(at("data"), 0o700));
        const lines = warned.mock.calls.map(([session, words]) => `${session}: ${words}`);
        warned.mockRestore();
        expect([takeNotes(), asked()]).toEqual([[], [0, 0, 0]]);
        expect(lines.filter((line) => line.includes("lost")).length).toBe(own("").length);
        expect(lines.filter((line) => line.includes("sent"))).toEqual([]);
    });

    // Rejects a plugin that is off and goes by what the folders show alone: nobody hears of the deletion again.
    test("is noted at the root that it went by in an earlier process as well", async () => {
        lay(STORE);
        noteSessionRoot("ses_gone", at("earlier"));
        configure({ enabled: false });
        await hear();
        const noted = said(takeNotes());
        expect(noted).toEqual(
            [...own("managed-default"), `ses_gone ${at("earlier")} managed-default`].sort(),
        );
    });

    // Rejects a plugin that reads the notes while it asks no daemon: the reader removes what it takes for a damaged
    // note, and a file that is none of Eidnara's can stand there. Rejects as well one that removes such a file among the
    // notes of the session's roots, which it does read.
    test.each([
        ["among the notes", "deletions/hers.json"],
        ["in the place of their directory", "deletions"],
        ["among the notes of a session's roots", `session-roots/${digestOf("ses_gone")}-hers`],
    ])("leaves a file of hers %s as it is", async (_, path) => {
        lay(join(STORE, path, ".."));
        fs.writeFileSync(at(STORE, path), "hers");
        configure({ enabled: false });
        await hear();
        expect([fs.readFileSync(at(STORE, path), "utf8"), asked()]).toEqual(["hers", [0, 0, 0]]);
    });
});
