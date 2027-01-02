/**
 * What the checks of an installed release share: its packages, the daemon that a harness starts from them, and a proxy
 * that writes down which model provider any process of a case asks for.
 */

import { existsSync, readFileSync, rmSync } from "node:fs";
import { createServer, connect as dial, type Server, type Socket } from "node:net";
import { dirname, join } from "node:path";
import { HostClient } from "@eidnara/opencode/shared/host-client";
import { waitFor } from "./harness-primitives";
import type { RequestMatcher } from "./mock-provider/server";
import { createIsolatedEnv } from "./opencode-runner/spawn";
import { PAYLOAD_PACKAGE } from "./payload-package";
import { missingPayloadFiles, PayloadHost } from "./rust-runner/payload-host";
import { git } from "./source-corpus/materialize";

/** A first start copies the payload and opens new stores. */
const FIRST_START_MS = 300_000;

const PROVIDER_HOSTS =
    /(?:^|\.)(?:anthropic\.com|openai\.com|chatgpt\.com|googleapis\.com|amazonaws\.com(?:\.cn)?|api\.aws)$/;

/** The proxy that all processes of a case are given. It lets nobody through to a model provider, and all else passes. */
export class ProviderWatch {
    /** `host:port` of each provider's own that was asked for, in order. */
    readonly providers: string[] = [];
    /** The other hosts, for a red's text. */
    readonly others = new Set<string>();
    private readonly sockets = new Set<Socket>();
    private readonly server: Server = createServer((socket) => this.serve(socket));

    async start(): Promise<void> {
        await new Promise<void>((resolve, reject) => {
            this.server.once("error", reject);
            this.server.listen(0, "127.0.0.1", resolve);
        });
    }

    get env(): Record<string, string> {
        const address = this.server.address();
        if (address === null || typeof address === "string") throw new Error("the proxy is closed");
        const at = `http://127.0.0.1:${address.port}`;
        const direct = "127.0.0.1,localhost,::1";
        return { HTTPS_PROXY: at, https_proxy: at, NO_PROXY: direct, no_proxy: direct };
    }

    async stop(): Promise<void> {
        for (const socket of this.sockets) socket.destroy();
        await new Promise<void>((resolve) => this.server.close(() => resolve()));
    }

    private keep(socket: Socket): void {
        this.sockets.add(socket);
        socket.on("error", () => socket.destroy());
        socket.once("close", () => this.sockets.delete(socket));
    }

    private serve(client: Socket): void {
        this.keep(client);
        let head = Buffer.alloc(0);
        const read = (chunk: Buffer): void => {
            head = Buffer.concat([head, chunk]);
            const end = head.indexOf("\r\n\r\n");
            if (end < 0) return;
            client.off("data", read);
            const target = /^CONNECT (\S+):(\d+) /.exec(head.toString("latin1"));
            const host = target?.[1]?.toLowerCase() ?? "";
            const isProvider = PROVIDER_HOSTS.test(host);
            if (isProvider) this.providers.push(`${host}:${target?.[2]}`);
            else this.others.add(host || head.toString("latin1").split("\r\n", 1)[0] || "?");
            if (isProvider || target === null) {
                client.end("HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n");
                return;
            }
            const upstream = dial(Number(target[2]), host, () => {
                client.write("HTTP/1.1 200 Connection Established\r\n\r\n");
                upstream.write(head.subarray(end + 4));
                upstream.pipe(client);
                client.pipe(upstream);
            });
            this.keep(upstream);
            upstream.once("close", () => client.destroy());
            client.once("close", () => upstream.destroy());
        };
        client.on("data", read);
    }
}

/** The packages of one release, in the directory in which `npm install` of its tarballs ran. */
export interface ReleasePackages {
    openCodeDir: string;
    piDir: string;
    /** The file that `eidnara` runs. */
    cli: string;
    payloadDir: string;
}

