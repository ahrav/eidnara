import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { type AddressInfo, connect, createServer, type Server, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { CREDENTIALS } from "./scenario";
import type { BedrockPeer } from "./server";

/** Bedrock's own host, which a harness calls where its configuration names no other. */
const BEDROCK_HOST = `bedrock-runtime.${CREDENTIALS.region}.amazonaws.com`;
/** What OpenCode's start asks for by itself, with a plugin or without. */
const HARNESS_HOSTS = ["registry.npmjs.org", "models.opencode.ai", "models.dev"];
const DAYS = "2";

export interface TlsFront {
    /** What a harness is started with so that its calls to Bedrock reach the peer. Its daemon hands them on. */
    readonly env: Readonly<Record<string, string>>;
    /** The other hosts that were asked for. None of them was reached. */
    readonly refused: string[];
    stop(): Promise<void>;
}

/** A key and a certificate for Bedrock's host, which only a process that is given \`file\` trusts. */
function makeIdentity(dir: string): { key: string; cert: string; file: string } {
    const [keyFile, file] = [join(dir, "key.pem"), join(dir, "cert.pem")];
    const made = spawnSync(
        "openssl",
        [
            ...["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1"],
            ...["-nodes", "-days", DAYS, "-keyout", keyFile, "-out", file],
            ...["-subj", `/CN=${BEDROCK_HOST}`, "-addext", `subjectAltName=DNS:${BEDROCK_HOST}`],
        ],
        { encoding: "utf8" },
    );
    if (made.status !== 0)
        throw new Error(`openssl made no certificate: ${made.error ?? made.stderr}`);
    return { key: readFileSync(keyFile, "utf8"), cert: readFileSync(file, "utf8"), file };
}

/**
 * Stands where a company's proxy would: a harness that calls Bedrock at its public address, as one does whose
 * configuration moves nothing, reaches `peer` over TLS. A built daemon takes no other address for OpenCode's calls.
 */
export async function startTlsFront(peer: BedrockPeer): Promise<TlsFront> {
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
                if (!isPeer && !HARNESS_HOSTS.includes(host)) {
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
                    target.pipe(client);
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
