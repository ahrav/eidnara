import { reversed } from "./reversed.ts";

/**
 * A Pi extension registering `corpus_probe`, the custom tool standing in for the tool of OpenCode's
 * MCP server: `kind: "text"` returns `bytes` ASCII bytes, `kind: "json"` a JSON document, and `kind: "reversed"` each of
 * `texts` read from its end, in a block of its own.
 */
export function corpusProbeExtension(pi: {
    registerTool(tool: Record<string, unknown>): void;
}): void {
    pi.registerTool({
        name: "corpus_probe",
        label: "Corpus probe",
        description: "Return probe output of the requested kind",
        parameters: {
            type: "object",
            properties: {
                kind: { type: "string" },
                bytes: { type: "number" },
                texts: { type: "array", items: { type: "string" } },
            },
            required: ["kind"],
        },
        async execute(_id: string, params: { kind?: string; bytes?: number; texts?: string[] }) {
            if (params.kind === "reversed") return { content: reversed(params.texts), details: {} };
            const text =
                params.kind === "json"
                    ? JSON.stringify({ status: "ok", items: [1, 2, 3] })
                    : "x".repeat(Number(params.bytes ?? 10));
            return { content: [{ type: "text", text }], details: {} };
        },
    });
}
