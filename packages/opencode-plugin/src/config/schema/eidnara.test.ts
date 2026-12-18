import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
    assertKnownConfigKeys,
    DEFAULT_HISTORY_BUDGET_PERCENTAGE,
    DEFAULT_HISTORY_SUMMARIZER_TIMEOUT_MS,
    dropRemovedConfigKeys,
    type EidnaraConfig,
    EidnaraConfigSchema,
    REMOVED_CONFIG_KEYS,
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

        it("names the file and every unknown key path the written file spells", () => {
            const raw = { memory: { future_memory_option: 1 }, future_flag: true };
            let error: unknown;
            try {
                assertKnownConfigKeys(raw, {
                    path: "/home/u/.config/eidnara/eidnara.jsonc",
                    writtenText: JSON.stringify(raw),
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
            expect(refusal.message).toMatch(
                /^Unknown Eidnara configuration keys "[^"]+", "[^"]+" in \/home\/u\/\.config\/eidnara\/eidnara\.jsonc\. Remove or rename the keys, or update Eidnara to a version that recognizes them\.$/,
            );
        });

        it("withholds a key the written file does not spell", () => {
            expect(() =>
                assertKnownConfigKeys(
                    { "resolved-secret-value": 1 },
                    { path: "/c/eidnara.jsonc", writtenText: '{"{env:SECRET_NAME}": 1}' },
                ),
            ).toThrow(
                'Unknown Eidnara configuration key "<key>" in /c/eidnara.jsonc. Remove or rename the key',
            );
            expect(() => assertKnownConfigKeys({ "resolved-secret-value": 1 })).toThrow(
                /^Unknown Eidnara configuration key\. Remove or rename the key/,
            );
            expect(() => assertKnownConfigKeys({ enabled: "yes" })).not.toThrow();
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
            ];
            for (const input of outOfRange) {
                expect([input, EidnaraConfigSchema.safeParse(input).success]).toEqual([
                    input,
                    false,
                ]);
            }
        });
    });
});
