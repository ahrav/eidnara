import { afterEach, beforeEach, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { __resetProjectIdentityForTests } from "@eidnara/opencode/features/context/project-identity";
import { resetKernelClientsForTest } from "@eidnara/opencode/hooks/context/kernel-transport";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import type { KernelTransportCall } from "@eidnara/opencode/shared/kernel-client";
import { MAX_NOTICE_WORDS, wordsIn } from "@eidnara/opencode/shared/notice-limit";
import { everyLogCall } from "@eidnara/opencode/testing/every-log-call";
import {
    createCountingPi,
    fakeContext,
    fakeKernelResolver,
    toolResultMessage,
} from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import eidnaraSubagentExtension from "./subagent-entry";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const WITHHELD =
    "What Eidnara withheld by `retention.transient_tools` is in no memory and no summary, so no search finds it. A tool that only reads can be run again for a fresh result.";

const ENV = [EIDNARA_PI_SUBAGENT_ENV, "XDG_CONFIG_HOME", "XDG_DATA_HOME"];
const originalEnv = ENV.map((name) => [name, process.env[name]] as const);
const originalCwd = process.cwd();
let root: string;
let callSpy: { mockRestore: () => void } | undefined;

beforeEach(() => {
    root = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-pi-withheld-results-")));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    mkdirSync(join(root, "checkout", ".git"), { recursive: true });
    process.chdir(join(root, "checkout"));
    __test.clearPiEidnaraActive();
    // A transport that a test file ahead of this one left was made ahead of any runtime, and starts no daemon.
    resetKernelClientsForTest();
    // A daemon that holds no memory and no summary.
    const { kernel } = fakeKernelResolver();
    callSpy = spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (call) =>
        call.method === "eidnara_search"
            ? { content: [{ type: "text", text: "[]" }] }
            : kernel.reply(call as KernelTransportCall),
    );
});

afterEach(() => {
    callSpy?.mockRestore();
    process.chdir(originalCwd);
    for (const [name, value] of originalEnv) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
    }
    __test.clearPiEidnaraActive();
    __test.resetLoggedPiConfigDirs();
    __resetProjectIdentityForTests();
    rmSync(root, { recursive: true, force: true });
});

/** The tools of a session of Pi, and those of the child process of a subagent. */
const registrations = {
    session: async () => {
        const { pi, toolDefinitions } = createCountingPi();
        await eidnaraPiExtension(pi);
        return toolDefinitions;
    },
    child: async () => {
        const { pi, toolDefinitions, allHandlers } = createCountingPi();
        eidnaraSubagentExtension(pi);
        for (const handler of allHandlers.get("session_start") ?? []) await handler();
        return toolDefinitions;
    },
};

// Rejects a member that the loader, one of the two entries or the registry loses, one that goes by the parsed list alone,
// and an answer that differs by more than the query where one of the two words stands in a result of the listed tool.
for (const [when, transient_tools, said] of [
    ["a tool is listed", ["vault"], `\n${WITHHELD}`],
    ["the list cannot be read", "vault", `\n${WITHHELD}`],
    ["none is listed", [], ""],
] as const) {
    for (const [name, register] of Object.entries(registrations)) {
        it(`a miss of eidnara_search in a ${name} of Pi says where withheld results are while ${when}`, async () => {
            const file = join(root, "config", "eidnara", "eidnara.jsonc");
            const model = { history_summarizer: { model: "fixture/made" } };
            writeFileSync(file, JSON.stringify({ ...model, retention: { transient_tools } }));
            const search = (await register()).get("eidnara_search");
            const directory = process.cwd();
            const held = { ...toolResultMessage("c1", "a lantern hums"), toolName: "vault" };
            const ctx = fakeContext("ses", directory, ["entry-1"], [held as never]) as never;
            for (const [sources, where] of [
                [undefined, `the memories of ${directory}`],
                [["memory"], `the memories of ${directory}`],
                [["session"], "the summaries of this session"],
            ] as const) {
                const replies: (string | undefined)[] = [];
                for (const query of ["lantern", "umbrella"]) {
                    const args = { query, sources } as never;
                    const reply = await search?.execute("call", args, undefined, undefined, ctx);
                    const text = (reply?.content[0] as { text: string } | undefined)?.text;
                    expect(text?.slice(text.indexOf("No results found"))).toBe(
                        `No results found for "${query}" in ${where}.${said}`,
                    );
                    replies.push(text?.replace(`"${query}"`, ""));
                }
                expect(replies[0]).toBe(replies[1]);
            }
        });
    }
}

