// Outside seat h290: every leaf of the configuration schema, one line a key.
// usage: bun outside/h290/rig/schema-leaves.ts [schema path]  ->  TSV: path, type, default, bounds, description
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

type Node = Record<string, unknown>;
const schemaPath = resolve(process.argv[2] ?? "assets/eidnara.schema.json");
const root = JSON.parse(readFileSync(schemaPath, "utf8")) as Node;
const rows: string[] = [];
const clean = (text: unknown) => String(text ?? "").replace(/\s+/g, " ").trim();

function typeOf(node: Node): string {
    if (Array.isArray(node.enum)) return `enum(${(node.enum as unknown[]).join("|")})`;
    if (Array.isArray(node.anyOf)) return (node.anyOf as Node[]).map(typeOf).join(" or ");
    if (Array.isArray(node.oneOf)) return (node.oneOf as Node[]).map(typeOf).join(" or ");
    if (node.const !== undefined) return `const(${JSON.stringify(node.const)})`;
    return Array.isArray(node.type) ? (node.type as string[]).join("|") : String(node.type ?? "?");
}

function bounds(node: Node): string {
    const keys = ["minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum", "minLength", "maxLength", "minItems", "maxItems"];
    return keys.filter((key) => node[key] !== undefined).map((key) => `${key}=${node[key]}`).join(" ");
}

function walk(node: Node, path: string): void {
    const props = node.properties as Record<string, Node> | undefined;
    if (props && Object.keys(props).length > 0) {
        if (path !== "" && (node.default !== undefined || node.description !== undefined)) {
            rows.push([path, "object", JSON.stringify(node.default ?? null), "", clean(node.description)].join("\t"));
        }
        for (const [key, child] of Object.entries(props)) walk(child, path === "" ? key : `${path}.${key}`);
        return;
    }
    rows.push([path, typeOf(node), node.default === undefined ? "(none)" : JSON.stringify(node.default), bounds(node), clean(node.description)].join("\t"));
}

walk(root, "");
console.log(rows.join("\n"));
