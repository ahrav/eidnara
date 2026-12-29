/**
 * Seat h272 (outside, explore, system): lays the requests that `outside-h272-same-task.ts` recorded side by side, an
 * age at a time, a turn at a time, across the means of one harness. It reads the recorder's files alone.
 *
 *   bun scripts/outside-h272-side-by-side.ts <out of a run> <harness name>
 */
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [OUT = "", HARNESS = "opencode"] = process.argv.slice(2);
const DIR = join(OUT, "h272");
const sha = (text: string) => createHash("sha256").update(text).digest("hex").slice(0, 12);
const rowsOf = (file: string): any[] =>
    existsSync(join(DIR, file))
        ? readFileSync(join(DIR, file), "utf8")
              .split("\n")
              .filter(Boolean)
              .map((row) => JSON.parse(row))
        : [];
const MEANS = ["none", "keyed", "eidnara", "eidnara_off"];
const AGES = ["fresh", "aged"];
const SIDE = join(DIR, "side");
mkdirSync(SIDE, { recursive: true });

const textOf = (blocks: any[] | undefined) =>
    (blocks ?? []).map((block) => (typeof block.text === "string" ? block.text : "")).join("\n");

/** What one request of the agent holds, part by part. */
function parts(body: any) {
    const system = textOf(body.system);
    const tools = (body.toolConfig?.tools ?? []).map((tool: any) => tool.toolSpec ?? {});
    const messages: any[] = body.messages ?? [];
    const users = messages.filter(({ role }) => role === "user");
    const lastTyped = [...users]
        .reverse()
        .find(({ content }) => content.some((b: any) => typeof b.text === "string"));
    const { system: _s, messages: _m, toolConfig, ...rest } = body;
    const { tools: _t, ...toolRest } = toolConfig ?? {};
    return {
        system,
        system_blocks: (body.system ?? []).map((block: any) => Object.keys(block).sort().join("+")),
        tools: Object.fromEntries(
            tools.map((spec: any) => [
                spec.name,
                {
                    description: spec.description ?? "",
                    schema: JSON.stringify(spec.inputSchema ?? null),
                },
            ]),
        ),
        tool_order: tools.map((spec: any) => spec.name),
        tool_config_rest: toolRest,
        messages: messages.map(
            ({ role, content }) =>
                `${role}:${content.map((b: any) => Object.keys(b).sort().join("+")).join(",")}`,
        ),
        typed: textOf(lastTyped?.content),
        first_user: textOf(users[0]?.content),
        rest,
    };
}

const out: string[] = [];
const say = (text = "") => out.push(text);

