// Names each sentence of the pages a user relies on that a change takes away or alters, the old words beside the new
// ones, and fails where neither the pull request's description nor a commit's message holds a line of reason for one.
// Two hints for the reader fail nothing: the two sentences of the other pages nearest to the old words, which may still
// say them, and each new sentence of the contract's sections that bind the clients of every version.
// Usage: `PR_BODY=... bun scripts/check-taken-sentences.ts <base> <head>`.

const CONTRACT = "docs/portable-contract.md";
export const PAGES = ["README.md", CONTRACT, "docs/host-wire-protocol.md", "docs/promises.md"];

export interface Unit {
    /** Of its page, its heading, its words, and its count among the same words there from the second one on. */
    id: string;
    page: string;
    heading: string;
    /** The headings above it, from the page's own down to `heading`: the same words under others are another unit. */
    path: string;
    text: string;
    /** Whether it is a sentence of the text, and no heading or line of a code block. */
    prose: boolean;
}

/** A sentence ends at `.`, `?` or `!` outside backticks, ahead of a space and the start of another one. */
function sentences(text: string): string[] {
    const masked = text.replace(/`[^`]*`/g, (word) => `\`${"x".repeat(word.length - 2)}\``);
    const ends = [...masked.matchAll(/[.?!][*"')\]]*(?= [*"'([]*[A-Z0-9`])/g)].map((end) => end.index + end[0].length);
    return [0, ...ends].map((start, at) => text.slice(start, ends[at]).trim()).filter((sentence) => sentence !== "");
}

/** The page's sentences in their order, however they are wrapped. A heading and a line of a code block are one each. */
export function units(page: string, content: string): Unit[] {
    const found: Unit[] = [];
    const [above, counts]: [string[], Map<string, number>] = [[], new Map()];
    let [heading, fence, paragraph, isHidden] = ["", "", "", false];
    const add = (text: string, prose = false) => {
        const key = `${page}\n${heading}\n${text}`;
        const count = (counts.get(key) ?? 0) + 1;
        counts.set(key, count);
        const hash = new Bun.CryptoHasher("sha256").update(count > 1 ? `${key}\n${count}` : key);
        found.push({ id: hash.digest("hex").slice(0, 8), page, heading, path: above.join(" > "), text, prose });
    };
    const flush = () => {
        const spaced = paragraph.replace(/`[^`]*`|\s+/g, (piece) => (piece.startsWith("`") ? piece : " "));
        for (const text of sentences(spaced)) add(text, true);
        paragraph = "";
    };
    /** What of a line stands in no comment, which no reader sees. A comment can end on a later line. */
    const shown = (rest: string): string => {
        const ahead = isHidden ? "" : (/^(?:`[^`]*`|(?!<!--)[^])*/.exec(rest)?.[0] ?? "");
        if (ahead === rest) return ahead;
        const end = rest.indexOf("-->", ahead.length);
        isHidden = end < 0;
        return isHidden ? ahead : ahead + shown(rest.slice(end + 3));
    };
    for (const raw of content.split("\n")) {
        const line = (fence === "" ? shown(raw) : raw).trim();
        const sign = /^(`{3,}|~{3,})/.exec(line)?.[1] ?? "";
        if (fence !== "" ? line === sign && sign.startsWith(fence) : sign !== "") {
            flush();
            fence = fence === "" ? sign : "";
        } else if (fence !== "") {
            if (line !== "") add(raw);
        } else if (/^#{1,6} /.test(line)) {
            flush();
            heading = line.replace(/^#+ /, "");
            above.splice(line.indexOf(" ") - 1, above.length, heading);
            add(line);
        } else {
            // A blank line, a list's item, a footnote and each cell of a table's row begin anew.
            if (line === "" || /^([-*+]|\d+\.) |^\||^\[\^[^\]]+\]:/.test(line)) flush();
            for (const cell of line.startsWith("|") ? line.split(/(?<!\\)\|/) : []) {
                paragraph = /^[-: ]*$/.test(cell) ? "" : cell;
                flush();
            }
            if (!line.startsWith("|")) paragraph += ` ${line.replace(/^([-*+]|\d+\.) /, "")}`;
        }
    }
    flush();
    return found;
}

export type Taken = Unit & { now: string };

const words = (text: string) => new Set(text.toLowerCase().match(/`[^`]*`|[\w^]+/g));

/** The units of `before` outside the longest common run of both pages, so one that is moved is among them. */
export function taken(before: Unit[], after: Unit[]): Taken[] {
    const width = after.length + 1;
    const common = new Uint16Array((before.length + 1) * width);
    const same = (i: number, j: number) => before[i]?.text === after[j]?.text && before[i]?.path === after[j]?.path;
    const at = (i: number, j: number) => common[i * width + j] ?? 0;
    for (let i = before.length - 1; i >= 0; i -= 1) {
        for (let j = after.length - 1; j >= 0; j -= 1) {
            common[i * width + j] = same(i, j) ? at(i + 1, j + 1) + 1 : Math.max(at(i + 1, j), at(i, j + 1));
        }
    }
    const found: Taken[] = [];
    let [gone, come]: [Unit[], Unit[]] = [[], []];
    const close = () => {
        for (const unit of gone) {
            const old = words(unit.text);
            const shared = (one: Unit) => [...words(one.text)].filter((word) => old.has(word)).length;
            const nearest = come.toSorted((one, other) => shared(other) - shared(one))[0];
            const moved = after.find((one) => one.text === unit.text && one.path !== unit.path);
            const heir = nearest?.text ?? "(nothing stands in its place)";
            found.push({ ...unit, now: moved ? `(the same words, under "${moved.path}")` : heir });
        }
        [gone, come] = [[], []];
    };
    for (let [i, j] = [0, 0]; i < before.length || j < after.length; ) {
        if (i < before.length && j < after.length && same(i, j)) {
            close();
            [i, j] = [i + 1, j + 1];
        } else if (j >= after.length || (i < before.length && at(i + 1, j) >= at(i, j + 1))) {
            gone.push(before[i] as Unit);
            i += 1;
        } else {
            come.push(after[j] as Unit);
            j += 1;
        }
    }
    close();
    return found;
}

/**
 * For each text, the two sentences of `pool` nearest to it: the cosine of both bags of words, each word weighed by how few
 * units hold it. There is no cut, since a sentence that says the same in other words scores low: the reader judges.
 */
export function twins(pool: Unit[]): (text: string) => (Unit & { score: number })[] {
    const bag = (text: string) => text.toLowerCase().match(/`[^`]*`|[a-z0-9][\w.-]{2,}/g) ?? [];
    const bags = pool.map((unit) => bag(unit.text));
    const holders = new Map<string, number>();
    for (const word of bags.flatMap((held) => [...new Set(held)])) holders.set(word, (holders.get(word) ?? 0) + 1);
    const vector = (held: string[]) => {
        const weighed = new Map<string, number>();
        for (const word of held) {
            const rare = Math.log((pool.length + 1) / ((holders.get(word) ?? 0) + 1));
            weighed.set(word, (weighed.get(word) ?? 0) + rare);
        }
        const length = Math.hypot(...weighed.values()) || 1;
        return new Map([...weighed].map(([word, value]) => [word, value / length]));
    };
    const vectors = bags.map(vector);
    return (text) => {
        const own = [...vector(bag(text))];
        const score = (at: number) => own.reduce((sum, [word, value]) => sum + value * (vectors[at]?.get(word) ?? 0), 0);
        const scored = pool.map((unit, at) => ({ ...unit, score: score(at) }));
        return scored.sort((one, other) => other.score - one.score).slice(0, 2);
    };
}

/** The ids that a line `Sentence <id>: <reason>` names, with a reason behind the colon; it can name several, with commas. */
export function reasoned(text: string): Set<string> {
    const lines = text.matchAll(/^[ \t>*-]*sentence ((?:`?[0-9a-f]{8}`?(?:, ?)?)+):[ \t]*\S/gim);
    return new Set([...lines].flatMap((line) => line[1]?.match(/[0-9a-f]{8}/gi) ?? []));
}

function git(cwd: string | undefined, args: string[]): string {
    const { exitCode, stdout, stderr } = Bun.spawnSync(["git", ...args], { cwd });
    if (exitCode !== 0) throw new Error(`git ${args.join(" ")} exited ${exitCode}: ${stderr}`);
    return stdout.toString();
}

function unitsAt(commit: string, page: string, cwd?: string): Unit[] {
    const listed = git(cwd, ["ls-tree", "--name-only", commit, "--", page]) !== "";
    return listed ? units(page, git(cwd, ["show", `${commit}:${page}`])) : [];
}

/** The contract's sections on what a client does and on how a version changes: a new sentence there can bind old clients. */
const BINDING = new Set(["Client rules", "Evolution"]);

/** What the commits of `head` take from the pages of `base`, and what they add to those sections. A page that goes loses each. */
export function between(base: string, head: string, cwd?: string): { named: Taken[]; binding: Unit[] } {
    const from = git(cwd, ["merge-base", base, head]).trim();
    const changed = PAGES.filter((page) => git(cwd, ["diff", "--name-only", from, head, "--", page]) !== "");
    const pages = changed.map((page) => ({ page, before: unitsAt(from, page, cwd), after: unitsAt(head, page, cwd) }));
    return {
        named: pages.flatMap(({ page, before, after }) => {
            // What the target no longer says either, this change does not take from it.
            const stands = new Set(unitsAt(base, page, cwd).map(({ path, id }) => path + id));
            return taken(before, after).filter(({ path, id }) => stands.has(path + id));
        }),
        binding: pages.flatMap(({ before, after }) => {
            const stood = new Set(before.map(({ text }) => text));
            return after.filter((one) => one.page === CONTRACT && BINDING.has(one.heading) && !stood.has(one.text));
        }),
    };
}

if (import.meta.main) {
    const [base, head] = process.argv.slice(2);
    if (base === undefined || head === undefined) {
        console.error("usage: PR_BODY=... bun scripts/check-taken-sentences.ts <base> <head>");
        process.exit(2);
    }
    const messages = git(undefined, ["log", "--format=%B", `${base}..${head}`]);
    const given = reasoned(`${process.env.PR_BODY ?? ""}\n${messages}`);
    const { named, binding } = between(base, head);
    for (const page of new Set(named.map((one) => one.page))) {
        const others = PAGES.filter((other) => other !== page);
        const nearest = twins(others.flatMap((other) => unitsAt(head, other)).filter((unit) => unit.prose));
        for (const { id, heading, text, now } of named.filter((one) => one.page === page)) {
            console.log(`${page}, "${heading}"\n  was: ${text}\n  now: ${now}`);
            for (const twin of nearest(text)) {
                console.log(`  near, ${twin.score.toFixed(2)}: ${twin.page}, "${twin.heading}": ${twin.text}`);
            }
            console.log(`  Sentence ${id}:${given.has(id) ? " has its reason" : ""}\n`);
        }
    }
    if (binding.length > 0) console.log("New sentences of the contract. Say of each which versions' clients it binds:");
    for (const { heading, text } of binding) console.log(`  "${heading}": ${text}`);
    const owed = new Set(named.map(({ id }) => id).filter((id) => !given.has(id))).size;
    console.log(`${named.length} sentences taken away or altered, ${owed} without a line of reason`);
    if (owed > 0) {
        console.error(
            "For each, a line `Sentence <id>: <reason>` in the description or in a commit's message says what the old " +
                "words forbade and why the new ones allow nothing more.",
        );
        process.exit(1);
    }
}
