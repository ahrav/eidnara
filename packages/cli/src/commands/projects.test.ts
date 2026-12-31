import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { chmod, mkdir, mkdtemp, realpath, rm, symlink } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { HostClient } from "@eidnara/opencode/shared/host-client";
import {
    FakeDaemon,
    writeConnectionFile,
} from "@eidnara/opencode/shared/host-client/__tests__/fake-daemon";
import { FrameType } from "@eidnara/opencode/shared/host-client/protocol";
import { WIRE_DIGEST } from "@eidnara/opencode/shared/host-lifecycle/compatibility";
import { OTHER_INSTALL_REMEDY } from "@eidnara/opencode/shared/host-lifecycle/start-notice";
import {
    type ProjectsCommandDependencies,
    type ProjectsConnection,
    runProjectsCommand,
} from "./projects";

type Answer = (daemon: FakeDaemon) => Promise<void>;

/**
 * Runs the command over the real client and a scripted daemon, whose build is the client's own. `answer` stands in for the
 * daemon behind that, and the command sends nothing further.
 */
async function run(args: string[], answer: Answer, ofOwnBuild = true) {
    const home = await realpath(await mkdtemp(path.join(os.tmpdir(), "eidnara-projects-cli-")));
    const daemon = new FakeDaemon();
    daemon.ofOwnBuild = ofOwnBuild;
    const connectionFile = await writeConnectionFile(path.join(home, "connection.json"));
    const out: string[] = [];
    const err: string[] = [];
    const deps: ProjectsCommandDependencies = {
        connect: () =>
            HostClient.connect({
                connectionFile,
                channelFactory: daemon.channelFactory,
                shutdownDeadlineMs: 500,
                requestTimeoutMs: 2_000,
            }),
        env: { HOME: home },
        stdout: (line) => out.push(line),
        stderr: (line) => err.push(line),
    };
    try {
        const status = runProjectsCommand(args, deps);
        await answer(daemon);
        const code = await status;
        // Each answer on standard output names the data root that was asked, here the default one under the home.
        const root = path.join(home, ".local", "share");
        if (args.includes("--json")) {
            // The member is taken out of the line as printed, so that a test can still read the line byte by byte.
            const member = `,"data_root":${JSON.stringify(root)}}`;
            for (const [at, line] of out.entries()) {
                expect(line.endsWith(member), line).toBe(true);
                out[at] = `${line.slice(0, -member.length)}}`;
            }
        } else {
            for (const [at, text] of out.entries()) {
                expect(text.split("\n")[0]).toBe(`Data root: ${root}`);
                out[at] = text.split("\n").slice(1).join("\n");
            }
        }
        const ended = { status: code, out, err };
        // The Goodbye of the connection's end is all that is left.
        expect(daemon.drain()?.header.ty).toBe(FrameType.Goodbye);
        expect(daemon.drain()).toBeNull();
        return ended;
    } finally {
        await rm(home, { recursive: true, force: true });
    }
}

/** Answers the one request that the command sends behind the status, and holds it to be the route-free read. */
function lists(body: Record<string, unknown>): Answer {
    return async (daemon) => {
        const { header, json } = await daemon.nextRequest();
        expect(header.channel).toBe(0);
        expect(json).toEqual({ op: "host.projects" });
        daemon.respond(header, { op: "host.projects", ...body });
    };
}

const digest = (sign: string) => sign.repeat(64);
/** What the list says below lines that name a project by its digest alone. */
const BY_DIRECTORY =
    "A line that begins with project: is of a project for which the store holds no session of Pi or OpenCode (none ran there, or each was deleted), or of a workspace of a host with tool access alone. `eidnara projects --directory <dir>` prints the line of the project that holds a directory.";
const ANSWER = {
    state: "available",
    projects: [
        { digest: digest("0"), memories: 3, waiting: {} },
        {
            digest: digest("1"),
            path: "/work/repo-b",
            directory: "present",
            memories: 0,
            waiting: { opencode: 1, other: 7, pi: 2 },
        },
        {
            digest: digest("2"),
            path: "/work/repo/folder",
            directory: "present",
            memories: 1,
            waiting: {},
        },
        {
            digest: digest("3"),
            path: "/work/moved-from",
            directory: "absent",
            memories: 12,
            waiting: {},
        },
        {
            digest: digest("7"),
            path: "/work/moved-from/queue",
            directory: "absent",
            memories: 1,
            waiting: { pi: 3 },
        },
        { digest: digest("4"), path: "/work/repo", directory: "present", memories: 4, waiting: {} },
        { digest: digest("5"), memories: 0, waiting: { pi: 4 } },
    ],
    more: 0,
};

