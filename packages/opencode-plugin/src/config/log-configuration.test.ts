import { describe, expect, spyOn, test } from "bun:test";
import { checkedFields } from "../shared/log-facts";
import * as logger from "../shared/logger";
import { withdrawUnresolvedFoldAuthority } from "./fold-authority";
import { logConfiguration } from "./log-configuration";

describe("logConfiguration", () => {
    // A report repeats the fact as the log holds it, so the key's `false` has to differ there from its absence, and a
    // refused configuration, whose fold authority the plugin withdraws, has to say nothing of a `false`.
    test("tells the three states of compaction.edits in the fact that a report repeats", () => {
        const facts = spyOn(logger, "logFact");
        try {
            const told = (compaction: { edits?: boolean } | undefined, refused = false) => {
                const admission = refused
                    ? ({ status: "unresolved", reason: "a key is unknown" } as const)
                    : ({ status: "admitted" } as const);
                const config = { compaction };
                withdrawUnresolvedFoldAuthority(config, admission);
                facts.mockClear();
                logConfiguration({ config, admission }, 0);
                const [kind, fields] = facts.mock.calls[0] ?? [];
                return kind === "configuration" ? checkedFields(kind, fields ?? {}).edits : kind;
            };
            expect(told(undefined)).toBe("unset");
            expect(told({})).toBe("unset");
            expect(told({ edits: true })).toBe("true");
            expect(told({ edits: false })).toBe("false");
            expect(told({ edits: false }, true)).toBe("unset");
        } finally {
            facts.mockRestore();
        }
    });
});
