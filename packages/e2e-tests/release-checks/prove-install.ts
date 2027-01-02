#!/usr/bin/env node
/**
 * Installs Eidnara on a machine as a person does who reads the README, and then uses it as a person does. Each command
 * comes from the README's own text, and each step prints the command, what came, and how long it took.
 *
 * It needs Linux with glibc, a user that need not be root, and `bash`, `tar`, `gzip`, `sha256sum` and `script` (util-linux).
 * It works in a home directory of its own, with a Node.js of its own, and reads and changes nothing of yours. Make one
 * file of it in `packages/e2e-tests`, which plain Node.js runs:
 *
 *     bun build release-checks/prove-install.ts --target node --outfile prove-install.mjs
 *     node prove-install.mjs --release eidnara-2026.12.29
 *
 * The model is a script on the loopback that answers as Bedrock does. `--real-model` takes a real one, with the keys of
 * your own shell, and then the run goes by what stands on the screen. npm asks a registry on the loopback, which hands
 * the questions on and keeps the names. The status is 0 where each step came out as it should, and the last lines name
 * each step that did not. The home keeps the report and each screen.
 */
import { createHash } from "node:crypto";
import {
    createReadStream,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { parseArgs } from "node:util";
import hostRelease from "../../../release/host-release.json";
import { type Came, Home } from "../src/prove-install/home";
import {
    chapterFile,
    depotAnswer,
    dockOf,
    type HarnessKey,
    readChapter,
    SCRIPTED_MODEL,
    ScriptedModel,
    searchFor,
    TAUGHT,
    townOf,
    WINDOW,
} from "../src/prove-install/model";
import { type Answer, answerQuestions } from "../src/prove-install/questions";
import { LOOK, type Readme, readReadme, tarballsOf } from "../src/prove-install/readme";
import { Registry } from "../src/prove-install/registry";
import { Red, Report } from "../src/prove-install/report";
import { ENTER, sleep, type Terminal } from "../src/prove-install/terminal";

const REPOSITORY = "https://github.com/ahrav/eidnara";
const USAGE = `usage: node prove-install.mjs --release TAG|DIRECTORY [options]

  --release TAG|DIRECTORY  a release of ${REPOSITORY}, or a directory with its tarballs and SHA256SUMS
  --readme FILE            the README to go by (default: that of the release)
  --node VERSION|FILE      Node.js from nodejs.org, or its tarball (default: 26.15.1)
  --pi VERSION             Pi by npm (default: 1.11.0)
  --harness pi,opencode    which of the two (default: both)
  --pi-runner yes|no       the answer to setup's question on a Pi for the daemon's own calls (default: yes)
  --real-model MODEL       a real model of Amazon Bedrock, as amazon-bedrock/NAME, with the AWS keys and the proxy of
                           this shell. Nothing of them is printed. The long session of each harness sends about two
                           million input tokens
  --home DIRECTORY         the home to make (default: a new one under TMPDIR), or one that an earlier run left: then it is
                           an update, and the run asks for all that the earlier one had stored
  --memory-from DIRECTORY  take the memory of another home along by the README's steps: what an earlier run left there, of
                           which left.json and .local/share/eidnara/context are enough. Name the same --home as there
  --until STEP             stop behind this step, and leave the home as it is then`;

const { values: options } = parseArgs({
    options: {
        release: { type: "string" },
        readme: { type: "string" },
        node: { type: "string", default: "26.15.1" },
        pi: { type: "string", default: "1.11.0" },
        harness: { type: "string", default: "pi,opencode" },
        "pi-runner": { type: "string", default: "yes" },
        "real-model": { type: "string" },
        home: { type: "string" },
        "memory-from": { type: "string" },
        until: { type: "string" },
        help: { type: "boolean", default: false },
    },
});
if (options.help || options.release === undefined) {
    console.log(USAGE);
    process.exit(options.help ? 0 : 2);
}

/** What a real model needs of this shell. A profile is none of it: it has to resolve from the home, and this one is new. */
const KEYS = ["AWS_ACCESS_KEY_ID", "AWS_SECRET_ACCESS_KEY", "AWS_REGION"];
const REAL_ENV = [...KEYS, "AWS_SESSION_TOKEN", "HTTPS_PROXY", "NO_PROXY", "NODE_EXTRA_CA_CERTS"];
const realEnv = REAL_ENV.flatMap((name) => {
    const value = process.env[name];
    return value === undefined ? [] : [[name, value] as const];
});
const missingKey = KEYS.find((name) => process.env[name] === undefined);
if (options["real-model"] !== undefined && missingKey !== undefined) {
    console.error(
        `--real-model needs ${KEYS.join(", ")} in this shell, and ${missingKey} is not there`,
    );
    process.exit(2);
}

/** What the home's earlier run found, which the next one asks for again. */
interface Left {
    /** The steps that came out well, where the run was stopped on its way. */
    readonly done: readonly string[];
    readonly isWhole: boolean;
    readonly release: string;
    readonly machine: string;
    readonly learned: Learned;
}

/** What the sessions of each harness were answered: a later run has to get the same. */
type Learned = Partial<
    Record<HarnessKey, { session?: string; rule?: string; memory?: string; folded?: string }>
>;

const SUPPORTED = hostRelease.platforms.supported;
/** This machine's row of the table that all of Eidnara goes by. */
const PLATFORM = SUPPORTED.find((row) => row.os === process.platform && row.cpu === process.arch);
/** What Node.js calls it, where there is no row. */
const MACHINE = PLATFORM?.target ?? `${process.platform} ${process.arch}`;
const OWN_PACKAGE = PLATFORM?.package ?? "";
const START_MS = 300_000;
const TURN_MS = 180_000;
const READ_MS = 120_000;
const DAEMON_MS = 60_000;
/** Each chapter that the model reads is this long, near the most that one call of a harness's `read` gives. */
const CHAPTER_BYTES = 46_000;
const MOST_CHAPTERS = 22;
/** A real model is through with its answer where the screen stood still for so long. */
const REAL_QUIET_MS = 6_000;

const model = options["real-model"] === undefined ? new ScriptedModel() : undefined;
const given =
    options.home === undefined ? mkdtempSync(join(tmpdir(), "ep-")) : resolve(options.home);
mkdirSync(given, { recursive: true, mode: 0o700 });
const homeDir = realpathSync(given);
const registry = new Registry();
const home = new Home(homeDir, () => ({
    NPM_CONFIG_REGISTRY: registry.url,
    ...(model === undefined ? Object.fromEntries(realEnv) : model.env),
}));
const leftFile = join(homeDir, "left.json");
const left = existsSync(leftFile)
    ? (JSON.parse(readFileSync(leftFile, "utf8")) as Left)
    : undefined;
/** A home whose run was whole gets an update. One whose run was stopped goes on behind its last step. */
const isUpdate = left?.isWhole === true;
const memoryFrom =
    options["memory-from"] === undefined ? undefined : resolve(options["memory-from"]);
const dataRoot = join(homeDir, ".local/share");
const learned: Learned =
    left?.learned ??
    (memoryFrom === undefined
        ? {}
        : (JSON.parse(readFileSync(join(memoryFrom, "left.json"), "utf8")) as Left).learned);
/** Whether this run begins with a store that an earlier one filled. */
const hasStore = isUpdate || memoryFrom !== undefined;
const report = new Report(
    join(homeDir, "report.txt"),
    isUpdate ? [] : (left?.done ?? []),
    options.until,
);
const modelRef = options["real-model"] ?? `amazon-bedrock/${SCRIPTED_MODEL}`;

/** The lines of an output that say what is wrong, and the last one where none does. */
function faultsIn(output: string): string {
    const lines = output.split("\n").map((line) => line.replace(/^[^\w$]+/, "").trim());
    const faults = lines.filter(
        (line) =>
            /\bFAIL(ED)?\b(?! \d)|^npm error|^Error/.test(line) && !line.startsWith("Summary"),
    );
    return (faults.length > 0 ? faults : lines.filter((line) => line !== "").slice(-1)).join("\n");
}

async function type(command: string, what: string, cwd?: string): Promise<Came> {
    const came = await home.run(command, cwd);
    report.command(command, came);
    if (came.status !== 0)
        throw new Red(`${what} ended with ${came.status ?? "no status"}: ${faultsIn(came.output)}`);
    return came;
}

// The machine and the files.

async function download(url: string, to: string): Promise<void> {
    const answer = await fetch(url);
    if (!answer.ok || answer.body === null) throw new Red(`${url} answered ${answer.status}`);
    const bytes = Buffer.from(await answer.arrayBuffer());
    writeFileSync(to, bytes);
    report.note(`loaded ${url} (${bytes.length} bytes)`);
}

async function sha256(file: string): Promise<string> {
    const hash = createHash("sha256");
    for await (const chunk of createReadStream(file)) hash.update(chunk as Buffer);
    return hash.digest("hex");
}

let readme: Readme;
let tarballs = "";
const files: string[] = [];

async function takeFiles(): Promise<void> {
    const named = options.release as string;
    const isDirectory = existsSync(named);
    tarballs = isDirectory ? resolve(named) : join(homeDir, "downloads");
    const page = `${REPOSITORY}/releases/download/${named}`;
    if (!isDirectory) {
        mkdirSync(tarballs, { recursive: true });
        await download(`${REPOSITORY}/raw/${named}/README.md`, join(tarballs, "README.md"));
        await download(`${page}/SHA256SUMS`, join(tarballs, "SHA256SUMS"));
    }
    const text = options.readme ?? join(tarballs, "README.md");
    if (!existsSync(text)) throw new Red(`${text} is not there: name the README with --readme`);
    readme = readReadme(readFileSync(text, "utf8"), OWN_PACKAGE);
    report.note(`the commands come from ${text}`);
    files.push(...tarballsOf(readme.manifest));
    for (const file of files) {
        if (!isDirectory) await download(`${page}/${file}`, join(tarballs, file));
        else if (!existsSync(join(tarballs, file)))
            throw new Red(
                `the README's package.json asks for ${file}, and it is not in ${tarballs}`,
            );
    }
    const { output } = await type(readme.check, "the check of the files", tarballs);
    const unproved = files.find((file) => !output.split("\n").includes(`${file}: OK`));
    if (unproved !== undefined) throw new Red(`SHA256SUMS does not vouch for ${unproved}`);
}

async function takeNode(): Promise<void> {
    const named = options.node as string;
    let archive = resolve(named);
    if (!existsSync(named)) {
        const name = `node-v${named}-${process.platform}-${process.arch}.tar.gz`;
        const page = `https://nodejs.org/dist/v${named}`;
        mkdirSync(join(homeDir, "downloads"), { recursive: true });
        archive = join(homeDir, "downloads", name);
        await download(`${page}/SHASUMS256.txt`, `${archive}.sums`);
        await download(`${page}/${name}`, archive);
        const sum = await sha256(archive);
        if (!readFileSync(`${archive}.sums`, "utf8").includes(`${sum}  ${name}`))
            throw new Red(`${name} has the digest ${sum}, and nodejs.org names another`);
    }
    const into = join(homeDir, basename(archive).replace(/\.tar\.\w+$/, ""));
    if (!existsSync(into)) await type(`tar -xf "${archive}" -C ~`, "tar");
    home.addToProfile("Node.js", `export PATH="${into}/bin:$PATH"`);
    const { status, output } = await home.run("node --version");
    const library = /error while loading shared libraries: (\S+):/.exec(output)?.[1];
    if (status !== 0 && library !== undefined)
        throw new Red(
            `Node.js does not start, since this machine has no ${library}. The README's Install says how to get it`,
        );
    await type("node --version && npm --version", "node");
}

// The README's Install.

async function installPackages(): Promise<void> {
    mkdirSync(home.install, { recursive: true });
    if (isUpdate) {
        // The README's words: "remove `node_modules` and `package-lock.json` in the install directory".
        await type(`rm -rf ${readme.removes.join(" ")}`, "the removal", home.install);
    }
    writeFileSync(
        join(home.install, "package.json"),
        `${readme.manifest.replaceAll("file:T/", `file:${tarballs}/`)}\n`,
    );
    report.note(
        `wrote ${join(home.install, "package.json")} as the README has it, with T as ${tarballs}`,
    );
    await type(readme.install, "npm install", home.install);
    const { output } = await type(LOOK, "ls", home.install);
    // Beside the five there can be a small package in the place of another machine's, by README's file for this one.
    const missing = [
        "cli",
        OWN_PACKAGE.slice("@eidnara/".length),
        "opencode",
        "pi",
        "shm-native",
    ].filter((name) => !output.split("\n").includes(name));
    if (missing.length > 0)
        throw new Red(`npm ended without an error and installed no ${missing.join(", ")}`);
    home.addToProfile("Eidnara", readme.onPath.replaceAll("$PWD", home.install));
    report.note(`put into the shell's profile: ${readme.onPath.replaceAll("$PWD", home.install)}`);
    const found = await type("command -v eidnara && eidnara --version", "eidnara");
    if (!found.output.startsWith(home.install))
        throw new Red(`eidnara is not the one of ${home.install}`);
    if (isUpdate) await type(readme.stop, "the second stop");
    const { output: line } = await type(
        readme.build.command,
        "the digest of the build",
        home.install,
    );
    const sums = readFileSync(join(tarballs, "SHA256SUMS"), "utf8").split("\n");
    if (readme.build.isSummed && !sums.includes(line))
        throw new Red(`SHA256SUMS of the release does not have this line: ${line}`);
}

/** Nobody has published a name of Eidnara's in the public registry, so whoever did it first would be installed. */
async function askedNames(): Promise<void> {
    const names = [...registry.names].sort();
    writeFileSync(join(homeDir, "asked-names.txt"), `${names.join("\n")}\n`);
    report.note(`npm asked for ${names.length} packages, which asked-names.txt in the home lists`);
    const own = names.filter((name) => name.startsWith("@eidnara"));
    if (own.length > 0)
        throw new Red(
            `the public registry was asked for ${own.join(", ")}, where nobody has published it`,
        );
}

// A harness, and what a person does in it.

interface Harness {
    readonly key: HarnessKey;
    readonly name: string;
    /** The command that opens it on a new session, and on the last one. */
    readonly fresh: string;
    readonly goOn: (session: string) => string;
    readonly quit: string;
    readonly project: string;
}

const harness = (key: HarnessKey): Harness => {
    const project = join(homeDir, `project-${key}`);
    return key === "pi"
        ? {
              key,
              name: "Pi",
              fresh: `pi --model ${modelRef}`,
              goOn: (id) => `pi --session ${id} --model ${modelRef}`,
              quit: "/quit",
              project,
          }
        : {
              key,
              name: "OpenCode",
              fresh: `opencode --model ${modelRef}`,
              goOn: (id) => `opencode -s ${id} --model ${modelRef}`,
              quit: "/exit",
              project,
          };
};

/** The file of the session of Pi that was written last. */
function newestPiSession(of: Harness): string | undefined {
    const sessions = join(homeDir, ".pi/agent/sessions");
    if (of.key !== "pi" || !existsSync(sessions)) return undefined;
    const files = readdirSync(sessions, { recursive: true, encoding: "utf8" }).filter((name) =>
        name.endsWith(".jsonl"),
    );
    const newest = files
        .map((name) => ({ name, at: statSync(join(sessions, name)).mtimeMs }))
        .sort((a, b) => b.at - a.at)[0];
    return newest && join(sessions, newest.name);
}

/** Who made the newest summary in Pi's own file of the session, if there is one. Pi's screen shows both kinds alike. */
function summarizedBy(of: Harness): "Eidnara" | "Pi" | undefined {
    const file = newestPiSession(of);
    const newest = (file === undefined ? "" : readFileSync(file, "utf8"))
        .split("\n")
        .filter((line) => line.startsWith('{"type":"compaction"'))
        .at(-1);
    if (newest === undefined) return undefined;
    const { summary } = JSON.parse(newest) as { summary: string };
    return summary.startsWith("<session-history>") ? "Eidnara" : "Pi";
}

/** Words without the white space and the frame that a screen puts between them. */
const packed = (text: string): string => text.replace(/[\s│┃▌▐█|]+/g, "");

class Session {
    private readonly terminal: Terminal;
    private screens = 0;
    /** The lines in which the harness's screen named Eidnara, each once. */
    readonly told = new Set<string>();

    constructor(
        private readonly of: Harness,
        private readonly label: string,
        command = of.fresh,
    ) {
        report.note(`$ ${command}     (in ${of.project})`);
        this.terminal = home.open(command, of.project);
    }

    /** Keeps the screen as it is now beside the report, and the lines on Eidnara. */
    private look(): string {
        this.screens += 1;
        const text = this.terminal.screen.text();
        // A notice of Pi's is a paragraph, and one of OpenCode's stands in a frame beside the conversation.
        const notices =
            this.of.key === "pi"
                ? text
                      .split(/\n\s*\n/)
                      .filter((part) => /^\s*(?:Warning: |Error: )?[^:]{0,80}Eidnara/.test(part))
                : [
                      text
                          .split("\n")
                          .map((line) => /┃ {2}(?:⚠ +)?(\S.*?) *┃/.exec(line.slice(20))?.[1] ?? "")
                          .join("\n"),
                  ];
        for (const notice of notices)
            if (/eidnara/i.test(notice) && !notice.includes("Search Eidnara for"))
                this.told.add(notice.replace(/\s+/g, " ").trim());
        const dir = join(homeDir, "screens");
        mkdirSync(dir, { recursive: true });
        writeFileSync(
            join(dir, `${this.of.key}-${this.label}-${String(this.screens).padStart(2, "0")}.txt`),
            `${text}\n`,
        );
        return text;
    }

    async ready(): Promise<void> {
        const end = Date.now() + TURN_MS;
        // The first start of a harness can lay packages beside its configuration ahead of its first picture.
        while (!this.terminal.isOver && Date.now() < end && this.terminal.screen.text() === "")
            await sleep(100);
        await this.terminal.settled(1_500, 30_000);
        // Pi asks it where a folder above the project holds something that Pi would load.
        if (this.has("Trust project folder?")) {
            report.note("asked: Trust project folder?\n   answered: Enter");
            await this.terminal.pressed(ENTER);
            await this.terminal.settled(1_500, 30_000);
        }
        const text = this.look();
        if (this.terminal.isOver) throw new Red(`${this.of.name} ended by itself:\n${text}`);
    }

    /**
     * Types `text`, and waits until the screen has the answer: one that the scripted model `said`, and of a real one
     * `holds`, or any answer that is over where it gives none.
     */
    async ask(
        text: string,
        said: string | readonly string[],
        holds?: RegExp,
        most = TURN_MS,
    ): Promise<void> {
        const began = Date.now();
        const before = this.terminal.screen.text();
        const asked = model?.asked(text).length ?? 0;
        const isThere = (): boolean => {
            if (model !== undefined)
                return (
                    model.asked(text).length > asked && [said].flat().some((each) => this.has(each))
                );
            const screen = this.terminal.screen.text();
            return holds
                ? holds.test(screen)
                : screen !== before && Date.now() - this.terminal.drewAt > REAL_QUIET_MS;
        };
        await this.terminal.say(text);
        while (!isThere()) {
            if (this.terminal.isOver)
                throw new Red(`${this.of.name} ended by itself:\n${this.look()}`);
            if (Date.now() - began > most)
                throw new Red(
                    `"${text}" got no answer "${said}" in ${most / 1_000} s. The screen was:\n${this.look()}`,
                );
            await sleep(100);
        }
        await this.terminal.settled(model === undefined ? REAL_QUIET_MS : 600, 60_000);
        this.look();
        const took = (Date.now() - began) / 1_000;
        report.note(`typed: ${text}   (answered after ${took.toFixed(1)} s)`);
    }

    /** What the harness's screen has said of Eidnara so far, each line with the ones that it goes on in. */
    notices(): string[] {
        this.look();
        return [...this.told];
    }

    /** How the harness itself shows that the session has a summary of Eidnara's. */
    summaryOnScreen(): string | undefined {
        const shown =
            this.of.key === "pi"
                ? /Compacted from [\d,]+ tokens/
                : /HistorySegments\s+[1-9]\d*(?!\d| \()/;
        return shown.exec(this.terminal.screen.text())?.[0];
    }

    has(words: string): boolean {
        return packed(this.terminal.screen.text()).includes(packed(words));
    }

    async quit(): Promise<void> {
        this.look();
        await this.terminal.say(this.of.quit);
        if ((await this.terminal.over(30_000)) === undefined) {
            const text = this.look();
            this.terminal.kill();
            throw new Red(`${this.of.name} did not end behind ${this.of.quit}:\n${text}`);
        }
        for (const notice of this.told) report.note(`a notice: ${notice}`);
        const anew = [...this.told].find((line) =>
            /begins a new, empty|began a new store/.test(line),
        );
        if (hasStore && anew !== undefined)
            throw new Red(`a session says that the store began anew: ${anew}`);
        const id =
            /opencode -s (ses_\w+)/.exec(this.terminal.screen.text())?.[1] ??
            newestPiSession(this.of)?.match(/_([\da-f-]{36})\.jsonl$/)?.[1];
        if (id !== undefined && this.label === "long") (learned[this.of.key] ??= {}).session = id;
    }
    kill(): void {
        this.terminal.kill();
    }
}

async function inSession<T>(
    of: Harness,
    label: string,
    talk: (session: Session) => Promise<T>,
    command?: string,
): Promise<T> {
    const session = new Session(of, label, command);
    try {
        await session.ready();
        const value = await talk(session);
        await session.quit();
        return value;
    } finally {
        session.kill();
    }
}

function writeProject(of: Harness): void {
    mkdirSync(join(of.project, "notes"), { recursive: true });
    for (let n = 1; n <= MOST_CHAPTERS; n += 1) {
        const lines = [
            `# Chapter ${n}`,
            "",
            `The depot of chapter ${n} is in ${townOf(n)} at dock ${dockOf(of.key, n)}.`,
            "",
        ];
        for (let at = 1, size = 0; size < CHAPTER_BYTES; at += 1) {
            const line = `Line ${at} of chapter ${n}: the crates of day ${at % 31} stand in row ${(at * n) % 97}.`;
            lines.push(line);
            size += line.length + 1;
        }
        writeFileSync(join(of.project, chapterFile(n)), `${lines.join("\n")}\n`);
    }
}

async function setUp(of: Harness): Promise<void> {
    const answers: Answer[] = [
        ...(!isUpdate
            ? [
                  { question: "History summarizer", line: "Choose a summarizer model" },
                  {
                      question: "Select a model for history_summarizer.model",
                      typed: modelRef.split("/")[1] as string,
                      line: modelRef,
                  },
              ]
            : []),
        { question: "Fetch Pi", line: options["pi-runner"] === "no" ? "No" : "Yes" },
    ];
    const commands = of.key === "pi" ? readme.pi : readme.openCode.slice(1);
    for (const command of commands) {
        if (!command.startsWith("eidnara setup")) {
            await type(command, command.split(" ").slice(0, 2).join(" "), home.install);
            continue;
        }
        const talk = await answerQuestions(home, command, home.install, answers);
        report.command(command, { ...talk, output: talk.screen });
        hasNoRunner ||= talk.asked.some(
            ({ question, answer }) => question.includes("Fetch Pi") && answer === "No",
        );
        for (const { question, answer } of talk.asked)
            report.note(`asked: ${question}\n   answered: ${answer || "Enter"}`);
        const missed = talk.screen.split("\n").find((line) => line.includes("did not come:"));
        if (missed !== undefined)
            throw new Red(`setup fetched no Pi: ${missed.replace(/^\W+/, "")}`);
        if (talk.status !== 0) throw new Red(`${command} ended with ${talk.status ?? "no status"}`);
    }
}

/** Holds what came against what the earlier run of this home was answered, and keeps it for the next one. */
function asBefore(of: Harness, what: "rule" | "memory" | "folded", came: string | undefined): void {
    const own = (learned[of.key] ??= {});
    const before = own[what];
    if (came === undefined) return;
    if (hasStore && before !== undefined && before !== came)
        throw new Red(
            `the answer on "${what}" is another one than before. It was:\n${before}\nand is:\n${came}`,
        );
    if (hasStore && before !== undefined)
        report.note("which is word for word what the earlier run had");
    own[what] = came;
}

/**
 * Asks what follows from the rule. The answer goes by it only where the request that the model got holds it. The README
 * says that a first message can go out without the project's memory while a daemon starts, and that a notice says so:
 * then it is asked once more.
 */
async function askForRule(of: Harness, session: Session): Promise<void> {
    const { rule, prefix, question, follows, without } = TAUGHT[of.key];
    const isKept = async (): Promise<boolean> => {
        await session.ask(
            question,
            [follows, without],
            model ? undefined : new RegExp(`${prefix}|\\.txt`),
        );
        const shown = model?.shownRule(TAUGHT[of.key]);
        const isSaid = session.has(model ? follows : prefix);
        report.note(`answered: ${isSaid ? (model ? follows : `a name with ${prefix}`) : without}`);
        if (shown !== undefined) {
            report.note(`the request holds in <project-memory>: ${shown}`);
            asBefore(of, "rule", shown.replace(/ \[[\d-]+T[\d:]+Z\]$/, ""));
        }
        return isSaid;
    };
    if (await isKept()) return;
    const notice = session.notices().find((line) => /without .*memory/i.test(line));
    report.note(`${of.name} says of it: ${notice ?? "nothing"}`);
    const isLater = await isKept();
    if (!isLater) throw new Red(`the session does not go by the rule "${rule}"`);
    if (notice === undefined)
        throw new Red(
            "the first request went out without the rule, and nothing on the screen said so",
        );
}

/** Has the agent search by words, and looks for `wanted` in what the search gave it. */
async function search(
    of: Harness,
    session: Session,
    what: "memory" | "folded",
    words: string,
    wanted: string,
): Promise<void> {
    await session.ask(
        searchFor(words),
        "The search brought:",
        new RegExp(wanted.replaceAll(" ", "\\s+")),
    );
    if (model === undefined) return;
    const found = model.found();
    const line = found
        .split("\n")
        .find((each) => each.includes(wanted))
        ?.trim();
    if (line === undefined)
        throw new Red(`the search of ${of.name} (${what}) does not find "${wanted}":\n${found}`);
    report.note(`the search found: ${line.slice(0, 300)}`);
    asBefore(of, what, line);
}

/** What a person is told where something does not work: by the harness, and by doctor's lines that do not pass. */
async function toldOf(of: Harness, session: Session): Promise<string> {
    const { output } = await home.run(`eidnara doctor --harness ${of.key}`, of.project);
    const doctor = output
        .split("\n")
        .filter(
            (line) =>
                /\b(?:FAIL|WARN) |memory\.enabled.*false|false.*memory\.enabled/.test(line) &&
                !/Summary/.test(line),
        );
    const lines = [
        ...session.notices().map((notice) => `${of.name} says: ${notice}`),
        ...doctor.map((line) => `doctor says: ${line.replace(/^\W+/, "")}`),
    ];
    return lines.join("\n") || "neither the harness nor doctor says why";
}

/** The first message of a session starts the daemon. */
async function seeDaemonRun(of: Harness, session: Session): Promise<void> {
    const began = Date.now();
    for (let said = ""; !said.includes("running (healthy)"); await sleep(1_000)) {
        if (Date.now() - began > DAEMON_MS)
            throw new Red(
                `no daemon runs behind a session's first message: ${said}\n${await toldOf(of, session)}`,
            );
        said = (await home.run(readme.status)).output.split("\n", 1)[0] ?? "";
    }
    report.note("the daemon runs");
}

/** Waits until what was typed is in memory: by the count that `eidnara projects` shows, and for a release without it by the model. */
async function readForMemory(of: Harness, session: Session, rule: string): Promise<void> {
    const began = Date.now();
    const hasCount = (await home.run("eidnara --help")).output.includes("eidnara projects");
    for (let came = ""; ; await sleep(1_000)) {
        if (hasCount) {
            came = (await home.run("eidnara projects", of.project)).output;
            // A project is named by a digest of its path until a session of it is stored.
            const names = [
                of.project,
                `project:${createHash("sha256").update(of.project).digest("hex")}`,
            ];
            const own =
                came.split("\n").find((line) => names.some((name) => line.startsWith(name))) ?? "";
            if (/memories stored: [1-9]/.test(own) && own.includes("waiting: none")) break;
        } else if (model?.hasRead(rule)) {
            // The harness hands the answer on to the daemon behind this.
            await sleep(5_000);
            break;
        }
        if (Date.now() - began > READ_MS)
            throw new Red(
                `the rule was not taken into memory in ${READ_MS / 1_000} s: ${came}\n${await toldOf(of, session)}`,
            );
    }
    report.note(`the rule was in memory ${((Date.now() - began) / 1_000).toFixed(1)} s later`);
}

/** Has the model read one chapter behind the other until something makes room in its window, and looks at what did. */
async function readUntilSummarized(of: Harness, session: Session): Promise<void> {
    await session.ask("Good morning.", "I am ready", undefined, START_MS);
    for (let n = 1; n <= MOST_CHAPTERS; n += 1) {
        const dock = dockOf(of.key, n);
        await session.ask(readChapter(n), depotAnswer(n, dock), new RegExp(`${dock}`));
        const tokens = model?.newestTokens() ?? 0;
        if (tokens > 0) report.note(`  the request has ${tokens} tokens`);
        if (tokens > WINDOW)
            throw new Red(
                `nothing made room: behind ${n} chapters a request has ${tokens} tokens, and the model takes ${WINDOW}`,
            );
        const summary = model?.folded(1, dockOf(of.key, 1));
        // A real model's requests are not seen here. What OpenCode's screen shows is Eidnara's own count.
        const ofReal = of.key === "pi" ? summarizedBy(of) : session.summaryOnScreen() && "Eidnara";
        const ofScript = model?.hasPisOwn() ? "Pi" : summary && "Eidnara";
        const by = model === undefined ? ofReal : ofScript;
        if (by === undefined) continue;
        if (by === "Pi") {
            report.note("the session now has a summary that Pi made by itself");
            if (!hasNoRunner)
                throw new Red("Pi summarized the session by itself, and Eidnara did not");
            return;
        }
        if (summary !== undefined)
            report.note(
                `the request now has Eidnara's summary in the place of chapter 1:\n  ${summary.headings.join("\n  ")}\n  ${summary.line.slice(0, 300)}`,
            );
        report.note(`${of.name} shows: ${session.summaryOnScreen() ?? "nothing of it"}`);
        return;
    }
    throw new Red(`no summary stood in a request behind ${MOST_CHAPTERS} chapters`);
}

/** Setup asked for a Pi for the daemon's own calls and was told no, so the daemon summarizes no session of Pi. */
let hasNoRunner = false;

async function steps(of: Harness): Promise<void> {
    const at = (step: string): string => `${of.key}:${step}`;
    const { rule, words } = TAUGHT[of.key];

    await report.step(at("harness"), `Install ${of.name}`, ["install"], async () => {
        const command =
            of.key === "pi"
                ? `npm install -g @earendil-works/pi-coding-agent@${options.pi}`
                : (readme.openCode[0] as string);
        await type(command, "the install");
        await type(`${of.key} --version`, of.key);
        writeProject(of);
    });
    await report.step(at("setup"), `Set Eidnara up in ${of.name}`, [at("harness")], () =>
        setUp(of),
    );
    await report.step(at("doctor"), `Ask doctor about ${of.name}`, [at("setup")], async () => {
        await type(`eidnara doctor --harness ${of.key}`, "doctor", of.project);
    });
    if (hasStore) {
        const stored = memoryFrom === undefined ? [] : ["memory"];
        await report.step(
            at("kept"),
            `Look in ${of.name} for what was stored before`,
            [at("setup"), ...stored],
            async () => {
                const session = learned[of.key]?.session;
                // A session's own file is the harness's, and is not in a copy of Eidnara's memory.
                const goesOn = session !== undefined && memoryFrom === undefined;
                const command = goesOn ? of.goOn(session) : of.fresh;
                await inSession(
                    of,
                    "kept",
                    async (session) => {
                        await session.ask("Good morning.", "I am ready", undefined, START_MS);
                        await seeDaemonRun(of, session);
                        await askForRule(of, session);
                        await search(of, session, "memory", words, rule);
                        if (goesOn && learned[of.key]?.folded !== undefined)
                            await search(
                                of,
                                session,
                                "folded",
                                townOf(1),
                                `dock ${dockOf(of.key, 1)}`,
                            );
                    },
                    command,
                );
            },
        );
    } else {
        await report.step(
            at("rule"),
            `Type a rule in a first session of ${of.name}`,
            [at("setup")],
            async () => {
                await inSession(of, "first", async (session) => {
                    await session.ask("Good morning.", "I am ready", undefined, START_MS);
                    await seeDaemonRun(of, session);
                    await session.ask(rule, "I keep to that");
                    await readForMemory(of, session, rule);
                });
            },
        );
    }
    const taughtBy = at(hasStore ? "kept" : "rule");
    await report.step(
        at("later"),
        `Ask in a later session of ${of.name} what follows from the rule`,
        [taughtBy],
        async () => {
            await inSession(of, "later", (session) => askForRule(of, session));
        },
    );
    await report.step(
        at("fold"),
        `Go on in one session of ${of.name} until it is summarized, and search`,
        [taughtBy],
        async () => {
            await inSession(of, "long", async (session) => {
                await readUntilSummarized(of, session);
                await search(of, session, "memory", words, rule);
                if (!hasNoRunner || of.key !== "pi")
                    await search(of, session, "folded", townOf(1), `dock ${dockOf(of.key, 1)}`);
                await askForRule(of, session);
            });
        },
    );
    await report.step(at("restart"), "Stop the daemon and start it again", [taughtBy], async () => {
        await stopDaemon();
        await inSession(of, "restarted", (session) => askForRule(of, session));
        const running = await home.run(readme.status);
        report.command(readme.status, running);
        if (running.status !== 0 || !running.output.includes("running"))
            throw new Red("no daemon runs behind a session");
    });
}

/** The README's steps 3 of an update and of a move: the stop, and the status that has to follow. */
async function stopDaemon(): Promise<void> {
    await type(readme.stop, "the stop");
    const stopped = await home.run(readme.status);
    report.command(readme.status, stopped);
    if (!stopped.output.includes("stopped (not_running)"))
        throw new Red("the daemon runs on behind its stop");
}

/** Step 3 of the README's update. In a home from another kind of machine its command cannot run, and no daemon of it does. */
async function stopOld(): Promise<void> {
    if (left?.machine === MACHINE) return stopDaemon();
    const came = await home.run(readme.stop);
    report.command(readme.stop, came);
    report.note(
        `this home comes from ${left?.machine}, so what is installed in it is for that machine`,
    );
}

/** The README's steps 2 to 4 of "To take the memory to another machine". */
async function takeMemory(from: string): Promise<void> {
    await stopDaemon();
    const own = join(dataRoot, "eidnara");
    if (!existsSync(own)) mkdirSync(own, { recursive: true, mode: 0o700 });
    await type(
        `rm -rf "${join(own, "context")}" && cp -a "${join(from, ".local/share/eidnara/context")}" "${own}/"`,
        "the copy of the memory",
    );
}

async function main(): Promise<number> {
    const only = options.harness?.split(",") as HarnessKey[];
    try {
        await registry.start();
        await model?.start();
        await report.step("machine", "Look at the machine", [], async () => {
            report.note(`home: ${homeDir}`);
            if (PLATFORM === undefined)
                throw new Red(
                    `this machine is ${MACHINE}, and Eidnara supports ${SUPPORTED.map(({ target }) => target).join(" and ")}`,
                );
            await type(
                "uname -srm; getconf GNU_LIBC_VERSION; echo pages of $(getconf PAGESIZE) bytes; id -un",
                "uname",
            );
            for (const tool of ["bash", "tar", "gzip", "sha256sum", "script"])
                if ((await home.run(`command -v ${tool}`)).status !== 0)
                    throw new Red(`this machine has no ${tool}`);
            const hidden = home.hide();
            if (hidden.length > 0)
                report.note(
                    `not shown to the person, since a clean machine has none of them: ${hidden.join(", ")}`,
                );
        });
        await report.step("files", `Take the files of ${options.release}`, [], takeFiles);
        await report.step("node", "Install Node.js from its tarball", ["machine"], takeNode);
        if (isUpdate)
            await report.step("stop", "Stop the daemon ahead of the update", ["node"], stopOld);
        await report.step(
            "install",
            "Install the packages by the README",
            ["files", "node"],
            installPackages,
        );
        if (memoryFrom !== undefined)
            await report.step("memory", `Take the memory of ${memoryFrom} along`, ["install"], () =>
                takeMemory(memoryFrom),
            );
        await report.step(
            "registry",
            "Look at what npm asked the registry for",
            ["install"],
            askedNames,
        );
        const chosen = (["pi", "opencode"] as const)
            .filter((key) => only.includes(key))
            .map(harness);
        for (const of of chosen) await steps(of);
        await report.step(
            "registry:later",
            "Look at it again, behind all sessions",
            ["registry"],
            askedNames,
        );
    } finally {
        if (model !== undefined && model.refused.length > 0)
            report.note(`asked for and not let through: ${[...new Set(model.refused)].join(", ")}`);
        await home.run("eidnara daemon stop");
        await model?.stop();
        await registry.stop();
    }
    const status = report.end(
        (["pi", "opencode"] as const)
            .filter((key) => !only.includes(key))
            .map((key) => harness(key).name),
    );
    const done = report.steps
        .filter(({ state }) => state === "ok" || state === "before")
        .map(({ name }) => name);
    const now: Left = {
        done: done.filter((name) => name !== "files"),
        isWhole: !report.isStopped,
        release: options.release as string,
        machine: MACHINE,
        learned,
    };
    writeFileSync(leftFile, JSON.stringify(now));
    report.line(
        `The home is ${homeDir}, with this report and each screen. To remove it: rm -rf "${homeDir}"`,
    );
    return status;
}

process.exit(await main());
