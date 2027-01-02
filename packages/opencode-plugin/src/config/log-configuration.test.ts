import { describe, expect, spyOn, test } from "bun:test";
import { checkedFields } from "../shared/log-facts";
import * as logger from "../shared/logger";
import { logConfiguration } from "./log-configuration";

describe("logConfiguration", () => {
    // A report repeats the fact as the log holds it. The daemon goes by a refused file's `false` too, so the fact tells it
    // there as well. Rejects a logger that leaves the field out, and one that tells an absent key as off.
    test("tells in the fact that a report repeats whether Eidnara makes its own cuts", () => {
        const facts = spyOn(logger, "logFact");
        try {
            const told = (compaction?: { own_cuts?: boolean }, isRefused = false) => {
                const admission = isRefused
                    ? ({ status: "unresolved", reason: "a key is unknown" } as const)
                    : ({ status: "admitted" } as const);
                facts.mockClear();
                logConfiguration({ config: { compaction }, admission }, 0);
                const [, fields] =
                    facts.mock.calls.find(([kind]) => kind === "configuration") ?? [];
                return checkedFields("configuration", fields ?? {}).own_cuts;
            };
            expect([told(), told({}), told({ own_cuts: true })]).toEqual([true, true, true]);
            expect([told({ own_cuts: false }), told({ own_cuts: false }, true)]).toEqual([
                false,
                false,
            ]);
        } finally {
            facts.mockRestore();
        }
    });
});
