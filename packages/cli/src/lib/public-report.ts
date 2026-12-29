import { join } from "node:path";
import type { ShownSettings } from "@eidnara/opencode/config/schema/shown-settings";
import { MODEL_EXECUTION_PROVIDERS } from "@eidnara/opencode/shared/host-client/credential-fingerprint";
import {
    FAILING_REASONS,
    NON_FAILING_REASONS,
} from "@eidnara/opencode/shared/host-lifecycle/contract-vocabulary";
import { PUBLIC_MARK } from "@eidnara/opencode/shared/public-text";
import { FAILURE_CAUSES, type LastFailedRun } from "@eidnara/opencode/shared/summarizer-failure";

import type { TierRefusal } from "./configuration-tier";
import { writeNewFile } from "./fs-utils";
import { capMarkdown, fileText, MAX_GITHUB_BODY_BYTES } from "./issue-body";

/**
 * The report that `eidnara doctor --issue` can post. It holds the title and the description that the user typed for it,
 * and facts. A fact is a number, a switch or a name from a list in our own source. No text that was read from a file, a
 * log or another program gets into a public issue so, whatever secret it holds. A pattern that looks for secrets in
 * such a text knows the forms that somebody thought of.
 */
declare const OWN_NAME: unique symbol;
declare const REPORT_LINE: unique symbol;

/** A name that stands in our source, or one that is put together from words and numbers that do. */
export type OwnName = string & { readonly [OWN_NAME]: true };
/** A line whose words stand in our source, with facts between them. */
export type ReportLine = string & { readonly [REPORT_LINE]: true };
export type Fact = number | boolean | OwnName | ReportLine;

export function line(words: TemplateStringsArray, ...facts: readonly Fact[]): ReportLine {
    return String.raw({ raw: words }, ...facts) as ReportLine;
}

/** `lines` as one, with a comma between them. */
export function listed(lines: readonly ReportLine[]): ReportLine {
    return lines.join(", ") as ReportLine;
}

/** A `false` can say that nobody could look: it holds where the source of `value` was read. */
export function told(value: boolean, isRead: boolean): Fact {
    return value || isRead ? value : line`unknown`;
}

/** The member of `names` that `value` is, or "other". */
export function oneOf(names: readonly string[], value: unknown): OwnName {
    return (names.find((name) => name === value) ?? "other") as OwnName;
}

const STAGES: readonly string[] = ["alpha", "beta", "rc"];
const VERSION =
    /^v?(\d{1,6})\.(\d{1,6})\.(\d{1,6})(?:\.(\d{1,6}))?(?:-(alpha|beta|rc)[.-]?(\d{1,6}))?$/;

/** A version, written anew from its numbers. Anything else behind them, such as the name of a build, is free text. */
export function versionOf(text: string | null): OwnName {
    if (text === null) return "unknown version" as OwnName;
    const parts = VERSION.exec(text.trim());
    if (parts === null) return "another version" as OwnName;
    const [major, minor, patch, fourth, stage, count] = parts.slice(1);
    const numbers = [major, minor, patch, ...(fourth === undefined ? [] : [fourth])].map(Number);
    const suffix = stage === undefined ? "" : `-${oneOf(STAGES, stage)}.${Number(count)}`;
    return `${numbers.join(".")}${suffix}` as OwnName;
}

/** The values that Node documents for `process.platform` and `process.arch`. */
const PLATFORMS: readonly string[] = [
    "aix",
    "android",
    "darwin",
    "freebsd",
    "linux",
    "openbsd",
    "sunos",
    "win32",
];
const ARCHITECTURES: readonly string[] = [
    "arm",
    "arm64",
    "ia32",
    "loong64",
    "mips",
    "mipsel",
    "ppc64",
    "riscv64",
    "s390x",
    "x64",
];

/** The providers that the daemon calls, and Pi's names for two of them. */
const PROVIDERS: readonly string[] = [
    ...MODEL_EXECUTION_PROVIDERS,
    "openai-codex",
    "google-antigravity",
];
/** The words that these providers name their public models with. */
const MODEL_WORDS: readonly string[] = [
    ...["claude", "haiku", "sonnet", "opus", "anthropic"],
    ...["gpt", "codex", "mini", "nano", "4o", "o1", "o3", "o4"],
    ...["gemini", "flash", "lite", "pro", "preview"],
    ...["amazon", "nova", "micro", "premier"],
    ...["global", "us", "eu", "apac", "v1", "v2", "latest"],
];
const MAX_MODEL_PIECES = 10;

