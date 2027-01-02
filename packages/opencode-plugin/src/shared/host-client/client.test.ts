import {
    afterAll,
    afterEach,
    beforeAll,
    beforeEach,
    describe,
    expect,
    mock,
    setSystemTime,
    spyOn,
    test,
} from "bun:test";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { RING_FULL_MESSAGE } from "@eidnara/shm-native";
import { WIRE_DIGEST } from "../host-lifecycle/compatibility";
import {
    DAEMON_ID,
    FakeDaemon,
    IDENTITY,
    KEY,
    ROUTE_CHANNEL,
    ROUTE_EPOCH,
    writeConnectionFile,
} from "./__tests__/fake-daemon";
import { selectAwsSource } from "./aws-source";
import { HostClient, type HostClientOptions, type HostDiagnosticsEvent } from "./client";
import { Deadline } from "./deadline";
import { HostCallError, HostClientError } from "./errors";
import { exactCount, exactI64, exactU64 } from "./exact-json";
import type { ByteBudget } from "./frame-channel";
import { FrameType } from "./protocol";
import type { RouteHandle } from "./route-handle";
import { serializedJsonText, serializeJsonBody } from "./serialized-json-body";
import { MOVED_CLAIM, sourceClaims } from "./source-claim";
import { AdmissionClass, type BindIdentity, type ProviderAddresses } from "./types";

async function waitUntil(check: () => boolean, timeoutMs = 3_000): Promise<void> {
    const startedAt = Date.now();
    while (!check()) {
        if (Date.now() - startedAt > timeoutMs) throw new Error("waitUntil timed out");
        await delay(2);
    }
}

async function rejection(promise: Promise<unknown>): Promise<HostCallError> {
    try {
        await promise;
    } catch (error) {
        expect(error).toBeInstanceOf(HostCallError);
        return error as HostCallError;
    }
    throw new Error("expected the promise to reject");
}

const HOST_OPS = ["route.open", "catalog.list", "host.shutdown", "host.status", "host.projects"];

function catalogResponse(overrides: Record<string, unknown> = {}): Record<string, unknown> {
    const module = (id: string): Record<string, unknown> => ({
        module_id: id,
        module_version: "0.1.0",
        roles: [],
        control_ops: [],
    });
    return {
        op: "catalog.list",
        generation: 1,
        host_ops: HOST_OPS,
        modules: [module("context"), module("local_embeddings"), module("model_execution")],
        ...overrides,
    };
}

const MANAGED_TARGET = { kind: "management_surface", module_id: "mod" } as const;

let tmpDir = "";
let fileCounter = 0;
let clients: HostClient[] = [];

beforeAll(async () => {
    tmpDir = await mkdtemp(path.join(os.tmpdir(), "eidnara-host-client-"));
});

afterAll(async () => {
    if (tmpDir) await rm(tmpDir, { recursive: true, force: true });
});

beforeEach(() => {
    clients = [];
});

afterEach(async () => {
    setSystemTime();
    for (const client of clients) await client.closeAsync().catch(() => {});
});

async function connected(
    overrides: Partial<HostClientOptions> = {},
): Promise<{ client: HostClient; daemon: FakeDaemon }> {
    const daemon = new FakeDaemon();
    const client = await HostClient.connect({
        connectionFile: await writeConnectionFile(path.join(tmpDir, `conn-${++fileCounter}.json`)),
        identity: IDENTITY,
        shutdownDeadlineMs: 500,
        requestTimeoutMs: 3_000,
        channelFactory: daemon.channelFactory,
        ...overrides,
    });
    clients.push(client);
    return { client, daemon };
}