describe("eidnara projects", () => {
    // Rejects a command that opens a route or asks a second question, one that shows the wire's order, in which a folder
    // stands apart from the directory that holds it, and one that names a project without a path by nothing.
    test("prints one line for each project, by path, and what an empty directory does for one that is gone", async () => {
        const { status, out, err } = await run([], lists(ANSWER));
        expect(out).toEqual([
            [
                "/work/moved-from  directory: gone  memories stored: 12  waiting: none",
                "An empty directory at that path, with no link on the way to it, reaches these memories again; where a directory above it holds a `.git`, put an empty `.git` into the new one. Making it can need rights that you do not have, as under another person's home.",
                "/work/moved-from/queue  directory: gone  memories stored: 1  waiting: 3 (Pi)",
                "An empty directory at that path, with no link on the way to it, reaches these memories again; where a directory above it holds a `.git`, put an empty `.git` into the new one. Making it can need rights that you do not have, as under another person's home.",
                "While that directory is gone, no session that you open elsewhere on this machine sends what waits here. `/eidnara-memory-mark drop-waiting all`, typed in a session of the harness named, drops what still waits to be read for memory in every project of that harness under the same `principal`, or none.",
                "/work/repo  directory: here  memories stored: 4  waiting: none",
                "/work/repo/folder  directory: here  memories stored: 1  waiting: none",
                "/work/repo-b  directory: here  memories stored: 0  waiting: 2 (Pi), 1 (OpenCode), 7 (other)",
                `project:${digest("0")}  (no path is kept for it)  memories stored: 3  waiting: none`,
                `project:${digest("5")}  (no path is kept for it)  memories stored: 0  waiting: 4 (Pi)`,
                BY_DIRECTORY,
            ].join("\n"),
        ]);
        expect(err).toEqual([]);
        expect(status).toBe(0);
    });

    // Rejects a line that leaves out what an agent's archive left in the store, one that adds it to the stored count, and
    // one that gives no advice under a gone directory whose only stored text is an archived memory's.
    test("names the archived memories whose text is kept, apart from the stored count", async () => {
        const projects = [
            {
                digest: digest("a"),
                path: "/work/a",
                directory: "present",
                memories: 0,
                retired: 1,
                waiting: {},
            },
            {
                digest: digest("b"),
                path: "/work/b",
                directory: "absent",
                memories: 0,
                retired: 3,
                waiting: {},
            },
            {
                digest: digest("c"),
                path: "/work/c",
                directory: "present",
                memories: 4,
                waiting: {},
            },
        ];
        const answer = lists({ state: "available", projects, more: 0 });
        const { out } = await run([], answer);
        expect(out[0].split("\n")).toEqual([
            "/work/a  directory: here  memories stored: 0  archived, text kept: 1  waiting: none",
            "/work/b  directory: gone  memories stored: 0  archived, text kept: 3  waiting: none",
            "An empty directory at that path, with no link on the way to it, reaches these memories again; where a directory above it holds a `.git`, put an empty `.git` into the new one. Making it can need rights that you do not have, as under another person's home.",
            "/work/c  directory: here  memories stored: 4  waiting: none",
        ]);
        const asJson = await run(["--json"], answer);
        expect(JSON.parse(asJson.out[0]).projects).toEqual(projects);
    });

    test("prints the daemon's objects in the wire's order with --json", async () => {
        const { projects, more } = ANSWER;
        // A member that the document does not name goes no further than the client.
        const further = projects.map((project) => ({ ...project, title: "made up" }));
        const { status, out } = await run(["--json"], lists({ ...ANSWER, projects: further }));
        expect(out.map((line) => JSON.parse(line))).toEqual([{ kind: "projects", projects, more }]);
        expect(status).toBe(0);
    });

    test("says how many projects the answer left out, and that a data root holds none", async () => {
        const [project] = ANSWER.projects;
        for (const [more, said] of [
            [1, "1 more project is not shown."],
            [2, "2 more projects are not shown."],
        ]) {
            const cut = await run([], lists({ state: "available", projects: [project], more }));
            expect(cut.out[0].split("\n").at(-1)).toBe(said as string);
        }
        // The first object alone can pass the answer's bound.
        const none = await run([], lists({ state: "available", projects: [], more: 3 }));
        expect(none.out).toEqual(["3 more projects are not shown."]);
        const empty = await run([], lists({ state: "available", projects: [], more: 0 }));
        expect(empty).toEqual({
            status: 0,
            out: ["This data root holds memory for no project."],
            err: [],
        });
    });

    // Rejects one line of advice for every gone directory: nothing stored needs no directory again, and no harness but Pi
    // and OpenCode has the command that drops what waits.
    test("advises under a gone directory what the project's own counts call for", async () => {
        const again =
            "An empty directory at that path, with no link on the way to it, reaches these memories again; where a directory above it holds a `.git`, put an empty `.git` into the new one. Making it can need rights that you do not have, as under another person's home.";
        const waits =
            "While that directory is gone, no session that you open elsewhere on this machine sends what waits here.";
        const drop =
            " `/eidnara-memory-mark drop-waiting all`, typed in a session of the harness named, drops what still waits to be read for memory in every project of that harness under the same `principal`, or none.";
        for (const [memories, waiting, counts, advice] of [
            [0, {}, "memories stored: 0  waiting: none", []],
            [2, {}, "memories stored: 2  waiting: none", [again]],
            [0, { cli: 1 }, "memories stored: 0  waiting: 1 (cli)", [again, waits]],
            [
                0,
                { opencode: 1 },
                "memories stored: 0  waiting: 1 (OpenCode)",
                [again, waits + drop],
            ],
            [
                1,
                { cli: 1, pi: 2 },
                "memories stored: 1  waiting: 2 (Pi), 1 (cli)",
                [again, waits + drop],
            ],
        ] as const) {
            const gone = { digest: digest("8"), path: "/work/gone", directory: "absent" };
            const project = { ...gone, memories, waiting };
            const { out } = await run(
                [],
                lists({ state: "available", projects: [project], more: 0 }),
            );
            expect(out[0].split("\n")).toEqual([
                `/work/gone  directory: gone  ${counts}`,
                ...advice,
            ]);
        }
    });

    // A client of the daemon chose both strings. U+009B alone starts a sequence in some terminals, and JSON leaves it raw.
    test("prints no control character of a path or of a harness's name raw", async () => {
        const project = {
            digest: digest("6"),
            path: "/work/\u001b[2K\n\u009b\u202e",
            directory: "present",
            memories: 1,
            waiting: { "h\u0007": 1, constructor: 2 },
        };
        const answer = lists({ state: "available", projects: [project], more: 0 });
        const plain = await run([], answer);
        expect(plain.out).toEqual([
            "/work/\\u001b[2K\\u000a\\u009b\\u202e  directory: here  memories stored: 1  waiting: 1 (h\\u0007), 2 (constructor)",
        ]);
        const { out } = await run(["--json"], answer);
        expect(out[0]).toMatch(/^[ -~]+$/);
        expect(JSON.parse(out[0]).projects).toEqual([project]);
    });

    test("says why there is no list, and ends with status 1", async () => {
        const unavailable = lists({ state: "unavailable" });
        expect(await run([], unavailable)).toEqual({
            status: 1,
            out: [
                "The daemon could not list the projects: its read failed or took more than one second. Run the command again; where it fails again, the daemon's log names the cause.",
            ],
            err: [],
        });
        expect((await run(["--json"], unavailable)).out).toEqual(['{"kind":"unavailable"}']);

        const ofAnother: Answer = async (daemon) => {
            const { header, json } = await daemon.nextRequest();
            expect(json).toEqual({ op: "host.status" });
            daemon.respond(header, {
                op: "host.status",
                health: "ok",
                wire_digest: digest("0"),
                metrics: { components: {} },
            });
        };
        const another = {
            status: 1,
            out: [
                `The list of projects is unavailable: the running daemon is of another build. ${OTHER_INSTALL_REMEDY}`,
            ],
            err: [],
        };
        expect(await run([], ofAnother, false)).toEqual(another);
        expect((await run(["--json"], ofAnother, false)).out).toEqual([
            '{"kind":"incompatible","detail":"daemon of another build"}',
        ]);

        const refuses: Answer = async (daemon) => {
            const { header } = await daemon.nextRequest();
            daemon.fail(header, { code: "unsupported_operation", message: "made up" });
        };
        expect(await run([], refuses)).toEqual({
            status: 1,
            out: [],
            err: ["Projects failed: terminal (unsupported_operation)."],
        });
    });

    // Rejects a list that a daemon of another build gives, which took the place of the one that was asked for its build.
    test("dials the daemon of the data root, asks that one for both answers, and closes the connection", async () => {
        const daemonId = Uint8Array.of(7);
        const calls: unknown[] = [];
        const connection: ProjectsConnection = {
            authenticated: { daemonVer: "test", daemonId, proof: "current" },
            hostStatus: async (options) => {
                calls.push(options);
                return { health: "ok", metrics: { components: {} }, wireDigest: WIRE_DIGEST };
            },
            hostProjects: async (options) => {
                calls.push(options);
                return { state: "unavailable" };
            },
            closeAsync: async () => {
                calls.push("closed");
            },
        };
        const deps = {
            connect: async (file: string) => {
                calls.push(file);
                return connection;
            },
            env: { HOME: "/home/made-up", XDG_DATA_HOME: "/data/made-up" },
            stdout: () => {},
            stderr: () => {},
        };
        expect(await runProjectsCommand([], deps)).toBe(1);
        const fence = { expectedDaemonId: daemonId };
        const dialed = "/data/made-up/eidnara/run/connection.json";
        expect(calls).toEqual([dialed, fence, fence, "closed"]);
    });

    // Rejects a command that looks for the directory as typed and not for its project's root, one that names a found
    // project by its digest again, and one that says "none" where the daemon cut the list. The digests are worked here
    // from the rule that the README states, a digest of the root's path, as `sha256sum` gives it for the path's bytes.
    test("prints the one line of the project that holds a directory, also where the store keeps no path for it", async () => {
        const base = await realpath(await mkdtemp(path.join(os.tmpdir(), "eidnara-projects-dir-")));
        try {
            const checkout = path.join(base, "checkout");
            const below = path.join(checkout, "sub", "deeper");
            const plain = path.join(base, "plain");
            await mkdir(path.join(checkout, ".git"), { recursive: true });
            await mkdir(below, { recursive: true });
            await mkdir(plain);
            const sha256 = (text: string) => createHash("sha256").update(text).digest("hex");
            const kept = { digest: sha256(plain), path: plain, directory: "present" };
            const projects = [
                { digest: sha256(checkout), memories: 2, waiting: { other: 1 } },
                { ...kept, memories: 5, waiting: {} },
                { digest: digest("9"), memories: 7, waiting: {} },
            ];
            const answer = lists({ state: "available", projects, more: 0 });
            const found = await run(["--directory", below], answer);
            expect(found).toEqual({
                status: 0,
                out: [
                    `${checkout}  (found by its digest: the store holds no session of Pi or OpenCode for it, and so no path)  memories stored: 2  waiting: 1 (other)`,
                ],
                err: [],
            });
            expect((await run(["--directory", plain], answer)).out).toEqual([
                `${plain}  directory: here  memories stored: 5  waiting: none`,
            ]);
            const asJson = await run(["--directory", checkout, "--json"], answer);
            expect(JSON.parse(asJson.out[0])).toEqual({
                kind: "projects",
                projects: [projects[0]],
                more: 0,
                root: checkout,
            });

            const other = path.join(base, "other");
            await mkdir(other);
            expect(await run(["--directory", other], answer)).toEqual({
                status: 0,
                out: [
                    `This data root holds no memory, no waiting message and no session root for the project of ${other}.`,
                ],
                err: [],
            });
            const cut = await run(
                ["--directory", other],
                lists({ state: "available", projects, more: 2 }),
            );
            expect(cut.status).toBe(1);
            expect(cut.out).toEqual([
                `This data root holds no memory, no waiting message and no session root for the project of ${other} among the projects that the daemon listed; 2 more are not shown, and it can be one of them.`,
            ]);
        } finally {
            await rm(base, { recursive: true, force: true });
        }
    });

    test("takes --json alone, and dials nothing where no data root or no connection file is there", async () => {
        const home = await realpath(await mkdtemp(path.join(os.tmpdir(), "eidnara-projects-")));
        try {
            const ends = async (args: string[], env: Record<string, string>) => {
                const err: string[] = [];
                const { connect } = (await import("./review")).defaultDependencies;
                const deps = { connect, env, stdout: () => {}, stderr: (l: string) => err.push(l) };
                return [await runProjectsCommand(args, deps), ...err];
            };
            for (const args of [
                ["--all"],
                ["--json", "--json"],
                ["list"],
                ["--directory"],
                ["--directory", home, "--directory", home],
            ])
                expect(await ends(args, { HOME: home })).toEqual([
                    2,
                    "Usage: eidnara projects [--json] [--directory <dir>]",
                ]);
            expect(await ends([], {})).toEqual([
                1,
                "Projects failed: no data directory could be resolved.",
            ]);
            // Rejects a refusal that names no data root: a shell with another data home than the harness has is told to
            // start a daemon, and not where the command looked.
            expect(await ends([], { HOME: home })).toEqual([
                1,
                `Projects failed: the daemon connection file is absent under the data root ${path.join(home, ".local", "share")}. Where your harness has another XDG_DATA_HOME, set the same one; otherwise start the daemon first.`,
            ]);
            const shared = path.join(home, "shared");
            await mkdir(shared);
            await symlink(home, path.join(shared, "data"));
            await chmod(shared, 0o1777);
            expect(await ends([], { XDG_DATA_HOME: path.join(shared, "data") })).toEqual([
                1,
                "Projects failed: the data directory is insecure.",
            ]);
        } finally {
            await rm(home, { recursive: true, force: true });
        }
    });
});
