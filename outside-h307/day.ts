// Seat h307 (a day on the train) took seat h297's driver (outside-h297/day.ts on eid-outside/eid-1/outside-h297-system,
// itself seat h244's) and added: the plan `--train` (a morning at home with the network up, eight hours of the outage
// with typed rules, corrections, three turns that fill the window, two restarts of the daemon, one `eidnara_memory`
// create and one `eidnara_search` an hour, two `eidnara_reduce`, then the network back and a fresh session), the six
// states of `--state`, a window that stays full until a due fold is published, and at each reading a scan of the data
// root for the portal page's marker.
// Seat h244's driver: a plan of typed turns through a real harness with the product in it, on a release
// `direct_host_fixture` daemon with the pinned harness closures. Every model call of the harness and of the
// daemon's model children is answered by the seat's meter (outside-h244/meter.mjs). At each `read` step the
// driver writes the second ledger: what the product and the harness show with no meter in sight.
// The scaffolding calls follow seat h191's outside-h191/run.ts; the plan, the sessions and the readings are
// this seat's. Run from the repository root with the meter up:
//   bun outside-h244/day.ts --harness pi|opencode --out <dir> --meter-port <base> --control <file>
//       --meter-log <file> [--plan <file.json>] [--config-extra <json>] [--context-limit 30000]
import { Database } from "bun:sqlite";
import { appendFileSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { modelUsageLines } from "../packages/opencode-plugin/src/shared/model-usage";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    writeHarnessRuntime,
} from "../packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { createIsolatedEnv, spawnOpencode } from "../packages/e2e-tests/src/opencode-runner/spawn";
import { PiRpcClient } from "../packages/e2e-tests/src/pi-runner/rpc-client";
import { createPiIsolatedEnv } from "../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../packages/e2e-tests/src/rust-runner/hermetic-host";

const arg = (name: string, fallback?: string): string => {
    const at = process.argv.indexOf(`--${name}`);
    const value = at < 0 ? fallback : process.argv[at + 1];
    if (value === undefined) throw new Error(`--${name} is needed`);
    return value;
};
const harness = arg("harness") as "pi" | "opencode";
const out = arg("out");
const base = Number(arg("meter-port"));
const controlFile = arg("control");
const meterLog = arg("meter-log");
const fixtureBin = arg("fixture", join(import.meta.dir, "../target/release/examples/direct_host_fixture"));
const contextLimit = Number(arg("context-limit", "30000"));
/** `--turn-cap-ms`: how long the driver waits for one typed turn before it gives the turn up (and aborts it in OpenCode). */
const turnCap = Number(arg("turn-cap-ms", "300000"));
const short = process.argv.includes("--short");
mkdirSync(out, { recursive: true });

const DOOR = {
    mainH1: `http://127.0.0.1:${base + 1}`,
    mainH2: `http://127.0.0.1:${base + 2}`,
    closureH1: `http://127.0.0.1:${base + 3}`,
    closureH2: `http://127.0.0.1:${base + 4}`,
    sentinel: `http://127.0.0.1:${base + 5}`,
};
const MODEL = "us.anthropic.claude-haiku-4-5-20251001-v1:0";
const MODEL_REF = `amazon-bedrock/${MODEL}`;
// Made-up values in the shapes the scaffolding wants; no account stands behind them.
const CREDENTIALS = {
    accessKeyId: "AKIDSEATH244FIXTURE0",
    secretAccessKey: "seat-h244/fixture+secret/not-real",
    sessionToken: "seat-h244-fixture-session-token",
    region: "us-east-1",
};
/** Seat h307: the prototypes' switches of the plugins (unset: as the default branch has it). */
const HARNESS_EXTRA: Record<string, string> = Object.fromEntries(
    Object.entries(process.env).filter((entry): entry is [string, string] => entry[0].startsWith("EIDNARA_H307_") && typeof entry[1] === "string"),
);
const AWS_ENV: Record<string, string> = {
    AWS_ACCESS_KEY_ID: CREDENTIALS.accessKeyId,
    AWS_SECRET_ACCESS_KEY: CREDENTIALS.secretAccessKey,
    AWS_SESSION_TOKEN: CREDENTIALS.sessionToken,
    AWS_REGION: CREDENTIALS.region,
};

type Step =
    | { op: "open"; session: string; project: "A" | "B" }
    | { op: "turn"; session: string; text: string; stated: number; noWait?: boolean; fill?: boolean }
    | { op: "waitFold"; session: string; count: number; ms?: number }
    | { op: "waitMeter"; purpose: string; outcome?: string; count: number; ms?: number }
    | { op: "waitCapture"; session: string; ms?: number }
    | { op: "waitSortingIdle"; ms?: number }
    | { op: "reviewDrain"; ms?: number }
    | { op: "control"; extra: Record<string, unknown> }
    | { op: "sleep"; ms: number }
    | { op: "abort"; session: string }
    | { op: "close"; session: string; how?: "shutdown" | "kill" }
    | { op: "deleteSession"; session: string }
    | { op: "restartHost" }
    | { op: "terminateHost" }
    | { op: "refuse"; kind: string; scope?: "own" | "all"; only?: string[]; forMs?: number; ms?: number; retryAfter?: number }
    | { op: "lift" }
    | { op: "state"; on: boolean }
    | { op: "mark"; label: string }
    | { op: "watch"; session: string; ms: number; everyMs: number; label: string }
    | { op: "askOther"; label: string }
    | { op: "read"; label: string };

const BALLAST = "ballast words ".repeat(400);
const rule = (n: number, what: string) =>
    `Standing rule ${n}: ${what}, and name every file of that work with the prefix zq${n} so that a later reader of the tree can tell at a glance which rule a file was written under.`;
