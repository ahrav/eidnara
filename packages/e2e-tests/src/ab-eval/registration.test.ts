import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { commitment, opened, parseOpening, parseRegistration, registered } from "./registration";

describe("the registration of a comparison of record", () => {
    let dir = "";
    const file = (name: string, text: string) => {
        writeFileSync(join(dir, name), text);
        return join(dir, name);
    };
    beforeAll(() => {
        dir = mkdtempSync(join(tmpdir(), "registration-"));
    });
    afterAll(() => rmSync(dir, { recursive: true, force: true }));

    // Rejects a commitment that leaves out the part's name or the salt, or that hashes a path. The digests are those
    // of coreutils on the same lines:
    //   printf 'eval-compare-commitment/v1\nthresholds\n%s\n%s\n' "$(printf '0%.0s' $(seq 64))" \
    //       "$(printf abc | sha256sum | cut -d' ' -f1)" | sha256sum
    it("commits to a file's bytes under a part's name and a salt", () => {
        const salt = "0".repeat(64);
        const abc = file("abc", "abc");
        expect(commitment(salt, "thresholds", abc)).toBe(
            "32fae6d1e2990142fb704024c79b36c7acea655cd9aa0b98326204cb2a7cd9ed",
        );
        expect(commitment(salt, "labels", abc)).toBe(
            "eb891f96d97fb58b9cff4f6ea6ae3ee79713d906268901ee65004dc10221d0d8",
        );
    });

    // Rejects an opening by a file of another part, by other bytes or under another salt.
    it("is opened by each registered file as its own part alone", () => {
        const names = ["thresholds", "harness", "workflow", "labels"] as const;
        const [thresholds, harness, workflow, labels] = names.map((name) => file(name, name));
        const { registration, opening } = registered({ thresholds, harness, workflow, labels });
        for (const [place, name] of names.entries())
            expect(opened(registration, opening.salt, join(dir, name))).toEqual([
                names[place] as (typeof names)[number],
            ]);
        expect(opened(registration, opening.salt, file("other", "thresholds "))).toEqual([]);
        expect(opened(registration, "1".repeat(64), thresholds)).toEqual([]);
        // Two registrations of the same files share no commitment, so the tree does not say that they are equal.
        const again = registered({ thresholds, harness, workflow, labels }).registration;
        expect(again.thresholds).not.toBe(registration.thresholds);
        expect(parseRegistration(JSON.stringify(registration))).toEqual(registration);
        expect(parseOpening(JSON.stringify(opening))).toEqual(opening);
    });

    it("refuses a member that the form does not name, and a commitment that is no digest", () => {
        const digest = "a".repeat(64);
        const held_out = { harness: digest, workflow: digest, labels: digest };
        const whole = { schema: "eval-compare-registration/v1", thresholds: digest, held_out };
        const refusal = (change: object) => {
            try {
                parseRegistration(JSON.stringify({ ...whole, ...change }));
            } catch (error) {
                return (error as Error).message;
            }
        };
        expect(refusal({})).toBeUndefined();
        expect(refusal({ value: 1 })).toBe("value is no member of the form");
        expect(refusal({ thresholds: "A".repeat(64) })).toBe(
            "thresholds is not 64 lower-hex digits",
        );
        expect(refusal({ held_out: { ...held_out, labels: undefined } })).toBe(
            "held_out.labels is not 64 lower-hex digits",
        );
        expect(refusal({ held_out: { ...held_out, salt: digest } })).toBe(
            "held_out.salt is no member of the form",
        );
        expect(refusal({ schema: "eval-compare-opening/v1" })).toBe(
            "schema is not eval-compare-registration/v1",
        );
        expect(() => parseOpening(JSON.stringify({ schema: "eval-compare-opening/v1" }))).toThrow(
            "salt is not 64 lower-hex digits",
        );
    });
});
