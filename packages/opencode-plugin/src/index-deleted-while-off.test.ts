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
import * as rpcServer from "./shared/rpc-server";
import * as plugin from "./testing/plugin-server";

const client = {
    config: { providers: async () => ({ data: { providers: [{ id: "made", models: {} }] } }) },
    session: { list: async () => [], messages: async () => ({ data: [] }) },
};
const DCP = { plugin: ["@tarquinen/opencode-dcp"] };
/** OpenCode deletes a subagent's session with its parent's, and reports each. */
const DELETED = [{ id: "ses_gone" }, { id: "ses_child", parentID: "ses_gone" }];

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
    /** The directory of the daemon's store under the data root `root`, where the release lays it. */
    const layStore = (root: string) =>
        fs.mkdirSync(at(root, "eidnara/context"), { recursive: true });
    const configure = (user: object, project?: object) => {
        fs.writeFileSync(at("config", "eidnara", "eidnara.jsonc"), JSON.stringify(user));
        if (project) fs.writeFileSync(at("checkout", "opencode.json"), JSON.stringify(project));
        else fs.rmSync(at("checkout", "opencode.json"), { force: true });
    };
    /** Loads the plugin for the checkout, hands it the deletions and ends it. */
    async function hear(): Promise<void> {
        const hooks = await (await plugin.freshPluginServer())({
            directory: at("checkout"),
            client,
        });
        for (const session of DELETED) {
            const properties = { info: { ...session, directory: folder() } };
            const event = { type: "session.deleted", properties };
            await (hooks.event as (input: unknown) => Promise<void>)({ event });
        }
        await plugin.disposeInstance(hooks, at("checkout"));
    }
    /** What is noted under the data home, each with its file's name and without its time; none is left behind. */
    function takeNotes(): Record<string, unknown>[] {
        const directory = at("data", "eidnara", "context", "deletions");
        const names = fs.existsSync(directory) ? fs.readdirSync(directory).sort() : [];
        const read = (name: string) => JSON.parse(fs.readFileSync(join(directory, name), "utf8"));
        const notes = names.map((name) => ({ ...read(name), name, notedAt: 0 }));
        fs.rmSync(directory, { recursive: true, force: true });
        return notes;
    }

    beforeEach(() => {
        home = fs.realpathSync(fs.mkdtempSync(join(tmpdir(), "eidnara-deleted-off-")));
        for (const made of [at("config", "eidnara"), at("checkout", ".git"), folder()])
            fs.mkdirSync(made, { recursive: true });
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

    // Rejects a plugin that hears of no deletion while it is off by either cause, one that notes the root of its launch
    // directory alone, the user's own session alone or another store than its configuration names, and one that asks
    // or starts a daemon for it.
    test.each<[string, object, object | undefined]>([
        ["the user's file", {}, undefined],
        ["a conflict that it found at its start", {}, DCP],
        ["the user's file, for the daemon that it names", { host: true }, undefined],
    ])("is noted as with Eidnara on, and no daemon is asked: off by %s", async (_, its, conflict) => {
        const user = "host" in its ? named() : {};
        layStore("host" in its ? "other" : "data");
        configure(conflict ? user : { ...user, enabled: false }, conflict);
        await hear();
        expect(spies.map((spy) => spy.mock.calls.length)).toEqual([0, 0, 0]);
        const noted = takeNotes();
        const store = "host" in its ? file() : "managed-default";
        const roots = [folder(), at("checkout")];
        const own = DELETED.flatMap(({ id }) => roots.map((root) => `${id} ${root} ${store}`));
        const said = noted.map((note) => `${note.sessionId} ${note.projectRoot} ${note.store}`);
        expect(said.sort()).toEqual(own.sort());
        // The plugin with Eidnara on, whose daemon does not answer, leaves the same notes under the same names.
        configure(user);
        await hear();
        expect(spies[0]?.mock.calls.length).toBeGreaterThan(0);
        expect(takeNotes()).toEqual(noted);
    });

    // Rejects a plugin that notes wherever it is loaded, one that looks for the store in the data home alone, and one
    // that notes in a home directory which is no project, where Eidnara has no hook when it is on.
    test.each([
        ["no store stands in the data home", [], {}, false],
        ["none stands beside the connection file that it names", ["data"], { host: true }, false],
        ["its directory is no project", ["data"], {}, true],
    ])("writes no file and makes no directory where %s", async (_, laid, its, isHome) => {
        for (const root of laid) layStore(root);
        configure({ enabled: false, ...("host" in its ? named() : {}) });
        if (isHome) identity.__setProjectIdentityTestHooks({ homeDirectory: () => at("checkout") });
        const tree = () => fs.readdirSync(home, { recursive: true }).sort();
        const before = tree();
        await hear();
        expect(tree()).toEqual(before);
    });
});
