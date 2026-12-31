import { afterEach, describe, expect, mock, spyOn, test } from "bun:test";
import * as adapters from "../adapters";
import { resolveAdaptersForCommand } from "./harness-select";
import * as prompts from "./prompts";

describe("the harnesses a command runs for", () => {
    const tty = Object.getOwnPropertyDescriptor(process.stdin, "isTTY");

    afterEach(() => {
        mock.restore();
        if (tty === undefined) delete (process.stdin as { isTTY?: boolean }).isTTY;
        else Object.defineProperty(process.stdin, "isTTY", tty);
    });

    // `eidnara doctor < /dev/null` beside OpenCode and Pi printed the question and exited 0 with nothing checked.
    test("doctor takes every installed harness where there is no terminal to ask in", async () => {
        const installed = [adapters.getAdapter("opencode"), adapters.getAdapter("pi")];
        spyOn(adapters, "getInstalledAdapters").mockReturnValue(installed);
        Object.defineProperty(process.stdin, "isTTY", { value: false, configurable: true });
        // A question without a terminal gets no answer; the run it ends has selected nothing.
        const asked = spyOn(prompts, "selectMany").mockResolvedValue([]);

        const picked = await resolveAdaptersForCommand([], { allowMulti: true, verb: "diagnose" });

        expect(picked.map((adapter) => adapter.kind)).toEqual(["opencode", "pi"]);
        expect(asked).not.toHaveBeenCalled();
    });

    test("doctor still asks in a terminal, and takes what is chosen there", async () => {
        const installed = [adapters.getAdapter("opencode"), adapters.getAdapter("pi")];
        spyOn(adapters, "getInstalledAdapters").mockReturnValue(installed);
        Object.defineProperty(process.stdin, "isTTY", { value: true, configurable: true });
        const asked = spyOn(prompts, "selectMany").mockResolvedValue(["pi"]);

        const picked = await resolveAdaptersForCommand([], { allowMulti: true, verb: "diagnose" });

        expect(picked.map((adapter) => adapter.kind)).toEqual(["pi"]);
        expect(asked).toHaveBeenCalledTimes(1);
    });
});
