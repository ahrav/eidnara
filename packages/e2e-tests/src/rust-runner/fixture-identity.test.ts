import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { type ChildProcessByStdio, spawn } from "node:child_process";
import {
    chmodSync,
    existsSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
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
import { __hermeticHostTest, processStartTimeMs } from "./hermetic-host";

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

/** This process's pid under a start time that is not its own. */
const goneHolder = () => ({ pid: process.pid, startedAtMs: startOf(process.pid) - 3_600_000 });

/** A scanned directory with the data root of one fixture, and in it the record that names `child`. */
function recorded(child: Child, owner: Record<string, unknown>) {
    const scanned = directory();
    const dataRoot = join(scanned, "opencode-e2e-left", "data");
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
            ...owner,
        }),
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
    warn.mockRestore();
    for (const child of children.splice(0)) child.kill("SIGKILL");
    for (const made of directories.splice(0)) rmSync(made, { recursive: true, force: true });
});

describe("what a fixture ends and removes", () => {
    const own = () => ({ ownerUid: UID, holder: goneHolder() });
    const asMade = () => undefined;
    const moved = (from: string, to: string) => {
        renameSync(from, to);
        symlinkSync(to, from);
    };
    it.each([
        {
            what: "no owner",
            owner: () => ({}),
            place: asMade,
            reason: () => "it names no owner",
        },
        {
            what: "another uid",
            owner: () => ({ ...own(), ownerUid: UID + 1 }),
            place: asMade,
            reason: () => `it is of user ${UID + 1}`,
        },
        {
            what: "no holder",
            owner: () => ({ ownerUid: UID }),
            place: asMade,
            reason: () => "it names no holder",
        },
        {
            what: "a data root that others can write",
            owner: own,
            place: ({ dataRoot }: Recorded) => chmodSync(dataRoot, 0o702),
            reason: ({ dataRoot }: Recorded) => `${dataRoot} can be written by others`,
        },
        {
            what: "a link at the data root",
            owner: own,
            place: ({ dataRoot, scanned }: Recorded) => moved(dataRoot, join(scanned, "elsewhere")),
            reason: ({ dataRoot }: Recorded) => `${dataRoot} is a symbolic link`,
        },
        {
            what: "a link as the record",
            owner: own,
            place: ({ record, scanned }: Recorded) => moved(record, join(scanned, "elsewhere")),
            reason: () => "it is a symbolic link",
        },
    ])("the_sweep_leaves_a_process_that_no_fixture_of_this_user_started: $what", async (state) => {
        const child = liveChild();
        const fixture = recorded(child, state.owner());
        state.place(fixture);
        fixture.sweep();
        expect(await answers(child)).toBe(true);
        expect(existsSync(fixture.record)).toBe(true);
        expect(lines()).toEqual([`[fixture] left ${fixture.record}: ${state.reason(fixture)}`]);
    });

    it("the_sweep_leaves_a_fixture_that_its_run_still_holds", async () => {
        const living = { pid: process.pid, startedAtMs: startOf(process.pid) };
        const child = liveChild();
        const held = recorded(child, { ownerUid: UID, holder: living });
        held.sweep();
        expect(await answers(child)).toBe(true);
        expect(existsSync(held.record)).toBe(true);

        const left = recorded(child, { ownerUid: UID, holder: goneHolder() });
        const exited = new Promise((resolve) => child.once("exit", (_, signal) => resolve(signal)));
        left.sweep();
        expect(await exited).toBe("SIGKILL");
        expect(existsSync(left.record)).toBe(false);
        expect(lines()).toEqual([]);
    });

    it("a_fixture_root_is_removed_by_its_identity", () => {
        const base = directory();
        const root = join(base, "root");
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

        removeFixtureRoot(elsewhere);
        expect(holdsContent(elsewhere)).toBe(true);

        expect(lines()).toEqual([
            `[fixture] left ${root}: another directory stands there`,
            `[fixture] left ${root}: it is a symbolic link`,
            `[fixture] left ${root}: it is gone`,
            `[fixture] left ${elsewhere}: no fixture noted it`,
        ]);
    });
});
