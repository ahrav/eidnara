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
        rmSync(checkout, { recursive: true, force: true });
    }
});