describe("HostClient", () => {
    test("a route handle carries the credential differences of its answer and no word it cannot read", async () => {
        const { client, daemon } = await connected();
        const open = async (member: Record<string, unknown>, channel: number) => {
            const opening = client.routeOpen(MANAGED_TARGET, IDENTITY);
            const request = await daemon.nextRequest();
            daemon.respond(request.header, {
                op: "route.open",
                route_channel: channel,
                route_epoch: ROUTE_EPOCH,
                ...member,
            });
            return (await opening).credentialDifferences;
        };

        expect(await open({}, 11)).toBeUndefined();
        expect(await open({ credential_differences: null }, 12)).toBeUndefined();
        expect(await open({ credential_differences: {} }, 13)).toEqual({});
        expect(
            await open(
                {
                    credential_differences: {
                        anthropic: "differs",
                        google: "absent_on_host",
                        openai: "absent_on_route",
                        "amazon-bedrock": "a_later_word",
                        "a-later-provider": "differs",
                    },
                },
                14,
            ),
        ).toEqual({ anthropic: "differs", google: "absent_on_host", openai: "absent_on_route" });
    });

    test("a route handle names the providers that its route claims no key for and the host has none for", async () => {
        const { client, daemon } = await connected();
        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY, {
            credentialSource: { OPENAI_API_KEY: "sk" },
            awsSource: { mode: "environment" },
        });
        const request = await daemon.nextRequest();
        daemon.respond(request.header, {
            op: "route.open",
            route_channel: 11,
            route_epoch: ROUTE_EPOCH,
            credential_differences: { google: "absent_on_route" },
        });
        expect((await opening).keyless).toEqual(["anthropic", "amazon-bedrock"]);
    });

    test("plain Pi-style objects cannot collide with the serialized body identity", async () => {
        const { client, daemon } = await connected();
        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY);
        await daemon.acceptRouteOpen();
        const route = await opening;
        const body = {
            method: "transform",
            text: "not wire authority",
            serialized: "{}",
            body: {},
            value: {},
            page: {},
            bytes: 0,
            [Symbol("serialized JSON body")]: '{"method":"wrong"}',
        };
        expect(serializedJsonText(body)).toBeUndefined();
        const expected = new TextEncoder().encode(JSON.stringify(body));
        const waiting = client.request(route, body);
        void waiting.catch(() => {});
        const frame = await daemon.next();
        expect(frame.body).toEqual(expected);
        daemon.respond(frame.header, { ok: true });
        await waiting;
    });

    test("a route.open that is written has the client's own time to be answered, whatever end its caller gives for the write", async () => {
        const { client, daemon } = await connected();
        const sendBy = Deadline.start(20);
        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY, { sendBy });
        const open = await daemon.nextRequest();
        await Bun.sleep(40);
        expect(sendBy.isExpired()).toBe(true);
        daemon.respond(open.header, {
            op: "route.open",
            route_channel: ROUTE_CHANNEL,
            route_epoch: ROUTE_EPOCH,
        });
        expect((await opening).channel).toBe(ROUTE_CHANNEL);
        expect(client.authenticated).not.toBeNull();
    });

    test("a route.open without an answer gives the connection up at the end of that time", async () => {
        const { client, daemon } = await connected({ routeOpenDeadlineMs: 50 });
        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY);
        opening.catch(() => {});
        expect((await daemon.nextRequest()).json.op).toBe("route.open");
        await expect(opening).rejects.toMatchObject({ kind: "outcome_unknown" });
        expect(client.authenticated).toBeNull();
    });

    test("a request that is aborted behind its write is cancelled once", async () => {
        const { client, daemon } = await connected();
        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY);
        await daemon.acceptRouteOpen();
        const route = await opening;
        const caller = new AbortController();
        const waiting = client
            .request(route, { method: "ping" }, { signal: caller.signal })
            .catch((error: unknown) => error);
        const { header } = await daemon.next();
        caller.abort();
        const aborted = (await waiting) as HostCallError;
        expect(aborted).toMatchObject({ kind: "outcome_unknown", code: "aborted" });
        await Bun.sleep(5);
        const sent: unknown[] = [];
        for (let frame = daemon.drain(); frame; frame = daemon.drain())
            sent.push([frame.header.ty, frame.header.corr]);
        expect(sent).toEqual([[FrameType.Cancel, header.corr]]);
        daemon.respond(header, { ok: true });
        await aborted.cleanup;
    });

    test("a body that is written behind the end to send it is not sent, whatever time is left for the answer", async () => {
        const { client, daemon } = await connected();
        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY);
        await daemon.acceptRouteOpen();
        const route = await opening;
        let now = 0;
        const sendBy = Deadline.start(50, () => now);
        const slow = {
            toJSON: () => {
                now = 50;
                return { method: "ping" };
            },
        };
        await expect(client.request(route, slow, { sendBy })).rejects.toMatchObject({
            kind: "not_sent",
            code: "deadline_expired",
        });
        await Bun.sleep(5);
        expect(daemon.drain()).toBeNull();
        expect(client.authenticated).not.toBeNull();
    });

    test("encodes a serialized snapshot without another body stringify", async () => {
        const { client, daemon } = await connected();
        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY);
        await daemon.acceptRouteOpen();
        const route = await opening;
        let reads = 0;
        const body = {
            method: "transform",
            get messages() {
                reads += 1;
                return [{ text: reads === 1 ? "é😀\ud800" : "changed on later read" }];
            },
        };
        const stringify = spyOn(JSON, "stringify");
        try {
            const page = serializeJsonBody(body);
            const bytes = Buffer.byteLength(serializedJsonText(page));
            // The text is authoritative: it comes from the first getter read, and the
            // shallow view never rewrites it.
            const readsAfterBuild = reads;
            body.method = "mutated";
            (page.messages as Array<{ text: string }>)[0]!.text = "inspection edit";
            expect(Reflect.set(page, "method", "wrong")).toBe(false);
            const callsBeforeSend = stringify.mock.calls.length;
            const waiting = client.request(route, page);
            void waiting.catch(() => {});
            const frame = await daemon.next();
            expect(stringify.mock.calls.length).toBe(callsBeforeSend);
            expect(reads).toBe(readsAfterBuild);
            expect(frame.headerBytes).toBeDefined();
            const header = frame.headerBytes!;
            expect(new DataView(header.buffer, header.byteOffset).getUint32(0, true)).toBe(bytes);
            expect(frame.body).toEqual(
                new TextEncoder().encode(
                    '{"method":"transform","messages":[{"text":"é😀\\ud800"}]}',
                ),
            );
            expect(frame.body.byteLength).toBe(bytes);
            daemon.respond(frame.header, { ok: true });
            await waiting;
        } finally {
            stringify.mockRestore();
        }
    });

    test("managed call opens a cached route once and reuses it", async () => {
        const { client, daemon } = await connected();

        const first = client.call<{ ok: boolean }>("mod", "ping");
        const open = await daemon.acceptRouteOpen();
        expect(open.target).toEqual({ kind: "management_surface", module_id: "mod" });
        expect(await daemon.answerRouted({ ok: true })).toEqual({ method: "ping" });
        expect(await first).toEqual({ ok: true });

        const second = client.call<{ ok: boolean }>("mod", "ping", { n: 2 });
        expect(await daemon.answerRouted({ ok: true })).toEqual({
            method: "ping",
            params: { n: 2 },
        });
        expect(await second).toEqual({ ok: true });
        expect(client.cachedManagedRouteCount).toBe(1);
    });

    test("a route claims a provider that the harness calls elsewhere by no credential", async () => {
        const credentialSource = { ANTHROPIC_API_KEY: "secret", OPENAI_API_KEY: "secret" };
        const { client, daemon } = await connected({ credentialSource });
        const target = { kind: "tool_provider", module_id: "mod" } as const;
        const identity = { project_root: "/project", harness: "opencode", session: "s" };
        const opening = client.routeOpen(target, identity, { moved: ["anthropic"] });
        const opened = await daemon.acceptRouteOpen();
        await opening;
        const claims = (opened.identity as { credential_fingerprints?: Record<string, string> })
            .credential_fingerprints;
        const own = sourceClaims(KEY, "opencode", credentialSource, selectAwsSource({}));
        expect(claims).toEqual({ anthropic: MOVED_CLAIM, openai: own.openai as string });
    });

    test("a route states where its harness calls each provider, and nothing outside the form of an entry", async () => {
        const { client, daemon } = await connected({ credentialSource: {} });
        const stated = async (addresses?: ProviderAddresses) => {
            const opening = client.routeOpen(MANAGED_TARGET, IDENTITY, addresses && { addresses });
            const request = await daemon.nextRequest();
            channel += 1;
            daemon.respond(request.header, {
                op: "route.open",
                route_channel: channel,
                route_epoch: ROUTE_EPOCH,
            });
            await opening;
            return request.json.identity;
        };
        let channel = 10;
        const bedrock = { "amazon-bedrock": "not_moved" };
        expect(
            await stated({ ...bedrock, openai: "https://gw.corp/v1", google: "https://GW.corp" }),
        ).toHaveProperty("provider_addresses", { ...bedrock, openai: "https://gw.corp/v1" });
        // The host takes no address for Bedrock, and an empty map would state nothing.
        for (const nothing of [undefined, {}, { "amazon-bedrock": "https://gw.corp" }])
            expect(await stated(nothing)).not.toHaveProperty("provider_addresses");
    });

    test("reopening after retirement derives credential_fingerprints from the current credential row", async () => {
        const credentialSource: Record<string, string | undefined> = {
            ANTHROPIC_API_KEY: "anthropic-secret",
        };
        const { client, daemon } = await connected({ credentialSource });

        const first = client.call("mod", "ping");
        const firstOpen = await daemon.acceptRouteOpen();
        const identity = firstOpen.identity as { credential_fingerprints?: Record<string, string> };
        expect(identity.credential_fingerprints).toEqual(
            sourceClaims(KEY, "opencode", credentialSource, selectAwsSource({})),
        );
        await daemon.answerRouted({ ok: true });
        await first;

        daemon.send({ ty: FrameType.Goodbye, channel: 0, epoch: 0 });
        await waitUntil(() => client.publication === null);

        delete credentialSource.ANTHROPIC_API_KEY;
        const second = client.call("mod", "ping");
        const secondOpen = await daemon.acceptRouteOpen();
        const reopened = secondOpen.identity as { credential_fingerprints?: unknown };
        expect(reopened.credential_fingerprints).toBeUndefined();
        await daemon.answerRouted({ ok: true });
        await second;
    });

    test("a captured profile source claims the selector and ignores a rotated static row", async () => {
        const awsSource = selectAwsSource({
            HOME: "/home/u",
            AWS_PROFILE: "corp",
            AWS_REGION: "us-east-1",
        });
        const credentialSource: Record<string, string | undefined> = {
            AWS_ACCESS_KEY_ID: "ASIA1",
            AWS_SECRET_ACCESS_KEY: "s1",
            AWS_REGION: "us-east-1",
        };
        const { client, daemon } = await connected({ credentialSource, awsSource });
        const first = client.call("mod", "ping");
        const firstOpen = await daemon.acceptRouteOpen();
        const claims = (firstOpen.identity as { credential_fingerprints?: unknown })
            .credential_fingerprints;
        expect(claims).toEqual(sourceClaims(KEY, "opencode", {}, awsSource));
        await daemon.answerRouted({ ok: true });
        await first;

        daemon.send({ ty: FrameType.Goodbye, channel: 0, epoch: 0 });
        await waitUntil(() => client.publication === null);
        credentialSource.AWS_ACCESS_KEY_ID = "ASIA2";
        credentialSource.AWS_SECRET_ACCESS_KEY = "s2";
        const second = client.call("mod", "ping");
        const secondOpen = await daemon.acceptRouteOpen();
        expect(
            (secondOpen.identity as { credential_fingerprints?: unknown }).credential_fingerprints,
        ).toEqual(claims);
        await daemon.answerRouted({ ok: true });
        await second;
    });

    test("hostShutdown refuses to send when expectedDaemonId does not match the authenticated daemon", async () => {
        const { client, daemon } = await connected();

        const other = Uint8Array.from(DAEMON_ID, (byte) => byte ^ 0xff);
        let failure: unknown;
        try {
            await client.hostShutdown({ timeoutMs: 500, expectedDaemonId: other });
        } catch (error) {
            failure = error;
        }
        expect(failure).toBeInstanceOf(HostCallError);
        expect((failure as HostCallError).kind).toBe("not_sent");
        expect((failure as HostCallError).code).toBe("daemon_generation_changed");
        expect(daemon.drain()).toBeNull();

        const matching = client.hostShutdown({ expectedDaemonId: DAEMON_ID });
        const shutdown = await daemon.nextRequest();
        expect(shutdown.json).toEqual({ op: "host.shutdown" });
        daemon.respond(shutdown.header, { op: "host.shutdown" });
        await matching;
    });

    test("managed route cache releases slots whose route is gone", async () => {
        const { client, daemon } = await connected();

        const first = client.call("mod", "ping");
        await daemon.acceptRouteOpen();
        await daemon.answerRouted({ ok: true });
        await first;
        expect(client.cachedManagedRouteCount).toBe(1);

        daemon.send({ ty: FrameType.Goodbye, channel: ROUTE_CHANNEL, epoch: ROUTE_EPOCH });
        await waitUntil(() => client.cachedManagedRouteCount === 0);

        const second = client.call(
            "mod",
            "ping",
            {},
            { identity: { ...IDENTITY, session: "session-2" } },
        );
        await daemon.acceptRouteOpen();
        await daemon.answerRouted({ ok: true });
        await second;
        expect(client.cachedManagedRouteCount).toBe(1);

        daemon.send({ ty: FrameType.Goodbye, channel: 0, epoch: 0 });
        await waitUntil(() => client.publication === null);
        expect(client.cachedManagedRouteCount).toBe(0);
    });

    test("diagnostics rate limiting survives a backward wall-clock step", async () => {
        let nowMs = 1_000_000;
        const clock = (): number => nowMs;
        const wallStart = new Date("2026-01-01T00:00:00Z");
        setSystemTime(wallStart);
        const events: HostDiagnosticsEvent[] = [];
        const { client, daemon } = await connected({
            clock,
            diagnostics: (event) => events.push(event),
            maxDiagnosticEventsPerSecond: 2,
        });

        const first = client.hostStatus();
        const status = await daemon.nextRequest();
        daemon.respond(status.header, {
            op: "host.status",
            health: "ok",
            metrics: { components: {} },
        });
        await first;
        expect(events.length).toBe(2);

        setSystemTime(new Date(wallStart.getTime() - 3_600_000));
        nowMs += 2_000;
        const second = client.hostStatus();
        const again = await daemon.nextRequest();
        daemon.respond(again.header, {
            op: "host.status",
            health: "ok",
            metrics: { components: {} },
        });
        await second;
        expect(events.length).toBeGreaterThan(2);
    });

    test("an already-aborted signal or Sheddable admission is rejected not_sent before any byte is published", async () => {
        const { client, daemon } = await connected();

        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY);
        await daemon.acceptRouteOpen();
        const handle = await opening;

        const controller = new AbortController();
        controller.abort();
        const aborted = await rejection(
            client.request(handle, { method: "ping" }, { signal: controller.signal }),
        );
        expect(aborted.kind).toBe("not_sent");
        expect(aborted.code).toBe("aborted");
        await aborted.cleanup;
        expect(daemon.drain()).toBeNull();

        const sheddable = await rejection(
            client.request(
                handle,
                { method: "ping" },
                { admissionClass: AdmissionClass.Sheddable },
            ),
        );
        expect(sheddable.kind).toBe("not_sent");
        expect(sheddable.code).toBe("invalid_admission_class");
        expect(daemon.drain()).toBeNull();
    });

    test("a principal is sent only where one is named, and no managed route is shared between two", async () => {
        const { client, daemon } = await connected();
        const principals = [undefined, "Jos\u{e9}", "jos\u{e9}", "Jose\u{301}", "Jose\u{301} "];
        for (const [index, principal] of principals.entries()) {
            const identity = principal === undefined ? IDENTITY : { ...IDENTITY, principal };
            const call = client.call("mod", "ping", undefined, { identity });
            const open = await daemon.nextRequest();
            expect(open.json.op).toBe("route.open");
            const sent = open.json.identity as Record<string, unknown>;
            expect("principal" in sent).toBe(principal !== undefined);
            expect(sent.principal).toBe(principal);
            daemon.respond(open.header, {
                op: "route.open",
                route_channel: 7 + index,
                route_epoch: 1,
            });
            const routed = await daemon.nextRequest();
            expect(routed.header.channel).toBe(7 + index);
            daemon.respond(routed.header, { ok: true });
            await call;
        }
        expect(client.cachedManagedRouteCount).toBe(principals.length);
        // A null at run time is no name and no absence: it takes no kept route, and the host is asked and refuses it.
        const identity = { ...IDENTITY, principal: null as unknown as string };
        const refused = rejection(client.call("mod", "ping", undefined, { identity }));
        const open = await daemon.nextRequest();
        expect(open.json).toMatchObject({ op: "route.open", identity: { principal: null } });
        daemon.fail(open.header, { code: "invalid_control_request", message: "principal" });
        expect((await refused).code).toBe("invalid_control_request");
    });

    test("a write to the caller's identity behind the call changes neither the principal sent nor the route kept", async () => {
        const { client, daemon } = await connected();
        const identity = { ...IDENTITY, principal: "alice" };
        const answerOpen = async (principal: string, channel: number): Promise<void> => {
            const open = await daemon.nextRequest();
            expect(open.json.op).toBe("route.open");
            expect((open.json.identity as Record<string, unknown>).principal).toBe(principal);
            daemon.respond(open.header, {
                op: "route.open",
                route_channel: channel,
                route_epoch: 1,
            });
        };
        const answerCall = async (channel: number): Promise<void> => {
            const routed = await daemon.nextRequest();
            expect(routed.header.channel).toBe(channel);
            daemon.respond(routed.header, { ok: true });
        };
        const first = client.call("mod", "ping", undefined, { identity });
        identity.principal = "bob";
        await answerOpen("alice", 7);
        await answerCall(7);
        await first;
        const bobs = client.call("mod", "ping", undefined, { identity });
        await answerOpen("bob", 8);
        await answerCall(8);
        await bobs;
        const again = client.call("mod", "ping", undefined, {
            identity: { ...IDENTITY, principal: "alice" },
        });
        await answerCall(7);
        await again;

        const direct = client.routeOpen(MANAGED_TARGET, identity);
        identity.principal = "carol";
        await answerOpen("bob", 9);
        await direct;

        // A replay behind a dead route opens the route of the principal that the call began for.
        const replayed = client.call("mod", "ping", undefined, { identity });
        identity.principal = "dave";
        await answerOpen("carol", 10);
        const dead = await daemon.nextRequest();
        daemon.fail(dead.header, { code: "unknown_channel", message: "stale route" });
        await answerOpen("carol", 11);
        await answerCall(11);
        await replayed;
    });

    test("a write to the identity given at connect changes no later call", async () => {
        const identity = { ...IDENTITY, principal: "alice" };
        const { client, daemon } = await connected({ identity });
        identity.principal = "bob";
        const call = client.call("mod", "ping");
        const open = await daemon.nextRequest();
        expect((open.json.identity as Record<string, unknown>).principal).toBe("alice");
        daemon.respond(open.header, { op: "route.open", route_channel: 7, route_epoch: 1 });
        const routed = await daemon.nextRequest();
        daemon.respond(routed.header, { ok: true });
        await call;
    });

    test("managed route cache keys cannot collide on delimiter bytes inside identity fields", async () => {
        const { client, daemon } = await connected();

        const first = client.call("mod", "ping", undefined, {
            identity: { ...IDENTITY, harness: "x\u0000y", session: "z" },
        });
        await daemon.acceptRouteOpen();
        await daemon.answerRouted({ ok: true });
        await first;

        const second = client.call("mod", "ping", undefined, {
            identity: { ...IDENTITY, harness: "x", session: "y\u0000z" },
        });
        const open = await daemon.nextRequest();
        expect(open.json.op).toBe("route.open");
        expect((open.json.identity as BindIdentity).session).toBe("y\u0000z");
        daemon.respond(open.header, { op: "route.open", route_channel: 8, route_epoch: 1 });
        const routed = await daemon.nextRequest();
        expect(routed.header.channel).toBe(8);
        daemon.respond(routed.header, { ok: true });
        await second;
        expect(client.cachedManagedRouteCount).toBe(2);
    });

    test("closeAsync is bounded by the shutdown deadline while a reconnect is still in flight", async () => {
        let reads = 0;
        let releaseReconnect: (() => void) | undefined;
        const stalled = new Promise<void>((resolve) => {
            releaseReconnect = resolve;
        });
        const { client, daemon } = await connected({
            handshakeTimeoutMs: 10_000,
            shutdownDeadlineMs: 100,
            connectionFileAfterOpen: () => {
                reads += 1;
                return reads === 1 ? undefined : stalled;
            },
        });

        daemon.send({ ty: FrameType.Goodbye, channel: 0, epoch: 0 });
        await waitUntil(() => client.publication === null);
        const reconnecting = client.hostStatus({ timeoutMs: 10_000 });
        reconnecting.catch(() => {});
        await waitUntil(() => reads === 2);

        const startedAt = performance.now();
        await client.closeAsync();
        expect(performance.now() - startedAt).toBeLessThan(2_000);
        releaseReconnect?.();
        let failure: unknown;
        try {
            await reconnecting;
        } catch (error) {
            failure = error;
        }
        expect(failure).toBeInstanceOf(HostClientError);
        expect((failure as HostClientError).code).toBe("client_closed");
    });

    test("requests on a live handle are refused once closeAsync has started", async () => {
        const { client, daemon } = await connected({ sleep: async () => {} });
        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY);
        await daemon.acceptRouteOpen();
        const route = await opening;

        const closing = client.closeAsync();
        const late = client.request(route, { method: "ping" });
        const lateBinary = client.requestBinary(route, new Uint8Array(1));
        const lateStream = client.requestStream(route, { method: "ping" });
        for (const pending of [late, lateBinary, lateStream]) {
            let failure: unknown;
            try {
                await pending;
            } catch (error) {
                failure = error;
            }
            expect(failure).toBeInstanceOf(HostClientError);
            expect((failure as HostClientError).code).toBe("client_closed");
        }
        await closing;
    });

    test("a route Goodbye delivered with the route.open response fails the open instead of publishing a dead handle", async () => {
        const { client, daemon } = await connected({ sleep: async () => {} });

        const direct = client.routeOpen(MANAGED_TARGET, IDENTITY);
        const open = await daemon.nextRequest();
        daemon.respond(open.header, {
            op: "route.open",
            route_channel: ROUTE_CHANNEL,
            route_epoch: ROUTE_EPOCH,
        });
        daemon.send({ ty: FrameType.Goodbye, channel: ROUTE_CHANNEL, epoch: ROUTE_EPOCH });
        const failure = await rejection(direct);
        expect(failure.kind).toBe("terminal");
        expect(failure.code).toBe("route_gone");

        const managed = client.call("mod", "ping");
        const reopen = await daemon.nextRequest();
        daemon.respond(reopen.header, {
            op: "route.open",
            route_channel: ROUTE_CHANNEL,
            route_epoch: ROUTE_EPOCH,
        });
        daemon.send({ ty: FrameType.Goodbye, channel: ROUTE_CHANNEL, epoch: ROUTE_EPOCH });
        await daemon.acceptRouteOpen();
        await daemon.answerRouted({ ok: true });
        expect(await managed).toEqual({ ok: true });
    });

    test("a rejected bind ends the open at once, direct and managed, with no second route.open", async () => {
        const { client, daemon } = await connected({ sleep: async () => {} });
        const rejected = { code: "bind_rejected", message: "did not load in time" };
        const opens = [
            () => client.routeOpen(MANAGED_TARGET, IDENTITY),
            () => client.call("mod", "ping"),
        ];

        for (const opening of opens) {
            const failed = rejection(opening());
            const open = await daemon.nextRequest();
            expect(open.json.op).toBe("route.open");
            daemon.fail(open.header, rejected);
            const failure = await failed;
            expect(failure.kind).toBe("terminal");
            expect(failure.code).toBe("bind_rejected");
            expect(daemon.drain()).toBeNull();
        }
    });

    test("a route.open success without a nameable handle retires the generation", async () => {
        const { client, daemon } = await connected();

        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY);
        const open = await daemon.nextRequest();
        daemon.respond(open.header, { op: "route.open", route_channel: 0, route_epoch: 1 });
        const failure = await rejection(opening);
        expect(failure.code).toBe("malformed_control_response");
        expect(client.authenticated).toBeNull();
    });

    test("host.status requires metrics.components", async () => {
        const { client, daemon } = await connected();

        const missing = client.hostStatus();
        const first = await daemon.nextRequest();
        const own = { op: "host.status", wire_digest: WIRE_DIGEST };
        daemon.respond(first.header, { ...own, health: "ok", metrics: {} });
        expect((await rejection(missing)).code).toBe("malformed_control_response");

        const present = client.hostStatus();
        const second = await daemon.nextRequest();
        daemon.respond(second.header, {
            op: "host.status",
            health: "ok",
            metrics: { components: { storage_state: "ready" } },
        });
        expect((await present).metrics).toEqual({ components: { storage_state: "ready" } });
    });

    test("host.status names another build's host whatever form the rest of its answer has", async () => {
        const { client, daemon } = await connected();
        const foreign = "0".repeat(64);
        for (const wire_digest of [foreign, undefined]) {
            const status = client.hostStatus();
            const request = await daemon.nextRequest();
            daemon.respond(request.header, { op: "host.status", health: "fine", wire_digest });
            expect(await status).toEqual({
                health: "failing",
                metrics: { components: {} },
                ...(wire_digest && { wireDigest: wire_digest }),
            });
        }
    });

    test("host.status names the host's wire word, and none where it is absent or of another form", async () => {
        const { client, daemon } = await connected();
        const word = "0123456789abcdef".repeat(4);
        for (const [wire_digest, wireDigest] of [
            [word, word],
            [undefined, undefined],
            [word.toUpperCase(), undefined],
            [word.slice(1), undefined],
            [7, undefined],
        ]) {
            const status = client.hostStatus();
            const request = await daemon.nextRequest();
            const metrics = { components: {} };
            daemon.respond(request.header, {
                op: "host.status",
                health: "ok",
                wire_digest,
                metrics,
            });
            expect((await status).wireDigest).toBe(wireDigest as string | undefined);
        }
    });

    // Rejects a client that hands on a list it did not check, whose reader would count or print what is not there.
    test("host.projects hands on a well-formed list or the word that there is none, and refuses the rest", async () => {
        const { client, daemon } = await connected();
        const answered = async (body: unknown) => {
            const listed = client.hostProjects();
            const { header, json } = await daemon.nextRequest();
            expect(header.channel).toBe(0);
            expect(json).toEqual({ op: "host.projects" });
            daemon.respond(header, { op: "host.projects", ...(body as object) });
            return listed;
        };
        const project = {
            digest: "ab".repeat(32),
            path: "/work/a",
            directory: "absent",
            memories: 2,
            waiting: { pi: 1 },
        };
        const { path: _path, directory: _directory, ...unplaced } = project;
        const list = { state: "available" as const, projects: [project, unplaced], more: 3 };
        // Strict, so that a project without a path owns no member of that name either.
        expect(await answered(list)).toStrictEqual(list as never);
        const further = [{ ...project, principal: "made up" }, unplaced];
        expect(await answered({ ...list, projects: further })).toStrictEqual(list as never);
        expect(await answered({ state: "unavailable" })).toEqual({ state: "unavailable" });

        const broken: unknown[] = [
            { ...list, state: "starting" },
            { ...list, projects: undefined },
            { ...list, more: undefined },
            { ...list, more: -1 },
            ...[
                null,
                { ...project, digest: "AB".repeat(32) },
                { ...project, path: 7 },
                { ...project, path: undefined },
                { ...project, directory: undefined },
                { ...project, directory: "gone" },
                { ...project, memories: 1.5 },
                { ...project, waiting: [] },
                { ...project, waiting: null },
                { ...project, waiting: { pi: "1" } },
                { ...project, waiting: { pi: 0 } },
            ].map((one) => ({ ...list, projects: [project, one] })),
        ];
        for (const body of broken)
            expect((await rejection(answered(body))).code).toBe("malformed_control_response");
    });

    test("host.projects of a host without the operation fails as unsupported", async () => {
        const { client, daemon } = await connected();
        const listed = client.hostProjects();
        const { header } = await daemon.nextRequest();
        daemon.fail(header, { code: "unsupported_operation", message: "made up" });
        expect((await rejection(listed)).code).toBe("unsupported_operation");
    });

    test("catalog.list requires the fixed host_ops and the ordered module list", async () => {
        const { client, daemon } = await connected();

        const rejects = async (response: Record<string, unknown>): Promise<void> => {
            const snapshot = client.catalogSnapshot();
            const request = await daemon.nextRequest();
            daemon.respond(request.header, response);
            expect((await rejection(snapshot)).code).toBe("malformed_control_response");
        };
        await rejects(catalogResponse({ modules: [] }));
        await rejects(catalogResponse({ host_ops: HOST_OPS.slice(0, 4) }));
        await rejects(catalogResponse({ host_ops: [...HOST_OPS, "wake.create"] }));
        const shuffled = catalogResponse();
        shuffled.modules = (shuffled.modules as unknown[]).slice().reverse();
        await rejects(shuffled);

        const accepted = client.catalogSnapshot();
        const request = await daemon.nextRequest();
        daemon.respond(request.header, catalogResponse({ extra: true }));
        const snapshot = await accepted;
        expect(snapshot.hostOps).toEqual(HOST_OPS);
        expect(snapshot.modules.map((module) => module.module_id)).toEqual([
            "context",
            "local_embeddings",
            "model_execution",
        ]);
    });

    test("an empty credential derivation removes a caller-supplied credential_fingerprints claim", async () => {
        const { client, daemon } = await connected({ credentialSource: {} });

        const call = client.call("mod", "ping", undefined, {
            identity: { ...IDENTITY, credential_fingerprints: { anthropic: "ab".repeat(32) } },
        });
        const open = await daemon.acceptRouteOpen();
        expect((open.identity as BindIdentity).credential_fingerprints).toBeUndefined();
        await daemon.answerRouted({ ok: true });
        await call;
    });

    test("a rejecting async diagnostics observer never surfaces an unhandled rejection", async () => {
        const unhandled: unknown[] = [];
        const onUnhandled = (reason: unknown): void => {
            unhandled.push(reason);
        };
        process.on("unhandledRejection", onUnhandled);
        try {
            const { client, daemon } = await connected({
                diagnostics: async () => {
                    throw new Error("observer failed");
                },
            });
            const status = client.hostStatus();
            const request = await daemon.nextRequest();
            daemon.respond(request.header, {
                op: "host.status",
                health: "ok",
                metrics: { components: {} },
            });
            await status;
            await delay(5);
        } finally {
            process.off("unhandledRejection", onUnhandled);
        }
        expect(unhandled).toEqual([]);
    });

    test("an owner's stale daemon expectation does not fail a joiner that expects the connected daemon", async () => {
        const { client, daemon } = await connected();
        const other = Uint8Array.from(DAEMON_ID, (byte) => byte ^ 0xff);

        const stale = client.call("mod", "ping", undefined, { expectedDaemonId: other });
        const fresh = client.call("mod", "ping", undefined, { expectedDaemonId: DAEMON_ID });
        expect((await rejection(stale)).code).toBe("daemon_generation_changed");

        await daemon.acceptRouteOpen();
        // The joiner still owns its replay token, so a host no-dispatch proof reopens the route.
        const routed = await daemon.nextRequest();
        daemon.fail(routed.header, { code: "unknown_channel", message: "stale route" });
        await daemon.acceptRouteOpen();
        await daemon.answerRouted({ ok: true });
        expect(await fresh).toEqual({ ok: true });
    });

    test("a non-canonical error body never exposes a code to replay policy", async () => {
        const { client, daemon } = await connected();

        const call = client.call("mod", "ping");
        await daemon.acceptRouteOpen();
        const routed = await daemon.nextRequest();
        daemon.fail(routed.header, { code: "unknown_channel" });
        const failure = await rejection(call);
        expect(failure.kind).toBe("terminal");
        expect(failure.code).toBe("malformed_error_body");
        expect(daemon.drain()).toBeNull();

        const advised = client.call("mod", "ping");
        const again = await daemon.nextRequest();
        daemon.fail(again.header, { code: "queue_full", message: "busy", retry_after_ms: 50 });
        const terminal = await rejection(advised);
        expect(terminal.code).toBe("queue_full");
        expect(terminal.retry_after_ms).toBe(50);
    });

    /** A client with a request that is with the host, one that waits for a full ring, and one more route than control frames can wait. */
    async function behindFullRing(overrides: Partial<HostClientOptions> = {}, own?: FakeDaemon) {
        const { client, daemon: dialed } = await connected(overrides);
        const daemon = own ?? dialed;
        const open = async (channel: number): Promise<RouteHandle> => {
            const session = `session-${channel}`;
            const opening = client.routeOpen(MANAGED_TARGET, { ...IDENTITY, session });
            const request = await daemon.nextRequest();
            daemon.respond(request.header, {
                op: "route.open",
                route_channel: channel,
                route_epoch: epochOf(channel),
            });
            return await opening;
        };
        const [first, second] = [await open(1), await open(2)];
        const leaving: RouteHandle[] = [];
        for (let channel = 3; channel <= 35; channel += 1) leaving.push(await open(channel));
        const sent = client.request(first, { method: "ping" });
        const { header } = await daemon.nextRequest();

        const { native } = daemon.link;
        const produce = native.produce;
        native.armCapacity = () => true;
        /** Lets `frames` more frames into the ring, which is full behind them. */
        const free = (frames = Number.POSITIVE_INFINITY): void => {
            let left = frames;
            native.produce = (...args: Parameters<typeof produce>) => {
                if (left <= 0) throw new Error(RING_FULL_MESSAGE);
                left -= 1;
                produce(...args);
            };
        };
        free(0);
        const waiting = client.request(second, { method: "ping" });
        return { client, daemon, leaving, sent, header, waiting, free, second };
    }

    /** An epoch for each route here, none of them the first: the host closes no route for a Goodbye with another epoch. */
    const epochOf = (channel: number): number => 100 + channel;

    /** The channels of the Goodbyes that the host has not read yet, of a queue that holds nothing else. Each names its route whole. */
    function goodbyes(daemon: FakeDaemon): number[] {
        const channels: number[] = [];
        for (let frame = daemon.drain(); frame; frame = daemon.drain()) {
            const { ty, channel, epoch, corr } = frame.header;
            expect({ ty, epoch, corr }).toEqual({
                ty: FrameType.Goodbye,
                epoch: epochOf(channel),
                corr: 0n,
            });
            channels.push(channel);
        }
        return channels;
    }

    test("the closes of many routes go one behind the other, so a full ring does not cost the connection", async () => {
        const { client, daemon, leaving, sent, header, waiting, free } = await behindFullRing();
        const closes = leaving.map((route) => client.closeRoute(route));
        await delay(5);
        expect(client.authenticated).not.toBeNull();

        // The ring takes the request that waits, and is full again as the closes see an empty queue.
        free(1);
        daemon.respond(header, { ok: true });
        expect(await sent).toEqual({ ok: true });
        const behind = await daemon.nextRequest();
        await delay(5);
        expect(client.authenticated).not.toBeNull();

        free();
        daemon.respond(behind.header, { ok: true });
        expect(await waiting).toEqual({ ok: true });
        await Promise.all(closes);
        expect(goodbyes(daemon)).toEqual(leaving.map((route) => route.channel));
    });

    test("closes that begin while the first Goodbye goes out at once send each Goodbye once", async () => {
        const { client, daemon, leaving, sent, header, waiting, free } = await behindFullRing();
        free();
        daemon.respond(header, { ok: true });
        expect(await sent).toEqual({ ok: true });
        const behind = await daemon.nextRequest();
        // The first Goodbye takes the room for one frame, and the second waits for the ring.
        free(1);
        const three = leaving.slice(0, 3);
        const channels = three.map((route) => route.channel);
        const closes = Promise.all(three.map((route) => client.closeRoute(route)));
        await delay(5);
        expect(goodbyes(daemon)).toEqual(channels.slice(0, 1));
        free();
        daemon.respond(behind.header, { ok: true });
        expect(await waiting).toEqual({ ok: true });
        await closes;
        expect(goodbyes(daemon)).toEqual(channels.slice(1));
        expect(client.authenticated).not.toBeNull();
    });

    test("a close whose time ends before a full ring has room keeps its turn, and the host hears of it then", async () => {
        const { client, daemon, leaving, sent, header, waiting, free } = await behindFullRing({
            shutdownDeadlineMs: 20,
        });
        // Begun at one time they end at one time, whatever their number.
        const began = performance.now();
        await Promise.all(leaving.map((route) => client.closeRoute(route)));
        expect(performance.now() - began).toBeLessThan(20 * leaving.length);
        expect(client.authenticated).not.toBeNull();

        free();
        daemon.respond(header, { ok: true });
        expect(await sent).toEqual({ ok: true });
        const behind = await daemon.nextRequest();
        daemon.respond(behind.header, { ok: true });
        expect(await waiting).toEqual({ ok: true });
        await delay(5);
        expect(goodbyes(daemon)).toEqual(leaving.map((route) => route.channel));
        expect(client.authenticated).not.toBeNull();
    });

    test("a Goodbye passes with the frames ahead of it, also where the queue is never empty", async () => {
        const { client, daemon, leaving, sent, header, waiting, free, second } =
            await behindFullRing();
        const [route] = leaving as [RouteHandle];
        const closing = client.closeRoute(route);
        const later = client.request(second, { method: "ping" });
        // Room for the request that waited before the close and for one frame more.
        free(2);
        daemon.respond(header, { ok: true });
        expect(await sent).toEqual({ ok: true });
        await closing;
        const ahead = await daemon.nextRequest();
        expect(goodbyes(daemon)).toEqual([route.channel]);

        free();
        daemon.respond(ahead.header, { ok: true });
        expect(await waiting).toEqual({ ok: true });
        daemon.respond((await daemon.nextRequest()).header, { ok: true });
        expect(await later).toEqual({ ok: true });
    });

    test("a Goodbye that the ring refuses for another reason does not hold up the ones behind it", async () => {
        const { client, daemon, leaving, sent, header, waiting, free } = await behindFullRing();
        free();
        daemon.respond(header, { ok: true });
        expect(await sent).toEqual({ ok: true });
        daemon.respond((await daemon.nextRequest()).header, { ok: true });
        expect(await waiting).toEqual({ ok: true });
        const { native } = daemon.link;
        const produce = native.produce;
        native.produce = () => {
            native.produce = produce;
            throw new Error("the ring went wrong once");
        };
        await Promise.all(leaving.map((route) => client.closeRoute(route)));
        expect(goodbyes(daemon)).toEqual(leaving.slice(1).map((route) => route.channel));
        expect(client.authenticated).not.toBeNull();
    });

    /** The overrides of a client whose memory for waiting frames a test can fill, and the wait between two looks at it. */
    function withBudget() {
        const daemon = new FakeDaemon();
        let budget: ByteBudget | undefined;
        const pause = Promise.withResolvers<void>();
        const sleep = mock(() => pause.promise);
        const channelFactory: typeof daemon.channelFactory = (options) => {
            budget = options.budget;
            return daemon.channelFactory(options);
        };
        /** Takes what is left of the memory, and answers with the way to give it back. */
        const fill = (): (() => void) => {
            const { cap, used } = budget as ByteBudget;
            budget?.charge(cap - used);
            return () => budget?.release(cap - used);
        };
        return { daemon, fill, sleep, pause, overrides: { channelFactory, sleep } };
    }

    test("a Goodbye for which there is no memory waits for it, and costs the connection nothing", async () => {
        const { daemon, fill, sleep, pause, overrides } = withBudget();
        const { client } = await connected(overrides);
        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY);
        daemon.respond((await daemon.nextRequest()).header, {
            op: "route.open",
            route_channel: ROUTE_CHANNEL,
            route_epoch: epochOf(ROUTE_CHANNEL),
        });
        const route = await opening;
        const empty = fill();
        const closing = client.closeRoute(route);
        await delay(5);
        // Nothing waits in the queue, so only the pause keeps the sender from asking without end.
        expect(sleep).toHaveBeenCalledTimes(1);
        expect(client.authenticated).not.toBeNull();
        expect(goodbyes(daemon)).toEqual([]);

        empty();
        pause.resolve();
        await closing;
        expect(goodbyes(daemon)).toEqual([ROUTE_CHANNEL]);
        expect(client.authenticated).not.toBeNull();
    });

    test("a Goodbye goes out as soon as the frames that held the memory are in the ring, without a pause", async () => {
        const { daemon, fill, sleep, overrides } = withBudget();
        const { client, leaving, sent, header, waiting, free, second } = await behindFullRing(
            overrides,
            daemon,
        );
        const empty = fill();
        const [route] = leaving as [RouteHandle];
        const closing = client.closeRoute(route);
        await delay(5);
        expect(goodbyes(daemon)).toEqual([]);

        // The request that waits goes out, and its memory is all that is free.
        free();
        daemon.respond(header, { ok: true });
        expect(await sent).toEqual({ ok: true });
        const behind = await daemon.nextRequest();
        await closing;
        expect(goodbyes(daemon)).toEqual([route.channel]);
        expect(sleep).not.toHaveBeenCalled();

        empty();
        daemon.respond(behind.header, { ok: true });
        expect(await waiting).toEqual({ ok: true });
        const later = client.request(second, { method: "ping" });
        daemon.respond((await daemon.nextRequest()).header, { ok: true });
        expect(await later).toEqual({ ok: true });
    });

    test("the closes that wait end with the connection", async () => {
        const { client, daemon, leaving, sent, waiting } = await behindFullRing({
            shutdownDeadlineMs: 60_000,
        });
        for (const request of [sent, waiting]) request.catch(() => undefined);
        const closes = Promise.all(leaving.map((route) => client.closeRoute(route)));
        await delay(1);
        daemon.send({ ty: FrameType.Goodbye, channel: 0, epoch: 0 });
        await closes;
        expect(client.authenticated).toBeNull();
    });

    // Rejects a connection that holds a process which has nothing else to do: under a call that waits for its answer, under
    // a close that waits for a route, and under a dial. A cut client dials no more.
    test("a process that cuts its clients ends ahead of a daemon that gives no answer", async () => {
        const script = path.join(tmpDir, "cut.ts");
        const at = (name: string) => JSON.stringify(path.join(import.meta.dir, name));
        const file = await writeConnectionFile(path.join(tmpDir, "cut.json"));
        await writeFile(
            script,
            `import { FakeDaemon, IDENTITY } from ${at("__tests__/fake-daemon.ts")};
            import { cutHostClients, HostClient } from ${at("client.ts")};
            const options = { connectionFile: ${JSON.stringify(file)}, identity: IDENTITY, requestTimeoutMs: 60_000, handshakeTimeoutMs: 60_000, routeOpenDeadlineMs: 60_000, shutdownDeadlineMs: 60_000 };
            const connect = () => HostClient.connect({ ...options, channelFactory: new FakeDaemon().channelFactory });
            const waits = [];
            const asking = await connect();
            waits.push(asking.hostStatus());
            const closing = await connect();
            waits.push(closing.routeOpen({ kind: "management_surface", module_id: "mod" }, IDENTITY));
            await new Promise((resolve) => setTimeout(resolve, 20));
            const closed = closing.closeAsync();
            const silent = () => ({ start: () => new Promise(() => undefined), close: () => undefined, takesControl: () => true });
            waits.push(HostClient.connect({ ...options, channelFactory: silent as never }));
            const ends = Promise.allSettled(waits);
            await new Promise((resolve) => setTimeout(resolve, 20));
            cutHostClients();
            await closed;
            const kinds = (await ends).map(({ status }) => status);
            const again = await asking.hostStatus().then(() => "answered", (error) => error.code);
            console.log(JSON.stringify([...kinds, again]));`,
        );
        const run = Bun.spawn([process.execPath, script], { stdout: "pipe", stderr: "inherit" });
        try {
            expect(await Promise.race([run.exited, delay(20_000)])).toBe(0);
        } finally {
            run.kill("SIGKILL");
        }
        const said = JSON.parse(await new Response(run.stdout).text());
        expect(said).toEqual(["rejected", "rejected", "rejected", "client_closed"]);
    }, 30_000);

    test("closeAsync retires the generation even when connection Goodbye cannot be queued", async () => {
        const { client, daemon } = await connected();
        daemon.link.native.produce = () => {
            throw new Error("shared-memory ring is full");
        };

        await client.closeAsync();
        expect(client.authenticated).toBeNull();
        expect(client.isClosed).toBe(true);
    });

    test("a route.open that waits for a full ring is not written behind the end to send it, or behind its own", async () => {
        for (const [sendByMs, later] of [
            [100, 500],
            [5_000, 1_500],
        ] as const) {
            let passed = 0;
            const clock = (): number => performance.now() + passed;
            const { client, daemon, sent, header, waiting, free } = await behindFullRing({
                clock,
                routeOpenDeadlineMs: 1_000,
            });
            const opening = rejection(
                client.routeOpen(MANAGED_TARGET, IDENTITY, {
                    sendBy: Deadline.start(sendByMs, clock),
                }),
            );
            // One of the two ends has passed as the ring has room again, and no timer has said so yet.
            await delay(1);
            passed = later;
            free();
            daemon.respond(header, { ok: true });
            expect(await sent).toEqual({ ok: true });
            const behind = await daemon.nextRequest();
            expect(behind.json).toEqual({ method: "ping" });
            daemon.respond(behind.header, { ok: true });
            expect(await waiting).toEqual({ ok: true });
            expect((await opening).kind).toBe("not_sent");
            expect(daemon.drain()).toBeNull();
            expect(client.authenticated).not.toBeNull();
        }
    });

    test("a route.open connects no longer than its own time, whatever end its caller gives for the write", async () => {
        const daemon = new FakeDaemon();
        let dials = 0;
        const { client } = await connected({
            routeOpenDeadlineMs: 500,
            handshakeTimeoutMs: 4_000,
            channelFactory: (options) => {
                const channel = daemon.channelFactory(options);
                dials += 1;
                if (dials > 1) channel.start = () => new Promise(() => {});
                return channel;
            },
        });
        daemon.send({ ty: FrameType.Goodbye, channel: 0, epoch: 0 });
        await waitUntil(() => client.publication === null);
        const began = performance.now();
        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY, {
            sendBy: Deadline.start(4_000),
        });
        await expect(opening).rejects.toThrow();
        expect(performance.now() - began).toBeLessThan(3_000);
        expect(dials).toBe(2);
    });

    test("a route.open success that reuses a live channel retires the generation", async () => {
        const { client, daemon } = await connected();

        const first = client.routeOpen(MANAGED_TARGET, IDENTITY);
        await daemon.acceptRouteOpen();
        await first;

        const second = client.routeOpen(MANAGED_TARGET, { ...IDENTITY, session: "session-2" });
        const open = await daemon.nextRequest();
        daemon.respond(open.header, {
            op: "route.open",
            route_channel: ROUTE_CHANNEL,
            route_epoch: ROUTE_EPOCH + 1,
        });
        const failure = await rejection(second);
        expect(failure.code).toBe("malformed_control_response");
        expect(client.authenticated).toBeNull();
    });

    test("a default routed response decodes as JSON.parse does, so module payloads forwarded to OpenCode never carry a bigint", async () => {
        const { client, daemon } = await connected();
        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY);
        await daemon.acceptRouteOpen();
        const handle = await opening;

        // A transform recipe inserts session message values verbatim; a model-written integer past 2^53 must round as before rather than refuse the recipe.
        const routed = client.request(handle, { method: "transform" });
        const request = await daemon.nextRequest();
        daemon.respondText(
            request.header,
            '{"status":"ok","operations":[{"op":"insert","values":[{"role":"assistant","tool_input":{"seed":9007199254740993,"stamp_ns":1758400000000000000}}]}]}',
        );
        const recipe = (await routed) as {
            operations: { values: { tool_input: Record<string, unknown> }[] }[];
        };
        const inserted = recipe.operations[0]?.values[0]?.tool_input;
        expect(inserted?.seed).toBe(9007199254740992);
        expect(inserted?.stamp_ns).toBe(1758400000000000000);
        expect(typeof inserted?.seed).toBe("number");
        expect(() => JSON.stringify(recipe)).not.toThrow();

        // A lexeme wider than 64 bits is still valid JSON on the default path; only exact decoding refuses it.
        const wide = client.request(handle, { method: "read" });
        const wideRequest = await daemon.nextRequest();
        daemon.respondText(wideRequest.header, '{"n":100000000000000000001}');
        expect(((await wide) as { n: unknown }).n).toBe(1e20);
    });

    test("integer lexemes a double cannot reproduce arrive exact through exact-integer routed and control responses", async () => {
        const events: HostDiagnosticsEvent[] = [];
        const { client, daemon } = await connected({ diagnostics: (event) => events.push(event) });
        const opening = client.routeOpen(MANAGED_TARGET, IDENTITY);
        await daemon.acceptRouteOpen();
        const handle = await opening;

        const routed = client.request(handle, { method: "read" }, { exactIntegers: true });
        const request = await daemon.nextRequest();
        daemon.respondText(
            request.header,
            '{"at_limit":9007199254740992,"past_limit":9007199254740993,"even":9007199254740994,' +
                '"u64_max":18446744073709551615,"i64_min":-9223372036854775808,"i64_max":9223372036854775807,' +
                '"fraction":1.5,"exponent":1e3,"negative_zero":-0,"rounded":9007199254740993e0,"digits":"9007199254740993","nested":[[9007199254740993]]}',
        );
        const value = (await routed) as Record<string, unknown>;
        expect(value.at_limit).toBe(9007199254740992n);
        expect(value.past_limit).toBe(9007199254740993n);
        expect(value.even).toBe(9007199254740994n);
        expect(value.u64_max).toBe(18446744073709551615n);
        expect(value.i64_min).toBe(-9223372036854775808n);
        expect(value.i64_max).toBe(9223372036854775807n);
        expect(value.fraction).toBe(1.5);
        expect(value.exponent).toBe(1000);
        expect(value.negative_zero).toBe(-0);
        // An exponent spelling is an f64 token: it decodes as the (rounded) double, as before.
        expect(value.rounded).toBe(9007199254740992);
        expect(value.digits).toBe("9007199254740993");
        expect(value.nested).toEqual([[9007199254740993n]]);
        // Adjacent unequal wire integers never compare equal after decoding.
        expect(value.at_limit === value.past_limit).toBe(false);
        // The count domain admits 2^53 exactly and refuses its neighbor and every unsupported shape.
        expect(exactCount(value.at_limit)).toBe(9007199254740992);
        expect(exactCount(value.past_limit)).toBeNull();
        expect(exactCount(value.even)).toBeNull();
        expect(exactCount(value.fraction)).toBeNull();
        // A rounded double and `-0` are outside every wire-integer domain, whatever their spelling.
        expect(exactCount(value.rounded)).toBeNull();
        expect(exactU64(value.rounded)).toBeNull();
        expect(exactCount(value.negative_zero)).toBeNull();
        expect(exactI64(value.negative_zero)).toBeNull();
        expect(exactCount(-1)).toBeNull();
        expect(exactCount(null)).toBeNull();
        expect(exactCount(undefined)).toBeNull();
        expect(exactU64(value.u64_max)).toBe(18446744073709551615n);
        expect(exactU64(value.i64_min)).toBeNull();
        expect(exactI64(value.i64_min)).toBe(-9223372036854775808n);
        expect(exactI64(value.i64_max)).toBe(9223372036854775807n);
        expect(exactI64(value.u64_max)).toBeNull();

        // A lexeme wider than any 64-bit integer refuses the whole body as invalid JSON; the diagnostics carry no payload.
        const refused = client.request(handle, { method: "read" }, { exactIntegers: true });
        const wide = await daemon.nextRequest();
        daemon.respondText(wide.header, '{"n":100000000000000000001}');
        const error = await rejection(refused);
        expect(error.code).toBe("invalid_response_body");
        expect(
            JSON.stringify(events, (_key, entry) =>
                typeof entry === "bigint" ? entry.toString() : entry,
            ),
        ).not.toContain("100000000000000000001");

        const status = client.hostStatus();
        const control = await daemon.nextRequest();
        daemon.respondText(
            control.header,
            '{"op":"host.status","health":"ok","metrics":{"components":{},"jobs_ready":9007199254740993,"jobs_done":7}}',
        );
        const snapshot = await status;
        expect(snapshot.metrics.jobs_ready).toBe(9007199254740993n);
        expect(exactCount(snapshot.metrics.jobs_ready)).toBeNull();
        expect(exactCount(snapshot.metrics.jobs_done)).toBe(7);
    });

    test("routeOpen omits the ambient consumer identity only when asked, for that bind alone", async () => {
        const saved = {
            module: process.env.EIDNARA_MODULE_ID,
            nonce: process.env.EIDNARA_LAUNCH_NONCE,
        };
        process.env.EIDNARA_MODULE_ID = "context";
        process.env.EIDNARA_LAUNCH_NONCE = "nonce-1";
        try {
            const { client, daemon } = await connected();
            const ambient = client.routeOpen(MANAGED_TARGET, IDENTITY);
            const first = await daemon.acceptRouteOpen();
            await ambient;
            expect(first.consumer_identity).toEqual({
                module_id: "context",
                launch_nonce: "nonce-1",
            });

            const observer = client.routeOpen(
                MANAGED_TARGET,
                { ...IDENTITY, harness: "cli", session: "eidnara-review:1" },
                { consumerIdentity: null },
            );
            const open = await daemon.nextRequest();
            expect(open.json.op).toBe("route.open");
            expect("consumer_identity" in open.json).toBe(false);
            daemon.respond(open.header, { op: "route.open", route_channel: 9, route_epoch: 1 });
            await observer;

            const again = client.routeOpen(MANAGED_TARGET, IDENTITY);
            const third = await daemon.nextRequest();
            expect(third.json.consumer_identity).toEqual({
                module_id: "context",
                launch_nonce: "nonce-1",
            });
            daemon.respond(third.header, { op: "route.open", route_channel: 10, route_epoch: 1 });
            await again;
            expect(process.env.EIDNARA_MODULE_ID).toBe("context");
        } finally {
            if (saved.module === undefined) delete process.env.EIDNARA_MODULE_ID;
            else process.env.EIDNARA_MODULE_ID = saved.module;
            if (saved.nonce === undefined) delete process.env.EIDNARA_LAUNCH_NONCE;
            else process.env.EIDNARA_LAUNCH_NONCE = saved.nonce;
        }
    });

    test("aborting a managed call during route setup detaches it without cancelling the shared open", async () => {
        const { client, daemon } = await connected();
        const controller = new AbortController();

        const aborted = client.call("mod", "ping", undefined, { signal: controller.signal });
        const other = client.call("mod", "ping");
        const open = await daemon.nextRequest();
        expect(open.json.op).toBe("route.open");
        controller.abort();
        const failure = await rejection(aborted);
        expect(failure.kind).toBe("not_sent");
        expect(failure.code).toBe("aborted");

        daemon.respond(open.header, {
            op: "route.open",
            route_channel: ROUTE_CHANNEL,
            route_epoch: ROUTE_EPOCH,
        });
        expect(await daemon.answerRouted({ ok: true })).toEqual({ method: "ping" });
        expect(await other).toEqual({ ok: true });
        expect(client.cachedManagedRouteCount).toBe(1);
    });
});
