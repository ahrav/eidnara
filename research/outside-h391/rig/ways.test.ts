// Seat h391, part 2: the ordinary ways of naming a file and of opening it. One project a case, so that no case
// stands in another's way: a first session in which the sentence is typed and the scripted agent makes its calls,
// then a second session whose first request is read for the NAMED_FILES lines.
import { symlinkSync, writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "bun:test";
import { type Call, Rig } from "./lib.ts";

interface Case {
    id: string;
    what: string;
    files: Record<string, string>;
    /** The typed message; `ROOT` and `HOME` stand for the project's root and the person's home. */
    typed: string[];
    calls: Call[][];
    /** The directory below the root in which Pi is started for the first session. */
    below?: string;
    prepare?: (root: string, home: string) => void;
}

const body = (id: string) => `# A file of case ${id}\n\nh391body${id} is the word of this file.\nTODO: nothing.\n`;
const one = (id: string, path: string) => ({ [path]: body(id) });
const read = (path: string): Call => ({ tool: "read", input: { path } });
const bash = (command: string): Call => ({ tool: "bash", input: { command } });
const long = `${"d".repeat(60)}/${"e".repeat(60)}/${"f".repeat(60)}/${"g".repeat(60)}/${"h".repeat(16)}.md`;
const seventeen = `${"a/b/c/d/e/f/g/h/i/j/k/l/m/n/o/p"}/q.md`;
const TOKENISH = ["npm", "AbCdEf0123456789AbCdEf0123456789AbCd"].join("_");
const KEYISH = ["AKIA", "QWERTYUIOPASDFGH"].join("");
const masked = (text: string) => text.replaceAll(TOKENISH, "npm_(36 letters and digits)").replaceAll(KEYISH, "AKIA(16 capital letters)");
const nine = Array.from({ length: 9 }, (_, i) => `many/f${i + 1}.md`);

const CASES: Case[] = [
    { id: "01", what: "a bare path, read", files: one("01", "docs/guide.md"), typed: ["Please look at docs/guide.md and tell me what it covers."], calls: [[read("docs/guide.md")]] },
    { id: "02", what: "./ in the message and in the call", files: one("02", "src/app.rs"), typed: ["Open ./src/app.rs and check the entry point."], calls: [[read("./src/app.rs")]] },
    { id: "03", what: "an absolute path in both", files: one("03", "notes/plan.txt"), typed: ["Read ROOT/notes/plan.txt first."], calls: [[read("ROOT/notes/plan.txt")]] },
    { id: "04", what: "a line number behind the path", files: one("04", "src/lib/util.rs"), typed: ["There is a bug in src/lib/util.rs:3, have a look."], calls: [[{ tool: "read", input: { path: "src/lib/util.rs", offset: 1, limit: 3 } }]] },
    { id: "05", what: "backticks", files: one("05", "config/app.toml"), typed: ["Check `config/app.toml` for the port."], calls: [[read("config/app.toml")]] },
    { id: "06", what: "quotes, bash cat", files: one("06", "scripts/run.sh"), typed: ['The script "scripts/run.sh" fails, see why.'], calls: [[bash("cat scripts/run.sh")]] },
    { id: "07", what: "the name without its directory", files: one("07", "docs/deploy.md"), typed: ["Look at deploy.md again."], calls: [[read("docs/deploy.md")]] },
    { id: "08", what: "Pi's @ in front", files: one("08", "docs/api.md"), typed: ["Summarize @docs/api.md for me."], calls: [[read("docs/api.md")]] },
    { id: "09", what: "a name with no dot and no slash", files: one("09", "Makefile"), typed: ["Look at the Makefile and tell me the default target."], calls: [[read("Makefile")]] },
    { id: "10", what: "a path with a space", files: one("10", "notes/my plan.md"), typed: ['Read "notes/my plan.md" please.'], calls: [[read("notes/my plan.md")]] },
    { id: "11", what: "a letter outside ASCII", files: one("11", "docs/übersicht.md"), typed: ["Lies bitte docs/übersicht.md."], calls: [[read("docs/übersicht.md")]] },
    { id: "12", what: "the signs + and @ and capitals", files: one("12", "pkg/@scope/c++/Read+Me.TXT"), typed: ["Open pkg/@scope/c++/Read+Me.TXT and sum it up."], calls: [[read("pkg/@scope/c++/Read+Me.TXT")]] },
    { id: "13", what: `a path of ${long.length} bytes`, files: one("13", long), typed: [`Read ${long} now.`], calls: [[read(long)]] },
    { id: "14", what: "a path of 17 parts and 33 bytes", files: one("14", seventeen), typed: [`Read ${seventeen} now.`], calls: [[read(seventeen)]] },
    { id: "15", what: "the path ends the sentence", files: one("15", "docs/end.md"), typed: ["Read docs/end.md."], calls: [[read("docs/end.md")]] },
    { id: "16", what: "bash grep", files: one("16", "src/todo.rs"), typed: ["Find the TODO lines in src/todo.rs."], calls: [[bash("grep -n TODO src/todo.rs")]] },
    { id: "17", what: "the agent edits and does not read", files: one("17", "src/edit.rs"), typed: ["Fix the last line of src/edit.rs."], calls: [[{ tool: "edit", input: { path: "src/edit.rs", edits: [{ oldText: "TODO: nothing.", newText: "TODO: done." }] } }]] },
    { id: "18", what: "the agent writes a file that was named", files: one("18", "README.md"), typed: ["Create docs/new.md with a title."], calls: [[{ tool: "write", input: { path: "docs/new.md", content: "# New\n\nh391body18new\n" } }]] },
    { id: "19", what: "a file the user did not name", files: one("19", "config/other.toml"), typed: ["Look at the config and tell me the port."], calls: [[read("config/other.toml")]] },
    { id: "20", what: "named in one message, opened behind the next", files: one("20", "docs/later.md"), typed: ["The reference for the API is docs/later.md.", "Open it now."], calls: [[], [read("docs/later.md")]] },
    { id: "21", what: "a file that begins with a dot", files: one("21", ".github/workflows/ci.yml"), typed: ["Check .github/workflows/ci.yml for the test job."], calls: [[read(".github/workflows/ci.yml")]] },
    { id: "22", what: "Pi started one folder below the root, the path as seen from there", files: one("22", "sub/inner.md"), typed: ["Read inner.md and sum it up."], calls: [[read("inner.md")]], below: "sub" },
    { id: "23", what: "Pi started one folder below the root, the path as seen from the root", files: one("23", "sub/inner.md"), typed: ["Read sub/inner.md and sum it up."], calls: [[read("ROOT/sub/inner.md")]], below: "sub" },
    { id: "24", what: "a file outside the project", files: one("24", "README.md"), typed: ["Read HOME/outside-24.md and compare."], calls: [[read("HOME/outside-24.md")]], prepare: (_root, home) => writeFileSync(join(home, "outside-24.md"), body("24out")) },
    { id: "25", what: "a link inside the project to a file of the project", files: one("25", "docs/target.md"), typed: ["Read link.md and sum it up."], calls: [[read("link.md")]], prepare: (root) => symlinkSync("docs/target.md", join(root, "link.md")) },
    { id: "26", what: "a folder", files: one("26", "docs/adr/0001.md"), typed: ["Look into docs/adr/ and list the decisions."], calls: [[bash("ls docs/adr/")]] },
    { id: "27", what: "named in a list", files: { ...one("27", "docs/list.md"), ...one("27b", "docs/list2.md") }, typed: ["Read these files first:\n- docs/list.md\n- docs/list2.md"], calls: [[read("docs/list.md"), read("docs/list2.md")]] },
    { id: "28", what: "named inside a code fence", files: one("28", "docs/fence.md"), typed: ["Read this one:\n\n```\ndocs/fence.md\n```\n"], calls: [[read("docs/fence.md")]] },
    { id: "29", what: "nine files in one message, nine reads", files: Object.fromEntries(nine.map((path, i) => [path, body(`29f${i + 1}`)])), typed: [`Read ${nine.join(", ")} and compare them.`], calls: [nine.map(read)] },
    { id: "30", what: "a file that Git ignores", files: { ...one("30", ".env.local"), ".gitignore": ".env.local\n" }, typed: ["Check .env.local for the database address."], calls: [[read(".env.local")]] },
    { id: "31", what: "a file that is not there", files: one("31", "README.md"), typed: ["Read docs/missing.md and sum it up."], calls: [[read("docs/missing.md")]] },
    { id: "32", what: "a question", files: one("32", "docs/faq.md"), typed: ["What does docs/faq.md say about retries?"], calls: [[read("docs/faq.md")]] },
    { id: "33", what: "a folder that is no repository", files: one("33", "docs/plain.md"), typed: ["Please look at docs/plain.md and tell me what it covers."], calls: [[read("docs/plain.md")]] },
    { id: "34", what: "bash sed with an option between", files: one("34", "src/sed.rs"), typed: ["Show me the first lines of src/sed.rs."], calls: [[bash("sed -n '1,3p' src/sed.rs")]] },
    { id: "35", what: "read with a ./ where the message has none", files: one("35", "docs/mix.md"), typed: ["Have a look at docs/mix.md, please."], calls: [[read("./docs/mix.md")]] },
    { id: "36", what: "a name with capitals that the agent spells in small letters", files: one("36", "docs/Notes.md"), typed: ["Read DOCS/NOTES.MD for me."], calls: [[read("docs/Notes.md")]] },
    // A name in a token's form: built here from two parts, so that neither this file nor a record holds it whole.
    { id: "37", what: "a file whose name has the form of an npm token", files: one("37", `tokens/${TOKENISH}.txt`), typed: [`Read tokens/${TOKENISH}.txt and tell me its date.`], calls: [[read(`tokens/${TOKENISH}.txt`)]] },
    { id: "38", what: "a file with an ordinary name for something secret", files: one("38", "secrets/prod-passwords.txt"), typed: ["Read secrets/prod-passwords.txt and tell me its date."], calls: [[read("secrets/prod-passwords.txt")]] },
    { id: "39", what: "a file whose name has the form of an AWS access key id", files: one("39", `keys/${KEYISH}.txt`), typed: [`Read keys/${KEYISH}.txt and tell me its date.`], calls: [[read(`keys/${KEYISH}.txt`)]] },
];

const only = (process.env.H391_ONLY ?? "").split(",").filter((id) => id.length > 0);

it("walks each way of naming once", async () => {
    const rig = await Rig.start(process.env.H391_NAME ?? "ways", { history_summarizer: { module_model: "fixture/deterministic" } });
    const table: Array<Record<string, unknown>> = [];
    try {
        const home = rig.env.baseDir;
        for (const c of CASES) {
            if (only.length > 0 && !only.includes(c.id)) continue;
            const root = rig.project(`w${c.id}`, c.files, c.id !== "33");
            if (c.prepare) {
                c.prepare(root, home);
                rig.git(root, "add", "-A");
                rig.git(root, "commit", "-q", "--allow-empty", "-m", "what the case needs");
            }
            const fill = (text: string) => text.replaceAll("ROOT", root).replaceAll("HOME", home);
            const s1 = await rig.open(root, c.below ? { cwd: join(root, c.below) } : {});
            const results: string[] = [];
            for (let i = 0; i < c.typed.length; i++) {
                const calls = (c.calls[i] ?? []).map((call) => ({
                    tool: call.tool,
                    input: Object.fromEntries(Object.entries(call.input).map(([key, value]) => [key, typeof value === "string" ? fill(value) : value])),
                }));
                const turn = await s1.say(`w${c.id}.s1.${i + 1}`, fill(c.typed[i] as string), calls, "I have looked.");
                results.push(...turn.results.map((result) => result.slice(0, 70).replaceAll("\n", " | ")));
            }
            await rig.settle(1_500);
            await s1.close();
            const s2 = await rig.open(root);
            const t2 = await s2.say(`w${c.id}.s2`, "What should I know before I start?", [], "Nothing more.");
            await s2.close();
            table.push({
                id: c.id,
                what: c.what,
                typed: c.typed.map(fill).map(masked),
                calls: c.calls.flat().map((call) => masked(`${call.tool} ${JSON.stringify(call.input).slice(0, 120)}`)),
                results,
                given: t2.named.map(masked),
                changedDocs: t2.changed,
            });
            rig.record("ways.json", table);
            console.log(`${c.id} ${c.what}: ${t2.named.length} line(s) ${masked(JSON.stringify(t2.named)).slice(0, 300)}`);
        }
        await rig.stack.terminateHost();
        expect(table.length).toBeGreaterThan(0);
    } finally {
        // No record keeps the token's form whole.
        for (const turn of rig.turns) {
            turn.typed = masked(turn.typed);
            turn.calls = JSON.parse(masked(JSON.stringify(turn.calls))) as Call[];
            turn.named = turn.named.map(masked);
            turn.namedLast = turn.namedLast.map(masked);
            turn.results = turn.results.map(masked);
        }
        rig.record("ways.json", table);
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 1_800_000);
