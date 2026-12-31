import { createHash } from "node:crypto";
import type { NamedPerson } from "../named-person";

/**
 * The `entity` value under which the daemon keeps what the person `name` alone reads, as Section 7.2 of
 * `docs/host-wire-protocol.md` gives it: `principal:` and the SHA-256 of the bytes `eidnara.principal.v1`, the name's
 * length in UTF-8 bytes as eight big-endian bytes, and the name.
 */
export function personTerm(name: string): string {
    const bytes = Buffer.from(name, "utf8");
    const length = Buffer.alloc(8);
    length.writeBigUInt64BE(BigInt(bytes.length));
    const digest = createHash("sha256").update("eidnara.principal.v1").update(length).update(bytes);
    return `principal:${digest.digest("hex")}`;
}

/**
 * Whether a route opened under `person`, or under no name, may be served the row, as far as its `scope_id` says: a row
 * kept for one person only where that person is `person`. The client works the person's term out apart from the daemon,
 * from the name it opened the route with, so that a row of another person's is one it can tell whatever filtered the
 * row below it. A row kept for the project, one without a scope and one of another form pass, as `keptFor` reads them.
 */
export function servedTo(
    row: { scope_id: string | null },
    person: NamedPerson | undefined,
): boolean {
    const own = /^project:[0-9a-f]{64}:(principal:[0-9a-f]{64})$/.exec(row.scope_id ?? "");
    return own === null || (person !== undefined && own[1] === personTerm(person.name));
}
