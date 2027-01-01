import { describe, expect, it, spyOn } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { parseCacheTtlMs } from "../../hooks/context/event-resolvers";
import removedKeys from "../__fixtures__/removed-keys.json";
import {
    assertKnownConfigKeys,
    DEFAULT_HISTORY_BUDGET_PERCENTAGE,
    DEFAULT_HISTORY_SUMMARIZER_TIMEOUT_MS,
    dropRemovedConfigKeys,
    type EidnaraConfig,
    EidnaraConfigSchema,
    REMOVED_CONFIG_KEYS,
    shownFilePath,
    shownPlainText,
    UnknownConfigKeyError,
} from "./eidnara";

describe("EidnaraConfigSchema", () => {
    describe("defaults", () => {
        it("applies defaults for an empty config", () => {
            const result = EidnaraConfigSchema.parse({});

            expect(result).toMatchObject({
                enabled: true,
                allow_home_project: false,
                fail_closed_blocking: true,
                storage: { enforce_private_permissions: true },
                cache_ttl: "5m",
                prompt_surface: { default: "full" },
                execute_threshold_percentage: 65,
                protected_tags: 20,
                clear_reasoning_age: 50,
                history_budget_percentage: DEFAULT_HISTORY_BUDGET_PERCENTAGE,
                history_summarizer_timeout_ms: DEFAULT_HISTORY_SUMMARIZER_TIMEOUT_MS,
                memory: {
                    enabled: true,
                    injection_budget_tokens: 4000,
                    auto_promote: true,
                    retrieval_count_promotion_threshold: 3,
                },
                todowrite: {
                    enabled: true,
                    overlay: true,
                },
            });
            expect(result.history_summarizer).toBeUndefined();
            expect(result.context_researcher).toBeUndefined();
            expect(result.pi).toBeUndefined();
        });

        it("accepts a project_docs.files list of strings and nothing else in the block", () => {
            expect(EidnaraConfigSchema.parse({}).project_docs).toBeUndefined();
            expect(
                EidnaraConfigSchema.parse({ project_docs: { files: ["docs/A.md"] } }).project_docs,
            ).toEqual({ files: ["docs/A.md"] });
            expect(
                EidnaraConfigSchema.safeParse({ project_docs: { files: "docs/A.md" } }).success,
            ).toBe(false);
            expect(EidnaraConfigSchema.safeParse({ project_docs: { files: [1] } }).success).toBe(
                false,
            );
            expect(
                EidnaraConfigSchema.safeParse({ project_docs: { files: [], extra: 1 } }).success,
            ).toBe(false);
        });

        it("keeps source capture off unless the key enables it", () => {
            expect(EidnaraConfigSchema.parse({}).source_capture).toEqual({ enabled: false });
            expect(EidnaraConfigSchema.parse({ source_capture: {} }).source_capture).toEqual({
                enabled: false,
            });
            expect(
                EidnaraConfigSchema.parse({ source_capture: { enabled: true } }).source_capture,
            ).toEqual({ enabled: true });
            expect(
                EidnaraConfigSchema.safeParse({ source_capture: { enabled: "yes" } }).success,
            ).toBe(false);
            expect(
                EidnaraConfigSchema.safeParse({ source_capture: { enabled: true, extra: 1 } })
                    .success,
            ).toBe(false);
        });

        it("keeps contradiction candidates off unless the key enables it", () => {
            const parse = (value: unknown) =>
                EidnaraConfigSchema.safeParse({ contradiction_candidates: value });
            expect(EidnaraConfigSchema.parse({}).contradiction_candidates).toEqual({
                enabled: false,
            });
            expect(parse({}).data?.contradiction_candidates).toEqual({ enabled: false });
            expect(parse({ enabled: true }).data?.contradiction_candidates).toEqual({
                enabled: true,
            });
            expect(parse({ enabled: "yes" }).success).toBe(false);
            expect(parse({ enabled: true, extra: 1 }).success).toBe(false);
        });

        it("keeps the memory reviewer off and contesting unless its keys say otherwise", () => {
            const parse = (value: unknown) =>
                EidnaraConfigSchema.safeParse({ memory_reviewer: value });
            const off = { enabled: false, apply: "contest", review: "session" };
            expect(EidnaraConfigSchema.parse({}).memory_reviewer).toEqual(off);
            expect(parse({}).data?.memory_reviewer).toEqual(off);
            expect(
                parse({ enabled: true, model: "provider/model", apply: "contest" }).data
                    ?.memory_reviewer,
            ).toEqual({
                enabled: true,
                model: "provider/model",
                apply: "contest",
                review: "session",
            });
            expect(parse({ enabled: true, apply: "apply" }).data?.memory_reviewer).toEqual({
                enabled: true,
                apply: "apply",
                review: "session",
            });
            expect(
                parse({ enabled: true, classifier: "typesafe/jev-latest" }).data?.memory_reviewer,
            ).toEqual({
                enabled: true,
                apply: "contest",
                classifier: "typesafe/jev-latest",
                review: "session",
            });
            expect(parse({ classifier: 1 }).success).toBe(false);
            expect(
                parse({ enabled: true, stage1_model: "provider/small", apply: "propose" }).data
                    ?.memory_reviewer,
            ).toEqual({
                enabled: true,
                stage1_model: "provider/small",
                apply: "propose",
                review: "session",
            });
            expect(parse({ enabled: true, review: "memory" }).data?.memory_reviewer).toEqual({
                enabled: true,
                apply: "contest",
                review: "memory",
            });
            expect(parse({ review: "off" }).success).toBe(false);
            expect(parse({ stage1_model: 1 }).success).toBe(false);
            expect(parse({ enabled: "yes" }).success).toBe(false);
            expect(parse({ apply: "always" }).success).toBe(false);
            expect(parse({ enabled: true, extra: 1 }).success).toBe(false);
        });

        it("judges a memory reviewer model value as the daemon does", () => {
            const fixture = JSON.parse(
                readFileSync(
                    join(
                        import.meta.dir,
                        "..",
                        "__fixtures__",
                        "memory-reviewer-model-parity.json",
                    ),
                    "utf-8",
                ),
            ) as { rows: { value: string; verdict: "named" | "unset" | "refused" }[] };
            expect(fixture.rows.length).toBeGreaterThan(0);
            for (const { value, verdict } of fixture.rows) {
                for (const key of ["model", "stage1_model", "classifier"]) {
                    const parsed = EidnaraConfigSchema.safeParse({
                        memory_reviewer: { enabled: true, [key]: value },
                    });
                    expect(`${key}=${JSON.stringify(value)}: ${parsed.success}`).toBe(
                        `${key}=${JSON.stringify(value)}: ${verdict !== "refused"}`,
                    );
                }
            }
        });

        it("keeps the verifier off unless the key enables it", () => {
            const parse = (value: unknown) => EidnaraConfigSchema.safeParse({ verifier: value });
            expect(EidnaraConfigSchema.parse({}).verifier).toEqual({ enabled: false });
            expect(parse({}).data?.verifier).toEqual({ enabled: false });
            expect(parse({ enabled: true }).data?.verifier).toEqual({ enabled: true });
            expect(parse({ enabled: "yes" }).success).toBe(false);
            expect(parse({ enabled: true, extra: 1 }).success).toBe(false);
        });
    });

    describe("budget configuration", () => {
        it("accepts 90% execute thresholds and rejects 91%", () => {
            expect(
                EidnaraConfigSchema.safeParse({ execute_threshold_percentage: 90 }).success,
            ).toBe(true);
            expect(
                EidnaraConfigSchema.safeParse({ execute_threshold_percentage: 91 }).success,
            ).toBe(false);
        });

        it("accepts numeric and per-model output reserves including zero", () => {
            expect(EidnaraConfigSchema.parse({ output_reserve: 0 }).output_reserve).toBe(0);
            expect(
                EidnaraConfigSchema.parse({
                    output_reserve: { default: 16_384, "google/gemini": 0 },
                }).output_reserve,
            ).toEqual({ default: 16_384, "google/gemini": 0 });
            expect(EidnaraConfigSchema.safeParse({ output_reserve: -1 }).success).toBe(false);
        });
    });

    describe("valid config", () => {
        it("parses an enabled config without stale reduction-specific keys", () => {
            const input = {
                enabled: true,
                allow_home_project: false,
                fail_closed_blocking: true,
                toast_duration_ms: 5000,
                cache_ttl: "10m",
                prompt_surface: { default: "full" },
                protected_tags: 3,
                execute_threshold_percentage: 75,
                clear_reasoning_age: 60,
                history_budget_percentage: 0.2,
                history_summarizer_timeout_ms: 360_000,
                commit_cluster_trigger: {
                    enabled: true,
                    min_clusters: 3,
                },
                sqlite: {
                    cache_size_mb: 64,
                    mmap_size_mb: 0,
                },
                storage: {
                    enforce_private_permissions: false,
                },
                system_prompt_injection: {
                    enabled: true,
                    skip_signatures: ["<!-- eidnara: skip -->"],
                },
                temporal_awareness: false,
                keep_subagents: false,
                todowrite: {
                    enabled: false,
                    overlay: false,
                },
                smart_drops: false,
                shadow_embedding: {
                    enabled: false,
                },
                source_capture: {
                    enabled: false,
                },
                contradiction_candidates: {
                    enabled: false,
                },
                verifier: {
                    enabled: false,
                },
                memory_reviewer: {
                    enabled: false,
                    apply: "contest",
                    review: "session",
                },
                terse_text_compression: {
                    enabled: false,
                    min_chars: 500,
                },
                memory: {
                    enabled: true,
                    injection_budget_tokens: 4000,
                    auto_inject: { enabled: true },
                    auto_promote: true,
                    auto_capture: true,
                    statement_reading: { enabled: false, changes: false },
                    retrieval_count_promotion_threshold: 3,
                    auto_search: {
                        enabled: false,
                        score_threshold: 0.6,
                        min_prompt_chars: 20,
                    },
                    git_commit_indexing: {
                        enabled: false,
                        since_days: 365,
                        max_commits: 2000,
                    },
                },
                pi: {
                    subagent_extensions: ["@example/provider", "./extensions/local.ts"],
                },
                context_researcher: {
                    disable: false,
                    model: "qwen-test",
                    fallback_models: ["qwen-fallback"],
                    temperature: 0.1,
                    variant: "fast",
                    timeout_ms: 12_000,
                    system_prompt: "Custom prompt",
                },
                compaction: {
                    enabled: true,
                    edits: false,
                },
            } satisfies EidnaraConfig;

            const result = EidnaraConfigSchema.parse(input);

            expect(result).toEqual(input);
        });

        it("accepts a boolean storage permission policy and rejects non-booleans", () => {
            expect(
                EidnaraConfigSchema.parse({
                    storage: { enforce_private_permissions: false },
                }).storage.enforce_private_permissions,
            ).toBe(false);
            expect(
                EidnaraConfigSchema.safeParse({
                    storage: { enforce_private_permissions: "false" },
                }).success,
            ).toBe(false);
        });

        it("applies context_researcher defaults when the object is present", () => {
            const result = EidnaraConfigSchema.parse({
                context_researcher: {
                    model: "github-copilot/gpt-5.4",
                },
            });

            expect(result.context_researcher).toEqual({
                model: "github-copilot/gpt-5.4",
                timeout_ms: 30000,
            });
        });

        it("accepts disable on hidden agents without deprecated enabled", () => {
            const result = EidnaraConfigSchema.parse({
                history_summarizer: { disable: true },
                context_researcher: { disable: true },
            });

            expect(result.history_summarizer?.disable).toBe(true);
            expect(result.context_researcher?.disable).toBe(true);
            expect("enabled" in (result.context_researcher as Record<string, unknown>)).toBe(false);
        });

        it("has no transform_mode: the daemon transform is the only transform", () => {
            expect("transform_mode" in EidnaraConfigSchema.parse({})).toBe(false);
            expect(() => assertKnownConfigKeys({ transform_mode: "rust" })).toThrow(
                /Unknown Eidnara configuration key/,
            );
            const raw: Record<string, unknown> = { transform_mode: "ts", enabled: true };
            expect(dropRemovedConfigKeys(raw)).toEqual([REMOVED_CONFIG_KEYS.transform_mode]);
            expect(raw).toEqual({ enabled: true });
            expect(dropRemovedConfigKeys(raw)).toEqual([]);
        });

        it("drops the keys that the daemon passes over", () => {
            expect(Object.keys(REMOVED_CONFIG_KEYS)).toEqual(removedKeys);
        });

        it("names the file and every unknown key path the written file spells", () => {
            const raw = { memory: { future_memory_option: 1 }, future_flag: true };
            let error: unknown;
            try {
                assertKnownConfigKeys(raw, {
                    path: "/home/u/.config/eidnara/eidnara.jsonc",
                    writtenText: JSON.stringify(raw),
                    tokensSubstituted: true,
                });
            } catch (caught) {
                error = caught;
            }
            expect(error).toBeInstanceOf(UnknownConfigKeyError);
            const refusal = error as UnknownConfigKeyError;
            expect(refusal.configPath).toBe("/home/u/.config/eidnara/eidnara.jsonc");
            expect([...refusal.keys].sort()).toEqual([
                "future_flag",
                "memory.future_memory_option",
            ]);
            expect(refusal.unknownKeyCount).toBe(2);
            expect(refusal.message).toMatch(
                /^Unknown Eidnara configuration keys "[^"]+", "[^"]+" in \/home\/u\/\.config\/eidnara\/eidnara\.jsonc\. Remove or rename the keys, or update Eidnara to a version that recognizes them\.$/,
            );
        });

        it("withholds a key the written file does not spell", () => {
            expect(() =>
                assertKnownConfigKeys(
                    { "resolved-secret-value": 1 },
                    {
                        path: "/c/eidnara.jsonc",
                        writtenText: '{"{env:SECRET_NAME}": 1}',
                        tokensSubstituted: true,
                    },
                ),
            ).toThrow(
                'Unknown Eidnara configuration key "<key>" in /c/eidnara.jsonc. Remove or rename the key',
            );
            expect(() => assertKnownConfigKeys({ "resolved-secret-value": 1 })).toThrow(
                /^Unknown Eidnara configuration key\. Remove or rename the key/,
            );
            expect(() => assertKnownConfigKeys({ enabled: "yes" })).not.toThrow();
        });

        it("returns the one parse it ran when every key is known", () => {
            const valid = assertKnownConfigKeys({ enabled: false });
            expect(valid.success && valid.data.enabled).toBe(false);
            const invalid = assertKnownConfigKeys({ enabled: "yes" });
            expect(invalid.success).toBe(false);
            if (!invalid.success) {
                expect(Object.keys(invalid.error)).toEqual(["issues"]);
                expect("message" in invalid.error).toBe(false);
                expect(invalid.error.issues.map((issue) => issue.path)).toEqual([["enabled"]]);
            }
        });

        const RAW_DISPLAY_UNSAFE =
            /[\p{Cc}\p{Cf}\p{Cs}\p{Zl}\p{Zp}\p{Default_Ignorable_Code_Point}]|(?! )\p{Zs}/u;

        function refusal(
            raw: Record<string, unknown>,
            writtenText: string,
            path = "/c/e.jsonc",
            tokensSubstituted = true,
        ) {
            try {
                assertKnownConfigKeys(raw, { path, writtenText, tokensSubstituted });
            } catch (error) {
                expect(error).toBeInstanceOf(UnknownConfigKeyError);
                return error as UnknownConfigKeyError;
            }
            throw new Error("assertKnownConfigKeys accepted the config");
        }

        it("renders, escapes, and caps raw unknown-key groups in the constructor", () => {
            const long = "y".repeat(100);
            const raw = { memory: { "x\u001b[2J": 1, [long]: 1 } };
            const error = new UnknownConfigKeyError(
                [{ parentPath: ["memory"], keys: ["x\u001b[2J", long] }],
                {
                    path: "/srv/cfg/eidnara.jsonc",
                    writtenText: JSON.stringify(raw),
                    tokensSubstituted: true,
                },
            );
            expect(error.keys).toEqual(["memory.x\\u001b[2J", `memory.${"y".repeat(48)}…`]);
            expect(error.unknownKeyCount).toBe(2);
            expect(error.message).not.toMatch(RAW_DISPLAY_UNSAFE);

            const bare = new UnknownConfigKeyError([{ parentPath: [], keys: ["raw-secret"] }]);
            expect(bare.configPath).toBeUndefined();
            expect(bare.keys).toEqual([]);
            expect(bare.unknownKeyCount).toBe(1);
            expect(bare.message).not.toContain("raw-secret");
        });

        it("withholds a substituted ancestor and every name below it", () => {
            const error = refusal(
                { command: { "resolved-secret-value": { template: "t", bogus: 1 } } },
                '{"command": {"{env:S}": {"template": "t", "bogus": 1}}}',
            );
            expect(error.keys).toEqual(["command.<key>.<key>"]);
            expect(error.message).not.toContain("resolved-secret-value");
        });

        it("withholds a substituted key whose resolved text sits elsewhere in the written file", () => {
            const error = refusal(
                {
                    "resolved-secret-value": 1,
                    disabled_hooks: ["resolved-secret-value"],
                    command: {
                        "resolved-secret-value": { template: "say resolved-secret-value now" },
                    },
                },
                `{
                    // "resolved-secret-value"
                    "{env:S}": 1,
                    "disabled_hooks": ["resolved-secret-value"],
                    "command": {
                        "resolved-secret-value": { "template": "say resolved-secret-value now" }
                    }
                }`,
            );
            expect(error.keys).toEqual(["<key>"]);
            expect(error.message).not.toContain("resolved-secret-value");
        });

        it("withholds a literal name when a token key in the same object can resolve to it, in either order", () => {
            const resolved = { command: { alpha: { template: "t", typo: 1 } } };
            for (const written of [
                '{"command": {"alpha": {"template": "t"}, "{env:NAME}": {"template": "t", "typo": 1}}}',
                '{"command": {"{env:NAME}": {"template": "t"}, "alpha": {"template": "t", "typo": 1}}}',
            ]) {
                const error = refusal(resolved, written);
                expect([written, error.keys]).toEqual([written, ["command.<key>.<key>"]]);
                expect(error.message).not.toContain("alpha");
            }
        });

        it("shows a name beside a token key in a tier that leaves tokens literal", () => {
            const raw = {
                command: { "{env:NAME}": { template: "t" }, alpha: { template: "t", typo: 1 } },
            };
            const error = refusal(raw, JSON.stringify(raw), "/c/e.jsonc", false);
            expect(error.keys).toEqual(["command.alpha.typo"]);
        });

        it("shows a literal key written with a JSON escape by its decoded name", () => {
            const error = refusal(
                { memory: { future_flag: 1 } },
                '{"memory": {"futur\\u0065_flag": 1}}',
            );
            expect(error.keys).toEqual(["memory.future_flag"]);
        });

        it("withholds every name when the written text does not parse and says why", () => {
            const error = refusal({ memory: { future_flag: 1 } }, '{"memory": {"future_flag": 1}');
            expect(error.keys).toEqual(["<key>.<key>"]);
            expect(error.message).toBe(
                'Unknown Eidnara configuration key "<key>.<key>" in /c/e.jsonc. Key names are withheld because ' +
                    "the file is not valid JSONC before {env:} and {file:} substitution. Remove or rename the key, " +
                    "or update Eidnara to a version that recognizes it.",
            );
            const parsed = refusal({ "resolved-secret-value": 1 }, '{"{env:S}": 1}');
            expect(parsed.message).not.toContain("withheld");
            expect(
                new UnknownConfigKeyError([{ parentPath: [], keys: ["k"] }]).message,
            ).not.toContain("withheld");
        });

        it("escapes control, separator, and bidi characters in a key and in the file path", () => {
            const key = 'k\u001b[31m\n\u0085\u007f\u2028\u202e\u2066"\\';
            const error = refusal(
                { [key]: 1 },
                JSON.stringify({ [key]: 1 }),
                "/srv/cfg/\u001b]52;c;x\u0007/eidnara.jsonc",
            );
            expect(error.keys).toEqual([
                'k\\u001b[31m\\n\\u0085\\u007f\\u2028\\u202e\\u2066\\"\\\\',
            ]);
            expect(error.message).toContain("/srv/cfg/\\u001b]52;c;x\\u0007/eidnara.jsonc");
            expect(error.message).not.toMatch(RAW_DISPLAY_UNSAFE);
        });

        it("escapes a paragraph separator and a format character above U+FFFF in a key and in the file path", () => {
            const key = "a\u2029b\u{e0041}c";
            const error = refusal(
                { [key]: 1 },
                JSON.stringify({ [key]: 1 }),
                "/srv/cfg/\u2029\u{e0041}/eidnara.jsonc",
            );
            expect(error.keys).toEqual(["a\\u2029b\\u{e0041}c"]);
            expect(error.message).toContain(" in /srv/cfg/\\u2029\\u{e0041}/eidnara.jsonc.");
            expect(error.message).not.toMatch(RAW_DISPLAY_UNSAFE);
        });

        it("escapes non-ASCII spaces and default-ignorable code points and keeps ASCII spaces and letters", () => {
            const key = "mem ory\u00a0x\ufe0f\u3000\u3164é漢";
            const error = refusal(
                { [key]: 1 },
                JSON.stringify({ [key]: 1 }),
                "/srv/my cfg/\u00a0\ufe0f/eidnara.jsonc",
            );
            expect(error.keys).toEqual(["mem ory\\u00a0x\\ufe0f\\u3000\\u3164é漢"]);
            expect(error.message).toContain(" in /srv/my cfg/\\u00a0\\ufe0f/eidnara.jsonc.");
            expect(error.message).not.toMatch(RAW_DISPLAY_UNSAFE);
        });

        // The list alone shows a joiner as written: in a path or a notice it can hide a name.
        it("escapes a joiner between two letters in a file path and in a notice", () => {
            expect(shownFilePath("/srv/a\u200Db")).toBe("/srv/a\\u200db");
            expect(shownPlainText("a\u200Db", 90)).toBe("a\\u200db");
        });

        it("names five key paths and counts the rest when thousands of keys are unknown", () => {
            const raw = Object.fromEntries(
                Array.from({ length: 5000 }, (_, index) => [`k${index}`, 1]),
            );
            const error = refusal(raw, JSON.stringify(raw));
            expect(error.keys).toEqual(["k0", "k1", "k2", "k3", "k4"]);
            expect(error.message).toContain('"k4" and 4995 more in /c/e.jsonc.');
            expect(error.message.length).toBeLessThan(2048);
        });

        it("caps shown key paths across many objects that each hold one unknown key", () => {
            const command = Object.fromEntries(
                Array.from({ length: 3000 }, (_, index) => [
                    `c${index}`,
                    { template: "t", bogus: 1 },
                ]),
            );
            const raw = { command };
            const error = refusal(raw, JSON.stringify(raw));
            expect(error.keys).toHaveLength(5);
            expect(error.unknownKeyCount).toBe(3000);
            expect(error.message).toContain(" and 2995 more in /c/e.jsonc.");
            expect(error.message.length).toBeLessThan(2048);
        });

        it("shares the five-path cap between two objects and counts the omitted path", () => {
            const raw = {
                command: {
                    a: { template: "t", f1: 1, f2: 1, f3: 1 },
                    b: { template: "t", g1: 1, g2: 1, g3: 1 },
                },
            };
            const error = refusal(raw, JSON.stringify(raw));
            const all = ["a.f1", "a.f2", "a.f3", "b.g1", "b.g2", "b.g3"].map(
                (path) => `command.${path}`,
            );
            expect(error.keys).toHaveLength(5);
            const omitted = all.filter((path) => !error.keys.includes(path));
            expect(omitted).toHaveLength(1);
            expect(error.message).toContain(" and 1 more in /c/e.jsonc.");
            expect(error.message).not.toContain(`"${omitted[0]}"`);
        });

        it("truncates a very long key name and a long ancestor shared by many unknown fields", () => {
            const long = "x".repeat(200_000);
            const single = refusal({ [long]: 1 }, JSON.stringify({ [long]: 1 }));
            expect(single.keys).toEqual([`${"x".repeat(48)}…`]);
            expect(single.message.length).toBeLessThan(2048);

            const fields = Object.fromEntries(
                Array.from({ length: 2000 }, (_, index) => [`f${index}`, 1]),
            );
            const raw = { command: { [long]: { template: "t", ...fields } } };
            const nested = refusal(raw, JSON.stringify(raw));
            expect(nested.keys).toHaveLength(5);
            expect(nested.keys[0]).toBe(`command.${"x".repeat(48)}….f0`);
            expect(nested.message).toContain("and 1995 more");
            expect(nested.message.length).toBeLessThan(2048);
        });

        it("truncates a key and a file path after escaping, when only their escaped forms exceed the limits", () => {
            const key = "\u0001".repeat(10);
            const path = `/srv/cfg/${"\u0001".repeat(50)}/eidnara.jsonc`;
            const error = refusal({ [key]: 1 }, JSON.stringify({ [key]: 1 }), path);
            expect(error.keys).toEqual([`${"\\u0001".repeat(8)}…`]);
            expect(error.message).toContain(` in …${"\\u0001".repeat(40)}/eidnara.jsonc.`);
            expect(error.message).not.toContain("/srv/cfg");
        });

        it("keeps the tail of a long file path", () => {
            const path = `/${"d".repeat(1000)}/.eidnara/eidnara.jsonc`;
            const error = refusal({ future_flag: 1 }, '{"future_flag": 1}', path);
            expect(error.configPath).toBe(path);
            expect(error.message).toContain(`in …${"d".repeat(233)}/.eidnara/eidnara.jsonc.`);
            expect(error.message.length).toBeLessThan(2048);
        });

        it("keeps an escaped control character in the shown tail of a long file path", () => {
            const path = `/${"d".repeat(1000)}/x\u0007y/eidnara.jsonc`;
            const error = refusal({ future_flag: 1 }, '{"future_flag": 1}', path);
            expect(error.message).toContain(` in …${"d".repeat(233)}/x\\u0007y/eidnara.jsonc.`);
        });

        it("shows a file path of 256 units whole and clips one of 257 units", () => {
            const exact = `/${"e".repeat(241)}/eidnara.jsonc`;
            expect(exact).toHaveLength(256);
            expect(refusal({ f: 1 }, '{"f": 1}', exact).message).toContain(` in ${exact}.`);
            const over = `/${exact}`;
            expect(refusal({ f: 1 }, '{"f": 1}', over).message).toContain(` in …${exact}.`);
        });

        it("keeps whole code points where the shown tail of a file path meets a surrogate pair", () => {
            const split = `/srv/\u{1f600}${"a".repeat(256)}`;
            const splitMessage = refusal({ f: 1 }, '{"f": 1}', split).message;
            expect(splitMessage).toContain(` in …${"a".repeat(256)}.`);
            expect(splitMessage).not.toMatch(/\\ud[89a-f]/);

            const fits = `/srv/\u{1f600}${"a".repeat(254)}`;
            expect(refusal({ f: 1 }, '{"f": 1}', fits).message).toContain(
                ` in …\u{1f600}${"a".repeat(254)}.`,
            );

            const escaped = `/srv/\u{e0041}${"a".repeat(247)}`;
            expect(refusal({ f: 1 }, '{"f": 1}', escaped).message).toContain(
                ` in …\\u{e0041}${"a".repeat(247)}.`,
            );
        });

        it("builds the refusal without serializing the issue list, while the message of the schema's own error does", () => {
            const long = "k".repeat(4096);
            const raw = {
                enabled: "yes",
                protected_tags: "many",
                command: { [long]: { template: 1, bogus: 1 } },
            };
            const written = JSON.stringify(raw);
            const stringify = spyOn(JSON, "stringify");
            const issueLists = () =>
                stringify.mock.results.filter(({ value }) => String(value).includes(long)).length;
            let error: UnknownConfigKeyError;
            let gateSerializations: number;
            let schemaSerializations: number;
            try {
                error = refusal(raw, written);
                gateSerializations = issueLists();
                // Zod builds the message of its own error when the message is first read.
                void EidnaraConfigSchema.safeParse(raw).error?.message;
                schemaSerializations = issueLists();
            } finally {
                stringify.mockRestore();
            }
            expect(gateSerializations).toBe(0);
            expect(schemaSerializations).toBeGreaterThan(0);
            expect(error).toBeInstanceOf(UnknownConfigKeyError);
            expect(error.keys).toEqual([`command.${"k".repeat(48)}….bogus`]);
        });

        it("rejects removed configuration keys", () => {
            for (const key of [
                "memory_classifier",
                "embedding",
                "auto_update",
                "mural",
                "conditional_notes",
            ]) {
                expect(EidnaraConfigSchema.safeParse({ [key]: {} }).success).toBe(false);
            }
        });

        it("fills the default for a per-model percentage map that omits it", () => {
            expect(
                EidnaraConfigSchema.parse({ execute_threshold_percentage: { "openai/gpt-4": 80 } })
                    .execute_threshold_percentage,
            ).toEqual({ default: 65, "openai/gpt-4": 80 });
            expect(
                EidnaraConfigSchema.parse({
                    execute_threshold_percentage: { default: 70, "openai/gpt-4": 80 },
                }).execute_threshold_percentage,
            ).toEqual({ default: 70, "openai/gpt-4": 80 });
        });

        it("accepts and normalizes 2-letter ISO 639-1 language codes", () => {
            expect(EidnaraConfigSchema.parse({ language: "tr" }).language).toBe("tr");
            expect(EidnaraConfigSchema.parse({ language: "  ES " }).language).toBe("es");
            expect(EidnaraConfigSchema.parse({ language: "ja" }).language).toBe("ja");
        });

        it("rejects language values that are not two letters or do not name a language", () => {
            for (const language of ["english", "Turkish", "tur", "e", "t1", "<x>", "", "zz"]) {
                const result = EidnaraConfigSchema.safeParse({ language });
                expect([language, result.success]).toEqual([language, false]);
                // The shape check aborts before the ISO lookup so a malformed value reports one issue.
                expect([language, result.error?.issues.length]).toEqual([language, 1]);
            }
        });

        it("parses per-model cache_ttl objects", () => {
            const input = {
                cache_ttl: {
                    default: "5m",
                    "claude-3-haiku": "10m",
                    "gpt-4": "2m",
                },
            };

            const result = EidnaraConfigSchema.parse(input);

            expect(result.cache_ttl).toEqual(input.cache_ttl);
        });

        it("parses prompt-surface defaults, routes, and user overrides", () => {
            const promptSurface = {
                default: "light" as const,
                models: {
                    "anthropic/claude/sonnet": "full" as const,
                    "claude-sonnet-4-5": "light" as const,
                    "openai/*": "light" as const,
                },
                guidance_override_path: "./guidance.md",
                tool_descriptions: { eidnara_search: "Search project context" },
            };

            expect(
                EidnaraConfigSchema.parse({ prompt_surface: promptSurface }).prompt_surface,
            ).toEqual(promptSurface);
        });
    });

    describe("validation", () => {
        it("rejects malformed prompt-surface model keys and empty override text", () => {
            const malformedKeys = [
                "",
                "model*",
                "/model",
                "provider/",
                "provider//model",
                "provider/model*",
                "provider/*/nested",
                "provider//model",
                "provider/model/",
                "provider/ model",
                "provider /model",
                " provider/model",
                "provider/model ",
                "*/model",
                "*",
                "\u00a0model",
            ];
            for (const key of malformedKeys) {
                expect([
                    key,
                    EidnaraConfigSchema.safeParse({
                        prompt_surface: { models: { [key]: "light" } },
                    }).success,
                ]).toEqual([key, false]);
            }

            const acceptedKeys = ["gpt-4", "openai/gpt-4", "openai/*", "openai/gpt/4/x", "a b/c d"];
            for (const key of acceptedKeys) {
                expect([
                    key,
                    EidnaraConfigSchema.safeParse({
                        prompt_surface: { models: { [key]: "light" } },
                    }).success,
                ]).toEqual([key, true]);
            }

            expect(
                EidnaraConfigSchema.safeParse({
                    prompt_surface: { guidance_override_path: "  " },
                }).success,
            ).toBe(false);
            expect(
                EidnaraConfigSchema.safeParse({
                    prompt_surface: { tool_descriptions: { eidnara_search: "  " } },
                }).success,
            ).toBe(false);
            expect(
                EidnaraConfigSchema.safeParse({
                    prompt_surface: { tool_descriptions: { "  ": "description" } },
                }).success,
            ).toBe(false);
        });

        it("rejects whitespace-only trimmed path, model, and Pi extension fields but keeps trimming valid ones", () => {
            const blank = [
                { models: { window_overlay_path: "\t" } },
                { host: { connection_file: " " } },
                { pi: { subagent_extensions: ["  "] } },
            ];
            for (const input of blank) {
                expect([input, EidnaraConfigSchema.safeParse(input).success]).toEqual([
                    input,
                    false,
                ]);
            }

            expect(
                EidnaraConfigSchema.parse({ models: { window_overlay_path: " ./o.json " } }).models
                    ?.window_overlay_path,
            ).toBe("./o.json");
            expect(
                EidnaraConfigSchema.parse({ pi: { subagent_extensions: [" ext "] } }).pi
                    ?.subagent_extensions,
            ).toEqual(["ext"]);
        });

        it("accepts protected_tags at both bounds and rejects numeric fields outside their schema ranges", () => {
            expect(EidnaraConfigSchema.parse({ protected_tags: 1 }).protected_tags).toBe(1);
            expect(EidnaraConfigSchema.parse({ protected_tags: 20 }).protected_tags).toBe(20);
            expect(EidnaraConfigSchema.parse({ protected_tags: 100 }).protected_tags).toBe(100);

            const outOfRange = [
                { protected_tags: 0 },
                { protected_tags: 101 },
                { clear_reasoning_age: 9 },
                { history_summarizer_timeout_ms: 59_999 },
                // Seconds in place of milliseconds.
                { context_researcher: { timeout_ms: 30 } },
                { toast_duration_ms: 5 },
                { toast_duration_ms: 499 },
                // The daemon takes no fraction for these, and each pass carries them.
                { terse_text_compression: { min_chars: 750.5 } },
                { protected_tags: 30.5 },
                { clear_reasoning_age: 60.5 },
                { memory: { auto_search: { min_prompt_chars: 20.5 } } },
            ];
            for (const input of outOfRange) {
                expect([input, EidnaraConfigSchema.safeParse(input).success]).toEqual([
                    input,
                    false,
                ]);
            }
            for (const input of [
                { context_researcher: { timeout_ms: 0 } },
                { context_researcher: { timeout_ms: 1_000 } },
                { toast_duration_ms: 0 },
                { toast_duration_ms: 500 },
                { toast_duration_ms: 750.5 },
                { toast_duration_ms: 60_000 },
            ])
                expect([input, EidnaraConfigSchema.safeParse(input).success]).toEqual([
                    input,
                    true,
                ]);
        });

        it("holds a transient tool's name to 256 bytes, where Zod's own length check counts code points", () => {
            const takes = (name: string) =>
                EidnaraConfigSchema.safeParse({ retention: { transient_tools: [name] } }).success;
            // 64 and 129 emoji are 256 and 516 bytes; 86 euro signs are 258 bytes in 86 UTF-16 units.
            expect(takes("\u{1f600}".repeat(64))).toBe(true);
            expect(takes("\u{1f600}".repeat(129))).toBe(false);
            expect(takes("\u20ac".repeat(86))).toBe(false);
        });

        it("takes the two scopes of the transient tools, and no value that the daemon counts as the wider one", () => {
            const takes = (scope: unknown) =>
                EidnaraConfigSchema.safeParse({ retention: { transient_scope: scope } }).success;
            expect(["answer", "session"].map(takes)).toEqual([true, true]);
            expect(["Session", null, true].map(takes)).toEqual([false, false, false]);
        });

        it("takes a cache TTL that the daemon reads as it is meant", () => {
            const takes = (cache_ttl: unknown) =>
                EidnaraConfigSchema.safeParse({ cache_ttl }).success;
            for (const ttl of ["5m", "30s", "1h", " 5m ", "never", "NEVER", "300000", "10000"]) {
                expect([ttl, takes(ttl), takes({ default: "5m", "a/b": ttl })]).toEqual([
                    ttl,
                    true,
                    true,
                ]);
                expect([ttl, parseCacheTtlMs(ttl)]).not.toEqual([ttl, undefined]);
            }
            // A zero is no slipped unit.
            for (const ttl of ["0", "0s", " 0 "])
                expect([
                    takes(ttl),
                    takes({ default: ttl }),
                    takes({ default: "5m", "a/b": ttl }),
                    parseCacheTtlMs(ttl),
                ]).toEqual([true, true, true, 0]);
            // The daemon would read the first three as milliseconds, and take five minutes for each of the others.
            for (const ttl of [
                "5",
                "300",
                "3600",
                "10min",
                "5 m",
                "1d",
                "5M",
                "1.5h",
                "",
                "always",
            ])
                expect([
                    takes(ttl),
                    takes({ default: ttl }),
                    takes({ default: "5m", "a/b": ttl }),
                    ttl,
                ]).toEqual([false, false, false, ttl]);
        });
    });
});
