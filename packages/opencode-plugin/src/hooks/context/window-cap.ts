import cap from "./__fixtures__/window-cap.json";
import { encodeOpenCodeMessagesToCk } from "./module-wire";
import { copyWindow, inspectReferenceableMessages } from "./transform-capture";

/** Half the daemon's window cap in CK blocks. */
export const HALF_CAP_BLOCKS: number = cap.half_cap_blocks;
/** Half the daemon's window cap in canonical CK block bytes. */
export const HALF_CAP_BYTES: number = cap.half_cap_bytes;
/**
 * Bytes a CK block's canonical text adds over its host source: the daemon's block identity stamp,
 * the CK kind envelope, and the framing Pi's codec puts around a summary or a bash execution.
 */
export const BLOCK_OVERHEAD_BYTES = 512;

/** A host message's size as the daemon counts it against the window cap. */
export interface TransformWindowSize {
    blocks: number;
    bytes: number;
}

/** Whether a window of `size` has reached the daemon's window cap, where it is folded. */
export function isAtCap(size: TransformWindowSize): boolean {
    return size.blocks >= 2 * HALF_CAP_BLOCKS || size.bytes >= 2 * HALF_CAP_BYTES;
}

/**
 * The CK blocks the daemon counts for one OpenCode message: the request carries the blocks
 * `encodeOpenCodeMessagesToCk` builds, and a synthetic message's blocks are not counted.
 */
function openCodeBlocks(message: unknown): unknown[] {
    const [encoded] = encodeOpenCodeMessagesToCk([message]);
    const ck = encoded?.ck as { content: unknown[]; meta: { synthetic: boolean } } | undefined;
    return !ck || ck.meta.synthetic ? [] : ck.content;
}

export function openCodeMessageSize(message: unknown): TransformWindowSize {
    const blocks = openCodeBlocks(message);
    if (blocks.length === 0) return { blocks: 0, bytes: 0 };
    return {
        blocks: blocks.length,
        bytes: Buffer.byteLength(JSON.stringify(blocks)) + blocks.length * BLOCK_OVERHEAD_BYTES,
    };
}

const MEASURED_RUN_SLOTS = 32;

/**
 * The sizes it returns hold until the caller awaits, since the host array can change across an
 * await. A slot that its own inspection refuses, or throws on, does so when it is asked for. Slots
 * are inspected in runs that begin at the one asked for, so a walk goes from the oldest to the newest.
 * Each is encoded only when it is asked for: a large file behind the end of a window costs the walk no
 * encoding.
 */
export function openCodeSlotSizes(
    host: readonly unknown[],
): (index: number) => TransformWindowSize | undefined {
    const sizes = new Map<number, TransformWindowSize>();
    const inspected = new Map<number, unknown>();
    let runs = true;
    const alone = (index: number): TransformWindowSize | undefined => {
        const message = copyWindow(host, index, index + 1);
        const inspection = message && inspectReferenceableMessages(message);
        if (!message || !inspection?.ok) return undefined;
        return openCodeMessageSize(message[0]);
    };
    const inspectRun = (index: number): void => {
        // The newest slot is measured only where it is asked for, since it can still grow.
        const end = Math.max(index + 1, Math.min(host.length - 1, index + MEASURED_RUN_SLOTS));
        const run = copyWindow(host, index, end);
        let inspection: ReturnType<typeof inspectReferenceableMessages> | undefined;
        try {
            inspection = run && inspectReferenceableMessages(run);
        } catch {
            inspection = undefined;
        }
        if (!run || !inspection?.ok) {
            runs = false;
            return;
        }
        for (let slot = index; slot < end; slot += 1) inspected.set(slot, run[slot - index]);
    };
    return (index) => {
        const known = sizes.get(index);
        if (known) return known;
        if (runs && !inspected.has(index)) inspectRun(index);
        const isInspected = inspected.has(index);
        const size = isInspected ? openCodeMessageSize(inspected.get(index)) : alone(index);
        if (isInspected && size) sizes.set(index, size);
        return size;
    };
}
