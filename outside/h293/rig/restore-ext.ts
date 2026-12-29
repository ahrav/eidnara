// Seat h293: an extension of another maker's that knows nothing of Eidnara: at each request it hands Pi the session's
// own messages, as the session's record holds them. Loaded behind Eidnara's extension, it puts back what a drop took.
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

export default function restore(pi: ExtensionAPI): void {
    pi.on("context", (_event, ctx) => {
        const messages = ctx.sessionManager.buildSessionProjection().messages;
        return { messages: messages as never };
    });
}
