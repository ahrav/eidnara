#!/usr/bin/env bun
/**
 * h704 snoop: keeps a hard link to each file that appears in the places where the day's ledger shows files that are
 * made and removed again, so that their last bytes can be read after the product has removed them.
 *
 *   bun snoop.ts <tmpRootOfTheDay> <keepDir>
 *
 * It looks at the places in a loop without a pause and links what it has not linked yet. A link holds the file's
 * bytes as they stand when the product removes its own name. It writes nothing below the day's directories but the
 * link count of the files it keeps. It ends when the file <keepDir>/stop appears.
 */
import {
    existsSync,
    linkSync,
    lstatSync,
    mkdirSync,
    readdirSync,
    type Stats,
    writeFileSync,
} from "node:fs";
import { join } from "node:path";

const [ROOT, KEEP] = process.argv.slice(2) as [string, string];
mkdirSync(KEEP, { recursive: true });
const seen = new Set<string>();
const log: string[] = [];
let kept = 0;

const list = (dir: string): string[] => {
    try {
        return readdirSync(dir);
    } catch {
        return [];
    }
};

/** Files whose names mark a key, a login or credentials are left alone. */
const isKeyed = (path: string): boolean =>
    /(connection\.json|auth\.json|\.key|\.pem|credential|secret|token)[^/]*$/i.test(path);

function keep(path: string): void {
    let stat: Stats;
    try {
        stat = lstatSync(path);
    } catch {
        return;
    }
    if (stat.isDirectory()) {
        for (const name of list(path)) keep(join(path, name));
        return;
    }
    if (!stat.isFile() || isKeyed(path)) return;
    const id = `${stat.ino}`;
    if (seen.has(`${id} ${path}`)) return;
    seen.add(`${id} ${path}`);
    kept += 1;
    const to = join(KEEP, `${String(kept).padStart(5, "0")}-${id}`);
    try {
        linkSync(path, to);
        log.push(`${new Date().toISOString()}\t${to}\t${path}`);
    } catch (error) {
        log.push(`${new Date().toISOString()}\tNOT LINKED ${String(error).slice(0, 80)}\t${path}`);
    }
}

let written = 0;
for (let turn = 0; ; turn += 1) {
    for (const name of list(ROOT)) {
        const top = join(ROOT, name);
        if (name.startsWith("eidnara-capture-")) keep(top);
        if (!name.startsWith("opencode-e2e-")) continue;
        const eidnara = join(top, "data/eidnara");
        keep(join(eidnara, "model_execution"));
        const context = join(eidnara, "context");
        for (const entry of list(context))
            if (entry.startsWith(".inspect-")) keep(join(context, entry));
        keep(join(context, "kernel/artifacts"));
        keep(join(context, "rpc"));
        keep(join(context, "opened-pi"));
        keep(join(eidnara, "sqlite-tmp"));
    }
    if (log.length !== written) {
        writeFileSync(join(KEEP, "links.tsv"), `${log.join("\n")}\n`);
        written = log.length;
    }
    if (turn % 64 === 0 && existsSync(join(KEEP, "stop"))) break;
}
console.log(`snoop: ${kept} files kept`);
