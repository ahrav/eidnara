import { afterEach, expect, it, mock } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MAX_NOTICE_WORDS, wordsIn } from "@eidnara/opencode/shared/notice-limit";
import {
    asUnsupportedMachine,
    UNSUPPORTED_MACHINE,
} from "@eidnara/opencode/testing/unsupported-machine";
import { createCountingPi, fakeContext } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";

const { XDG_CONFIG_HOME, XDG_DATA_HOME } = process.env;
const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-unsupported-")));
let restore = (): void => undefined;

afterEach(() => {
    restore();
    __test.clearPiEidnaraActive();
    for (const [name, value] of Object.entries({ XDG_CONFIG_HOME, XDG_DATA_HOME })) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

it("leaves Pi as it is on a machine that is not supported, says so once, and again where a session asks", async () => {
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    mkdirSync(join(root, "config/eidnara"), { recursive: true });
    const settings = { history_summarizer: { model: "openai/gpt-6" } };
    writeFileSync(join(root, "config/eidnara/eidnara.jsonc"), JSON.stringify(settings));
    restore = asUnsupportedMachine();

    const notify = mock((_text: string, _level: string) => undefined);
    const ctx = {
        ...fakeContext("ses-unsupported", root),
        hasUI: true,
        mode: "tui",
        ui: { notify },
    };
    // A reload runs the factory again in the same process.
    for (const run of ["start", "reload"]) {
        const { pi, allHandlers, tools, commands, commandHandlers } = createCountingPi();
        await eidnaraPiExtension(pi);
        expect([...allHandlers.keys()], run).toEqual(["session_start"]);
        expect(tools, run).toEqual([]);
        expect(commands, run).toEqual(["eidnara-status"]);
        const start = allHandlers.get("session_start")?.[0] as (
            event: unknown,
            ctx: unknown,
        ) => void;
        // A run without an interface shows nothing and leaves the notice for one that has it.
        start({ reason: "startup" }, { ...ctx, hasUI: false });
        for (const reason of ["startup", "new"]) start({ reason }, ctx);
        expect(notify.mock.calls, run).toEqual([[UNSUPPORTED_MACHINE, "warning"]]);
        if (run === "reload") await commandHandlers.get("eidnara-status")?.("", ctx);
    }
    expect(notify.mock.calls.at(-1)).toEqual([UNSUPPORTED_MACHINE, "warning"]);
    expect(notify).toHaveBeenCalledTimes(2);
    expect(wordsIn(UNSUPPORTED_MACHINE)).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
    expect(readdirSync(root)).toEqual(["config"]);
});
