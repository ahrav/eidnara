import { describe, expect, it } from "bun:test";
import {
    filesForMode,
    hasLiveTests,
    type ModeManifest,
    validateManifestDocument,
    validateModeManifest,
    validateTestSource,
} from "./validate-mode-manifest";

const validation = validateModeManifest();

function manifestWith(entries: ModeManifest["entries"]): ModeManifest {
    return {
        schema: 1,
        header: "test manifest",
        entries,
    };
}

const VALID_TEST_SOURCE = 'import { it } from "bun:test";\nit("x", () => {});\n';

describe("mode manifest validator", () => {
    it("covers every live e2e test exactly once", () => {
        expect(validation.manifest.entries).toHaveLength(validation.files.length);
        expect(new Set(validation.manifest.entries.map((entry) => entry.path)).size).toBe(
            validation.files.length,
        );
        expect(validation.manifest.entries.map((entry) => entry.path).sort()).toEqual(
            validation.files,
        );
    });

    it("selects every entry for rust; only the Pi entries are Pi tiers", () => {
        expect(filesForMode(validation, "rust")).toEqual(validation.files);
        const tiers = new Map(validation.manifest.entries.map((entry) => [entry.path, entry.tier]));
        for (const path of [
            "tests/bedrock-only-pi.test.ts",
            "tests/compression-fidelity-pi.test.ts",
            "tests/daemon-restart-pi.test.ts",
            "tests/drop-waiting-pi.test.ts",
            "tests/history-edits-pi.test.ts",
            "tests/installed-start.test.ts",
            "tests/key-in-reach.test.ts",
            "tests/keyed-arm-pi.test.ts",
            "tests/memory-epoch-pi.test.ts",
            "tests/off-is-not-read-later-pi.test.ts",
            "tests/other-root-reads-pi.test.ts",
            "tests/pair-memory.test.ts",
            "tests/payload-fused-search.test.ts",
            "tests/payload-gateway-memory.test.ts",
            "tests/pi-capture-emptied-project-file.test.ts",
            "tests/pi-emptied-project-file.test.ts",
            "tests/pi-evicted-text.test.ts",
            "tests/pi-rust-delivery.test.ts",
            "tests/pi-rust-eviction.test.ts",
            "tests/pi-rust-folding.test.ts",
            "tests/pi-smoke.test.ts",
            "tests/pi-todowrite-name.test.ts",
            "tests/retention-scan-admission.test.ts",
            "tests/retention-scan.test.ts",
            "tests/source-capture-pi.test.ts",
            "tests/standing-rules-older-store.test.ts",
            "tests/named-session-pi.test.ts",
            "tests/standing-rules-pi.test.ts",
            "tests/summary-at-the-door.test.ts",
            "tests/start-directory-pi.test.ts",
            "tests/statement-roads-pi.test.ts",
            "tests/two-people-pi.test.ts",
            "tests/typed-capture-pi.test.ts",
            "tests/untyped-prompt-pi.test.ts",
            "tests/whole-history.test.ts",
        ]) {
            expect(tiers.get(path)).toBe("pi-rust");
            tiers.delete(path);
        }
        expect([...tiers.values()].every((tier) => tier === "rust-only")).toBe(true);
    });

    it("fails when a test file lacks an entry", () => {
        const entries = validation.manifest.entries;
        expect(() =>
            validateManifestDocument(manifestWith(entries.slice(0, -1)), validation.files),
        ).toThrow(/missing manifest entries: tests\/whole-history\.test\.ts/);
    });

    it("rejects a duplicated or dead manifest path", () => {
        const entries = validation.manifest.entries;
        expect(() =>
            validateManifestDocument(manifestWith([...entries, entries[0]!]), validation.files),
        ).toThrow(/duplicate manifest entry/);
        expect(() =>
            validateManifestDocument(
                manifestWith([
                    ...entries.slice(0, -1),
                    { ...entries.at(-1)!, path: "tests/not-live.test.ts" },
                ]),
                validation.files,
            ),
        ).toThrow(/dead or out-of-scope/);
    });

    it("rejects unknown tiers and unknown entry fields", () => {
        const entries = validation.manifest.entries;
        expect(() =>
            validateManifestDocument(
                manifestWith([
                    { ...entries[0]!, tier: "both-modes" as never },
                    ...entries.slice(1),
                ]),
                validation.files,
            ),
        ).toThrow(/invalid classification/);
        expect(() =>
            validateManifestDocument(
                manifestWith([
                    { ...entries[0]!, invocation: { rust: true } } as never,
                    ...entries.slice(1),
                ]),
                validation.files,
            ),
        ).toThrow(/must contain path, tier, rationale, contract_refs/);
        expect(() =>
            validateManifestDocument(
                manifestWith([{ ...entries[0]!, contract_refs: [] }, ...entries.slice(1)]),
                validation.files,
            ),
        ).toThrow(/non-empty string-array contract_refs/);
    });

    it("parses each entry's source as a bun:test module", () => {
        const entries = validation.manifest.entries;
        expect(() =>
            validateManifestDocument(manifestWith(entries), validation.files, (path) =>
                path === entries[0]!.path ? "describe(" : VALID_TEST_SOURCE,
            ),
        ).toThrow(/does not parse as TypeScript/);
        expect(() =>
            validateManifestDocument(manifestWith(entries), validation.files, (path) =>
                path === entries[0]!.path ? 'import { x } from "./x";\n' : VALID_TEST_SOURCE,
            ),
        ).toThrow(/does not import bun:test/);
        expect(() => validateTestSource("tests/ok.test.ts", VALID_TEST_SOURCE)).not.toThrow();
    });

    it("tells live tests from skipped ones", () => {
        const skippedOnly =
            'import { describe, it } from "bun:test";\ndescribe("d", () => { it.skip("x", () => {}); it.todo("y"); });\n';
        const skippedSuite =
            'import { describe, it } from "bun:test";\ndescribe.skip("d", () => { it("x", () => {}); });\n';
        const live =
            'import { describe, it, test } from "bun:test";\ndescribe("d", () => { it.skip("x", () => {}); test.each([1])("y %i", () => {}); });\n';
        expect(hasLiveTests("tests/a.test.ts", skippedOnly)).toBe(false);
        expect(hasLiveTests("tests/b.test.ts", skippedSuite)).toBe(false);
        expect(hasLiveTests("tests/c.test.ts", live)).toBe(true);
        expect(hasLiveTests("tests/d.test.ts", VALID_TEST_SOURCE)).toBe(true);
    });

    it("requires a quarantine reason on an entry with no live tests, and only there", () => {
        const entries = validation.manifest.entries;
        const skippedOnly = 'import { it } from "bun:test";\nit.skip("x", () => {});\n';
        const unmarked = entries.map(({ quarantined: _, ...entry }) => entry);
        expect(() =>
            validateManifestDocument(manifestWith(unmarked), validation.files, (path) =>
                path === entries[0]!.path ? skippedOnly : VALID_TEST_SOURCE,
            ),
        ).toThrow(/has no live tests and no quarantined reason/);
        const marked = [
            { ...unmarked[0]!, quarantined: "fixture drift; tracked in PR #697" },
            ...unmarked.slice(1),
        ];
        expect(() =>
            validateManifestDocument(manifestWith(marked), validation.files, (path) =>
                path === entries[0]!.path ? skippedOnly : VALID_TEST_SOURCE,
            ),
        ).not.toThrow();
        // A revived file must drop its marker so the quarantine list stays truthful.
        expect(() =>
            validateManifestDocument(
                manifestWith(marked),
                validation.files,
                () => VALID_TEST_SOURCE,
            ),
        ).toThrow(/is marked quarantined but has live tests/);
        expect(() =>
            validateManifestDocument(
                manifestWith([{ ...unmarked[0]!, quarantined: " " }, ...unmarked.slice(1)]),
                validation.files,
                () => VALID_TEST_SOURCE,
            ),
        ).toThrow(/quarantined must be a non-empty reason/);
    });

    it("lists the committed quarantines so the weakened gate is visible", () => {
        const quarantined = validation.manifest.entries
            .filter((entry) => entry.quarantined !== undefined)
            .map((entry) => entry.path)
            .sort();
        expect(quarantined).toEqual(["tests/rust-removal-self-heal.test.ts"]);
    });
});
