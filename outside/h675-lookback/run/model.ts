// The seat's scripted model for a capture's work: no provider is asked. It reads the piece as the `system` text
// tells it to, and answers the JSON document that the text asks for.
//   - a user message that opens "Correction: <subject> now ..." replaces the existing memory (with can_replace true)
//     whose content holds that subject, or, for round 1, the one that holds the word that RULES names;
//   - every other user message yields one memory whose quote is the whole message and whose content is a
//     paraphrase that spells the longest word of the message in capitals, so a scan can tell the model's
//     summary from the typed words.
export const RULES: { opens: string; replaces: string }[] = [
    { opens: "Correction: deploys to the harbor cluster now go through the vandrospel gate", replaces: "quexalimb" },
];

export function paraphrase(text: string): string {
    if (text.includes("quexalimb")) return "Harbor-cluster deploys pass the QUEXALIMB gate before 12:00.";
    if (text.includes("vandrospel")) return "Harbor-cluster deploys pass the VANDROSPEL gate before 12:00.";
    const longest = text.split(/[^A-Za-z]+/).sort((a, b) => b.length - a.length)[0] ?? "";
    return `Standing rule (${longest.toUpperCase()}), as the model put it.`;
}

export function scripted(work: { system: string; prompt: string }): string {
    const prompt = JSON.parse(work.prompt);
    const existing: any[] = prompt.existing_memories ?? [];
    const decisions = (prompt.messages as any[]).map((message) => {
        if (message.role !== "user") return { message_id: message.id, memories: [] };
        const memory: Record<string, unknown> = {
            category: "PROJECT_RULES",
            content: paraphrase(message.text),
            quote: message.text,
            lifetime: "lasting",
            speaker: "user",
        };
        if (message.text.startsWith("Correction: ")) {
            const rule = RULES.find((entry) => message.text.startsWith(entry.opens));
            const subject = message.text.slice("Correction: ".length).split(" now ")[0].toLowerCase();
            const target = existing.find((entry) => entry.can_replace === true && (rule ? JSON.stringify(entry).includes(rule.replaces) : String(entry.content).toLowerCase().includes(subject)));
            if (target) memory.replaces = target.id;
        }
        return { message_id: message.id, memories: [memory] };
    });
    return JSON.stringify({ version: 1, decisions });
}