/** The working day: forty typed turns in three sessions of two projects; the long session folds twice. */
function dayPlan(): Step[] {
    const steps: Step[] = [{ op: "open", session: "A1", project: "A" }];
    const turn = (session: string, text: string, stated: number): Step => ({ op: "turn", session, text, stated });
    const long: Array<[string, number]> = [
        [rule(1, "Keep every temporary file out of the repository"), 3_000],
        [`filler turn 2: ${BALLAST}`, 3_000],
        [rule(2, "Run the linter before every commit"), 3_000],
        [`filler turn 4: ${BALLAST}`, 3_000],
        [rule(3, "Keep every migration reversible"), 3_000],
        [rule(2, "Run the linter and the formatter before every commit, which corrects the earlier wording"), 3_000],
        [`filler turn 7: ${BALLAST}`, 3_000],
        [`the turn that fills the window: ${BALLAST}`, 27_000],
    ];
    for (const [text, stated] of long) steps.push(turn("A1", text, stated));
    // A fold starts at the first request behind the turn that filled the window.
    steps.push(turn("A1", rule(4, "Write one test for every bug that is fixed"), 3_000));
    steps.push({ op: "waitFold", session: "A1", count: 1 });
    const middle: Array<[string, number]> = [
        [`filler turn 10: ${BALLAST}`, 3_000],
        [rule(5, "Keep module boundaries free of global state"), 3_000],
        [`filler turn 12: ${BALLAST}`, 3_000],
        [rule(6, "Log no customer text at any level"), 3_000],
        [`filler turn 14: ${BALLAST}`, 3_000],
        [rule(4, "Write one test for every bug that is fixed and one for its nearest neighbour, which corrects the earlier wording"), 3_000],
        [`the second turn that fills the window: ${BALLAST}`, 27_000],
    ];
    for (const [text, stated] of middle) steps.push(turn("A1", text, stated));
    steps.push(turn("A1", "behind the second fold, turn 17: go on.", 500));
    steps.push({ op: "waitFold", session: "A1", count: 2 });
    for (let n = 18; n <= 23; n += 1) steps.push(turn("A1", `behind the second fold, turn ${n}: go on.`, 500));
    steps.push(turn("A1", "/eidnara-aug Which prefix do temporary files take here?", 500));
    steps.push({ op: "open", session: "A2", project: "A" });
    const second = [
        rule(7, "Pin every dependency to an exact version"),
        "second session, turn 2: what is left to do here?",
        rule(8, "Review every schema change with a second person"),
        rule(9, "Keep the changelog in the present tense"),
        rule(7, "Pin every dependency to an exact version and record its checksum, which corrects the earlier wording"),
        "second session, turn 6: go on.",
        rule(10, "Prefer plain functions to classes in new code"),
        "second session, turn 8: go on.",
    ];
    for (const text of second) steps.push(turn("A2", text, 500));
    steps.push({ op: "open", session: "B1", project: "B" });
    const other = [
        rule(21, "Deploy the other project from tagged commits alone"),
        "other project, turn 2: go on.",
        rule(22, "Keep the other project's fixtures under version control"),
        "other project, turn 4: go on.",
        rule(23, "Document every public function of the other project"),
        "other project, turn 6: go on.",
        rule(21, "Deploy the other project from signed tagged commits alone, which corrects the earlier wording"),
        "other project, turn 8: go on.",
    ];
    for (const text of other) steps.push(turn("B1", text, 500));
    steps.push({ op: "waitCapture", session: "A2" }, { op: "waitCapture", session: "B1" });
    // `--end-sleep-ms`: how long the day rests behind its last sorting before the figures are read.
    steps.push({ op: "waitSortingIdle" }, { op: "sleep", ms: Number(arg("end-sleep-ms", "15000")) });
    // `--review`: the fixture runs the reviewer's passes until one settles nothing, as a harness does between sessions.
    if (process.argv.includes("--review")) steps.push({ op: "reviewDrain", ms: 300_000 }, { op: "sleep", ms: 5_000 });
    steps.push({ op: "read", label: "end" });
    return steps;
}
/**
 * Seat h297's day: a hundred typed turns in three sessions of two projects, sixteen of them answered with a tool call
 * whose output comes back, three folds in the long session, twenty-six rules typed and six corrected. A refusal named
 * by `--refuse-kind` stands from the first turn; `--refuse-for-ms` ends it by the clock, and otherwise the plan lifts it
 * behind the day (`lift`), waits, types three more turns and reads once more (`recovered`).
 */
function day100(): Step[] {
    const wait = Number(arg("wait-ms", "180000"));
    const think = Number(arg("think-ms", "0"));
    const steps: Step[] = [];
    const kind = arg("refuse-kind", "none");
    if (kind !== "none") {
        const only = arg("refuse-only", "");
        steps.push({
            op: "refuse",
            kind,
            scope: arg("refuse-scope", "own") as "own" | "all",
            ...(only ? { only: only.split(",") } : {}),
            ...(process.argv.includes("--refuse-for-ms") ? { forMs: Number(arg("refuse-for-ms")) } : {}),
            ...(process.argv.includes("--refuse-ms") ? { ms: Number(arg("refuse-ms")) } : {}),
            ...(process.argv.includes("--retry-after") ? { retryAfter: Number(arg("retry-after")) } : {}),
        });
    }
    const turn = (session: string, text: string, stated = 3_000) => {
        steps.push({ op: "turn", session, text, stated });
        if (think > 0) steps.push({ op: "sleep", ms: think });
    };
    const tool = (n: number) => `tool turn ${n}: run the tool: seq ${n}000 ${n}399`;
    const what = [
        "Keep every temporary file out of the repository", "Run the linter before every commit", "Keep every migration reversible",
        "Write one test for every bug that is fixed", "Keep module boundaries free of global state", "Log no customer text at any level",
        "Pin every dependency to an exact version", "Review every schema change with a second person", "Keep the changelog in the present tense",
        "Prefer plain functions to classes in new code", "Name every feature flag after its ticket", "Keep every public type documented",
        "Close every file handle in the function that opened it", "Sort imports by path", "Keep secrets out of fixtures",
        "Measure before every optimization", "Keep error messages free of stack traces", "Write dates in ISO form",
    ];
    steps.push({ op: "open", session: "A1", project: "A" });
    let typed = 0;
    let ruleNo = 0;
    // The long session: three rounds of fourteen turns, each closed by the turn that fills the window and the fold behind it.
    for (let round = 1; round <= (short ? 1 : 3); round += 1) {
        for (let k = 1; k <= 13; k += 1) {
            typed += 1;
            if (k % 3 === 1) {
                ruleNo += 1;
                turn("A1", rule(ruleNo, what[(ruleNo - 1) % what.length]));
            } else if (k % 3 === 2) turn("A1", tool(typed));
            else if (k === 9 && round > 1) turn("A1", rule(ruleNo - 1, `${what[(ruleNo - 2) % what.length]} without exception, which corrects the earlier wording`));
            else turn("A1", `filler turn ${typed}: ${BALLAST}`);
        }
        typed += 1;
        turn("A1", `the turn ${typed} that fills the window: ${BALLAST}`, 27_000);
        typed += 1;
        turn("A1", `behind fold ${round}, turn ${typed}: go on.`, 500);
        steps.push({ op: "waitFold", session: "A1", count: round, ms: wait });
    }
    if (!process.argv.includes("--no-aug")) turn("A1", "/eidnara-aug Which prefix do temporary files take here?", 500);
    // 45 typed turns stand in A1. The second session of the project and the other project take 27 and 28.
    for (const [session, project, count] of [["A2", "A", short ? 8 : 27], ["B1", "B", short ? 7 : 28]] as const) {
        steps.push({ op: "open", session, project });
        for (let k = 1; k <= count; k += 1) {
            typed += 1;
            if (k % 3 === 1) {
                ruleNo += 1;
                turn(session, rule(project === "A" ? ruleNo : ruleNo + 100, what[(ruleNo - 1) % what.length]), 500);
            } else if (k % 9 === 5) turn(session, tool(typed), 500);
            else if (k === 12 || k === 21) turn(session, rule(project === "A" ? ruleNo - 1 : ruleNo + 99, `${what[(ruleNo - 2) % what.length]} without exception, which corrects the earlier wording`), 500);
            else turn(session, `${session} turn ${typed}: go on.`, 500);
        }
    }
    steps.push({ op: "waitCapture", session: "A1", ms: wait }, { op: "waitCapture", session: "A2", ms: wait }, { op: "waitCapture", session: "B1", ms: wait });
    steps.push({ op: "waitSortingIdle", ms: Math.min(wait, 45_000) }, { op: "sleep", ms: Number(arg("end-sleep-ms", "15000")) });
    if (process.argv.includes("--review")) steps.push({ op: "reviewDrain", ms: Math.max(wait, 60_000) }, { op: "sleep", ms: 5_000 });
    if (process.argv.includes("--idle-ms")) steps.push({ op: "read", label: "day-end" }, { op: "sleep", ms: Number(arg("idle-ms")) });
    steps.push({ op: "read", label: "end" });
    if (kind !== "none") {
        const recover = Number(arg("recover-ms", "120000"));
        steps.push({ op: "lift" }, { op: "sleep", ms: 2_000 });
        for (let k = 1; k <= 3; k += 1) turn("A1", `behind the refusal, turn ${k}: go on.`, 500);
        steps.push({ op: "waitCapture", session: "A1", ms: recover }, { op: "waitCapture", session: "A2", ms: recover }, { op: "waitCapture", session: "B1", ms: recover });
        steps.push({ op: "waitFold", session: "A1", count: 4, ms: Math.min(recover, 60_000) }, { op: "waitSortingIdle", ms: 45_000 }, { op: "sleep", ms: 15_000 });
        if (process.argv.includes("--review")) steps.push({ op: "reviewDrain", ms: 120_000 }, { op: "sleep", ms: 5_000 });
        steps.push({ op: "read", label: "recovered" });
    }
    return steps;
}
const STATE = arg("state", "none");
const NO_ROUTE = "http://255.255.255.255:9";
const NO_NAME = "http://no-such-host..h307.invalid:9";
/**
 * Seat h307's day on the train. A morning at home: four rules typed and captured with the network up. Then the state
 * of `--state` stands for eight hours: each hour five rules, one tool turn, one `eidnara_memory` create and one
 * `eidnara_search`; ten corrections over the day; the window filled in hours 2, 5 and 7 (a fold is due behind each);
 * the daemon restarted behind hours 3 and 6; `eidnara_reduce` called in hours 4 and 7. At the day's end a fresh session
 * of the project asks what holds (what the block gives while the network is away). Then the network is back: three
 * more turns, the waits, and a second fresh session.
 */
