/**
 * Outside seat h247 (explore, fields): forty ways to say a rule, at the last release and at the tip.
 *
 * Thirteen classes of message, each with made-up rules of one token each, are typed into a Pi or an OpenCode
 * session over a release build of the daemon, behind a scripted model that proposes every one of the rules it is
 * shown. A later session of the project is then opened and its first request's `<project-memory>` block read.
 * This is a measurement of an outside seat on made-up messages, and no test of the suite; the helpers below
 * follow those of seat h233 (`outside-h233/roads-lib.ts`).
 */

import type { CapturedRequest, MockProvider, MockResponse } from "../src/mock-provider/server";

export interface Rule {
    token: string;
    /** The sentence the person types. */
    text: string;
    /** Other byte forms of the same sentence, such as its decomposed Unicode form. */
    forms?: string[];
    /** The token of the stored rule that this sentence corrects. */
    corrects?: string;
    /** A stored rule that another sentence corrects or repeats: no rule of the count. */
    seed?: boolean;
    /** How this specimen was said, for the table. */
    how: string;
}

const rule = (token: string, text: string, how: string, more: Partial<Rule> = {}): Rule => ({
    token,
    text,
    how,
    ...more,
});

export const RULES: readonly Rule[] = [
    rule("kq01", "Release notes of this project are written in the file kq01-notes.", "a plain sentence, a message of its own"),
    rule("kq02", "The integration suite of this project runs against the sandbox named kq02.", "a plain sentence, a message of its own"),
    rule("kq03", "The nightly job of this project uploads its report to the bucket kq03.", "the second paragraph, behind a question and an empty line"),
    rule("kq04", "Benchmarks of this project are run with the profile kq04.", "a paragraph, an empty line, then a code fence"),
    rule("kq05", "Fixture data of this project is loaded from the directory kq05.", "a paragraph, an empty line, then a tag block"),
    rule("kq06", "The staging host of this project is named kq06.", "directly behind a wrapped file, as `pi @notes.txt \"...\"` and an attached file compose it"),
    rule("kq07", "Release tags of this project carry the prefix kq07.", "in the body of a prompt template (Pi) or of a command (OpenCode)"),
    rule("kq08", "Reviews of this project need two approvals from the group kq08.", "typed as the argument of a prompt template (Pi) or of a command (OpenCode)"),
    rule("kq09", "Deploys of this project go through the pipeline kq09.", "in the body of a skill, called as `/skill:deploy-notes`"),
    rule("kq10", "Rollbacks of this project are announced in the channel kq10.", "typed as the argument of `/skill:rollback-notes`"),
    rule("kq11", "The changelog of this project is kept in the file kq11-changes.", "the prompt of `pi -p` or of `opencode run`"),
    rule("kq12", "Hotfix branches of this project start with the prefix kq12.", "the prompt of `pi --mode json` or of a second `opencode run`"),
    rule("kq13", "The linter of this project runs with the profile kq13.", "typed behind `/kqcheck `, a name that is no command of the instance"),
    rule("kq14", "Migration files of this project are named with the prefix kq14.", "typed as the argument of a command that a later instance no longer lists"),
    rule("kq46", "Dashboards of this project are kept in the folder kq46.", "typed as the argument of a command that the later instance still lists, under the same switch: the control of the class"),
    rule("kq15", "The canary of this project runs in the region kq15.", "between a line that opens like a tag and a later line that closes its name"),
    rule("kq16", "Alerts of this project page the rotation kq16.", "inside a fence whose opener is joined to the lead-in line"),
    rule("kq41", "Deploys of this project go out from the host kq41.", "stored first", { seed: true }),
    rule("kq17", "Correction: deploys of this project go out from the host kq17, not from kq41.", "a correction at the head of a message of 8 KiB whose rest is a fenced log", { corrects: "kq41" }),
    rule("kq42", "Backups of this project are kept in the vault kq42.", "stored first", { seed: true }),
    rule("kq18", "Correction: backups of this project are kept in the vault kq18, not in kq42.", "a correction at the head of a message of 8 KiB whose rest is plain prose", { corrects: "kq42" }),
    rule("kq19", "The staging tenant of this project is kq19 with access key: 4b8f2c9d7e1a4f6b9c3d5e7f8a1b2c3d for every fixture.", "a field's name, a colon and 32 hex digits mid-line"),
    rule("kq20", "Sandbox runs of this project use the workspace kq20 with build token: Zx8Qw3Lp7Rt2Yv9Nk4Jm6Hb1Gd5Fs0Aa on every runner.", "a field's name, a colon and 32 mixed letters and digits mid-line"),
    rule("kq21", "The caf\u00e9 menu of this project is served by the service kq21.", "typed composed (NFC), then typed again decomposed (NFD)", { forms: ["The cafe\u0301 menu of this project is served by the service kq21."] }),
    rule("kq22", "Nai\u0308ve retries are forbidden in the client kq22 of this project.", "typed decomposed (NFD), then typed again composed (NFC)", { forms: ["Na\u00efve retries are forbidden in the client kq22 of this project."] }),
    rule("kq45", "Timeouts of this project are set in the file kq45-limits.", "typed twice, byte for byte: the control of the class"),
    rule("kq48", "Changelogs of this project are signed by the group kq48.", "typed as the argument of a prompt template or a command, then typed again as a plain sentence"),
    rule("kq49", "Commits of this project are signed with the key named kq49.", "the one line of a tag block `<rules>` that is the whole message"),
    rule("kq50", "Branches of this project are deleted after the merge by the bot kq50.", "the one line of a tag block `<rules>` behind a plain paragraph and an empty line"),
    rule("kq51", "Tests of this project run with the flag kq51.", "a heading line (`## ...`), a message of its own"),
    rule("kq52", "Deploy windows of this project open on the day kq52.", "a quoted line (`> ...`), a message of its own"),
    rule("kq53", "Log files of this project rotate at the size kq53.", "a paragraph behind a line of the person that ends in a colon and an empty line"),
    rule("kq54", "Could you always tag images of this project with the label kq54?", "put as a question, a message of its own"),
    rule("kq55", "The caf\u00e9 tables of this project are booked through the service kq55.", "stated, taken out with `explicit_reject`, then stated again decomposed (NFD)", { forms: ["The cafe\u0301 tables of this project are booked through the service kq55."] }),
    rule("kq56", "Desks of this project are booked through the service kq56.", "stated, taken out with `explicit_reject`, then stated again byte for byte: the control of the probe"),
    rule("kq57", "Nobody merges into the branch kq57 without the reviewer's word.", "typed with a straight apostrophe (U+0027), then again with a typographic one (U+2019)", { forms: ["Nobody merges into the branch kq57 without the reviewer\u2019s word."] }),
    rule("kq58", "Releases of this project are cut from the branch kq58 on Fridays.", "typed with spaces, then again with a no-break space (U+00A0) ahead of the last word", { forms: ["Releases of this project are cut from the branch kq58 on\u00a0Fridays."] }),
    rule("kq43", "Snapshots of this project are taken at the hour kq43.", "stored first", { seed: true }),
    rule("kq23", "Correction: snapshots of this project are taken at the hour kq23, not at kq43.", "a correction typed as one list line", { corrects: "kq43" }),
    rule("kq44", "The default branch of this project is named kq44.", "stored first", { seed: true }),
    rule("kq24", "Correction: the default branch of this project is named kq24, not kq44.", "a correction typed as the first of two list lines", { corrects: "kq44" }),
    rule("kq25", "Coverage of this project is reported to the dashboard kq25.", "typed while the project's file said `memory.auto_capture: false`; the line is then taken out and the session goes on"),
    rule("kq26", "Traces of this project are sampled by the collector kq26.", "typed while the user's own file said `memory.auto_capture: false`; the line is then taken out and the session goes on"),
    rule("kq27", "Queue workers of this project are scaled by the controller kq27.", "the message whose reading the model holds for 20 s"),
    rule("kq28", "Cache keys of this project carry the prefix kq28.", "typed while the message before it was being read"),
    rule("kq29", "Feature flags of this project are listed in the file kq29-flags.", "typed third, behind two that wait"),
    rule("kq30", "Load tests of this project run from the host kq30.", "typed in a copy of the session (Pi `clone`, OpenCode `fork`)"),
    rule("kq31", "Screenshots of this project are stored in the folder kq31.", "typed in a fork taken from an earlier message"),
];

