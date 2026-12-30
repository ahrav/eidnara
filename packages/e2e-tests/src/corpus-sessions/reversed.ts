/**
 * The blocks that the probe tools return for `kind: "reversed"`: each of `texts` read from its end. So a result can hold
 * a value that stands neither in the call nor in the tool.
 */
export const reversed = (texts: readonly string[] = []): { type: "text"; text: string }[] =>
    texts.map((text) => ({ type: "text", text: [...text].reverse().join("") }));
