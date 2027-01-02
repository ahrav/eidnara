/** Who folds where OpenCode, or another plugin in it, compacts as well (#1324). Each test loads the plugin anew. */
import { afterEach, beforeEach, expect, mock, spyOn, test } from "bun:test";
import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { __setProjectIdentityTestHooks } from "./features/context/project-identity";
import * as transport from "./hooks/context/module-transport";
import * as passes from "./hooks/context/opencode-transform-adapter";
import type { RouteAnswer } from "./shared/host-client";
import { MAX_NOTICE_WORDS, wordsIn } from "./shared/notice-limit";
import * as rpcServer from "./shared/rpc-server";
import * as plugin from "./testing/plugin-server";
import { noNoticeWaits } from "./testing/turn-clock";

type Handed = { compaction?: { auto?: boolean; prune?: boolean }; plugin?: string[] };
type Hook = (...args: unknown[]) => Promise<void>;
const CHAIN = { history_summarizer: { model: "anthropic/claude-haiku-4-5" } };
const ON = { compaction: { auto: true } };
const PRUNES = { compaction: { prune: true } };
const DCP = { plugin: ["@tarquinen/opencode-dcp"] };
const KEPT = ["eidnara_memory", "eidnara_note", "eidnara_search"];

let home = "";
let restore: () => void;
const at = (...path: string[]) => join(home, ...path);

beforeEach(() => {
    home = fs.realpathSync(fs.mkdtempSync(join(tmpdir(), "eidnara-conflict-")));
    for (const made of ["config/eidnara", "work/.git"]) fs.mkdirSync(at(made), { recursive: true });
    restore = plugin.isolateEnv(plugin.HOST_CONFIG_ENV);
    process.env.XDG_CONFIG_HOME = at("config");
    process.env.XDG_DATA_HOME = at("data");
    noNoticeWaits();
    spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockResolvedValue();
});

afterEach(() => {
    mock.restore();
    restore();
    __setProjectIdentityTestHooks({});
    fs.rmSync(home, { recursive: true, force: true });
});

/** Starts the plugin over `file`, OpenCode's own, hands its hook what OpenCode then says, and types two messages. */
async function start(
    server: plugin.PluginServer,
    user: object,
    file: object,
    says = file,
    behind = {},
) {
    fs.writeFileSync(at("config", "eidnara", "eidnara.jsonc"), JSON.stringify(user));
    fs.writeFileSync(at("work", "opencode.json"), JSON.stringify(file));
    const made = spyOn(transport, "createHostModuleClient");
    const begun = spyOn(passes, "createRustModeTransform");
    const showToast = mock(async (_: { body: { message: string } }) => ({ data: true }));
    const providers = async () => ({ data: { providers: [] } });
    const client = { config: { providers }, session: {}, tui: { showToast } };
    const hooks = await server({ directory: at("work"), client });
    const config = structuredClone(says) as Handed;
    await (hooks.config as Hook)(config);
    Object.assign(config, behind);
    const event = (type: string, properties: object) =>
        void (hooks.event as Hook)({ event: { type, properties } });
    const turn = (sessionID: string, type = "busy") =>
        event("session.status", { sessionID, status: { type } });
    turn("ses_a");
    for (const sessionID of ["ses_a", "ses_b"])
        await (hooks["chat.message"] as Hook)({ sessionID }, { parts: [] });
    await Bun.sleep(0);
    const [, heard, , harnessCompacts] = made.mock.calls[0] ?? [];
    const answer = (given: RouteAnswer, addresses?: object) => heard?.(given, undefined, addresses);
    const transform = begun.mock.results[0]?.value;
    const { compactionOff, reduceOff } = begun.mock.calls[0]?.[0] ?? {};
    for (const spy of [made, begun]) spy.mockRestore();
    await plugin.disposeInstance(hooks, at("work"));
    const tools = Object.keys(hooks.tool as object).sort();
    const told = showToast.mock.calls.map(([{ body }]) => body.message);
    const states = [harnessCompacts?.(), compactionOff, reduceOff];
    return {
        ...{ left: config.compaction, states, tools, told, compacts: harnessCompacts },
        ...{ hooks, answer, turn, event, transform },
    };
}

const AUTO = /^OpenCode auto-compaction is enabled \(compaction\.auto=true\)\. So Eidnara makes no/;
const SETUP = "run `eidnara setup --harness opencode`, answer its questions on conflicts with yes";
const KEEP = "set compaction.enabled to false in eidnara.jsonc";