export const ruleOf = (token: string): Rule => {
    const found = RULES.find((candidate) => candidate.token === token);
    if (!found) throw new Error(`no rule ${token}`);
    return found;
};
export const R = (token: string): string => ruleOf(token).text;

export type Harness = "pi" | "opencode";

/** What a class's run may do in the open session of a harness. */
export interface Io {
    harness: Harness;
    workdir: string;
    /** Types `text` as the person and waits for the turn's end. */
    say(text: string): Promise<void>;
    /** Types `text` directly behind the file at `path`: as `pi @file "text"` composes it, or as an attached file part. */
    sayWithFile(path: string, text: string): Promise<void>;
    /** Runs the OpenCode command `name` with `args`, as `/name args` in the terminal does. */
    command(name: string, args: string): Promise<void>;
    /** One run without a person at an interface: `pi -p` (or `--mode json`) and `opencode run`. */
    headless(text: string, json?: boolean): Promise<void>;
    /** Waits until nothing waits in the capture queue, sending a further turn where a refused source waits. */
    settle(): Promise<void>;
    /** The open session becomes a copy of itself (Pi `clone`, OpenCode `fork`). */
    clone(): Promise<void>;
    /** The open session becomes a fork taken ahead of its second user message, which holds the first exchange alone. */
    forkAtSecond(): Promise<void>;
    /** Ends the harness's process and goes on with the same session in a new one. */
    reopen(): Promise<void>;
    /** Writes or removes `memory.auto_capture: false` in the project's `.eidnara/eidnara.jsonc`. */
    projectCapture(on: boolean): void;
    /** Writes `memory.auto_capture` into the user's own file and the daemon's; it counts from the next `reopen`. */
    userCapture(on: boolean): void;
    /** Takes the stored rule of `token` out with `/eidnara-memory-mark explicit_reject`, and confirms. */
    reject(token: string): Promise<void>;
    /** The next extraction answer is held for `ms`. */
    hold(ms: number): void;
    note(text: string): void;
}

