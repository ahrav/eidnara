// Outside seat h442: for each record of the named catalogs, the witnesses its text names and
// whether each stands at the checkout's head. Reads files only; writes one TSV to stdout.
import { readFileSync, existsSync, readdirSync, statSync } from "node:fs";
import { join, basename } from "node:path";

const root = process.argv[2];
const catalogs = process.argv.slice(3);

function walk(dir: string, out: string[]) {
    for (const name of readdirSync(dir)) {
        if (name === "node_modules" || name === "target" || name === "dist" || name === ".git") continue;
        const path = join(dir, name);
        const stat = statSync(path);
        if (stat.isDirectory()) walk(path, out);
        else out.push(path);
    }
}
const files: string[] = [];
walk(join(root, "packages"), files);
walk(join(root, "crates"), files);
walk(join(root, "scripts"), files);
const tests = files.filter((f) => /\.test\.ts$/.test(f) || /\.rs$/.test(f));
const text = new Map<string, string>();
for (const f of tests) text.set(f, readFileSync(f, "utf8"));
const byBase = new Map<string, string[]>();
for (const f of files) {
    const b = basename(f);
    byBase.set(b, [...(byBase.get(b) ?? []), f]);
}

function nameStands(name: string): boolean {
    // A templated name stands where its longest literal part does.
    const parts = name.split(/\$\{[^}]*\}|\|/).map((p) => p.trim()).filter((p) => p.length >= 12);
    const probe = parts.sort((a, b) => b.length - a.length)[0] ?? name;
    for (const body of text.values()) if (body.includes(probe)) return true;
    return false;
}
function fnStands(name: string): boolean {
    const probe = `fn ${name}(`;
    for (const [f, body] of text) if (f.endsWith(".rs") && body.includes(probe)) return true;
    return false;
}

console.log(["catalog", "record", "status", "kind", "witness", "stands"].join("\t"));
for (const catalog of catalogs) {
    const body = readFileSync(join(root, catalog), "utf8");
    const records = body.split(/^### /m).slice(1);
    for (const record of records) {
        const slug = record.slice(0, record.indexOf("\n")).trim();
        const status = /^Status:\s*(\S+)/m.exec(record)?.[1] ?? "-";
        const flat = record.replace(/\n(?!\n)/g, " ");
        const seen = new Set<string>();
        for (const m of flat.matchAll(/"([^"\n]{12,200})"/g)) {
            const name = m[1];
            // A test name follows a line anchor or a file name within a few characters.
            const before = flat.slice(Math.max(0, m.index - 60), m.index);
            if (!/(:\d+(-\d+)?`?\s*$)|(\.test\.ts`?\s*$)|(\.rs`?\s*$)/.test(before)) continue;
            if (seen.has(name)) continue;
            seen.add(name);
            console.log([catalog, slug, status, "test-name", name, nameStands(name) ? "yes" : "NO"].join("\t"));
        }
        for (const m of flat.matchAll(/`([a-z][a-z0-9]*(?:_[a-z0-9]+){3,})`/g)) {
            const name = m[1];
            if (seen.has(name)) continue;
            seen.add(name);
            console.log([catalog, slug, status, "rust-fn", name, fnStands(name) ? "yes" : "NO"].join("\t"));
        }
        for (const m of flat.matchAll(/`?((?:[\w.-]+\/)*[\w.-]+\.(?:ts|tsx|rs))(?::(\d+))?/g)) {
            const path = m[1];
            const key = `file:${path}`;
            if (seen.has(key)) continue;
            seen.add(key);
            const stands = path.includes("/")
                ? existsSync(join(root, path)) || (byBase.get(basename(path)) ?? []).some((f) => f.endsWith(path))
                : byBase.has(path);
            console.log([catalog, slug, status, "file", path, stands ? "yes" : "NO"].join("\t"));
        }
    }
}
