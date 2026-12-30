/**
 * Outside seat h366 (explore, system; statement O2.5). Helpers of the seat's walk "the name out again", on the seat's
 * own branch: no gate and no lane runs them. The lead's case of 20:15 UTC on 30 December: a session begins under no
 * name, a name is set and a preference typed, the name is taken out again and the session goes on.
 */

import { appendFileSync } from "node:fs";
import type { BindIdentity } from "@eidnara/opencode/shared/host-client";
import { waitFor } from "../src/harness-primitives";
import type { HermeticHostStack } from "../src/rust-runner/hermetic-host";

export const OUT = process.env.H366_OUT ?? "/dev/stdout";
export const out = (text: string): void => appendFileSync(OUT, `${text}\n`);
export const section = (title: string): void => {
    out(`\n## ${title}\n`);
    console.log(`== ${title}`);
};
export const verbatim = (label: string, text: string): void =>
    out(`**${label}**\n\n~~~text\n${text}\n~~~\n`);

interface WireRow {
    object?: {
        domain_id?: unknown;
        object_id?: string;
        source_kind?: unknown;
        source_id?: unknown;
    };
    scope_id?: unknown;
    visibility?: unknown;
    labeled?: unknown;
    decision?: { payload?: { summary?: unknown; author?: unknown; applies_to?: unknown } } | null;
}

/** The rows of memory that a route of `identity` reads, each with its scope and the two stored names. */
export async function rows(host: HermeticHostStack, identity: BindIdentity): Promise<string[]> {
    const read = await host.contextRequest(identity, {
        method: "kernel.read",
        session_id: identity.session,
        project_root: identity.project_root,
        surface: "explicit_search",
        gated: false,
    });
    if (!Array.isArray(read.rows))
        return [`(not read: ${JSON.stringify(read.state ?? read).slice(0, 300)})`];
    return (read.rows as WireRow[])
        .filter(({ object }) => object?.domain_id === "memory")
        .map(({ object, scope_id, visibility, decision }) =>
            JSON.stringify({
                object_id: object?.object_id,
                scope_id,
                visibility,
                source_kind: object?.source_kind,
                lineage: object?.source_id,
                summary: decision?.payload?.summary,
                author: decision?.payload?.author,
                applies_to: decision?.payload?.applies_to,
            }),
        );
}

/** What a route of each of `names` reads of the project's memory; `undefined` is a route that names nobody. */
export async function store(
    host: HermeticHostStack,
    project: string,
    harness: string,
    names: readonly (string | undefined)[],
): Promise<string> {
    const lines: string[] = [];
    for (const principal of names) {
        const identity = {
            project_root: project,
            harness,
            session: `probe-${principal ?? "none"}`,
            ...(principal ? { principal } : {}),
        };
        const read = await rows(host, identity).catch((error) => [
            `(refused: ${String(error).slice(0, 200)})`,
        ]);
        lines.push(
            `a route of ${principal ?? "no name"} reads ${read.length} rows:`,
            ...read.map((row) => `  ${row}`),
        );
    }
    return lines.join("\n");
}

/** The capture queue of `session` as a route of `principal` reads it, as the daemon's JSON. */
export async function queue(
    host: HermeticHostStack,
    identity: BindIdentity,
): Promise<Record<string, unknown>> {
    return host
        .contextRequest(identity, { method: "memory.capture.status", session_id: identity.session })
        .catch((error) => ({ error: String(error).slice(0, 300) }));
}

/**
 * Waits on the store: until a route that names nobody reads a row whose text holds `mark`, or `ms` have passed with
 * the queue asked each time. It says which of the two ended it, when, and the queue's last answer.
 */
export async function awaitMark(
    host: HermeticHostStack,
    asking: BindIdentity,
    sessionQueue: BindIdentity,
    mark: string,
    ms: number,
): Promise<string> {
    const began = Date.now();
    let last: Record<string, unknown> = {};
    const found = await waitFor(
        `a row with ${mark}`,
        async () => {
            last = await queue(host, sessionQueue);
            const read = await rows(host, asking).catch(() => []);
            return read.some((row) => row.includes(mark)) ? true : undefined;
        },
        ms,
        () => "",
    ).catch(() => false);
    const seconds = ((Date.now() - began) / 1000).toFixed(1);
    return `${found ? `a row with ${mark} stood in the store after ${seconds} s` : `no row with ${mark} stood in the store within ${seconds} s`}; the session's queue, asked last: ${JSON.stringify(last)}`;
}