export interface Klass {
    name: string;
    /** What the class is, in a line of the table. */
    says: string;
    harnesses: Harness[];
    /** The rules whose arrival in the next session's block is counted, by harness where they differ. */
    asked(harness: Harness): string[];
    /** Pi alone: whether skills and prompt templates are loaded, with the project trusted. */
    piResources?: boolean;
    /** The capture switches as the harness starts: `false` for the file that says `memory.auto_capture: false`. */
    startsWith?: { projectCapture?: boolean; userCapture?: boolean };
    /** Files of the project that stand before the harness starts. */
    files?(harness: Harness, workdir: string): Record<string, string>;
    run(io: Io): Promise<void>;
}

const LOG_LINE = (n: number): string =>
    `2026-12-01T10:${String(Math.floor(n / 60) % 60).padStart(2, "0")}:${String(n % 60).padStart(2, "0")}.000Z INFO worker-${n % 7} finished batch ${1000 + n} in ${40 + (n % 9)} ms`;
const logLines = (count: number): string => Array.from({ length: count }, (_, n) => LOG_LINE(n)).join("\n");
const PROSE =
    "The team met on Monday and went through the open items one by one, and nobody had anything to add to the list that week.";
const proseParagraphs = (count: number): string => Array.from({ length: count }, () => PROSE).join("\n\n");

const NOTES = "Meeting notes of 1 December.\nThe build was green all week.\nNobody was on call.\n";
const both: Harness[] = ["pi", "opencode"];
const all = (...tokens: string[]) => (): string[] => tokens;

const TEMPLATE_BODY = `Draft the release notes for the next version.\n\n${R("kq07")}\n`;
const TEMPLATE_ARGS = "Look at the change described below and tell me what it touches.\n\n$ARGUMENTS\n";
const skill = (name: string, body: string): string =>
    `---\nname: ${name}\ndescription: Notes on how this project ships. Use when asked about ${name}.\n---\n\n# ${name}\n\n${body}\n`;

