import { afterAll, describe, expect, test } from "bun:test";
import {
    existsSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import {
    ADDON_COPY_MAX_BYTES,
    assertUint32Argument,
    NativeChannel,
    nativeWireConstants,
    isRingFullError,
    privateBytes,
    probeCapabilities,
    QUALIFIED_TEST_PROFILE,
    RING_FULL_MESSAGE,
    setDeleteFailpoint,
    setDetachFailpoint,
} from "../index.ts";

const scratch = mkdtempSync(join(tmpdir(), "shm-native-"));
afterAll(() => rmSync(scratch, { recursive: true, force: true }));

describe("native mechanism gate", () => {
    test("proves every required runtime mechanism or omits capability", () => {
        const result = probeCapabilities();
        expect(result.napiVersion === null || result.napiVersion >= 1).toBe(
            true,
        );
        if (result.available) {
            expect(result.napiVersion).toBeGreaterThanOrEqual(8);
            expect(result.externalArrayBuffer).toBe(true);
            expect(result.exactBounds).toBe(true);
            expect(result.detachment).toBe(true);
            expect(result.transferPrevention).toBe(
                result.transferPreventionMechanism !== "none",
            );
            expect(result.cleanupHooks).toBe(true);
        } else {
            expect(typeof result.reason).toBe("string");
            expect(result.reason?.length).toBeGreaterThan(0);
        }
    });

    test("exported wire constants match the addon", () => {
        const constants = nativeWireConstants();
        if (constants === null) {
            if (process.env.EIDNARA_SHM_NATIVE_CLAIMED_TARGET === "1") {
                throw new Error("claimed native addon is missing");
            }
            return;
        }
        expect(constants.qualifiedTestProfile).toBe(QUALIFIED_TEST_PROFILE);
    });

    test("environment cleanup hook runs at runtime exit when addon loads", () => {
        const marker = join(scratch, "cleanup.marker");
        const script = join(scratch, "cleanup.mjs");
        const addon = resolve(
            dirname(fileURLToPath(import.meta.url)),
            "../shm_native.node",
        );
        // The first test tolerates an unbuilt addon via probeCapabilities();
        // this one requires the artifact, so skip rather than fail without it.
        if (!existsSync(addon)) return;
        writeFileSync(
            script,
            `import { createRequire } from "node:module";\n` +
                `const addon = createRequire(import.meta.url)(${JSON.stringify(addon)});\n` +
                `addon.registerCleanupProbe(${JSON.stringify(marker)});\n` +
                `addon.createTestPair();\n`,
        );
        const child = spawnSync(process.execPath, [script], {
            encoding: "utf8",
            timeout: 10_000,
        });
        expect(child.signal).toBeNull();
        expect(child.stderr).toBe("");
        expect(child.status).toBe(0);
        expect(readFileSync(marker, "utf8")).toBe("clean");
    });
});

interface RawAttachAddon {
    grantDecodes(hex: string): boolean;
    attach(descriptor: unknown): number;
    activeChannelCount(): number;
    activeExternalRefCount(): number;
    nativeLeakDiagnostics(): number;
    createTestPair(): { first: number; second: number };
    produce(
        channel: number,
        header: Uint8Array,
        capacity: number,
        fill: (segments: Uint8Array[]) => number,
        beforePublish: () => void,
    ): void;
    poll(
        channel: number,
        deliver: (
            token: number,
            header: Uint8Array,
            segments: Uint8Array[],
        ) => void,
    ): boolean;
    produceBytes(
        channel: number,
        header: Uint8Array,
        body: unknown,
        beforePublish: () => void,
    ): boolean;
    watch(channel: number, callback: () => void): void;
    readinessHandled(): boolean;
    release(channel: number, token: number): void;
    close(channel: number): void;
}

function loadRawAddon(): RawAttachAddon | null {
    const path = resolve(
        dirname(fileURLToPath(import.meta.url)),
        "../shm_native.node",
    );
    if (!existsSync(path)) {
        if (process.env.EIDNARA_SHM_NATIVE_CLAIMED_TARGET === "1") {
            throw new Error("claimed native addon is missing");
        }
        return null;
    }
    return createRequire(import.meta.url)(path) as RawAttachAddon;
}

function supportsMechanismTests(
    addon: RawAttachAddon | null,
): addon is RawAttachAddon {
    return addon !== null && process.platform === "linux";
}

/** Geometry of the `host-payload-pool` profile (`PoolGeometry::host_payload_pool`). */
const GRANT_ORDINARY_DESCRIPTORS = 32;
const GRANT_RESERVED_DESCRIPTORS = 16;
/** Seven classes, ordinary first: `[block_bytes, count]`. */
const GRANT_CLASSES: [bigint, number][] = [
    [4096n, 64],
    [65_536n, 16],
    [1_048_576n, 8],
    [8_388_608n, 2],
    [67_112_960n, 1],
    [4096n, 32],
    [32_768n, 64],
];
/**
 * Complete mapping length at 4 KiB pages: five control cache lines and the
 * 256-byte lifecycle page, 48 descriptor slots of 64 bytes, 187 completion
 * cells of 8 bytes rounded to a page, then the 95_817_728-byte block arena
 * rounded to a page.
 *
 * `PoolGrant::decode` recomputes the layout and rejects any grant whose
 * `total_bytes` disagrees, so this value is not decoration: it must track
 * `MappingLayout::new(&PoolGeometry::host_payload_pool(), 4096).total`.
 * `grantDecodes` proves the unmutated fixture decodes before any mutation
 * case counts, so a stale value fails there rather than in a rejection case.
 */
const GRANT_TOTAL_BYTES = 95_825_920n;
const GRANT_BYTES = 124;

/**
 * Encodes one PoolGrant wire image as lowercase hex:
 * incarnation [16], lane u32, ordinary descriptors u32,
 * reserved descriptors u32, seven (block_bytes u64, count u32) classes,
 * total_bytes u64, reserved u32 zero — all little-endian.
 */
function testGrantHex(lane: number, incarnation: number): string {
    const bytes = new Uint8Array(GRANT_BYTES);
    const view = new DataView(bytes.buffer);
    bytes[0] = incarnation;
    view.setUint32(16, lane, true);
    view.setUint32(20, GRANT_ORDINARY_DESCRIPTORS, true);
    view.setUint32(24, GRANT_RESERVED_DESCRIPTORS, true);
    let cursor = 28;
    for (const [blockBytes, count] of GRANT_CLASSES) {
        view.setBigUint64(cursor, blockBytes, true);
        view.setUint32(cursor + 8, count, true);
        cursor += 12;
    }
    view.setBigUint64(cursor, GRANT_TOTAL_BYTES, true);
    view.setUint32(cursor + 8, 0, true);
    return [...bytes]
        .map((byte) => byte.toString(16).padStart(2, "0"))
        .join("");
}

function validRawDescriptor(): Record<string, unknown> {
    return {
        profile: QUALIFIED_TEST_PROFILE,
        hostToPeerFd: 10,
        hostToPeerDataReadyFd: 11,
        hostToPeerCapacityReadyFd: 12,
        hostToPeerGrant: testGrantHex(0, 0xab),
        peerToHostFd: 13,
        peerToHostDataReadyFd: 14,
        peerToHostCapacityReadyFd: 15,
        peerToHostGrant: testGrantHex(1, 0xcd),
    };
}

describe("readiness dispatch", () => {
    test("a dead peer ends dispatch for its channel and reports peerClosed", async () => {
        if (!probeCapabilities().available) return;
        const pair = NativeChannel.createTestPair();
        let dispatches = 0;
        let receiveErrors = 0;
        pair.second.startReadiness(() => {
            dispatches += 1;
            try {
                while (pair.second.drainOne((lease) => lease.release())) {}
            } catch {
                receiveErrors += 1;
            }
        });
        try {
            expect(pair.second.peerClosed()).toBe(false);
            // Closing `pair.first` closes `pair.second`'s doorbell peer end.
            pair.first.close();
            const deadline = Date.now() + 1_000;
            while (!pair.second.peerClosed() && Date.now() < deadline) {
                await new Promise((resolve) => setTimeout(resolve, 1));
            }
            expect(pair.second.peerClosed()).toBe(true);
            const settled = dispatches;
            // No further dispatch arrives after peer closure while timers still run.
            await new Promise((resolve) => setTimeout(resolve, 100));
            expect(dispatches).toBe(settled);
            // A peer that hung up on a drained ring is end-of-stream, not a receive failure:
            // polls stay empty and `peerClosed` carries the hang-up.
            expect(receiveErrors).toBe(0);
            expect(pair.second.drainOne(() => {})).toBe(false);
        } finally {
            pair.second.close();
        }
        expect(pair.second.peerClosed()).toBe(true);
    });

    test("one channel handler failure does not starve later channels", async () => {
        if (!probeCapabilities().available) return;
        const first = NativeChannel.createTestPair();
        const second = NativeChannel.createTestPair();
        let firstCalls = 0;
        let delivered = false;
        first.first.startReadiness(() => {
            firstCalls += 1;
            throw new Error("first handler failed");
        });
        second.first.startReadiness(() => {
            while (
                second.first.drainOne((lease) => {
                    delivered = true;
                    lease.release();
                })
            ) {}
        });
        try {
            const header = new Uint8Array(20);
            const view = new DataView(header.buffer);
            view.setUint32(0, 0, true);
            view.setUint8(4, 3);
            view.setUint16(6, 1, true);
            view.setUint32(8, 1, true);
            second.second.produce(header, 0, () => {});
            const deadline = Date.now() + 1_000;
            while (!delivered && Date.now() < deadline) {
                await new Promise((resolve) => setTimeout(resolve, 1));
            }
            expect(firstCalls).toBeGreaterThan(0);
            expect(delivered).toBe(true);
        } finally {
            first.first.close();
            first.second.close();
            second.first.close();
            second.second.close();
        }
    });

    test("a dropped handler on a drained, armed channel earns no further dispatch", async () => {
        if (!probeCapabilities().available) return;
        const header = new Uint8Array(20);
        const view = new DataView(header.buffer);
        view.setUint32(0, 0, true);
        view.setUint8(4, 3);
        view.setUint16(6, 1, true);
        view.setUint32(8, 1, true);
        const armed = NativeChannel.createTestPair();
        const observer = NativeChannel.createTestPair();
        let armedCalls = 0;
        let dropped = 0;
        let observerCalls = 0;
        const delivered: number[] = [];
        const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
        armed.second.startReadiness(
            () => {
                armedCalls += 1;
                if (armedCalls === 1) {
                    while (armed.second.drainOne((lease) => lease.release())) {}
                    return;
                }
                throw new Error("handler fails before polling");
            },
            () => {
                dropped += 1;
            },
        );
        observer.second.startReadiness(() => {
            observerCalls += 1;
        });
        try {
            armed.first.produce(header, 0, () => {});
            const firstDeadline = Date.now() + 1_000;
            while (armedCalls < 1 && Date.now() < firstDeadline) await sleep(1);
            expect(armedCalls).toBe(1);
            armed.first.produce(header, 0, () => {});
            const dropDeadline = Date.now() + 1_000;
            while (dropped < 1 && Date.now() < dropDeadline) await sleep(1);
            expect(dropped).toBe(1);
            const settled = observerCalls;
            await sleep(100);
            expect(observerCalls - settled).toBeLessThanOrEqual(2);
            armed.second.startReadiness(() => {
                while (
                    armed.second.drainOne((lease) => {
                        delivered.push(lease.byteLength);
                        lease.release();
                    })
                ) {}
            });
            const redeliveryDeadline = Date.now() + 1_000;
            while (delivered.length < 1 && Date.now() < redeliveryDeadline) await sleep(1);
            expect(delivered).toEqual([0]);
        } finally {
            armed.first.close();
            armed.second.close();
            observer.first.close();
            observer.second.close();
        }
    });

    test("out-of-range u32 arguments are rejected before reaching the addon", () => {
        for (const value of [
            -1,
            0.5,
            2 ** 32,
            Number.NaN,
            Number.POSITIVE_INFINITY,
        ]) {
            expect(() => assertUint32Argument("timeoutMs", value)).toThrow(
                RangeError,
            );
        }
        for (const value of [0, 1, 0xffff_ffff]) {
            expect(assertUint32Argument("timeoutMs", value)).toBe(value);
        }
    });

    test("byte arguments cross into the addon as private non-shared copies", () => {
        const shared = new Uint8Array(new SharedArrayBuffer(4));
        shared.set([1, 2, 3, 4]);
        const copy = privateBytes(shared);
        expect(copy.buffer instanceof SharedArrayBuffer).toBe(false);
        expect(copy.buffer instanceof ArrayBuffer).toBe(true);
        expect([...copy]).toEqual([1, 2, 3, 4]);
        shared[0] = 9;
        expect(copy[0]).toBe(1);
        // Node's Buffer.slice aliases; the copy must not.
        const nodeBuffer = Buffer.from([7, 8]);
        const bufferCopy = privateBytes(nodeBuffer);
        nodeBuffer[0] = 0;
        expect(bufferCopy[0]).toBe(7);
    });
});

describe("raw N-API descriptor boundary", () => {
    const DESCRIPTOR_ERROR = /invalid shared-memory descriptor/;

    test("a dead peer leaves the reactor instead of redispatching forever", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const addonPath = resolve(
            dirname(fileURLToPath(import.meta.url)),
            "../shm_native.node",
        );
        // Runs in a child so this process's shared reactor (which keeps its first callback)
        // is not the one under test, and so a livelock surfaces as a timeout, not a hang.
        const script = join(scratch, "dead-peer.mjs");
        writeFileSync(
            script,
            `import { createRequire } from "node:module";\n` +
                `const addon = createRequire(import.meta.url)(${JSON.stringify(addonPath)});\n` +
                `const pair = addon.createTestPair();\n` +
                `let dispatches = 0;\n` +
                `let receiveErrors = 0;\n` +
                `const onReady = () => {\n` +
                `  dispatches += 1;\n` +
                `  try { while (addon.poll(pair.second, (token) => addon.release(pair.second, token))) {} }\n` +
                `  catch { receiveErrors += 1; }\n` +
                `  if (addon.readinessHandled()) queueMicrotask(onReady);\n` +
                `};\n` +
                `addon.watch(pair.second, onReady);\n` +
                `const before = addon.peerClosed(pair.second);\n` +
                `addon.close(pair.first);\n` +
                `const deadline = Date.now() + 2000;\n` +
                `while (!addon.peerClosed(pair.second) && Date.now() < deadline) {\n` +
                `  await new Promise((resolve) => setTimeout(resolve, 1));\n` +
                `}\n` +
                `const settled = dispatches;\n` +
                `await new Promise((resolve) => setTimeout(resolve, 100));\n` +
                `console.log(JSON.stringify({ before, after: addon.peerClosed(pair.second), settled, dispatches, receiveErrors }));\n` +
                `addon.close(pair.second);\n`,
        );
        const child = spawnSync(process.execPath, [script], {
            encoding: "utf8",
            timeout: 10_000,
        });
        expect(child.signal).toBeNull();
        expect(child.stderr).toBe("");
        expect(child.status).toBe(0);
        const report = JSON.parse(child.stdout.trim()) as {
            before: boolean;
            after: boolean;
            settled: number;
            dispatches: number;
            receiveErrors: number;
        };
        expect(report.before).toBe(false);
        expect(report.after).toBe(true);
        expect(report.dispatches).toBe(report.settled);
        expect(report.receiveErrors).toBe(0);
    });

    test("a readiness call that never runs is made again, and a late one runs once", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const addonPath = resolve(
            dirname(fileURLToPath(import.meta.url)),
            "../shm_native.node",
        );
        // Each frame is published once, so only the addon can ask again. The second frame meets a
        // JavaScript thread that is busy for long enough to fill the queue with asked calls.
        const script = join(scratch, "lost-call.mjs");
        writeFileSync(
            script,
            `import { createRequire } from "node:module";\n` +
                `const addon = createRequire(import.meta.url)(${JSON.stringify(addonPath)});\n` +
                `const pair = addon.createTestPair();\n` +
                `const received = [];\n` +
                `let dispatches = 0;\n` +
                `let closed = false;\n` +
                `const onReady = () => {\n` +
                `  if (closed) { addon.readinessHandled(); return; }\n` +
                `  dispatches += 1;\n` +
                `  try { while (addon.poll(pair.second, (token, _header, segments) => { received.push(segments[0][0]); addon.release(pair.second, token); })) {} }\n` +
                `  finally { if (addon.readinessHandled()) queueMicrotask(onReady); }\n` +
                `};\n` +
                `addon.watch(pair.second, onReady);\n` +
                `const header = new Uint8Array(20);\n` +
                `const view = new DataView(header.buffer);\n` +
                `view.setUint32(0, 1, true); view.setUint8(4, 3);\n` +
                `view.setUint16(6, 1, true); view.setUint32(8, 1, true); view.setBigUint64(12, 7n, true);\n` +
                `const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));\n` +
                `const report = [];\n` +
                `for (const kind of ["lost", "late", "plain"]) {\n` +
                `  const before = dispatches;\n` +
                `  const frame = received.length + 1;\n` +
                `  if (kind === "lost") addon.setLostCallFailpoint(1);\n` +
                `  addon.produce(pair.first, header, 1, (segments) => { segments[0][0] = frame; return 1; }, () => {});\n` +
                `  if (kind === "late") { const until = Date.now() + 600; while (Date.now() < until) {} }\n` +
                `  const deadline = Date.now() + 5000;\n` +
                `  while (received.length < frame && Date.now() < deadline) await sleep(1);\n` +
                `  await sleep(250);\n` +
                `  report.push({ kind, received: received.length, dispatches: dispatches - before });\n` +
                `}\n` +
                `console.log(JSON.stringify(report));\n` +
                `closed = true;\n` +
                `addon.close(pair.first);\n` +
                `addon.close(pair.second);\n`,
        );
        const child = spawnSync(process.execPath, [script], {
            encoding: "utf8",
            timeout: 20_000,
        });
        expect(child.signal).toBeNull();
        expect(child.stderr).toBe("");
        expect(child.status).toBe(0);
        expect(JSON.parse(child.stdout.trim())).toEqual([
            { kind: "lost", received: 1, dispatches: 1 },
            { kind: "late", received: 2, dispatches: 1 },
            { kind: "plain", received: 3, dispatches: 1 },
        ]);
    });

    test("a frame that came behind a handler's look is offered, and one it left is not offered again", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const addonPath = resolve(
            dirname(fileURLToPath(import.meta.url)),
            "../shm_native.node",
        );
        // The second dispatch publishes a frame and returns without a look at the ring, as where
        // the peer publishes between the handler and the end of its dispatch. The first frame
        // took the marker of the wait, so this one rings nobody.
        const script = join(scratch, "frame-behind-the-look.mjs");
        writeFileSync(
            script,
            `import { createRequire } from "node:module";\n` +
                `const addon = createRequire(import.meta.url)(${JSON.stringify(addonPath)});\n` +
                `const pair = addon.createTestPair();\n` +
                `const header = new Uint8Array(20);\n` +
                `const view = new DataView(header.buffer);\n` +
                `view.setUint32(0, 1, true); view.setUint8(4, 3);\n` +
                `view.setUint16(6, 1, true); view.setUint32(8, 1, true); view.setBigUint64(12, 7n, true);\n` +
                `const publish = () => addon.produce(pair.first, header, 1, (segments) => { segments[0][0] = 7; return 1; }, () => {});\n` +
                `let dispatches = 0;\n` +
                `const onReady = () => {\n` +
                `  dispatches += 1;\n` +
                `  try { if (dispatches === 2) publish(); }\n` +
                `  finally { if (addon.readinessHandled()) queueMicrotask(onReady); }\n` +
                `};\n` +
                `addon.watch(pair.second, onReady);\n` +
                `publish();\n` +
                `const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));\n` +
                `const limit = Date.now() + 15_000;\n` +
                `while (dispatches < 3 && Date.now() < limit) await sleep(5);\n` +
                // Time for a fourth one, which must not come.
                `await sleep(200);\n` +
                `console.log(JSON.stringify({ dispatches }));\n` +
                `addon.close(pair.first);\n` +
                `addon.close(pair.second);\n`,
        );
        const child = spawnSync(process.execPath, [script], {
            encoding: "utf8",
            timeout: 30_000,
        });
        expect(child.signal).toBeNull();
        expect(child.stderr).toBe("");
        expect(child.status).toBe(0);
        // One for the first frame, one that offers it again, one for the second frame.
        expect(JSON.parse(child.stdout.trim())).toEqual({ dispatches: 3 });
    });

    test("a handler that throws over an undrained frame does not liveloop the event loop", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const addonPath = resolve(
            dirname(fileURLToPath(import.meta.url)),
            "../shm_native.node",
        );
        // Runs in a child so event-loop starvation surfaces as the child timing out.
        const script = join(scratch, "throwing-handler.mjs");
        writeFileSync(
            script,
            `import { createRequire } from "node:module";\n` +
                `const addon = createRequire(import.meta.url)(${JSON.stringify(addonPath)});\n` +
                `const pair = addon.createTestPair();\n` +
                `let dispatches = 0;\n` +
                `const onReady = () => {\n` +
                `  try { dispatches += 1; throw new Error("handler failed before draining"); }\n` +
                `  catch {}\n` +
                `  finally { if (addon.readinessHandled()) queueMicrotask(onReady); }\n` +
                `};\n` +
                `addon.watch(pair.second, onReady);\n` +
                `const header = new Uint8Array(20);\n` +
                `const view = new DataView(header.buffer);\n` +
                `view.setUint32(0, 1, true); view.setUint8(4, 3);\n` +
                `view.setUint16(6, 1, true); view.setUint32(8, 1, true); view.setBigUint64(12, 7n, true);\n` +
                `addon.produce(pair.first, header, 1, (segments) => { segments[0][0] = 7; return 1; }, () => {});\n` +
                `const deadline = Date.now() + 2000;\n` +
                `while (dispatches === 0 && Date.now() < deadline) {\n` +
                `  await new Promise((resolve) => setTimeout(resolve, 1));\n` +
                `}\n` +
                `const settled = dispatches;\n` +
                `const timerFired = await new Promise((resolve) => setTimeout(() => resolve(true), 100));\n` +
                `let drained = false;\n` +
                `addon.poll(pair.second, (token) => { drained = true; addon.release(pair.second, token); });\n` +
                `console.log(JSON.stringify({ settled, dispatches, timerFired, drained }));\n` +
                `addon.close(pair.first);\n` +
                `addon.close(pair.second);\n`,
        );
        const child = spawnSync(process.execPath, [script], {
            encoding: "utf8",
            timeout: 10_000,
        });
        expect(child.signal).toBeNull();
        expect(child.stderr).toBe("");
        expect(child.status).toBe(0);
        const report = JSON.parse(child.stdout.trim()) as {
            settled: number;
            dispatches: number;
            timerFired: boolean;
            drained: boolean;
        };
        expect(report.settled).toBeGreaterThan(0);
        expect(report.settled).toBeLessThanOrEqual(2);
        expect(report.dispatches).toBe(report.settled);
        expect(report.timerFired).toBe(true);
        expect(report.drained).toBe(true);
    });

    test("a dead channel's handler is pruned once the reactor drops it", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const addonPath = resolve(
            dirname(fileURLToPath(import.meta.url)),
            "../shm_native.node",
        );
        const script = join(scratch, "pruned-handler.mjs");
        writeFileSync(
            script,
            `import { createRequire } from "node:module";\n` +
                `const addon = createRequire(import.meta.url)(${JSON.stringify(addonPath)});\n` +
                `const dead = addon.createTestPair();\n` +
                `const live = addon.createTestPair();\n` +
                `const handlers = new Map();\n` +
                `let deadCalls = 0; let liveDrained = 0;\n` +
                `const dispatch = () => {\n` +
                `  try {\n` +
                `    for (const [id, handler] of [...handlers]) {\n` +
                `      if (addon.isWatching(id) === false) { handlers.delete(id); continue; }\n` +
                `      try { handler(); } catch {}\n` +
                `    }\n` +
                `  } finally { if (addon.readinessHandled()) queueMicrotask(dispatch); }\n` +
                `};\n` +
                `handlers.set(dead.second, () => { deadCalls += 1; while (addon.poll(dead.second, (t) => addon.release(dead.second, t))) {} });\n` +
                `handlers.set(live.second, () => { while (addon.poll(live.second, (t) => { liveDrained += 1; addon.release(live.second, t); })) {} });\n` +
                `addon.watch(dead.second, dispatch);\n` +
                `addon.watch(live.second, dispatch);\n` +
                `const header = new Uint8Array(20);\n` +
                `const view = new DataView(header.buffer);\n` +
                `view.setUint32(0, 1, true); view.setUint8(4, 3);\n` +
                `view.setUint16(6, 1, true); view.setUint32(8, 1, true);\n` +
                `const publish = (channel, value) => { view.setBigUint64(12, BigInt(value), true); addon.produce(channel, header, 1, (s) => { s[0][0] = value; return 1; }, () => {}); };\n` +
                `const until = async (ready) => { const deadline = Date.now() + 2000; while (!ready() && Date.now() < deadline) await new Promise((r) => setTimeout(r, 1)); };\n` +
                `addon.close(dead.first);\n` +
                `await until(() => !addon.isWatching(dead.second));\n` +
                `const deadCallsAfterDeath = deadCalls;\n` +
                `for (let value = 1; value <= 3; value += 1) { publish(live.first, value); await until(() => liveDrained >= value); }\n` +
                `console.log(JSON.stringify({ unwatched: !addon.isWatching(dead.second), deadCallsAfterDeath, deadCalls, liveDrained, handlers: handlers.size, deadPeerClosed: addon.peerClosed(dead.second) }));\n` +
                `addon.close(dead.second); addon.close(live.first); addon.close(live.second);\n`,
        );
        const child = spawnSync(process.execPath, [script], {
            encoding: "utf8",
            timeout: 10_000,
        });
        expect(child.signal).toBeNull();
        expect(child.stderr).toBe("");
        expect(child.status).toBe(0);
        const report = JSON.parse(child.stdout.trim()) as {
            unwatched: boolean;
            deadCallsAfterDeath: number;
            deadCalls: number;
            liveDrained: number;
            handlers: number;
            deadPeerClosed: boolean;
        };
        expect(report.unwatched).toBe(true);
        expect(report.deadPeerClosed).toBe(true);
        expect(report.liveDrained).toBe(3);
        // Three live wakes ran after the dead channel left the reactor; none reached its handler.
        expect(report.deadCalls).toBe(report.deadCallsAfterDeath);
        expect(report.handlers).toBe(1);
    });

    test("a handler that takes one frame per callback is redispatched until the ring is empty", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const addonPath = resolve(
            dirname(fileURLToPath(import.meta.url)),
            "../shm_native.node",
        );
        const script = join(scratch, "one-per-callback.mjs");
        writeFileSync(
            script,
            `import { createRequire } from "node:module";\n` +
                `const addon = createRequire(import.meta.url)(${JSON.stringify(addonPath)});\n` +
                `const pair = addon.createTestPair();\n` +
                `const received = []; let callbacks = 0; let closed = false;\n` +
                `const onReady = () => {\n` +
                `  if (closed) { addon.readinessHandled(); return; }\n` +
                `  callbacks += 1;\n` +
                `  try { addon.poll(pair.second, (token, _h, segments) => { received.push(segments[0][0]); addon.release(pair.second, token); }); }\n` +
                `  finally { if (addon.readinessHandled()) queueMicrotask(onReady); }\n` +
                `};\n` +
                `addon.watch(pair.second, onReady);\n` +
                `const header = new Uint8Array(20);\n` +
                `const view = new DataView(header.buffer);\n` +
                `view.setUint32(0, 1, true); view.setUint8(4, 3);\n` +
                `view.setUint16(6, 1, true); view.setUint32(8, 1, true);\n` +
                `const publish = (value) => { view.setBigUint64(12, BigInt(value), true); addon.produce(pair.first, header, 1, (s) => { s[0][0] = value; return 1; }, () => {}); };\n` +
                `const until = async (ready) => { const deadline = Date.now() + 2000; while (!ready() && Date.now() < deadline) await new Promise((r) => setTimeout(r, 1)); };\n` +
                `publish(1); publish(2); publish(3);\n` +
                `await until(() => received.length >= 3);\n` +
                `const firstBatch = [...received]; const firstCallbacks = callbacks;\n` +
                `// The ring is empty and armed again: a later publish must wake the handler on its own.\n` +
                `publish(4);\n` +
                `await until(() => received.length >= 4);\n` +
                `console.log(JSON.stringify({ firstBatch, firstCallbacks, received, callbacks, stillArmed: addon.poll(pair.second, () => {}) === false }));\n` +
                `closed = true; addon.close(pair.first); addon.close(pair.second);\n`,
        );
        const child = spawnSync(process.execPath, [script], {
            encoding: "utf8",
            timeout: 10_000,
        });
        expect(child.signal).toBeNull();
        expect(child.stderr).toBe("");
        expect(child.status).toBe(0);
        const report = JSON.parse(child.stdout.trim()) as {
            firstBatch: number[];
            firstCallbacks: number;
            received: number[];
            callbacks: number;
            stillArmed: boolean;
        };
        expect(report.firstBatch).toEqual([1, 2, 3]);
        // Three frames need three deliveries plus one empty poll that re-arms; no spin beyond that.
        expect(report.firstCallbacks).toBeGreaterThanOrEqual(3);
        expect(report.firstCallbacks).toBeLessThanOrEqual(4);
        expect(report.received).toEqual([1, 2, 3, 4]);
        expect(report.stillArmed).toBe(true);
    });

    test("readiness acknowledgement preserves a frame published during callback", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const addonPath = resolve(
            dirname(fileURLToPath(import.meta.url)),
            "../shm_native.node",
        );
        // Runs in a child: the process-wide reactor keeps its first callback, and once the
        // capability probe reports availability the `NativeChannel` tests above own it here.
        const script = join(scratch, "ack-preserves-frame.mjs");
        writeFileSync(
            script,
            `import { createRequire } from "node:module";\n` +
                `const addon = createRequire(import.meta.url)(${JSON.stringify(addonPath)});\n` +
                `const pair = addon.createTestPair();\n` +
                `const received = []; let callbacks = 0; let closed = false; let later = null;\n` +
                `let complete; const completed = new Promise((resolve) => (complete = resolve));\n` +
                `let trailingWake; let laterDelivered; let secondPollEmpty = null;\n` +
                `const header = new Uint8Array(20);\n` +
                `const view = new DataView(header.buffer);\n` +
                `view.setUint32(0, 1, true); view.setUint8(4, 3);\n` +
                `view.setUint16(6, 1, true); view.setUint32(8, 1, true);\n` +
                `const publishTo = (channel, value) => { view.setBigUint64(12, BigInt(value), true); addon.produce(channel, header, 1, (s) => { s[0][0] = value; return 1; }, () => {}); };\n` +
                `const onReady = () => {\n` +
                `  // A peer's exit wakes its consumer, so one more callback may land after both ends closed; acknowledge it or the reactor stays parked. The later channel's wake lands here too and proves the acknowledgement released the reactor.\n` +
                `  if (closed) {\n` +
                `    trailingWake?.();\n` +
                `    if (later !== null) addon.poll(later.second, (token) => { addon.release(later.second, token); laterDelivered?.(); });\n` +
                `    addon.readinessHandled();\n` +
                `    return;\n` +
                `  }\n` +
                `  try {\n` +
                `    callbacks += 1;\n` +
                `    addon.poll(pair.second, (token, _h, segments) => { received.push(segments[0][0] ?? 0); addon.release(pair.second, token); });\n` +
                `    if (callbacks === 1) publishTo(pair.first, 2); else { secondPollEmpty = addon.poll(pair.second, () => {}) === false; complete(); }\n` +
                `  } finally { if (addon.readinessHandled()) queueMicrotask(onReady); }\n` +
                `};\n` +
                `addon.watch(pair.second, onReady);\n` +
                `const timed = async (promise, message) => { let timer; try { await Promise.race([promise, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error(message)), 5000); })]); } finally { clearTimeout(timer); } };\n` +
                `let firstStage = "ok";\n` +
                `try { publishTo(pair.first, 1); await timed(completed, "readiness callback timed out"); } catch (error) { firstStage = error.message; }\n` +
                `finally { closed = true; addon.close(pair.first); addon.close(pair.second); }\n` +
                `// Wait for the closed pair's trailing wake before opening another channel, so the later frame can only be drained by a second wake.\n` +
                `await new Promise((resolve) => { trailingWake = resolve; setTimeout(resolve, 200); });\n` +
                `later = addon.createTestPair(); const laterPair = later;\n` +
                `const delivered = new Promise((resolve) => (laterDelivered = resolve));\n` +
                `addon.watch(laterPair.second, () => {});\n` +
                `let secondStage = "ok";\n` +
                `try { publishTo(laterPair.first, 7); await timed(delivered, "reactor stayed parked after the closed pair"); } catch (error) { secondStage = error.message; }\n` +
                `finally { later = null; addon.close(laterPair.first); addon.close(laterPair.second); }\n` +
                `console.log(JSON.stringify({ received, callbacks, secondPollEmpty, firstStage, secondStage }));\n`,
        );
        const child = spawnSync(process.execPath, [script], {
            encoding: "utf8",
            timeout: 20_000,
        });
        expect(child.signal).toBeNull();
        expect(child.stderr).toBe("");
        expect(child.status).toBe(0);
        const report = JSON.parse(child.stdout.trim()) as {
            received: number[];
            callbacks: number;
            secondPollEmpty: boolean | null;
            firstStage: string;
            secondStage: string;
        };
        expect(report.firstStage).toBe("ok");
        expect(report.received).toEqual([1, 2]);
        expect(report.callbacks).toBe(2);
        expect(report.secondPollEmpty).toBe(true);
        // The reactor is shared by every channel in the process and keeps the first
        // registered callback, so a later channel's publish must still reach it.
        expect(report.secondStage).toBe("ok");
    });

    test("releasing a lease returns its slot; an unreleased ring fills", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        // Blocks in the smallest ordinary class; holding all of them exhausts that class.
        const depth = GRANT_CLASSES[0]![1];
        const header = new Uint8Array(20);
        const view = new DataView(header.buffer);
        view.setUint32(0, 1, true);
        view.setUint8(4, 3);
        view.setUint16(6, 1, true);
        view.setUint32(8, 1, true);
        const publish = (pair: { first: number }, value: number): void => {
            view.setBigUint64(12, BigInt(value), true);
            addon.produce(
                pair.first,
                header,
                1,
                (segments) => {
                    segments[0]![0] = value;
                    return 1;
                },
                () => {},
            );
        };

        const released = addon.createTestPair();
        const held = addon.createTestPair();
        try {
            // Releasing after every receive keeps the pool from filling at any frame count.
            for (let value = 1; value <= depth * 3; value += 1) {
                publish(released, value);
                let token = -1;
                expect(
                    addon.poll(released.second, (t) => {
                        token = t;
                    }),
                ).toBe(true);
                addon.release(released.second, token);
            }
            expect(addon.poll(released.second, () => {})).toBe(false);

            // Holding every block of the class exhausts it on the depth-th publish, although
            // every descriptor was consumed on receive.
            const tokens: number[] = [];
            for (let value = 1; value <= depth; value += 1) {
                publish(held, value);
                expect(
                    addon.poll(held.second, (t) => {
                        tokens.push(t);
                    }),
                ).toBe(true);
            }
            // `isRingFullError` matches by exact message, so the addon's text must equal the export.
            let full: unknown;
            try {
                publish(held, depth + 1);
            } catch (error) {
                full = error;
            }
            expect((full as Error).message).toBe(RING_FULL_MESSAGE);
            expect(isRingFullError(full)).toBe(true);
            addon.release(held.second, tokens.shift()!);
            publish(held, depth + 1);
            expect(
                addon.poll(held.second, (t) => {
                    tokens.push(t);
                }),
            ).toBe(true);
            expect(() => addon.release(held.second, 999)).toThrow(
                /already released/,
            );
            for (const token of tokens) addon.release(held.second, token);
        } finally {
            addon.close(released.first);
            addon.close(released.second);
            addon.close(held.first);
            addon.close(held.second);
        }
    });

    test("a pure-header control publishes from its reserve while ordinary headroom is exhausted, and a channel-0 Request does not", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const pair = addon.createTestPair();
        const header = (ty: number, channel: number, corr: number): Uint8Array => {
            const bytes = new Uint8Array(20);
            const view = new DataView(bytes.buffer);
            view.setUint32(0, 0, true);
            view.setUint8(4, ty);
            view.setUint16(6, channel, true);
            view.setUint32(8, 1, true);
            view.setBigUint64(12, BigInt(corr), true);
            return bytes;
        };
        const publish = (ty: number, channel: number, corr: number): void =>
            addon.produce(pair.first, header(ty, channel, corr), 0, () => 0, () => {});
        try {
            // Every ordinary descriptor slot is outstanding: the peer consumes nothing.
            for (let corr = 1; corr <= GRANT_ORDINARY_DESCRIPTORS; corr += 1) {
                publish(0, 1, corr);
            }
            let ordinary: unknown;
            try {
                publish(0, 1, GRANT_ORDINARY_DESCRIPTORS + 1);
            } catch (error) {
                ordinary = error;
            }
            expect(isRingFullError(ordinary)).toBe(true);
            // A channel-0 Request is application traffic, not a bypass control.
            let channelZero: unknown;
            try {
                publish(0, 0, 77);
            } catch (error) {
                channelZero = error;
            }
            expect(isRingFullError(channelZero)).toBe(true);
            // Pong, Cancel, and Goodbye take the control reserve.
            for (const ty of [8, 6, 11]) publish(ty, 0, 1);
            // The consumer sees them in publication order after the ordinary frames.
            const types: number[] = [];
            while (
                addon.poll(pair.second, (token, wire) => {
                    types.push(wire[4]!);
                    addon.release(pair.second, token);
                })
            ) {}
            expect(types.length).toBe(GRANT_ORDINARY_DESCRIPTORS + 3);
            expect(types.slice(GRANT_ORDINARY_DESCRIPTORS)).toEqual([8, 6, 11]);
        } finally {
            addon.close(pair.first);
            addon.close(pair.second);
        }
    });

    test("an armed capacity wait wakes the readiness callback on the peer's consumption or return alone", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const addonPath = resolve(
            dirname(fileURLToPath(import.meta.url)),
            "../shm_native.node",
        );
        // Runs in a child so the callback under test is the process-wide reactor's own.
        const script = join(scratch, "capacity-wake.mjs");
        writeFileSync(
            script,
            `import { createRequire } from "node:module";\n` +
                `const addon = createRequire(import.meta.url)(${JSON.stringify(addonPath)});\n` +
                `const DEPTH = ${GRANT_ORDINARY_DESCRIPTORS};\n` +
                `const pair = addon.createTestPair();\n` +
                `const header = (corr) => { const b = new Uint8Array(20); const v = new DataView(b.buffer); v.setUint32(0, 1, true); v.setUint16(6, 1, true); v.setUint32(8, 1, true); v.setBigUint64(12, BigInt(corr), true); return b; };\n` +
                `const publish = (corr) => addon.produce(pair.first, header(corr), 1, (s) => { s[0][0] = corr & 0xff; return 1; }, () => {});\n` +
                `const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));\n` +
                `const report = { wakes: 0 };\n` +
                `try { addon.armCapacity(pair.first, header(DEPTH + 1), 1); report.unwatched = "armed"; } catch (error) { report.unwatched = String(error.message); }\n` +
                `addon.watch(pair.first, () => { report.wakes += 1; addon.readinessHandled(); });\n` +
                `for (let corr = 1; corr <= DEPTH; corr += 1) publish(corr);\n` +
                `try { publish(DEPTH + 1); report.full = "published"; } catch (error) { report.full = error.message; }\n` +
                `report.armed = addon.armCapacity(pair.first, header(DEPTH + 1), 1);\n` +
                `await sleep(50);\n` +
                `report.wakesWhileHeld = report.wakes;\n` +
                `addon.poll(pair.second, (token) => addon.release(pair.second, token));\n` +
                `let deadline = Date.now() + 2000;\n` +
                `while (report.wakes === 0 && Date.now() < deadline) await sleep(1);\n` +
                `report.wakesAfterConsumption = report.wakes;\n` +
                `publish(DEPTH + 1);\n` +
                `report.rearmed = addon.armCapacity(pair.first, header(DEPTH + 1), 1);\n` +
                `await sleep(50);\n` +
                `report.wakesAfterRearm = report.wakes;\n` +
                `const tokens = [];\n` +
                `addon.poll(pair.second, (token) => tokens.push(token));\n` +
                `deadline = Date.now() + 2000;\n` +
                `while (report.wakes === 1 && Date.now() < deadline) await sleep(1);\n` +
                `report.wakesAfterSecondConsumption = report.wakes;\n` +
                `publish(DEPTH + 2);\n` +
                `while (addon.poll(pair.second, (token) => tokens.push(token)));\n` +
                `let corr = DEPTH + 3;\n` +
                `report.publishedWithBlocksHeld = 0;\n` +
                `try { for (;; corr += 1) { publish(corr); report.publishedWithBlocksHeld += 1; } } catch (error) { report.blocksExhausted = error.message; }\n` +
                `report.wakesBeforeReturn = report.wakes;\n` +
                `report.armedOnBlocks = addon.armCapacity(pair.first, header(DEPTH + 1), 1);\n` +
                `await sleep(50);\n` +
                `report.wakesWhileBlocksHeld = report.wakes;\n` +
                `addon.release(pair.second, tokens.shift());\n` +
                `deadline = Date.now() + 2000;\n` +
                `while (report.wakes === report.wakesBeforeReturn && Date.now() < deadline) await sleep(1);\n` +
                `report.wakesAfterReturn = report.wakes;\n` +
                `publish(corr);\n` +
                `for (const token of tokens) addon.release(pair.second, token);\n` +
                `addon.close(pair.first);\n` +
                `addon.close(pair.second);\n` +
                `console.log(JSON.stringify(report));\n`,
        );
        const child = spawnSync(process.execPath, [script], {
            encoding: "utf8",
            timeout: 10_000,
        });
        expect(child.signal).toBeNull();
        expect(child.stderr).toBe("");
        expect(child.status).toBe(0);
        const report = JSON.parse(child.stdout.trim()) as {
            unwatched: string;
            full: string;
            armed: boolean;
            wakesWhileHeld: number;
            wakesAfterConsumption: number;
            rearmed: boolean;
            wakesAfterRearm: number;
            wakesAfterSecondConsumption: number;
            publishedWithBlocksHeld: number;
            blocksExhausted: string;
            wakesBeforeReturn: number;
            armedOnBlocks: boolean;
            wakesWhileBlocksHeld: number;
            wakesAfterReturn: number;
        };
        // The producer side must be watched before it can park.
        expect(report.unwatched).toMatch(/not watched/);
        expect(report.full).toBe(RING_FULL_MESSAGE);
        expect(report.armed).toBe(true);
        // Nothing wakes the producer while the peer holds every descriptor.
        expect(report.wakesWhileHeld).toBe(0);
        // One consumption by the peer is the only event, and it is enough.
        expect(report.wakesAfterConsumption).toBe(1);
        // Headroom is exhausted again, so the re-arm parks, and the consumed wake is not
        // replayed for a park nobody holds.
        expect(report.rearmed).toBe(true);
        expect(report.wakesAfterRearm).toBe(1);
        expect(report.wakesAfterSecondConsumption).toBe(2);
        // Every descriptor is acknowledged while the peer holds the blocks, so the 4 KiB class
        // (64 blocks) runs out with descriptor headroom to spare: 33 held plus 31 published.
        expect(report.publishedWithBlocksHeld).toBe(
            GRANT_CLASSES[0]![1] - (GRANT_ORDINARY_DESCRIPTORS + 1),
        );
        expect(report.blocksExhausted).toBe(RING_FULL_MESSAGE);
        expect(report.wakesBeforeReturn).toBe(2);
        expect(report.armedOnBlocks).toBe(true);
        expect(report.wakesWhileBlocksHeld).toBe(2);
        // One lease return, with no descriptor consumed, is the only event, and it is enough.
        expect(report.wakesAfterReturn).toBe(3);
    });

    test("a capacity wake that lands while a dispatch runs starts a later dispatch", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const addonPath = resolve(
            dirname(fileURLToPath(import.meta.url)),
            "../shm_native.node",
        );
        // Runs in a child so the callback under test is the process-wide reactor's own.
        const script = join(scratch, "capacity-wake-during-dispatch.mjs");
        writeFileSync(
            script,
            `import { createRequire } from "node:module";\n` +
                `const addon = createRequire(import.meta.url)(${JSON.stringify(addonPath)});\n` +
                `const DEPTH = ${GRANT_ORDINARY_DESCRIPTORS};\n` +
                `const pair = addon.createTestPair();\n` +
                `const header = (corr) => { const b = new Uint8Array(20); const v = new DataView(b.buffer); v.setUint32(0, 1, true); v.setUint16(6, 1, true); v.setUint32(8, 1, true); v.setBigUint64(12, BigInt(corr), true); return b; };\n` +
                `const publish = (channel, corr) => addon.produce(channel, header(corr), 1, (s) => { s[0][0] = corr & 0xff; return 1; }, () => {});\n` +
                `const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));\n` +
                `const report = { dispatches: 0, stage: 0 };\n` +
                `const onReady = () => {\n` +
                `  report.dispatches += 1;\n` +
                `  try {\n` +
                `    while (addon.poll(pair.first, (token) => addon.release(pair.first, token)));\n` +
                `    if (report.stage === 1) {\n` +
                `      report.stage = 2;\n` +
                `      // The peer consumes one descriptor while this dispatch runs, so the parked producer's capacity doorbell rings now, and this dispatch does not re-arm it.\n` +
                `      report.consumedDuringDispatch = addon.poll(pair.second, (token) => addon.release(pair.second, token));\n` +
                `    } else if (report.stage === 2) {\n` +
                `      report.stage = 3;\n` +
                `      try { publish(pair.first, DEPTH + 1); report.publishedAfterWake = "published"; } catch (error) { report.publishedAfterWake = error.message; }\n` +
                `    }\n` +
                `  } finally { if (addon.readinessHandled()) queueMicrotask(onReady); }\n` +
                `};\n` +
                `addon.watch(pair.first, onReady);\n` +
                `for (let corr = 1; corr <= DEPTH; corr += 1) publish(pair.first, corr);\n` +
                `try { publish(pair.first, DEPTH + 1); report.full = "published"; } catch (error) { report.full = error.message; }\n` +
                `report.armed = addon.armCapacity(pair.first, header(DEPTH + 1), 1);\n` +
                `report.stage = 1;\n` +
                `// Inbound data for the producer's channel starts the dispatch the capacity wake lands in.\n` +
                `publish(pair.second, 1);\n` +
                `const deadline = Date.now() + 2000;\n` +
                `while (report.stage !== 3 && Date.now() < deadline) await sleep(1);\n` +
                `while (addon.poll(pair.second, (token) => addon.release(pair.second, token)));\n` +
                `addon.close(pair.first);\n` +
                `addon.close(pair.second);\n` +
                `console.log(JSON.stringify(report));\n`,
        );
        const child = spawnSync(process.execPath, [script], {
            encoding: "utf8",
            timeout: 10_000,
        });
        expect(child.signal).toBeNull();
        expect(child.stderr).toBe("");
        expect(child.status).toBe(0);
        const report = JSON.parse(child.stdout.trim()) as {
            dispatches: number;
            stage: number;
            full: string;
            armed: boolean;
            consumedDuringDispatch: boolean;
            publishedAfterWake?: string;
        };
        expect(report.full).toBe(RING_FULL_MESSAGE);
        expect(report.armed).toBe(true);
        expect(report.consumedDuringDispatch).toBe(true);
        // The wake recorded during the first dispatch starts a second one, where the freed
        // descriptor admits the frame.
        expect(report.stage).toBe(3);
        expect(report.publishedAfterWake).toBe("published");
        expect(report.dispatches).toBeGreaterThanOrEqual(2);
    });

    test("injected detach and deletion failures quarantine the backing and conserve tokens", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const raw = addon as RawAttachAddon & {
            leaseRegistered(channel: number, token: number): boolean;
            channelRegistered(channel: number): boolean;
            peerClosed(channel: number): boolean;
            forceClose(channel: number): void;
        };
        const header = new Uint8Array(20);
        const view = new DataView(header.buffer);
        view.setUint32(0, 1, true);
        view.setUint8(4, 3);
        view.setUint16(6, 1, true);
        view.setUint32(8, 1, true);
        const publish = (pair: { first: number }, value: number): void => {
            view.setBigUint64(12, BigInt(value), true);
            raw.produce(
                pair.first,
                header,
                1,
                (segments) => {
                    segments[0]![0] = value;
                    return 1;
                },
                () => {},
            );
        };
        const receive = (pair: { second: number }): { token: number; segment: Uint8Array } => {
            let token = -1;
            let segment: Uint8Array | undefined;
            expect(
                raw.poll(pair.second, (t, _header, segments) => {
                    token = t;
                    segment = segments[0];
                }),
            ).toBe(true);
            return { token, segment: segment! };
        };
        const refsBefore = raw.activeExternalRefCount();

        // Detach failure: the alias stays attached, the lease keeps its token and block, and
        // the consumer ring is quarantined so no later frame can reuse storage under a view.
        const detachPair = raw.createTestPair();
        publish(detachPair, 1);
        const held = receive(detachPair);
        setDetachFailpoint(1);
        expect(() => raw.release(detachPair.second, held.token)).toThrow(
            /alias state is unknown; storage quarantined/,
        );
        expect(held.segment.byteLength).toBe(1);
        expect(raw.leaseRegistered(detachPair.second, held.token)).toBe(true);
        expect(raw.peerClosed(detachPair.second)).toBe(true);
        expect(raw.activeExternalRefCount()).toBe(refsBefore + 1);
        // A retry with the runtime cooperating detaches, deletes, and returns the block once.
        raw.release(detachPair.second, held.token);
        expect(held.segment.byteLength).toBe(0);
        expect(raw.leaseRegistered(detachPair.second, held.token)).toBe(false);
        expect(() => raw.release(detachPair.second, held.token)).toThrow(/already released/);
        expect(raw.activeExternalRefCount()).toBe(refsBefore);
        raw.close(detachPair.first);
        raw.close(detachPair.second);

        // Deletion failure after a successful detach: the token is consumed (the wrapper is
        // told so), the leaked reference stays counted, and the ring is quarantined.
        const deletePair = raw.createTestPair();
        publish(deletePair, 2);
        const leaked = receive(deletePair);
        setDeleteFailpoint(1);
        expect(() => raw.release(deletePair.second, leaked.token)).toThrow(
            /native handle consumed: receive alias cleanup failed; storage quarantined/,
        );
        expect(leaked.segment.byteLength).toBe(0);
        expect(raw.leaseRegistered(deletePair.second, leaked.token)).toBe(false);
        expect(raw.peerClosed(deletePair.second)).toBe(true);
        expect(raw.activeExternalRefCount()).toBe(refsBefore + 1);
        raw.close(deletePair.first);
        raw.close(deletePair.second);

        // A close whose sweep meets a detach failure retains the channel entry (and its
        // mapping) instead of unmapping under a possibly live alias; a later close completes
        // the sweep and removes it.
        const sweepPair = raw.createTestPair();
        publish(sweepPair, 3);
        publish(sweepPair, 4);
        const first = receive(sweepPair);
        const second = receive(sweepPair);
        setDetachFailpoint(1);
        expect(() => raw.close(sweepPair.second)).toThrow(/storage quarantined/);
        expect(raw.channelRegistered(sweepPair.second)).toBe(true);
        // Exactly one alias survived the sweep; the other detached.
        expect([first.segment.byteLength, second.segment.byteLength].sort()).toEqual([0, 1]);
        raw.close(sweepPair.second);
        expect(raw.channelRegistered(sweepPair.second)).toBe(false);
        expect(first.segment.byteLength + second.segment.byteLength).toBe(0);
        raw.close(sweepPair.first);
        expect(raw.activeExternalRefCount()).toBe(refsBefore + 1);
    });

    test("a header that disagrees with the body is refused before beforePublish runs", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const header = new Uint8Array(20);
        const view = new DataView(header.buffer);
        // Declared length 2, but the fill writes 1 byte.
        view.setUint32(0, 2, true);
        view.setUint8(4, 3);
        view.setUint16(6, 1, true);
        view.setUint32(8, 1, true);
        view.setBigUint64(12, 1n, true);
        const pair = addon.createTestPair();
        try {
            let published = 0;
            expect(() =>
                addon.produce(
                    pair.first,
                    header,
                    2,
                    (segments) => {
                        segments[0]![0] = 1;
                        return 1;
                    },
                    () => {
                        published += 1;
                    },
                ),
            ).toThrow(/wire header does not describe the committed body/);
            // Application bookkeeping must not advance for a frame that never published.
            expect(published).toBe(0);
            expect(addon.poll(pair.second, () => {})).toBe(false);
        } finally {
            addon.close(pair.first);
            addon.close(pair.second);
        }
    });

    test("a rejected commit leaves the reservation retryable and abort is idempotent", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const raw = addon as RawAttachAddon & {
            reserve(
                channel: number,
                capacity: number,
                deliver: (token: number, segments: Uint8Array[]) => void,
            ): void;
            commitReservation(
                channel: number,
                token: number,
                header: Uint8Array,
                written: number,
                beforePublish: () => void,
            ): void;
            abortReservation(channel: number, token: number): void;
        };
        const pair = raw.createTestPair();
        try {
            let token = -1;
            raw.reserve(pair.first, 1, (reserved, segments) => {
                token = reserved;
                segments[0]![0] = 5;
            });
            expect(token).toBeGreaterThan(0);
            // A header of the wrong length is rejected before the token is consumed.
            expect(() =>
                raw.commitReservation(
                    pair.first,
                    token,
                    new Uint8Array(3),
                    1,
                    () => {},
                ),
            ).toThrow(/wire header has invalid length/);
            const header = new Uint8Array(20);
            const view = new DataView(header.buffer);
            view.setUint32(0, 1, true);
            view.setUint8(4, 3);
            view.setUint16(6, 1, true);
            view.setUint32(8, 1, true);
            view.setBigUint64(12, 5n, true);
            raw.commitReservation(pair.first, token, header, 1, () => {});
            let delivered = -1;
            expect(
                raw.poll(pair.second, (lease, _h, segments) => {
                    delivered = segments[0]![0] ?? -1;
                    addon.release(pair.second, lease);
                }),
            ).toBe(true);
            expect(delivered).toBe(5);
            // The committed token is gone; aborting it again is a no-op, not an error.
            raw.abortReservation(pair.first, token);
            raw.abortReservation(pair.first, 999);
        } finally {
            addon.close(pair.first);
            addon.close(pair.second);
        }
    });

    function expectRejectedWithoutEffects(
        addon: RawAttachAddon,
        descriptor: unknown,
        pattern: RegExp = DESCRIPTOR_ERROR,
    ): void {
        const channels = addon.activeChannelCount();
        const refs = addon.activeExternalRefCount();
        const leaks = addon.nativeLeakDiagnostics();
        expect(() => addon.attach(descriptor)).toThrow(pattern);
        expect(addon.activeChannelCount()).toBe(channels);
        expect(addon.activeExternalRefCount()).toBe(refs);
        expect(addon.nativeLeakDiagnostics()).toBe(leaks);
    }

    test("rejects non-object and structurally hostile arguments", () => {
        const addon = loadRawAddon();
        if (!addon || !["linux", "darwin"].includes(process.platform)) return;
        for (const hostile of [
            null,
            undefined,
            42,
            "descriptor",
            true,
            [],
            () => {},
        ]) {
            expectRejectedWithoutEffects(addon, hostile);
        }
        // A missing field and an explicit undefined are both absent.
        const { hostToPeerFd: _fd, ...missingFd } = validRawDescriptor();
        expectRejectedWithoutEffects(addon, missingFd);
        expectRejectedWithoutEffects(addon, {
            ...validRawDescriptor(),
            hostToPeerFd: undefined,
        });
    });

    test("rejects every unsafe numeric representation before narrowing", () => {
        const addon = loadRawAddon();
        if (!addon || !["linux", "darwin"].includes(process.platform)) return;
        const hostileFds = [-1, -0, 2 ** 31, 3.5, Number.NaN, "10"];
        const fields = [
            "hostToPeerFd",
            "hostToPeerDataReadyFd",
            "hostToPeerCapacityReadyFd",
            "peerToHostFd",
            "peerToHostDataReadyFd",
            "peerToHostCapacityReadyFd",
        ];
        for (const fd of hostileFds) {
            for (const field of fields) {
                expectRejectedWithoutEffects(addon, {
                    ...validRawDescriptor(),
                    [field]: fd,
                });
            }
        }
    });

    test("rejects malformed, non-ASCII, and aliased grant text", () => {
        const addon = loadRawAddon();
        if (!addon || !["linux", "darwin"].includes(process.platform)) return;
        const valid = validRawDescriptor();
        // The unmutated fixture decodes under the current layout, so every rejection below is
        // caused by its mutation rather than by a stale grant encoding.
        expect(addon.grantDecodes(testGrantHex(0, 0xab))).toBe(true);
        expect(addon.grantDecodes(testGrantHex(1, 0xcd))).toBe(true);
        const hostileGrants = [
            "\u00e9".repeat(GRANT_BYTES), // UTF-8 length 2 * GRANT_BYTES, non-ASCII
            testGrantHex(0, 0xab).toUpperCase(),
            testGrantHex(0, 0xab).slice(0, GRANT_BYTES * 2 - 1), // truncation
            `${testGrantHex(0, 0xab)}0`, // trailing digit
            `${testGrantHex(0, 0xab).slice(0, GRANT_BYTES * 2 - 2)}g0`, // non-hex tail
            "SENTINEL_GRANT_TEXT".padEnd(GRANT_BYTES * 2, "0"),
            "",
            42,
        ];
        // An image of the former 126-byte layout, which led with a two-byte layout field, is not a grant.
        const former = `0400${testGrantHex(0, 0xab)}`;
        expect(addon.grantDecodes(former)).toBe(false);
        hostileGrants.push(former);
        for (const grant of hostileGrants) {
            expectRejectedWithoutEffects(addon, {
                ...valid,
                hostToPeerGrant: grant,
            });
        }
        expectRejectedWithoutEffects(addon, {
            ...validRawDescriptor(),
            peerToHostCapacityReadyFd: 10,
        });
        expectRejectedWithoutEffects(addon, {
            ...validRawDescriptor(),
            peerToHostGrant: testGrantHex(0, 0xab),
        });
        // Lanes are fixed per direction: 0 host-to-peer, 1 peer-to-host.
        expectRejectedWithoutEffects(addon, {
            ...validRawDescriptor(),
            hostToPeerGrant: testGrantHex(1, 0xab),
            peerToHostGrant: testGrantHex(0, 0xcd),
        });
        expectRejectedWithoutEffects(addon, {
            ...validRawDescriptor(),
            hostToPeerGrant: testGrantHex(2, 0xab),
            peerToHostGrant: testGrantHex(3, 0xcd),
        });
    });

    test("accessor objects and proxies get one bounded redacted error", () => {
        const addon = loadRawAddon();
        if (!addon || !["linux", "darwin"].includes(process.platform)) return;
        let reads = 0;
        const accessor = {
            ...validRawDescriptor(),
            get hostToPeerFd(): number {
                reads += 1;
                throw new Error("SENTINEL_ACCESSOR_THROW");
            },
        };
        try {
            addon.attach(accessor);
            throw new Error("attach unexpectedly succeeded");
        } catch (error) {
            const message =
                error instanceof Error ? error.message : String(error);
            expect(message).toBe("invalid shared-memory descriptor");
            expect(message).not.toContain("SENTINEL");
            expect((error as { cause?: unknown }).cause).toBeUndefined();
        }
        expect(reads).toBe(1);
        expect(addon.activeChannelCount()).toBe(0);

        const flipping = new Proxy(validRawDescriptor(), {
            get(target, property, receiver) {
                if (property === "hostToPeerFd") return Number.NaN;
                return Reflect.get(target, property, receiver);
            },
        });
        expectRejectedWithoutEffects(addon, flipping);
    });

    test("a wrong profile is refused before any attachment effect", () => {
        const addon = loadRawAddon();
        if (!addon || !["linux", "darwin"].includes(process.platform)) return;
        expectRejectedWithoutEffects(
            addon,
            { ...validRawDescriptor(), profile: "SENTINEL_PROFILE" },
            /shared-memory profile is unavailable/,
        );
    });

    test("a well-formed but unresolvable descriptor fails without registry effects", () => {
        const addon = loadRawAddon();
        if (!addon || !["linux", "darwin"].includes(process.platform)) return;
        expectRejectedWithoutEffects(
            addon,
            validRawDescriptor(),
            /shared-memory attachment failed/,
        );
    });
});