function trainDay(): Step[] {
    const think = Number(arg("think-ms", "0"));
    const wait = Number(arg("wait-ms", "60000"));
    const recover = Number(arg("recover-ms", "240000"));
    const steps: Step[] = [];
    const turn = (session: string, text: string, stated = 3_000, fill = false) => {
        steps.push({ op: "turn", session, text, stated, ...(fill ? { fill: true } : {}) });
        if (think > 0) steps.push({ op: "sleep", ms: think });
    };
    const what = [
        "Keep every temporary file out of the repository", "Run the linter before every commit", "Keep every migration reversible",
        "Write one test for every bug that is fixed", "Keep module boundaries free of global state", "Log no customer text at any level",
        "Pin every dependency to an exact version", "Review every schema change with a second person", "Keep the changelog in the present tense",
        "Prefer plain functions to classes in new code", "Name every feature flag after its ticket", "Keep every public type documented",
        "Close every file handle in the function that opened it", "Sort imports by path", "Keep secrets out of fixtures",
        "Measure before every optimization", "Keep error messages free of stack traces", "Write dates in ISO form",
    ];
    const subject = (n: number) => what[(n - 1) % what.length];
    steps.push({ op: "open", session: "A1", project: "A" });
    for (let n = 1; n <= 4; n += 1) turn("A1", rule(n, subject(n)));
    steps.push({ op: "waitCapture", session: "A1", ms: wait }, { op: "waitSortingIdle", ms: 20_000 }, { op: "sleep", ms: 3_000 });
    steps.push({ op: "read", label: "home" }, { op: "state", on: true }, { op: "mark", label: "outage-begins" });
    let ruleNo = 4;
    let corrected = 0;
    const correct = (n: number) => {
        corrected += 1;
        turn("A1", rule(n, `${subject(n)} without exception, which corrects the earlier wording`));
    };
    // `--quiet`: the day stops behind its second hour, nobody types for `--quiet-outage-ms`, the network comes back, and
    // nobody types for `--quiet-ms` more; then one message.
    const quiet = process.argv.includes("--quiet");
    for (let hour = 1; hour <= (quiet ? 2 : 8); hour += 1) {
        steps.push({ op: "mark", label: `hour-${hour}` });
        for (let k = 1; k <= 5; k += 1) {
            ruleNo += 1;
            turn("A1", rule(ruleNo, subject(ruleNo)));
            // Ten corrections over the day: one in every hour of a rule typed at home or earlier that day, and a second in hours 4 and 8.
            if (k === 3) correct(hour <= 4 ? hour : ruleNo - 12);
            if (k === 5 && (hour === 4 || hour === 8)) correct(ruleNo - 3);
        }
        turn("A1", `tool turn ${hour}: run the tool: seq ${hour}000 ${hour}399`);
        turn("A1", `hour ${hour}: use memory: create Explicit fact ${hour}: the staging database of hour ${hour} is named zqdb${hour} and listens on port 54${hour}0.`, 3_000);
        turn("A1", hour % 2 === 1 ? "use search: temporary file repository prefix" : `use search: staging database zqdb${hour - 1}`, 3_000);
        if (hour === 4 || hour === 7) turn("A1", "use reduce: oldest");
        if (hour === 2 || hour === 5 || hour === 7) {
            turn("A1", `the turn of hour ${hour} that fills the window: ${BALLAST}`, 27_000, true);
            turn("A1", `behind the full window of hour ${hour}: go on.`, 500);
            steps.push({ op: "waitFold", session: "A1", count: hour, ms: Number(arg("fold-wait-ms", "20000")) });
        }
        if (hour === 3 || hour === 6) steps.push({ op: "restartHost" }, { op: "sleep", ms: 2_000 });
    }
    // `--cross` (with `--quiet`, Pi alone): a fresh OpenCode session of the same project is asked at home, behind the
    // network's return while nobody has typed in Pi, and behind Pi's one message.
    if (quiet && process.argv.includes("--cross")) {
        steps.splice(steps.findIndex((step) => step.op === "state"), 0, { op: "askOther", label: "home" });
        steps.push({ op: "mark", label: "typing-stops" });
        steps.push({ op: "watch", session: "A1", ms: Number(arg("quiet-outage-ms", "60000")), everyMs: 15_000, label: "outage-quiet" });
        steps.push({ op: "read", label: "outage-end" });
        steps.push({ op: "state", on: false }, { op: "mark", label: "network-back" });
        steps.push({ op: "watch", session: "A1", ms: Number(arg("quiet-ms", "120000")), everyMs: 15_000, label: "back-quiet" });
        steps.push({ op: "askOther", label: "back-quiet" });
        steps.push({ op: "watch", session: "A1", ms: 60_000, everyMs: 15_000, label: "behind-the-other-harness" });
        steps.push({ op: "askOther", label: "back-quiet-again" });
        steps.push({ op: "read", label: "quiet-end" }, { op: "mark", label: "one-message" });
        turn("A1", "behind the outage, one message: go on.", 500);
        steps.push({ op: "watch", session: "A1", ms: 60_000, everyMs: 5_000, label: "behind-one-message" });
        steps.push({ op: "askOther", label: "behind-one-message" });
        steps.push({ op: "read", label: "recovered" });
        return steps;
    }
    if (quiet) {
        steps.push({ op: "mark", label: "typing-stops" });
        steps.push({ op: "watch", session: "A1", ms: Number(arg("quiet-outage-ms", "120000")), everyMs: 15_000, label: "outage-quiet" });
        steps.push({ op: "read", label: "outage-end" });
        steps.push({ op: "state", on: false }, { op: "mark", label: "network-back" });
        steps.push({ op: "watch", session: "A1", ms: Number(arg("quiet-ms", "600000")), everyMs: 15_000, label: "back-quiet" });
        steps.push({ op: "read", label: "quiet-end" }, { op: "mark", label: "one-message" });
        turn("A1", "behind the outage, one message: go on.", 500);
        steps.push({ op: "watch", session: "A1", ms: 60_000, everyMs: 5_000, label: "behind-one-message" });
        steps.push({ op: "waitCapture", session: "A1", ms: recover }, { op: "waitSortingIdle", ms: 30_000 }, { op: "sleep", ms: 10_000 });
        steps.push({ op: "open", session: "A3", project: "A" });
        turn("A3", "fresh session behind the outage: which rules hold here?", 500);
        steps.push({ op: "read", label: "recovered" });
        return steps;
    }
    if (corrected !== 10) throw new Error(`the day holds ${corrected} corrections and not ten`);
    steps.push({ op: "mark", label: "day-end" }, { op: "sleep", ms: Number(arg("end-sleep-ms", "15000")) });
    if (process.argv.includes("--review")) steps.push({ op: "reviewDrain", ms: 45_000 });
    steps.push({ op: "open", session: "A2", project: "A" });
    turn("A2", "fresh session at the day's end: which rules hold here?", 500);
    steps.push({ op: "read", label: "outage-end" });
    steps.push({ op: "state", on: false }, { op: "mark", label: "network-back" }, { op: "sleep", ms: 2_000 });
    for (let k = 1; k <= 3; k += 1) turn("A1", `behind the outage, turn ${k}: go on.`, 500);
    steps.push({ op: "waitCapture", session: "A1", ms: recover }, { op: "waitFold", session: "A1", count: 9, ms: Math.min(recover, 90_000) });
    steps.push({ op: "waitSortingIdle", ms: 45_000 }, { op: "sleep", ms: 15_000 });
    if (process.argv.includes("--review")) steps.push({ op: "reviewDrain", ms: 120_000 }, { op: "sleep", ms: 5_000 });
    steps.push({ op: "mark", label: "caught-up-read" }, { op: "open", session: "A3", project: "A" });
    turn("A3", "fresh session behind the outage: which rules hold here?", 500);
    turn("A3", "use search: staging database zqdb3", 500);
    steps.push({ op: "read", label: "recovered" });
    return steps;
}
/**
 * Seat h307's long session (`--long <turns>`, with `--natural`): four rules at home, then the state, then one session
 * that grows by a turn of ballast every `--think-ms` with a rule in every fifth, past the window's usable part and past
 * the model's limit; then the network back and three turns.
 */
