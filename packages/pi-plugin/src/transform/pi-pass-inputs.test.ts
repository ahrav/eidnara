import { describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { EidnaraConfigSchema } from "@eidnara/opencode/config/schema/eidnara";
import { promptSurfaceWireFields } from "@eidnara/opencode/shared/prompt-surface-runtime";

import { resolvePiWindowGeometry } from "../pi-context-limit";
import {
    cacheWarmedAt,
    type PiPassFieldsArgs,
    piPassFields,
    projectRelativeDirectory,
} from "./pi-pass-inputs";

type Json = Record<string, unknown>;

const config = EidnaraConfigSchema.parse({});
const promptSurface = promptSurfaceWireFields(undefined, config.prompt_surface, "faux/faux-model");
const geometry = resolvePiWindowGeometry({
    model: { provider: "faux", id: "faux-model", contextWindow: 200_000, maxTokens: 8_192 },
});

function assistant(stopReason: string, usage: Json, timestamp: number): Json {
    return { role: "assistant", content: [], stopReason, usage, timestamp };
}

function fields(
    messages: Json[],
    completedAtMs: (index: number) => number | undefined = () => undefined,
    more: Partial<PiPassFieldsArgs> = {},
) {
    return piPassFields({
        config,
        promptSurface,
        geometry,
        providerId: "faux",
        modelKey: "faux/faux-model",
        systemPromptHash: "",
        reduceRegistered: true,
        todowriteRegistered: false,
        messages,
        completedAtMs,
        now: 2_000,
        ...more,
    });
}

const zero = { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, totalTokens: 0 };

describe("Pi pass usage sample", () => {
    it("keeps the last valid response's pressure past an aborted or unreported response", () => {
        const valid = assistant(
            "stop",
            { input: 40_000, output: 10, cacheRead: 20_000, cacheWrite: 0, totalTokens: 60_010 },
            1_000,
        );
        for (const later of [
            assistant("aborted", zero, 1_500),
            assistant("aborted", { ...zero, input: 5, totalTokens: 5 }, 1_500),
            assistant("stop", zero, 1_500),
        ]) {
            const sent = fields([
                { role: "user", content: "a", timestamp: 900 },
                valid,
                { role: "user", content: "b", timestamp: 1_400 },
                later,
                { role: "user", content: "c", timestamp: 1_900 },
            ]);
            expect(sent.usage).toMatchObject({ current_total_input_tokens: 60_000 });
            expect(sent.prev_response_cache_usage).toEqual({
                cache_read_tokens: 20_000,
                cache_write_tokens: 0,
            });
        }
    });

    it("sends no usage when no response reports a valid count", () => {
        const sent = fields([
            { role: "user", content: "a", timestamp: 900 },
            assistant("aborted", zero, 1_000),
            { role: "user", content: "b", timestamp: 1_900 },
        ]);
        expect(sent.usage).toBeUndefined();
        expect(sent.prev_response_cache_usage).toBeUndefined();
    });
});

// Rejects a plugin that asks for the hint where its configuration says nothing of it, and one that never asks. The daemon
// goes by its own file for the time markers, so the request has no word on them.
it("asks for the search hint only where the loaded configuration turns it on", () => {
    const { memory: _, ...bare } = config;
    const hint = EidnaraConfigSchema.parse({ memory: { auto_search: { enabled: true } } });
    const time = EidnaraConfigSchema.parse({ temporal_awareness: true });
    const sent = [bare as typeof config, config, hint, time].map((config) =>
        fields([], undefined, { config }),
    );
    expect(sent.map((body) => body.auto_search_enabled)).toEqual([false, false, true, false]);
    expect(sent.flatMap(Object.keys).filter((key) => key.includes("temporal"))).toEqual([]);
});

describe("Pi pass previous response time", () => {
    const valid = { input: 10, output: 1, cacheRead: 0, cacheWrite: 0, totalTokens: 11 };

    it("reads the latest response's completion, not its stream start", () => {
        const messages = [
            { role: "user", content: "a", timestamp: 900 },
            assistant("stop", valid, 1_000),
            { role: "user", content: "b", timestamp: 1_900 },
        ];
        const sent = fields(messages, (index) => (index === 1 ? 1_700 : 1));
        expect(sent.prev_response_completed_at_ms).toBe(1_700);
    });

    it("sends none when the latest response's completion is unknown", () => {
        const messages = [
            { role: "user", content: "a", timestamp: 900 },
            assistant("stop", valid, 1_000),
            { role: "user", content: "b", timestamp: 1_900 },
        ];
        expect(fields(messages).prev_response_completed_at_ms).toBeUndefined();
        expect(fields(messages, () => Number.NaN).prev_response_completed_at_ms).toBeUndefined();
    });
});

describe("Pi pass working directory", () => {
    function checkout(): { base: string; project: string; app: string } {
        const base = mkdtempSync(join(tmpdir(), "eidnara-pi-cwd-"));
        const project = join(base, "project");
        const app = join(project, "packages", "app");
        mkdirSync(app, { recursive: true });
        mkdirSync(join(base, "project-two"));
        return { base, project, app };
    }

    it("is the session's directory beneath the project root, with / separators", () => {
        const { base, project, app } = checkout();
        try {
            expect(projectRelativeDirectory(project, project)).toBe("");
            expect(projectRelativeDirectory(project, app)).toBe("packages/app");
            expect(projectRelativeDirectory(`${project}/`, `${app}/`)).toBe("packages/app");
        } finally {
            rmSync(base, { recursive: true, force: true });
        }
    });

    it("names the physical directory of a working directory reached through a link", () => {
        const { base, project, app } = checkout();
        try {
            symlinkSync(app, join(base, "app-link"));
            symlinkSync(project, join(base, "project-link"));
            expect(projectRelativeDirectory(project, join(base, "app-link"))).toBe("packages/app");
            expect(projectRelativeDirectory(join(base, "project-link"), app)).toBe("packages/app");
        } finally {
            rmSync(base, { recursive: true, force: true });
        }
    });

    it("is absent for a directory outside the project root or one that does not resolve", () => {
        const { base, project } = checkout();
        try {
            expect(projectRelativeDirectory(project, base)).toBeUndefined();
            expect(projectRelativeDirectory(project, join(base, "project-two"))).toBeUndefined();
            expect(projectRelativeDirectory(project, join(project, "absent"))).toBeUndefined();
        } finally {
            rmSync(base, { recursive: true, force: true });
        }
    });

    it("is sent when the session's directory is known and left out otherwise", () => {
        const args = {
            config,
            promptSurface,
            geometry,
            providerId: "faux",
            modelKey: "faux/faux-model",
            systemPromptHash: "",
            reduceRegistered: true,
            todowriteRegistered: false,
            messages: [{ role: "user", content: "a", timestamp: 900 }],
            completedAtMs: () => undefined,
            now: 2_000,
        };
        expect(piPassFields({ ...args, workingDirectory: "" }).working_directory).toBe("");
        expect(piPassFields({ ...args, workingDirectory: "packages/app" }).working_directory).toBe(
            "packages/app",
        );
        expect("working_directory" in piPassFields(args)).toBe(false);
    });
});

describe("Pi pass capability fields", () => {
    it("sends memory as off where the configuration says so and not where it says nothing", () => {
        const sent = (memory: unknown) =>
            fields([], undefined, { config: { ...config, memory } as typeof config })
                .memory_enabled;
        expect(sent({ enabled: false })).toBe(false);
        expect([sent({ enabled: true }), sent({}), sent(undefined)]).toEqual([true, true, true]);
        // Pi sets no limit on a whole answer, so its pass never has OpenCode's member.
        expect("provider_timeouts_ms" in fields([], undefined, { config })).toBe(false);
    });

    it.each([
        [true, true],
        [true, false],
        [false, true],
        [false, false],
    ])("reports eidnara_reduce registered %p and todowrite registered %p", (reduce, todo) => {
        const sent = piPassFields({
            config,
            promptSurface,
            geometry,
            providerId: "faux",
            modelKey: "faux/faux-model",
            systemPromptHash: "",
            reduceRegistered: reduce,
            todowriteRegistered: todo,
            messages: [{ role: "user", content: "a", timestamp: 900 }],
            completedAtMs: () => undefined,
            now: 2_000,
        });
        expect(sent.tool_present).toBe(reduce);
        expect(sent.todo_tool_present).toBe(todo);
    });
});

describe("Pi pass cache lifetime", () => {
    const MINUTE = 60_000;
    const cost = { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 };
    const usage = { ...zero, cost };

    it.each([
        ["5m", undefined, "5m"],
        ["5m", 5 * MINUTE, "never"],
        ["5m", 5 * MINUTE + 1, "5m"],
        ["5m", -1, "5m"],
        ["1h", 59 * MINUTE, "never"],
        // The daemon takes five minutes for a lifetime it cannot parse.
        ["soon", 5 * MINUTE, "never"],
        ["soon", 5 * MINUTE + 1, "soon"],
    ] as const)("sends %p, with a refresh %p ms ago, as %p", (cache_ttl, ago, sent) => {
        const now = 100 * MINUTE;
        const cacheWarmedAtMs = ago === undefined ? undefined : now - ago;
        const more = { config: { ...config, cache_ttl }, now, cacheWarmedAtMs };
        expect(fields([], undefined, more).cache_ttl).toBe(sent);
    });

    // Rejects a reader that takes what Eidnara adds to Pi's totals for a refresh, or stops its walk at such an entry.
    it("takes the newest refresh behind the latest answer", () => {
        const manager = SessionManager.inMemory("/project");
        const append = (message: Json) => manager.appendMessage(message as never);
        const spend = (kind: string) => manager.appendUsage(kind, "faux", "faux-model", usage);
        expect(cacheWarmedAt(manager)).toBeUndefined();
        append({ role: "user", content: "run the tests", timestamp: 1 });
        append(assistant("toolUse", usage, 2));
        for (const kind of ["other", "eidnara_extraction", "eidnara_summary"]) spend(kind);
        expect(cacheWarmedAt(manager)).toBeUndefined();
        spend("cache_warm");
        const newest = spend("cache_warm");
        newest.timestamp = "2026-12-22T19:00:00.000Z";
        for (const kind of ["eidnara_summary", "eidnara_extraction"]) spend(kind);
        append({ role: "toolResult", toolCallId: "c", toolName: "t", content: [], timestamp: 3 });
        manager.appendCustomEntry("note", {});
        expect(cacheWarmedAt(manager)).toBe(Date.parse("2026-12-22T19:00:00.000Z"));
        append(assistant("stop", usage, 4));
        append({ role: "user", content: "and now", timestamp: 5 });
        expect(cacheWarmedAt(manager)).toBeUndefined();
    });

    it.each([
        ["a compaction", (m: SessionManager, kept: string) => m.appendCompaction("s", kept, 1)],
        ["a context edit", (m: SessionManager, kept: string) => m.appendContextEdit(kept, null)],
        ["a branch summary", (m: SessionManager) => m.branchWithSummary(m.getLeafId(), "s")],
        ["another model", (m: SessionManager) => m.appendModelChange("faux", "other")],
        ["another thinking level", (m: SessionManager) => m.appendThinkingLevelChange("high")],
        [
            "more entries than it reads",
            (m: SessionManager) => {
                for (let n = 0; n < 256; n += 1) m.appendCustomEntry("note", {});
            },
        ],
    ] as const)("takes no refresh from before %s", (_, append) => {
        const manager = SessionManager.inMemory("/project");
        const answer = manager.appendMessage(assistant("stop", usage, 1) as never);
        const warmed = manager.appendUsage("cache_warm", "faux", "faux-model", usage);
        expect(cacheWarmedAt(manager)).toBe(Date.parse(warmed.timestamp));
        append(manager, answer);
        manager.appendMessage({ role: "user", content: "on", timestamp: 2 } as never);
        expect(cacheWarmedAt(manager)).toBeUndefined();
    });
});

describe("Pi pass budget of the summaries", () => {
    // The bullet "Context management" of README.md states these figures and changes with them.
    it("is 15 percent of what a session may fill behind the room for the answer", () => {
        const wide = resolvePiWindowGeometry({
            model: { provider: "faux", id: "wide", contextWindow: 200_000, maxTokens: 64_000 },
        });
        // A quarter of the window bounds the room for the answer.
        expect(wide?.derivation.reserve).toBe(50_000);
        // 150,000 x 0.65 x 0.15. Without the reserve it would be 19,500.
        expect(fields([], undefined, { geometry: wide }).history_budget_tokens).toBe(14_625);
    });
});
