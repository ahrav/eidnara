/** `eval:compare`: one comparison of memory means, from its arguments to a run's whole directory. */
import { spawnSync } from "node:child_process";
import {
    accessSync,
    constants,
    copyFileSync,
    existsSync,
    readFileSync,
    realpathSync,
    renameSync,
    statSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { isDeepStrictEqual, parseArgs } from "node:util";
import { checkPlatform } from "@eidnara/opencode/shared/host-lifecycle/bootstrap";
import * as driver from "../src/ab-eval/compare";
import { providerUpstream, type Upstream } from "../src/ab-eval/gateway";
import * as files from "../src/ab-eval/harness-file";
import { runIsolation, type Starter } from "../src/ab-eval/isolation-run";
import * as registration from "../src/ab-eval/registration";
import { isUsedRunDir } from "../src/ab-eval/run-dir";
import * as sandbox from "../src/ab-eval/sandbox";
import * as usage from "../src/ab-eval/usage";
import { readWorkflow } from "../src/ab-eval/workflow";
import { realDirectory } from "../src/atomic-publish";
import * as runtime from "../src/bedrock-peer/harness-runtime";
import * as examples from "../src/rust-runner/daemon-examples";
import { buildDaemonExample } from "../src/rust-runner/hermetic-host";
import { missingPayloadFiles } from "../src/rust-runner/payload-host";
import { buildBundles, checkHost } from "./eval-ab";

/** What stands in the place of the provider, of the driver, of each process and of this host. A test gives its own. */
export interface Given {
    upstream?: Upstream;
    live?: typeof driver.compare;
    start?: Starter;
    build?: () => void;
    runner?: () => Promise<string>;
    repo?: string;
    isSandboxed?: () => boolean;
    platform?: typeof checkPlatform;
}

type Name = keyof typeof usage.COMPARE_FLAGS;

function fail(cause: string): never {
    throw new Error(cause);
}

/** What `argv` asks for. A path is resolved against the caller's directory. */
function parseCompareArgs(argv: readonly string[]) {
    const names = Object.keys(usage.COMPARE_FLAGS) as Name[];
    const taken = names.map((name) => [name, { type: "string", multiple: true }] as const);
    const options = { ...Object.fromEntries(taken), plan: { type: "boolean" } } as const;
    const args = [...argv];
    const how = { strict: false, allowPositionals: true } as const;
    const { values, positionals } = parseArgs({ args, options, ...how });
    const unknown = Object.keys(values).filter((name) => !Object.hasOwn(options, name));
    const unexpected = [...unknown.map((name) => `--${name}`), ...positionals];
    // A value of `--plan` would else read as a run that was asked for.
    if (typeof values.plan === "string") unexpected.push(`--plan=${values.plan}`);
    if (unexpected.length > 0) fail(`unexpected arguments: ${unexpected.join(", ")}`);
    const get = (name: Name): string => {
        const [value = usage.COMPARE_FLAGS[name].fallback, ...more] = [values[name] ?? []].flat();
        if (more.length > 0) fail(`--${name} given twice`);
        if (typeof value !== "string" || value.startsWith("--") || (name in values && !value))
            fail(`--${name} needs a value`);
        return value;
    };
    for (const name of names)
        if ("isNeeded" in usage.COMPARE_FLAGS[name] && !get(name))
            fail(`--${name} has to be given`);
    const path = (name: Name) => get(name) && resolve(get(name));
    const oneOf = <Word extends string>(name: Name, words: readonly Word[], value: string) =>
        words.find((word) => word === value) ??
        fail(`--${name} ${JSON.stringify(value)}; accepted: ${words.join(", ")}`);
    for (const [one, other] of [
        ["host-revision", "contract-version"],
        ["release-fixture", "release-pi-plugin"],
    ] as const)
        if (!get(one) !== !get(other)) fail(`--${one} and --${other} go together`);
    const version = get("contract-version");
    if (!/^\d{0,15}$/.test(version)) fail("--contract-version must be a whole number");
    return {
        plan: values.plan === true,
        harnesses: get("harnesses")
            .split(",")
            .map((path) => resolve(path)),
        workflow: path("workflow"),
        inputs: path("inputs"),
        labels: path("labels"),
        // A link that changes during the run leads the driver, the steps and the sandbox to one place all the same.
        out: realDirectory(path("out")),
        means: get("means")
            .split(",")
            .map((word) => oneOf("means", files.MEANS, word)),
        thresholds: path("thresholds"),
        kind: get("kind") ? oneOf("kind", driver.KINDS, get("kind")) : undefined,
        opening: path("opening"),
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

/** What `parse` makes of the file at `path`, which a refusal names. */
function readAs<T>(path: string, parse: (text: string) => T): T {
    try {
        return parse(readFileSync(path, "utf8"));
    } catch (error) {
        return fail(`${path}: ${(error as Error).message}`);
    }
}

/** Git over `repo`, whatever repository the caller's environment names. */
function git(repo: string, ...words: string[]) {
    const own = Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_"));
    const env = Object.fromEntries(own);
    return spawnSync("git", ["-C", repo, ...words], { encoding: "utf8", env });
}

function checkoutOf(repo: string): { commit: string; clean: boolean } {
    const head = git(repo, "rev-parse", "HEAD");
    const changes = git(repo, "status", "--porcelain", "--untracked-files=normal");
    if (head.status !== 0 || changes.status !== 0)
        fail(`${repo} is not read as a checkout: ${head.stderr}${changes.stderr}`);
    return { commit: head.stdout.trim(), clean: changes.stdout === "" };
}

const refuse = (lack: string) => fail(`a run of record needs ${lack}. Nothing was started.`);

/** Throws where the run that `asked` states would be none of record. No tool of a harness is looked for. */
function checkRecord(asked: Asked, harnesses: files.HarnessFile[], isClean: boolean, given: Given) {
    const { repo = REPO_ROOT, isSandboxed = sandbox.sandboxAvailable } = given;
    if (!isSandboxed())
        refuse("the sandbox (passwordless `sudo` that can create mount and PID namespaces)");
    if (!asked.payloadManifest)
        refuse(
            "`--payload-manifest`, the path of a built payload's manifest, for the production search route",
        );
    if (!isClean) refuse("a clean checkout; `git status` shows changes");
    for (const [i, path] of asked.harnesses.entries()) {
        const find = ["--literal-pathspecs", "ls-files", "--error-unmatch", realpathSync(path)];
        if (git(repo, ...find).status !== 0) refuse(`a clean checkout; ${path} is not tracked`);
        const { driver: way, version } = harnesses[i] as files.HarnessFile;
        // An arm of the driver `command` asks its program for the release itself.
        if (way === "command") continue;
        const pinned = runtime.pinnedVersion(way === "pi-rpc" ? "pi" : "opencode");
        if (version !== pinned)
            refuse(
                `harness files of the pinned releases; ${path} states ${version} and the pinned release is ${pinned}`,
            );
    }
    if (!sandbox.isHidden(asked.out, []))
        refuse("--out below `/tmp` or the home directory, where the sandbox hides earlier runs");
}

/** The files of a run that its checkout's registration fixed, or that the run's scores are read under. */
const FIXED_FILES = ["labels", "thresholds", "workflow", "registration"];

/**
 * Throws where the files of a run of record do not open the registration that its checkout tracks: the thresholds
 * of every such run, and under `held_out` each harness file, the workflow and the labels. Under `development` it
 * throws where a harness file or the workflow is the one held out. Returns the registration's path.
 */
function checkRegistered(asked: Asked, repo: string): string {
    const { kind, thresholds, opening } = asked;
    if (!thresholds) refuse("`--thresholds`, which its registration fixed ahead of it");
    if (!opening) refuse("`--opening`, the opening of its checkout's registration");
    const path = join(repo, registration.REGISTRATION_PATH);
    // The commit that the manifest names holds the registration, also where `git status` is told to pass over its file.
    const committed = git(repo, "show", `HEAD:${registration.REGISTRATION_PATH}`);
    if (committed.status !== 0)
        refuse(`a registration that its checkout's commit holds; ${path} is none`);
    if (!existsSync(path) || readFileSync(path, "utf8") !== committed.stdout)
        refuse(`the registration as its checkout's commit holds it; ${path} is another`);
    const held = readAs(path, registration.parseRegistration);
    const { salt } = readAs(opening, registration.parseOpening);
    const opens = (file: string, part: registration.Part) =>
        registration.opened(held, salt, file).includes(part);
    if (!opens(thresholds, "thresholds"))
        refuse(`the thresholds of its registration; ${thresholds} does not open it`);
    const pair: [registration.Part, string][] = [
        ...asked.harnesses.map((file): [registration.Part, string] => ["harness", file]),
        ["workflow", asked.workflow],
        ["labels", asked.labels],
    ];
    for (const [part, file] of pair) {
        if (kind === "held_out" && !opens(file, part))
            refuse(`the held-out ${part} of its registration; ${file} does not open it`);
        if (kind !== "held_out" && part !== "labels" && opens(file, part))
            refuse(
                `a ${part} that its registration does not hold out; ${file} is the held-out one, which runs under \`--kind held_out\` alone`,
            );
    }
    return path;
}

/** Throws where an arm of a run of record could read what states the tasks or their answers. */
function checkHidden(asked: Asked, harnesses: files.HarnessFile[]) {
    const keep = driver.keepOf({ harnesses, means: asked.means });
    for (const path of [asked.workflow, asked.labels, asked.thresholds, asked.opening])
        if (path && !sandbox.isHidden(path, keep))
            refuse(
                `${path} in a place that the sandbox hides (\`/tmp\` or the home directory, and outside the checkout)`,
            );
}

/** The files that a harness runs from, each by a name for the manifest. */
function programsOf({ name, driver, command }: files.HarnessFile): [string, string][] {
    if (driver === "opencode-serve") return [[name, sandbox.opencodeBinary()]];
    if (driver === "pi-rpc") {
        const cli = runtime.piClosureEntrypoint(runtime.piInstallRoot());
        return [
            [name, cli],
            ["node", join(sandbox.nodeRoot(), "bin/node")],
        ];
    }
    return command ? [[name, files.programOf(command)]] : [];
}

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const PAYLOAD_MANIFEST_SCHEMA = "eidnara.payload-manifest/v1";

/** The scripts of both plugins' bundles in the checkout `repo`, at any depth, each by its path there. Git ignores them. */
const bundlesOf = (repo: string) =>
    [...new Bun.Glob("packages/{pi,opencode}-plugin/dist/**/*.js").scanSync(repo)].sort();

const started: Starter = ({ argv: [command = "", ...args], env, cwd = REPO_ROOT }) => {
    const { status, error } = spawnSync(command, args, {
        cwd,
        env: { ...process.env, ...env },
        stdio: "inherit",
    });
    if (error) console.error(`eval:compare: ${error.message}`);
    return status ?? 1;
};

/** Runs the standing older-store test over an earlier release, and returns a line where it failed. */
function runOlderStore(asked: Asked, start: Starter): string[] {
    const { out, releaseFixture, releasePiPlugin, fixtureBin } = asked;
    if (!releaseFixture) return [];
    const result = `--reporter-outfile=${join(out, "older-store.xml")}`;
    const file = "tests/standing-rules-older-store.test.ts";
    const status = start({
        argv: [process.execPath, "test", file, "--reporter=junit", result],
        env: {
            EIDNARA_E2E_RELEASE_FIXTURE: releaseFixture,
            EIDNARA_E2E_RELEASE_PI_PLUGIN: releasePiPlugin,
            EIDNARA_E2E_REQUIRE_RELEASE: "1",
            EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN: fixtureBin,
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
    const { kind, out, payloadManifest, fixtureBin, means, releaseFixture } = asked;
    const { repo = REPO_ROOT, start = started, live = driver.compare } = given;
    const harnesses = asked.harnesses.map((path) => readAs(path, files.parseHarness));
    const workflow = readAs(asked.workflow, readWorkflow);
    const inputs = readAs(asked.inputs, files.parseInputs);
    if (asked.plan) {
        console.log(usage.comparePlan({ workflow, harnesses, means }));
        return 0;
    }
    const platform = (given.platform ?? checkPlatform)();
    if (!platform.ok)
        fail(`this host is not Linux x64 gnu (${platform.detail}). Nothing was started.`);
    const built = asked.releasePiPlugin && join(asked.releasePiPlugin, "dist/index.js");
    for (const path of [asked.labels, asked.thresholds, built])
        if (path && !existsSync(path)) fail(`${path} is absent`);
    // The scorer reads the files that are checked here, also where a link to one changes during the run. It opens them
    // behind the last arm and this command never does, so each has to be a file that can be read.
    const [labels = "", thresholds] = [asked.labels, asked.thresholds].map((path) => {
        if (path && !statSync(path).isFile()) fail(`${path} is no file`);
        if (path) accessSync(path, constants.R_OK);
        return path && realpathSync(path);
    });
    const checkout = checkoutOf(repo);
    if (isUsedRunDir(out))
        fail(`${out} already holds entries from an earlier run; pass a fresh --out`);
    // The driver makes `--out` behind the builds, in the first directory above it that stands. A link on the way that
    // leads nowhere stands for no test here, so the driver is the first to stop at it.
    let stands = out;
    while (!existsSync(stands)) stands = dirname(stands);
    accessSync(`${stands}/.`, constants.W_OK | constants.X_OK);
    if (kind) checkRecord(asked, harnesses, checkout.clean, given);
    // The manifest states the fixture as the run's build, also where no arm starts it.
    if (!examples.isExecutableFile(fixtureBin))
        fail(`${fixtureBin} is not an executable file; \`${usage.FIXTURE_BUILD}\``);
    if (releaseFixture && !examples.isExecutableFile(releaseFixture))
        fail(`${releaseFixture} is not an executable file`);
    const prebuilt = examples.prebuiltOverride(process.env, examples.EVAL_RUNNER);
    if (prebuilt.kind === "invalid")
        fail(examples.invalidOverrideMessage(examples.EVAL_RUNNER, prebuilt.path));
    const specs = driver.specsOf({ harnesses, means });
    checkHost(specs, fixtureBin);
    if (kind) checkHidden(asked, harnesses);
    if (payloadManifest) {
        const { schema } = readAs(payloadManifest, JSON.parse);
        if (schema !== PAYLOAD_MANIFEST_SCHEMA || missingPayloadFiles(dirname(payloadManifest))[0])
            fail(`${payloadManifest} is no payload manifest`);
    }
    const comparison: driver.Comparison = {
        workflow,
        harnesses,
        means,
        inputs,
        fixtureBin,
        upstream: given.upstream ?? providerUpstream(),
        dir: out,
        sandbox: kind !== undefined,
        productionSearchManifest: payloadManifest || undefined,
    };
    driver.taken(comparison);
    // The scorer reads the labels and the thresholds at these paths, so the registration is opened by them.
    const registered =
        kind && checkRegistered({ ...asked, labels, thresholds: thresholds ?? "" }, repo);
    const named = Object.entries({
        direct_host_fixture: fixtureBin,
        eval_runner: prebuilt.kind === "file" ? prebuilt.path : "the build below",
        bun: process.execPath,
        payload_manifest: payloadManifest,
        release_direct_host_fixture: releaseFixture,
    }).filter(([, path]) => path);
    named.unshift(...harnesses.flatMap(programsOf));
    // What the registration fixed and what the scores are read under is stated and held as each binary is. These
    // stand ahead of the binaries: a small read behind the large ones frees their buffers inside the step.
    if (registered)
        named.unshift(
            ...Object.entries({ labels, thresholds: thresholds ?? "", workflow: asked.workflow }),
            ["registration", registered],
        );
    const binaries = new Map(named);
    const taken = named.find(([name, path]) => binaries.get(name) !== path);
    if (taken) fail(`two binaries of the run are named ${taken[0]}`);
    // Each is hashed behind the builds. What the build and the install of Pi make is not there yet.
    for (const [, path] of named) if (existsSync(path)) accessSync(path, constants.R_OK);
    // These are asked ahead of the install, which can still refuse its cache, and of each build: the arguments, the
    // files that they name, the checkout, the tools of each harness that runs, each program of the run for the right to
    // read, a standing directory above `--out` that takes a directory, an earlier release's `dist/index.js`, and the
    // labels and the thresholds as files that can be read. These are told later, with nothing wrong in a record: an
    // `--out` at or below a link that leads nowhere, or in a place that takes no directory after all; a host without
    // `cargo-nextest`, which the isolation target starts; what the older-store test needs beyond the toolchains of the
    // harnesses that run, which is npm, both pinned toolchains and the shared-memory addon (`detectRustModePrereqs`),
    // which `checkHost` asks for only where an arm runs Eidnara; and labels or thresholds that the scorer refuses for
    // what they hold. A trial on the run's host shows each of them ahead of a run of record.
    if (specs.some(sandbox.launchesNode)) runtime.ensurePiInstall();
    // Its override can be a path of the caller's directory, and each step starts in the checkout.
    const runner = resolve(
        await (given.runner ?? (() => buildDaemonExample(examples.EVAL_RUNNER)))(),
    );
    binaries.set("eval_runner", runner);
    // OpenCode's configuration names the bundle with each means, and the older-store test loads the Pi extension. An
    // arm loads a bundle from where the build left it, so a later build under the run has to show as a changed binary.
    if (releaseFixture || specs.some(({ harness }) => harness !== "command")) {
        (given.build ?? buildBundles)();
        for (const file of bundlesOf(repo)) binaries.set(file, join(repo, file));
    }
    const digests = () =>
        [...binaries].map(([name, path]) => ({ name, digest: driver.binaryDigest(path) }));
    const stated = digests();
    const reports = await live({
        ...comparison,
        stated: {
            kind,
            started_at: new Date().toISOString(),
            binaries: stated,
            ...asked.bound,
            checkout,
        },
    });
    const registry = join(repo, "crates/eval-core/fault-cases.tsv");
    copyFileSync(registry, join(out, "fault-cases.tsv"), constants.COPYFILE_EXCL);
    const lacks = usage.endLines(
        reports.map((report) => ({
            ...report,
            arm: `${report.harness}-${report.age}-${report.means}`,
            probes: workflow.tasks.length,
        })),
    );
    lacks.push(...runIsolation(out, start), ...runOlderStore(asked, start));
    // A trial may keep its directory in the checkout, which then differs by that alone.
    let changed = "";
    // A file that is gone has no digest, and a trial reads none again.
    const read = ([name, path]: [string, string]) =>
        existsSync(path) && { name, digest: driver.binaryDigest(path) };
    const now = kind ? [...binaries].map(read) : [];
    const moved = stated.find((at, place) => !isDeepStrictEqual(now[place], at))?.name;
    if (kind && moved) changed = FIXED_FILES.includes(moved) ? `the ${moved}` : "a binary";
    if (kind && !isDeepStrictEqual(checkoutOf(repo), checkout)) changed = "the checkout";
    if (changed) {
        lacks.push(`${changed} changed while the run was made`);
        // Without the isolation target's records neither this report nor a later one gives the directory a gate object.
        renameSync(join(out, "isolation"), join(out, "isolation-of-a-changed-checkout"));
    }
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

// A client that the deadline left behind would hold the process open.
if (import.meta.main) process.exit(await main(process.argv.slice(2)));
