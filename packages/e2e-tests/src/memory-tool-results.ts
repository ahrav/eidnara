/** The memory id that an `eidnara_memory` create returned in its tool result text. */
export function createdId(resultText: string): string {
    const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(resultText)?.[1];
    if (!id) throw new Error(`memory create returned no object: ${resultText}`);
    return id;
}

/** A stored text in an answer of `eidnara_search`, and whether the search says behind it that it was cut. */
export interface ShownText {
    text: string;
    isCut: boolean;
}

/** One memory of an answer, or all the summaries of it, which have no `id`. */
export interface SearchResult {
    id?: string;
    header: string;
    texts: ShownText[];
    /** The words of the memory that contests this one, which the search quotes on a line of its own. */
    contest?: string;
}

/** The line that opens a memory's result, or the summaries. */
const HEAD =
    /^\[\d+\] \[(?:memory|anti-memory warning)\] score=\S+ id=("(?:[^"\\]|\\.)*"|\S+) .*$|^A model wrote these summaries\. .*$/gm;
/** The mark that opens the first text of a memory, which stands on a line of its own or behind the words of a warning. */
const MARK_OF_A_MEMORY = /\n(?:⚠ Previously rejected: <(stored(?:-\d+)?)>|<(stored(?:-\d+)?)>\n)/y;
/** The mark that opens the first text of the summaries: of a title behind its range, or of a snippet where the title is empty. */
const MARK_OF_A_SUMMARY = /\n{1,2}(?:\[messages \d+-\d+\] )?\n?<(stored(?:-\d+)?)>/y;
/** A memory's text in a build that had no marks: on lines that stand two spaces in, or on one bare line. */
const UNMARKED = /\n(?: {2}(.*(?:\n {2}.*)*)|(.*))/y;

/**
 * The results of an answer of `eidnara_search`, and all that stands `outside` their stored texts. Every reader of such an
 * answer goes through here. A text ends at the mark that closes it, which it does not hold, and a result opens with a head
 * that stands outside each text. So neither a head that a stored text quotes nor a mark in the echo of a query gives one.
 */
export function readSearchAnswer(answer: string): { results: SearchResult[]; outside: string } {
    const results: SearchResult[] = [];
    const headFrom = (from: number) => {
        HEAD.lastIndex = from;
        return HEAD.exec(answer);
    };
    let head = headFrom(0);
    let outside = answer.slice(0, head?.index);
    while (head) {
        const [header, id] = head;
        let at = head.index + header.length;
        const texts: ShownText[] = [];
        let own = header;
        const firstMark = id === undefined ? MARK_OF_A_SUMMARY : MARK_OF_A_MEMORY;
        firstMark.lastIndex = at;
        UNMARKED.lastIndex = at;
        const mark = firstMark.exec(answer);
        const name = mark?.[1] ?? mark?.[2];
        const unmarked = id !== undefined && name === undefined ? UNMARKED.exec(answer) : null;
        if (unmarked) {
            const [all, indented, bare = ""] = unmarked;
            texts.push({ text: indented?.replaceAll("\n  ", "\n") ?? bare, isCut: false });
            at += all.length;
        }
        head = headFrom(at);
        let open = name === undefined ? -1 : answer.indexOf(`<${name}>`, at);
        while (open >= 0 && (!head || open < head.index)) {
            const behind = open + `<${name}>`.length;
            const hasOwnLines = answer[open - 1] === "\n" && answer[behind] === "\n";
            const start = hasOwnLines ? behind + 1 : behind;
            const close = `${hasOwnLines ? "\n" : ""}</${name}>`;
            const end = answer.indexOf(close, start);
            if (end < 0) throw new Error(`no mark ends a stored text of the answer: ${answer}`);
            own += answer.slice(at, open);
            at = end + close.length;
            const isCut = answer.startsWith(" … [truncated]", at);
            texts.push({ text: answer.slice(start, end), isCut });
            head = headFrom(at);
            open = answer.indexOf(`<${name}>`, at);
        }
        own += answer.slice(at, head?.index);
        outside += own;
        const contest = /^Contested by (?:"(?:[^"\\]|\\.)*"|\S+): (.*)$/m.exec(own)?.[1];
        results.push({
            header,
            texts,
            ...(id === undefined ? {} : { id: id.startsWith('"') ? JSON.parse(id) : id }),
            ...(contest === undefined ? {} : { contest }),
        });
    }
    return { results, outside };
}

/** The first line of a result's stored text. Below it can stand a record of the same words. */
export function firstLine({ texts }: SearchResult): string {
    return texts[0]?.text.split("\n", 1)[0] ?? "";
}

/** The header line of `objectId`'s result in an `eidnara_search` answer and the first line of its stored text, or `null` when the answer holds no such result. */
export function rowFor(answer: string, objectId: string): { header: string; body: string } | null {
    const row = readSearchAnswer(answer).results.find(({ id }) => id === objectId);
    return row ? { header: row.header, body: firstLine(row) } : null;
}
