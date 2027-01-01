// The stand-in for the host's model: a script, run as a process of its own for each call. It calls no model.
// It reads one request from standard input, {"system","prompt","max_output_tokens"}, waits STANDIN_DELAY_MS, and
// writes the answer in the form that the piece's `system` asks for:
//   {"version":1,"decisions":[{"message_id":"<id>","memories":[{"category","content","quote","speaker","lifetime"}]}]}
// Each message of `user` gets one memory whose quote is the message whole; each other message gets an empty list.
// It ends itself when the host that started it is gone, so a host that stops leaves no call behind.
const parent = process.ppid;
setInterval(() => { if (process.ppid !== parent) process.exit(3); }, 50);

const request = JSON.parse(await Bun.stdin.text()) as { system: string; prompt: string; max_output_tokens: number };
if (!request.system.includes('{"version":1,"decisions":[')) {
  console.error("stand-in: the system text asks for another form than the one this script answers in");
  process.exit(2);
}
await new Promise((resolve) => setTimeout(resolve, Number(process.env.STANDIN_DELAY_MS ?? 0)));
const prompt = JSON.parse(request.prompt) as { messages: { id: string; role: string; text: string }[] };
const decisions = prompt.messages.map((message) => ({
  message_id: message.id,
  memories: message.role === "user"
    ? [{ category: "PROJECT_RULES", content: message.text, quote: message.text, speaker: "user", lifetime: "lasting" }]
    : [],
}));
process.stdout.write(JSON.stringify({ version: 1, decisions }));
process.exit(0);
