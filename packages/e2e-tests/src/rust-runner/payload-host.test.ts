import { expect, it } from "bun:test";
import { isSearchCaughtUp, PayloadHost } from "./payload-host";

it("takes an index for caught up where it is current, admitted, at the tip and not blocked, and else for none", () => {
    const answer = {
        kind: "status",
        record: { state: "current" },
        admission: { state: "admitted" },
        progress: { lag_commits: 0, blocked: null },
    };
    expect(isSearchCaughtUp(answer)).toBe(true);
    for (const other of [
        { kind: "refused" },
        { record: { state: "building" } },
        { admission: { state: "refused" } },
        { progress: { lag_commits: 1, blocked: null } },
        // The projection stands at the tip and lacks the memory of a source that could not be read.
        { progress: { lag_commits: 0, blocked: { source: "claims" } } },
        { progress: null },
    ])
        expect(isSearchCaughtUp({ ...answer, ...other })).toBe(false);
});

it("fails a seeding at once where its gateway does not start", async () => {
    const host = PayloadHost.startedByHarness("/nowhere/data", "/nowhere/payload");
    const content = { category: "c", summary: "s", rationale: "" };
    const seeding = host.seed({ workspace: "ws", writeId: "w", content });
    await expect(seeding).rejects.toThrow("did not start");
});
