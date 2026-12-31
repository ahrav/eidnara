#!/usr/bin/env bun
/**
 * Outside seat h412 (use, ergonomics), statement O5.5: what the second start of the host's task says where an operator's
 * supervisor gives it another environment than the person's shell gave the first.
 *
 * Each telling is the typed walk's own story (a decision typed in one harness, the daemon restarted, the correction
 * typed in the other, the daemon restarted, the first harness and the tool mode asked), with the example `resumed_task`
 * begun behind the decision. Behind the story the task is started again many times, each time with one thing changed
 * that cron, a systemd unit, `nohup` or another login changes: the working directory, the spelling of the directory,
 * the data root's variable, `HOME`, the state file's name, the gateway's program, and whether a daemon runs. The second
 * half leaves the state file as it is, so every start reads the same state.
 *
 * Run it as the typed walk is run, from `packages/e2e-tests`, with `TMPDIR` as its header asks:
 *
 *     H412_OUT=<directory of records> [H412_PINNED=<eidnara-host of the pinned build>] \
 *         [H412_OLDER=<eidnara-host of an earlier release of this source>] \
 *         bun scripts/h412-second-start.ts [<part of a telling's name>] [<part of a start's name>]
 *
 * It writes one JSON file a telling, with each start's arguments, environment, status and both streams whole, and
 * prints one line a start. The status is 0 where every telling ran to its end, whatever the starts read.
 */

