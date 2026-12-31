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
import {
    type PairSummary,
    type RequestRecord,
    runTakenBack,
    type Word,
} from "../scripts/pair-memory";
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
            const { acts, sessions } = JSON.parse(summary) as PairSummary;
            const lines = readFileSync(join(out, "requests.jsonl"), "utf8").trimEnd().split("\n");
            const requests = lines.map((line) => {
                const { session, seq, turn, places } = JSON.parse(line) as RequestRecord;
                return { session, seq, turn, places };
            });

            const stored = acts.filter((act) => act.stored !== undefined);
            expect(stored.map((act) => [act.stored, act.storedStandsAtTurn])).toEqual([
                ["zorvex", 1],
                ["quilmar", 1],
                ["tabs-brimwick", 1],
                ["spaces-dunmore", 1],
                ["velmont", 1],
            ]);
            // It stands in every request from there to its withdrawal, also behind the fold, but for one. Where a told rule
            // is withdrawn inside a turn, the elements of the block leave together, and a rule that still stands is told
            // again beside the next message that the user types. The play withdraws a copy that the fixture verified, by
            // B's archive; the daemon refuses that act for a rule that the user stated or approved.
            const untold = stored.flatMap(({ actor, seq, stored: word }) => {
                const end = acts.find((act) => act.withdrawn === word)?.seq ?? Infinity;
                const lacking = requests.filter(
                    (r) => r.session !== actor && r.seq > seq && r.seq <= end && !r.places[word!],
                );
                return lacking.map(({ session, turn }) => ({ session, turn, rule: word }));
            });
            const retired = acts.find((act) => act.withdrawn === "quilmar")!;
            const { turn } = requests.find((r) => r.seq === retired.seq)!;
            expect(untold).toEqual([{ session: retired.actor, turn, rule: "tabs-brimwick" }]);
            const next = requests.filter((r) => r.session === retired.actor && r.turn === turn + 1);
            expect(next).not.toEqual([]);
            expect(next.filter((r) => r.places["tabs-brimwick"]?.length !== 1)).toEqual([]);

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
            // No change of the memory made either session's block anew. The key opens with the decision and its reason.
            const passes = Object.values(sessions).flatMap(({ passes }) => Object.keys(passes));
            expect(passes.filter((key) => key.startsWith("HARD "))).not.toEqual([]);
            const rebuilt = /^HARD reason=project_memory_epoch /;
            expect(passes.filter((key) => rebuilt.test(key))).toEqual([]);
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
        const takenBack = await runTakenBack("pi-pi");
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

        const crane =
            "Quay rule harnwick: the brackenquay crane is greased on the first day of a month.";
        const lamps = "Quay rule pellbrook: the brackenquay lamps are lit an hour before sunset.";
        const ropes = "Quay rule tarnfold: the brackenquay ropes are coiled against the sun.";
        const gate = "Quay rule calvergate: the brackenquay gate is locked by the last clerk.";
        const answers = (act: string, texts: string[], missing: Word[], words: Word[]) => ({
            act,
            got: texts,
            missing,
            found: texts,
            told: { get: words, search: words },
        });
        expect(takenBack?.keptIds).toEqual([
            answers(
                "SEED",
                [gate, crane, lamps, ropes],
                [],
                ["harnwick", "pellbrook", "tarnfold", "calvergate"],
            ),
            answers(
                "ARCHIVE IN TURN",
                [gate, lamps, ropes],
                ["harnwick"],
                ["pellbrook", "tarnfold", "calvergate"],
            ),
            answers(
                "ERASE IN TURN",
                [gate, lamps],
                ["harnwick", "tarnfold"],
                ["pellbrook", "calvergate"],
            ),
            answers("ERASE", [gate], ["harnwick", "pellbrook", "tarnfold"], ["calvergate"]),
            answers("DELETE", [], ["calvergate", "harnwick", "pellbrook", "tarnfold"], []),
        ]);
        expect(takenBack?.servedOn).toEqual([]);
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
