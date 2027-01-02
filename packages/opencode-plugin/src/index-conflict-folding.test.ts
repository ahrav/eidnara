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

type Compaction = { auto?: boolean; prune?: boolean };
type Hook = (...args: unknown[]) => Promise<void>;
const CHAIN = { history_summarizer: { model: "anthropic/claude-haiku-4-5" } };
const DCP = ["@tarquinen/opencode-dcp"];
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
async function start(server: plugin.PluginServer, user: object, file: object, own?: Compaction) {
    fs.writeFileSync(at("config", "eidnara", "eidnara.jsonc"), JSON.stringify(user));
    fs.writeFileSync(at("work", "opencode.json"), JSON.stringify(file));
    const made = spyOn(transport, "createHostModuleClient");
    const begun = spyOn(passes, "createRustModeTransform");
    const showToast = mock(async (_: { body: { message: string } }) => ({ data: true }));
    const providers = async () => ({ data: { providers: [] } });
    const client = { config: { providers }, session: {}, tui: { showToast } };
    const hooks = await server({ directory: at("work"), client });
    const config = { ...(own && { compaction: own }) } as { compaction?: Compaction };
    await (hooks.config as Hook)(config);
    for (const sessionID of ["ses_a", "ses_b"])
        await (hooks["chat.message"] as Hook)({ sessionID }, { parts: [] });
    await Bun.sleep(0);
    const [, heard, , harnessCompacts] = made.mock.calls[0] ?? [];
    const autoBehind = (answer: RouteAnswer, addresses?: object) => {
        heard?.(answer, undefined, addresses);
        return config.compaction?.auto;
    };
    const { compactionOff, reduceOff } = begun.mock.calls[0]?.[0] ?? {};
    for (const spy of [made, begun]) spy.mockRestore();
    await plugin.disposeInstance(hooks, at("work"));
    const tools = Object.keys(hooks.tool as object).sort();
    const told = showToast.mock.calls.map(([{ body }]) => body.message);
    const states = [harnessCompacts?.(), compactionOff, reduceOff];
    return { left: config.compaction, states, tools, told, autoBehind, compacts: harnessCompacts };
}

const AUTO = /^OpenCode auto-compaction is enabled \(compaction\.auto=true\)\. So Eidnara makes no/;
const SETUP = "run `eidnara setup --harness opencode`, answer its questions on conflicts with yes";
const KEEP = "set compaction.enabled to false in eidnara.jsonc";

// Rejects a conflict that takes more than the folds, two compactions over one session, one that nobody makes by itself
// and nobody is told of, a default taken for her word, her word overruled, and a start whose files have the last word.
test.each<[string, object, Compaction | undefined, RegExp | undefined, (string | undefined)?]>([
    ["it is written on", { compaction: { auto: true } }, { auto: true }, AUTO, SETUP],
    ["a layer that the start does not read has it on", {}, { auto: true }, AUTO, "where it is set"],
    ["its pruning is on", { compaction: { prune: true } }, { prune: true }, /^OpenCode prune is/],
    ["opencode-dcp is loaded", { plugin: DCP }, undefined, /^opencode-dcp plugin is installed/],
    ["nobody wrote a word on it", {}, undefined, undefined],
    ["OpenCode goes by another file", { compaction: { auto: true } }, { auto: false }, undefined],
])("OpenCode's compaction where %s", async (_, file, own, cause, way = SETUP) => {
    const server = await plugin.freshPluginServer();
    const { left, states, tools, told } = await start(server, CHAIN, file, own);
    expect(states).toEqual(Array(3).fill(cause !== undefined));
    expect(left).toEqual(own ?? (cause ? undefined : { auto: false }));
    expect(tools).toEqual(cause ? KEPT : [...KEPT, "eidnara_reduce"].sort());
    expect(told).toHaveLength(cause ? 1 : 0);
    if (cause === undefined) return;
    expect(told[0]).toMatch(cause);
    for (const words of [way, KEEP]) expect(told[0]).toContain(words);
    expect(wordsIn(String(told[0]))).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
    // Once a process, also in the next directory's instance.
    expect((await start(server, CHAIN, file, own)).told).toEqual([]);
});

// Rejects a session that nobody compacts, and one that both do while OpenCode has not said its addresses yet.
test("OpenCode's compaction is back where the daemon can make no summary, and off again where it can", async () => {
    const differs = { credentialDifferences: { anthropic: "differs" } } as const;
    const { autoBehind, left, compacts } = await start(await plugin.freshPluginServer(), CHAIN, {});
    expect([autoBehind(differs), autoBehind(differs, {})]).toEqual([false, undefined]);
    expect(autoBehind({ credentialDifferences: {} }, {})).toBe(false);
    // A plugin behind Eidnara sets it, and is then the one who wrote it.
    for (const auto of [true, false]) {
        Object.assign(left ?? {}, { auto });
        expect([left?.auto, compacts?.()]).toEqual([auto, auto]);
    }
});

// Rejects a plugin that takes OpenCode's compaction away where it folds nothing itself.
test.each<[string, object]>([
    ["no summarizer is named", {}],
    ["Eidnara's compaction is off", { ...CHAIN, compaction: { enabled: false } }],
    ["Eidnara is off", { ...CHAIN, enabled: false }],
    ["the directory is a home that is no project", CHAIN],
])("OpenCode's compaction stays as it is, and nothing is told of it, where %s", async (name, user) => {
    if (name.includes("home")) __setProjectIdentityTestHooks({ homeDirectory: () => at("work") });
    for (const file of [{}, { plugin: DCP }]) {
        const { left, told } = await start(await plugin.freshPluginServer(), user, file);
        expect([left, told.join().includes("makes no summary")]).toEqual([undefined, false]);
    }
});
