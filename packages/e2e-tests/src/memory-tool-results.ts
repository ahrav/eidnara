/** The memory id that an `eidnara_memory` create returned in its tool result text. */
export function createdId(resultText: string): string {
    const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(resultText)?.[1];
    if (!id) throw new Error(`memory create returned no object: ${resultText}`);
    return id;
}

/** The header line of `objectId`'s row in an `eidnara_search` result text and the first line of its stored text, which stands behind the line of the mark; or `null` when the result holds no such row. */
export function rowFor(result: string, objectId: string): { header: string; body: string } | null {
    const lines = result.split("\n");
    const at = lines.findIndex((line) => line.includes(` id=${objectId} `));
    return at < 0 ? null : { header: lines[at] ?? "", body: lines[at + 2] ?? "" };
}
