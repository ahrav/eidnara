/**
 * A session that is deleted in OpenCode while the plugin is loaded and off (#2384): its event hook notes the deletion as a
 * plugin with Eidnara on does whose daemon does not answer, and asks no daemon. Each test loads the plugin anew.
 */
import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as identity from "./features/context/project-identity";
import { HostModuleTransport } from "./hooks/context/module-transport";
import { getDataDir } from "./shared/data-path";
import { defaultConnectionFilePath } from "./shared/host-lifecycle/paths";
import * as logger from "./shared/logger";
import * as rpcServer from "./shared/rpc-server";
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
    /** A directory that a daemon leaves: its store's under `data`, or that of its connection file under `other`. */
    const lay = (path: string) => fs.mkdirSync(at(path), { recursive: true });
    const configure = (user: object, project?: object) => {
        fs.writeFileSync(at("config", "eidnara", "eidnara.jsonc"), JSON.stringify(user));
        if (project) fs.writeFileSync(at("checkout", "opencode.json"), JSON.stringify(project));
        else fs.rmSync(at("checkout", "opencode.json"), { force: true });
    };
    /** Loads the plugin for `directory`, hands it a session of `lies` that is made and changed, then the deletions of
     * two there, and ends it. */
    async function hear(directory = at("checkout"), lies = folder()): Promise<void> {
        const hooks = await (await plugin.freshPluginServer())({ directory, client });
        const send = hooks.event as (input: unknown) => Promise<void>;
        const record = (session: object) => ({ info: { ...session, directory: lies } });
        for (const type of ["session.created", "session.updated"])
            await send({ event: { type, properties: record({ id: "ses_kept" }) } });
        for (const session of DELETED)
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
    // only made or changed, the root of its launch directory alone, the user's own session alone or another store than
    // its configuration names, one that takes the store's directory alone for a sign of a named daemon, one that
    // leaves a home directory out which the user's file allows, and one that asks or starts a daemon for it.
    test.each<[string, string, { host?: true; home?: true; conflict?: true }]>([
        ["the user's file", STORE, {}],
        ["a conflict that it found at its start", STORE, { conflict: true }],
        ["the user's file, for the daemon that it names", "other/eidnara/run", { host: true }],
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

    // Rejects a plugin that notes wherever it is loaded, one that looks for the store in the data home alone, and one
    // that notes a home directory's session in that home's instance where the home is no project.
    test.each([
        ["no store stands in the data home", [], {}, false],
        ["none stands beside the connection file that it names", ["data"], { host: true }, false],
        ["its directory and the session's lie in a home that is no project", ["data"], {}, true],
    ])("writes no file, makes no directory and asks no daemon where %s", async (_, laid, its, isHome) => {
        for (const root of laid) lay(`${root}/eidnara/context`);
        configure({ enabled: false, ...("host" in its ? named() : {}) });
        if (isHome) identity.__setProjectIdentityTestHooks({ homeDirectory: () => at("checkout") });
        const tree = () => fs.readdirSync(home, { recursive: true }).sort();
        const before = tree();
        await hear();
        expect(tree()).toEqual(before);
        expect(asked()).toEqual([0, 0, 0]);
    });

    // Rejects a guard that goes by the launch directory alone, and a plugin with Eidnara on that hears nothing where it
    // has no hook: Eidnara keeps a checkout's session wherever it is deleted.
    test.each([
        ["off", { enabled: false }],
        ["on", {}],
    ])("is noted from an instance in a home directory that is no project, for a session of a checkout, with Eidnara %s", async (_, user) => {
        for (const made of ["home", STORE]) lay(made);
        identity.__setProjectIdentityTestHooks({ homeDirectory: () => at("home") });
        configure(user);
        await hear(at("home"));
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

    // Rejects a look that takes a refused lookup for a store that is absent. Root passes every lookup, so it cannot run it.
    test.skipIf(isRoot)("is noted where the look for a named store is refused", async () => {
        lay("other/eidnara/run");
        configure({ enabled: false, ...named() });
        fs.chmodSync(at("other"), 0);
        await hear().finally(() => fs.chmodSync(at("other"), 0o700));
        expect(said(takeNotes())).toEqual(own(file()));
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

    // Rejects a line of the log that says of a lost deletion that it is sent. Root passes every lookup, so it cannot run it.
    test.skipIf(isRoot)("says that a deletion is lost whose note cannot be written", async () => {
        lay(STORE);
        configure({ enabled: false });
        const warned = spyOn(logger.sessionLog, "warn");
        fs.chmodSync(at(STORE), 0o500);
        await hear().finally(() => fs.chmodSync(at(STORE), 0o700));
        const lines = warned.mock.calls.map(([session, words]) => `${session}: ${words}`);
        warned.mockRestore();
        expect([takeNotes(), asked()]).toEqual([[], [0, 0, 0]]);
        expect(lines.filter((line) => line.includes("lost")).length).toBe(own("").length);
        expect(lines.filter((line) => line.includes("sent"))).toEqual([]);
    });

    // Rejects a second deletion of a session that leaves its older note at another root with its old date, which a
    // refusal of thirty days gives up by.
    test("dates the older note of a session anew where it is deleted again in another directory", async () => {
        for (const made of [STORE, "elsewhere"]) lay(made);
        configure({ enabled: false });
        await hear(at("checkout"), at("checkout"));
        const notes = at(STORE, "deletions");
        const read = (name: string) => JSON.parse(fs.readFileSync(join(notes, name), "utf8"));
        for (const name of fs.readdirSync(notes))
            fs.writeFileSync(join(notes, name), JSON.stringify({ ...read(name), notedAt: 1 }));
        await hear(at("checkout"), at("elsewhere"));
        const dated = fs.readdirSync(notes).map((name) => read(name).notedAt > 1);
        expect(dated).toEqual([true, true, true, true]);
    });
});
