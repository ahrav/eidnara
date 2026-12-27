import { expect, it } from "bun:test";
import { join } from "node:path";

import {
    misreadNesting,
    misreadTargets,
    refusalOfBroughtNesting,
    regularTargetReads,
} from "@eidnara/opencode/config/__tests__/tier-reads";

const loader = {
    module: join(import.meta.dir, "index.ts"),
    call: "loadPiConfigDetailed({ cwd: project })",
    ending: "; using defaults for this file.",
};

// Rejects a plain read, which never ends at the pipe, a read without the bound, and the reader's message printed whole,
// which names the path a second time and shows the one that is withheld.
it("a_file_target_that_is_a_pipe_or_a_directory_reads_as_empty_with_a_reason", () => {
    expect(misreadTargets(loader)).toEqual([]);
}, 60_000);

// Rejects a bound that refuses a target of exactly 1 MiB, or takes less than all of it.
it("a_file_target_up_to_the_bound_is_read_whole", () => {
    for (const contents of ["a prompt", "x".repeat(1_048_576)])
        expect(regularTargetReads(loader, contents)).toEqual({ isWhole: true, warnings: [] });
}, 60_000);

// Rejects a bound of 128, a pass in the user's screen alone, and a pass behind the parse, which ends in the stack's error.
it("a_tier_nested_past_the_bound_is_refused_by_both_plugins", () => {
    expect(misreadNesting(loader, false)).toEqual([]);
}, 60_000);

// Rejects a pass that sees a token outside a string alone and not the containers that it brings, and one behind the parse.
it("a_tier_nested_past_the_bound_by_a_token_outside_a_string_is_refused", () => {
    const arrays = (levels: number) => `${"[".repeat(levels)}${"]".repeat(levels)}`;
    expect(refusalOfBroughtNesting(loader, arrays(126))).toEqual(["is read"]);
    for (const levels of [127, 100_000])
        expect(refusalOfBroughtNesting(loader, arrays(levels))).toEqual([
            `failed to load config: nested deeper than 127 levels${loader.ending}`,
        ]);
}, 60_000);

// Rejects a bound of 126, and a count of the brackets in strings and in comments.
it("a_tier_at_the_bound_is_read", () => {
    expect(misreadNesting(loader, true)).toEqual([]);
}, 60_000);
