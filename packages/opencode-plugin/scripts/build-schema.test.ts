import { describe, expect, test } from "bun:test";
import * as fs from "node:fs";
import * as path from "node:path";
import { z } from "zod";
import { isValidLanguageCode } from "../src/agents/language-directive";
import { PROMPT_SURFACE_MODEL_KEY_PATTERN } from "../src/shared/prompt-surface";
import { buildSchema, languageCodePattern } from "./build-schema";

/**
 *
 */
describe("eidnara JSON schema", () => {
    // Same resolution as `main()` in build-schema.ts: repository root, then assets/.
    const rootDir = path.resolve(import.meta.dir, "..", "..", "..");
    const schemaPath = path.join(rootDir, "assets", "eidnara.schema.json");

    test("committed schema matches generator output (run `bun packages/opencode-plugin/scripts/build-schema.ts` if this fails)", () => {
        const committed = fs.readFileSync(schemaPath, "utf-8");
        const regenerated = `${JSON.stringify(buildSchema(), null, 2)}\n`;
        expect(committed).toBe(regenerated);
    });

    test("every top-level Zod config key appears in the schema", async () => {
        const { EidnaraConfigSchema } = await import("../src/config/schema/eidnara");
        // EidnaraConfigSchema wraps its object shape in `.transform()`.
        const def: any = (EidnaraConfigSchema as any)._def ?? (EidnaraConfigSchema as any).def;
        const inner: any = def?.innerType ?? def?.schema ?? EidnaraConfigSchema;
        const shape =
            (inner as any).shape ?? (inner as any)._def?.shape ?? (inner as any).def?.shape;
        const zodKeys =
            typeof shape === "function" ? Object.keys(shape()) : Object.keys(shape ?? {});

        const schema = JSON.parse(fs.readFileSync(schemaPath, "utf-8")) as {
            properties: Record<string, unknown>;
        };
        const schemaKeys = new Set(Object.keys(schema.properties));

        const missing = zodKeys.filter((k) => !schemaKeys.has(k));
        expect(missing).toEqual([]);
    });

    test("experimental is not a published schema property", () => {
        // The in-memory migration relocates `experimental.*` keys, so the
        // published schema must not document the legacy container.
        const schema = JSON.parse(fs.readFileSync(schemaPath, "utf-8")) as {
            properties: Record<string, unknown>;
        };
        expect(schema.properties.experimental).toBeUndefined();
    });

    test("the published pattern of principal refuses a NUL and takes every other character", () => {
        const schema = JSON.parse(fs.readFileSync(schemaPath, "utf-8"));
        const pattern = new RegExp(schema.properties.principal.pattern);
        const taken = ["a\0b", "ä\nb", "alice"].map((name) => pattern.test(name));
        expect(taken).toEqual([false, true, true]);
    });

    test("the published schema refuses the times that the loaders refuse", async () => {
        const { EidnaraConfigSchema } = await import("../src/config/schema/eidnara");
        const { properties } = JSON.parse(fs.readFileSync(schemaPath, "utf-8"));
        const published = {
            toast_duration_ms: z.fromJSONSchema(properties.toast_duration_ms),
            cache_ttl: z.fromJSONSchema(properties.cache_ttl),
            context_researcher: z.fromJSONSchema(properties.context_researcher),
        };
        for (const [key, value, isTaken] of [
            ["toast_duration_ms", 0, true],
            ["toast_duration_ms", 499, false],
            ["toast_duration_ms", 500, true],
            ["toast_duration_ms", 60_001, false],
            ["cache_ttl", "300", false],
            ["cache_ttl", "0", true],
            ["cache_ttl", { "a/b": "10m" }, true],
            ["cache_ttl", { default: "5" }, false],
            ["cache_ttl", { "a/b": "5" }, false],
            ["context_researcher", { timeout_ms: 0 }, true],
            ["context_researcher", { timeout_ms: 30 }, false],
            ["context_researcher", { timeout_ms: 1_000 }, true],
        ] as const)
            expect([
                key,
                value,
                published[key].safeParse(value).success,
                EidnaraConfigSchema.safeParse({ [key]: value }).success,
            ]).toEqual([key, value, isTaken, isTaken]);
    });

    // The loaders put the variable's value in its place first, so they never see such a text.
    test("the published schema takes a reference in the place of a cache time, for one model as well", () => {
        const { properties } = JSON.parse(fs.readFileSync(schemaPath, "utf-8"));
        const published = z.fromJSONSchema(properties.cache_ttl);
        for (const [time, isTaken] of [
            ["{env:EIDNARA_FIXTURE_TTL}", true],
            ["{file:./ttl.txt}", true],
            ["{env:EIDNARA_FIXTURE_TTL}m", true],
            ["{env:}", false],
            ["env:EIDNARA_FIXTURE_TTL", false],
            ["{cmd:date}", false],
        ] as const)
            for (const value of [time, { default: time }, { "a/b": time }])
                expect([value, published.safeParse(value).success]).toEqual([value, isTaken]);
    });

    test("the published language pattern accepts exactly the codes the runtime accepts", () => {
        const pattern = new RegExp(languageCodePattern());
        let mismatches = 0;
        for (let first = 97; first <= 122; first++) {
            for (let second = 97; second <= 122; second++) {
                const code = String.fromCharCode(first) + String.fromCharCode(second);
                for (const variant of [code, code.toUpperCase(), ` ${code} `]) {
                    if (pattern.test(variant) !== isValidLanguageCode(variant)) mismatches++;
                }
            }
        }
        expect(mismatches).toBe(0);
        expect(pattern.test("zz")).toBe(false);
        expect(pattern.test("english")).toBe(false);
        expect(pattern.test(" TR ")).toBe(true);
    });

    test("the per-model percentage map does not require default", () => {
        const schema = buildSchema() as {
            properties: {
                execute_threshold_percentage: {
                    anyOf: Array<{ type: string; required?: string[] }>;
                };
            };
        };
        const object = schema.properties.execute_threshold_percentage.anyOf.find(
            (variant) => variant.type === "object",
        );
        expect(object).toBeDefined();
        expect(object?.required).toBeUndefined();
    });

    test("the top-level keys that are no settings are published, so the closed root accepts them", () => {
        const schema = buildSchema() as {
            additionalProperties: boolean;
            properties: {
                $schema: { type: string };
                disabled_hooks: { type: string; items: { type: string } };
                command: {
                    type: string;
                    additionalProperties: {
                        required: string[];
                        properties: Record<string, unknown>;
                    };
                };
            };
        };

        expect(schema.additionalProperties).toBe(false);
        expect(schema.properties.$schema.type).toBe("string");
        expect(schema.properties.disabled_hooks).toMatchObject({
            type: "array",
            items: { type: "string" },
        });
        expect(schema.properties.command.type).toBe("object");
        expect(schema.properties.command.additionalProperties.required).toEqual(["template"]);
        expect(Object.keys(schema.properties.command.additionalProperties.properties)).toEqual([
            "template",
            "description",
            "agent",
            "model",
            "subtask",
        ]);
    });

    test("runtime string constraints are published as JSON Schema patterns", () => {
        // `z.toJSONSchema` drops `.refine` callbacks and publishes `.trim().min(1)` as a bare
        // `minLength: 1`, so these constraints must stay expressed as `.regex` checks or
        // editors accept values the loader rejects.
        const schema = buildSchema() as {
            properties: {
                language: { pattern?: string };
                models: {
                    properties: { window_overlay_path: { pattern?: string; minLength?: number } };
                };
                host: {
                    properties: { connection_file: { pattern?: string; minLength?: number } };
                };
                pi: {
                    properties: {
                        subagent_extensions: { items: { pattern?: string; minLength?: number } };
                    };
                };
                prompt_surface: {
                    properties: {
                        models: { propertyNames: { pattern?: string } };
                        guidance_override_path: { pattern?: string };
                        tool_descriptions: {
                            propertyNames: { pattern?: string };
                            additionalProperties: { pattern?: string };
                        };
                    };
                };
            };
        };
        const promptSurface = schema.properties.prompt_surface.properties;

        expect(schema.properties.language.pattern).toBe(languageCodePattern());
        expect(promptSurface.models.propertyNames.pattern).toBe(
            PROMPT_SURFACE_MODEL_KEY_PATTERN.source,
        );
        expect(promptSurface.guidance_override_path.pattern).toBe("\\S");
        expect(promptSurface.tool_descriptions.propertyNames.pattern).toBe("\\S");
        expect(promptSurface.tool_descriptions.additionalProperties.pattern).toBe("\\S");

        // Trimmed-then-non-empty strings: `minLength: 1` alone would admit "   ".
        for (const field of [
            schema.properties.models.properties.window_overlay_path,
            schema.properties.host.properties.connection_file,
            schema.properties.pi.properties.subagent_extensions.items,
        ]) {
            expect(field.pattern).toBe("\\S");
            expect(field.minLength).toBeUndefined();
        }
    });
});