/** A `Response` header on route channel 1, epoch 1, correlation 1, declaring `len` bytes. */
function responseHeader(len: number): Uint8Array {
    const header = new Uint8Array(20);
    const view = new DataView(header.buffer);
    view.setUint32(0, len, true);
    view.setUint8(4, 3);
    view.setUint16(6, 1, true);
    view.setUint32(8, 1, true);
    view.setBigUint64(12, 1n, true);
    return header;
}

function patternedBody(length: number): Uint8Array {
    return Uint8Array.from({ length }, (_, index) => (index * 37 + 5) & 0xff);
}

function receivedBytes(channel: NativeChannel): number[] {
    let received: number[] | null = null;
    expect(
        channel.drainOne((lease) => {
            received = [...lease.segment(0)];
            lease.release();
        }),
    ).toBe(true);
    return received ?? [];
}

describe("addon-copied producer bodies", () => {
    test("a private body publishes through the addon copy without running fill", () => {
        const addon = loadRawAddon();
        if (!probeCapabilities().available || !supportsMechanismTests(addon)) return;
        const pair = NativeChannel.createTestPair();
        try {
            const body = patternedBody(61);
            const refsBefore = addon.activeExternalRefCount();
            let fills = 0;
            let publishes = 0;
            pair.first.produce(
                responseHeader(body.byteLength),
                body.byteLength,
                () => {
                    fills += 1;
                },
                () => {
                    publishes += 1;
                },
                body,
            );
            expect(fills).toBe(0);
            expect(publishes).toBe(1);
            expect(addon.activeExternalRefCount()).toBe(refsBefore);
            expect(receivedBytes(pair.second)).toEqual([...body]);
        } finally {
            pair.first.close();
            pair.second.close();
        }
    });

    test("shared, leased, and oversized bodies publish through fill", () => {
        if (!probeCapabilities().available) return;
        const pair = NativeChannel.createTestPair();
        try {
            const shared = new Uint8Array(new SharedArrayBuffer(8));
            shared.set(patternedBody(8));
            const oversized = patternedBody(ADDON_COPY_MAX_BYTES + 1);
            for (const body of [shared, oversized]) {
                let fills = 0;
                pair.first.produce(
                    responseHeader(body.byteLength),
                    body.byteLength,
                    (cursor) => {
                        fills += 1;
                        cursor.write(body);
                    },
                    undefined,
                    body,
                );
                expect(fills).toBe(1);
                expect(receivedBytes(pair.second)).toEqual([...body]);
            }
            // A received segment aliases the peer's shared mapping, so publishing it onward
            // copies it in JavaScript through `fill`.
            const original = patternedBody(13);
            pair.first.produce(responseHeader(13), 13, (cursor) => cursor.write(original));
            let fills = 0;
            expect(
                pair.second.drainOne((lease) => {
                    const segment = lease.segment(0);
                    pair.second.produce(
                        responseHeader(13),
                        13,
                        (cursor) => {
                            fills += 1;
                            cursor.write(segment);
                        },
                        undefined,
                        segment,
                    );
                    lease.release();
                }),
            ).toBe(true);
            expect(fills).toBe(1);
            expect(receivedBytes(pair.first)).toEqual([...original]);
        } finally {
            pair.first.close();
            pair.second.close();
        }
    });

    test("a segment alias transferred to a fresh ArrayBuffer publishes through fill", () => {
        if (!probeCapabilities().available) return;
        const pair = NativeChannel.createTestPair();
        try {
            const original = patternedBody(13);
            pair.first.produce(responseHeader(13), 13, (cursor) => cursor.write(original));
            let fills = 0;
            let transferred = false;
            expect(
                pair.second.drainOne((lease) => {
                    const segment = lease.segment(0);
                    let moved: ArrayBuffer;
                    try {
                        moved = structuredClone(segment.buffer, {
                            transfer: [segment.buffer],
                        }) as ArrayBuffer;
                    } catch {
                        lease.release();
                        return;
                    }
                    transferred = true;
                    const alias = new Uint8Array(moved);
                    expect([...alias]).toEqual([...original]);
                    pair.second.produce(
                        responseHeader(13),
                        13,
                        (cursor) => {
                            fills += 1;
                            cursor.write(alias);
                        },
                        undefined,
                        alias,
                    );
                    lease.release();
                }),
            ).toBe(true);
            if (!transferred) return;
            expect(fills).toBe(1);
            expect(receivedBytes(pair.first)).toEqual([...original]);
        } finally {
            pair.first.close();
            pair.second.close();
        }
    });

    test("the addon copy refuses a body that is not a Uint8Array before reserving", () => {
        const addon = loadRawAddon();
        if (!supportsMechanismTests(addon)) return;
        const pair = addon.createTestPair();
        try {
            for (const body of [new Uint16Array(2), new DataView(new ArrayBuffer(4)), "body"]) {
                let published = 0;
                expect(() =>
                    addon.produceBytes(pair.first, responseHeader(4), body, () => {
                        published += 1;
                    }),
                ).toThrow(/body must be a Uint8Array/);
                expect(published).toBe(0);
            }
            expect(addon.poll(pair.second, () => {})).toBe(false);
        } finally {
            addon.close(pair.first);
            addon.close(pair.second);
        }
    });
});
