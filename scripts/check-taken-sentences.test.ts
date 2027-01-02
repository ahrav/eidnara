import { afterEach, beforeEach, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// Signing, hooks, and merge settings in a developer's git config can fail these commits, and a variable such as
// `GIT_DIR` would turn them to another repository.
const own = Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_"));
const ENV = { ...Object.fromEntries(own), GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_NOSYSTEM: "1" };
const SCRIPT = join(import.meta.dir, "check-taken-sentences.ts");
const CONTRACT = "docs/portable-contract.md";
const WIRE = "docs/host-wire-protocol.md";
const PROMISES = "docs/promises.md";

const README = `# Eidnara

It is small.

## Install

It keeps your settings file. A file that is a link stays one, and
nothing follows it. Run it as \`a. B\` says:

- Each item is read. So is this one.

| word | action |
|---|---|
| \`denied\` | Stop. Do not resend. |

\`\`\`bash
host start
\`\`\`

## Leave

Nothing stays behind.
`;

let root: string;
const git = (...args: string[]) => {
    const identity = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
    const ran = spawnSync("git", [...identity, ...args], { cwd: root, encoding: "utf8", env: ENV });
    expect(ran.stderr + ran.status).toEndWith("0");
    return ran.stdout.trim();
};
const commit = (files: Record<string, string | undefined>, message = "a change") => {
    for (const [name, text] of Object.entries(files)) {
        if (text === undefined) rmSync(join(root, name));
        else writeFileSync(join(root, name), text);
    }
    git("add", "-A");
    git("commit", "-q", "-m", message);
};
const check = (body = "") => {
    const args = [SCRIPT, "main", "HEAD"];
    const ran = spawnSync(process.execPath, args, { cwd: root, encoding: "utf8", env: { ...ENV, PR_BODY: body } });
    const ids = [...ran.stdout.matchAll(/^ {2}Sentence ([0-9a-f]{8}):/gm)].map((found) => found[1] ?? "");
    const was = [...ran.stdout.matchAll(/^ {2}was: (.*)\n {2}now: (.*)$/gm)].map((found) => [found[1], found[2]]);
    return { status: ran.status, said: ran.stdout, ids, was };
};

beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "taken-sentences-"));
    mkdirSync(join(root, "docs"));
    git("init", "-q", "-b", "main");
    commit({
        "README.md": README,
        [CONTRACT]: "# Contract\n\nThe settings file is kept where it is a link. Each answer has an id.\n",
        [WIRE]: "A frame has a length.\n",
        [PROMISES]: "# Promises\n\n- It keeps your settings file.\n",
        "docs/other.md": "It is free.\n",
    });
    git("checkout", "-q", "-b", "change");
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

test("a new sentence, a new line width and another page take nothing away", () => {
    const wrapped = README.replace("link stays one, and\nnothing", "link stays\none, and nothing").replace("## Leave", "It is new.\n\n## Leave");
    commit({ "README.md": wrapped, "docs/other.md": "It is not.\n" });
    expect(check()).toMatchObject({ status: 0, was: [] });
});

test("an altered sentence is named with its new words until a line gives its reason", () => {
    commit({ "README.md": README.replace("It keeps your", "It may keep your") });
    // `printf 'README.md\nInstall\nIt keeps your settings file.' | sha256sum`
    const id = "4888bfa4";
    const was = [["It keeps your settings file.", "It may keep your settings file."]];
    expect(check()).toMatchObject({ status: 1, ids: [id], was });
    for (const none of [`Sentence ${id}:`, `Sentence ${id}:\r\nmore`, "Sentence 00000000: another's reason", `it has ${id}`]) {
        expect(check(none).status).toBe(1);
    }
    expect(check(`Words\r\n\r\n- Sentence \`${id}\`: a reason\r\n`)).toMatchObject({ status: 0, ids: [id], was });
    git("commit", "-q", "--allow-empty", "-m", `Say why\n\nSentence ${id}: a reason`);
    expect(check().status).toBe(0);
});

test("words that two pages share are named on each, and one line of reason can name both", () => {
    const change = (page: string) => page.replace("It keeps your", "It may keep your");
    commit({ "README.md": change(README), [PROMISES]: "# Promises\n\n- It may keep your settings file.\n" });
    const { status, ids } = check();
    expect([status, ids.length]).toEqual([1, 2]);
    for (const one of ids) expect(check(`Sentence ${one}: a reason`).status).toBe(1);
    expect(check(`Sentence ${ids.join(", ")}: a reason`).status).toBe(0);
});