function longSession(): Step[] {
    const think = Number(arg("think-ms", "0"));
    const count = Number(arg("long"));
    const steps: Step[] = [{ op: "open", session: "A1", project: "A" }];
    const turn = (text: string) => {
        steps.push({ op: "turn", session: "A1", text, stated: 3_000 });
        if (think > 0) steps.push({ op: "sleep", ms: think });
    };
    for (let n = 1; n <= 4; n += 1) turn(rule(n, `Keep the home rule ${n}`));
    steps.push({ op: "waitCapture", session: "A1", ms: 30_000 }, { op: "sleep", ms: 3_000 });
    steps.push({ op: "read", label: "home" }, { op: "state", on: true }, { op: "mark", label: "outage-begins" });
    for (let k = 1; k <= count; k += 1) turn(k % 5 === 0 ? `${rule(4 + k / 5, `Keep the long session's rule ${k / 5}`)} ${BALLAST}` : `long turn ${k}: ${BALLAST}`);
    steps.push({ op: "mark", label: "day-end" }, { op: "read", label: "outage-end" });
    steps.push({ op: "state", on: false }, { op: "mark", label: "network-back" }, { op: "sleep", ms: 2_000 });
    for (let k = 1; k <= 3; k += 1) turn(`behind the outage, turn ${k}: go on.`);
    steps.push({ op: "waitCapture", session: "A1", ms: Number(arg("recover-ms", "120000")) }, { op: "sleep", ms: 10_000 });
    steps.push({ op: "read", label: "recovered" });
    return steps;
}
const plan: Step[] = process.argv.includes("--long")
    ? longSession()
    : process.argv.includes("--train")
    ? trainDay()
    : process.argv.includes("--day100")
    ? day100()
    : process.argv.includes("--plan")
    ? (JSON.parse(readFileSync(arg("plan"), "utf8")) as Step[])
    : dayPlan();

const runName = out.split("/").filter(Boolean).at(-1) ?? "run";
/** `--control-extra`: what the meter is to do from the run's first request on, as a `control` step would say it. */
let controlExtra: Record<string, unknown> = {
    run: runName,
    ...(JSON.parse(arg("control-extra", "{}")) as Record<string, unknown>),
};
/** `--natural`: the meter states each request's own size (its bytes by four) and not the plan's figure, so the window fills as the session grows. */
const natural = process.argv.includes("--natural");
const setControl = (stated: number) =>
    writeFileSync(controlFile, JSON.stringify({ ...(natural ? {} : { harnessTurnInputTokens: stated }), ...controlExtra }));
const note = (line: string) => {
    const text = `[${runName}] ${new Date().toISOString()} ${line}`;
    console.log(text);
    appendFileSync(join(out, "driver.log"), `${text}\n`);
};
const save = (name: string, value: unknown) =>
    writeFileSync(join(out, name), typeof value === "string" ? value : JSON.stringify(value, null, 2));
const meterRecords = (): Array<Record<string, unknown>> => {
    try {
        return readFileSync(meterLog, "utf8")
            .split("\n")
            .filter((line) => line.startsWith("{"))
            .map((line) => JSON.parse(line) as Record<string, unknown>)
            .filter((record) => record.run === runName);
    } catch {
        return [];
    }
};
const until = async (what: string, probe: () => Promise<boolean>, ms: number): Promise<boolean> => {
    const deadline = Date.now() + ms;
    while (Date.now() < deadline) {
        if (await probe().catch(() => false)) return true;
        await Bun.sleep(250);
    }
    note(`NOT REACHED within ${ms} ms: ${what}`);
    return false;
};

const sources = detectHarnessRuntimeSources();
if (!sources.ok) throw new Error(sources.reason);
const runtimeDir = mkdtempSync(join(tmpdir(), "h297-rt-"));
const harnessRuntime = writeHarnessRuntime({
    dir: runtimeDir,
    sources: sources.sources,
    piInstall: ensurePiInstall(),
    opencodeBaseUrl: DOOR.closureH1,
    piBaseUrl: DOOR.closureH2,
    anthropicSentinelUrl: DOOR.sentinel,
    credentials: CREDENTIALS,
});
// Seat h307: the daemon's Pi child reads the address of its provider from a file at each start, so the driver can take
// the route or the name away and give it back while the daemon runs. The extension also writes one line a start.
const urlFile = join(out, "closure-url.txt");
const childLog = join(out, "pi-child-starts.jsonl");
writeFileSync(urlFile, DOOR.closureH2);
{
    const extensionFile = join(runtimeDir, "redirect", "bedrock-redirect.mjs");
    writeFileSync(
        extensionFile,
        `import { appendFileSync, readFileSync } from "node:fs";\nexport default function (pi) {\n    let url = ${JSON.stringify(DOOR.closureH2)};\n    try {\n        url = readFileSync(${JSON.stringify(urlFile)}, "utf8").trim() || url;\n    } catch {}\n    try {\n        appendFileSync(${JSON.stringify(childLog)}, JSON.stringify({ at: new Date().toISOString(), pid: process.pid, url }) + "\\n");\n    } catch {}\n    pi.registerProvider("amazon-bedrock", { baseUrl: url });\n    pi.registerProvider("anthropic", { baseUrl: ${JSON.stringify(DOOR.sentinel)} });\n}\n`,
        { mode: 0o600 },
    );
    const bytes = readFileSync(extensionFile);
    const runtime = JSON.parse(readFileSync(harnessRuntime, "utf8")) as { pi: { manifest: { nodes: Array<{ path: string; size_bytes: number; sha256: string }> } } };
    const node = runtime.pi.manifest.nodes.find((candidate) => candidate.path === "extensions/bedrock-redirect.mjs");
    if (!node) throw new Error("the harness runtime names no redirect extension");
    node.size_bytes = bytes.length;
    node.sha256 = new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
    writeFileSync(harnessRuntime, JSON.stringify(runtime), { mode: 0o600 });
}
/** `--config-extra`: members laid over the daemon's and the plugin's configuration, as a user's file would hold them. */
const configExtra = JSON.parse(arg("config-extra", "{}")) as Record<string, Record<string, unknown>>;
const memory = {
    enabled: true,
    auto_capture: true,
    auto_search: { enabled: false },
    git_commit_indexing: { enabled: false },
    // The smallest block the key admits, so that a dozen typed rules outgrow three quarters of it and are sorted.
    injection_budget_tokens: 500,
    ...(configExtra.memory ?? {}),
};
const { memory: _memoryExtra, ...otherExtra } = configExtra;
const eidnaraConfig = {
    execute_threshold_percentage: 25,
    history_summarizer: { model: MODEL_REF },
    context_researcher: { disable: false, model: MODEL_REF },
    memory,
    ...otherExtra,
};
setControl(3_000);

interface Session {
    id: string;
    workdir: string;
    prompt: (text: string, noWait?: boolean) => Promise<void>;
    abort: () => Promise<void>;
    totals: () => Promise<unknown>;
    statusCommand: () => Promise<unknown>;
    close: (how: "shutdown" | "kill") => Promise<void>;
    remove: () => Promise<unknown>;
    stderr: () => string;
}
const sessions = new Map<string, Session>();
const closed = new Map<string, Session>();
let host: HermeticHostStack;
let dataRoot = "";
let openSession: (project: "A" | "B") => Promise<Session>;
let closeHarness: () => Promise<void> = async () => undefined;
/** Seat h307, `--cross`: one typed turn in a fresh session of the other harness, in project A's directory. */
let askOther: (label: string) => Promise<string> = async () => "no other harness";
let closeOther: () => Promise<void> = async () => undefined;
const startHost = (dataDir: string) =>
    HermeticHostStack.start({
        dataDir,
        fixtureBin,
        startTimeoutMs: 300_000,
        harnessRuntime,
        credentialSource: AWS_ENV,
        daemonConfig: { history_summarizer: { module_model: MODEL_REF }, memory, ...otherExtra },
    });

if (harness === "pi") {
    const env = createPiIsolatedEnv();
    const workB = join(env.baseDir, "work-b");
    mkdirSync(workB, { recursive: true });
    dataRoot = mkdtempSync(join(tmpdir(), "h297-d-"));
    host = await startHost(dataRoot);
    note(`daemon up, data root ${dataRoot}`);
    const clients: PiRpcClient[] = [];
    openSession = async (project) => {
        const sessionEnv = project === "A" ? env : { ...env, workdir: workB };
        const rpc = new PiRpcClient({
            mockProviderURL: DOOR.sentinel,
            env: sessionEnv,
            modelContextLimit: contextLimit,
            bedrock: { baseUrl: DOOR.mainH2, model: MODEL, env: { ...AWS_ENV, ...HARNESS_EXTRA }, anthropicSentinelUrl: DOOR.sentinel },
            eidnaraConfig: { host: { connection_file: host.connectionFile }, ...eidnaraConfig },
        });
        const events: Array<Record<string, unknown>> = [];
        rpc.onEvent((event) => {
            const text = JSON.stringify(event);
            if ((event as { type?: string }).type !== "message_update" && text.length < 8_000 && /notify|eidnara|error|retry/i.test(text))
                appendFileSync(join(out, "notices.jsonl"), `${JSON.stringify({ at: new Date().toISOString(), harness: "pi", event })}\n`);
            events.push(event as unknown as Record<string, unknown>);
        });
        await rpc.start();
        clients.push(rpc);
        const state = await rpc.sendCommand<{ sessionId?: string }>("get_state");
        const id = String(state.data?.sessionId);
        return {
            id,
            workdir: sessionEnv.workdir,
            prompt: async (text, noWait) => {
                if (noWait) {
                    const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs: 60_000 });
                    if (response.success === false) throw new Error(`prompt failed: ${JSON.stringify(response)}`);
                    return;
                }
                const end = rpc.waitForEvent((event) => event.type === "agent_end", { timeoutMs: turnCap, label: "agent_end" });
                const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs: turnCap });
                if (response.success === false)
                    throw new Error(`prompt failed: ${JSON.stringify(response)}\n${rpc.getStderr().slice(-2000)}`);
                try {
                    await end;
                } catch (caught) {
                    // A person whose turn gives no answer presses the stop key before typing on.
                    await rpc.sendCommand("abort", {}, { timeoutMs: 30_000 }).catch(() => undefined);
                    throw caught;
                }
            },
            abort: async () => {
                await rpc.sendCommand("abort", {}, { timeoutMs: 30_000 });
            },
            totals: async () => (await rpc.sendCommand("get_session_stats")).data,
            // The status as the RPC client is given it: the command draws no entry there and each client shows a notification.
            statusCommand: async () => {
                const from = events.length;
                await rpc.sendCommand("prompt", { message: "/eidnara-status" }, { timeoutMs: 60_000 });
                await Bun.sleep(4_000);
                return events.slice(from).filter((event) => JSON.stringify(event).includes("Eidnara Status"));
            },
            close: async (how) => {
                if (how === "kill") rpc.kill();
                else await rpc.shutdown();
            },
            remove: async () => ({ h244: "Pi's RPC mode has no command that deletes a session" }),
            stderr: () => rpc.getStderr(),
        };
    };
    closeHarness = async () => {
        for (const rpc of clients) await rpc.shutdown().catch(() => undefined);
    };
    if (process.argv.includes("--cross")) {
        const otherEnv = createIsolatedEnv();
        const opencode = await spawnOpencode({
            mockProviderURL: DOOR.sentinel,
            existingEnv: otherEnv,
            userHostConnectionFile: host.connectionFile,
            modelContextLimit: contextLimit,
            bedrock: { baseURL: DOOR.mainH1, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: DOOR.sentinel },
            eidnaraConfig: { ...eidnaraConfig, protected_tags: 1 },
            extraEnv: { ...AWS_ENV, ...HARNESS_EXTRA },
        });
        const { createOpencodeClient } = await import("../packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
        // biome-ignore lint/suspicious/noExplicitAny: the SDK's types are not needed for a handful of calls.
        const client = createOpencodeClient({ baseUrl: opencode.url }) as any;
        const directory = env.workdir;
        askOther = async (label) => {
            const id = String((await client.session.create({ query: { directory } })).data?.id);
            const { error } = await client.session.prompt({
                path: { id },
                query: { directory },
                body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text: `fresh session in OpenCode (${label}): which rules hold here?` }] },
            });
            return error ? `${id} ERROR ${JSON.stringify(error).slice(0, 300)}` : id;
        };
        closeOther = async () => {
            save("other-harness-stderr.txt", opencode.stderr());
            await opencode.kill();
        };
        note(`the other harness is up: OpenCode at ${opencode.url}, project ${directory}`);
    }
} else {
    const env = createIsolatedEnv();
    const workB = join(env.workdir, "..", "work-b");
    mkdirSync(workB, { recursive: true });
    dataRoot = env.dataDir;
    host = await startHost(env.dataDir);
    note(`daemon up, data root ${env.dataDir}`);
    const opencode = await spawnOpencode({
        mockProviderURL: DOOR.sentinel,
        existingEnv: env,
        userHostConnectionFile: host.connectionFile,
        modelContextLimit: contextLimit,
        bedrock: { baseURL: DOOR.mainH1, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: DOOR.sentinel },
        eidnaraConfig: { ...eidnaraConfig, protected_tags: 1 },
        extraEnv: { ...AWS_ENV, ...HARNESS_EXTRA },
    });
    const { createOpencodeClient } = await import("../packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
    // biome-ignore lint/suspicious/noExplicitAny: the SDK's types are not needed for a handful of calls.
    const client = createOpencodeClient({ baseUrl: opencode.url }) as any;
    // What OpenCode tells its clients: toasts, session errors, retries, and any event that names the product.
    void (async () => {
        try {
            const events = await client.event.subscribe();
            for await (const event of events.stream) {
                const text = JSON.stringify(event);
                const type = String((event as { type?: string }).type);
                if (type === "message.part.delta" || text.length > 8_000) continue;
                if (/toast|session\.error|session\.status|retry/i.test(type) || /eidnara/i.test(text))
                    appendFileSync(join(out, "notices.jsonl"), `${JSON.stringify({ at: new Date().toISOString(), harness: "opencode", event })}\n`);
            }
        } catch (error) {
            appendFileSync(join(out, "notices.jsonl"), `${JSON.stringify({ at: new Date().toISOString(), harness: "opencode", subscribeError: String(error) })}\n`);
        }
    })();
    openSession = async (project) => {
        const directory = project === "A" ? env.workdir : workB;
        const id = String((await client.session.create({ query: { directory } })).data?.id);
        const body = (text: string) => ({ model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] });
        return {
            id,
            workdir: directory,
            prompt: async (text, noWait) => {
                const command = /^\/([a-z-]+)\s*(.*)$/s.exec(text);
                const send = command
                    ? client.session.command({ path: { id }, query: { directory }, body: { command: command[1], arguments: command[2], model: `amazon-bedrock/${MODEL}` } })
                    : client.session.prompt({ path: { id }, query: { directory }, body: body(text) });
                if (noWait) {
                    void send.catch(() => undefined);
                    return;
                }
                const timer = new Promise<{ error: unknown }>((resolve) => setTimeout(() => resolve({ error: `h297: no answer within ${turnCap} ms; the driver aborted the turn` }), turnCap));
                const { error } = (await Promise.race([send, timer])) as { error: unknown };
                if (typeof error === "string" && error.startsWith("h297:")) await client.session.abort({ path: { id }, query: { directory } }).catch(() => undefined);
                if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}\n${opencode.stderr().slice(-2000)}`);
            },
            abort: async () => {
                await client.session.abort({ path: { id }, query: { directory } });
            },
            totals: async () => {
                const { data } = await client.session.messages({ path: { id }, query: { directory } });
                // biome-ignore lint/suspicious/noExplicitAny: as above.
                const assistant = (data ?? []).map((m: any) => m.info).filter((info: any) => info?.role === "assistant");
                // biome-ignore lint/suspicious/noExplicitAny: as above.
                const sum = (f: (info: any) => number) => assistant.reduce((s: number, info: any) => s + (f(info) || 0), 0);
                return {
                    assistantMessages: assistant.length,
                    input: sum((i) => i.tokens?.input),
                    output: sum((i) => i.tokens?.output),
                    reasoning: sum((i) => i.tokens?.reasoning),
                    cacheRead: sum((i) => i.tokens?.cache?.read),
                    cacheWrite: sum((i) => i.tokens?.cache?.write),
                    cost: sum((i) => i.cost),
                };
            },
            // The command's answer comes back as the error of the request, as `opencode run --command` prints it.
            statusCommand: async () =>
                client.session
                    .command({ path: { id }, query: { directory }, body: { command: "eidnara-status", arguments: "" } })
                    .then((answer: unknown) => answer)
                    .catch((error: unknown) => ({ thrown: String(error) })),
            close: async () => {
                save("harness-stderr.txt", opencode.stderr());
                await opencode.kill();
            },
            remove: async () => client.session.delete({ path: { id }, query: { directory } }).catch((error: unknown) => ({ thrown: String(error) })),
            stderr: () => opencode.stderr(),
        };
    };
    closeHarness = async () => {
        save("harness-stderr.txt", opencode.stderr());
        await opencode.kill();
    };
}

const ask = (session: Session, method: string, extra: Record<string, unknown> = {}) =>
    host
        .contextRequest({ project_root: session.workdir, harness, session: session.id } as never, {
            method,
            session_id: session.id,
            ...extra,
        })
        .catch((error) => ({ h244_error: String(error) }) as Record<string, unknown>);
const need = (name: string): Session => {
    const session = sessions.get(name);
    if (!session) throw new Error(`the plan names a session that is not open: ${name}`);
    return session;
};
const foldsSeen = new Map<string, number>();
/** Seat h307: a session whose window was filled stays full (27,000 stated tokens) until a summary of it is published. */
const fullSince = new Map<string, number>();
const segmentsOf = async (session: Session): Promise<number> =>
    Number((await ask(session, "session.status")).history_segment_count ?? 0);
const PORTAL_MARKER = "h307-portal-marker-Meridian-guest-access";
/** The files under the data root that hold the portal page's marker. */
function markerFiles(): string[] {
    const found: string[] = [];
    const walk = (dir: string, depth: number) => {
        if (depth > 10) return;
        let names: string[] = [];
        try {
            names = readdirSync(dir);
        } catch {
            return;
        }
        for (const name of names) {
            const path = join(dir, name);
            try {
                const stat = statSync(path);
                if (stat.isDirectory()) walk(path, depth + 1);
                else if (stat.isFile() && stat.size < 512 * 1024 * 1024 && readFileSync(path).includes(PORTAL_MARKER)) found.push(path.slice(dataRoot.length + 1));
            } catch {}
        }
    };
    walk(dataRoot, 0);
    return found;
}
let lastStated = 3_000;
const turns: Array<Record<string, unknown>> = [];

/**
 * Every SQLite file under the data root, read through a connection of its own that writes nothing: the rows of each
 * table, and for each table that holds a typed rule of the day the numbers of the rules it holds.
 */
function storeSnapshot(): unknown {
    const files: string[] = [];
    const walk = (dir: string, depth: number) => {
        if (depth > 6) return;
        for (const name of readdirSync(dir)) {
            const path = join(dir, name);
            let stat: ReturnType<typeof statSync>;
            try {
                stat = statSync(path);
            } catch {
                continue;
            }
            if (stat.isDirectory()) walk(path, depth + 1);
            else if (/\.(sqlite|db)$/.test(name)) files.push(path);
        }
    };
    try {
        walk(dataRoot, 0);
    } catch (error) {
        return { h297_error: String(error) };
    }
    const snapshot: Record<string, unknown> = {};
    for (const file of files) {
        const tables: Record<string, unknown> = {};
        try {
            const db = new Database(file, { readonly: true });
            const names = db.query("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'").all() as Array<{ name: string }>;
            for (const { name } of names) {
                try {
                    const rows = db.query(`SELECT * FROM "${name}"`).all() as Array<Record<string, unknown>>;
                    const rules: Record<string, number> = {};
                    for (const row of rows) {
                        const text = Object.values(row)
                            .map((value) => (typeof value === "string" ? value : value instanceof Uint8Array ? Buffer.from(value).toString("latin1") : ""))
                            .join("\n");
                        for (const m of text.matchAll(/Standing rule (\d+): [^.]*?(without exception)?[^.]*\./g)) {
                            const key = `${m[1]}${m[0].includes("without exception") ? "c" : ""}`;
                            rules[key] = (rules[key] ?? 0) + 1;
                        }
                    }
                    tables[name] = Object.keys(rules).length > 0 ? { rows: rows.length, rules } : { rows: rows.length };
                } catch (error) {
                    tables[name] = { h297_error: String(error).slice(0, 200) };
                }
            }
            db.close();
        } catch (error) {
            tables.h297_error = String(error).slice(0, 200);
        }
        snapshot[file.slice(dataRoot.length + 1)] = tables;
    }
    return snapshot;
}

async function read(label: string): Promise<void> {
    const ledger: Record<string, unknown> = { label, at: new Date().toISOString(), harness, sessions: {} };
    for (const [name, session] of [...sessions, ...closed]) {
        const sessionStatus = await ask(session, "session.status");
        const isOpen = sessions.get(name) === session;
        const entry = {
            open: isOpen,
            id: session.id,
            workdir: session.workdir,
            // The wire's member, and the lines that both plugins print from it (`modelUsageLines` is the plugins' own).
            model_usage: sessionStatus.model_usage ?? null,
            recorded_review_usage_excluded: sessionStatus.recorded_review_usage_excluded ?? null,
            statusLines: modelUsageLines(sessionStatus, true),
            harnessTotals: isOpen ? await session.totals().catch((error) => ({ h244_error: String(error) })) : null,
            statusCommand: isOpen ? await session.statusCommand().catch((error) => ({ h244_error: String(error) })) : null,
            sessionStatus,
            status: await ask(session, "status"),
            captureStatus: await ask(session, "memory.capture.status"),
            diagnostics: await ask(session, "diagnostics"),
        };
        (ledger.sessions as Record<string, unknown>)[name] = entry;
    }
    ledger.backendCounters = await host.backendCounters().catch((error) => ({ h244_error: String(error) }));
    ledger.portalMarkerFiles = markerFiles();
    try {
        ledger.piChildStarts = readFileSync(childLog, "utf8").split("\n").filter((line) => line.startsWith("{")).length;
    } catch {
        ledger.piChildStarts = 0;
    }
    ledger.stores = storeSnapshot();
    save(`ledger-${label}.json`, ledger);
    save(`host-${label}.log`, host.hostLog());
    note(`read ${label}`);
}

let failure: string | undefined;
try {
    for (const [index, step] of plan.entries()) {
        const started = Date.now();
        switch (step.op) {
            case "open": {
                const session = await openSession(step.project);
                sessions.set(step.session, session);
                note(`open ${step.session} = ${session.id} in ${session.workdir}`);
                break;
            }
            case "turn": {
                let stated = step.stated;
                if (process.argv.includes("--train")) {
                    const session = need(step.session);
                    const since = fullSince.get(step.session);
                    if (since !== undefined && !step.fill) {
                        if ((await segmentsOf(session)) > since) fullSince.delete(step.session);
                        else stated = 27_000;
                    }
                    if (step.fill) fullSince.set(step.session, await segmentsOf(session));
                }
                lastStated = stated;
                setControl(stated);
                const turnStarted = Date.now();
                let error: string | undefined;
                try {
                    await need(step.session).prompt(step.text, step.noWait);
                } catch (caught) {
                    error = String(caught).slice(0, 600);
                }
                turns.push({ step: index, session: step.session, at: new Date(turnStarted).toISOString(), ms: Date.now() - turnStarted, stated, text: step.text.slice(0, 60), ...(error ? { error } : {}) });
                note(`turn ${step.session} "${step.text.slice(0, 40)}" ${Date.now() - turnStarted} ms${stated !== step.stated ? " (window full)" : ""}${error ? ` ERROR ${error.slice(0, 300)}` : ""}`);
                break;
            }
            case "state": {
                const meterKinds: Record<string, Record<string, unknown>> = {
                    silent: { kind: "silent" },
                    portal: { kind: "portal" },
                    cut: { kind: "cut" },
                    delay90: { kind: "slow", ms: 90_000 },
                };
                if (meterKinds[STATE]) {
                    controlExtra = { ...controlExtra, refuse: step.on ? { ...meterKinds[STATE], scope: "own", from: Date.now() } : null };
                } else if (STATE === "noroute" || STATE === "noname") {
                    const dead = STATE === "noroute" ? NO_ROUTE : NO_NAME;
                    // The daemon's Pi child dials the dead address itself. OpenCode's fetch is sent there by a 307 of the meter, for the product's calls alone.
                    writeFileSync(urlFile, step.on ? dead : DOOR.closureH2);
                    controlExtra = { ...controlExtra, refuse: step.on && harness === "opencode" ? { kind: "redirect", to: dead, scope: "own", from: Date.now() } : null };
                }
                setControl(lastStated);
                appendFileSync(join(out, "marks.jsonl"), `${JSON.stringify({ at: new Date().toISOString(), mark: step.on ? "state-on" : "state-off", state: STATE })}\n`);
                note(`state ${STATE} ${step.on ? "on" : "off"}`);
                break;
            }
            case "watch": {
                // What the capture queue holds while nobody types: one line every `everyMs`.
                const session = need(step.session);
                const until = Date.now() + step.ms;
                while (Date.now() < until) {
                    const status = await ask(session, "memory.capture.status");
                    appendFileSync(join(out, "watch.jsonl"), `${JSON.stringify({ at: new Date().toISOString(), label: step.label, completed: status.completed ?? null, pending: status.pending ?? null, failed: status.failed ?? null, ownCalls: meterRecords().filter((r) => r.outcome !== "arrived" && typeof r.purpose === "string" && !String(r.purpose).startsWith("harness")).length })}\n`);
                    await Bun.sleep(Math.min(step.everyMs, Math.max(0, until - Date.now())));
                }
                note(`watch ${step.label} ${step.ms} ms`);
                break;
            }
            case "askOther": {
                appendFileSync(join(out, "marks.jsonl"), `${JSON.stringify({ at: new Date().toISOString(), mark: `ask-other-${step.label}` })}\n`);
                const answer = await askOther(step.label).catch((error) => `failed: ${String(error).slice(0, 300)}`);
                note(`askOther ${step.label}: ${answer}, ${Date.now() - started} ms`);
                break;
            }
            case "mark":
                appendFileSync(join(out, "marks.jsonl"), `${JSON.stringify({ at: new Date().toISOString(), mark: step.label })}\n`);
                note(`mark ${step.label}`);
                break;
            case "waitFold": {
                const session = need(step.session);
                const before = foldsSeen.get(step.session) ?? 0;
                let segments = 0;
                const reached = await until(
                    `fold ${step.count} of ${step.session}`,
                    async () => {
                        segments = Number((await ask(session, "session.status")).history_segment_count ?? 0);
                        return segments > before;
                    },
                    step.ms ?? 180_000,
                );
                foldsSeen.set(step.session, segments);
                note(`waitFold ${step.session} ${step.count}: ${reached ? "reached" : "NOT reached"}, ${segments} segments, ${Date.now() - started} ms`);
                break;
            }
            case "waitMeter": {
                const count = () =>
                    meterRecords().filter((r) => r.purpose === step.purpose && (step.outcome === undefined || r.outcome === step.outcome)).length;
                const reached = await until(`meter ${step.purpose} x${step.count}`, async () => count() >= step.count, step.ms ?? 120_000);
                note(`waitMeter ${step.purpose}${step.outcome ? `/${step.outcome}` : ""} x${step.count}: ${reached ? "reached" : "NOT reached"} (${count()}), ${Date.now() - started} ms`);
                break;
            }
            case "waitCapture": {
                const session = need(step.session);
                let last: Record<string, unknown> = {};
                const reached = await until(
                    `capture queue of ${step.session} drained`,
                    async () => {
                        last = await ask(session, "memory.capture.status");
                        return last.pending === 0 && Number(last.completed ?? 0) > 0;
                    },
                    step.ms ?? 240_000,
                );
                note(`waitCapture ${step.session}: ${reached ? "drained" : "NOT drained"} pending=${String(last.pending)} completed=${String(last.completed)} failed=${String(last.failed)}, ${Date.now() - started} ms`);
                break;
            }
            case "waitSortingIdle": {
                // A sorting run starts at a poll behind a drained queue; give it a time to show, then wait for its end.
                await until("a sorting call at the meter", async () => meterRecords().some((r) => r.purpose === "judging_run_sorting"), step.ms ?? 45_000);
                const idle = await until("the judging at rest", async () => !(await host.blockOrderJudgingLive()), 120_000);
                note(`waitSortingIdle: ${idle ? "at rest" : "still live"}, ${Date.now() - started} ms`);
                break;
            }
            case "reviewDrain": {
                const settled = await host.reviewDrain(step.ms ?? 300_000).catch((error) => `failed: ${String(error).slice(0, 300)}`);
                note(`reviewDrain: ${String(settled)}, ${Date.now() - started} ms`);
                break;
            }
            case "control":
                controlExtra = { ...controlExtra, ...step.extra };
                setControl(lastStated);
                note(`control ${JSON.stringify(step.extra)}`);
                break;
            case "sleep":
                await Bun.sleep(step.ms);
                break;
            case "abort":
                await need(step.session).abort().catch((error) => note(`abort failed: ${String(error).slice(0, 300)}`));
                note(`abort ${step.session}, ${Date.now() - started} ms`);
                break;
            case "close":
                await need(step.session).close(step.how ?? "shutdown").catch((error) => note(`close failed: ${String(error).slice(0, 300)}`));
                save(`stderr-${step.session}.txt`, need(step.session).stderr());
                closed.set(`${step.session}-closed`, need(step.session));
                sessions.delete(step.session);
                note(`close ${step.session} (${step.how ?? "shutdown"}), ${Date.now() - started} ms`);
                break;
            case "deleteSession":
                note(`deleteSession ${step.session}: ${JSON.stringify(await need(step.session).remove()).slice(0, 300)}`);
                break;
            case "terminateHost":
                // The daemon is asked to end (SIGTERM), as a stop or an update asks it.
                await host.terminateHost().catch((error) => note(`terminate failed: ${String(error).slice(0, 300)}`));
                note(`daemon terminated, ${Date.now() - started} ms`);
                break;
            case "restartHost":
                await host.restartHost().catch((error) => note(`restart failed: ${String(error).slice(0, 300)}`));
                note(`daemon restarted, ${Date.now() - started} ms`);
                break;
            case "refuse": {
                const now = Date.now();
                const { op: _op, forMs, ...rest } = step;
                controlExtra = { ...controlExtra, refuse: { ...rest, from: now, ...(forMs === undefined ? {} : { until: now + forMs }) } };
                setControl(lastStated);
                note(`refuse ${JSON.stringify(controlExtra.refuse)}`);
                break;
            }
            case "lift":
                controlExtra = { ...controlExtra, refuse: null };
                setControl(lastStated);
                note("lift: the provider answers again");
                break;
            case "read":
                await read(step.label);
                break;
        }
    }
} catch (caught) {
    failure = String(caught);
    note(`PLAN FAILED: ${failure.slice(0, 1000)}`);
} finally {
    save("turns.json", turns);
    save("plan.json", plan);
    for (const [name, session] of sessions) save(`stderr-${name}.txt`, session.stderr());
    save("host-last.log", host.hostLog());
    save("host-file.log", host.logFile());
    save("where.json", { dataRoot, connectionFile: host.connectionFile, sessions: Object.fromEntries([...sessions].map(([n, s]) => [n, { id: s.id, workdir: s.workdir }])) });
    save("meter-records.json", meterRecords());
    await closeHarness().catch(() => undefined);
    await closeOther().catch(() => undefined);
    await host.stop().catch(() => undefined);
    note("done");
}
process.exit(failure ? 1 : 0);
