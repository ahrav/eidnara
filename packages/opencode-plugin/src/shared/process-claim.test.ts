import { afterEach, expect, test } from "bun:test";
import * as first from "./process-claim";

const KEY_A = Symbol.for("eidnara.test.process-claim.a");
const KEY_B = Symbol.for("eidnara.test.process-claim.b");

afterEach(() => {
    first.releaseProcessClaimForTests(KEY_A);
    first.releaseProcessClaimForTests(KEY_B);
});

test("each key claims once, independent of the other key", () => {
    expect(first.claimOncePerProcess(KEY_A)).toBe(true);
    expect(first.claimOncePerProcess(KEY_A)).toBe(false);
    expect(first.claimOncePerProcess(KEY_B)).toBe(true);
    expect(first.claimOncePerProcess(KEY_B)).toBe(false);
});

test("a second module instance sees the first instance's claim", async () => {
    const second = (await import(
        `${import.meta.dir}/process-claim.ts?second-instance`
    )) as typeof first;
    expect(second.claimOncePerProcess).not.toBe(first.claimOncePerProcess);

    expect(first.claimOncePerProcess(KEY_A)).toBe(true);
    expect(second.claimOncePerProcess(KEY_A)).toBe(false);
});