test("each kind of sentence is named where it goes, and one that is moved as well", () => {
    const none = "(nothing stands in its place)";
    const moved = README.replace("It is small.\n\n", "").replace("Nothing stays", "It is small.\n\nNothing stays");
    for (const [page, was] of [
        [README.replace(" So is this one.", ""), [["So is this one.", none]]],
        [README.replace("Do not resend.", "Resend."), [["Do not resend.", "Resend."]]],
        [README.replace("host start", "host restart"), [["host start", "host restart"]]],
        [README.replace("Each item", "Each\tone"), [["Each item is read.", "Each one is read."]]],
        [
            README.replace("## Leave", "## Leave it"),
            [
                ["## Leave", "## Leave it"],
                ["Nothing stays behind.", '(the same words, under "Eidnara > Leave it")'],
            ],
        ],
        [README.replace(/^\| `denied.*\n/m, ""), [["`denied`", none], ["Stop.", none], ["Do not resend.", none]]],
        [README.replace(" says:", " says now:"), [["Run it as `a. B` says:", "Run it as `a. B` says now:"]]],
        [moved, [["It is small.", '(the same words, under "Eidnara > Leave")']]],
    ] as const) {
        commit({ "README.md": page });
        expect(check()).toMatchObject({ status: 1, was });
        git("reset", "-q", "--hard", "main");
    }
});

test("a page that goes loses each sentence, and two that go owe two reasons", () => {
    commit({ [CONTRACT]: undefined, [WIRE]: "A frame has a kind.\n" });
    const { status, ids, was } = check();
    expect([status, ids.length, was.at(-1)]).toEqual([1, 4, ["A frame has a length.", "A frame has a kind."]]);
    expect(check(ids.slice(1).map((id) => `Sentence ${id}: gone`).join("\n")).status).toBe(1);
    expect(check(ids.map((id) => `Sentence ${id}: gone`).join("\n")).status).toBe(0);
});

test("a sentence of another page that still says the old words is shown first, and fails nothing", () => {
    commit({ "README.md": README.replace("A file that is a link stays one, and\nnothing follows it. ", "") });
    const { ids, said } = check();
    const near = said.split("\n").filter((line) => line.startsWith("  near, "));
    expect(near).toHaveLength(2);
    expect(near[0]).toEndWith(`: ${CONTRACT}, "Contract": The settings file is kept where it is a link.`);
    expect(check(ids.map((id) => `Sentence ${id}: said on the other page`).join("\n")).status).toBe(0);
});

test("a new sentence in a section that binds clients is shown for its author, and fails nothing", () => {
    const contract = (rule: string, change: string, other: string) =>
        `# Contract\n\n## Client rules\n\n- It waits.${rule}\n\n## Evolution\n\nAnswers are open.${change}\n\n## Bind\n\nIt binds.${other}\n`;
    git("checkout", "-q", "main");
    commit({ [CONTRACT]: contract("", "", "") });
    git("checkout", "-q", "-B", "change");
    const text = contract(" It discards an empty key.", " A word may change.", " It binds once.");
    commit({ [CONTRACT]: text, "README.md": README.replace("It is small.", "It is small.\n\n## Evolution\n\nIt grows.") });
    const { status, said } = check();
    expect(status).toBe(0);
    expect(said).toStartWith(
        "New sentences of the contract. Say of each which versions' clients it binds:\n" +
            '  "Client rules": It discards an empty key.\n  "Evolution": A word may change.\n0 sentences',
    );
});

test("only what the change itself takes is named, whatever landed beside it", () => {
    commit({ "README.md": README.replace("It is small.", "It is tiny."), [WIRE]: "A frame has a kind.\n" });
    git("checkout", "-q", "main");
    // The target took the same words as one commit of its own, as where the change below this one was squashed.
    commit({ [CONTRACT]: "# Contract\n\nIt landed beside the change.\n", [WIRE]: "A frame has a kind.\n" });
    git("checkout", "-q", "change");
    expect(check().was).toEqual([["It is small.", "It is tiny."]]);
});

test("words that stand are named where a heading or a comment takes them from their reader", () => {
    const contract = (text: string) => `# Contract\n\n## Client rules\n\n${text}\n`;
    const rule = "The client must wait.";
    git("checkout", "-q", "main");
    commit({ [CONTRACT]: contract(rule) });
    git("checkout", "-q", "-B", "change");
    for (const [text, was] of [
        [`## Examples\n\n${rule}`, [[rule, '(the same words, under "Contract > Examples")']]],
        [`### Examples\n\n${rule}`, [[rule, '(the same words, under "Contract > Client rules > Examples")']]],
        [`# Old words\n\n## Client rules\n\n${rule}`, [[rule, '(the same words, under "Old words > Client rules")']]],
        [`<!--\n\n${rule}\n\n-->`, [[rule, "(nothing stands in its place)"]]],
        [`It waits. <!-- ${rule} --> It acts.`, [[rule, "It waits."]]],
        [`A comment begins with \`<!--\`.\n\n${rule} <!-- a note -->`, []],
        [`\`\`\`html\n<!--\n\`\`\`\n\n${rule}`, []],
    ] as const) {
        commit({ [CONTRACT]: contract(text) });
        expect(check()).toMatchObject({ was });
        git("reset", "-q", "--hard", "main");
    }
});

test("equal sentences, footnotes and the spaces of code each count for themselves", () => {
    const text = (one: string, other: string) => `${one}\n\n[^a]: Stop.\n[^b]: Wait.\n\n${other}`;
    const page = (body: string) => `# Eidnara\n\n${body}\n`;
    const yaml = "```yaml\npolicy:\n  enabled: false\n```";
    git("checkout", "-q", "main");
    commit({ "README.md": page(text("Follow no link.", "Follow no link. It is `a  b`.")), [WIRE]: page(yaml) });
    git("checkout", "-q", "-B", "change");
    commit({ "README.md": page("It is `a b`."), [WIRE]: page(yaml.replace("  enabled", "enabled")) });
    const { ids, was } = check();
    const old = ["Follow no link.", "[^a]: Stop.", "[^b]: Wait.", "Follow no link.", "It is `a  b`.", "  enabled: false"];
    expect(was.map(([words]) => words)).toEqual(old);
    expect(new Set(ids).size).toBe(6);
});
