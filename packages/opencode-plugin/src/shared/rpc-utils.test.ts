/// <reference types="bun-types" />

import { afterEach, describe, expect, test } from "bun:test";
import type { execFileSync } from "node:child_process";
import type { readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    __resetRpcIdentityTestHooks,
    __setRpcIdentityTestHooks,
    isPidAlive,
    isPidIdentityPlausible,
    parseRpcPortFile,
    type RpcPortFileRecord,
    rpcPortDir,
    rpcPortFilePath,
} from "./rpc-utils";

const PID = 1234;
const NOW_MS = 2_000_000;
const UPTIME_SECONDS = 1_000;

function record(startedAt: number): RpcPortFileRecord {
    return { port: 43123, pid: PID, started_at: startedAt };
}

function procStat(startTimeTicks: number): string {
    // After the command-name closing parenthesis, field 3 is `state`.
    // Field 22 is the twentieth value after the command-name parenthesis.
    return `${PID} (opencode) S ${Array.from({ length: 18 }, () => "0").join(" ")} ${startTimeTicks}`;
}

function linuxFiles(files: Record<string, string | Error>): typeof readFileSync {
    return ((path: string | URL) => {
        const value = files[String(path)];
        if (value instanceof Error) throw value;
        if (value === undefined) throw new Error(`unexpected read: ${String(path)}`);
        return value;
    }) as typeof readFileSync;
}

function psOutput(output: string | Error): typeof execFileSync {
    return (() => {
        if (output instanceof Error) throw output;
        return output;
    }) as typeof execFileSync;
}

function tasklistOutput(entries: Array<[number, string]>): string {
    return [
        '"Image Name","PID","Session Name","Session#","Mem Usage"',
        ...entries.map(([pid, command]) => `"${command}","${pid}","Console","1","10,000 K"`),
    ].join("\r\n");
}

afterEach(() => {
    __resetRpcIdentityTestHooks();
});

describe("rpcPortDir", () => {
    const storage = join(tmpdir(), "eidnara-storage");

    test("scopes a Windows directory to one hash regardless of separator or case spelling", () => {
        __setRpcIdentityTestHooks({ platform: "win32" });
        expect(rpcPortDir(storage, "C:\\repo\\")).toBe(rpcPortDir(storage, "C:\\repo"));
        expect(rpcPortDir(storage, "C:\\repo\\sub")).toBe(rpcPortDir(storage, "C:/repo/sub"));
        expect(rpcPortDir(storage, "C:/repo/sub/")).toBe(rpcPortDir(storage, "C:/repo/sub"));
        expect(rpcPortDir(storage, "C:\\Repo\\Project")).toBe(
            rpcPortDir(storage, "c:\\repo\\project"),
        );
        expect(rpcPortDir(storage, "C:\\repo\\tmp\\..\\sub")).toBe(
            rpcPortDir(storage, "C:\\repo\\sub"),
        );
        expect(rpcPortDir(storage, "C:\\repo")).not.toBe(rpcPortDir(storage, "C:\\other"));
    });

    test("treats a backslash and letter case as significant on POSIX", () => {
        __setRpcIdentityTestHooks({ platform: "linux" });
        expect(rpcPortDir(storage, "/proj/")).toBe(rpcPortDir(storage, "/proj"));
        expect(rpcPortDir(storage, "/work/repo\\")).not.toBe(rpcPortDir(storage, "/work/repo"));
        expect(rpcPortDir(storage, "/a\\b")).not.toBe(rpcPortDir(storage, "/a/b"));
        expect(rpcPortDir(storage, "/Work/Repo")).not.toBe(rpcPortDir(storage, "/work/repo"));
        expect(rpcPortDir(storage, "/work/tmp/../repo")).toBe(rpcPortDir(storage, "/work/repo"));
        expect(rpcPortDir(storage, "/work/./repo/")).toBe(rpcPortDir(storage, "/work/repo"));
        expect(rpcPortDir(storage, "/proj")).not.toBe(rpcPortDir(storage, "/other"));
    });
});

