// h228: the `principal` that the plugins' own loader reads from a user file, byte by byte
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { loadPluginConfig } from "/data/tsw/checkout/packages/opencode-plugin/src/config/index";
const base = process.argv[2];
const cases: [string, string, Record<string, string>?][] = JSON.parse(process.argv[3]);
for (const [label, text, files] of cases) {
    const xdg = mkdtempSync(join(base, "cfg-"));
    mkdirSync(join(xdg, "eidnara"), { recursive: true });
    for (const [name, content] of Object.entries(files ?? {})) writeFileSync(join(xdg, "eidnara", name), content);
    writeFileSync(join(xdg, "eidnara", "eidnara.jsonc"), text.replaceAll("$DIR", join(xdg, "eidnara")));
    process.env.XDG_CONFIG_HOME = xdg;
    const project = mkdtempSync(join(base, "prj-"));
    let shown: string;
    try {
        const config = loadPluginConfig(project) as { principal?: string | null };
        const p = config.principal;
        shown = p === undefined ? "unset" : p === null ? "null(refused)" : `${JSON.stringify(p)} hex=${Buffer.from(p, "utf8").toString("hex")} bytes=${Buffer.byteLength(p)}`;
    } catch (error) {
        shown = `threw ${(error as Error).message.slice(0, 160)}`;
    }
    console.log(`${label}\t${shown}`);
}