// Rejects a conflict that takes more than the folds, two compactions over one session, one that nobody makes by itself
// and nobody is told of, a default taken for her word, her word overruled, and a start whose files have the last word.
test.each<[string, Handed, Handed, RegExp | undefined, (string | undefined)?]>([
    ["it is written on", ON, ON, AUTO, SETUP],
    ["a layer that the start does not read has it on", {}, ON, AUTO, "where it is set"],
    ["its pruning is on", PRUNES, PRUNES, /^OpenCode prune is/],
    ["opencode-dcp is loaded", DCP, DCP, /^opencode-dcp plugin is installed/],
    ["a layer that the start does not read loads opencode-dcp", {}, DCP, /^opencode-dcp plugin is/],
    ["nobody wrote a word on it", {}, {}, undefined],
    ["OpenCode goes by another file", ON, { compaction: { auto: false } }, undefined],
])("OpenCode's compaction where %s", async (_, file, says, cause, way = SETUP) => {
    const server = await plugin.freshPluginServer();
    const { left, states, tools, told } = await start(server, CHAIN, file, says);
    expect(states).toEqual(Array(3).fill(cause !== undefined));
    expect(left).toEqual(says.compaction ?? (cause ? undefined : { auto: false }));
    expect(tools).toEqual(cause ? KEPT : [...KEPT, "eidnara_reduce"].sort());
    expect(told).toHaveLength(cause ? 1 : 0);
    if (cause === undefined) return;
    expect(told[0]).toMatch(cause);
    for (const words of [way, KEEP]) expect(told[0]).toContain(words);
    expect(wordsIn(String(told[0]))).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
    // Once a process, also in the next directory's instance.
    expect((await start(server, CHAIN, file, says)).told).toEqual([]);
});

// Rejects a session that nobody compacts, and one that both do. OpenCode asks within a turn and does not say whose.
test("OpenCode's compaction is off within the turns of the sessions that Eidnara summarizes, and in no others", async () => {
    const begun = await start(await plugin.freshPluginServer(), CHAIN, {});
    const { left, hooks, answer, turn, event, transform } = begun;
    const call = { tool: "task", sessionID: "ses_a", callID: "c" };
    const task = (status: string) =>
        event("message.part.updated", { part: { ...call, state: { status } } });
    expect(left?.auto).toBe(false);
    event("session.created", { info: { id: "ses_child", parentID: "ses_a" } });
    turn("ses_child");
    expect(left?.auto).toBe(false);
    task("running");
    expect(left?.auto).toBeUndefined();
    task("error");
    turn("ses_child", "idle");
    expect(left?.auto).toBe(false);
    // What the session's last pass said: OpenCode has its folds, or the user's file lets Eidnara make none.
    const state = spyOn(transform, "getState");
    for (const said of [{ nativeAuthority: true }, { isUnfoldedByFile: true }]) {
        state.mockReturnValue(said);
        expect(left?.auto).toBeUndefined();
    }
    state.mockReturnValue({});
    // The daemon refuses the summarizer's key. While OpenCode has not said its addresses, another answer follows.
    const differs = { credentialDifferences: { anthropic: "differs" } } as const;
    answer(differs);
    expect(left?.auto).toBe(false);
    answer(differs, {});
    expect(left?.auto).toBeUndefined();
    answer({ credentialDifferences: {} }, {});
    expect(left?.auto).toBe(false);
    // No daemon has served the session yet, or it has lost one that had folded it.
    const outcome = { kind: "declined", servedLastApplied: false };
    spyOn(transform, "run").mockResolvedValue(outcome);
    const messages = [{ info: { id: "m", role: "user", sessionID: "ses_a" }, parts: [] }];
    await (hooks["experimental.chat.messages.transform"] as Hook)({}, { messages });
    for (const hasFolded of [false, true]) {
        state.mockReturnValue({ hasFolded });
        expect(left?.auto).toBe(hasFolded ? false : undefined);
    }
    turn("ses_a", "idle");
    expect(left?.auto).toBeUndefined();
});

// Rejects a `config` hook behind Eidnara's that ends in an error, and two compactions where it turns OpenCode's on.
test("a plugin behind Eidnara can set OpenCode's compaction, and is then the one who wrote it", async () => {
    const server = await plugin.freshPluginServer();
    const { left, compacts } = await start(server, CHAIN, {});
    for (const auto of [true, false]) {
        Object.assign(left ?? {}, { auto });
        expect([left?.auto, compacts?.()]).toEqual([auto, auto]);
    }
    for (const compaction of [{ auto: true }, {}, { auto: false }]) {
        const { compacts } = await start(server, CHAIN, {}, {}, { compaction });
        expect(compacts?.()).toBe(compaction.auto !== false);
    }
});

// Rejects a plugin that takes OpenCode's compaction away where it folds nothing itself.
test.each<[string, object, boolean]>([
    ["no summarizer is named", {}, true],
    ["Eidnara's compaction is off", { ...CHAIN, compaction: { enabled: false } }, true],
    ["Eidnara is off", { ...CHAIN, enabled: false }, false],
    ["the directory is a home that is no project", CHAIN, false],
])("OpenCode's compaction stays as it is, and nothing is told of it, where %s", async (name, user, route) => {
    if (name.includes("home")) __setProjectIdentityTestHooks({ homeDirectory: () => at("work") });
    for (const file of [{}, DCP]) {
        const { left, told, states } = await start(await plugin.freshPluginServer(), user, file);
        expect([left, told.join().includes("makes no summary")]).toEqual([undefined, false]);
        // A daemon that reads another configuration is told of it.
        if (!name.includes("home")) expect(states[0]).toBe(route);
    }
});