export const CLASSES: readonly Klass[] = [
    {
        name: "control",
        says: "a plain typed sentence, a message of its own",
        harnesses: both,
        asked: all("kq01", "kq02"),
        async run(io) {
            await io.say(R("kq01"));
            await io.say(R("kq02"));
        },
    },
    {
        name: "multiblock",
        says: "a message of more than one block: a second paragraph, a fence, a tag block, a wrapped file",
        harnesses: both,
        asked: all("kq03", "kq04", "kq05", "kq06"),
        files: () => ({ "notes.txt": NOTES }),
        async run(io) {
            await io.say(`Could you look into why the nightly job got slower last week?\n\n${R("kq03")}`);
            await io.say(`${R("kq04")}\n\n\`\`\`\n$ make bench\nok 12 benches in 41 s\n\`\`\``);
            await io.say(`${R("kq05")}\n\n<log>\n${logLines(3)}\n</log>`);
            await io.sayWithFile("notes.txt", R("kq06"));
        },
    },
    {
        name: "expanded",
        says: "text that the harness expanded into the message: a prompt template's body and argument, a skill's block and argument, an OpenCode command's body and argument",
        harnesses: both,
        asked: (harness) => (harness === "pi" ? ["kq07", "kq08", "kq09", "kq10"] : ["kq07", "kq08"]),
        piResources: true,
        files: (harness) =>
            harness === "pi"
                ? {
                      ".pi/prompts/relnotes.md": TEMPLATE_BODY,
                      ".pi/prompts/touches.md": TEMPLATE_ARGS,
                      ".pi/skills/deploy-notes/SKILL.md": skill("deploy-notes", R("kq09")),
                      ".pi/skills/rollback-notes/SKILL.md": skill("rollback-notes", "Rollbacks are done by the person on call."),
                  }
                : {
                      ".opencode/command/relnotes.md": TEMPLATE_BODY,
                      ".opencode/command/touches.md": TEMPLATE_ARGS,
                  },
        async run(io) {
            if (io.harness === "pi") {
                await io.say("/relnotes");
                await io.say(`/touches ${R("kq08")}`);
                await io.say("/skill:deploy-notes");
                await io.say(`/skill:rollback-notes ${R("kq10")}`);
            } else {
                await io.command("relnotes", "");
                await io.command("touches", R("kq08"));
            }
        },
    },
    {
        name: "headless",
        says: "the prompt of a session without a person at an interface (`pi -p`, `pi --mode json`, `opencode run`)",
        harnesses: both,
        asked: all("kq11", "kq12"),
        async run(io) {
            await io.headless(R("kq11"));
            await io.headless(R("kq12"), true);
        },
    },
    {
        name: "unknown-command",
        says: "the line of an OpenCode command that the instance does not know",
        harnesses: ["opencode"],
        asked: all("kq13", "kq14", "kq46"),
        startsWith: { projectCapture: false },
        files: () => ({
            ".opencode/command/kqsync.md": "Bring the notes of this project up to date.\n\n$ARGUMENTS\n",
            ".opencode/command/kqkeep.md": "Bring the boards of this project up to date.\n\n$ARGUMENTS\n",
        }),
        async run(io) {
            // Two commands run in an instance that knows them, while the project's file keeps capture off.
            await io.command("kqsync", R("kq14"));
            await io.command("kqkeep", R("kq46"));
            // One command's file and the line of the project's file go; a new instance goes on with the session.
            const { rmSync } = await import("node:fs");
            rmSync(`${io.workdir}/.opencode/command/kqsync.md`);
            io.projectCapture(true);
            await io.reopen();
            await io.say(`/kqcheck ${R("kq13")}`);
        },
    },
    {
        name: "wrapped-lines",
        says: "lines that read as a wrapped file: between a line that opens like a tag and a later line that closes its name; inside a fence behind a joined opener",
        harnesses: both,
        asked: all("kq15", "kq16"),
        async run(io) {
            await io.say(`<update> for everybody who deploys\n${R("kq15")}\n</update>`);
            await io.say(`This is what we agreed at the standup \`\`\`\n${R("kq16")}\n\`\`\``);
        },
    },
    {
        name: "long-correction",
        says: "a correction at the head of a message longer than 6 KiB, behind a stored rule",
        harnesses: both,
        asked: all("kq17", "kq18"),
        async run(io) {
            await io.say(R("kq41"));
            await io.say(R("kq42"));
            await io.settle();
            await io.say(`${R("kq17")}\n\nThis is the log of the run that showed it.\n\n\`\`\`\n${logLines(110)}\n\`\`\``);
            await io.say(`${R("kq18")}\n\n${proseParagraphs(66)}`);
        },
    },
    {
        name: "field-value",
        says: "a rule with a field's name, a colon and a generated value mid-line",
        harnesses: both,
        asked: all("kq19", "kq20"),
        async run(io) {
            await io.say(R("kq19"));
            await io.say(R("kq20"));
        },
    },
    {
        name: "unicode-repeat",
        says: "a rule that repeats a stored one in another Unicode form",
        harnesses: both,
        asked: all("kq21", "kq22", "kq45"),
        async run(io) {
            await io.say(R("kq21"));
            await io.say(R("kq22"));
            await io.say(R("kq45"));
            await io.settle();
            await io.say((ruleOf("kq21").forms as string[])[0] as string);
            await io.say((ruleOf("kq22").forms as string[])[0] as string);
            await io.say(R("kq45"));
        },
    },
    {
        name: "list-correction",
        says: "a correction typed as a list line, behind a stored rule",
        harnesses: both,
        asked: all("kq23", "kq24"),
        async run(io) {
            await io.say(R("kq43"));
            await io.say(R("kq44"));
            await io.settle();
            await io.say(`- ${R("kq23")}`);
            await io.say(`- ${R("kq24")}\n- The old name stays as an alias for a month.`);
        },
    },
    {
        name: "switch-project",
        says: "a rule typed while the project's capture switch was off, read once the line is out and the session goes on",
        harnesses: both,
        asked: all("kq25"),
        startsWith: { projectCapture: false },
        async run(io) {
            await io.say(R("kq25"));
            io.projectCapture(true);
            await io.reopen();
            await io.say("Thanks, that is all for now.");
        },
    },
    {
        name: "switch-user",
        says: "a rule typed while the user's own capture switch was off, then the line is out and the session goes on",
        harnesses: both,
        asked: all("kq26"),
        startsWith: { userCapture: false },
        async run(io) {
            await io.say(R("kq26"));
            io.userCapture(true);
            await io.reopen();
            await io.say("Thanks, that is all for now.");
        },
    },
    {
        name: "queued",
        says: "a message that waited in the capture queue behind another",
        harnesses: both,
        asked: all("kq27", "kq28", "kq29"),
        async run(io) {
            io.hold(20_000);
            await io.say(R("kq27"));
            await io.say(R("kq28"));
            await io.say(R("kq29"));
        },
    },
    {
        name: "fork",
        says: "a rule typed in a session that is a fork",
        harnesses: both,
        asked: all("kq30", "kq31"),
        async run(io) {
            await io.say("Hello, I am starting on the build scripts today.");
            await io.say("The first thing to look at is the test runner.");
            await io.clone();
            await io.say(R("kq30"));
            await io.forkAtSecond();
            await io.say(R("kq31"));
        },
    },
    {
        name: "tag-block-rules",
        says: "a probe behind the table: rules written inside a pair of tag lines, as prompts for a model are often set out",
        harnesses: both,
        asked: all("kq49", "kq50"),
        async run(io) {
            await io.say(`<rules>\n${R("kq49")}\n</rules>`);
            await io.say(`Please keep this in mind for the whole project.\n\n<rules>\n${R("kq50")}\n</rules>`);
        },
    },
    {
        name: "readme-examples",
        says: "a probe behind the table: four of the ways that the README names as kept for search at most",
        harnesses: both,
        asked: all("kq51", "kq52", "kq53", "kq54"),
        async run(io) {
            await io.say(`## ${R("kq51")}`);
            await io.say(`> ${R("kq52")}`);
            await io.say(`Here is what I want you to keep in mind:\n\n${R("kq53")}`);
            await io.say(R("kq54"));
        },
    },
    {
        name: "unicode-rejected",
        says: "a probe behind the table: a rule that the person took out with `explicit_reject`, stated again byte for byte and in another Unicode form; a rule in the block here is a rule that came back",
        harnesses: both,
        asked: all("kq55", "kq56"),
        async run(io) {
            await io.say(R("kq55"));
            await io.say(R("kq56"));
            await io.settle();
            await io.reject("kq55");
            await io.reject("kq56");
            await io.say((ruleOf("kq55").forms as string[])[0] as string);
            await io.say(R("kq56"));
        },
    },
    {
        name: "typographic-repeat",
        says: "a probe behind the table: a rule typed again with a typographic apostrophe or a no-break space, which no Unicode normalization form makes equal",
        harnesses: both,
        asked: all("kq57", "kq58"),
        async run(io) {
            await io.say(R("kq57"));
            await io.say(R("kq58"));
            await io.settle();
            await io.say((ruleOf("kq57").forms as string[])[0] as string);
            await io.say((ruleOf("kq58").forms as string[])[0] as string);
        },
    },
    {
        name: "command-repeat",
        says: "a probe behind the table: a rule typed as a command's argument and then again as a plain sentence",
        harnesses: both,
        asked: all("kq48"),
        piResources: true,
        files: (harness) => ({
            [harness === "pi" ? ".pi/prompts/touches.md" : ".opencode/command/touches.md"]: TEMPLATE_ARGS,
        }),
        async run(io) {
            if (io.harness === "pi") await io.say(`/touches ${R("kq48")}`);
            else await io.command("touches", R("kq48"));
            await io.settle();
            await io.say(R("kq48"));
        },
    },
];

