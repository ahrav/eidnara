// The host: binds one gateway and finds, reads, writes, corrects and retires through it.
// Every rule here is taken from docs/portable-contract.md of the release; none from the reference client's source.
import { type Bound, type Found, type Outcome, type Peeked, type ReadAnswer, type Refused, bound, captured, found, plain, readAnswer, written } from "./answers.ts";
import { GRACE_MS, Gateway, type Own } from "./gateway.ts";

/// The host's own outcome where no line of the gateway answers: Bind, `reach` and `end` have no word for it.
export type Silent = { own: "no_answer" | "version_not_offered" | "not_sent"; request_id: string };
export type Body = Record<string, unknown>;
export type Content = { category: string; summary: string; rationale: string };
export const BIND_WAIT_MS = 60_000; // "allow for up to 37.06 s of staged waits ... the reference client waits 60 s"

export class Host {
  readonly gateway: Gateway;
  binding?: Bound;
  private offered: number[] = [];
  private listed: { sources: string[]; operations: string[] } = { sources: [], operations: [] };
  private sent = 0;

  constructor(command: string[], logPath?: string, env?: Record<string, string>) {
    this.gateway = new Gateway(command, logPath, env);
  }

  private id(): string { return `h325-${++this.sent}`; }
  get version(): number { return this.binding?.version ?? 1; }

  /// Sends one request whose body is in shape and range, under an id of the host's own, and reads its answer.
  async call(op: string, body: Body): Promise<Bound | Found | ReadAnswer | Outcome | Refused | Silent> {
    const id = this.id();
    const line = JSON.stringify({ [op]: { ...body, request_id: id } });
    const refusedOr = <T>(read: (p: Peeked) => T | undefined) => (p: Peeked): T | Refused | undefined => p.refused ?? read(p);
    const silent = (): Silent => ({ own: "no_answer", request_id: id });
    const unavailable = (): Outcome => ({ request_id: id, outcome: "unavailable" });
    const wait = (body.deadline_ms as number) + GRACE_MS;
    switch (op) {
      case "bind": {
        this.offered = body.versions as number[];
        const got = await this.gateway.send<Bound | Refused | Silent>(id, line, BIND_WAIT_MS, refusedOr((p) => bound(p.root, id)), silent, "wait");
        if ("own" in got) { this.gateway.kill(); return got; } // at the bound of its wait the client ends the gateway
        if ("refusal" in got) return got;
        if (!this.offered.includes(got.version)) { this.gateway.kill(); return { own: "version_not_offered", request_id: id }; }
        this.binding = got;
        this.listed = { sources: body.sources as string[], operations: body.operations as string[] };
        return got;
      }
      case "find": {
        const asked = { sources: body.sources as string[], limit: body.limit as number, version: this.version };
        const own = (): Found => ({ request_id: id, results: [], sources: asked.sources.map((source) => ({ source, outcome: "unavailable" })) });
        return this.gateway.send<Found | Refused>(id, line, wait, refusedOr((p) => found(p.root, id, asked)), own);
      }
      case "read": {
        const asked = { key: body.key as string, revision: body.revision as number, version: this.version };
        return this.gateway.send<ReadAnswer | Refused>(id, line, wait, refusedOr((p) => readAnswer(p.root, id, asked)), unavailable);
      }
      case "write": {
        const form = (["put", "correct", "retire"] as const).find((k) => k in body)!;
        const of = body[form] as { key?: string; revision?: number };
        const fits = (p: Peeked) => (p.refused?.refusal === "record_protected" && form === "put" ? undefined : p.refused ?? written(p.root, id, { form, key: of.key, revision: of.revision }));
        return this.gateway.send<Outcome | Refused>(id, line, wait, fits, unavailable);
      }
      case "capture": {
        // The host's own line: this host hands on an `offer` or a `work` and never one that a tool caller wrote.
        const form = ["offer", "work", "result"].find((k) => k in body)!;
        return this.gateway.send<Outcome | Refused>(id, line, wait, refusedOr((p) => captured(p.root, id, form)), unavailable);
      }
      case "reach":
        return this.gateway.send<Outcome | Refused | Silent>(id, line, BIND_WAIT_MS, refusedOr((p) => plain(p.root, id, ["reached", "denied"])), silent, "wait");
      case "end":
        return this.gateway.send<Outcome | Refused | Silent>(id, line, BIND_WAIT_MS, refusedOr((p) => plain(p.root, id, ["ended", "denied"])), silent, "wait");
      default:
        throw new Error(`this host sends no ${op}`);
    }
  }

  bind(body: Body) { return this.call("bind", body) as Promise<Bound | Refused | Silent>; }
  find(query: string, sources: string[], limit: number, deadline_ms: number) {
    return this.call("find", { handle: this.binding!.handle, query, sources, limit, deadline_ms }) as Promise<Found | Refused>;
  }
  read(source: string, key: string, revision: number, deadline_ms: number) {
    return this.call("read", { handle: this.binding!.handle, source, key, revision, deadline_ms }) as Promise<ReadAnswer | Refused>;
  }

  /// A Read that follows `changed` at most three times, each follow a Read of its own, then treats the key as unavailable.
  async readCurrent(source: string, key: string, revision: number, deadline_ms: number): Promise<ReadAnswer | Refused> {
    let got = await this.read(source, key, revision, deadline_ms);
    for (let follows = 0; "outcome" in got && got.outcome === "changed"; follows++) {
      if (follows === 3) return { request_id: got.request_id, outcome: "unavailable" };
      got = await this.read(source, got.key!, got.revision!, deadline_ms);
    }
    return got;
  }

  /// Whether the client rules let this host send a `write`: version 2, `write` listed for `memory` by the build,
  /// and `write` and `memory` listed by the host's own Bind.
  mayWrite(): boolean {
    const memory = this.binding?.capabilities.find((c) => c.source === "memory");
    return this.version >= 2 && !!memory?.operations.includes("write") && this.listed.operations.includes("write") && this.listed.sources.includes("memory");
  }

  /// A `put`, a `correct` or a `retire` of `memory` under a `write_id` that the caller keeps for a resend.
  async write(write_id: string, deadline_ms: number, form: { put: { content: Content } } | { correct: { key: string; revision: number; content: Content } } | { retire: { key: string; revision: number } }) {
    if (!this.mayWrite()) return { own: "not_sent", request_id: "" } as Silent;
    return this.call("write", { handle: this.binding!.handle, source: "memory", write_id, deadline_ms, ...form }) as Promise<Outcome | Refused>;
  }

  close(): Promise<number> { return this.gateway.close(); }
}
