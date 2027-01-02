import { expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { connect as dial } from "node:net";
import { connect as secure } from "node:tls";
import { CREDENTIALS } from "./credentials";
import { BedrockPeer } from "./server";
import { startTlsFront } from "./tls-front";

const HOST = `bedrock-runtime.${CREDENTIALS.region}.amazonaws.com`;

/** What the front answers a caller that asks it for `host`, and the certificate that stands behind it. */
async function asked(env: Readonly<Record<string, string>>, host: string): Promise<string> {
    const at = new URL(env.HTTPS_PROXY ?? "");
    const socket = dial(Number(at.port), at.hostname);
    socket.write(`CONNECT ${host}:443 HTTP/1.1\r\nhost: ${host}:443\r\n\r\n`);
    const head = await new Promise<string>((resolve) =>
        socket.once("data", (bytes) => resolve(bytes.toString("latin1").split("\r\n", 1)[0] ?? "")),
    );
    if (!head.includes(" 200 ")) return head;
    const ca = readFileSync(env.NODE_EXTRA_CA_CERTS ?? "", "utf8");
    return new Promise((resolve) => {
        const trusted = secure({ socket, ca, servername: HOST });
        trusted.once("secureConnect", () => {
            resolve(trusted.authorized ? "trusted" : String(trusted.authorizationError));
            trusted.destroy();
        });
        trusted.once("error", (error: Error) => resolve(error.message));
    });
}

it("stands behind Bedrock's own host with a certificate that its file vouches for, and lets no other host through", async () => {
    const peer = new BedrockPeer(CREDENTIALS);
    await peer.start();
    const front = await startTlsFront(peer, []);
    try {
        // Node.js 24.24 gives a new connection up where the answer is there ahead of its request, as it can be at 0 ms.
        const began = performance.now();
        expect(await asked(front.env, HOST)).toBe("trusted");
        expect(performance.now() - began).toBeGreaterThan(20);
        expect(await asked(front.env, "registry.npmjs.org")).toBe("HTTP/1.1 403 Forbidden");
        expect(front.refused).toEqual(["registry.npmjs.org"]);
    } finally {
        await front.stop();
        await peer.stop();
    }
});