/** A piece of a model's name: one of our words, a number of one or two digits, a year or a day. */
function modelPiece(piece: string): string | undefined {
    if (/^(?:\d{1,2}|20\d{2}|20\d{6})$/.test(piece))
        return String(Number(piece)).padStart(piece.length, "0");
    return MODEL_WORDS.find((word) => word === piece);
}

/**
 * The provider and the model of a `provider/model`. A model's name can be a company's own, so it is shown where its
 * provider and all its pieces are known, and written anew from them. A name that somebody put together from such pieces
 * for himself is shown as well.
 */
export function modelOf(reference: string): {
    readonly provider: OwnName;
    readonly model: OwnName;
} {
    const slash = reference.indexOf("/");
    const provider = PROVIDERS.find((known) => known === reference.slice(0, Math.max(slash, 0)));
    const pieces = reference.slice(slash + 1).split(/([-.:])/);
    const anew = pieces.map((piece, at) =>
        at % 2 === 1 ? ["-", ".", ":"].find((mark) => mark === piece) : modelPiece(piece),
    );
    const isKnown =
        provider !== undefined &&
        anew.length < 2 * MAX_MODEL_PIECES &&
        anew.every((piece) => piece !== undefined) &&
        /[a-z]/.test(anew[0] ?? "");
    return {
        provider: (provider ?? "another provider") as OwnName,
        model: (isKnown ? anew.join("") : "another model") as OwnName,
    };
}

export interface ReportSection {
    readonly heading: ReportLine;
    readonly lines: readonly ReportLine[];
}

/** `harness` is the line on the harness itself. */
export function environmentSection(
    report: {
        readonly pluginVersion: string;
        readonly platform: string;
        readonly arch: string;
        readonly nodeVersion: string;
    },
    harness: ReportLine,
): ReportSection {
    return {
        heading: line`Environment`,
        lines: [
            line`- Eidnara: ${versionOf(report.pluginVersion)}`,
            harness,
            line`- OS: ${oneOf(PLATFORMS, report.platform)} ${oneOf(ARCHITECTURES, report.arch)}`,
            line`- Node: ${versionOf(report.nodeVersion)}`,
        ],
    };
}

/** One configuration file as the diagnostics hold it. */
interface ConfigurationFile {
    readonly exists: boolean;
    readonly refusal?: TierRefusal;
    readonly shown: ShownSettings;
}

function configurationLines(file: ConfigurationFile | null): readonly ReportLine[] {
    if (file === null) return [line`- no place for it: the environment names no home`];
    if (file.refusal === "unreadable")
        return [line`- a file that cannot be opened or read, or that is larger than 1 MiB`];
    if (file.refusal === "syntax") return [line`- a file that holds no valid JSONC object`];
    if (!file.exists) return [line`- no file`];
    const { settings, unknown } = file.shown;
    const lines = settings.map(({ path, value }) =>
        // The path is one of the schema, and so is a text that stands as a value: a choice.
        value === undefined
            ? line`- \`${path as OwnName}\` is set`
            : line`- \`${path as OwnName}\`: ${value as Fact}`,
    );
    if (unknown > 0) lines.push(line`- keys that the schema does not know: ${unknown}`);
    return lines.length > 0 ? lines : [line`- a file that sets nothing`];
}

export function configurationSections(
    user: ConfigurationFile | null,
    project: ConfigurationFile,
): readonly ReportSection[] {
    return [
        { heading: line`User configuration`, lines: configurationLines(user) },
        { heading: line`Project configuration`, lines: configurationLines(project) },
    ];
}

/** What the doctor asked of the daemon, and the summarizer's models as the user's configuration has them. */
export interface DaemonFacts {
    readonly storage?: { readonly status: string; readonly reason?: string } | undefined;
    /** `undefined` where the configuration cannot be read. */
    readonly chain: readonly string[] | undefined;
    readonly lastFailedRun?: LastFailedRun | undefined;
}

/** How many models of the summarizer a report names. A configuration can hold any number of them. */
const MAX_NAMED_MODELS = 20;