describe("rpcPortFilePath", () => {
    const storage = join(tmpdir(), "eidnara-storage");
    const dir = rpcPortDir(storage, "/proj");

    test("keeps the port file inside the project RPC directory for any instance id", () => {
        expect(rpcPortFilePath(storage, "/proj", 1234, "abc-DEF_09")).toBe(
            join(dir, "port-1234-abc-DEF_09.json"),
        );
        expect(() => rpcPortFilePath(storage, "/proj", 1234, "../../../../../tmp/pwned")).toThrow(
            /instance id/,
        );
        expect(() => rpcPortFilePath(storage, "/proj", 1234, "a/b")).toThrow(/instance id/);
        expect(() => rpcPortFilePath(storage, "/proj", 1234, "")).not.toThrow();
    });
});

describe("parseRpcPortFile", () => {
    test("drops an instance id that could not have been produced by a server", () => {
        const base = { port: 43123, pid: PID, started_at: 5 };
        expect(
            parseRpcPortFile(JSON.stringify({ ...base, instance_id: "../../../../etc" })),
        ).toEqual({
            ...base,
            kind: undefined,
            harness: undefined,
            token: undefined,
            instance_id: undefined,
        });
        expect(
            parseRpcPortFile(JSON.stringify({ ...base, instance_id: "i-01" }))?.instance_id,
        ).toBe("i-01");
    });

    test("accepts a legacy record only when the whole value is a decimal port", () => {
        expect(parseRpcPortFile("43123", 7)).toEqual({ port: 43123, pid: 7, started_at: 0 });
        expect(parseRpcPortFile(" 8080\n")).toEqual({ port: 8080, pid: 0, started_at: 0 });
        expect(parseRpcPortFile("43123garbage")).toBeNull();
        expect(parseRpcPortFile("0x1F90")).toBeNull();
        expect(parseRpcPortFile("+8080")).toBeNull();
        expect(parseRpcPortFile("0")).toBeNull();
        expect(parseRpcPortFile("65536")).toBeNull();
    });
});

describe("isPidAlive", () => {
    test("distinguishes confirmed, dead, and inaccessible PID probes", () => {
        const probeFailure = (code: string): NodeJS.ErrnoException => {
            const error = new Error(`kill failed: ${code}`) as NodeJS.ErrnoException;
            error.code = code;
            return error;
        };

        __setRpcIdentityTestHooks({
            processKill: (() => true) as typeof process.kill,
        });
        expect(isPidAlive(PID)).toBe("alive");

        __setRpcIdentityTestHooks({
            processKill: (() => {
                throw probeFailure("ESRCH");
            }) as typeof process.kill,
        });
        expect(isPidAlive(PID)).toBe("dead");

        __setRpcIdentityTestHooks({
            processKill: (() => {
                throw probeFailure("EPERM");
            }) as typeof process.kill,
        });
        expect(isPidAlive(PID)).toBe("inconclusive");
    });

    test("uses tasklist for Windows liveness and captures probe stderr", () => {
        const calls: Array<{ file: string; args: readonly string[]; stdio: unknown }> = [];
        __setRpcIdentityTestHooks({
            platform: "win32",
            execFileSync: ((
                file: string | URL,
                args: readonly string[] = [],
                options: { stdio?: unknown } = {},
            ) => {
                calls.push({ file: String(file), args, stdio: options.stdio });
                if (String(file) === "ps") throw new Error("ps must not run on Windows");
                return tasklistOutput([
                    [4, "System"],
                    [PID, "OpenCode.exe"],
                ]);
            }) as typeof execFileSync,
        });

        expect(isPidAlive(PID)).toBe("alive");
        expect(calls).toEqual([
            {
                file: "tasklist",
                args: ["/FO", "CSV"],
                stdio: ["ignore", "pipe", "pipe"],
            },
        ]);
    });

    test("treats a PID absent from the tasklist CSV as dead regardless of locale", () => {
        // A localized `tasklist` never enters the verdict: the unfiltered list is CSV in every locale.
        __setRpcIdentityTestHooks({
            platform: "win32",
            execFileSync: (() => tasklistOutput([[4, "System"]])) as typeof execFileSync,
        });
        expect(isPidAlive(PID)).toBe("dead");

        // Only the header means the list is empty, not missing.
        __setRpcIdentityTestHooks({
            platform: "win32",
            execFileSync: (() => tasklistOutput([])) as typeof execFileSync,
        });
        expect(isPidAlive(PID)).toBe("dead");

        // Prose without the CSV header, such as the English or a translated no-match sentence, is not a verdict.
        __setRpcIdentityTestHooks({
            platform: "win32",
            execFileSync: (() =>
                "INFO: No tasks are running which match the specified criteria.") as typeof execFileSync,
        });
        expect(isPidAlive(PID)).toBe("inconclusive");
    });

    test("returns inconclusive when the Windows tasklist probe cannot spawn", () => {
        __setRpcIdentityTestHooks({
            platform: "win32",
            execFileSync: (() => {
                throw new Error("tasklist unavailable");
            }) as typeof execFileSync,
        });

        expect(isPidAlive(PID)).toBe("inconclusive");
        expect(isPidIdentityPlausible(record(0))).toBe("inconclusive");
    });
});

