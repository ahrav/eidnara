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
import { dirname, join } from "node:path";
import type { Readable, Writable } from "node:stream";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { noteFixtureRoot, removeFixtureRoot } from "./fixture-root";
import { __hermeticHostTest, processStartTicks, processStartTimeMs } from "./hermetic-host";

type Child = ChildProcessByStdio<Writable, Readable, null>;

const UID = process.getuid?.() ?? -1;
const RECORD_AGE_MS = 31 * 60 * 1_000;

const directories: string[] = [];
const children: Child[] = [];
let warn: ReturnType<typeof spyOn<Console, "warn">>;

const lines = (): unknown[] => warn.mock.calls.map(([line]) => line);

function directory(): string {
    const made = mkdtempSync(join(tmpdir(), "eidnara-identity-"));
    directories.push(made);
    return made;
}

function liveChild(): Child {
    const child = spawn("cat", [], { stdio: ["pipe", "pipe", "ignore"] });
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

/** The data root of one fixture in `scanned`, and in it the record that names `child`, with `members` in place of its own. */
function recorded(child: Child, members: object, scanned = directory()) {
    // The sweep reads by name, so it reads the records in the order they are made.
    const dataRoot = join(scanned, `opencode-e2e-${readdirSync(scanned).length}`, "data");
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
    const sweep = () =>
        __hermeticHostTest.reapRecordedRustProcesses(scanned, createdAtMs + RECORD_AGE_MS);
    return { scanned, dataRoot, record, sweep };
}

type Recorded = ReturnType<typeof recorded>;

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
    const asMade = () => undefined;
    it.each<[string, object, (at: Recorded) => unknown, (at: Recorded) => string]>([
        ["no owner", {}, asMade, () => "it names no owner"],
        ["no holder", { ownerUid: UID }, asMade, () => "it names no holder"],
        ["pid 0", { ...own, holder: { pid: 0, startTicks } }, asMade, () => "it names no holder"],
        ["64 KiB", { ...own, pad: "x".repeat(65_536) }, asMade, () => "it is too large"],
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
        [
            "a data root that others can write",
            own,
            ({ dataRoot }) => chmodSync(dataRoot, 0o702),
            ({ dataRoot }) => `${dataRoot} can be written by others`,
        ],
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
    ])("the_sweep_leaves_a_process_that_no_fixture_of_this_user_started: %s", async (_, members, place, reason) => {
        const child = liveChild();
        const fixture = recorded(child, members);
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
        // A dead run's record that names a process of a living run ends nothing, although it is read first.
        const reused = recorded(child, own);
        const { scanned } = reused;
        const { record, sweep } = recorded(child, held, scanned);
        sweep();
        expect(await answers(child)).toBe(true);
        expect([record, reused.record].map(existsSync)).toEqual([true, false]);

        // The run is gone, and the process under the recorded pid is a later one or runs another program.
        const pids = [{ pid: child.pid, role: "host-runtime", executable: "/" }];
        for (const other of [{ createdAtMs: startOf(child.pid) - 60_000 }, { pids }]) {
            recorded(child, { ...own, ...other }).sweep();
            expect(await answers(child)).toBe(true);
        }

        // Between a held record and an unnamed one, each with a child of its own, one is swept.
        const beside = [liveChild(), liveChild()];
        const heldBeside = recorded(beside[0] as Child, held, scanned);
        const unnamed = recorded(beside[1] as Child, {}, scanned);
        const last = liveChild();
        const left = recorded(last, own, scanned);
        const exited = new Promise((resolve) => last.once("exit", (_, signal) => resolve(signal)));
        sweep();
        expect(await exited).toBe("SIGKILL");
        expect(existsSync(left.record)).toBe(false);
        expect([record, heldBeside.record, unnamed.record].every(existsSync)).toBe(true);
        expect(await Promise.all([child, ...beside].map(answers))).toEqual([true, true, true]);
        expect(lines()).toEqual([`[fixture] left ${unnamed.record}: it names no owner`]);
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

        // A root that was left stands in the noted one.
        const inner = join(elsewhere, "inner");
        make(inner);
        noteFixtureRoot(inner);
        noteFixtureRoot(inner, true);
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

        // One that no host was started on goes with the root around it.
        mock.restore();
        const outer = noteFixtureRoot(mkdtempSync(join(base, "outer-")));
        noteFixtureRoot(mkdtempSync(join(outer, "data-")));
        removeFixtureRoot(outer);
        expect(existsSync(outer)).toBe(false);
    });
});
