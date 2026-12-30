import { expect, it } from "bun:test";
import { join } from "node:path";

import {
    latin1Reads,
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

// Rejects a loader that reads both names as one with U+FFFD in it, one that drops the byte and keeps the rest, one that
// leaves the first byte of a name file or what stands behind its first 256 unchecked, one that sees a lost byte at one end
// of a name alone, and one that names a name file as the cause of a typed name. In a file that is not UTF-8 a U+FFFD that
// is meant looks like a lost byte.
it("two_names_in_files_that_are_not_utf_8_are_refused", () => {
    // The byte that is no UTF-8 stands at the name's end, at its start, inside it, and behind 300 spaces.
    const names = [
        "Jos\u{e9}",
        "Jos\u{e8}",
        "\u{c9}ric",
        "Ren\u{e9}e",
        `${" ".repeat(300)}Jos\u{e9}`,
    ];
    for (const name of names) {
        for (const token of ["{file:./name}", "{file:{env:EIDNARA_TEST_DIR}/name}"])
            expect(latin1Reads(loader, `{"principal":"${token}"}`, name)).toBe(
                "refused: names a file",
            );
        expect(latin1Reads(loader, `{"principal":"${name}"}`)).toBe("refused: cannot be read");
    }
    const escaped = '{"principal":"Jos\\ufffd","language":"\u{e9}"}';
    expect(latin1Reads(loader, escaped)).toBe("refused: cannot be read");
}, 60_000);

// Rejects a loader that is off for every user's file that is not UTF-8, or for every name beyond ASCII in one.
it("a_plain_name_beside_a_byte_that_is_not_utf_8_is_read", () => {
    const text =
        '{"principal":"alice","temporal_awareness":false,"context_researcher":{"system_prompt":"r\u{e9}glages"}}';
    expect(latin1Reads(loader, text)).toEqual({
        principal: "alice",
        others: false,
        startsADaemon: true,
    });
    // The name's letter is saved as its two bytes of UTF-8, and the byte behind it is none.
    const whole = '{"principal":"Jos\u{c3}\u{a9}","language":"\u{e9}"}';
    expect(latin1Reads(loader, whole)).toMatchObject({ principal: "Jos\u{e9}" });
}, 60_000);

// Rejects a loader that keeps a name with U+FFFD in it, where an earlier token's braces hide the place of the name's own, and
// one that refuses a good name for a token that another member lost, also a member whose own key is spelled `principal`.
it("two_names_behind_a_token_with_braces_of_its_own_are_refused", () => {
    const user = (more: string) =>
        `{"temporal_awareness":{file:{env:EIDNARA_TEST_DIR}},"principal":${more}}`;
    for (const name of ["Jos\u{e9}", "Zo\u{eb}"])
        expect(latin1Reads(loader, user('"team-{file:./name}"'), name)).toBe(
            "refused: names a file",
        );
    for (const lost of [
        '"language":"{file:./none}"',
        '"context_researcher":{"permission":{"principal":"al{file:./none}low"}}',
    ])
        expect(latin1Reads(loader, user(`"alice",${lost}`))).toMatchObject({ principal: "alice" });
}, 60_000);

// Rejects a loader that loses the path of a connection file for a byte in it, and then starts the user's own daemon.
it("a_connection_file_whose_path_is_not_utf_8_stays_named_and_starts_no_daemon", () => {
    const text = '{"host":{"connection_file":"{file:./name}"}}';
    const read = latin1Reads(loader, text, "/srv/caf\u{e9}/connection.json");
    expect(read).toMatchObject({ startsADaemon: false });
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
