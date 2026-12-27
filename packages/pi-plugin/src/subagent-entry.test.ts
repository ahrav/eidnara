import { expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { createCountingPi } from "./__tests__/test-utils";
import eidnaraSubagentExtension from "./subagent-entry";

// The parent session goes by the file at the checkout's root, and the child runs in the session's directory.
it("a child in a subdirectory goes by the project's file at the checkout's root, as its parent does", async () => {
    const checkout = mkdtempSync(join(tmpdir(), "eidnara-pi-subagent-"));
    const previousCwd = process.cwd();
    // The user's file is that of a home of the test's own, which holds none.
    const previousEnv = { HOME: process.env.HOME, XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME };
    process.env.HOME = join(checkout, "home");
    process.env.XDG_CONFIG_HOME = join(checkout, "home", ".config");
    try {
        const sub = join(checkout, "sub");
        for (const dir of [".git", ".eidnara"]) mkdirSync(join(checkout, dir));
        const atRoot = join(checkout, ".eidnara", "eidnara.jsonc");
        writeFileSync(atRoot, '{ "todowrite": { "enabled": false } }');
        mkdirSync(join(sub, ".eidnara"), { recursive: true });
        writeFileSync(join(sub, ".eidnara", "eidnara.jsonc"), '{ "no_such_key": 1 }');
        process.chdir(sub);
        const { pi, tools, allHandlers } = createCountingPi();
        eidnaraSubagentExtension(pi);

        for (const handler of allHandlers.get("session_start") ?? []) await handler();

        expect(tools).toContain("eidnara_search");
        expect(tools).not.toContain("todowrite");
    } finally {
        process.chdir(previousCwd);
        for (const [key, value] of Object.entries(previousEnv)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        rmSync(checkout, { recursive: true, force: true });
    }
});