for (const age of AGES) {
    const arms = MEANS.map((means) => ({ means, name: `${HARNESS}-${age}-${means}` })).filter(
        ({ name }) => existsSync(join(DIR, `requests-${name}.jsonl`)),
    );
    if (arms.length === 0) continue;
    const requests = new Map(
        arms.map(({ means, name }) => [means, rowsOf(`requests-${name}.jsonl`)]),
    );
    const turns = [
        ...new Set([...requests.values()].flatMap((rows) => rows.map(({ turn }) => turn))),
    ].sort();
    say(`\n## ${HARNESS}, ${age}\n`);
    say("### The calls of each turn, in their order (caller@gateway:bytes)\n");
    for (const turn of turns) {
        say(`turn ${turn}`);
        for (const { means } of arms) {
            const calls = (requests.get(means) ?? []).filter((row) => row.turn === turn);
            say(
                `  ${means.padEnd(12)} ${calls.length} calls: ${calls.map((c) => `${c.caller}@${c.role}:${c.bytes}`).join(" ")}`,
            );
        }
    }
    // The first request of the agent in the run and in the last turn, part by part.
    const agent = (means: string, turn: string) =>
        (requests.get(means) ?? []).filter(
            (row) => row.turn === turn && row.caller === "main" && row.role === "main",
        );
    const last = turns.at(-1) as string;
    for (const turn of [turns[0] as string, last]) {
        say(`\n### The agent's first request of turn ${turn}, part by part\n`);
        const shown = arms.flatMap(({ means, name }) => {
            const [first] = agent(means, turn);
            if (!first) return [];
            const p = parts(first.body);
            writeFileSync(join(SIDE, `system-${name}-${turn.replace(":", "_")}.txt`), p.system);
            writeFileSync(
                join(SIDE, `tools-${name}-${turn.replace(":", "_")}.json`),
                JSON.stringify(p.tools, null, 2),
            );
            writeFileSync(join(SIDE, `typed-${name}-${turn.replace(":", "_")}.txt`), p.typed);
            writeFileSync(
                join(SIDE, `first-user-${name}-${turn.replace(":", "_")}.txt`),
                p.first_user,
            );
            return [{ means, name, p, bytes: first.bytes as number }];
        });
        for (const { means, p, bytes } of shown) {
            say(
                `  ${means.padEnd(12)} request ${bytes} B; system ${Buffer.byteLength(p.system)} B sha ${sha(p.system)} blocks [${p.system_blocks}]; ` +
                    `tools ${p.tool_order.length} (${Buffer.byteLength(JSON.stringify(p.tools))} B); messages ${p.messages.length}; ` +
                    `typed ${Buffer.byteLength(p.typed)} B sha ${sha(p.typed)}; other members ${JSON.stringify(p.rest)}; toolConfig beside tools ${JSON.stringify(p.tool_config_rest)}`,
            );
        }
        const base = shown.find(({ means }) => means === "none");
        if (!base) continue;
        for (const other of shown.filter(({ means }) => means !== "none")) {
            const names = Object.keys(other.p.tools);
            const added = names.filter((name) => !(name in base.p.tools));
            const removed = Object.keys(base.p.tools).filter((name) => !(name in other.p.tools));
            const changed = names.filter(
                (name) =>
                    name in base.p.tools &&
                    (base.p.tools[name].description !== other.p.tools[name].description ||
                        base.p.tools[name].schema !== other.p.tools[name].schema),
            );
            const baseLines = new Set(base.p.system.split("\n"));
            const otherLines = new Set(other.p.system.split("\n"));
            const more = other.p.system.split("\n").filter((text) => !baseLines.has(text));
            const less = base.p.system.split("\n").filter((text) => !otherLines.has(text));
            say(`\n  ${other.means} against none:`);
            say(
                `    tools added ${JSON.stringify(added)} (${added.map((n) => Buffer.byteLength(other.p.tools[n].description) + other.p.tools[n].schema.length).join("+")} B of description and schema), removed ${JSON.stringify(removed)}, shared with another description or schema ${JSON.stringify(changed)}`,
            );
            say(
                `    tool order equal on the shared names: ${JSON.stringify(other.p.tool_order.filter((n: string) => n in base.p.tools)) === JSON.stringify(base.p.tool_order.filter((n: string) => n in other.p.tools))}`,
            );
            say(
                `    system lines that none lacks: ${more.length} (${Buffer.byteLength(more.join("\n"))} B); lines of none that it lacks: ${less.length} (${Buffer.byteLength(less.join("\n"))} B)`,
            );
            writeFileSync(
                join(SIDE, `system-more-${other.name}-${turn.replace(":", "_")}.txt`),
                more.join("\n"),
            );
            writeFileSync(
                join(SIDE, `system-less-${other.name}-${turn.replace(":", "_")}.txt`),
                less.join("\n"),
            );
            say(
                `    the typed text equal byte for byte: ${other.p.typed === base.p.typed}${other.p.typed === base.p.typed ? "" : ` (none ${JSON.stringify(base.p.typed.slice(0, 60))} | it ${JSON.stringify(other.p.typed.slice(0, 60))})`}`,
            );
            say(
                `    the first user message equal byte for byte: ${other.p.first_user === base.p.first_user} (none ${Buffer.byteLength(base.p.first_user)} B, it ${Buffer.byteLength(other.p.first_user)} B)`,
            );
            say(
                `    message shapes equal: ${JSON.stringify(other.p.messages) === JSON.stringify(base.p.messages)}${JSON.stringify(other.p.messages) === JSON.stringify(base.p.messages) ? "" : `\n      none ${base.p.messages.join(" | ")}\n      it   ${other.p.messages.join(" | ")}`}`,
            );
        }
    }
}

writeFileSync(join(DIR, "side-by-side.txt"), `${out.join("\n")}\n`);
console.log(out.join("\n"));
void readdirSync;
