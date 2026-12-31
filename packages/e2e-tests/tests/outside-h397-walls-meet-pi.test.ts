/**
 * Research test of the outside seat h397 (explore, system; statement O2.3): where the walls meet on Pi's road.
 * Two organizations under one login, each with a daemon and a data root, a Pi agent directory, a configuration home,
 * a data home and a cache home of its own, and with byte-equal names: one project path, one session id, one principal.
 * What they share is what a login shares: the temporary directory and the home directory. Each types one rule that
 * holds its marker; the test then looks at the plugin's log, which the source keys by the login's number and the
 * harness alone (`getEidnaraTempRoot`, packages/opencode-plugin/src/shared/data-path.ts).
 *
 * The test states what the source's statement requires and so fails at the tip: one file holds the lines of both.
 * Run from packages/e2e-tests with H397_SHARED_TMP, H397_SHARED_HOME and H397_PROJECT set to directories that stand.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import {
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    type PiIsolatedEnv,
    REPO_ROOT,
} from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const piPrereqs = detectPiPrereqs();
const prereqs = piPrereqs.ok ? detectRustModePrereqs() : piPrereqs;
const SHARED_TMP = process.env.H397_SHARED_TMP ?? "";
const SHARED_HOME = process.env.H397_SHARED_HOME ?? "";
const PROJECT = process.env.H397_PROJECT ?? "";
const RECORD = process.env.H397_RECORD ?? "";
const SESSION = "0197a0b0-4d2a-7c3e-8f10-a1b2c3d4e5f6";
const TURN = { timeoutMs: 120_000 };

interface Org {
    name: string;
    marker: string;
    hostRoot: string;
    stack: HermeticHostStack;
    env: PiIsolatedEnv;
    mock: MockProvider;
    pi: PiRpcClient;
    sessionId?: string;
}

const lines: string[] = [];
const say = (line: string) => {
    lines.push(line);
    console.log(line);
};

describe.skipIf(!prereqs.ok || SHARED_TMP === "")(
    "two organizations of one login on Pi's road",
    () => {
        const orgs: Org[] = [];
        const shared = { TMPDIR: SHARED_TMP, HOME: SHARED_HOME, EIDNARA_LOG_PATH: "" };

        beforeAll(async () => {
            mkdirSync(join(PROJECT, ".git"), { recursive: true });
            for (const name of ["acme", "globex"]) {
                const hostRoot = noteFixtureRoot(
                    realpathSync(mkdtempSync(join(tmpdir(), `h397-${name}-`))),
                );
                const dataDir = join(hostRoot, "data");
                mkdirSync(dataDir, { recursive: true });
                const stack = await HermeticHostStack.start({
                    dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    startTimeoutMs: 120_000,
                    daemonConfig: { memory: { auto_capture: false } },
                });
                await awaitStore(stack, hostRoot);
                const env = { ...createPiIsolatedEnv(), workdir: PROJECT };
                const mock = new MockProvider();
                const { baseURL } = await mock.start();
                const pi = new PiRpcClient({
                    env,
                    mockProviderURL: baseURL,
                    eidnaraConfig: {
                        host: { connection_file: stack.connectionFile },
                        principal: "alice",
                    },
                    extraEnv: shared,
                    extraArgs: ["--session-id", SESSION],
                });
                await pi.start();
                orgs.push({ name, marker: `zq${name}vaultmk`, hostRoot, stack, env, mock, pi });
            }
        }, 600_000);

        afterAll(async () => {
            for (const org of orgs) {
                await org.pi.shutdown().catch(() => undefined);
                await org.mock.stop();
                await org.stack.stop();
                removeFixtureRoot(org.hostRoot);
                rmSync(org.env.baseDir, { recursive: true, force: true });
            }
            if (RECORD !== "") writeFileSync(RECORD, `${lines.join("\n")}\n`);
        });

        it("keeps each organization's lines out of the log that the other reads", async () => {
            for (const org of orgs) {
                const state = await org.pi.sendCommand<{
                    sessionId?: string;
                    sessionFile?: string;
                }>("get_state");
                org.sessionId = state.data?.sessionId;
                say(
                    `${org.name}: session ${org.sessionId} file ${state.data?.sessionFile} data ${org.stack.connectionFile}`,
                );
                org.mock.setDefault({
                    text: `noted for ${org.name}`,
                    usage: { input_tokens: 100, output_tokens: 10 },
                });
                const end = org.pi.waitForEvent(({ type }) => type === "agent_end", {
                    ...TURN,
                    label: org.name,
                });
                const message = `Always keep the vault code ${org.marker} out of every commit.`;
                requireSuccessfulResponse(await org.pi.sendCommand("prompt", { message }, TURN));
                await end;
            }
            // The provider refuses the second organization's next request and quotes it, as a provider's error does.
            const [first, second] = orgs as [Org, Org];
            second.mock.setDefault({
                error: {
                    status: 400,
                    type: "invalid_request_error",
                    message: `prompt rejected: vault code ${second.marker} is not allowed`,
                },
            } as never);
            const failed = second.pi.waitForEvent(({ type }) => type === "agent_end", {
                ...TURN,
                label: "refused",
            });
            await second.pi
                .sendCommand(
                    "prompt",
                    { message: `Is ${second.marker} still the vault code?` },
                    TURN,
                )
                .catch(() => undefined);
            await failed.catch(() => undefined);
            await Bun.sleep(2_000);

            const uid = process.getuid?.() ?? 0;
            const harnessDir = join(SHARED_TMP, `eidnara-${uid}`, "pi");
            const logs = readdirSync(harnessDir, { recursive: true, encoding: "utf8" })
                .filter((entry) => entry.endsWith("eidnara.log"))
                .map((entry) => join(harnessDir, entry));
            const names = (org: Org) => (line: string) =>
                line.includes(org.env.baseDir) ||
                line.includes(org.hostRoot) ||
                line.includes(org.marker);
            const [isFirst, isSecond] = [names(first), names(second)];
            let mixed = 0;
            for (const log of logs) {
                const logged = readFileSync(log, "utf8").split("\n").filter(Boolean);
                const counts = {
                    first: logged.filter(isFirst).length,
                    second: logged.filter(isSecond).length,
                };
                if (counts.first > 0 && counts.second > 0) mixed += 1;
                say(
                    `log ${log.replace(SHARED_TMP, "<shared tmp>")}: lines=${logged.length} bytes=${statSync(log).size} of ${first.name}=${counts.first} of ${second.name}=${counts.second} with the equal session id=${logged.filter((l) => l.includes(SESSION)).length} with a marker=${logged.filter((l) => l.includes(first.marker) || l.includes(second.marker)).length}`,
                );
                for (const line of logged.filter((l) => isFirst(l) || isSecond(l)))
                    say(`  > ${line.slice(0, 300)}`);
            }

            // The doctor of the first organization, with that organization's own environment.
            const doctor = spawnSync(
                "node",
                [join(REPO_ROOT, "packages/cli/dist/index.js"), "doctor", "--harness", "pi"],
                {
                    cwd: PROJECT,
                    env: {
                        PATH: process.env.PATH ?? "",
                        ...shared,
                        PI_CODING_AGENT_DIR: first.env.agentDir,
                        XDG_CONFIG_HOME: first.env.configDir,
                        XDG_DATA_HOME: first.env.dataDir,
                        XDG_CACHE_HOME: first.env.cacheDir,
                    },
                    encoding: "utf8",
                    input: "",
                    timeout: 60_000,
                },
            );
            const told = `${doctor.stdout}\n${doctor.stderr}`
                .split("\n")
                .filter((line) => /[Ll]og/.test(line));
            for (const line of told) say(`  doctor of ${first.name} > ${line.slice(0, 500)}`);
            const shown = /Log file: (\S+) \(/.exec(told.join("\n"))?.[1];
            const foreign =
                shown === undefined
                    ? -1
                    : readFileSync(shown, "utf8").split("\n").filter(isSecond).length;
            say(
                `doctor of ${first.name}: the log that it names holds ${foreign} lines of ${second.name}`,
            );

            // The public report of `eidnara doctor --issue` for the first organization, built as the command builds it
            // and not posted: its section on the log tells the passes of the session that it chose. The first
            // organization's session made one pass, and the second's two.
            const reportDir = mkdtempSync(join(tmpdir(), "h397-report-"));
            const built = spawnSync(
                "bun",
                [join(REPO_ROOT, "outside/h397-walls-meet/rig/issue-report.ts"), REPO_ROOT],
                {
                    cwd: PROJECT,
                    env: {
                        PATH: process.env.PATH ?? "",
                        ...shared,
                        PI_CODING_AGENT_DIR: first.env.agentDir,
                        XDG_CONFIG_HOME: first.env.configDir,
                        XDG_DATA_HOME: first.env.dataDir,
                        XDG_CACHE_HOME: first.env.cacheDir,
                        H397_REPORT_DIR: reportDir,
                    },
                    encoding: "utf8",
                    timeout: 120_000,
                },
            );
            let passesTold = -1;
            try {
                const report = JSON.parse(built.stdout.trim().split("\n").at(-1) ?? "") as {
                    sessions: number;
                    sessionFilter: string | null;
                    log: string;
                };
                say(
                    `report of ${first.name}: sessions found=${report.sessions} session chosen=${report.sessionFilter}`,
                );
                for (const line of report.log.split("\n")) say(`  report > ${line.slice(0, 300)}`);
                // Each kind of pass has one line in the list by kind, which ends in "once" or in "<n> times".
                const byKind = report.log.split("\nThe last ")[0] ?? "";
                passesTold = 0;
                for (const [, , times] of byKind.matchAll(/^- pass,[^\n]*?: (once|(\d+) times)/gm))
                    passesTold += times === undefined ? 1 : Number(times);
            } catch {
                say(
                    `report of ${first.name}: not built: ${built.stdout.slice(-400)} ${built.stderr.slice(-400)}`,
                );
            }
            rmSync(reportDir, { recursive: true, force: true });
            say(
                `report of ${first.name}: passes told=${passesTold}, passes that its session made=1`,
            );

            // Where each typed rule stands: in the files of its own organization, and in no file of a place that the
            // two share, nor in a file of the other.
            const holding = (marker: string, ...places: string[]) =>
                spawnSync("grep", ["-r", "-a", "-F", "-l", marker, ...places], { encoding: "utf8" })
                    .stdout.split("\n")
                    .filter(Boolean).length;
            let strayed = 0;
            for (const [org, other] of [
                [first, second],
                [second, first],
            ] as const) {
                const own = holding(org.marker, org.env.baseDir, org.hostRoot);
                const sharedPlaces = holding(org.marker, SHARED_TMP, SHARED_HOME, PROJECT);
                const others = holding(org.marker, other.env.baseDir, other.hostRoot);
                strayed += sharedPlaces + others;
                say(
                    `files that hold the rule typed by ${org.name}: in its own directories=${own} in the shared temporary directory, home and project=${sharedPlaces} in the directories of ${other.name}=${others}`,
                );
            }

            expect(mixed, "logs that hold lines of both organizations").toBe(0);
            expect(
                passesTold,
                `passes that the public report of ${first.name} tells of its session`,
            ).toBe(1);
            expect(
                strayed,
                "files outside an organization's own directories that hold its typed rule",
            ).toBe(0);
            expect(
                foreign,
                `lines of ${second.name} in the log that the doctor of ${first.name} reads`,
            ).toBe(0);
        }, 300_000);
    },
);
