OUTSIDE use: the published schema lets an editor pass the two forms of an entry that make the whole list unreadable

## What I need

Nothing. This is an outside seat's finding for the lead: a small one, beside `OUTSIDE-use-unreadable-list-silent`.

## What I have

Seat h276 (use, usability). origin/main `d8ffb485e`, read alone; no run behind this one but the two of the other request (runs 06 and 46) and the doctor's line on a doubled entry.

**What I saw.** The file that `eidnara doctor --force` and `eidnara setup` write begins with `"$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json"`, so a person's editor checks what they type against that schema. For the list it holds (`jq -c '.properties.retention.properties.transient_tools | del(.description)' assets/eidnara.schema.json`):

```
{"maxItems":64,"type":"array","items":{"type":"string","minLength":1,"maxLength":256}}
```

Two forms pass it that the plugins and the daemon refuse, and each of the two makes every tool's result transient with no word in a Pi session:

| The person typed | The schema | The product |
|---|---|---|
| `"bash(printf *)"`, a `*` that does not end the entry | passes: a string of 1 to 256 | "entry 2 of /retention/transient_tools is not a tool name of 1 to 256 bytes, or the beginning of one with a single * behind it, …, so retention.transient_tools cannot be read and every tool's result is transient" (runs 06, 46) |
| `["bash", "mcp__crm__*", "bash"]`, an entry twice | passes: no `uniqueItems` | "entry 2 of /retention/transient_tools repeats an earlier one, so retention.transient_tools cannot be read and every tool's result is transient" (the doctor) |

So the one check that runs while the person types says that the file is right, and `eidnara doctor` prints `PASS user eidnara.jsonc is valid JSONC` beside its WARN.

**Where it stands.** `packages/opencode-plugin/src/config/schema/eidnara.ts`, line 679: `transient_tools: z.array(z.string().min(1).max(MAX_TRANSIENT_TOOL_BYTES)).max(MAX_TRANSIENT_TOOLS)`. The rule itself stands apart, in `packages/opencode-plugin/src/config/transient-tools.ts` (`ENTRY = /^[^*\p{Cc}]+\*?$/u`, and the check for a repeated entry) and in `crates/daemon/src/transient.rs`. The same schema file already knows the cure: its comment at lines 31 and 32 says that `.regex(…)` publishes as a JSON Schema `pattern`.

**What I would change.** Publish the part of the rule that a schema can hold: a `pattern` on the items for the star (`^[^*]+\*?$`; the control characters and the `{env:}` references can stay with the loader) and `uniqueItems` on the array, with the schema's description saying "a name, or the beginning of one with one `*` at its end". An editor then marks both forms as the person types them. I did not build it: the schema is a generated file (`packages/opencode-plugin/scripts/build-schema.ts`), the daemon embeds it (`crates/daemon/src/config.rs`, by the note in `ci.yml`) and the loaders read the same Zod object, so the change wants a look at what a failed `pattern` does to the loader's "every tool is transient" rule, which must not turn into "the default list stands".
