import { describe, expect, it } from "bun:test";
import { getEidnaraBuiltinCommands } from "./commands";

const EXPECTED_KEYS = [
    "eidnara-status",
    "eidnara-recomp",
    "eidnara-wrapup",
    "eidnara-flush",
    "eidnara-aug",
    "eidnara-memory-mark",
];
const UNAVAILABLE = "Unavailable when compaction.enabled is false";

/** What OpenCode 1.19 makes of a template and the typed arguments before it calls the hook. */
function expanded(template: string, typed: string): string {
    const words = typed.match(/\S+/g) ?? [];
    const numbers = [...template.matchAll(/\$(\d+)/g)].map(([, digits]) => Number(digits));
    if (numbers.length === 0) return `${template}\n\n${typed}`;
    return template.replaceAll(/\$(\d+)/g, (_, digits) => {
        const at = Number(digits) - 1;
        if (at >= words.length) return "";
        return at + 1 === Math.max(...numbers) ? words.slice(at).join(" ") : (words[at] ?? "");
    });
}

describe("getEidnaraBuiltinCommands", () => {
    it("exposes exactly the six built-in commands", () => {
        expect(Object.keys(getEidnaraBuiltinCommands()).sort()).toEqual([...EXPECTED_KEYS].sort());
        expect(Object.keys(getEidnaraBuiltinCommands(false)).sort()).toEqual(
            [...EXPECTED_KEYS].sort(),
        );
    });

    it("gives every command a template that takes none of its arguments", () => {
        const pasted = "!`touch x` @file";
        for (const [key, command] of Object.entries(getEidnaraBuiltinCommands())) {
            for (const before of [0, 1, 9_998, 20_000])
                expect(
                    expanded(command.template, `${"word ".repeat(before)}${pasted}`).trim(),
                ).toBe(key);
            // No array is long enough to hold a word of this number, however much is typed.
            const [, number] = command.template.match(/^\S+ \$(\d+)$/) ?? [];
            expect(Number(number)).toBeGreaterThan(2 ** 32 - 1);
        }
        expect(expanded("name", pasted)).toContain(pasted);
    });

    it("marks only the compacted-history commands unavailable when compaction is off", () => {
        const commands = getEidnaraBuiltinCommands(false);
        for (const key of ["eidnara-recomp", "eidnara-wrapup", "eidnara-flush"]) {
            expect(commands[key]?.description).toContain(UNAVAILABLE);
            expect(commands[key]?.description).toContain(`/${key}`);
        }
        for (const key of ["eidnara-status", "eidnara-aug", "eidnara-memory-mark"]) {
            expect(commands[key]?.description).not.toContain(UNAVAILABLE);
        }
    });

    it("uses the regular descriptions when compaction is on", () => {
        for (const command of Object.values(getEidnaraBuiltinCommands(true))) {
            expect(command.description).not.toContain(UNAVAILABLE);
        }
    });

    it("does not advertise a message range for /eidnara-recomp", () => {
        const description = getEidnaraBuiltinCommands(true)["eidnara-recomp"]?.description ?? "";
        expect(description).not.toContain("<start>-<end>");
        expect(description).not.toMatch(/range/i);
    });
});