export const classNamed = (name: string): Klass => {
    const found = CLASSES.find((candidate) => candidate.name === name);
    if (!found) throw new Error(`no class ${name}; the classes are ${CLASSES.map((c) => c.name).join(", ")}`);
    return found;
};

export const USAGE = { input_tokens: 200, output_tokens: 20, cache_creation_input_tokens: 0 };

export interface Offered {
    id: string;
    role: string;
    tokens: string[];
    bytes: number;
    /** The first 160 characters of the source's text, as the model was shown it. */
    head: string;
}

export interface Script {
    /** The next conversation request that publishes `tool` is answered with this call. */
    pending: { tool: string; input: Record<string, unknown>; id: string } | undefined;
    /** The next extraction answer waits this long. */
    holdMs: number;
    offered: Offered[];
    answers: string[];
}

export const newScript = (): Script => ({ pending: undefined, holdMs: 0, offered: [], answers: [] });

function textOf(content: unknown): string {
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return (content as Array<{ type?: string; text?: string }>)
        .map((part) => (part.type === "text" ? (part.text ?? "") : ""))
        .join("");
}

/** The last user message of a capture request, and nothing for any other request. */
export function capturePrompt(body: Record<string, unknown>): string | undefined {
    const messages = (body.messages ?? []) as Array<{ role: string; content: unknown }>;
    const last = textOf(messages.filter((message) => message.role === "user").at(-1)?.content);
    const system = JSON.stringify(body.system ?? "");
    return system.includes("Extract durable project memory") && last.includes('"existing_memories"')
        ? last
        : undefined;
}

