# A draft for `docs/host-wire-protocol.md`: a narrowed connection key

This is the seat's draft of what a ticket would add to the wire's document, beside the prototype's Rust. It is
written against sections 2, 4.1, 5.2 and 7 as they stand at `e6ab7712a2`. The prototype changes no document: the wire
has one contract, and a change of it lands with the document and every TypeScript peer.

## Section 2, behind "The 32-byte connection key is a bearer capability"

A holder of the connection key, or of a key narrowed from it, MAY derive a narrowed key for a caveat:
`HMAC-SHA256(key, "eidnara-scoped-key-v1" || 0x00 || caveat)`, where `caveat` is the UTF-8 text of one JSON object.
A narrowed key grants what its caveats admit of what the key it was derived from grants, and nothing else. Nobody
derives the key of fewer caveats from it. A narrowed key is of the incarnation whose key it was derived from.

A caveat is an object with any of the members `module`, `project_root`, `harness` and `principal`, each at most once,
and no other member. `module`, `project_root` and `harness` are strings; `principal` is a string or `null`. A caveat
begins with `{` and holds at most 2,048 bytes; a hello names at most 8.

## Section 4.1, the publication

A publication MAY hold the member `scope`, a list of caveats in the order of their derivation; `key` is then the key
derived for them. The host's own publication holds none and does not write the member. A client that reads a
publication with `scope` names those caveats in its hello.

## Section 5.2, the hello and the proofs

`ClientHello` MAY hold the member `scope`, the list of the client's caveats. A client that proves the host's own key
does not write the member, so its hello is the one of today. Where the member is there, the host derives the key for
the caveats from its own, in order, and both proofs run under that key. A hello whose `scope` holds more than 8
caveats, a caveat over its bound, or a caveat that is no such object fails authentication as a wrong proof does. A
host that does not know the member verifies the proof under its own key, so a narrowed key is refused there.

## Section 7, control requests of a narrowed connection

The host holds every control request of a connection that proved a narrowed key to its caveats, ahead of every
bound:

- `route.open` is admitted where each caveat admits it: `module` equals `target.module_id`, `project_root` equals
  `identity.project_root` byte for byte, `harness` equals `identity.harness`, and `principal` equals
  `identity.principal`, where `null` admits a route that names none. A member that a caveat does not hold admits
  every value.
- `host.shutdown` and `host.projects` are refused.
- `catalog.list` and `host.status` are answered as to any connection.

A refused request answers one terminal `Error` with the code `scope_denied`, under the connection's bound of
no-dispatch rejections. Requests on an admitted route are served as on any route.

## What the draft leaves open

- The methods of an admitted route: `erase_project`, `kernel.project.show` and `kernel.project.export` reach the
  records of every principal of the project (section 7.2). A caveat member that lists methods would hold them.
- The credential claim of section 7.2 is keyed by the host's own key. A narrowed client that states
  `identity.credential_fingerprints` would be answered `differs`; the claim's key would be the connection's.
- A hello holds 4,096 bytes (`MAX_AUTH_MESSAGE_LEN`), so the caveats of one hello share about 3,700 bytes.
