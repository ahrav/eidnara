// Seat h293: the prototype's edits of the TypeScript packages, applied once to the checkout. bun apply-ts.ts
import { readFileSync, writeFileSync } from "node:fs";
const R = "/data/tsw/checkout/";
function edit(file: string, pairs: Array<[string, string]>): void {
    let t = readFileSync(R + file, "utf8");
    for (const [a, b] of pairs) {
        const n = t.split(a).length - 1;
        if (n !== 1) throw new Error(`${file}: ${n} places for: ${a.slice(0, 90)}`);
        t = t.replace(a, b);
    }
    writeFileSync(R + file, t);
}
edit("packages/opencode-plugin/src/config/agent-disable.ts", [
    [
        `interface FoldingConfig {
    compaction?: { enabled?: boolean } | null;`,
        `interface FoldingConfig {
    compaction?: { enabled?: boolean; edits?: boolean } | null;`,
    ],
    [
        `export function isCompactionEnabled(config: FoldingConfig): boolean {
    return compactionOffCause(config) === undefined;
}`,
        `export function isCompactionEnabled(config: FoldingConfig): boolean {
    return compactionOffCause(config) === undefined;
}

/**
 * Whether \`eidnara_reduce\` is offered: where Eidnara folds, and where \`compaction.edits\` leaves it the marks and the
 * drops in a session that it does not summarize. The daemon reads the same key (\`eidnara_folds\` in
 * \`crates/daemon/src/config.rs\`) and serves such a session with its drops; the harness's own compaction stays on.
 */
export function isReduceOffered(config: FoldingConfig): boolean {
    return isCompactionEnabled(config) || config.compaction?.edits === true;
}`,
    ],
]);
edit("packages/opencode-plugin/src/config/schema/eidnara.ts", [
    [
        `    compaction: {
        enabled: boolean;
    };`,
        `    compaction: {
        enabled: boolean;
        /** \`eidnara_reduce\` and its drops in a session that Eidnara does not summarize. User configuration alone sets it. */
        edits: boolean;
    };`,
    ],
    [
        `            })
            .default({ enabled: true })`,
        `                edits: z
                    .boolean()
                    .default(false)
                    .describe(
                        "USER-LEVEL ONLY. true offers eidnara_reduce and serves its drops also where Eidnara makes no summary (no summarizer model, history_summarizer.disable, or compaction.enabled false). The harness's own compaction stays the one that summarizes. Read at the start of the harness.",
                    ),
            })
            .default({ enabled: true, edits: false })`,
    ],
]);
edit("packages/opencode-plugin/src/config/project-security.ts", [
    [
        `    const compaction = projectRaw.compaction;
    if (isPlainObject(compaction) && "enabled" in compaction) {`,
        `    const compaction = projectRaw.compaction;
    if (isPlainObject(compaction) && "edits" in compaction) {
        delete compaction.edits;
        warnings.push(
            "Ignoring compaction.edits from project config (security: only user-level config may let Eidnara change the user's window).",
        );
    }
    if (isPlainObject(compaction) && "enabled" in compaction) {`,
    ],
]);
// OpenCode: the tool, the verdict behind tool_present, and the guidance follow the offer and not the fold.
edit("packages/opencode-plugin/src/plugin/tool-registry.ts", [
    [`import { isCompactionEnabled } from "../config/agent-disable";`, `import { isCompactionEnabled, isReduceOffered } from "../config/agent-disable";`],
    [
        `        ...(compactionOff ? {} : createEidnaraReduceTools({ rustToolBackends })),`,
        `        ...(isReduceOffered(pluginConfig) ? createEidnaraReduceTools({ rustToolBackends }) : {}),`,
    ],
]);
edit("packages/opencode-plugin/src/hooks/context/hook.ts", [
    [
        `    const compactionOff = !isCompactionEnabled(deps.config);
    const context_researcherConfig`,
        `    const compactionOff = !isCompactionEnabled(deps.config);
    const reduceOff = !isReduceOffered(deps.config);
    const context_researcherConfig`,
    ],
    [
        `        promptSurface: deps.config.prompt_surface,
        compactionOff,
        resolveModel: resolveLiveModel,`,
        `        promptSurface: deps.config.prompt_surface,
        compactionOff: reduceOff,
        resolveModel: resolveLiveModel,`,
    ],
    [
        `            cacheTtl: deps.config.cache_ttl,
            compactionOff,`,
        `            cacheTtl: deps.config.cache_ttl,
            compactionOff,
            reduceOff,`,
    ],
]);
edit("packages/opencode-plugin/src/hooks/context/opencode-transform-adapter.ts", [
    [
        `    cacheTtl: string | Record<string, string>;
    compactionOff?: boolean;`,
        `    cacheTtl: string | Record<string, string>;
    compactionOff?: boolean;
    /** Whether no \`eidnara_reduce\` is offered. Where it is left out, as \`compactionOff\`. */
    reduceOff?: boolean;`,
    ],
    [
        `                let reduceAvailability = resolveEidnaraReduceAvailability(
                    sessionId,
                    deps.compactionOff !== true,
                );`,
        `                const reduceOffered = (deps.reduceOff ?? deps.compactionOff) !== true;
                let reduceAvailability = resolveEidnaraReduceAvailability(sessionId, reduceOffered);`,
    ],
    [
        `                    reduceAvailability = await readSubagentReduceAvailability(
                        sessionId,
                        deps.compactionOff !== true,`,
        `                    reduceAvailability = await readSubagentReduceAvailability(
                        sessionId,
                        reduceOffered,`,
    ],
]);
// Pi: the tool, tool_present and the strip of echoed tags follow the offer.
edit("packages/pi-plugin/src/index.ts", [
    [
        `    isCompactionEnabled,
} from "@eidnara/opencode/config/agent-disable";`,
        `    isCompactionEnabled,
    isReduceOffered,
} from "@eidnara/opencode/config/agent-disable";`,
    ],
    [
        `    const compactionOff = !PI_TRANSFORM_AVAILABLE || !compactionRequested;`,
        `    const compactionOff = !PI_TRANSFORM_AVAILABLE || !compactionRequested;
    // \`eidnara_reduce\` stays where \`compaction.edits\` asks for the drops of a session that Eidnara does not summarize.
    const reduceOff = !PI_TRANSFORM_AVAILABLE || !isReduceOffered(config);`,
    ],
    [
        `        todowriteCommandEnabled: true,
        compactionOff,
        foldsIn: (projectRoot) =>`,
        `        todowriteCommandEnabled: true,
        compactionOff: reduceOff,
        foldsIn: (projectRoot) =>`,
    ],
    [
        `    info(
        compactionOff
            ? todowriteEnabled`,
        `    info(
        reduceOff
            ? todowriteEnabled`,
    ],
    [
        `                        reduceRegistered: !compactionOff && hostKeepsTool(pi, "eidnara_reduce"),`,
        `                        reduceRegistered: !reduceOff && hostKeepsTool(pi, "eidnara_reduce"),`,
    ],
    [
        `    const servesTags = (ctx: unknown): boolean => {
        if (compactionOff) return false;`,
        `    const servesTags = (ctx: unknown): boolean => {
        if (reduceOff) return false;`,
    ],
]);
console.log("applied");
