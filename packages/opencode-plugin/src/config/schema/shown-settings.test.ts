import { describe, expect, it } from "bun:test";
import { shownSettings } from "./shown-settings";

describe("shownSettings", () => {
    it("shows a switch, a number and a choice, and of every other value that it is set", () => {
        const { settings, unknown } = shownSettings({
            enabled: false,
            history_summarizer: {
                model: "acme/private",
                mode: "subagent",
                temperature: 0.5,
                fallback_models: ["acme/other"],
                permission: { edit: "deny", bash: { "ssh acme": "allow" } },
            },
            disabled_hooks: ["acme"],
            language: "de",
        });
        expect(unknown).toBe(0);
        expect(settings).toEqual([
            { path: "enabled", value: false },
            { path: "history_summarizer.model" },
            { path: "history_summarizer.mode", value: "subagent" },
            { path: "history_summarizer.temperature", value: 0.5 },
            { path: "history_summarizer.fallback_models" },
            { path: "history_summarizer.permission.edit", value: "deny" },
            { path: "history_summarizer.permission.bash" },
            { path: "disabled_hooks" },
            { path: "language" },
        ]);
    });

    it("shows no value of another kind than the schema asks for", () => {
        expect(
            shownSettings({
                enabled: "acme",
                history_summarizer: { mode: "acme", temperature: "acme", model: 48151623 },
                compaction: "acme",
            }).settings,
        ).toEqual([
            { path: "enabled" },
            { path: "history_summarizer.mode" },
            { path: "history_summarizer.temperature" },
            { path: "history_summarizer.model" },
            { path: "compaction" },
        ]);
    });

    it("shows no number that the schema refuses, or that no setting has a use for", () => {
        const long = 4_111_111_111_111_111;
        const shown = {
            protected_tags: 100,
            history_budget_percentage: 0.15,
            history_summarizer_timeout_ms: 86_400_000,
            history_summarizer: { temperature: 2, context_limit_tokens: 2_000_000 },
        };
        expect(shownSettings(shown).settings.map(({ value }) => value)).toEqual([
            100, 0.15, 86_400_000, 2, 2_000_000,
        ]);
        const refused = {
            protected_tags: 101,
            history_budget_percentage: 0.41111,
            history_summarizer_timeout_ms: long,
            clear_reasoning_age: 9,
            history_summarizer: { temperature: -1, context_limit_tokens: 0, maxTokens: long },
            output_reserve: -1,
        };
        const { settings } = shownSettings(refused);
        expect(settings).toHaveLength(8);
        for (const setting of settings) expect(Object.keys(setting)).toEqual(["path"]);
    });

    it("counts a key that the schema does not know, and names a table once for all names of the user's own", () => {
        expect(
            shownSettings({
                acme: 1,
                history_summarizer: { modle: "x", constructor: "x" },
                execute_threshold_percentage: { default: 60, "acme/a": 70, "acme/b": 80 },
            }),
        ).toEqual({
            settings: [
                { path: "execute_threshold_percentage.default", value: 60 },
                { path: "execute_threshold_percentage" },
            ],
            unknown: 3,
        });
    });
});
