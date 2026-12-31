// A person's own package that edits the context of every request: it keeps the newest six messages.
export default function (pi: { on: (event: string, handler: (event: { messages: unknown[] }) => unknown) => void }) {
  pi.on("context", (event) => ({ messages: event.messages.slice(-6) }));
}
