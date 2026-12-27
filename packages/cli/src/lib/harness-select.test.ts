import { describe, expect, spyOn, test } from "bun:test";
import * as adapters from "../adapters";
import { resolveAdaptersForCommand } from "./harness-select";
import * as prompts from "./prompts";

/**
 * `README.md`: "For scripts, `eidnara doctor` exits with 1 on a failure." `packages/cli/README.md`:
 * "`doctor` targets every installed harness by default."
 *
 * The implementation this rejects asks its multi-select whatever standard input is. At the end of
 * the input the question is cancelled, so `eidnara doctor < /dev/null` with OpenCode and Pi both
 * installed prints the question, checks nothing and exits 0, also on a broken install
 * (seat h157's finding "doctor-no-terminal", run on 9bf1e8da9).
 */
describe("the harnesses of a command that may take several", () => {
    test("without a terminal it takes every installed harness and asks nothing", async () => {
        const installed = [adapters.getAdapter("opencode"), adapters.getAdapter("pi")];
        const isTTY = Object.getOwnPropertyDescriptor(process.stdin, "isTTY");
        Object.defineProperty(process.stdin, "isTTY", { value: false, configurable: true });
        const spies = [
            spyOn(adapters, "getInstalledAdapters").mockReturnValue(installed),
            // What a question does that nobody is there to answer.
            spyOn(prompts, "selectMany").mockImplementation(async () => {
                throw new prompts.PromptCancelledError();
            }),
        ];
        try {
            const taken = await resolveAdaptersForCommand([], {
                allowMulti: true,
                verb: "diagnose",
            });
            expect(taken.map((adapter) => adapter.kind)).toEqual(["opencode", "pi"]);
            expect(prompts.selectMany).not.toHaveBeenCalled();
        } finally {
            for (const spy of spies) spy.mockRestore();
            if (isTTY) Object.defineProperty(process.stdin, "isTTY", isTTY);
            else Reflect.deleteProperty(process.stdin, "isTTY");
        }
    });
});
