import { expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { resetKernelClientsForTest } from "@eidnara/opencode/hooks/context/kernel-transport";
import * as moduleTransport from "@eidnara/opencode/hooks/context/module-transport";
import * as regularFile from "@eidnara/opencode/shared/regular-file";
import { daemonHasRun } from "@eidnara/opencode/testing/earlier-installation";
import { isolateEnv } from "@eidnara/opencode/testing/plugin-server";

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
        writeFileSync(atRoot, '{ "todowrite": { "enabled": true } }');
        mkdirSync(join(sub, ".eidnara"), { recursive: true });
        writeFileSync(join(sub, ".eidnara", "eidnara.jsonc"), '{ "no_such_key": 1 }');
        process.chdir(sub);
        const { pi, tools, allHandlers } = createCountingPi();
        eidnaraSubagentExtension(pi);

        for (const handler of allHandlers.get("session_start") ?? []) await handler();

        expect(tools).toContain("eidnara_search");
        expect(tools).toContain("todowrite");
    } finally {
        process.chdir(previousCwd);
        for (const [key, value] of Object.entries(previousEnv)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        rmSync(checkout, { recursive: true, force: true });
    }
});

it("a child has the to-do list where its installation stood before the list was off by default, and not in a new one", async () => {
    const home = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-pi-subagent-earlier-")));
    const restore = isolateEnv(["HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME"]);
    const previousCwd = process.cwd();
    process.env.HOME = home;
    process.env.XDG_DATA_HOME = join(home, "data");
    try {
        mkdirSync(join(home, "project", ".git"), { recursive: true });
        process.chdir(join(home, "project"));
        const registered = async () => {
            const { pi, tools, allHandlers } = createCountingPi();
            eidnaraSubagentExtension(pi);
            for (const handler of allHandlers.get("session_start") ?? []) await handler();
            return tools.includes("todowrite");
        };
        expect(await registered()).toBe(false);
        daemonHasRun(join(home, "data"));
        expect(await registered()).toBe(true);
    } finally {
        process.chdir(previousCwd);
        restore();
        rmSync(home, { recursive: true, force: true });
    }
});

// Rejects a child whose tool asks the daemon under no name once the user's file names a person, one that sets a name for a tool
// call's root, one that stays off for a file that names nobody or behind a start that read the file, and one that turns
// memory on at the root of its start.
it("a child whose start could not read the user's file has memory off at each root while the file names a person, and one that read it goes by each project's own file", async () => {
    const home = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-pi-subagent-unread-")));
    const previousEnv = { HOME: process.env.HOME, XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME };
    process.env.HOME = home;
    process.env.XDG_CONFIG_HOME = join(home, ".config");
    const file = join(home, ".config", "eidnara", "eidnara.jsonc");
    mkdirSync(join(home, ".config", "eidnara"), { recursive: true });
    const named = '{ "principal": "alice" }';
    writeFileSync(file, named);
    const later = join(home, "later");
    mkdirSync(join(later, ".git"), { recursive: true });
    // Its own file turns memory off, so a child that goes by the configuration of its start asks there.
    const optedOut = join(home, "opted-out");
    for (const dir of [".git", ".eidnara"]) mkdirSync(join(optedOut, dir), { recursive: true });
    const no = join(optedOut, ".eidnara", "eidnara.jsonc");
    writeFileSync(no, '{ "memory": { "enabled": false } }');
    const asked: string[] = [];
    const call = spyOn(moduleTransport.HostModuleTransport.prototype, "call").mockImplementation(
        async ({ projectRoot }) => {
            asked.push(projectRoot);
            return { state: { kind: "unavailable", reason: "store_starting" } };
        },
    );
    const names = spyOn(moduleTransport, "configurePrincipal");
    // The process keeps one transport for the memory tools, which an earlier test can have made without a start.
    resetKernelClientsForTest();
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
            const search = async (cwd: string) => {
                const query = { query: "clippy", sources: ["memory"] } as never;
                const ctx = fakeContext("ses-child", cwd) as never;
                const tool = toolDefinitions.get("eidnara_search");
                const answer = await tool?.execute("call", query, undefined, undefined, ctx);
                const text = JSON.stringify(answer?.content);
                return { text, asks: [...new Set(asked.splice(0))] };
            };
            const cause = `Eidnara cannot read your own file ${file}`;
            const { text, asks } = await search(later);
            const refused = await search(optedOut);
            expect({
                isOff: text.includes(cause),
                asks,
                names: names.mock.calls.splice(0).map(([person]) => person?.name),
            }).toEqual({
                isOff: isUnreadAtStart,
                asks: isUnreadAtStart ? [] : [realpathSync.native(later)],
                names: [isUnreadAtStart ? undefined : "alice"],
            });
            expect(refused.text).toContain(`memory.enabled = false in the project's file ${no}`);
            expect(refused.asks).toEqual([]);
            writeFileSync(file, "{}");
            expect((await search(later)).asks).toEqual([realpathSync.native(later)]);
            const atStart = await search(process.cwd());
            expect(atStart.text.includes(cause)).toBe(isUnreadAtStart);
            expect(atStart.asks.length > 0).toBe(!isUnreadAtStart);
            writeFileSync(file, named);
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
