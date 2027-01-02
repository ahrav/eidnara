import { afterEach, expect, mock, test } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MAX_NOTICE_WORDS, wordsIn } from "./shared/notice-limit";
import { freshPluginServer, HOST_CONFIG_ENV, isolateEnv } from "./testing/plugin-server";
import { asUnsupportedMachine, UNSUPPORTED_MACHINE } from "./testing/unsupported-machine";

const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-unsupported-")));
const restoreEnv = isolateEnv(HOST_CONFIG_ENV);
let restore = (): void => undefined;

afterEach(() => {
    restore();
    restoreEnv();
    rmSync(root, { recursive: true, force: true });
});

type Hook = (input: unknown, output: unknown) => Promise<void>;

/** What a client that asks for the status gets: the hook ends the command with an answer in an error's body. */
const answerOf = (hooks: Record<string, Hook>): Promise<string | undefined> =>
    Promise.resolve(hooks["command.execute.before"]?.({ command: "eidnara-status" }, {})).then(
        () => undefined,
        (error) => new TextDecoder().decode(error.body.body),
    );

test("OpenCode stays as it is on a machine that is not supported, says so once, and again where a session asks", async () => {
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    const directory = join(root, "project");
    for (const path of ["config/eidnara", "project"])
        mkdirSync(join(root, path), { recursive: true });
    const configure = (settings: unknown) =>
        writeFileSync(join(root, "config/eidnara/eidnara.jsonc"), JSON.stringify(settings));
    configure({});
    restore = asUnsupportedMachine();

    const shown: { message: string; variant: string }[] = [];
    let isTaken = false;
    const showToast = mock(async ({ body }: { body: (typeof shown)[number] }) => {
        shown.push(body);
        return isTaken ? { data: true } : { error: "no terminal" };
    });
    const server = await freshPluginServer();
    const hooksOf = async () =>
        (await server({ directory, client: { tui: { showToast } } })) as Record<string, Hook>;
    const hooks = await hooksOf();
    // Nothing that a request passes through, and no tool.
    expect(Object.keys(hooks).sort()).toEqual(["chat.message", "command.execute.before", "config"]);

    const own = { template: "mine" };
    const config = { command: { own } } as { command: Record<string, unknown> };
    await hooks.config?.(config, undefined);
    expect(Object.keys(config.command).sort()).toEqual(["eidnara-status", "own"]);

    // No terminal took the first, so it comes with the next message, and then in no other instance.
    for (const taken of [false, true, true]) {
        isTaken = taken;
        await hooks["chat.message"]?.({}, {});
        await Bun.sleep(1);
    }
    await (await hooksOf())["chat.message"]?.({}, {});
    expect(shown.map(({ message }) => message)).toEqual([UNSUPPORTED_MACHINE, UNSUPPORTED_MACHINE]);

    await hooks["command.execute.before"]?.({ command: "own" }, {});
    expect(shown).toHaveLength(2);
    expect(await answerOf(hooks)).toBe(`⚠️ Eidnara is off\n\n${UNSUPPORTED_MACHINE}`);
    expect(shown).toHaveLength(3);
    expect(readdirSync(root).sort()).toEqual(["config", "project"]);

    // Settings from another machine can have OpenCode's own compaction off, for which Eidnara was to fold.
    configure({ history_summarizer: { model: "openai/gpt-6" } });
    expect(await answerOf(await hooksOf())).toEndWith(UNSUPPORTED_MACHINE);
    const { message } = shown.at(-1) ?? { message: "" };
    expect(message).toBe(`In a long session, type /compact.\n${UNSUPPORTED_MACHINE}`);
    expect(wordsIn(message)).toBeLessThanOrEqual(MAX_NOTICE_WORDS);

    // With Eidnara off in the settings nothing is said.
    configure({ enabled: false });
    const off = await hooksOf();
    await off["chat.message"]?.({ sessionID: "ses_off" }, { parts: [] });
    expect(shown).toHaveLength(4);
});