// Pi registers its tools once, and loads the settings again as a session enters a checkout that it has not seen. Rejects the
// member of the start, and one read anew for a checkout that has its settings.
it("a miss in a session of Pi goes by the list that each checkout's own load read", async () => {
    const file = join(root, "config", "eidnara", "eidnara.jsonc");
    const write = (transient_tools: string[]) => {
        const model = { history_summarizer: { model: "fixture/made" } };
        writeFileSync(file, JSON.stringify({ ...model, retention: { transient_tools } }));
    };
    write(["vault"]);
    const search = (await registrations.session()).get("eidnara_search");
    const isSaid = async (cwd: string) => {
        const args = { query: "lantern", sources: ["session"] } as never;
        const ctx = fakeContext("ses", cwd) as never;
        const reply = await search?.execute("call", args, undefined, undefined, ctx);
        return JSON.stringify(reply).includes("is in no memory and no summary");
    };
    const [repaired, listed] = ["repaired", "listed"].map((name) => join(root, name));
    for (const checkout of [repaired, listed])
        mkdirSync(join(checkout ?? "", ".git", "in"), { recursive: true });
    expect(await isSaid(process.cwd())).toBe(true);
    write([]);
    expect(await isSaid(repaired ?? "")).toBe(false);
    write(["vault"]);
    expect(await isSaid(listed ?? "")).toBe(true);
    expect([await isSaid(repaired ?? ""), await isSaid(process.cwd())]).toEqual([false, true]);
});

const PASSED_OVER =
    'Eidnara cannot tell where a file in your message ends, so it keeps nothing of this part of the message: "<file name="/no/notes.md"> first </file> a lantern hums by the north stair and b … he south stair. Always tag a release from main, and say so in the notes of each.". If words of yours stand there, send them again in a message of their own.';

// Rejects a word under a list that does not take `read`, one where the end is known or where no words are at stake, silence
// behind the first such message, a log line that quotes the message or what was thrown, a word on standard output, which
// carries a run's answer, and a handler that takes the prompt.
for (const [when, transient_tools, told] of [
    ["the list takes `read`", ["vault", "rea*"], 1],
    ["the list cannot be read", "vault", 1],
    ["the list takes another tool alone", ["vault"], 0],
    ["none is listed", [], 0],
] as const) {
    it(`Pi tells at once which words of a message go with a file whose end nobody can tell while ${when}`, async () => {
        const file = join(root, "config", "eidnara", "eidnara.jsonc");
        const model = { history_summarizer: { model: "fixture/made" } };
        writeFileSync(file, JSON.stringify({ ...model, retention: { transient_tools } }));
        const { pi, allHandlers } = createCountingPi();
        await eidnaraPiExtension(pi);
        const notify = mock((_text: string, _kind: string) => undefined);
        /** Gives `text` as Pi's `input` event, and holds each handler to leaving the prompt as it is. */
        const give = (text: string, hasUI: boolean, source = "interactive") => {
            const fake = fakeContext("ses", process.cwd());
            const sessionManager = { ...fake.sessionManager, getLeafId: () => null };
            const ctx = { ...fake, sessionManager, hasUI, mode: "rpc", ui: { notify } };
            for (const handler of allHandlers.get("input") ?? [])
                expect(
                    (handler as (event: object, ctx: object) => unknown)(
                        { type: "input", text, source },
                        ctx,
                    ),
                ).toBeUndefined();
        };
        const logs = everyLogCall(spyOn);
        const doubtful =
            '<file name="/no/notes.md">\nfirst\n</file>\na lantern hums by the north stair\nand by the south stair.\nAlways tag a release from main, and say so in the notes of each.\n</file>\nsay';
        const args = process.argv;
        try {
            // She typed the first, and the command tells where the second ends.
            give(doubtful, true);
            process.argv = [...args, "-p", "@notes.md", "say"];
            give(`piped words${doubtful}`, false);
            process.argv = args;
            expect(notify).not.toHaveBeenCalled();
            expect(logs.text()).not.toContain("lantern");
            give(doubtful, true, "rpc");
            give(doubtful, true, "rpc");
            expect(notify.mock.calls).toEqual(Array(2 * told).fill([PASSED_OVER, "warning"]));
            expect(wordsIn(PASSED_OVER)).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
            expect(logs.text()).not.toMatch(/lantern|notes\.md|Always/);
            // A notice that fails takes nothing from the message, and nothing that was thrown is logged.
            notify.mockImplementation(() => {
                throw new Error("a lantern hums in /notes.md");
            });
            give(doubtful, true, "rpc");
            expect(logs.text()).not.toMatch(/lantern|notes\.md|Always/);
            expect(logs.text().includes("passed over with a given file was not shown")).toBe(
                told === 1,
            );
            // A run without an interface has its error output alone.
            give(doubtful, false);
            const lines = logs.calls.map(([line]) => String(line));
            expect(
                lines.filter((line) => line.startsWith("[eidnara] Eidnara cannot tell")),
            ).toHaveLength(told);
        } finally {
            process.argv = args;
            logs.restore();
        }
    });
}
