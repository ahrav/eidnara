import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { isRecord } from "../shared/record-type-guard";
import { KEYS_WITHOUT_EFFECT, keysWithoutEffectText } from "./keys-without-effect";
import { EidnaraConfigSchema, WITHOUT_EFFECT } from "./schema/eidnara";

const ROOT = join(import.meta.dir, "..", "..", "..", "..");
const SCHEMA = JSON.parse(readFileSync(join(ROOT, "assets", "eidnara.schema.json"), "utf-8"));

/** The outermost settings below `block` whose text says that they have no effect. */
function saidWithoutEffect(block: unknown, path: string[] = []): string[] {
    const properties = isRecord(block) && isRecord(block.properties) ? block.properties : {};
    return Object.entries(properties).flatMap(([key, setting]) => {
        const own = [...path, key];
        const said = isRecord(setting) ? String(setting.description) : "";
        return said.startsWith(WITHOUT_EFFECT) ? [own.join(".")] : saidWithoutEffect(setting, own);
    });
}

describe("the settings without effect", () => {
    test("are the ones of which the published schema says so", () => {
        expect(saidWithoutEffect(SCHEMA).sort()).toEqual([...KEYS_WITHOUT_EFFECT].sort());
    });

    test("say so of each key inside five of the blocks, where an editor shows it by itself", () => {
        const { properties } = SCHEMA;
        for (const block of [
            properties.commit_cluster_trigger,
            properties.sqlite,
            properties.storage,
            properties.shadow_embedding,
            properties.memory.properties.git_commit_indexing,
        ]) {
            const inside = Object.values(block.properties);
            expect(inside.length).toBeGreaterThan(0);
            for (const setting of inside)
                expect((setting as { description: string }).description).toStartWith(
                    WITHOUT_EFFECT,
                );
        }
    });

    test("are named by no pointer literal in the daemon's config.rs", () => {
        const daemon = readFileSync(join(ROOT, "crates", "daemon", "src", "config.rs"), "utf-8");
        const read = [...daemon.matchAll(/"\/([A-Za-z_0-9/]+)"/g)].map(([, pointer = ""]) =>
            pointer.replaceAll("/", "."),
        );
        expect(read).toContain("history_summarizer.model");
        expect(
            KEYS_WITHOUT_EFFECT.filter((path) =>
                read.some((pointer) => pointer === path || pointer.startsWith(`${path}.`)),
            ),
        ).toEqual([]);
    });

    test("are named where the user's file sets them, but not where it holds their defaults", () => {
        expect(keysWithoutEffectText(undefined)).toBeUndefined();
        expect(
            keysWithoutEffectText({ history_summarizer: { model: "openai/a", disable: true } }),
        ).toBeUndefined();
        // What `eidnara doctor --force` of an earlier release wrote.
        expect(keysWithoutEffectText(EidnaraConfigSchema.parse({}))).toBeUndefined();
        expect(
            keysWithoutEffectText({
                sqlite: { cache_size_mb: 256, mmap_size_mb: 0 },
                memory: { enabled: false, git_commit_indexing: { enabled: true } },
                storage: { enforce_private_permissions: true },
            }),
        ).toBe(
            "These keys in your configuration have no effect: sqlite, memory.git_commit_indexing.",
        );
    });
});
