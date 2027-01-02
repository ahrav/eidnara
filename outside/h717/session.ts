// h717: one gateway session (a host's binding), kept open across the operator's acts.
import { H, S, envOf, log } from "./lib";

/** The program that serves a session: the payload's, or the one that H717_GW names. */
const GATEWAY = process.env.H717_GW ?? H;

export interface Answer {
    raw: string;
    val: any;
    ms: number;
}

export class Session {
    private proc: any;
    private reader: any;
    private buffer = "";
    private decoder = new TextDecoder();
    handle = "";
    bound: any = null;
    constructor(
        readonly root: string,
        readonly workspace: string,
        readonly principal: string,
        readonly name: string,
    ) {}

    /** Starts `eidnara-host gateway` under `root` and binds `workspace` for `principal` under versions `versions`. */
    static async open(
        root: string,
        workspace: string,
        principal: string,
        name: string,
        versions: number[] = [1, 2],
        more: object = {},
    ): Promise<Session> {
        const session = new Session(root, workspace, principal, name);
        session.proc = Bun.spawn([GATEWAY, "gateway"], {
            env: envOf(root),
            stdin: "pipe",
            stdout: "pipe",
            stderr: Bun.file(`${S}/out/gw-${name}.err`),
        });
        session.reader = session.proc.stdout.getReader();
        const bind = {
            request_id: `bind-${name}`,
            versions,
            workspace,
            principal,
            host_session: `h717-${name}`,
            sources: ["memory"],
            operations: ["find", "read", "write"],
            ...more,
        };
        const answer = await session.send({ bind });
        session.bound = answer.val;
        session.handle = answer.val.handle ?? "";
        log(`[session ${name}] root ${root} workspace ${workspace} principal ${principal}: ${answer.raw}`);
        return session;
    }

    private async line(): Promise<string> {
        for (;;) {
            const at = this.buffer.indexOf("\n");
            if (at >= 0) {
                const line = this.buffer.slice(0, at);
                this.buffer = this.buffer.slice(at + 1);
                return line;
            }
            const { value, done } = await this.reader.read();
            if (done) throw new Error(`gateway ${this.name} ended: ${this.buffer}`);
            this.buffer += this.decoder.decode(value, { stream: true });
        }
    }

    private async send(request: object): Promise<Answer> {
        const began = performance.now();
        this.proc.stdin.write(JSON.stringify(request) + "\n");
        await this.proc.stdin.flush();
        const raw = await this.line();
        return { raw, val: JSON.parse(raw), ms: performance.now() - began };
    }

    /** Any request of the contract, with the handle put in. */
    raw(kind: string, id: string, body: object): Promise<Answer> {
        return this.send({ [kind]: { request_id: id, handle: this.handle, ...body } });
    }
    ask(kind: "find" | "read" | "write", id: string, body: object): Promise<Answer> {
        return this.send({ [kind]: { request_id: id, handle: this.handle, ...body } });
    }
    find(id: string, query: string, limit = 32): Promise<Answer> {
        return this.ask("find", id, { query, sources: ["memory"], limit, deadline_ms: 5000 });
    }
    read(id: string, key: string, revision: number): Promise<Answer> {
        return this.ask("read", id, { source: "memory", key, revision, deadline_ms: 5000 });
    }
    put(id: string, content: { category: string; summary: string; rationale: string }): Promise<Answer> {
        return this.ask("write", id, { source: "memory", write_id: `w-${this.name}-${id}`, deadline_ms: 5000, put: { content } });
    }

    async close(): Promise<number> {
        try {
            await this.proc.stdin.end();
        } catch {}
        return await this.proc.exited;
    }
}
