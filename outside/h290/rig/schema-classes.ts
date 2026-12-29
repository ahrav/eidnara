// Outside seat h290: the schema's keys by what their default is, and which of them the product's own list calls without effect.
// usage: bun outside/h290/rig/schema-classes.ts  ->  counts, then one line a key
import { readFileSync } from "node:fs";

const leaves = readFileSync("outside/h290/tables/schema-leaves.tsv", "utf8").split("\n").filter(Boolean).map((line) => line.split("\t"));
const source = readFileSync("packages/opencode-plugin/src/config/keys-without-effect.ts", "utf8");
const list = source.slice(source.indexOf("KEYS_WITHOUT_EFFECT"), source.indexOf("];"));
const inert = [...list.matchAll(/"([a-zA-Z_.]+)"/g)].map((m) => m[1] as string);
const isInert = (path: string) => inert.some((key) => path === key || path.startsWith(`${key}.`));
const rows = leaves
    .filter(([path, type]) => path !== "$schema" && !(type === "object" && leaves.some(([other]) => (other as string).startsWith(`${path}.`))))
    .map(([path = "", type = "", byDefault = "", bounds = "", text = ""]) => {
        const kind = byDefault === "true" ? "on" : byDefault === "false" ? "off" : byDefault === "(none)" || byDefault === "null" ? "unset" : /^-?[0-9.]+$/.test(byDefault) ? "number" : "value";
        return { path, type, byDefault, bounds, kind, inert: isInert(path), userOnly: /USER-LEVEL ONLY|User-only|user-level only|Only user configuration/i.test(text) };
    });
const count = (test: (row: (typeof rows)[number]) => boolean) => rows.filter(test).length;
console.log(`keys ${rows.length}; on ${count((r) => r.kind === "on")} (without effect ${count((r) => r.kind === "on" && r.inert)}); off ${count((r) => r.kind === "off")} (without effect ${count((r) => r.kind === "off" && r.inert)}); number ${count((r) => r.kind === "number")} (without effect ${count((r) => r.kind === "number" && r.inert)}); other value ${count((r) => r.kind === "value")} (without effect ${count((r) => r.kind === "value" && r.inert)}); unset ${count((r) => r.kind === "unset")} (without effect ${count((r) => r.kind === "unset" && r.inert)}); without effect in all ${count((r) => r.inert)}`);
for (const row of rows) console.log([row.path, row.type, row.byDefault, row.kind, row.inert ? "without effect" : "read", row.userOnly ? "user file alone" : ""].join("\t"));
