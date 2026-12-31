/**
 * Research test of the outside seat h397 (explore, system; statement O2.3): the product's own model work on OpenCode's
 * road. Two organizations of one login, each with an OpenCode server, a data home with its daemon, a configuration
 * home and a cache home of its own, in one project directory under one principal, with memory capture on and the
 * repository's scripted extractor. What they share is what the harness leaves to a login: the home directory and the
 * temporary directory. The test looks for each typed rule in every file outside its own organization's directories.
 *
 * Run from packages/e2e-tests with H397_PROJECT set to a directory that stands, with OpenCode 1.19.6 on the PATH.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import {
    existsSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    realpathSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { createIsolatedEnv, type IsolatedEnv, MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { type HarnessHost, RustTestHarness } from "../src/rust-harness";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { git } from "../src/source-corpus/materialize";
import { awaitCapture, captureConfig, ScriptedModel } from "../src/statement-roads";

const PROJECT = process.env.H397_PROJECT ?? "";
const RECORD = process.env.H397_RECORD ?? "";
const MODEL_REF = `mock-anthropic/${MOCK_MODEL_ID}`;

interface Org {
    name: string;
    marker: string;
    rule: string;
    env: IsolatedEnv;
    base: string;
    stack: HermeticHostStack;
    server: RustTestHarness<HarnessHost>;
    model: ScriptedModel;
}

const lines: string[] = [];
const say = (line: string) => {
    lines.push(line);
    console.log(line);
};

describe.skipIf(!rustPrereqs.ok || PROJECT === "")(
    "two organizations of one login, capture on OpenCode's road",
    () => {
        const orgs: Org[] = [];
        const { plugin, daemon } = captureConfig(MODEL_REF);

        beforeAll(async () => {
            mkdirSync(PROJECT, { recursive: true });
            git(PROJECT, ["init", "-q"]);
            for (const name of ["acme", "globex"]) {
                const env = { ...createIsolatedEnv(), workdir: PROJECT };
                const base = noteFixtureRoot(dirname(env.dataDir));
                let stack: HermeticHostStack | undefined;
                const server = await RustTestHarness.createWithHost(
                    { env, eidnaraConfig: { ...plugin, principal: "alice" } },
                    async (isolated) => {
                        stack = await HermeticHostStack.start({
                            dataDir: isolated.dataDir,
                            fixtureBin: await buildDirectHostFixture(),
                            startTimeoutMs: 120_000,
                            daemonConfig: daemon,
                        });
                        return stack;
                    },
                );
                if (stack === undefined) throw new Error("no daemon was started");
                const marker = `zq${name}vaultmk`;
                const rule = `Always keep the vault code ${marker} out of every commit.`;
                const model = new ScriptedModel([rule]);
                model.install(server.mock);
                orgs.push({ name, marker, rule, env, base, stack, server, model });
            }
        }, 900_000);

        afterAll(async () => {
            for (const org of orgs) {
                await org.server.dispose().catch(() => undefined);
                await org.stack.stop().catch(() => undefined);
                removeFixtureRoot(org.base);
            }
            if (RECORD !== "") writeFileSync(RECORD, `${lines.join("\n")}\n`);
        });

        it("keeps each typed rule, and what its capture leaves, inside its own organization", async () => {
            for (const org of orgs) {
                const id = await org.server.createSession();
                const prompt = (text: string) => org.server.sendPrompt(id, text);
                await prompt(org.rule);
                const identity = {
                    project_root: PROJECT,
                    harness: "opencode",
                    session: id,
                    principal: "alice",
                };
                await awaitCapture(
                    org.model,
                    org.stack,
                    identity,
                    { id, mock: org.server.mock, prompt },
                    org.rule,
                );
                say(
                    `${org.name}: session ${id}; the scripted provider answered ${org.server.mock.requests().length} requests; the extractor was offered ${org.model.offered.size} texts`,
                );
            }
            await Bun.sleep(2_000);

            const holding = (marker: string, ...places: string[]) =>
                spawnSync("grep", ["-r", "-a", "-F", "-l", marker, ...places], { encoding: "utf8" })
                    .stdout.split("\n")
                    .filter(Boolean);
            const temp = realpathSync(tmpdir());
            const home = homedir();
            const bases = orgs.map((org) => org.base);
            let strayed = 0;
            const [first, second] = orgs as [Org, Org];
            for (const [org, other] of [
                [first, second],
                [second, first],
            ] as const) {
                const own = holding(org.marker, org.base);
                const elsewhere = holding(org.marker, temp, home, PROJECT).filter(
                    (file) => !bases.some((base) => file.startsWith(`${base}/`)),
                );
                const others = holding(org.marker, other.base);
                strayed += elsewhere.length + others.length;
                say(
                    `files that hold the rule typed by ${org.name}: in its own directories=${own.length} elsewhere in the temporary directory, the home and the project=${elsewhere.length} in the directories of ${other.name}=${others.length}`,
                );
                for (const file of own)
                    say(`  own > ${file.replace(org.base, "<its directories>")}`);
                for (const file of [...elsewhere, ...others]) say(`  STRAYED > ${file}`);
            }
            const left = readdirSync(temp, { encoding: "utf8" })
                .filter((entry) => !bases.some((base) => base === join(temp, entry)))
                .sort();
            say(
                `entries of the temporary directory beside the two organizations' own: ${left.join(", ")}`,
            );
            const homeEntries = spawnSync("find", [home, "-maxdepth", "4", "-newer", PROJECT], {
                encoding: "utf8",
            })
                .stdout.split("\n")
                .filter(Boolean)
                .map((entry) => entry.replace(home, "<home>"));
            say(
                `entries of the home directory that are newer than the project, to depth 4: ${homeEntries.length}`,
            );
            for (const entry of homeEntries.slice(0, 12)) say(`  home > ${entry}`);

            // The plugin's log, where the launch names no path for it: the repository's harness names one, and a
            // launch that leaves `EIDNARA_LOG_PATH` out writes below the temporary directory.
            const harnessDir = join(temp, `eidnara-${process.getuid?.() ?? 0}`, "opencode");
            const logs = existsSync(harnessDir)
                ? readdirSync(harnessDir, { recursive: true, encoding: "utf8" })
                      .filter((entry) => entry.endsWith("eidnara.log"))
                      .map((entry) => join(harnessDir, entry))
                : [];
            let mixed = 0;
            for (const log of logs) {
                const logged = readFileSync(log, "utf8").split("\n").filter(Boolean);
                const of = (org: Org) => logged.filter((line) => line.includes(org.base)).length;
                if (of(first) > 0 && of(second) > 0) mixed += 1;
                say(
                    `log ${log.replace(temp, "<tmp>")}: lines=${logged.length} bytes=${statSync(log).size} that name the directories of ${first.name}=${of(first)} of ${second.name}=${of(second)} with a marker=${logged.filter((l) => l.includes(first.marker) || l.includes(second.marker)).length}`,
                );
            }
            say(
                `logs below ${harnessDir.replace(temp, "<tmp>")}: ${logs.length}, of which with lines of both: ${mixed}`,
            );

            expect(
                strayed,
                "files outside an organization's own directories that hold its typed rule",
            ).toBe(0);
            expect(mixed, "logs that hold lines of both organizations").toBe(0);
        }, 900_000);
    },
);
