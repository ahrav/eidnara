import { describe, expect, it } from "bun:test";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { createCommandLifetimes } from "@eidnara/opencode/shared/command-lifetimes";
import { KernelClient } from "@eidnara/opencode/shared/kernel-client";
import type { FakeKernelTransport } from "@eidnara/opencode/shared/kernel-client-testing/fake-kernel";
import {
    AS_WELL,
    answersAndSent,
    commitsSent,
    type Doors,
    EARLIER,
    EARLIER_ID_ROWS,
    MARKS,
    NEWEST,
    PROJECT,
    REPLACED,
    revisedOnce,
    SENTENCE,
    TYPED,
} from "@eidnara/opencode/testing/earlier-id-table";
import { createFakePi, fakeContext } from "../__tests__/test-utils";
import { createEidnaraMemoryTool } from "../tools/eidnara-memory";
import { createEidnaraSearchTool } from "../tools/eidnara-search";
import { registerEidnaraMemoryMarkCommand } from "./eidnara-memory-mark";
import { type CtxStatusEntryData, shownEntryText } from "./pi-command-utils";

/** `entries` holds what the session file holds of each answer, and `mode` is the one that Pi runs in. */
function doorsOf(
    transport: FakeKernelTransport,
    mode: "tui" | "rpc" | "json" = "tui",
    entries: string[] = [],
): Doors {
    const kernelClient = (scope: { sessionId: string; projectRoot: string }) =>
        new KernelClient({ transport, enabled: true, ...scope });
    const fake = createFakePi();
    let answer = "";
    const pi = {
        ...fake.pi,
        appendEntry: (_type: string, data: CtxStatusEntryData) => {
            entries.push(JSON.stringify(data));
            answer = shownEntryText(data);
        },
    };
    registerEidnaraMemoryMarkCommand(pi as unknown as ExtensionAPI, {
        daemon: { moduleClient: { call: async () => ({}) } },
        drawsEntries: true,
        kernelClient,
        lifetimes: createCommandLifetimes(),
        projectRoot: () => PROJECT,
    });
    const base = fakeContext("ses-doors", PROJECT);
    const notify = (text: string) => {
        answer = text;
    };
    const ctx = { ...base, mode, hasUI: mode !== "json", ui: { ...base.ui, notify } };
    const command = fake.commands.get("eidnara-memory-mark") as {
        handler: (args: string, ctx: unknown) => Promise<void>;
    };
    const deps = { kernelClient, resolveProjectPath: () => "git:project" };
    const textOf = async (tool: { execute: unknown }, args: Record<string, unknown>) => {
        const execute = tool.execute as (...call: unknown[]) => Promise<{
            content: { text?: string }[];
        }>;
        return (await execute("call", args, undefined, undefined, ctx)).content[0]?.text ?? "";
    };
    return {
        // The heading's mark is Pi's.
        command: async (words) => {
            // A command that shows nothing would pass with what the one ahead of it showed.
            answer = "";
            await command.handler(words, ctx);
            return answer.replace(/^## /, "");
        },
        search: (query) => textOf(createEidnaraSearchTool(deps), { query }),
        get: (...objectIds) => textOf(createEidnaraMemoryTool(deps), { action: "get", objectIds }),
    };
}

describe("an_earlier_id_at_each_door", () => {
    it.each(EARLIER_ID_ROWS)("Pi: %s", async (_kind, open, answers, sent, asked = EARLIER) => {
        const transport = open();
        const row = await answersAndSent(doorsOf(transport), transport, asked);
        expect(row.answers).toEqual(answers);
        expect(row.sent).toMatchObject(sent);
    });
});

describe("a_mark_under_an_earlier_id_writes_nothing", () => {
    it.each(["", " --yes"])("Pi: mark_stale ID%s", async (flag) => {
        const transport = revisedOnce();
        const answer = await doorsOf(transport).command(`mark_stale ${EARLIER}${flag}`);
        expect(commitsSent(transport)).toEqual([true]);
        expect(transport.kernel.receipts.size).toBe(0);
        expect(answer).toContain(SENTENCE);
        expect(answer.split("\n")).toContain(`/eidnara-memory-mark mark_stale ${NEWEST}`);
    });

    it.each(
        MARKS,
    )("Pi: %s ID%s, whose rule a typed statement replaced", async (event, evidence) => {
        const transport = revisedOnce(TYPED);
        const doors = doorsOf(transport);
        const line = `${event} ${EARLIER}${evidence} --yes`;
        const answer = await doors.command(line);
        // However often it is sent.
        expect(await doors.command(line)).toBe(answer);
        expect(commitsSent(transport)).toEqual([true, true]);
        expect(transport.kernel.receipts.size).toBe(0);
        expect(answer).toContain(`\n${REPLACED}\n`);
        expect(answer).toEndWith(
            `\n${AS_WELL}\n/eidnara-memory-mark ${event} ${NEWEST}${evidence}`,
        );
    });

    it.each([
        ["tui", "the tool wrote", {}, SENTENCE],
        ["rpc", "the tool wrote", {}, SENTENCE],
        ["json", "the tool wrote", {}, SENTENCE],
        ["tui", "a person typed", TYPED, REPLACED],
        ["json", "a person typed", TYPED, REPLACED],
    ] as const)("Pi: the session keeps none of the memory's text: %s, %s", async (mode, _writer, head, sentence) => {
        const entries: string[] = [];
        const doors = doorsOf(revisedOnce(head), mode, entries);
        const answer = await doors.command(`mark_stale ${EARLIER}`);
        // The events of the JSON mode are its only output, and each entry is one.
        expect(answer.includes("Run clippy with --locked.")).toBe(mode !== "json");
        expect(entries).toHaveLength(mode === "rpc" ? 0 : 1);
        for (const entry of entries) {
            expect(entry).toContain(sentence);
            expect(entry).toContain(`/eidnara-memory-mark mark_stale ${NEWEST}`);
            expect(entry).not.toContain("clippy");
        }
    });
});

// Seat h429's finding, at Pi's doors: an id that was copied with the marks of the line that showed it.
describe("an_id_copied_with_the_marks_of_its_line", () => {
    /** The newest version's row as the list prints it, as the table's answers for a typed correction hold it. */
    const ROW = `- ${NEWEST}\n  block: User stated: Run clippy with --locked.`;

    // Rejects a door that answers such a word as an id of no memory, and one that writes under an id nobody typed.
    it.each([
        ["the quotes of a JSON line", `"${NEWEST}"`],
        ["the period of the sentence that names it", `${NEWEST}.`],
        ["capitals", NEWEST.toUpperCase()],
    ])("Pi: with %s, each door answers for the memory and writes nothing", async (_marks, word) => {
        const transport = revisedOnce(TYPED);
        const { command } = doorsOf(transport);
        for (const door of ["list", "show", "mark_stale"]) {
            const answer = await command(`${door} ${word}`);
            expect(answer).toContain(ROW);
            expect(answer).not.toContain("A rejected memory is not listed");
            expect(answer).not.toContain("invalid:not_found");
        }
        expect(commitsSent(transport).every((isPreview) => isPreview)).toBe(true);
        expect(transport.kernel.receipts.size).toBe(0);
    });
});
