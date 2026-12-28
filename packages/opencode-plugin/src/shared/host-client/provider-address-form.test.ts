import { expect, test } from "bun:test";
import vectors from "../../../../../crates/host-runtime/tests/fixtures/provider-address-vectors.json";
import { isProviderAddress } from "./provider-address-form";

interface Row {
    provider: string;
    value: string;
    filled_with_x?: number;
}

// The host reads the same file, so both sides take and refuse the same entries.
test.each([
    ["taken", true],
    ["refused", false],
] as const)("an entry is %s as the shared vectors have it", (list, taken) => {
    const rows: Row[] = vectors[list];
    expect(rows.length).toBeGreaterThan(10);
    for (const { provider, value, filled_with_x = 0 } of rows) {
        const entry = value + "x".repeat(filled_with_x);
        expect([provider, value, isProviderAddress(provider, entry)]).toEqual([
            provider,
            value,
            taken,
        ]);
    }
});
