/** `eval:compare`: one comparison of memory means, from its arguments to a run's whole directory. */
import { spawnSync } from "node:child_process";
import { constants, copyFileSync, existsSync, readFileSync, realpathSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { checkPlatform } from "@eidnara/opencode/shared/host-lifecycle/bootstrap";
import * as driver from "../src/ab-eval/compare";
import { providerUpstream, type Upstream } from "../src/ab-eval/gateway";
import { type HarnessFile, readHarness, readInputs } from "../src/ab-eval/harness-file";
import { runIsolation, type Starter } from "../src/ab-eval/isolation-run";
import { nodeRoot, opencodeBinary, runsEidnara, sandboxAvailable } from "../src/ab-eval/sandbox";
import * as usage from "../src/ab-eval/usage";
import { readWorkflow } from "../src/ab-eval/workflow";
import * as runtime from "../src/bedrock-peer/harness-runtime";
import { EVAL_RUNNER, isExecutableFile } from "../src/rust-runner/daemon-examples";
import { buildDaemonExample } from "../src/rust-runner/hermetic-host";
import { buildBundles, checkHost } from "./eval-ab";

/** What stands in the place of the provider, of the driver, of each process and of this host. A test gives its own. */
export interface Given {
    upstream?: Upstream;
    live?: typeof driver.compare;
    start?: Starter;
    runner?: () => Promise<string>;
    repo?: string;
    isSandboxed?: () => boolean;
    platform?: typeof checkPlatform;
}

type Name = keyof typeof usage.COMPARE_FLAGS;

/** What `argv` asks for. A path is resolved against the caller's directory. */
export function parseCompareArgs(argv: readonly string[]) {
    const names = Object.keys(usage.COMPARE_FLAGS) as Name[];
    const taken = names.map((name) => [name, { type: "string", multiple: true }] as const);
    const options = { ...Object.fromEntries(taken), plan: { type: "boolean" } } as const;
    const { values, positionals } = parseArgs({
        ...{ args: [...argv], options, strict: false, allowPositionals: true },
    });
    const unknown = Object.keys(values).filter((name) => !(name in options));
    const unexpected = [...unknown.map((name) => `--${name}`), ...positionals];
    if (unexpected.length > 0) throw new Error(`unexpected arguments: ${unexpected.join(", ")}`);
    const get = (name: Name): string => {
        const [value = usage.COMPARE_FLAGS[name].fallback, ...more] = [values[name] ?? []].flat();
        if (more.length > 0) throw new Error(`--${name} given twice`);
        if (typeof value !== "string" || value.startsWith("--"))
            throw new Error(`--${name} needs a value`);
        return value;
    };
    for (const name of ["harnesses", "workflow", "inputs", "labels", "out"] as const)
        if (!get(name)) throw new Error(`--${name} has to be given`);
    const path = (name: Name) => get(name) && resolve(get(name));
    const kind = driver.KINDS.find((word) => word === get("kind"));
    if (get("kind") && !kind)
        throw new Error(
            `--kind ${JSON.stringify(get("kind"))}; accepted: ${driver.KINDS.join(", ")}`,
        );
    for (const [one, other] of [
        ["host-revision", "contract-version"],
        ["release-fixture", "release-pi-plugin"],
    ] as const)
        if (!get(one) !== !get(other)) throw new Error(`--${one} and --${other} go together`);
    const version = get("contract-version");
    if (!/^\d{0,15}$/.test(version)) throw new Error("--contract-version must be a whole number");
    return {
        plan: values.plan === true,
        harnesses: get("harnesses")
            .split(",")
            .map((path) => resolve(path)),
        workflow: path("workflow"),
        inputs: path("inputs"),
        labels: path("labels"),
        out: path("out"),
        // The driver refuses a name that is no means.
        means: get("means").split(",") as driver.Means[],
        thresholds: path("thresholds"),
        kind,
        payloadManifest: path("payload-manifest"),
        bound: version
            ? { host_revision: get("host-revision"), contract_version: Number(version) }
            : {},
        releaseFixture: path("release-fixture"),
        releasePiPlugin: path("release-pi-plugin"),
        fixtureBin: path("fixture-bin"),
    };
}

type Asked = ReturnType<typeof parseCompareArgs>;

const git = (repo: string, ...words: string[]) =>
    spawnSync("git", ["-C", repo, ...words], { encoding: "utf8" });

function checkoutOf(repo: string): { commit: string; clean: boolean } {
    const head = git(repo, "rev-parse", "HEAD");
    const changes = git(repo, "status", "--porcelain", "--untracked-files=normal");
    if (head.status !== 0 || changes.status !== 0)
        throw new Error(`${repo} is not read as a checkout: ${head.stderr}${changes.stderr}`);
    return { commit: head.stdout.trim(), clean: changes.stdout === "" };
}

/** Throws where the run that `asked` states would be none of record. */
function checkRecord(asked: Asked, files: HarnessFile[], isClean: boolean, given: Given): void {
    const { repo = REPO_ROOT, isSandboxed = sandboxAvailable } = given;
    const refuse = (lack: string): never => {
        throw new Error(`a run of record needs ${lack}. Nothing was started.`);
    };
    if (!isSandboxed())
        refuse("the sandbox (passwordless `sudo` that can create mount and PID namespaces)");
    if (!asked.payloadManifest)
        refuse(
            "`--payload-manifest`, the path of a built payload's manifest, for the production search route",
        );
    if (!isClean) refuse("a clean checkout; `git status` shows changes");
    for (const [i, path] of asked.harnesses.entries()) {
        if (git(repo, "ls-files", "--error-unmatch", "--", realpathSync(path)).status !== 0)
            refuse(`a clean checkout; ${path} is not tracked`);
        const { driver, version } = files[i] as HarnessFile;
        // An arm of the driver `command` asks its program for the release itself.
        if (driver === "command") continue;
        const pinned = runtime.pinnedVersion(driver === "pi-rpc" ? "pi" : "opencode");
        if (version !== pinned)
            refuse(
                `harness files of the pinned releases; ${path} states ${version} and the pinned release is ${pinned}`,
            );
    }
}

/** The files that a harness runs from, each by a name for the manifest. */
function programsOf({ name, driver, command }: HarnessFile): [string, string][] {
    if (driver === "opencode-serve") return [[name, opencodeBinary()]];
    if (driver === "pi-rpc") {
        const cli = runtime.piClosureEntrypoint(runtime.ensurePiInstall());
        return Object.entries({ [name]: cli, node: join(nodeRoot(), "bin/node") });
    }
    const { executable = "" } = command ?? {};
    return [[name, Bun.which(executable) ?? executable]];
}

const REPO_ROOT = resolve(import.meta.dir, "../../..");

const started: Starter = ({ argv: [command = "", ...args], env, cwd = REPO_ROOT }) => {
    const { status, error } = spawnSync(command, args, {
        cwd,
        env: { ...process.env, ...env },
        stdio: "inherit",
    });
    if (error) throw error;
    return status ?? 1;
};

/** Runs the standing older-store test over an earlier release, and returns a line where it failed. */
function runOlderStore({ out, releaseFixture, releasePiPlugin }: Asked, start: Starter): string[] {
    if (!releaseFixture) return [];
    const result = `--reporter-outfile=${join(out, "older-store.xml")}`;
    const file = "tests/standing-rules-older-store.test.ts";
    const status = start({
        argv: [process.execPath, "test", file, "--reporter=junit", result],
        env: {
            EIDNARA_E2E_RELEASE_FIXTURE: releaseFixture,
            EIDNARA_E2E_RELEASE_PI_PLUGIN: releasePiPlugin,
            EIDNARA_E2E_REQUIRE_RELEASE: "1",
        },
        cwd: resolve(import.meta.dir, ".."),
    });
    return status === 0 ? [] : [`the older-store test ended with ${status}`];
}

/** Runs the command for `argv` and returns its exit status. What ends it ahead of its last step is one line. */
export async function main(argv: readonly string[], given: Given = {}): Promise<number> {
    if (usage.answersHelp(argv, usage.COMPARE_USAGE)) return 0;
    try {
        return await run(parseCompareArgs(argv), given);
    } catch (error) {
        const cause = String((error as Error).message || error).trim();
        console.error(`eval:compare: ${cause.replace(/\s+/g, " ")}`);
        return 1;
    }
}

async function run(asked: Asked, given: Given): Promise<number> {
    const { kind, out, payloadManifest, fixtureBin, means } = asked;
    const { repo = REPO_ROOT, start = started, live = driver.compare } = given;
    const harnesses = asked.harnesses.map(readHarness);
    const workflow = readWorkflow(readFileSync(asked.workflow, "utf8"));
    const inputs = readInputs(asked.inputs);
    if (asked.plan) {
        console.log(usage.comparePlan({ workflow, harnesses, means }));
        return 0;
    }
    const platform = (given.platform ?? checkPlatform)();
    if (!platform.ok)
        throw new Error(
            `this host is not Linux x64 gnu (${platform.detail}). Nothing was started.`,
        );
    const checkout = checkoutOf(repo);
    if (kind) checkRecord(asked, harnesses, checkout.clean, given);
    const { labels, thresholds, releaseFixture, releasePiPlugin } = asked;
    for (const path of [labels, thresholds, payloadManifest, releaseFixture, releasePiPlugin])
        if (path && !existsSync(path)) throw new Error(`${path} is absent`);
    // The manifest states the fixture as the run's build, also where no arm starts it.
    if (!isExecutableFile(fixtureBin))
        throw new Error(`${fixtureBin} is not an executable file; \`${usage.FIXTURE_BUILD}\``);
    const specs = harnesses.flatMap((harness) =>
        driver.meansOf(asked, harness).map((kind) => driver.armOf(harness, kind, harness.name)),
    );
    checkHost(specs, fixtureBin);
    const runner = await (given.runner ?? (() => buildDaemonExample(EVAL_RUNNER)))();
    if (specs.some(runsEidnara)) buildBundles();
    const binaries = Object.entries({
        direct_host_fixture: fixtureBin,
        eval_runner: runner,
        ...Object.fromEntries(harnesses.flatMap(programsOf)),
        ...(releaseFixture && { release_direct_host_fixture: releaseFixture }),
    });
    const reports = await live({
        ...{ workflow, harnesses, means, inputs, fixtureBin },
        upstream: given.upstream ?? providerUpstream(),
        dir: out,
        sandbox: kind !== undefined,
        productionSearchManifest: payloadManifest || undefined,
        stated: {
            kind,
            started_at: new Date().toISOString(),
            binaries: binaries.map(([name, path]) => ({ name, digest: driver.binaryDigest(path) })),
            ...asked.bound,
            checkout,
        },
    });
    const registry = join(repo, "crates/eval-core/fault-cases.tsv");
    copyFileSync(registry, join(out, "fault-cases.tsv"), constants.COPYFILE_EXCL);
    const ends = reports.map(({ harness, age, means, unanswered, failures, stored }) => ({
        ...{ arm: `${harness}-${age}-${means}`, unanswered, stored },
        probes: workflow.tasks.length,
        reasons: `: ${failures.join("; ")}`,
    }));
    const lacks = [
        ...usage.endLines(ends),
        ...runIsolation(out, start),
        ...runOlderStore(asked, start),
    ];
    const [scores, report] = [join(out, "scores.json"), join(out, "report")];
    const bounds = thresholds ? ["--thresholds", thresholds] : [];
    const scored = ["--run", join(out, "records"), "--labels", labels, ...bounds];
    const status =
        start({ argv: [runner, "compare-score", ...scored, "--out", scores] }) ||
        start({
            argv: [runner, "compare-report", "--run", out, "--scores", scores, "--out", report],
        });
    // The report's step has said why on its own line.
    if (status === 0 && kind && !existsSync(join(report, "gate.json")))
        lacks.push("the run has no gate object");
    for (const line of lacks) console.log(line);
    return status || Number(lacks.length > 0);
}

if (import.meta.main) process.exitCode = await main(process.argv.slice(2));
