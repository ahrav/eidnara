import { describe, expect, it } from "bun:test";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import type { PairSummary, RequestRecord } from "../scripts/pair-memory";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { detectRustModePrereqs } from "../src/rust-runner/hermetic-host";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();

describe.skipIf(!(rust.ok && pi.ok))("two open Pi sessions of one project", () => {
    it("tells the other session each rule at its next typed turn, in one place, and none behind its withdrawal", async () => {
        const dir = mkdtempSync(join(tmpdir(), "pair-"));
        try {
            const out = join(dir, "out");
            const script = Bun.spawn(
                [process.execPath, "scripts/pair-memory.ts", "--pair", "pi-pi", "--out", out],
                {
                    cwd: resolve(import.meta.dir, ".."),
                    env: { ...process.env, TMPDIR: dir },
                    stdout: "ignore",
                    stderr: "pipe",
                },
            );
            const stderr = await new Response(script.stderr).text();
            expect({ exitCode: await script.exited, stderr }).toMatchObject({ exitCode: 0 });
            const { acts } = JSON.parse(
                readFileSync(join(out, "summary.json"), "utf8"),
            ) as PairSummary;
            const requests = readFileSync(join(out, "requests.jsonl"), "utf8")
                .trimEnd()
                .split("\n")
                .map((line) => JSON.parse(line) as RequestRecord);

            const stored = acts.filter((act) => act.stored !== undefined);
            expect(stored.map((act) => [act.stored, act.storedStandsAtTurn])).toEqual([
                ["zorvex", 1],
                ["quilmar", 1],
                ["tabs-brimwick", 1],
                ["spaces-dunmore", 1],
                ["velmont", 1],
            ]);
            // The turn's first request asks for the tool call and its second one brings the result.
            for (const { actor, seq, stored: word } of stored) {
                const turn = requests.filter((r) => r.session !== actor && r.seq > seq).slice(0, 2);
                expect(turn.map((r) => r.places[word!] !== undefined)).toEqual([true, true]);
            }

            const withdrawals = acts.filter((act) => act.withdrawn !== undefined);
            expect(withdrawals.map((act) => act.withdrawn)).toEqual(["zorvex", "quilmar"]);
            const servedOn = withdrawals.flatMap(({ actor, seq, withdrawn }) =>
                requests.filter((r) => r.session !== actor && r.seq > seq && r.places[withdrawn!]),
            );
            expect(servedOn).toEqual([]);

            const servedTwice = stored.flatMap(({ actor, stored: word }) =>
                requests.filter((r) => r.session !== actor && (r.places[word!] ?? []).length > 1),
            );
            expect(servedTwice).toEqual([]);
            // The session that stored a rule shows that a second place is seen: its own tool call.
            expect(
                requests.some((r) => r.session === "B" && (r.places.zorvex ?? []).length > 1),
            ).toBe(true);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    }, 600_000);
});

describe.skipIf((rust.ok && pi.ok) || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "two open Pi sessions prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
        });
    },
);
