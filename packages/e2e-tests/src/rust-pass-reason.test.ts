import { describe, expect, it } from "bun:test";
import { parseRustPassLine } from "./rust-harness";
import { whyNotApplied } from "./rust-pass-reason";

/** Lines as `transform-session-client.ts` logs them. */
const applied =
    "[eidnara] rust pass: decision=DEFER reason=steady served_from=transform in=12 out=12 " +
    "applied=true row_version=7 elapsed=41.7 ms module=23.4 ms";
const raw =
    "[eidnara] rust pass: decision=error reason=steady served_from=raw in=12 out=12 " +
    "applied=false row_version=7 elapsed=41.7 ms module=23.4 ms";
const failed =
    "[eidnara][ses_1] rust transform failed; serving the input unchanged: Error: module transport deadline expired waiting for the module response";
const declined =
    "[eidnara][ses_1] rust session ses_1 pass declined: discovery_declined (time budget)";

describe("whyNotApplied", () => {
    it("finds the line of the failed or declined pass ahead of the pass's own", () => {
        for (const reason of [failed, declined]) {
            const log = [applied, reason, "[eidnara][ses_1] fact error {}", raw, applied];
            expect(whyNotApplied(log.join("\n"), parseRustPassLine(raw)!)).toBe(reason);
        }
    });

    it("takes no reason from the pass before", () => {
        const log = [failed, applied, raw].join("\n");
        expect(whyNotApplied(log, parseRustPassLine(raw)!)).toStartWith("the log gives no reason");
    });
});
