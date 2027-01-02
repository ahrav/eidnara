/** Which marks of other processes keep this one from a session's file, and for how long. */
import { afterEach, beforeEach, expect, it } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    rmSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { oneAtATime } from "./one-at-a-time";

let root: string;
const saved = process.env.XDG_DATA_HOME;
const marks = () => join(root, "data", "eidnara", "context", "adding-pi");

beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-marks-"));
    process.env.XDG_DATA_HOME = join(root, "data");
    for (const name of ["session", "other"]) writeFileSync(join(root, name), "");
});
afterEach(() => {
    process.env.XDG_DATA_HOME = saved;
    rmSync(root, { recursive: true, force: true });
});

/** The name of this process's mark for the file, as it stands while the process is at it. */
function ownMark(file: string): string {
    let names: string[] = [];
    expect(
        oneAtATime(file, () => {
            names = readdirSync(marks());
        }),
    ).toBe(true);
    expect([names.length, readdirSync(marks())]).toEqual([1, []]);
    return names[0] as string;
}

// The marks are made with the id of a process that lives, `sleep`, or of one that has ended, and with its true start, as
// field 22 of `/proc/<id>/stat` says it, another or none. Rejects the process id alone as a proof of life, a mark that
// counts for ever where the start cannot be read, and one of another container that counts for nothing.
it("leaves the file to a process that lives and passes over the mark of one that is gone", async () => {
    const file = join(root, "session");
    const [of, space] = ownMark(file).split("-");
    expect(space).toBe(readlinkSync("/proc/self/ns/pid").replace(/\D/g, ""));
    const sleeper = Bun.spawn(["sleep", "60"]);
    const gone = Bun.spawn(["true"]);
    await gone.exited;
    const stat = readFileSync(`/proc/${sleeper.pid}/stat`, "utf8");
    const start = stat.slice(stat.lastIndexOf(")") + 2).split(" ")[19];
    const minute = 60_000;
    for (const [mark, ageMs, acts] of [
        [`${space}-${sleeper.pid}-${start}`, 0, false],
        [`${space}-${sleeper.pid}-${start}`, 60 * minute, false],
        [`${space}-${sleeper.pid}-${Number(start) - 1}`, 0, true],
        [`${space}-${gone.pid}-${start}`, 0, true],
        [`${space}-${sleeper.pid}-null`, 0, false],
        [`${space}-${sleeper.pid}-null`, 2 * minute, true],
        [`${space}-${gone.pid}-null`, 0, true],
        [`1-${gone.pid}-${start}`, 0, false],
        [`1-${gone.pid}-${start}`, 2 * minute, true],
    ] as const) {
        mkdirSync(marks(), { recursive: true });
        const path = join(marks(), `${of}-${mark}`);
        writeFileSync(path, "");
        const made = (Date.now() - ageMs) / 1000;
        utimesSync(path, made, made);
        let acted = false;
        const ran = oneAtATime(file, () => {
            acted = true;
        });
        expect([mark, ageMs, ran, acted]).toEqual([mark, ageMs, acts, acts]);
        expect(readdirSync(marks())).toEqual(acts ? [] : [`${of}-${mark}`]);
        // Another session's file is nobody's here.
        expect(oneAtATime(join(root, "other"), () => undefined)).toBe(true);
        rmSync(path, { force: true });
    }
    sleeper.kill();
});

it("takes its mark away behind an act that throws", () => {
    const fails = () => {
        throw new Error("the file cannot be read");
    };
    expect(() => oneAtATime(join(root, "session"), fails)).toThrow("cannot be read");
    expect(readdirSync(marks())).toEqual([]);
});

// Four processes each add one to a number for a second, and read it a fifth of a millisecond ahead of the write. Rejects
// a look at the others' marks ahead of the own one, and no look at all: both lose additions, hundreds in a second.
it("lets no two processes act at once", async () => {
    const file = join(root, "session");
    writeFileSync(file, "0");
    const child = join(import.meta.dir, "__tests__", "one-at-a-time-child.ts");
    const env = { PATH: "/usr/bin", HOME: root, XDG_DATA_HOME: process.env.XDG_DATA_HOME };
    const acted = await Promise.all(
        [1, 2, 3, 4].map(async () => {
            const adds = Bun.spawn({
                cmd: [process.execPath, child],
                env: { ...env, EIDNARA_TEST_NUMBER: file },
                stdout: "pipe",
            });
            return Number(await new Response(adds.stdout).text());
        }),
    );
    const sum = acted.reduce((all, one) => all + one, 0);
    expect(sum).toBeGreaterThan(0);
    expect(Number(readFileSync(file, "utf8"))).toBe(sum);
}, 20_000);
