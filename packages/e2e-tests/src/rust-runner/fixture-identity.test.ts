import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { type ChildProcessByStdio, spawn } from "node:child_process";
import {
    chmodSync,
    existsSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import type { Readable, Writable } from "node:stream";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { noteFixtureRoot, removeFixtureRoot } from "./fixture-root";
import { __hermeticHostTest, processStartTicks, processStartTimeMs } from "./hermetic-host";

type Child = ChildProcessByStdio<Writable, Readable, null>;

const UID = process.getuid?.() ?? -1;
const RECORD_AGE_MS = 31 * 60 * 1_000;
// The sweep's three bounds, written out here: taken from the fixture, they would move with a change of it.
const stalePidAgeMs = 30 * 60 * 1_000;
const maxLineBytes = 64 * 1024;
const START_TOLERANCE_MS = 5_000;

const directories: string[] = [];
const children: Child[] = [];
let warn: ReturnType<typeof spyOn<Console, "warn">>;

const lines = (): unknown[] => warn.mock.calls.map(([line]) => line);

function directory(): string {
    const made = mkdtempSync(join(tmpdir(), "eidnara-identity-"));
    directories.push(made);
    return made;
}

function liveChild(command = "cat", args: string[] = []): Child {
    const child = spawn(command, args, { stdio: ["pipe", "pipe", "ignore"] });
    // A write to a child that was ended fails, and `answers` tells of the exit.
    child.stdin.on("error", () => undefined);
    children.push(child);
    return child;
}

/** Whether `child` gives back a line. One that was sent `SIGKILL` runs no further step, so it gives none. */
function answers(child: Child): Promise<boolean> {
    if (child.exitCode !== null || child.signalCode !== null) return Promise.resolve(false);
    return new Promise((resolve) => {
        child.once("exit", () => resolve(false));
        child.stdout.once("data", () => resolve(true));
        child.stdin.write("line\n");
    });
}

function startOf(pid: number | undefined): number {
    const startedAt = processStartTimeMs(pid ?? 0);
    if (startedAt === null) throw new Error(`process ${pid} does not run`);
    return startedAt;
}

/**
 * The data root of one fixture in `scanned`, and in it the record that names `child`, with `members` in place of its own.
 * `sweep` runs at the time that lies `ageMs` behind the start of `child`.
 */
function recorded(child: Child, members: object, scanned = directory(), ageMs = RECORD_AGE_MS) {
    // The sweep reads by name, so it reads the records in the order they are made.
    const dataRoot = join(scanned, `opencode-e2e-${10 + readdirSync(scanned).length}`, "data");
    const record = join(managedSubtreePath(dataRoot), "rust-e2e-pids.json");
    mkdirSync(dirname(record), { recursive: true });
    chmodSync(dataRoot, 0o700);
    const createdAtMs = startOf(child.pid);
    const executable = realpathSync(`/proc/${child.pid}/exe`);
    writeFileSync(
        record,
        JSON.stringify({
            createdAtMs,
            pids: [{ pid: child.pid, role: "host-runtime", executable }],
            ...members,
        }),
        { mode: 0o600 },
    );
    const sweep = () => __hermeticHostTest.reapRecordedRustProcesses(scanned, createdAtMs + ageMs);
    return { scanned, dataRoot, record, sweep };
}

type Recorded = ReturnType<typeof recorded>;

/** Fills the record with spaces behind its text, up to `bytes`. */
function pad(record: string, bytes: number): void {
    writeFileSync(record, readFileSync(record, "utf8").padEnd(bytes));
}

beforeEach(() => {
    warn = spyOn(console, "warn").mockImplementation(() => undefined);
});

afterEach(() => {
    mock.restore();
    for (const child of children.splice(0)) child.kill("SIGKILL");
    for (const made of directories.splice(0)) rmSync(made, { recursive: true, force: true });
});

describe("what a fixture ends and removes", () => {
    const startTicks = processStartTicks(process.pid) as number;
    const held = { ownerUid: UID, holder: { pid: process.pid, startTicks } };
    // The holder is this process's pid under a start that is not its own.
    const own = { ...held, holder: { pid: process.pid, startTicks: startTicks - 1 } };
    const moved = (from: string, to: string) => {
        renameSync(from, to);
        symlinkSync(to, from);
    };
    const foreign = { ...own, ownerUid: UID + 1 };
    const unstarted = { ...own, holder: { pid: process.pid, startTicks: null } };
    const asMade = () => undefined;
    const othersWrite = ({ dataRoot }: Recorded) => chmodSync(dataRoot, 0o702);
    const writable = ({ dataRoot }: Recorded) => `${dataRoot} can be written by others`;
    type Case = [string, object, (at: Recorded) => unknown, (at: Recorded) => string, number?];
    it.each<Case>([
        ["no owner", {}, asMade, () => "it names no owner"],
        ["the uid as a text", { ...own, ownerUid: String(UID) }, asMade, () => "it names no owner"],
        ["no holder", { ownerUid: UID }, asMade, () => "it names no holder"],
        ["pid 0", { ...own, holder: { pid: 0, startTicks } }, asMade, () => "it names no holder"],
        ["a holder with no start", unstarted, asMade, () => "it names no holder"],
        [
            "a byte over 64 KiB",
            own,
            ({ record }) => pad(record, maxLineBytes + 1),
            () => "it is too large",
        ],
        ["no JSON", own, ({ record }) => writeFileSync(record, "{"), () => "it is no JSON"],
        ["no processes", { ...own, pids: undefined }, asMade, () => "it names no processes"],
        ["another uid", foreign, asMade, () => `it is of user ${UID + 1}`],
        [
            "this uid in another user's directory",
            foreign,
            () => spyOn(process, "getuid").mockReturnValue(UID + 1),
            ({ record }) => `${dirname(record)} is not a directory owned by this user`,
        ],
        [
            "a record of another user in this user's directory",
            foreign,
            () => {
                const uid = spyOn(process, "getuid").mockReturnValueOnce(UID);
                uid.mockReturnValue(UID + 1);
            },
            () => "it is not a file owned by this user",
        ],
        [
            "a record that the group can write",
            own,
            ({ record }) => chmodSync(record, 0o620),
            () => "it can be written by others",
        ],
        [
            "a link to nothing",
            own,
            ({ record, scanned }) => {
                rmSync(record);
                symlinkSync(join(scanned, "nothing"), record);
            },
            () => "it is a symbolic link",
        ],
        ["a data root that others can write", own, othersWrite, writable],
        // A millisecond short of 30 minutes old, the record is named for its place all the same.
        ["a young record in such a data root", own, othersWrite, writable, stalePidAgeMs - 1],
        [
            "a data root that the group can write",
            own,
            ({ dataRoot }) => chmodSync(dataRoot, 0o720),
            ({ dataRoot }) => `${dataRoot} can be written by others`,
        ],
        [
            "a link at the data root",
            own,
            ({ dataRoot, scanned }) => moved(dataRoot, join(scanned, "elsewhere")),
            ({ dataRoot }) => `${dataRoot} is a symbolic link`,
        ],
        [
            "a link as the record",
            own,
            ({ record, scanned }) => moved(record, join(scanned, "elsewhere")),
            () => "it is a symbolic link",
        ],
    ])("the_sweep_leaves_a_process_that_no_fixture_of_this_user_started: %s", async (...row: Case) => {
        const [, members, place, reason, ageMs] = row;
        const child = liveChild();
        const fixture = recorded(child, members, directory(), ageMs);
        place(fixture);
        fixture.sweep();
        expect(await answers(child)).toBe(true);
        expect(lstatSync(fixture.record)).toBeDefined();
        expect(lines()).toEqual([`[fixture] left ${fixture.record}: ${reason(fixture)}`]);
    });

    it("the_sweep_leaves_a_fixture_that_its_run_still_holds", async () => {
        const child = liveChild();
        // The kernel's own words: field 22 of a line whose second field, `(cat)`, holds no space.
        const stat = readFileSync(`/proc/${child.pid}/stat`, "utf8").split(" ");
        expect(processStartTicks(child.pid as number)).toBe(Number(stat[21]));
        // And of a line whose second field holds a space and a parenthesis: the fields behind the name given here.
        // The program is a script, since a `cat` that is one program of many names ends at a name it does not know.
        const named = join(directory(), "a) b");
        writeFileSync(named, '#!/bin/sh\nwhile read -r line; do echo "$line"; done\n', {
            mode: 0o700,
        });
        const odd = liveChild(named);
        expect(await answers(odd)).toBe(true);
        const behind = readFileSync(`/proc/${odd.pid}/stat`, "utf8").split(`${odd.pid} (a) b) `);
        expect(processStartTicks(odd.pid as number)).toBe(Number(behind[1]?.split(" ")[19]));
        // A dead run's record that names a process of a living run ends nothing, although it is read first: where the
        // living run's record is 30 minutes old, and where it is younger.
        const reused = recorded(child, own);
        const { scanned } = reused;
        const { record, sweep } = recorded(child, held, scanned);
        const second = liveChild();
        const reusedToo = recorded(second, own, scanned);
        const young = { ...held, createdAtMs: startOf(second.pid) + 2 * 60_000 };
        const youngRecord = recorded(second, young, scanned).record;
        sweep();
        expect(await Promise.all([child, second].map(answers))).toEqual([true, true]);
        const stands = [record, youngRecord, reused.record, reusedToo.record].map(existsSync);
        expect(stands).toEqual([true, true, false, false]);

        // The run is gone, and the process under the recorded pid is a later one or runs another program. Two readings
        // of `ps` may differ by a second, so the later one starts two seconds past what the start may lie from the time.
        // The second record is 30 minutes old to the millisecond, and goes as the first does.
        const pids = [{ pid: child.pid, role: "host-runtime", executable: "/" }];
        const later = { createdAtMs: startOf(child.pid) - START_TOLERANCE_MS - 2_000 };
        for (const other of [later, { pids }]) {
            const dead = recorded(child, { ...own, ...other }, directory(), stalePidAgeMs);
            dead.sweep();
            expect([await answers(child), existsSync(dead.record)]).toEqual([true, false]);
        }
        // A dead run's record a millisecond short of 30 minutes old is left.
        const short = recorded(child, own, directory(), stalePidAgeMs - 1);
        short.sweep();
        expect([await answers(child), existsSync(short.record)]).toEqual([true, true]);

        // Between a held record, an unnamed one and one in a directory of another name, each with a child of its
        // own, one is swept: at 64 KiB, and of a process that started a second inside what its start may lie from the time.
        const beside = [liveChild(), liveChild(), liveChild()];
        const heldBeside = recorded(beside[0] as Child, held, scanned);
        const unnamed = recorded(beside[1] as Child, {}, scanned);
        const unread = recorded(beside[2] as Child, own, scanned);
        const entry = dirname(unread.dataRoot);
        const aside = join(scanned, `x${basename(entry)}`);
        renameSync(entry, aside);
        const last = liveChild();
        const inside = { createdAtMs: startOf(last.pid) - START_TOLERANCE_MS + 1_000 };
        const left = recorded(last, { ...own, ...inside }, scanned);
        pad(left.record, maxLineBytes);
        sweep();
        expect(existsSync(left.record)).toBe(false);
        expect([await answers(last), last.signalCode]).toEqual([false, "SIGKILL"]);
        const moved = unread.record.replace(entry, aside);
        const kept = [record, heldBeside.record, unnamed.record, moved].map(existsSync);
        expect(kept).toEqual([true, true, true, true]);
        const alive = await Promise.all([child, ...beside].map(answers));
        expect(alive).toEqual([true, true, true, true]);
        expect(lines()).toEqual([`[fixture] left ${unnamed.record}: it names no owner`]);
    });

    it("the_sweep_takes_a_holder_that_has_ended_and_waits_for_its_parent_for_gone", async () => {
        // The shell's child is ended once the shell has become `cat`, which never waits for it.
        const parent = liveChild("sh", ["-c", "sleep 60 & echo $!; exec cat"]);
        const pid = Number(await new Promise((resolve) => parent.stdout.once("data", resolve)));
        expect([pid > 0, await answers(parent)]).toEqual([true, true]);
        process.kill(pid, "SIGKILL");
        const stat = () => readFileSync(`/proc/${pid}/stat`, "utf8").split(" ");
        while (stat()[2] !== "Z") await Bun.sleep(1);
        const child = liveChild();
        const holder = { pid, startTicks: Number(stat()[21]) };
        const dead = recorded(child, { ownerUid: UID, holder });
        dead.sweep();
        expect(existsSync(dead.record)).toBe(false);
        expect([await answers(child), child.signalCode]).toEqual([false, "SIGKILL"]);
    });

    it.each([
        ["EPERM", true],
        ["ESRCH", false],
    ] as const)("the_sweep_keeps_the_record_of_a_process_that_it_could_not_signal: %s", async (code, kept) => {
        const child = liveChild();
        const { record, sweep } = recorded(child, own);
        // `ESRCH` tells that the process ended between the look and the signal, and any other code that it may still run.
        const refusal = Object.assign(new Error(`kill ${code}`), { code });
        const kill = spyOn(process, "kill").mockImplementation(() => {
            throw refusal;
        });
        sweep();
        expect(kill.mock.calls).toEqual([[child.pid as number, "SIGKILL"]]);
        expect(existsSync(record)).toBe(kept);
        expect(lines()).toEqual(kept ? [`[fixture] left ${record}: kill ${code}`] : []);
    });

    // The superuser removes a file from a directory that it cannot write.
    it.skipIf(UID === 0)("the_sweep_names_a_record_that_it_cannot_remove_and_goes_on", async () => {
        const pair = [liveChild(), liveChild()] as const;
        const stuck = recorded(pair[0], own);
        const next = recorded(pair[1], own, stuck.scanned);
        chmodSync(dirname(stuck.record), 0o500);
        try {
            stuck.sweep();
        } finally {
            chmodSync(dirname(stuck.record), 0o700);
        }
        expect(await Promise.all(pair.map(answers))).toEqual([false, false]);
        expect([stuck.record, next.record].map(existsSync)).toEqual([true, false]);
        const line = expect.stringContaining(`[fixture] left ${stuck.record}: EACCES`);
        expect(lines()).toEqual([line]);
    });

    it("the_start_of_a_process_is_read_in_any_time_zone_and_none_is_guessed", async () => {
        const start = startOf(process.pid);
        const child = liveChild();
        const { record, sweep } = recorded(child, own);
        const { PATH, TZ } = process.env;
        const ps = join(directory(), "ps");
        // As on a host five hours behind UTC, and with a `ps` that fails for the child.
        const zoned = `TZ="\${TZ-XXX5}" exec ${Bun.which("ps")} "$@"`;
        writeFileSync(ps, `#!/bin/sh\n[ "$4" != ${child.pid} ] && ${zoned}\n`, { mode: 0o700 });
        try {
            process.env.PATH = dirname(ps);
            for (const zone of [TZ, "America/New_York"]) {
                if (zone !== undefined) process.env.TZ = zone;
                expect(Math.abs(startOf(process.pid) - start)).toBeLessThanOrEqual(1_000);
            }
            sweep();
        } finally {
            process.env.PATH = PATH;
            // `bun test` runs in this zone, and Bun keeps the last one set where `TZ` is deleted.
            process.env.TZ = TZ ?? "Etc/UTC";
        }
        expect(await answers(child)).toBe(true);
        const reason = `the start of process ${child.pid} cannot be read`;
        expect(lines()).toEqual([`[fixture] left ${record}: ${reason}`]);
        expect(existsSync(record)).toBe(true);
    });

    it("a_fixture_root_is_removed_by_its_identity", () => {
        const base = directory();
        // The line shows `?` for a character that could start a line of its own.
        const root = join(base, "root\nmade");
        const shown = join(base, "root?made");
        const elsewhere = join(base, "elsewhere");
        const make = (path: string) => {
            mkdirSync(path);
            writeFileSync(join(path, "content"), "");
        };
        const holdsContent = (path: string) => existsSync(join(path, "content"));

        make(root);
        noteFixtureRoot(root);
        const next = join(base, "next");
        make(next);
        removeFixtureRoot(root);
        expect(existsSync(root)).toBe(false);
        // A directory that comes to the path behind the removal is noted anew, and removed as well.
        renameSync(next, root);
        noteFixtureRoot(root);
        removeFixtureRoot(root);
        expect(existsSync(root)).toBe(false);
        expect(lines()).toEqual([]);

        make(root);
        noteFixtureRoot(root);
        renameSync(root, elsewhere);
        make(root);
        // A second note of the path does not take the directory that now stands there for the noted one.
        noteFixtureRoot(root);
        removeFixtureRoot(root);
        expect(holdsContent(root)).toBe(true);

        rmSync(root, { recursive: true });
        symlinkSync(elsewhere, root);
        removeFixtureRoot(root);
        expect(lstatSync(root).isSymbolicLink()).toBe(true);
        expect(holdsContent(elsewhere)).toBe(true);

        rmSync(root);
        removeFixtureRoot(root);

        // A root that was left stands in the noted one. A later plain note does not take the host from it.
        const inner = join(elsewhere, "inner");
        make(inner);
        noteFixtureRoot(inner);
        noteFixtureRoot(inner, true);
        noteFixtureRoot(inner);
        removeFixtureRoot(elsewhere);
        noteFixtureRoot(elsewhere);
        removeFixtureRoot(elsewhere);
        expect(holdsContent(inner)).toBe(true);
        spyOn(process, "getuid").mockReturnValue(UID + 1);
        removeFixtureRoot(elsewhere);
        expect(holdsContent(elsewhere)).toBe(true);

        expect(lines()).toEqual([
            `[fixture] left ${shown}: another directory stands there`,
            `[fixture] left ${shown}: it is a symbolic link`,
            `[fixture] left ${shown}: it is gone`,
            `[fixture] left ${elsewhere}: no fixture noted it`,
            `[fixture] left ${elsewhere}: ${inner} still stands`,
            `[fixture] left ${elsewhere}: it is not a directory owned by this user`,
        ]);

        // One that no host was started on goes with the root around it. So does the root where the one that a host
        // was started on is gone, and where one stands beside it whose name begins with its own.
        mock.restore();
        const outer = noteFixtureRoot(mkdtempSync(join(base, "outer-")));
        noteFixtureRoot(mkdtempSync(join(outer, "data-")));
        rmSync(noteFixtureRoot(mkdtempSync(join(outer, "data-")), true), { recursive: true });
        const beside = noteFixtureRoot(mkdtempSync(`${outer}-`), true);
        removeFixtureRoot(outer);
        expect([outer, beside].map(existsSync)).toEqual([false, true]);
    });
});
