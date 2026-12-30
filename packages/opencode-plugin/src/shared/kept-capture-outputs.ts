import { createHash } from "node:crypto";
import type { KeptCaptureOutputs, NativeCaptureWork } from "./memory-capture";

/** The outputs held at most. Each is at most the bytes of a lease's `max_output_bytes`. */
const KEPT_OUTPUTS = 8;

/** What asked for an output: the model and every byte of the request, each part with its length ahead of it. */
function digestOf(work: NativeCaptureWork): string {
    const hash = createHash("sha256");
    for (const part of [work.model, work.system, work.prompt, String(work.maxOutputTokens)])
        hash.update(`${Buffer.byteLength(part)}\0`).update(part);
    return hash.digest("hex");
}

/**
 * A prototype of the outside seat h353: keeps the outputs that a lease's answer left unused by the digest of what asked
 * for them, as a build system keeps an action's output by the digest of its inputs.
 *
 * The daemon answers `stale` to an output whose lease ended first, as where the daemon was started again while the
 * model ran, and then leases the same sources again with the same `system` and `prompt`. A drain that holds this table
 * hands that lease the output it has and calls no model. An output is kept behind `stale` alone and handed out once:
 * one that the daemon read and refused is asked of the model again. The outputs stand in this process's memory, eight
 * at the most, and go with it.
 */
export function keptCaptureOutputs(): KeptCaptureOutputs {
    const kept = new Map<string, { model: string; text: string }>();
    return {
        take(work) {
            const key = digestOf(work);
            const output = kept.get(key);
            kept.delete(key);
            return output;
        },
        keep(work, output) {
            const key = digestOf(work);
            kept.delete(key);
            kept.set(key, output);
            const oldest = kept.keys().next().value;
            if (kept.size > KEPT_OUTPUTS && oldest !== undefined) kept.delete(oldest);
        },
    };
}

/** Whether the prototype is on: `EIDNARA_CAPTURE_KEEP_OUTPUTS` is `1`. Without it no output is kept. */
export function captureKeepsOutputs(env: NodeJS.ProcessEnv = process.env): boolean {
    return env.EIDNARA_CAPTURE_KEEP_OUTPUTS === "1";
}
