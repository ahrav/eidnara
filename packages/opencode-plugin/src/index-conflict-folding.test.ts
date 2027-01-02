/** Who folds where OpenCode, or another plugin in it, compacts as well (#1324). Each test loads the plugin anew. */
import { afterEach, beforeEach, expect, mock, spyOn, test } from "bun:test";
import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { __setProjectIdentityTestHooks } from "./features/context/project-identity";
import * as transport from "./hooks/context/module-transport";
import * as passes from "./hooks/context/opencode-transform-adapter";
import * as desktop from "./plugin/conflict-warning-hook";
import * as rpc from "./plugin/rpc-handlers";
import type { RouteAnswer } from "./shared/host-client";
import { MAX_NOTICE_WORDS, wordsIn } from "./shared/notice-limit";
import * as rpcServer from "./shared/rpc-server";
import * as plugin from "./testing/plugin-server";
import { noNoticeWaits } from "./testing/turn-clock";

type Handed = { compaction?: { auto?: boolean | null; prune?: boolean }; plugin?: unknown };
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

/** The instances that a test has begun. They end behind it, as they do behind a session. */
const begun: Parameters<typeof plugin.disposeInstance>[0][] = [];

afterEach(async () => {
    for (const hooks of begun.splice(0)) await plugin.disposeInstance(hooks, at("work"));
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
    behind: (config: Handed) => void = () => {},
) {
    fs.writeFileSync(at("config", "eidnara", "eidnara.jsonc"), JSON.stringify(user));
    fs.writeFileSync(at("work", "opencode.json"), JSON.stringify(file));
    const made = spyOn(transport, "createHostModuleClient");
    const transforms = spyOn(passes, "createRustModeTransform");
    const handlers = spyOn(rpc, "registerRpcHandlers");
    const showToast = mock(async (_: { body: { message: string } }) => ({ data: true }));
    const providers = async () => ({ data: { providers: [] } });
    const client = { config: { providers }, session: {}, tui: { showToast } };
    const hooks = await server({ directory: at("work"), client });
    begun.push(hooks);
    const config = structuredClone(says) as Handed;
    await (hooks.config as Hook)(config);
    behind(config);
    const event = (type: string, properties: object) =>
        (hooks.event as Hook)({ event: { type, properties } });
    const turn = (sessionID: string, type = "busy") =>
        event("session.status", { sessionID, status: { type } });
    await turn("ses_a");
    for (const sessionID of ["ses_a", "ses_b"])
        await (hooks["chat.message"] as Hook)({ sessionID }, { parts: [] });
    await Bun.sleep(0);
    const [, heard, , harnessCompacts] = made.mock.calls[0] ?? [];
    const answer = (given: RouteAnswer, addresses?: object) => heard?.(given, undefined, addresses);
    const transform = transforms.mock.results[0]?.value;
    const { compactionOff, reduceOff } = transforms.mock.calls[0]?.[0] ?? {};
    const { foldAuthority } = handlers.mock.calls[0]?.[1] ?? {};
    for (const spy of [made, transforms, handlers]) spy.mockRestore();
    const tools = Object.keys(hooks.tool as object).sort();
    const told = showToast.mock.calls.map(([{ body }]) => body.message);
    const states = [harnessCompacts?.(), compactionOff, reduceOff];
    return {
        ...{ left: config.compaction, states, tools, told, compacts: harnessCompacts },
        ...{ hooks, answer, turn, event, transform, foldAuthority },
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
    [
        "a layer that the start does not read loads opencode-dcp",
        {},
        DCP,
        /^opencode-dcp plugin is/,
        "where it is set",
    ],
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
    let refuse: ((reason: string, remedy: string | null) => void) | undefined;
    spyOn(transport, "createLazyManagedDemandStart").mockImplementation((options) => {
        refuse = (reason, remedy) => options.onRefusal?.(reason, remedy);
        return async () => ({ ok: false, reason: "harness_unavailable", storage: null });
    });
    const started = await start(await plugin.freshPluginServer(), CHAIN, {});
    const { left, hooks, answer, turn, event, transform } = started;
    // The status says it, since no file does.
    expect(started.foldAuthority?.startup.reason).toContain(
        "nobody set OpenCode's compaction.auto",
    );
    const task = (sessionID: string) =>
        event("message.part.updated", {
            part: { tool: "task", sessionID, state: { status: "running" } },
        });
    // OpenCode says that a session is busy ahead of its request, and again when the answer begins, which changes nothing.
    const request = async (sessionID: string) => {
        await (hooks["experimental.chat.messages.transform"] as Hook)(
            {},
            { messages: [{ info: { id: "m", role: "user", sessionID }, parts: [] }] },
        );
        const before = left?.auto;
        turn(sessionID);
        expect(left?.auto).toBe(before);
    };
    const answered = (sessionID: string) =>
        event("message.updated", {
            info: { id: "m", role: "assistant", sessionID, finish: "stop" },
        });
    const served = { kind: "applied", servedLastApplied: false };
    const pass = spyOn(transform, "run").mockResolvedValue(served);
    expect(left?.auto).toBe(false);
    event("session.created", { info: { id: "ses_child", parentID: "ses_a" } });
    turn("ses_child");
    expect(left?.auto).toBe(false);
    // While the one's request is out, the question is the other's. Its own comes with its answer.
    await request("ses_a");
    expect(left?.auto).toBeUndefined();
    await request("ses_child");
    expect(left?.auto).toBe(false);
    task("ses_a");
    expect(left?.auto).toBeUndefined();
    answered("ses_child");
    expect(left?.auto).toBeUndefined();
    answered("ses_a");
    expect(left?.auto).toBe(false);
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
    // No daemon has served the session yet, or it has lost one that had folded it. What its last request went out with, a
    // summary of before or none, makes no new one possible.
    for (const servedLastApplied of [false, true]) {
        pass.mockResolvedValue({ kind: "declined", servedLastApplied });
        await request("ses_a");
        for (const hasFolded of [false, true]) {
            state.mockReturnValue({ hasFolded });
            expect(left?.auto).toBe(hasFolded ? false : undefined);
        }
        // This process gets none any more, by the word of any of its instances.
        refuse?.("incompatible_daemon", "restart_daemon");
        expect(left?.auto).toBeUndefined();
        answer({ credentialDifferences: {} }, {});
        expect(left?.auto).toBe(false);
    }
    // That word is another instance's where the session's own daemon answers it.
    pass.mockResolvedValue(served);
    await request("ses_a");
    refuse?.("incompatible_daemon", "restart_daemon");
    expect(left?.auto).toBe(false);
    // A message that another plugin has left without its head stops no turn. The pass declines the request, as it does for a
    // list that nobody can write into, so OpenCode has the session meanwhile.
    pass.mockRestore();
    state.mockReturnValue({});
    const headless = [
        { parts: [] },
        { info: { id: "m", role: "user", sessionID: "ses_a" }, parts: [] },
    ];
    for (const [messages, auto] of [
        [headless.slice(0, 1), false],
        [headless, undefined],
        [Object.freeze(headless.slice(1)), undefined],
    ] as const) {
        const serves = spyOn(transform, "run").mockResolvedValue(served);
        await request("ses_a");
        serves.mockRestore();
        const output = { messages: Object.isFrozen(messages) ? messages : [...messages] };
        await (hooks["experimental.chat.messages.transform"] as Hook)({}, output);
        expect([output.messages, left?.auto]).toEqual([[...messages], auto]);
    }
    turn("ses_a", "idle");
    expect(left?.auto).toBeUndefined();
});

const OFF = { compaction: { auto: false } };
const nothing = (): void => {};
const state = (compaction: object, value: boolean): void =>
    void Object.defineProperty(compaction, "auto", { value, enumerable: true });
// Rejects a `config` hook behind Eidnara's that ends in an error, two compactions where it turns OpenCode's on, none where
// it turns it off, a default taken for its word, and a decision that the tools, the notice or Desktop do not hear of.
test.each<[string, Handed, (config: Handed) => void, boolean, null?]>([
    ["sets auto on", {}, ({ compaction = {} }) => void (compaction.auto = true), true, true],
    ["sets auto off", {}, ({ compaction = {} }) => void (compaction.auto = false), false],
    ["turns a written auto on", OFF, ({ compaction = {} }) => void (compaction.auto = true), true],
    [
        "turns a written auto off",
        ON,
        ({ compaction = {} }) => void (compaction.auto = false),
        false,
    ],
    ["prunes", {}, ({ compaction = {} }) => void (compaction.prune = true), true, null],
    ["puts an empty object", {}, (config) => void (config.compaction = {}), false],
    // OpenCode takes each value but `false` for on.
    [
        "writes null for auto",
        {},
        ({ compaction = {} }) => void (compaction.auto = null),
        true,
        true,
    ],
    [
        "puts an object with null",
        OFF,
        (config) => void (config.compaction = { auto: null }),
        true,
        null,
    ],
    ["writes a list of plugins that is none", {}, (config) => void (config.plugin = "mine"), false],
    ["takes auto out of it", {}, ({ compaction = {} }) => void delete compaction.auto, false],
    ["states auto anew", {}, ({ compaction = {} }) => state(compaction, true), true, true],
    ["puts one without auto", {}, (config) => void (config.compaction = { prune: false }), false],
    ["puts one with auto on", {}, (config) => void (config.compaction = { auto: true }), true],
    ["takes the object out", OFF, (config) => void delete config.compaction, false],
    ["loads opencode-dcp", {}, (config) => void Object.assign(config, DCP), true, null],
    ["changes nothing of a written auto", ON, nothing, true],
    ["changes nothing where nobody wrote a word", {}, nothing, false],
])("the last word on who compacts is that of a plugin behind Eidnara that %s", async (_, file, behind, compacts, auto = compacts) => {
    const warned = spyOn(desktop, "sendConflictWarning").mockResolvedValue();
    const cleaned = spyOn(desktop, "cleanupConflictWarnings").mockResolvedValue();
    const server = await plugin.freshPluginServer();
    const { left, states, tools, told } = await start(server, CHAIN, file, file, behind);
    expect(states).toEqual(Array(3).fill(compacts));
    expect(left?.auto ?? null).toBe(auto);
    expect(tools).toEqual(compacts ? KEPT : [...KEPT, "eidnara_reduce"].sort());
    expect(told).toHaveLength(compacts ? 1 : 0);
    const [last, other] = compacts ? [warned, cleaned] : [cleaned, warned];
    const order = (of: typeof warned | typeof cleaned) => of.mock.invocationCallOrder.at(-1) ?? 0;
    expect(order(last)).toBeGreaterThan(order(other));
    // Where no plugin behind changes a word, Desktop's session is written to once.
    if (behind === nothing) expect(last).toHaveBeenCalledTimes(1);
});

// Rejects a look that a value of another plugin's ends, and with it the person's message, and one behind OpenCode's copy of the
// tools, which it takes at the first message with a file, ahead of each event.
test("a plugin behind Eidnara can leave a value that no text holds, and OpenCode's copy of the tools has the last word", async () => {
    const server = await plugin.freshPluginServer();
    const circle: unknown[] = ["mine"];
    circle.push(["another", { circle }], "@tarquinen/opencode-dcp");
    const circled = await start(server, CHAIN, {}, {}, (config) => void (config.plugin = circle));
    expect([circled.states[0], circled.tools]).toEqual([true, KEPT]);

    fs.writeFileSync(at("config", "eidnara", "eidnara.jsonc"), JSON.stringify(CHAIN));
    fs.writeFileSync(at("work", "opencode.json"), "{}");
    const client = {
        config: { providers: async () => ({ data: { providers: [] } }) },
        session: {},
    };
    const begin = async (config: Handed) => {
        const hooks = await server({ directory: at("work"), client });
        begun.push(hooks);
        await (hooks.config as Hook)(config);
        return hooks;
    };
    const unread = Object.defineProperty({}, "prune", {
        enumerable: true,
        get: () => {
            throw new Error("nobody reads this");
        },
    });
    // Whichever of them comes first looks again.
    const command = { command: "eidnara-none", sessionID: "ses_new", arguments: "" };
    for (const [hook, input] of [
        ["event", { event: { type: "session.created", properties: { info: { id: "ses_new" } } } }],
        ["chat.message", { sessionID: "ses_new" }],
        ["command.execute.before", command],
    ] as const) {
        const config: Handed = {};
        const hooks = await begin(config);
        config.compaction = unread;
        await (hooks[hook] as Hook)(input, { parts: [] });
    }
    for (const prune of [true, false]) {
        const config: Handed = {};
        const copied = await begin(config);
        Object.assign(config.compaction ?? {}, { prune });
        expect(Object.keys({ ...(copied.tool as object) }).includes("eidnara_reduce")).toBe(!prune);
    }
});

// Rejects a second decision that takes back what a plugin behind Eidnara has made of its commands, or leaves their words.
test("a command that a plugin behind Eidnara gives a model keeps it, and says all the same that Eidnara does not fold", async () => {
    type Commands = Record<string, { model?: string; description?: string; template: string }>;
    let handed: { command?: Commands } = {};
    const behind = (config: Handed & { command?: Commands }) => {
        handed = config;
        const commands = config.command ?? {};
        const { template } = commands["eidnara-aug"] ?? { template: "" };
        commands["eidnara-wrapup"] = { ...commands["eidnara-wrapup"], model: "a/b" } as never;
        commands["eidnara-flush"] = { description: "mine", template };
        // It stops none of the others.
        commands["eidnara-status"] = null as never;
        Object.assign(config.compaction ?? {}, { prune: true });
    };
    await start(await plugin.freshPluginServer(), CHAIN, {}, {}, behind);
    const commands = handed.command ?? {};
    expect(commands["eidnara-wrapup"]?.model).toBe("a/b");
    expect(commands["eidnara-wrapup"]?.description).toStartWith("Unavailable (");
    expect(commands["eidnara-recomp"]?.description).toStartWith("Unavailable (");
    expect(commands["eidnara-flush"]?.description).toBe("mine");
});

// Rejects a plugin that takes OpenCode's compaction away where it folds nothing itself.
test.each<[string, object, boolean]>([
    ["no summarizer is named", {}, true],
    ["Eidnara's compaction is off", { ...CHAIN, compaction: { enabled: false } }, true],
    ["Eidnara is off", { ...CHAIN, enabled: false }, false],
    ["the directory is a home that is no project", CHAIN, false],
])("OpenCode's compaction stays as it is, and the person is told nothing of it, where %s", async (name, user, route) => {
    if (name.includes("home")) __setProjectIdentityTestHooks({ homeDirectory: () => at("work") });
    const pruned = { compaction: { auto: false, prune: true } };
    for (const file of [{}, DCP, pruned, { ...OFF, ...DCP }, OFF] as Handed[]) {
        const { left, told, states } = await start(await plugin.freshPluginServer(), user, file);
        expect([left, told.join().includes("makes no summary")]).toEqual([file.compaction, false]);
        // A daemon that reads another configuration is told of it.
        if (!name.includes("home")) expect(states[0]).toBe(route && file !== OFF);
    }
});