export function installAt(directory: string): ReleasePackages {
    const scope = [join(directory, "node_modules"), directory]
        .map((root) => join(root, "@eidnara"))
        .find((path) => existsSync(join(path, "opencode")));
    if (scope === undefined) throw new Error(`no @eidnara/opencode is installed in ${directory}`);
    const payloadDir = join(scope, PAYLOAD_PACKAGE);
    const missing = missingPayloadFiles(payloadDir);
    if (missing.length > 0) throw new Error(`${payloadDir} lacks ${missing.join(", ")}`);
    return {
        openCodeDir: join(scope, "opencode"),
        piDir: join(scope, "pi"),
        cli: join(scope, "cli/dist/index.js"),
        payloadDir,
    };
}

/** The size of what the harness sends is what the session has used of its window. */
export const answerBySize: RequestMatcher = ({ system, tools, messages }) => {
    const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
    return { text: "ok", usage: { input_tokens: Math.ceil(bytes / 4), output_tokens: 10 } };
};

/** What the two harnesses share: the data root, the daemon that the harness starts there, and how to ask it. */
export class InstalledRoot {
    readonly env = createIsolatedEnv();
    readonly host: PayloadHost;
    /** Why the daemon last gave `ask` no answer, as while it opens its stores. */
    private refused = "";

    constructor(install: ReleasePackages) {
        this.host = PayloadHost.startedByHarness(this.env.dataDir, install.payloadDir);
        git(this.env.workdir, ["init", "-q"]);
    }

    /** The daemon is stopped by its own release's launcher. One that does not confirm it keeps the root and fails. */
    async end(): Promise<void> {
        await this.host.stop();
        rmSync(dirname(this.env.dataDir), { recursive: true, force: true });
    }

    async ask(
        harness: "opencode" | "pi",
        session: string,
        method: string,
    ): Promise<Record<string, unknown>> {
        const identity = { project_root: this.env.workdir, harness, session };
        const { connectionFile } = this.host;
        const client = await HostClient.connect({
            connectionFile,
            identity,
            targetKind: "tool_provider",
        });
        try {
            const target = { kind: "tool_provider", module_id: "context" } as const;
            const route = await client.routeOpen(target, identity);
            const answer = await client.request(route, { method, session_id: session });
            await client.closeRoute(route).catch(() => undefined);
            this.refused = "";
            return answer as Record<string, unknown>;
        } catch (error) {
            this.refused = `${method}: ${String(error)}`;
            throw error;
        } finally {
            await client.closeAsync().catch(() => undefined);
        }
    }

    log(): string {
        return `asked last and refused: ${this.refused}\nthe daemon's log:\n${this.host.hostLog()}`;
    }

    /** The first message starts the daemon, and nothing else does. */
    async startWith(
        prompt: (text: string) => Promise<void>,
        diagnostics: () => string,
    ): Promise<void> {
        await prompt("Good morning.");
        await waitFor(
            "the daemon's connection file",
            () => existsSync(this.host.connectionFile) || undefined,
            FIRST_START_MS,
            diagnostics,
        );
    }
}

export const logEnd = (file: string): string =>
    existsSync(file) ? readFileSync(file, "utf8").slice(-6_000) : "";

export const proxied = (proxy: ProviderWatch): string =>
    `providers asked for: ${JSON.stringify(proxy.providers)}\nother hosts: ${JSON.stringify([...proxy.others])}`;

/** Runs `start` with `values` in this process's environment, which Pi's runner copies into its child. */
export async function withVariables<T>(
    values: Record<string, string>,
    start: () => Promise<T>,
): Promise<T> {
    const saved = Object.keys(values).map((name) => [name, process.env[name]] as const);
    Object.assign(process.env, values);
    try {
        return await start();
    } finally {
        for (const [name, value] of saved) {
            if (value === undefined) delete process.env[name];
            else process.env[name] = value;
        }
    }
}