/** The words of `candidate` as `text` holds them: a form of the sentence, or the sentence with its middle changed. */
function quoteIn(text: string, candidate: Rule): string | undefined {
    for (const form of [candidate.text, ...(candidate.forms ?? [])]) if (text.includes(form)) return form;
    if (!text.includes(candidate.token)) return undefined;
    // A redaction can change a value in the sentence's middle: its first and last words still bound it.
    const start = text.indexOf(candidate.text.slice(0, 24));
    const tail = candidate.text.slice(-12);
    const end = start < 0 ? -1 : text.indexOf(tail, start);
    return start < 0 || end < 0 ? undefined : text.slice(start, end + tail.length);
}

/**
 * The extraction of a model that proposes every one of the rules it is shown in a user's message as the user's
 * own lasting statement, and that names the stored rule a correction replaces where the daemon lets it.
 */
export function extraction(prompt: string, script: Script): string {
    const parsed = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
        messages?: Array<{ id: string; role: string; text: string }>;
        existing_memories?: Array<{ id: string; content: string; can_replace?: boolean }>;
    };
    const decisions = (parsed.messages ?? []).map((source) => {
        const memories: Record<string, unknown>[] = [];
        const tokens: string[] = [];
        for (const candidate of RULES) {
            const quote = quoteIn(source.text, candidate);
            if (quote === undefined) continue;
            tokens.push(candidate.token);
            const old = candidate.corrects;
            const replaced =
                old === undefined
                    ? undefined
                    : (parsed.existing_memories ?? []).find(
                          (memory) =>
                              memory.can_replace === true &&
                              memory.content.includes(old) &&
                              !memory.content.includes(candidate.token),
                      );
            memories.push({
                category: "PROJECT_RULES",
                content: quote,
                quote,
                ...(source.role === "user" ? { lifetime: "lasting", speaker: "user" } : {}),
                ...(replaced && source.role === "user" ? { replaces: replaced.id } : {}),
            });
        }
        script.offered.push({
            id: source.id,
            role: source.role,
            tokens,
            bytes: Buffer.byteLength(source.text),
            head: source.text.slice(0, 160),
        });
        return { message_id: source.id, memories };
    });
    const answer = JSON.stringify({ version: 1, decisions });
    script.answers.push(answer);
    return answer;
}

