import { describe, expect, it } from "bun:test";
import {
    existsSync,
    linkSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, resolve } from "node:path";
import type { PairSummary, RequestRecord } from "../scripts/pair-memory";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, detectRustModePrereqs } from "../src/rust-runner/hermetic-host";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();

describe.skipIf(!(rust.ok && pi.ok))("two open Pi sessions of one project", () => {
    it("tells the other session each rule at its next typed turn, in one place, and none behind its withdrawal", async () => {
        const dir = realpathSync(mkdtempSync(join(tmpdir(), "pair-")));
        const out = join(dir, "out");
        // The script makes its reports anew and leaves what a link in `--out` names as it is.
        const kept = join(dir, "kept.txt");
        mkdirSync(out);
        writeFileSync(kept, "kept");
        symlinkSync(kept, join(out, "summary.json"));
        linkSync(kept, join(out, "requests.jsonl"));
        expect(Bun.spawnSync(["mkfifo", join(out, "passes.log")]).exitCode).toBe(0);
        const fixture = relative(process.cwd(), await buildDirectHostFixture());
        const path = resolve(import.meta.dir, "../scripts/pair-memory.ts");
        const script = Bun.spawn([process.execPath, path, "--pair", "pi-pi", "--out", out], {
            // The host's proxy and its settings of Eidnara stay out of the run, or it fails.
            env: {
                ...process.env,
                TMPDIR: dir,
                EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN: fixture,
                HTTP_PROXY: "http://127.0.0.1:9",
                no_proxy: "example.invalid",
                EIDNARA_LOG_LEVEL: "error",
                EIDNARA_FIXTURE_SUMMARIZER_COMMAND: "false",
                EIDNARA_FIXTURE_SUMMARIZER_DUMP: join(dir, "dump"),
            },
            stdout: "ignore",
            stderr: "pipe",
        });
        const stderr = await new Response(script.stderr).text();
        // A failed script leaves its directory, which can hold the record of a daemon that lives on.
        expect({ exitCode: await script.exited, stderr, dir }).toMatchObject({ exitCode: 0 });
        try {
            expect(readFileSync(kept, "utf8")).toBe("kept");
            expect(existsSync(join(dir, "dump"))).toBe(false);
            const summary = readFileSync(join(out, "summary.json"), "utf8");
            const { acts } = JSON.parse(summary) as PairSummary;
            const lines = readFileSync(join(out, "requests.jsonl"), "utf8").trimEnd().split("\n");
            const requests = lines.map((line) => {
                const { session, seq, places } = JSON.parse(line) as RequestRecord;
                return { session, seq, places };
            });

            const stored = acts.filter((act) => act.stored !== undefined);
            expect(stored.map((act) => [act.stored, act.storedStandsAtTurn])).toEqual([
                ["zorvex", 1],
                ["quilmar", 1],
                ["tabs-brimwick", 1],
                ["spaces-dunmore", 1],
                ["velmont", 1],
            ]);
            // It stands in every request from there to its withdrawal, also behind the fold.
            const untold = stored.flatMap(({ actor, seq, stored: word }) => {
                const end = acts.find((act) => act.withdrawn === word)?.seq ?? Infinity;
                return requests.filter(
                    (r) => r.session !== actor && r.seq > seq && r.seq <= end && !r.places[word!],
                );
            });
            expect(untold).toEqual([]);

            const withdrawals = acts.filter((act) => act.withdrawn !== undefined);
            expect(withdrawals.map((act) => [act.withdrawn, act.withdrawnGoneAtTurn])).toEqual([
                ["zorvex", 1],
                ["quilmar", 1],
            ]);
            const servedOn = withdrawals.flatMap(({ actor, seq, withdrawn }) =>
                requests.filter((r) => r.session !== actor && r.seq > seq && r.places[withdrawn!]),
            );
            expect(servedOn).toEqual([]);

            const servedTwice = stored.flatMap(({ actor, stored: word }) =>
                requests.filter((r) => r.session !== actor && (r.places[word!] ?? []).length > 1),
            );
            expect(servedTwice).toEqual([]);
            // The search sees more than the block: B's own tool call holds the rule as well.
            const ownCall = requests.filter(
                (r) =>
                    r.session === "B" && r.places.zorvex?.some((at) => at.startsWith("message ")),
            );
            expect(ownCall).not.toEqual([]);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    }, 600_000);

    it("gives the open session nothing of a rule behind its archive, its erase and the delete of the project's memory", async () => {
        const dir = realpathSync(mkdtempSync(join(tmpdir(), "pair-")));
        const path = resolve(import.meta.dir, "../scripts/pair-memory.ts");
        const options = ["--pair", "pi-pi", "--play", "taken-back", "--out", dir];
        const script = Bun.spawn([process.execPath, path, ...options], {
            env: { ...process.env, TMPDIR: dir },
            stdout: "ignore",
            stderr: "pipe",
        });
        const stderr = await new Response(script.stderr).text();
        // A failed script leaves its directory, which can hold the record of a daemon that lives on.
        expect({ exitCode: await script.exited, stderr, dir }).toMatchObject({ exitCode: 0 });
        try {
            const summary = readFileSync(join(dir, "summary.json"), "utf8");
            const { takenBack } = JSON.parse(summary) as PairSummary;
            // No turn lies between the two requests of the first two: the act was done while A's tool call ran.
            expect(takenBack?.blocks).toEqual([
                {
                    act: "ARCHIVE IN TURN",
                    before: ["harnwick", "pellbrook", "tarnfold", "calvergate"],
                    next: ["pellbrook", "tarnfold", "calvergate"],
                    turns: 0,
                },
                {
                    act: "ERASE IN TURN",
                    before: ["pellbrook", "tarnfold", "calvergate"],
                    next: ["pellbrook", "calvergate"],
                    turns: 0,
                },
                {
                    act: "ERASE",
                    before: ["pellbrook", "calvergate"],
                    next: ["calvergate"],
                    turns: 1,
                },
                { act: "DELETE", before: ["calvergate"], next: [], turns: 1 },
            ]);
            expect(takenBack?.servedOn).toEqual([]);

            const crane =
                "Quay rule harnwick: the brackenquay crane is greased on the first day of a month.";
            const lamps =
                "Quay rule pellbrook: the brackenquay lamps are lit an hour before sunset.";
            const ropes = "Quay rule tarnfold: the brackenquay ropes are coiled against the sun.";
            const gate = "Quay rule calvergate: the brackenquay gate is locked by the last clerk.";
            expect(takenBack?.keptIds).toEqual([
                {
                    act: "SEED",
                    got: [gate, crane, lamps, ropes],
                    missing: [],
                    found: [gate, crane, lamps, ropes],
                    told: ["harnwick", "pellbrook", "tarnfold", "calvergate"],
                },
                {
                    act: "ERASE",
                    got: [gate],
                    missing: ["harnwick", "pellbrook", "tarnfold"],
                    found: [gate],
                    told: ["calvergate"],
                },
                {
                    act: "DELETE",
                    got: [],
                    missing: ["calvergate", "harnwick", "pellbrook", "tarnfold"],
                    found: [],
                    told: [],
                },
            ]);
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
