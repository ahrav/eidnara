import { expect, it } from "bun:test";
import { join } from "node:path";

import {
    misreadNames,
    misreadNesting,
    misreadTargets,
    regularTargetReads,
    tokenReads,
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

// Rejects a loader that normalizes a name, one that refuses a form of it, and one that trims what a variable holds.
it("a_name_in_utf_8_is_read_as_it_is_typed", () => {
    expect(misreadNames(loader)).toEqual([]);
}, 60_000);

// Rejects a bound of 128, a pass in the user's screen alone, and a pass behind the parse, which ends in the stack's error.
it("a_tier_nested_past_the_bound_is_refused_by_both_plugins", () => {
    expect(misreadNesting(loader, false)).toEqual([]);
}, 60_000);

const arrays = (levels: number, inner = "") => `${"[".repeat(levels)}${inner}${"]".repeat(levels)}`;
const REFUSED = [
    "unresolved",
    "is not read",
    `failed to load config: nested deeper than 127 levels${loader.ending}`,
];

// Rejects a pass on the written text alone, which sees the token and not the containers that it brings, one behind the
// parse, and one that counts the token's own brace as a container.
it("a_tier_nested_past_the_bound_by_a_token_outside_a_string_is_refused", () => {
    const token = "{file:./target}";
    expect(tokenReads(loader, token, arrays(126))).toEqual(["unresolved", "is read"]);
    for (const inner of [token, "{file:{env:EIDNARA_TEST_DIR}/target}"])
        expect(tokenReads(loader, arrays(126, inner), "1")).toEqual(["unresolved", "is read"]);
    expect(tokenReads(loader, token, arrays(127))).toEqual(REFUSED);
    expect(tokenReads(loader, arrays(127, token), "1")).toEqual(REFUSED);
    expect(tokenReads(loader, token, arrays(100_000))).toEqual(REFUSED);
}, 60_000);

// Rejects a pass behind the replacement alone: the look for a token's place recurses in the text around it.
it("a_token_nested_past_any_stack_is_refused_by_the_bound", () => {
    const value = arrays(100_000, '"{env:EIDNARA_TEST_DIR}"');
    expect(tokenReads(loader, value)).toEqual(REFUSED);
}, 60_000);

// Rejects a token outside a string that leaves nothing in its place, where the file is no JSONC and the reason is lost,
// and one inside a string that is taken for one outside, behind an escaped quote or behind the braces of another token.
it("a_token_outside_a_string_whose_target_is_no_file_is_said_with_its_reason", () => {
    const beside = '"context_researcher":{"system_prompt":"a \\" {file:.}"}';
    expect(tokenReads(loader, `{file:{env:EIDNARA_TEST_DIR}/target},${beside}`, "7")).toEqual([
        "unresolved",
        "is read",
        "Failed to read file for {file:.} (<root>/eidnara): not a regular file; using empty string",
    ]);
    expect(tokenReads(loader, "{file:./target}")).toEqual([
        "unresolved",
        "is read",
        "Failed to read file for {file:./target} (<root>/eidnara/target): not a regular file; using empty string",
    ]);
}, 60_000);

// Rejects a bound of 126, and a count of the brackets in strings and in comments.
it("a_tier_at_the_bound_is_read", () => {
    expect(misreadNesting(loader, true)).toEqual([]);
}, 60_000);