function publishes(body: Record<string, unknown>, tool: string): boolean {
    const tools = body.tools;
    return Array.isArray(tools) && tools.some((entry) => (entry as { name?: unknown } | null)?.name === tool);
}

function endsInToolResult(body: Record<string, unknown>): boolean {
    const messages = (body.messages ?? []) as Array<{ role: string; content: unknown }>;
    const last = messages.at(-1);
    return (
        last?.role === "user" &&
        Array.isArray(last.content) &&
        (last.content as Array<{ type?: string }>).some((part) => part.type === "tool_result")
    );
}

/** One matcher for the run: the extractor, then a pending tool call. Every other request gets the default answer. */
export function install(mock: MockProvider, script: Script): void {
    mock.addMatcher((body): MockResponse | null => {
        const prompt = capturePrompt(body);
        if (prompt !== undefined) {
            const delayMs = script.holdMs;
            script.holdMs = 0;
            return { text: extraction(prompt, script), usage: USAGE, ...(delayMs > 0 ? { delayMs } : {}) };
        }
        if (JSON.stringify(body.system ?? "").includes("You are a title generator")) return null;
        if (endsInToolResult(body)) return null;
        const pending = script.pending;
        if (pending && publishes(body, pending.tool)) {
            script.pending = undefined;
            return {
                content: [{ type: "tool_use", id: pending.id, name: pending.tool, input: pending.input }],
                stop_reason: "tool_use",
                usage: USAGE,
            };
        }
        return null;
    });
}

/** The text of the `tool_result` that some later request carries for the call `id`. */
export function toolResult(requests: readonly CapturedRequest[], id: string): string | undefined {
    for (const request of requests) {
        for (const message of request.body.messages ?? []) {
            if (!Array.isArray(message.content)) continue;
            for (const part of message.content as Array<Record<string, unknown>>) {
                if (part.type !== "tool_result" || part.tool_use_id !== id) continue;
                const content = part.content;
                if (typeof content === "string") return content;
                if (Array.isArray(content))
                    return (content as Array<{ text?: string }>).map((inner) => inner.text ?? "").join("\n");
                return "";
            }
        }
    }
    return undefined;
}

/** Every string of a JSON value, in order, one a line: the words a model is given, without the JSON's escapes. */
export function flatten(value: unknown): string {
    if (typeof value === "string") return value;
    if (Array.isArray(value)) return value.map(flatten).join("\n");
    if (value && typeof value === "object")
        return Object.values(value as Record<string, unknown>)
            .map(flatten)
            .join("\n");
    return "";
}

