import { describe, expect, test } from "bun:test";
import { renderToolStateText } from "./render";
import { ALL_STATE_KEYS, disabled, type MemoryState, type StateKey } from "./state";

function stateFor(key: StateKey): MemoryState {
    const [kind, reason] = key.split(":");
    if (kind === "stale" || kind === "abstained") {
        return { kind, lag_positions: 1, oldest_unconsumed_age_ms: 1 };
    }
    return (reason === undefined ? { kind } : { kind, reason }) as MemoryState;
}

describe("render", () => {
    test("tool text is keyed by state", () => {
        expect(renderToolStateText({ kind: "unavailable", reason: "daemon_absent" })).toContain(
            "daemon is not running",
        );
    });

    test("memory that is off names the key and each file that the plugin read its false in", () => {
        const user = { tier: "user", shownPath: "/home/u/.config/eidnara/eidnara.jsonc" } as const;
        const project = { tier: "project", shownPath: "/repo/.eidnara/eidnara.jsonc" } as const;
        const behind =
            "The plugin read this when it was loaded. After a change of the setting, memory is back in a new session in Pi, and in OpenCode once the server is started anew.";
        for (const [sources, cause] of [
            [undefined, "memory.enabled = false"],
            [[user], `memory.enabled = false in your own file ${user.shownPath}`],
            [[project], `memory.enabled = false in the project's file ${project.shownPath}`],
            [
                [user, project],
                `memory.enabled = false in your own file ${user.shownPath} and in the project's file ${project.shownPath}`,
            ],
        ] as const) {
            expect(renderToolStateText(disabled(sources))).toBe(
                `Memory is disabled by configuration (${cause}). ${behind}`,
            );
        }
    });

    test("every state key renders non-empty tool text", () => {
        const empty = ALL_STATE_KEYS.filter(
            (key) => renderToolStateText(stateFor(key)).length === 0,
        );
        expect(empty).toEqual([]);
    });
});
