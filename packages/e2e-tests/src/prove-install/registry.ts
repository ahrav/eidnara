/**
 * The package registry that the proof's npm asks. It hands each question on to the public one, and keeps the name of each
 * package that was asked for: no name of Eidnara's may be among them, since nobody has published one there.
 */
import { createServer, type IncomingMessage, type Server, type ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";

const PUBLIC = "https://registry.npmjs.org";

export class Registry {
    /** Each package that was asked for, by its description or by its archive. */
    readonly names = new Set<string>();
    private readonly server: Server = createServer((question, answer) => {
        this.handOn(question, answer).catch((error: unknown) => {
            answer.writeHead(502).end(String(error));
        });
    });

    constructor(private readonly heard: (name: string) => void = () => undefined) {}

    async start(): Promise<void> {
        await new Promise<void>((resolve) => this.server.listen(0, "127.0.0.1", resolve));
    }
    async stop(): Promise<void> {
        this.server.closeAllConnections();
        await new Promise<void>((resolve) => this.server.close(() => resolve()));
    }
    get url(): string {
        return `http://127.0.0.1:${(this.server.address() as AddressInfo).port}/`;
    }

    private async handOn(question: IncomingMessage, answer: ServerResponse): Promise<void> {
        const path = question.url ?? "/";
        const name = packageIn(path);
        if (name !== undefined && !this.names.has(name)) {
            this.names.add(name);
            this.heard(name);
        }
        const chunks: Buffer[] = [];
        for await (const chunk of question) chunks.push(chunk as Buffer);
        const headers = new Headers();
        for (const each of ["accept", "content-type", "content-encoding", "npm-command"]) {
            const value = question.headers[each];
            if (typeof value === "string") headers.set(each, value);
        }
        const body =
            question.method === "GET" || question.method === "HEAD"
                ? undefined
                : Buffer.concat(chunks);
        const came = await fetch(`${PUBLIC}${path}`, { method: question.method, headers, body });
        answer.writeHead(came.status, { "content-type": came.headers.get("content-type") ?? "" });
        answer.end(Buffer.from(await came.arrayBuffer()));
    }
}

/** The package that a path of the registry names, or `undefined` for one of the registry's own, as the audit's. */
export function packageIn(path: string): string | undefined {
    const [name = ""] = decodeURIComponent(path.split("?", 1)[0] as string)
        .slice(1)
        .split("/-/", 1);
    return name === "" || name.startsWith("-/") ? undefined : name;
}
