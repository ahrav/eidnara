import { readdirSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { activeNativeChannels, NativeChannel } from "@eidnara/shm-native";
import { HostClient } from "../../../shared/host-client";
import { writeConnectionFile } from "../../../shared/host-client/__tests__/fake-daemon";
import {
    decodeHeader,
    type EnvelopeHeader,
    encodeHeader,
    FrameType,
    HEADER_LEN,
} from "../../../shared/host-client/protocol";
import { ShmFrameChannel } from "../../../shared/host-client/shm-frame-channel";
import { resetKernelClientsForTest } from "../kernel-transport";

/** One request frame the plugin wrote to a ring, as the daemon's end read it. */
export interface RingRequest {
    link: RingLink;
    header: EnvelopeHeader;
    json: Record<string, unknown>;
}

/** What a scripted answer does with one request; `undefined` leaves the default answer to run. */
export type RingScript = (request: RingRequest) => "handled" | undefined;

/**
 * The daemon's end of one connection: a real shared-memory ring pair of the native addon. The
 * plugin holds the other end through its own `ShmFrameChannel`, so every frame crosses the ring,
 * its doorbells and its leases as it does against `eidnara-host`.
 */
export class RingLink {
    readonly received: RingRequest[] = [];
    closed = false;

    constructor(
        readonly peer: NativeChannel,
        private readonly daemon: ScriptedRingDaemon,
    ) {
        peer.startReadiness(() => this.drain());
    }

    private drain(): void {
        if (this.closed) return;
        for (;;) {
            let frame: { header: EnvelopeHeader; body: Buffer } | undefined;
            const more = this.peer.drainOne((lease) => {
                const body = Buffer.alloc(lease.byteLength);
                let at = 0;
                for (let index = 0; index < lease.segmentCount; index += 1) {
                    const segment = lease.segment(index);
                    body.set(segment, at);
                    at += segment.byteLength;
                }
                frame = { header: decodeHeader(lease.header), body };
                lease.release();
            });
            if (!more) return;
            if (!frame || frame.header.ty !== FrameType.Request) continue;
            const request: RingRequest = {
                link: this,
                header: frame.header,
                json: JSON.parse(frame.body.toString("utf8")) as Record<string, unknown>,
            };
            this.received.push(request);
            this.daemon.onRequest(request);
        }
    }

    /** Writes one frame to the plugin; `len` is the body's own length unless `fields` names another. */
    send(
        fields: Partial<EnvelopeHeader> & { ty: number },
        body: Uint8Array = new Uint8Array(),
    ): void {
        const header = encodeHeader({
            len: body.byteLength,
            flags: 0,
            channel: 0,
            epoch: 0,
            corr: 0n,
            ...fields,
        } as EnvelopeHeader);
        this.sendRaw(header, body);
    }

    /** Writes header bytes as given, so a test can put on the ring what `encodeHeader` refuses. */
    sendRaw(header: Uint8Array, body: Uint8Array): void {
        if (header.byteLength !== HEADER_LEN) throw new RangeError("a header is 20 bytes");
        this.peer.produce(header, body.byteLength, (cursor) => cursor.write(body));
    }

    respond(request: EnvelopeHeader, value: unknown): void {
        this.respondText(request, JSON.stringify(value));
    }

    respondText(request: EnvelopeHeader, text: string): void {
        this.send(
            {
                ty: FrameType.Response,
                channel: request.channel,
                epoch: request.epoch,
                corr: request.corr,
            },
            new Uint8Array(Buffer.from(text)),
        );
    }

    close(): void {
        if (this.closed) return;
        this.closed = true;
        this.peer.close();
    }
}

/** What this process holds: open descriptors, threads, and the addon's open channels. */
export interface Census {
    descriptors: number;
    threads: number;
    nativeChannels: number;
}

export function census(): Census {
    return {
        descriptors: readdirSync("/proc/self/fd").length,
        threads: readdirSync("/proc/self/task").length,
        nativeChannels: activeNativeChannels(),
    };
}

/**
 * A scripted daemon on real rings. Every `HostClient.connect` of the process gets a ring pair of
 * its own in the place of the setup socket's handshake, and this class holds the daemon's end of
 * each. A request runs through the `script` first; one the script leaves alone gets the answer a
 * healthy daemon would give: a route for `route.open`, an empty anchor page, a transform that
 * keeps the window, and an accepted status for every other method.
 */
export class ScriptedRingDaemon {
    readonly links: RingLink[] = [];
    /** Every client the plugin dialed, oldest first. */
    readonly clients: HostClient[] = [];
    script: RingScript = () => undefined;
    private nextChannel = 7;

    private constructor(
        readonly root: string,
        readonly connectionFile: string,
        private readonly connect: typeof HostClient.connect,
    ) {}

    static async start(): Promise<ScriptedRingDaemon> {
        const root = await mkdtemp(join(tmpdir(), "scripted-ring-daemon-"));
        const connectionFile = await writeConnectionFile(join(root, "connection.json"));
        const connect = HostClient.connect;
        const daemon = new ScriptedRingDaemon(root, connectionFile, connect);
        HostClient.connect = async (options) => {
            const client = await connect.call(HostClient, {
                ...options,
                channelFactory: ({ budget, maxBodyLen, handlers }) => {
                    const pair = NativeChannel.createTestPair();
                    daemon.links.push(new RingLink(pair.first, daemon));
                    return new ShmFrameChannel({
                        nativeChannel: pair.second,
                        budget,
                        maxBodyLen,
                        handlers,
                    });
                },
            });
            daemon.clients.push(client);
            return client;
        };
        return daemon;
    }

    async stop(): Promise<void> {
        HostClient.connect = this.connect;
        resetKernelClientsForTest();
        for (const client of this.clients) await client.closeAsync().catch(() => {});
        for (const link of this.links) link.close();
        await rm(this.root, { recursive: true, force: true });
    }

    get link(): RingLink {
        const link = this.links.at(-1);
        if (!link) throw new Error("the plugin has dialed no connection");
        return link;
    }

    onRequest(request: RingRequest): void {
        if (this.script(request) === "handled") return;
        this.answer(request);
    }

    /** The answer of a healthy daemon. */
    answer(request: RingRequest): void {
        const { link, header, json } = request;
        if (header.channel === 0) {
            link.respond(header, {
                op: "route.open",
                route_channel: this.nextChannel++,
                route_epoch: 1,
            });
            return;
        }
        link.respond(header, healthyReply(json));
    }

    /** Closes the daemon's end of every ring whose plugin end is closed, and says how many still stand open. */
    reap(): number {
        let open = 0;
        for (const link of this.links) {
            if (link.closed) continue;
            if (link.peer.peerClosed()) link.close();
            else open += 1;
        }
        return open;
    }

    /** All requests of every connection, oldest first, whose body names `method`. */
    requests(method: string): RingRequest[] {
        return this.links.flatMap((link) =>
            link.received.filter(
                (request) => request.json.method === method || request.json.op === method,
            ),
        );
    }

    async until(done: () => boolean, timeoutMs = 5_000): Promise<void> {
        const startedAt = Date.now();
        while (!done()) {
            if (Date.now() - startedAt > timeoutMs) throw new Error("the condition did not hold");
            await delay(2);
        }
    }
}

export function healthyReply(json: Record<string, unknown>): unknown {
    if (json.method === "transform.boundary") return { anchors: [] };
    if (json.method === "transform") return keepWindow(json);
    return { state: "accepted", ok: true };
}

/** A transform answer that keeps the submitted window as it is. */
export function keepWindow(body: Record<string, unknown>): Record<string, unknown> {
    return {
        status: "ok",
        action: "SOFT",
        boundary: null,
        base_revision: body.base_revision,
        output_revision: `out-${String(body.base_revision)}`,
        operations: [
            {
                op: "keep",
                source: "input",
                start: 0,
                count: (body.native_messages as unknown[]).length,
            },
        ],
    };
}