import { spawn } from "node:child_process";
import { once } from "node:events";
import { chmodSync, existsSync, mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import {
    type Cell,
    CORRECTION,
    DECISION,
    HOST_BIN,
    inRun,
    type Memory,
    nameOf,
    other,
    QUESTION,
    restart,
    SEARCH,
    shownFirst,
    shownIn,
    TASK_BIN,
    type OpenedWorld as World,
} from "./typed-walk";

const USED = [
    "the decision",
    "the correction",
    "the correction",
    ["the correction", "changed"],
] as const;

/** The four tellings: each order, at a checkout's root and in a directory with no repository. */
const TELLINGS: readonly Cell[] = (["root", "bare"] as const).flatMap((place) =>
    (["Pi", "OpenCode"] as const).map((first) => ({ first, place, expects: USED })),
);

/** One start of the task. */
interface Start {
    readonly name: string;
    /** What differs from the first start, in a person's words. */
    readonly what: string;
    readonly args: readonly string[];
    readonly env: Record<string, string>;
    readonly cwd?: string;
    /** Runs ahead of the start, and behind it. */
    readonly before?: () => Promise<void> | void;
    readonly after?: () => Promise<void> | void;
    /** The start is repeated at once, with nothing between two of them, until one ends with 0. */
    readonly again?: true;
}

/** What a start left. */
interface Ran {
    readonly name: string;
    readonly what: string;
    readonly argv: readonly string[];
    readonly env: Record<string, string>;
    readonly cwd: string;
    readonly status: number | null;
    readonly signal: string | null;
    readonly ms: number;
    readonly stdout: string;
    readonly stderr: string;
    /** The reading in short: the printed record and the word it was told, or the task's own lines. */
    readonly read: string;
}

const START_WAIT_MS = 150_000;

/** Starts the task with its standard input at `/dev/null`, as a supervisor does, and waits for its end. */
async function run(start: Start): Promise<Ran> {
    await start.before?.();
    const cwd = start.cwd ?? process.cwd();
    const began = performance.now();
    const task = spawn(TASK_BIN, start.args, {
        env: start.env,
        cwd,
        stdio: ["ignore", "pipe", "pipe"],
        timeout: START_WAIT_MS,
        killSignal: "SIGKILL",
    });
    const streams = { stdout: "", stderr: "" };
    for (const name of ["stdout", "stderr"] as const) {
        task[name].setEncoding("utf8");
        task[name].on("data", (chunk: string) => {
            streams[name] = `${streams[name]}${chunk}`.slice(-262_144);
        });
    }
    // A gateway that the task left could hold its pipes open.
    task.once("exit", () =>
        setTimeout(() => [task.stdout, task.stderr].map((pipe) => pipe.destroy()), 10_000).unref(),
    );
    const [status, signal] = (await once(task, "close").catch((error) => [
        null,
        String(error),
    ])) as [number | null, string | null];
    const ms = Math.round(performance.now() - began);
    await start.after?.();
    const ran = { name: start.name, what: start.what, argv: start.args, env: start.env, cwd };
    return { ...ran, status, signal, ms, ...streams, read: readOf(status, streams) };
}

/** The task's own lines on standard error, which open with its name or are its usage line. */
const ownLines = (stderr: string): string[] =>
    stderr.split("\n").filter((line) => /^(resumed_task: |usage: )/.test(line));

function readOf(
    status: number | null,
    { stdout, stderr }: { stdout: string; stderr: string },
): string {
    const own = ownLines(stderr).join(" / ");
    if (status === 0 && stdout.trim()) {
        try {
            const used = JSON.parse(stdout) as { told: string; content: Memory; label?: string };
            const label = used.label ? `, label \`${used.label}\`` : "";
            return `${shownIn([used.content])}, told \`${used.told}\`${label}${own ? ` [${own}]` : ""}`;
        } catch {
            return `output that is no result [${own}]`;
        }
    }
    return own || "no line of the task";
}

/** The starts behind the story, in the order in which they run. `pinned` is the gateway of release 1's pinned build. */
function starts(world: World, pinned: string | undefined, older: string | undefined): Start[] {
    const { home, dataDir, place, workdir } = world.paths;
    const state = join(home, "task.json");
    const store = { XDG_DATA_HOME: dataDir };
    const cron = { HOME: home, LOGNAME: "walker", PATH: "/usr/bin:/bin", SHELL: "/bin/sh" };
    const gateway = [HOST_BIN, "gateway"];
    const at = (directory: string, file = state) => [file, directory, SEARCH, ...gateway];
    const link = join(home, "lnk");
    const dataLink = join(home, "data-lnk");
    const empty = `${workdir}-empty`;
    const beside = besideOf(world);
    const defaultRoot = join(home, ".local", "share");
    const below = join(place, "docs", "plans");
    const emptyStore = join(home, "other-data");
    const isCheckout = existsSync(join(workdir, ".git"));
    return [
        // The person's shell again, and what a supervisor changes that should make no difference.
        { name: "a0 as the first start", what: "nothing", args: at(place), env: store },
        {
            name: "a1 cwd /",
            what: "the working directory is `/`",
            args: at(place),
            env: store,
            cwd: "/",
        },
        {
            name: "a2 cron's environment, with the data root's variable",
            what: "HOME, LOGNAME, PATH=/usr/bin:/bin, SHELL, the working directory is the home",
            args: at(place),
            env: { ...cron, ...store },
            cwd: home,
        },
        // The directory, spelled or chosen another way.
        {
            name: "b1 directory with a trailing slash",
            what: "`<directory>/`",
            args: at(`${place}/`),
            env: store,
        },
        {
            name: "b2 directory with `/./`",
            what: "`<parent>/./<name>`",
            args: at(`${dirname(place)}/./${basename(place)}`),
            env: store,
        },
        {
            name: "b3 directory with `..`",
            what: "`<directory>/../<name>`",
            args: at(`${place}/../${basename(place)}`),
            env: store,
        },
        {
            name: "b4 directory through a link",
            what: "a symbolic link to the directory",
            args: at(link),
            env: store,
            before: () => symlinkSync(place, link),
            after: () => rmSync(link),
        },
        {
            name: "b5 a directory below it",
            what: "`<directory>/docs/plans`, made behind the story",
            args: at(below),
            env: store,
            before: () => void mkdirSync(below, { recursive: true }),
        },
        {
            name: "b6 directory as `.`",
            what: "`.`, from the directory itself",
            args: at("."),
            env: store,
            cwd: place,
        },
        {
            name: "b7 a directory that does not stand",
            what: "`<directory>-gone`",
            args: at(`${place}-gone`),
            env: store,
        },
        {
            name: "b8 another directory of the same kind beside it",
            what: isCheckout ? "a second, empty checkout" : "a second, empty folder",
            args: at(empty),
            env: store,
            before: () => makeLike(isCheckout, empty),
        },
        {
            name: "b8x another directory that holds the same decision",
            what: isCheckout
                ? "a second checkout in which the person typed the decision too, and no correction"
                : "a second folder in which the person typed the decision too, and no correction",
            args: at(beside),
            env: store,
        },
        {
            name: "b9 HOME is the directory",
            what: "an account whose home is the workspace",
            args: at(place),
            env: { ...store, HOME: place },
        },
        // The store.
        {
            name: "c1 no XDG_DATA_HOME",
            what: "cron's environment with the person's HOME and no variable for the data root",
            args: at(place),
            env: cron,
            cwd: home,
        },
        {
            name: "c2 XDG_DATA_HOME with a trailing slash",
            what: "`<data root>/`",
            args: at(place),
            env: { XDG_DATA_HOME: `${dataDir}/` },
        },
        {
            name: "c3 XDG_DATA_HOME through a link",
            what: "a symbolic link to the data root",
            args: at(place),
            env: { XDG_DATA_HOME: dataLink },
            before: () => symlinkSync(dataDir, dataLink),
            after: () => rmSync(dataLink),
        },
        {
            name: "c4 XDG_DATA_HOME relative",
            what: "`data`, from the home, which holds the data root under that name",
            args: at(place),
            env: { ...cron, XDG_DATA_HOME: basename(dataDir) },
            cwd: home,
        },
        {
            name: "c5 XDG_DATA_HOME names an empty directory",
            what: "another data root, where no daemon ran",
            args: at(place),
            env: { ...cron, XDG_DATA_HOME: emptyStore },
            before: () => void mkdirSync(emptyStore, { mode: 0o700 }),
        },
        {
            name: "c6 XDG_DATA_HOME empty",
            what: "the variable set to nothing, with the person's HOME",
            args: at(place),
            env: { ...cron, XDG_DATA_HOME: "" },
            cwd: home,
        },
        {
            name: "c7 no XDG_DATA_HOME, a daemon under the default root",
            what: "cron's environment, while a second daemon serves the root that HOME gives",
            args: at(place),
            env: cron,
            cwd: home,
            before: async () => {
                mkdirSync(defaultRoot, { recursive: true, mode: 0o700 });
                await world.process.second(defaultRoot);
            },
        },
        // The state file.
        {
            name: "d1 relative state file, cwd /",
            what: "the state file named `task-rel.json` as at its first start in the home, from `/`",
            args: at(place, "task-rel.json"),
            env: store,
            cwd: "/",
        },
        {
            name: "d2 relative state file, cwd the directory",
            what: "the state file named `task-rel.json` as at its first start in the home, from the directory",
            args: at(place, "task-rel.json"),
            env: store,
            cwd: place,
        },
        {
            name: "d3 relative state file, cwd the home",
            what: "the same name from the home, where the first start left it",
            args: at(place, "task-rel.json"),
            env: store,
            cwd: home,
        },
        {
            name: "d4 state file named with `~`",
            what: "`~/task.json`, which no shell expands in a unit file or behind `env`",
            args: at(place, "~/task.json"),
            env: { ...cron, ...store },
            cwd: home,
        },
        {
            name: "d5 state file of mode 000",
            what: "a state file that this start may not read",
            args: at(place),
            env: store,
            before: () => chmodSync(state, 0o000),
            after: () => chmodSync(state, 0o600),
        },
        // The gateway.
        {
            name: "e1 gateway by its bare name",
            what: "`eidnara-host`, which cron's PATH does not hold",
            args: [state, place, SEARCH, "eidnara-host", "gateway"],
            env: { ...cron, ...store },
            cwd: home,
        },
        {
            name: "e2 gateway with no `gateway` word",
            what: "the program alone",
            args: [state, place, SEARCH, HOST_BIN],
            env: store,
        },
        ...(pinned
            ? [
                  {
                      name: "e3 gateway of release 1's pinned build",
                      what: "the program of another build than the daemon's",
                      args: [state, place, SEARCH, pinned, "gateway"],
                      env: store,
                  },
              ]
            : []),
        ...(older
            ? [
                  {
                      name: "e4 gateway of an earlier release of this source",
                      what: "the program of the release before the daemon's, which knows a daemon of another build",
                      args: [state, place, SEARCH, older, "gateway"],
                      env: store,
                  },
              ]
            : []),
        // The question.
        {
            name: "g1 another query than the first start's",
            what: "a unit whose query was changed while its state file stands",
            args: [state, place, "release checklist owner", ...gateway],
            env: store,
        },
        // No daemon, as behind a restart of the machine that started none.
        {
            name: "f1 the daemon ended by SIGTERM",
            what: "no daemon runs; it was ended in order",
            args: at(place),
            env: store,
            before: () => world.process.terminate(),
        },
        {
            name: "f2 the daemon ended with no teardown",
            what: "no daemon runs; it was killed",
            args: at(place),
            env: store,
            before: async () => {
                await world.process.start();
                await world.process.crash();
            },
        },
        {
            name: "f3 the daemon started this instant",
            what: "the task starts as the daemon does, with no wait for its store",
            args: at(place),
            env: store,
            before: () => world.process.startNow(),
            after: () => world.process.ready(),
            again: true,
        },
        {
            name: "f4 as the first start, the daemon up again",
            what: "nothing",
            args: at(place),
            env: store,
        },
    ];
}

/** The directory beside the cell's, in which the person types the decision as well. */
const besideOf = (world: World): string => `${world.paths.workdir}-beside`;

/** Makes `directory`, a checkout where `isCheckout`. */
function makeLike(isCheckout: boolean, directory: string): void {
    mkdirSync(directory);
    if (!isCheckout) return;
    const made = Bun.spawnSync(["git", "init", "--quiet", directory], {
        env: { PATH: process.env.PATH },
    });
    if (made.exitCode !== 0) throw new Error(`git init: ${made.stderr}`);
}

/** The first start in the person's shell with a relative state file: `cd ~; resumed_task task-rel.json ...`. */
async function beginRelative(world: World): Promise<Ran> {
    const { home, dataDir, place } = world.paths;
    return run({
        name: "first start, relative state file",
        what: "the person's shell in the home, the state file named `task-rel.json`",
        args: ["task-rel.json", place, SEARCH, HOST_BIN, "gateway"],
        env: { XDG_DATA_HOME: dataDir },
        cwd: home,
    });
}

interface Told {
    readonly telling: string;
    readonly paths: World["paths"];
    /** The second harness's first block, the first harness's block behind the correction, and the tool mode's Read. */
    readonly story: readonly string[];
    readonly first: Ran;
    readonly starts: readonly Ran[];
}

/** Walks the story once and starts the task again each way. */
async function tell(
    cell: Cell,
    world: World,
    pinned: string | undefined,
    older: string | undefined,
    only: string,
    print: (line: string) => void,
): Promise<Told> {
    await world.open(cell.first);
    await world.say(DECISION.typed);
    await world.stored(DECISION);
    await world.end();
    await world.task.begin();
    const first = await beginRelative(world);
    // The same decision in a directory beside, as a person with two checkouts of one repository has it.
    makeLike(existsSync(join(world.paths.workdir, ".git")), besideOf(world));
    await world.openAt(cell.first, besideOf(world));
    await world.say(DECISION.typed);
    await world.stored(DECISION);
    await world.end();
    await restart(world);

    await world.open(other(cell.first));
    const { pending, completed } = await world.queue();
    const before = shownFirst(await world.say(QUESTION));
    await world.say(CORRECTION.typed);
    await world.stored(CORRECTION);
    await world.drained({ pending, completed: completed + 4 });
    await world.end();
    await restart(world);

    await world.open(cell.first);
    const after = shownFirst(await world.say(QUESTION));
    const read = shownIn(await world.read(SEARCH));
    await world.end();

    const ran: Ran[] = [];
    for (const start of starts(world, pinned, older)) {
        // The starts that end or start the daemon run whatever is asked for, so that the ones behind them find one.
        if (!start.name.includes(only) && !start.before && !start.after) continue;
        const { again, after, ...plain } = start;
        let one = await run(again ? plain : start);
        ran.push(one);
        if (again) {
            print(
                `${nameOf(cell)} | ${one.name} | status ${one.status ?? one.signal} | ${one.ms} ms | ${one.read}`,
            );
            const began = performance.now();
            let failed = 0;
            while (one.status !== 0 && failed < 400) {
                failed += 1;
                one = await run({
                    ...plain,
                    before: undefined,
                    name: `${start.name}, again ${failed}`,
                });
                ran.push(one);
            }
            const ms = Math.round(performance.now() - began);
            print(
                `${nameOf(cell)} | ${start.name} | ${failed} starts ended otherwise than 0 in ${ms} ms before the last one`,
            );
            await after?.();
        }
        print(
            `${nameOf(cell)} | ${one.name} | status ${one.status ?? one.signal} | ${one.ms} ms | ${one.read}`,
        );
    }
    return {
        telling: nameOf(cell),
        paths: world.paths,
        story: [before, after, read],
        first,
        starts: ran,
    };
}

async function main(): Promise<number> {
    const out = process.env.H412_OUT;
    if (!out) throw new Error("H412_OUT must name the directory of the records");
    mkdirSync(out, { recursive: true });
    const pinned = process.env.H412_PINNED || undefined;
    const older = process.env.H412_OLDER || undefined;
    const [, , telling = "", only = ""] = process.argv;
    const cells = TELLINGS.filter((cell) => nameOf(cell).includes(telling));
    return inRun(async (open) => {
        let whole = 0;
        for (const cell of cells) {
            const errors: unknown[] = [];
            const note = (error: unknown) => {
                console.error(error);
                errors.push(error);
            };
            const world = await open(cell).catch(note);
            const told =
                world && (await tell(cell, world, pinned, older, only, console.log).catch(note));
            await world?.close().catch(note);
            const slug = nameOf(cell).replace(/[^A-Za-z]+/g, "-");
            const record = told ?? { telling: nameOf(cell), error: String(errors[0]) };
            writeFileSync(join(out, `${slug}.json`), `${JSON.stringify(record, null, 1)}\n`);
            if (told && errors.length === 0) whole += 1;
            else
                console.log(
                    `${nameOf(cell)}: not walked to its end: ${String(errors[0]).split("\n", 1)[0]}`,
                );
        }
        console.log(`${whole} of ${cells.length} tellings walked to their end`);
        return whole === cells.length ? 0 : 1;
    });
}

if (import.meta.main) process.exit(await main());