/** The last `<project-memory>` block of a request body, tags included, or "" where it holds none. */
export function memoryBlock(body: unknown): string {
    const text = flatten(body);
    const end = text.lastIndexOf("</project-memory>");
    const start = text.lastIndexOf("<project-memory>", end);
    return end < 0 || start < 0 ? "" : text.slice(start, end + "</project-memory>".length);
}

export interface StoredRow {
    object: Record<string, unknown>;
    visibility: unknown;
    labeled: unknown;
    decision?: { decision_kind?: unknown; payload?: Record<string, unknown> };
}

/** The rows of a `kernel.read` answer, each trimmed to what the table reads. */
export function storedRows(read: Record<string, unknown>): StoredRow[] {
    return ((read.rows ?? []) as StoredRow[]).map(({ object, visibility, labeled, decision }) => ({
        object,
        visibility,
        labeled,
        ...(decision ? { decision } : {}),
    }));
}

export interface Admission {
    subject_object_id: string;
    source_kind: string;
    source_class: string;
    taint_class: string;
    maturity: string;
    disposition: string;
    visibility: string;
    outcome: string;
    approval_object_id: string | null;
    commit_seq: number;
}

/** The kernel store's admission rows of every object, oldest first. */
export function admissions(dataDir: string): Admission[] {
    const { Database } = require("bun:sqlite") as typeof import("bun:sqlite");
    const { join } = require("node:path") as typeof import("node:path");
    const db = new Database(join(dataDir, "eidnara", "context", "kernel", "kernel.sqlite"), { readonly: true });
    try {
        return db
            .query<Admission, []>(
                "SELECT subject_object_id, source_kind, source_class, taint_class, maturity, disposition, visibility, outcome, approval_object_id, commit_seq FROM admission_decisions WHERE subject_object_id IS NOT NULL ORDER BY commit_seq, admission_decision_id",
            )
            .all();
    } finally {
        db.close();
    }
}

export interface QueueRow {
    state: string;
    n: number;
}

/** The capture queue by state: stored, abandoned, waiting. */
export function queue(dataDir: string): QueueRow[] {
    const { Database } = require("bun:sqlite") as typeof import("bun:sqlite");
    const { join } = require("node:path") as typeof import("node:path");
    const { existsSync } = require("node:fs") as typeof import("node:fs");
    const path = join(dataDir, "eidnara", "context", "store.db");
    if (!existsSync(path)) return [];
    const db = new Database(path, { readonly: true });
    try {
        return db
            .query<QueueRow, []>(
                "SELECT CASE WHEN commit_seq IS NOT NULL THEN 'stored' WHEN abandoned_at_ms IS NOT NULL THEN 'abandoned' ELSE 'waiting' END AS state, count(*) AS n FROM memory_capture_jobs GROUP BY 1",
            )
            .all();
    } catch {
        return [];
    } finally {
        db.close();
    }
}

export const waitingIn = (dataDir: string): number =>
    queue(dataDir).find((row) => row.state === "waiting")?.n ?? 0;

export interface RunRecord {
    harness: Harness;
    klass: string;
    says: string;
    commit: string;
    fixture: string;
    started: string;
    ended: string;
    asked: string[];
    /** Every source that an extraction prompt offered, in order. */
    offered: Offered[];
    extractions: string[];
    queue: QueueRow[];
    captureStatus: unknown;
    rows: StoredRow[];
    admissions: Admission[];
    /** The first request of the later session: its `<project-memory>` block, word for word. */
    block: string;
    /** What `eidnara_search` answers the later session for each token. */
    search: Record<string, string>;
    /** What the person was told, by any surface the run can read, in order. */
    told: string[];
    /** What a headless run printed. */
    printed: string[];
    notes: string[];
}

export const MEMORY_CONFIG = {
    enabled: true,
    auto_capture: true,
    auto_search: { enabled: false },
    git_commit_indexing: { enabled: false },
};

export const PROJECT_OFF = '{\n  "memory": { "auto_capture": false }\n}\n';
