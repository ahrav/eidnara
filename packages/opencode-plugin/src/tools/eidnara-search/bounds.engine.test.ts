import { expect, test } from "bun:test";
import { splitQueryOperands } from "./bounds";

/**
 * These two tests fail on Bun 1.3.14 and pass on Node 26, which reads the same pattern as it is written. With its
 * pattern compiler on, Bun reads a code unit of U+F800..U+FBFF and a following one of U+FC00..U+FFFF as one code
 * point in a pattern with the `u` flag, so the splitter's separator swallows a letter that stands before such a
 * character. `BUN_JSC_useRegExpJIT=0 bun test <this file>` passes.
 */

test("a compatibility ideograph before a fullwidth comma stays in its term", () => {
    // U+F90A and U+F9E1 are letters; U+FF0C is the fullwidth comma.
    expect(splitQueryOperands("\uf90a\uf9e1\uff0ccache")).toEqual(["\uf90a\uf9e1", "cache"]);
});

test("two Arabic presentation letters are one term", () => {
    // U+FB50 and U+FE8E are both letters, so no separator stands between them.
    expect(splitQueryOperands("\ufb50\ufe8e cache")).toEqual(["\ufb50\ufe8e", "cache"]);
});
