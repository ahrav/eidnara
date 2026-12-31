/**
 * Research test of the outside seat h397 (explore, system; statement O2.3): the product's own model work on Pi's road.
 * Two organizations of one login as in `outside-h397-walls-meet-pi.test.ts`, with memory capture on and a scripted
 * extractor, so that each organization's typed rule is read by a model call of the product's own and stored. The test
 * then looks for each rule in every file of the places that the two share, and for what the capture left there.
 *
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
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { awaitCapture, captureConfig, ScriptedModel } from "../src/statement-roads";

const piPrereqs = detectPiPrereqs();
const prereqs = piPrereqs.ok ? detectRustModePrereqs() : piPrereqs;
const SHARED_TMP = process.env.H397_SHARED_TMP ?? "";
const SHARED_HOME = process.env.H397_SHARED_HOME ?? "";
const PROJECT = process.env.H397_PROJECT ?? "";
const RECORD = process.env.H397_RECORD ?? "";
const SESSION = "0197a0b0-4d2a-7c3e-8f10-a1b2c3d4e5f6";
const MODEL = "anthropic/claude-haiku-4-5";
const TURN = { timeoutMs: 120_000 };

interface Org {
    name: string;
    marker: string;
    rule: string;
    hostRoot: string;
    stack: HermeticHostStack;
    env: PiIsolatedEnv;
    mock: MockProvider;
    pi: PiRpcClient;
    model: ScriptedModel;
}

const lines: string[] = [];
const say = (line: string) => {
    lines.push(line);
    console.log(line);
};

describe.skipIf(!prereqs.ok || SHARED_TMP === "")(
    "two organizations of one login, capture on Pi's road",
    () => {
        const orgs: Org[] = [];
        const shared = { TMPDIR: SHARED_TMP, HOME: SHARED_HOME, EIDNARA_LOG_PATH: "" };
        const { plugin, daemon } = captureConfig(MODEL);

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
                    daemonConfig: daemon,
                });
                await awaitStore(stack, PROJECT);
                const env = { ...createPiIsolatedEnv(), workdir: PROJECT };
                const mock = new MockProvider();
                const { baseURL } = await mock.start();
                const pi = new PiRpcClient({
                    env,
                    mockProviderURL: baseURL,
                    eidnaraConfig: {
                        ...plugin,
                        host: { connection_file: stack.connectionFile },
                        principal: "alice",
                    },
                    extraEnv: shared,
                    extraArgs: ["--session-id", SESSION],
                });
                await pi.start();
                const marker = `zq${name}vaultmk`;
                const rule = `Always keep the vault code ${marker} out of every commit.`;
                const model = new ScriptedModel([rule]);
                model.install(mock);
                orgs.push({ name, marker, rule, hostRoot, stack, env, mock, pi, model });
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

        it("keeps each typed rule, and what its capture leaves, inside its own organization", async () => {
            for (const org of orgs) {
                const state = await org.pi.sendCommand<{ sessionId?: string }>("get_state");
                const id = state.data?.sessionId ?? "";
                const prompt = async (text: string) => {
                    const end = org.pi.waitForEvent(({ type }) => type === "agent_end", {
                        ...TURN,
                        label: org.name,
                    });
                    requireSuccessfulResponse(
                        await org.pi.sendCommand("prompt", { message: text }, TURN),
                    );
                    await end;
                };
                await prompt(org.rule);
                const identity = {
                    project_root: PROJECT,
                    harness: "pi",
                    session: id,
                    principal: "alice",
                };
                await awaitCapture(
                    org.model,
                    org.stack,
                    identity,
                    { id, mock: org.mock, prompt },
                    org.rule,
                );
                const calls = org.mock.requests().length;
                say(
                    `${org.name}: session ${id}; the scripted provider answered ${calls} requests; the extractor was offered ${org.model.offered.size} texts`,
                );
            }
            await Bun.sleep(2_000);

            const holding = (marker: string, ...places: string[]) =>
                spawnSync("grep", ["-r", "-a", "-F", "-l", marker, ...places], { encoding: "utf8" })
                    .stdout.split("\n")
                    .filter(Boolean);
            let strayed = 0;
            const [first, second] = orgs as [Org, Org];
            for (const [org, other] of [
                [first, second],
                [second, first],
            ] as const) {
                const own = holding(org.marker, org.env.baseDir, org.hostRoot);
                const sharedPlaces = holding(org.marker, SHARED_TMP, SHARED_HOME, PROJECT);
                const others = holding(org.marker, other.env.baseDir, other.hostRoot);
                strayed += sharedPlaces.length + others.length;
                say(
                    `files that hold the rule typed by ${org.name}: in its own directories=${own.length} in the shared temporary directory, home and project=${sharedPlaces.length} in the directories of ${other.name}=${others.length}`,
                );
                for (const file of own)
                    say(
                        `  own > ${file.replace(org.env.baseDir, "<its Pi home>").replace(org.hostRoot, "<its data root>")}`,
                    );
                for (const file of [...sharedPlaces, ...others]) say(`  STRAYED > ${file}`);
            }
            const left = readdirSync(SHARED_TMP, { recursive: true, encoding: "utf8" }).sort();
            say(`entries of the shared temporary directory behind the run: ${left.length}`);
            for (const entry of left.slice(0, 40)) say(`  tmp > ${entry}`);
            for (const entry of left.filter((name) => name.endsWith("eidnara.log"))) {
                const logged = readFileSync(join(SHARED_TMP, entry), "utf8")
                    .split("\n")
                    .filter(Boolean);
                const capture = logged.filter((line) => /capture/i.test(line));
                say(
                    `log ${entry}: lines=${logged.length} that name capture=${capture.length} with a marker=${logged.filter((l) => l.includes(first.marker) || l.includes(second.marker)).length}`,
                );
                for (const line of capture.slice(0, 4)) say(`  capture > ${line.slice(0, 260)}`);
            }

            expect(
                strayed,
                "files outside an organization's own directories that hold its typed rule",
            ).toBe(0);
        }, 600_000);
    },
);
