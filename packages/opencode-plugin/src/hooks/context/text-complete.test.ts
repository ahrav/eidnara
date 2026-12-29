import { describe, expect, it } from "bun:test";

import { createTextCompleteHandler } from "./text-complete";

const SECTION = "\u00a7"; // U+00A7, the section sign character used in Eidnara tag prefixes.

async function run(text: string): Promise<string> {
    const handler = createTextCompleteHandler();
    const output = { text };
    await handler({ sessionID: "s1", messageID: "m1", partID: "p1" }, output);
    return output.text;
}

async function expectEach(cases: ReadonlyArray<readonly [string, string]>): Promise<void> {
    for (const [input, expected] of cases) {
        expect(await run(input)).toBe(expected);
    }
}

describe("text-complete handler", () => {
    describe("leading tag prefix (canonical Eidnara tagger output)", () => {
        it("#given leading §N§ prefixes of any count, digit width, or spacing #when handler runs #then strips them all", async () => {
            await expectEach([
                [`${SECTION}42${SECTION} Hello world`, "Hello world"],
                [`${SECTION}55${SECTION} ${SECTION}56${SECTION} Response text`, "Response text"],
                [
                    `${SECTION}56${SECTION} ${SECTION}56${SECTION} Bailan Kimi 2.5 done`,
                    "Bailan Kimi 2.5 done",
                ],
                [`${SECTION}999${SECTION} Large tag content`, "Large tag content"],
                [`${SECTION}42${SECTION}Response without space`, "Response without space"],
                [`${SECTION}2030${SECTION} ${SECTION}2030${SECTION} Run`, "Run"],
            ]);
        });
    });

    describe("cargo-culted tag emission (models mimicking Eidnara tag notation mid-text)", () => {
        it("#given §N§ pairs, or §N with a closer that a model improvised, anywhere in the text #when handler runs #then removes every occurrence", async () => {
            await expectEach([
                [
                    `Looking at ${SECTION}40827${SECTION} the result is X`,
                    "Looking at  the result is X",
                ],
                [`Hello ${SECTION}40827">Oracle confirmed`, "Hello Oracle confirmed"],
                [`Dropped ${SECTION}42$ and ${SECTION}43\u04a9.`, "Dropped  and ."],
                [
                    `${SECTION}42${SECTION} The pattern ${SECTION}40827${SECTION} appeared.`,
                    "The pattern  appeared.",
                ],
                [
                    `First ${SECTION}100${SECTION}, then ${SECTION}200${SECTION}, finally ${SECTION}300${SECTION}.`,
                    "First , then , finally .",
                ],
            ]);
        });
    });

    describe("legitimate § usage", () => {
        // The agent's words are stored as they leave the handler, so a citation without its number is gone for good.
        it.each([
            "§433 BGB regelt den Kaufvertrag.",
            "Nach §433 Abs. 1 BGB und § 823 BGB, vgl. §§ 812, 818.",
            "§823§826 gelten nebeneinander.",
            "Under §12(b) the tenant pays; §12 is void.",
            "See §7 of the wire document, and §7.10.3.",
            'It is called "§433" there, and `§4` here.',
            '```yaml\nmessage: "§4Red §lbold"\n```',
            "The sign § alone.",
            "Is it §42",
            "§7§2026$ was the total.",
            "The pattern is `/§433$/`, and ``§1§`` is code too.",
            '<a href="#§433">§433 BGB</a> und <a title = "BGB §823">§823 BGB</a>',
            '<a data-section="§42§">Section 42</a>',
            "> ~~~\n> /§433$/\n> ~~~",
            '- ```js\n  const tag = "§12§";\n  ```',
            "\tcc -c $<\n\tcc -o $@\n",
        ])("leaves every citation as the agent wrote it: %s", async (text) => {
            expect(await run(text)).toBe(text);
            expect(await run(`${SECTION}17${SECTION} ${text}`)).toBe(text);
        });
    });

    it("leaves the citation behind a tag that a model broke off, and the white space of the answer", async () => {
        await expectEach([
            ['See §40827">§7§2026$ was the total.', "See §7§2026$ was the total."],
            ['See §40827">§823§826.', "See §823§826."],
            ['See §40827">§ 433 BGB.', "See § 433 BGB."],
            ['See §40827">§§ 812, 818 BGB.', "See §§ 812, 818 BGB."],
            ['See §40827">§40827§ here.', "See  here."],
            ["See §1$§2$ here.", "See §2$ here."],
            ["§17§     return x;", "    return x;"],
            ["§17§ \tcc -c $<\n§18§ \tcc -o $@\n", "\tcc -c $<\n \tcc -o $@\n"],
            ["\n§7§ Hello\n", "Hello\n"],
            [" \n ", ""],
        ]);
    });

    it("reads a long answer once, whatever stands in it", async () => {
        for (const unit of ["§12§ a ", "§1§", "§7§2", '§1">', ' §1">', '=" §1">', " ", '"', "= "])
            for (const end of ["x", " §1§", ' §1">']) {
                const text = unit.repeat(Math.ceil(100_000 / unit.length)) + end;
                const began = performance.now();
                await run(text);
                expect([unit, end, performance.now() - began < 1_000]).toEqual([unit, end, true]);
            }
    });

    describe("text without § (no-op)", () => {
        it("#given bare digit residue, tag-like numbers, plain text, or empty text #when handler runs #then leaves the text unchanged", async () => {
            for (const text of [
                `2030  2030  2030\u00b0 Run clippy`,
                "99  Actually executing now. Running fmt:",
                "No tag here, just normal text",
                "",
            ]) {
                expect(await run(text)).toBe(text);
            }
        });
    });
});
