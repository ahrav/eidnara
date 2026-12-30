import { expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as moduleTransport from "@eidnara/opencode/hooks/context/module-transport";
import * as regularFile from "@eidnara/opencode/shared/regular-file";

import { createCountingPi, fakeContext } from "./__tests__/test-utils";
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

// Rejects a child whose tool asks the daemon under no name once the user's file can be read, one that sets a name for a tool
// call's root, and one that stays off behind a start that read the file.
it("a child whose start could not read the user's file has memory off at the root of each tool call", async () => {
    const home = mkdtempSync(join(tmpdir(), "eidnara-pi-subagent-unread-"));
    const previousEnv = { HOME: process.env.HOME, XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME };
    process.env.HOME = home;
    process.env.XDG_CONFIG_HOME = join(home, ".config");
    const file = join(home, ".config", "eidnara", "eidnara.jsonc");
    mkdirSync(join(home, ".config", "eidnara"), { recursive: true });
    writeFileSync(file, '{ "principal": "alice" }');
    const later = join(home, "later");
    mkdirSync(join(later, ".git"), { recursive: true });
    const asked: string[] = [];
    const call = spyOn(moduleTransport.HostModuleTransport.prototype, "call").mockImplementation(
        async ({ method }) => {
            asked.push(method);
            return { state: { kind: "unavailable", reason: "store_starting" } };
        },
    );
    const names = spyOn(moduleTransport, "configurePrincipal");
    const read = regularFile.readRegularFileBytesSync;
    let isUnreadable = false;
    const reads = spyOn(regularFile, "readRegularFileBytesSync").mockImplementation(
        (path, ...rest) => {
            if (isUnreadable && path === file)
                throw Object.assign(new Error("EIO: i/o error, read"), { code: "EIO" });
            return read(path, ...rest);
        },
    );
    try {
        for (const isUnreadAtStart of [true, false]) {
            const { pi, toolDefinitions, allHandlers } = createCountingPi();
            eidnaraSubagentExtension(pi);
            isUnreadable = isUnreadAtStart;
            for (const handler of allHandlers.get("session_start") ?? []) await handler();
            isUnreadable = false;
            const answer = await toolDefinitions
                .get("eidnara_search")
                ?.execute(
                    "call",
                    { query: "clippy", sources: ["memory"] } as never,
                    undefined,
                    undefined,
                    fakeContext("ses-child", later) as never,
                );
            const cause = `Eidnara cannot read your own file ${file}`;
            expect({
                isOff: JSON.stringify(answer?.content).includes(cause),
                asks: asked.splice(0).length > 0,
                names: names.mock.calls.splice(0).map(([person]) => person?.name),
            }).toEqual({
                isOff: isUnreadAtStart,
                asks: !isUnreadAtStart,
                names: [isUnreadAtStart ? undefined : "alice"],
            });
        }
    } finally {
        reads.mockRestore();
        names.mockRestore();
        call.mockRestore();
        moduleTransport.configurePrincipal(undefined);
        for (const [key, value] of Object.entries(previousEnv)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        rmSync(home, { recursive: true, force: true });
    }
});
