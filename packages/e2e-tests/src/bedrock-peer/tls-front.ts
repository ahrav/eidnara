import { generateKeyPairSync, randomBytes, sign } from "node:crypto";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { type AddressInfo, connect, createServer, type Server, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { CREDENTIALS } from "./credentials";
import type { BedrockPeer } from "./server";

/** Bedrock's own host, which a harness calls where its configuration names no other. */
const BEDROCK_HOST = `bedrock-runtime.${CREDENTIALS.region}.amazonaws.com`;
/** What OpenCode's start asks for by itself, with a plugin or without. */
const HARNESS_HOSTS = ["registry.npmjs.org", "models.opencode.ai", "models.dev"];
const DAYS = 2;
/**
 * How long the first answer on a connection takes, as it would from another machine. Node.js 24.24 takes a new connection
 * on which bytes wait ahead of its request for one that broke off ("socket hang up"), and on the loopback they can.
 */
const DISTANCE_MS = 20;

export interface TlsFront {
    /** What a harness is started with so that its calls to Bedrock reach the peer. Its daemon hands them on. */
    readonly env: Readonly<Record<string, string>>;
    /** The other hosts that were asked for. None of them was reached. */
    readonly refused: string[];
    stop(): Promise<void>;
}

/** One value of ASN.1 in its DER form. */
function der(tag: number, ...parts: Uint8Array[]): Buffer {
    const body = Buffer.concat(parts);
    const size: number[] = [];
    for (let left = body.length; left > 0; left >>= 8) size.unshift(left & 0xff);
    const head = body.length < 0x80 ? [tag, body.length] : [tag, 0x80 | size.length, ...size];
    return Buffer.concat([Buffer.from(head), body]);
}

/**
 * A key and a certificate for Bedrock's host, which only a process that is given `file` trusts. Node.js signs and makes no
 * certificate, so its fields are written here (RFC 5280), and no program has to be there for it.
 */
function makeIdentity(dir: string): { key: string; cert: string; file: string } {
    const { publicKey, privateKey } = generateKeyPairSync("ec", { namedCurve: "P-256" });
    const [SEQUENCE, SET, INTEGER, TEXT, OCTETS, TRUE] = [0x30, 0x31, 2, 0x0c, 4, 0xff];
    const oid = (...bytes: number[]) => der(6, Buffer.from(bytes));
    const time = (at: number) =>
        der(0x17, Buffer.from(`${new Date(at).toISOString().replace(/\D/g, "").slice(2, 14)}Z`));
    const day = 86_400_000;
    const ecdsaWithSha256 = der(SEQUENCE, oid(0x2a, 0x86, 0x48, 0xce, 0x3d, 4, 3, 2));
    const commonName = der(SEQUENCE, oid(0x55, 4, 3), der(TEXT, Buffer.from("eidnara e2e peer")));
    const name = der(SEQUENCE, der(SET, commonName));
    const host = der(SEQUENCE, der(0x82, Buffer.from(BEDROCK_HOST)));
    const isAuthority = der(SEQUENCE, der(1, Buffer.from([TRUE])));
    const signed = der(
        SEQUENCE,
        der(0xa0, der(INTEGER, Buffer.from([2]))),
        der(INTEGER, Buffer.from([1]), randomBytes(8)),
        ecdsaWithSha256,
        name,
        der(SEQUENCE, time(Date.now() - day), time(Date.now() + DAYS * day)),
        name,
        publicKey.export({ type: "spki", format: "der" }),
        der(
            0xa3,
            der(
                SEQUENCE,
                der(SEQUENCE, oid(0x55, 0x1d, 0x11), der(OCTETS, host)),
                der(SEQUENCE, oid(0x55, 0x1d, 0x13), der(OCTETS, isAuthority)),
            ),
        ),
    );
    const signature = der(3, Buffer.from([0]), sign("sha256", signed, privateKey));
    const lines = der(SEQUENCE, signed, ecdsaWithSha256, signature).toString("base64");
    const cert = `-----BEGIN CERTIFICATE-----\n${lines.match(/.{1,64}/g)?.join("\n")}\n-----END CERTIFICATE-----\n`;
    const file = join(dir, "cert.pem");
    writeFileSync(file, cert);
    return { key: privateKey.export({ type: "pkcs8", format: "pem" }) as string, cert, file };
}

/**
 * Stands where a company's proxy would: a harness that calls Bedrock at its public address, as one does whose
 * configuration moves nothing, reaches `peer` over TLS. A built daemon takes no other address for OpenCode's calls.
 */
export async function startTlsFront(
    peer: BedrockPeer,
    /** The hosts beside Bedrock's that are let through. */
    passes: readonly string[] = HARNESS_HOSTS,
): Promise<TlsFront> {
    const dir = mkdtempSync(join(tmpdir(), "eidnara-tls-front-"));
    const sockets = new Set<Socket>();
    const refused: string[] = [];
    let server: Server | undefined;
    const stop = async (): Promise<void> => {
        for (const socket of sockets) socket.destroy();
        await new Promise<void>((resolve) => (server ? server.close(() => resolve()) : resolve()));
        rmSync(dir, { recursive: true, force: true });
    };
    try {
        const { key, cert, file } = makeIdentity(dir);
        const peerPort = await peer.startTls({ key, cert });
        const keep = (socket: Socket): Socket => {
            sockets.add(socket);
            socket.on("close", () => sockets.delete(socket));
            return socket;
        };
        server = createServer((client) => {
            keep(client).on("error", () => client.destroy());
            let head = Buffer.alloc(0);
            const read = (chunk: Buffer): void => {
                head = Buffer.concat([head, chunk]);
                const end = head.indexOf("\r\n\r\n");
                if (end < 0) return;
                client.off("data", read);
                client.pause();
                const [, host = "", port = ""] =
                    /^CONNECT ([^\s:]+):(\d+) /.exec(head.toString("latin1")) ?? [];
                const isPeer = host === BEDROCK_HOST && port === "443";
                if (!isPeer && !passes.includes(host)) {
                    refused.push(host || head.toString("latin1").split("\r\n", 1)[0] || "?");
                    client.end("HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\n\r\n");
                    return;
                }
                const target = isPeer
                    ? connect(peerPort, "127.0.0.1")
                    : connect(Number(port), host);
                keep(target).on("error", () => client.destroy());
                client.on("close", () => target.destroy());
                target.on("close", () => client.destroy());
                target.once("connect", () => {
                    client.write("HTTP/1.1 200 Connection Established\r\n\r\n");
                    target.write(head.subarray(end + 4));
                    client.pipe(target);
                    target.once("data", (first: Buffer) => {
                        target.pause();
                        setTimeout(() => {
                            client.write(first);
                            target.pipe(client);
                        }, DISTANCE_MS);
                    });
                });
            };
            client.on("data", read);
        });
        const listening = server;
        await new Promise<void>((resolve) => listening.listen(0, "127.0.0.1", () => resolve()));
        const address = `http://127.0.0.1:${(listening.address() as AddressInfo).port}`;
        return { env: { HTTPS_PROXY: address, NODE_EXTRA_CA_CERTS: file }, refused, stop };
    } catch (error) {
        await stop();
        throw error;
    }
}