describe("isPidIdentityPlausible", () => {
    test("a Linux start time outside the skew window decides alone without reading cmdline", () => {
        // procStat(10_000) reconstructs a start time of 1_100_000 ms.
        const cases: Array<[number, "plausible" | "implausible"]> = [
            [500_000, "implausible"],
            [1_100_000, "plausible"],
            [1_500_000, "plausible"],
        ];
        for (const [startedAt, verdict] of cases) {
            const readPaths: string[] = [];
            __setRpcIdentityTestHooks({
                platform: "linux",
                nowMs: () => NOW_MS,
                readFileSync: ((path: string | URL) => {
                    readPaths.push(String(path));
                    return linuxFiles({
                        [`/proc/${PID}/stat`]: procStat(10_000),
                        "/proc/uptime": `${UPTIME_SECONDS}.0 0.0`,
                    })(path);
                }) as typeof readFileSync,
                execFileSync: (() => {
                    throw new Error("ps must not run on Linux");
                }) as typeof execFileSync,
            });

            expect(isPidIdentityPlausible(record(startedAt)), String(startedAt)).toBe(verdict);
            expect(readPaths, String(startedAt)).toEqual([`/proc/${PID}/stat`, "/proc/uptime"]);
        }
    });

    test("lets the command decide when the start time lands inside the skew window", () => {
        // The reconstructed start time of 1_100_000 ms is 100 s after the record.
        const withCommand = (cmdline: string) =>
            linuxFiles({
                [`/proc/${PID}/stat`]: procStat(10_000),
                "/proc/uptime": `${UPTIME_SECONDS}.0 0.0`,
                [`/proc/${PID}/cmdline`]: cmdline,
            });

        __setRpcIdentityTestHooks({
            platform: "linux",
            nowMs: () => NOW_MS,
            readFileSync: withCommand("/usr/local/bin/opencode\u0000serve\u0000"),
        });
        expect(isPidIdentityPlausible(record(1_000_000))).toBe("plausible");

        // A PID recycled inside the window by an unrelated program is not the record's producer.
        __setRpcIdentityTestHooks({
            platform: "linux",
            nowMs: () => NOW_MS,
            readFileSync: withCommand("/usr/bin/python3\u0000worker.py\u0000"),
        });
        expect(isPidIdentityPlausible(record(1_000_000))).toBe("implausible");

        __setRpcIdentityTestHooks({
            platform: "linux",
            nowMs: () => NOW_MS,
            readFileSync: withCommand("node\u0000/tmp/worker.js\u0000"),
        });
        expect(isPidIdentityPlausible(record(1_000_000))).toBe("inconclusive");

        // Past the window the start time alone is conclusive.
        __setRpcIdentityTestHooks({
            platform: "linux",
            nowMs: () => NOW_MS,
            readFileSync: withCommand("/usr/local/bin/opencode\u0000serve\u0000"),
        });
        expect(isPidIdentityPlausible(record(1_100_000 - 120_001))).toBe("implausible");
    });

    test("reports an unreadable Linux start-time probe as inconclusive", () => {
        __setRpcIdentityTestHooks({
            platform: "linux",
            readFileSync: linuxFiles({
                [`/proc/${PID}/stat`]: new Error("procfs unavailable"),
            }),
        });

        expect(isPidIdentityPlausible(record(500_000))).toBe("inconclusive");
    });

    test("uses the legacy Linux command fallback and distinguishes probe errors", () => {
        __setRpcIdentityTestHooks({
            platform: "linux",
            readFileSync: linuxFiles({
                [`/proc/${PID}/cmdline`]: "/usr/sbin/opendkim --config /etc/opendkim.conf",
            }),
        });
        expect(isPidIdentityPlausible(record(0))).toBe("implausible");

        __setRpcIdentityTestHooks({
            platform: "linux",
            readFileSync: linuxFiles({
                [`/proc/${PID}/cmdline`]: "/usr/local/bin/opencode serve",
            }),
        });
        expect(isPidIdentityPlausible(record(0))).toBe("plausible");

        // A reused PID running an unrelated Node script is not evidence for OpenCode.
        __setRpcIdentityTestHooks({
            platform: "linux",
            readFileSync: linuxFiles({
                [`/proc/${PID}/cmdline`]: "node\u0000/tmp/worker.js",
            }),
        });
        expect(isPidIdentityPlausible(record(0))).toBe("inconclusive");

        __setRpcIdentityTestHooks({
            platform: "linux",
            readFileSync: linuxFiles({
                [`/proc/${PID}/cmdline`]: new Error("procfs unavailable"),
            }),
        });
        expect(isPidIdentityPlausible(record(0))).toBe("inconclusive");
    });

    test.each([
        ["node /opt/opencode/bin/opencode --continue", "plausible"],
        ["node --require ./setup.js /opt/bin/opencode serve", "plausible"],
        ["sh -c exec opencode serve", "plausible"],
        ["/usr/bin/timeout 3600 /usr/local/bin/opencode", "plausible"],
        ["'/opt/open code/opencode' serve", "plausible"],
        // An option's value and an argument of another program name nothing that runs.
        ["node --require opencode app.js", "inconclusive"],
        ["node\u0000-r\u0000/opt/opencode\u0000app.js", "inconclusive"],
        ["node /srv/worker.js --output /srv/opencode", "inconclusive"],
        ["python worker.py --format opencode", "implausible"],
        ["/usr/bin/vim /home/dev/notes/opencode", "implausible"],
        // Case and backslashes count on POSIX.
        ["/usr/local/bin/OpenCode serve", "implausible"],
        ["/opt/tools/data\\opencode", "implausible"],
    ] as const)("finds the program that %j runs", (cmdline, verdict) => {
        __setRpcIdentityTestHooks({
            platform: "linux",
            readFileSync: linuxFiles({ [`/proc/${PID}/cmdline`]: cmdline }),
        });
        expect(isPidIdentityPlausible(record(0))).toBe(verdict);
    });

    test("uses ps start time and command probes on non-Linux platforms", () => {
        const startTimeCalls: Array<{
            args: readonly string[];
            env: NodeJS.ProcessEnv | undefined;
        }> = [];
        __setRpcIdentityTestHooks({
            platform: "darwin",
            execFileSync: ((
                _file: string | URL,
                args: readonly string[] = [],
                options: { env?: NodeJS.ProcessEnv } = {},
            ) => {
                startTimeCalls.push({ args, env: options.env });
                return "Mon Aug  7 00:00:00 1970";
            }) as typeof execFileSync,
        });
        expect(
            isPidIdentityPlausible(record(Date.parse("Mon Aug  7 00:00:00 1970") - 121_000)),
        ).toBe("implausible");
        // `lstart` is locale-formatted, so the probe pins the C locale.
        expect(startTimeCalls).toHaveLength(1);
        expect(startTimeCalls[0].args).toEqual(["-p", String(PID), "-o", "lstart="]);
        expect(startTimeCalls[0].env?.LC_ALL).toBe("C");

        __setRpcIdentityTestHooks({
            platform: "darwin",
            execFileSync: psOutput("Mon Aug  7 00:00:00 1970"),
        });
        expect(isPidIdentityPlausible(record(Date.parse("Mon Aug  7 00:00:00 1970")))).toBe(
            "plausible",
        );

        // Inside the window the `command=` probe breaks the tie.
        const psByColumn = (command: string) =>
            ((_file: string | URL, args: readonly string[] = []) =>
                args.includes("lstart=")
                    ? "Mon Aug  7 00:00:00 1970"
                    : command) as typeof execFileSync;
        const insideWindow = record(Date.parse("Mon Aug  7 00:00:00 1970") - 120_000);
        __setRpcIdentityTestHooks({
            platform: "darwin",
            execFileSync: psByColumn("/Applications/OpenCode.app/Contents/MacOS/opencode"),
        });
        expect(isPidIdentityPlausible(insideWindow)).toBe("plausible");
        __setRpcIdentityTestHooks({
            platform: "darwin",
            execFileSync: psByColumn("/usr/sbin/opendkim -f"),
        });
        expect(isPidIdentityPlausible(insideWindow)).toBe("implausible");

        __setRpcIdentityTestHooks({
            platform: "darwin",
            execFileSync: psOutput("/usr/sbin/opendkim -f"),
        });
        expect(isPidIdentityPlausible(record(0))).toBe("implausible");

        __setRpcIdentityTestHooks({
            platform: "darwin",
            execFileSync: psOutput("/Applications/OpenCode.app/Contents/MacOS/opencode"),
        });
        expect(isPidIdentityPlausible(record(0))).toBe("plausible");

        __setRpcIdentityTestHooks({
            platform: "darwin",
            execFileSync: psOutput(new Error("ps unavailable")),
        });
        expect(isPidIdentityPlausible(record(0))).toBe("inconclusive");
    });

    test("uses the tasklist command check on Windows whether or not the record carries a start time", () => {
        const calls: Array<{ file: string; args: readonly string[] }> = [];
        __setRpcIdentityTestHooks({
            platform: "win32",
            execFileSync: ((file: string | URL, args: readonly string[] = []) => {
                calls.push({ file: String(file), args });
                if (String(file) === "ps") throw new Error("ps must not run on Windows");
                return tasklistOutput([[PID, "OpenCode.exe"]]);
            }) as typeof execFileSync,
        });

        expect(isPidIdentityPlausible(record(0))).toBe("plausible");
        expect(calls).toEqual([{ file: "tasklist", args: ["/FO", "CSV"] }]);

        // Windows exposes no start time here, so a modern record still gets the command verdict.
        calls.length = 0;
        expect(isPidIdentityPlausible(record(NOW_MS))).toBe("plausible");
        expect(calls).toEqual([{ file: "tasklist", args: ["/FO", "CSV"] }]);

        __setRpcIdentityTestHooks({
            platform: "win32",
            execFileSync: (() => tasklistOutput([[PID, "opendkim.exe"]])) as typeof execFileSync,
        });
        expect(isPidIdentityPlausible(record(NOW_MS))).toBe("implausible");

        // `tasklist` shows only the image, and `node.exe` may or may not be hosting OpenCode.
        __setRpcIdentityTestHooks({
            platform: "win32",
            execFileSync: (() => tasklistOutput([[PID, "node.exe"]])) as typeof execFileSync,
        });
        expect(isPidIdentityPlausible(record(NOW_MS))).toBe("inconclusive");
    });
});