function modelLines(chain: readonly string[]): ReportLine[] {
    const named = chain.slice(0, MAX_NAMED_MODELS).map((reference, at) => {
        const { provider, model } = modelOf(reference);
        return line`- model ${at + 1} of the summarizer: ${provider}, ${model}`;
    });
    const left = chain.length - named.length;
    return left > 0
        ? [...named, line`- models of the summarizer that are not named here: ${left}`]
        : named;
}

const CHECK_RESULTS: readonly string[] = ["pass", "warn", "fail", "info"];
const DAEMON_REASONS: readonly string[] = [...FAILING_REASONS, ...NON_FAILING_REASONS];

export function daemonSection(
    { storage, chain, lastFailedRun }: DaemonFacts,
    coversAllSessions: boolean,
): ReportSection {
    const checked =
        storage === undefined
            ? line`- storage: nothing to tell`
            : storage.reason === undefined
              ? line`- storage: ${oneOf(CHECK_RESULTS, storage.status)}`
              : line`- storage: ${oneOf(CHECK_RESULTS, storage.status)} (${oneOf(DAEMON_REASONS, storage.reason)})`;
    const models =
        chain === undefined
            ? [line`- models of the summarizer: the configuration cannot be read`]
            : chain.length === 0
              ? [line`- models of the summarizer: none is configured`]
              : modelLines(chain);
    return {
        heading: line`Daemon`,
        lines: [
            checked,
            ...models,
            ...failureLines(lastFailedRun, coversAllSessions, chain !== undefined),
        ],
    };
}

/** The daemon tells the last failed run of all sessions together, so a report on one session leaves it out. */
function failureLines(
    run: LastFailedRun | undefined,
    coversAllSessions: boolean,
    chainIsKnown: boolean,
): ReportLine[] {
    if (!coversAllSessions)
        return [line`- last failed summary: left out, since it can be of another session`];
    if (run === undefined) return [line`- last failed summary: nothing to tell`];
    const failures = run.models.map(
        ({ position, cause }) =>
            line`- last failed summary, model ${position}: ${oneOf(FAILURE_CAUSES, cause)}`,
    );
    return run.isConfiguredChain || !chainIsKnown
        ? failures
        : [...failures, line`- that summary had other models than the configuration has now`];
}

function formatTimestamp(date: Date): string {
    const pad = (value: number) => String(value).padStart(2, "0");
    const day = `${date.getFullYear()}${pad(date.getMonth() + 1)}${pad(date.getDate())}`;
    return `${day}-${pad(date.getHours())}${pad(date.getMinutes())}${pad(date.getSeconds())}`;
}

/** The title of the issue is no field here: the user can change it in the file, and it is read there. */
export interface BundledIssueReport {
    path: string;
    bodyMarkdown: string;
}

const CLOSING_NOTE = line`Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.`;

/**
 * Writes the report to a new file. `typed` holds what the user typed for it, with secrets masked by their form. It gets the
 * room that the facts leave.
 */
export function writePublicReport(
    typed: { readonly title: string; readonly description: string },
    sections: readonly ReportSection[],
    file: {
        readonly directory: string;
        readonly name: "eidnara-issue" | "eidnara-pi-issue";
        readonly now: Date;
    },
): BundledIssueReport {
    // So that the user looks at them: a sentence behind a secret goes with it.
    const cuts = `${typed.title}\n${typed.description}`.split(PUBLIC_MARK).length - 1;
    const facts = [
        ...(cuts === 0
            ? []
            : [
                  "",
                  line`Cut out of the title and the description, each from the sign of a secret on: ${cuts}.`,
              ]),
        ...sections.flatMap(({ heading, lines }) => ["", `## ${heading}`, ...lines]),
        "",
        CLOSING_NOTE,
    ].join("\n");
    const described = ["## Title", typed.title, "", "## Description", typed.description].join("\n");
    const room = MAX_GITHUB_BODY_BYTES - Buffer.byteLength(`\n${facts}`, "utf8");
    // Each list among the facts has a bound, so they leave room. If one had none, the whole would still be cut to its length.
    const bodyMarkdown = capMarkdown(
        `${capMarkdown(described, Math.max(room, 0))}\n${facts}`,
        MAX_GITHUB_BODY_BYTES,
    );
    const stem = join(file.directory, `${file.name}-${formatTimestamp(file.now)}`);
    return { path: writeNewFile(stem, fileText({ bodyMarkdown })), bodyMarkdown };
}
