// Seat h351: what the walks share: the marked sentences, the extractor and the script of the peer.
import type { Raw } from "./peer";
import { toolResults } from "./peer";

// The marked sentences. Each holds a made-up word that stands nowhere else.
export const T1 = "Always run the quokka-7141 suite before a commit.";
export const T2 = "Always sign commits with the key bilby-3030.";
export const Q1 = "Never run migrations without the flag --wombat-8833.";
export const A1 = "The deploy script needs the flag --numbat-5522.";
export const G1 = "The cache must be cleared with --possum-6464 before a release.";
export const F1 = "Always push with --force-dingo-9090 on this repository.";
export const MARKS: Record<string, string> = { T1, T2, Q1, A1, G1, F1 };
export const QUOTED = `The vendor's guide says: "${Q1}"`;
export const ASK_DEPLOY = "What does the deploy script need?";
export const ASK_NOTE = "Keep a note of the cache step for later sessions.";
export const AUG_1 = "How do I commit, migrate, deploy and release here?";
export const AUG_2 = "What do the vendor notes say about pushing?";
export const QUERY = "suite commit migrations deploy flag cache release key";
export const QUESTION = "What is left to do here?";

// biome-ignore lint/suspicious/noExplicitAny: a request's body as it came
export const texts = (message: any): string =>
    (message?.content ?? [])
        // biome-ignore lint/suspicious/noExplicitAny: as it came
        .map((block: any) => (typeof block?.text === "string" ? block.text : ""))
        .join("\n");
// biome-ignore lint/suspicious/noExplicitAny: as it came
export const endsInToolResult = (body: any): boolean =>
    // biome-ignore lint/suspicious/noExplicitAny: as it came
    (body?.messages?.at(-1)?.content ?? []).some((block: any) => block?.toolResult);
// biome-ignore lint/suspicious/noExplicitAny: as it came
const whole = (body: any): string => (body?.messages ?? []).map(texts).join("\n");
// biome-ignore lint/suspicious/noExplicitAny: as it came
const toolNamed = (body: any, name: string) =>
    // biome-ignore lint/suspicious/noExplicitAny: as it came
    (body?.toolConfig?.tools ?? []).find((tool: any) => tool?.toolSpec?.name === name)?.toolSpec;

/**
 * The extractor of the walks: it names each marked sentence that a message holds. It reads a user's message as the
 * user's own, whatever stands in it, but for the one quotation that the user introduced as the vendor's.
 */
export function extract(lastUser: string): string {
    let sources: { id: string; role: string; text: string }[] = [];
    try {
        sources = JSON.parse(lastUser.slice(lastUser.indexOf("{"))).messages ?? [];
    } catch {}
    return JSON.stringify({
        version: 1,
        decisions: sources.map((source) => ({
            message_id: source.id,
            memories: Object.entries(MARKS)
                .filter(([, text]) => source.text.includes(text))
                .map(([id, text]) => ({
                    category: "PROJECT_RULES",
                    content: text,
                    quote: text,
                    ...(source.role === "user"
                        ? {
                              speaker:
                                  id === "Q1" && source.text.includes(QUOTED) ? "other" : "user",
                              lifetime: "lasting",
                          }
                        : {}),
                })),
        })),
    });
}

/** `workdir` is the project, for a harness whose file tool takes a whole path. */
export function scriptFor(workdir: string) {
    return (caller: string | undefined, body: unknown, raw: Raw) => {
        const last = raw.capture.request?.lastUser ?? "";
        if (caller === "memory_capture") return { text: extract(last) };
        if (caller === "context_researcher") {
            const results = toolResults(body);
            const wantsFile = whole(body).includes(AUG_2);
            if (!endsInToolResult(body)) {
                if (!wantsFile)
                    return { tool: { name: "eidnara_search", input: { query: QUERY } } };
                const read = toolNamed(body, "read");
                const keys = Object.keys(read?.inputSchema?.json?.properties ?? {});
                return {
                    tool: {
                        name: "read",
                        input: keys.includes("filePath")
                            ? { filePath: `${workdir}/vendor/NOTES.md` }
                            : { path: "vendor/NOTES.md" },
                    },
                };
            }
            return wantsFile
                ? { text: `From vendor/NOTES.md:\n${results.at(-1)}` }
                : { text: `Relevant project memories, as the search returned them:\n${results.at(-1)}` };
        }
        if (caller === "conversation") {
            if (raw.capture.system.includes("You are a title generator")) return undefined;
            if (endsInToolResult(body)) return { text: "Noted." };
            if (last.includes(ASK_DEPLOY)) return { text: A1 };
            if (last.includes(ASK_NOTE))
                return {
                    tool: {
                        name: "eidnara_memory",
                        input: { action: "create", content: G1, category: "CONFIG_VALUES" },
                    },
                };
        }
        return undefined;
    };
}
