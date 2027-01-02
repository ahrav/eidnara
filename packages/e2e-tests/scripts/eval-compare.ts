/** `eval:compare`: one comparison of memory means, from its arguments to a run's whole directory. */
import { spawnSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import {
    accessSync,
    constants,
    copyFileSync,
    existsSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { isDeepStrictEqual, parseArgs } from "node:util";
import { checkPlatform } from "@eidnara/opencode/shared/host-lifecycle/bootstrap";
import * as driver from "../src/ab-eval/compare";
import { providerUpstream, type Upstream } from "../src/ab-eval/gateway";
import * as files from "../src/ab-eval/harness-file";
import { runIsolation, type Starter } from "../src/ab-eval/isolation-run";
import { isUsedRunDir } from "../src/ab-eval/run-dir";
import * as sandbox from "../src/ab-eval/sandbox";
import { addEnd, addStart, type JournalStart, startsIn } from "../src/ab-eval/starts";
import * as usage from "../src/ab-eval/usage";
import { readWorkflow } from "../src/ab-eval/workflow";
import { publishJsonAtomically, realDirectory } from "../src/atomic-publish";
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
    hasOtherUser?: () => boolean;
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
        order: get("order") ? oneOf("order", driver.ORDERS, get("order")) : undefined,
        cause: get("cause"),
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
    if (!(given.hasOtherUser ?? sandbox.otherUserAvailable)())
        refuse(
            "a second system user, named in `PORTABLE_ISOLATION_OTHER_USER`, whom `sudo -n -u` reaches and who can read the checkout, for probe 5.17 of the isolation set",
        );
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

/** Throws where an arm of a run of record could read what states the tasks or their answers. */
function checkHidden(asked: Asked, harnesses: files.HarnessFile[], gatewayBin: string) {
    const keep = driver.keepOf({ harnesses, means: asked.means, gatewayBin });
    for (const path of [asked.workflow, asked.labels, asked.thresholds])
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

/** What the command prints of `error`, on one line. */
function lineOf(error: unknown): string {
    const cause = String((error as Error)?.message || error).trim();
    return `eval:compare: ${cause.replace(/\s+/g, " ")}`;
}

/** Runs the command for `argv` and returns its exit status. What ends it ahead of the manifest is one line. */
export async function main(argv: readonly string[], given: Given = {}): Promise<number> {
    if (usage.answersHelp(argv, usage.COMPARE_USAGE)) return 0;
    const begun: Begun = {};
    try {
        return await run(parseCompareArgs(argv), given, begun);
    } catch (error) {
        console.error(lineOf(error));
        begun.close?.("it ended ahead of its report, by a fault of its own");
        return 1;
    }
}

/** Writes the end of this start into the workflow's journal, once its beginning stands there. */
interface Begun {
    close?: (end: string) => void;
}

/**
 * What the journal and the manifest say of an arm that broke off. Neither holds a word that a harness printed: both are
 * read beside each later run of the workflow. The words stand in the run's own `broken-arm.txt` and on the console.
 */
const BROKE_OFF = "an arm broke off";

async function run(asked: Asked, given: Given, opened: Begun): Promise<number> {
    const { kind, out, payloadManifest, fixtureBin, means, releaseFixture } = asked;
    const { repo = REPO_ROOT, start = started, live = driver.compare } = given;
    const harnesses = asked.harnesses.map((path) => readAs(path, files.parseHarness));
    // One file is read, checked and named by the journal, whatever a link to it is changed to.
    if (existsSync(asked.workflow)) asked.workflow = realpathSync(asked.workflow);
    const workflow = readAs(asked.workflow, readWorkflow);
    const inputs = readAs(asked.inputs, files.parseInputs);
    const gatewayBin =
        payloadManifest && join(dirname(payloadManifest), "payload/bin/eidnara-host");
    if (asked.plan) {
        // A plan prints no cell that the run would refuse at its start: the driver's line says which harness it cannot
        // live, or which tools the inputs leave out.
        for (const harness of harnesses)
            driver.checkHarness({ means, inputs, gatewayBin }, harness);
        console.log(usage.comparePlan({ workflow, harnesses, means, order: asked.order }));
        return 0;
    }
    const platform = (given.platform ?? checkPlatform)();
    if (!platform.ok)
        fail(`this host is not Linux x64 gnu (${platform.detail}). Nothing was started.`);
    const built = asked.releasePiPlugin && join(asked.releasePiPlugin, "dist/index.js");
    for (const path of [asked.labels, asked.thresholds, built])
        if (path && !existsSync(path)) fail(`${path} is absent`);
    // The scorer reads the files that are checked here, also where a link to one changes during the run. It opens them
    // ahead of the arms and behind them, and this command never does, so each has to be a file that can be read.
    const [labels = "", thresholds] = [asked.labels, asked.thresholds].map((path) => {
        if (path && !statSync(path).isFile()) fail(`${path} is no file`);
        if (path) accessSync(path, constants.R_OK);
        return path && realpathSync(path);
    });
    const journal = `${asked.workflow}.starts.jsonl`;
    accessSync(dirname(journal), constants.W_OK);
    /** The starts ahead of the one of `id`, or all. */
    const startsBefore = (id?: string) => {
        const all = startsIn(journal, workflow.id);
        const earlier = id
            ? all.slice(
                  0,
                  all.findIndex((of) => of.id === id),
              )
            : all;
        const last = earlier.at(-1);
        if (kind && last && !asked.cause)
            refuse(
                `\`--cause\`: this workflow was started ${earlier.length} times before, last at ${last.started_at}, and that start ended so: ${last.end}`,
            );
        return earlier;
    };
    const earlier = startsBefore();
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
    if (kind) checkHidden(asked, harnesses, gatewayBin);
    if (payloadManifest) {
        const { schema } = readAs(payloadManifest, JSON.parse);
        if (schema !== PAYLOAD_MANIFEST_SCHEMA || missingPayloadFiles(dirname(payloadManifest))[0])
            fail(`${payloadManifest} is no payload manifest`);
    }
    const comparison: driver.Comparison = {
        workflow,
        harnesses,
        means,
        order: asked.order,
        inputs,
        fixtureBin,
        gatewayBin,
        upstream: given.upstream ?? providerUpstream(),
        dir: out,
        sandbox: kind !== undefined,
        productionSearchManifest: payloadManifest || undefined,
    };
    driver.taken(comparison);
    const named = Object.entries({
        direct_host_fixture: fixtureBin,
        eval_runner: prebuilt.kind === "file" ? prebuilt.path : "the build below",
        bun: process.execPath,
        eidnara_host: specs.some(sandbox.isByTools) ? gatewayBin : "",
        payload_manifest: payloadManifest,
        release_direct_host_fixture: releaseFixture,
    }).filter(([, path]) => path);
    named.unshift(...harnesses.flatMap(programsOf));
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
    // which `checkHost` asks for only where an arm runs Eidnara; and labels with a task more or less than the
    // workflow's. A trial on the run's host shows each of them ahead of a run of record.
    // The daemon of an arm with tools alone takes the install too, though its harness sees none of it.
    if (specs.some((spec) => sandbox.launchesNode(spec) || sandbox.runsEidnara(spec)))
        runtime.ensurePiInstall();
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
    const bounds = thresholds ? ["--thresholds", thresholds] : [];
    const scored = ["compare-score", "--run", join(out, "records"), "--labels", labels, ...bounds];
    const score = (to: string) => start({ argv: [runner, ...scored, "--out", to] });
    // The status of the scoring beside the manifest alone, known once its file is gone and ahead of the first arm.
    let first: number | undefined;
    let broken = "";
    const begun: JournalStart = {
        id: randomUUID(),
        workflow: workflow.id,
        started_at: new Date().toISOString(),
        kind,
        cause: asked.cause || (earlier.length > 0 ? "not stated" : "the first start"),
    };
    const { started_at } = begun;
    const manifest = join(out, "records/manifest.json");
    /** The manifest as the first scoring read it, which no arm had a way to. */
    let held = {};
    const startsWith = (others: JournalStart[], end?: string) =>
        [...others, { ...begun, end }].map(({ id: _, workflow: _of, ...start }) => start);
    /** Writes the manifest with every start that the journal holds, this run's own the last. */
    const publish = (end?: string) => {
        // The check and the write stand apart: an arm of a trial, which no sandbox holds, can write here in any case.
        if (realpathSync(manifest) !== manifest) fail(`${manifest} is reached by a link`);
        const others = startsIn(journal, workflow.id).filter(({ id }) => id !== begun.id);
        publishJsonAtomically({ ...held, starts: startsWith(others, end) }, manifest);
    };
    // The directory was empty at the claim, and serves again.
    const clear = () => {
        const records = join(out, "records");
        rmSync(manifest);
        if (!isUsedRunDir(records)) rmSync(records, { recursive: true });
        rmSync(join(out, ".claimed"));
    };
    const onManifest = () => {
        const scratch = mkdtempSync(join(out, "first-scoring-"));
        const status = score(join(scratch, "scores.json"));
        rmSync(scratch, { recursive: true });
        if (status === 0) {
            held = JSON.parse(readFileSync(manifest, "utf8"));
            // Another start can have begun while this one was made ready. The order of the lines says which came first.
            if (startsIn(journal, workflow.id)[0]) begun.cause = asked.cause || "not stated";
            addStart(journal, begun);
            try {
                startsBefore(begun.id);
            } catch (error) {
                clear();
                addEnd(journal, begun, "refused ahead of its first arm for want of `--cause`");
                throw error;
            }
            opened.close = (end) => addEnd(journal, begun, end);
        }
        first = status;
        if (first) fail("the scoring step refused");
    };
    const reports = await live({
        ...comparison,
        stated: {
            kind,
            started_at,
            starts: startsWith(earlier),
            binaries: stated,
            ...asked.bound,
            checkout,
        },
        onManifest,
    }).catch((error: unknown) => {
        if (first === undefined) throw error;
        if (first === 0) broken = lineOf(error);
        return [];
    });
    if (first) {
        // The step has said why on its own line.
        clear();
        return first;
    }
    const registry = join(repo, "crates/eval-core/fault-cases.tsv");
    try {
        if (broken) writeFileSync(join(out, "broken-arm.txt"), `${broken}\n`, { flag: "wx" });
        copyFileSync(registry, join(out, "fault-cases.tsv"), constants.COPYFILE_EXCL);
    } catch (error) {
        // A full disk can end the arm and then these. No step starts beside a registry that is not this run's copy.
        if (!broken) throw error;
        for (const line of [lineOf(error), broken]) console.error(line);
        opened.close?.(BROKE_OFF);
        return 1;
    }
    const ends = reports.map((report) => ({
        ...report,
        arm: `${report.harness}-${report.age}-${report.means}`,
        probes: workflow.tasks.length,
    }));
    const lacks: string[] = [];
    // The report's step reads `isolation/` alone. A run of record leaves its records under another name until the target has
    // passed and nothing has changed, so a run that stops ahead of that gives no later report a gate object.
    const pending = kind ? "isolation-unchecked" : "isolation";
    const isolated = broken ? undefined : runIsolation(out, pending, start);
    const { failed = [], short = [] } = isolated ?? {};
    if (!broken) lacks.push(...failed, ...short, ...runOlderStore(asked, start));
    // A trial may keep its directory in the checkout, which then differs by that alone.
    let changed = "";
    const isThere = [...binaries.values()].every((path) => existsSync(path));
    // Behind a broken arm no records stand to be renamed.
    const isHeld = kind && !broken;
    if (isHeld && !(isThere && isDeepStrictEqual(digests(), stated))) changed = "a binary";
    if (isHeld && !isDeepStrictEqual(checkoutOf(repo), checkout)) changed = "the checkout";
    let settled = failed.length > 0 ? "isolation-of-a-failed-target" : "isolation";
    if (changed) {
        lacks.push(`${changed} changed while the run was made`);
        settled = "isolation-of-a-changed-checkout";
    }
    if (isHeld) renameSync(join(out, pending), join(out, settled));
    // A reason of a task's is the harness's own word, so the end of the start counts those tasks alone.
    const arms = usage.endLines(ends.map((of) => ({ ...of, failures: [] })));
    const how = (status: number) => {
        const step = status ? [`a step ended with ${status}`] : [];
        return (
            [broken && BROKE_OFF, ...arms, ...lacks, ...step].filter(Boolean).join("; ") || "whole"
        );
    };
    const attempt = (act: () => void) => {
        try {
            act();
        } catch (error) {
            lacks.push(lineOf(error));
        }
    };
    // The steps read this one. A driver that left no manifest has passed no scoring and stands in no journal.
    if (first === 0) attempt(() => publish());
    const [scores, report] = [join(out, "scores.json"), join(out, "report")];
    const status =
        score(scores) ||
        start({
            argv: [runner, "compare-report", "--run", out, "--scores", scores, "--out", report],
        });
    // Of the scores this command reads one count, which names no task and no value.
    if (status === 0 && !broken && existsSync(scores)) {
        const { unanswered_controls = 0 } = JSON.parse(readFileSync(scores, "utf8"));
        lacks.push(...usage.controlLines(unanswered_controls));
    }
    // The report's step has said why on its own line.
    if (status === 0 && kind && !existsSync(join(report, "gate.json")))
        lacks.push("the run has no gate object");
    if (first === 0) attempt(() => publish(how(status)));
    attempt(() => opened.close?.(how(status)));
    const lines = [...usage.endLines(ends), ...lacks];
    for (const line of lines) console.log(line);
    if (broken) console.error(broken);
    return status || Number(lines.length > 0 || broken !== "");
}

// A client that the deadline left behind would hold the process open.
if (import.meta.main) process.exit(await main(process.argv.slice(2)));
