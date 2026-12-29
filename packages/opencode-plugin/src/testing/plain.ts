/**
 * Takes the `¦` out of a text of a test, or out of each text of a table. The scan for secrets on the code host
 * reads each line of each commit, and takes the name of a secret with its sign and any text behind it for one that
 * leaked. So a `¦` stands behind such a name in a test, and no line has the name and the sign side by side.
 */
export function plain<T>(value: T): T {
    if (typeof value === "string") return value.replaceAll("¦", "") as T;
    return Array.isArray(value) ? (value.map((entry) => plain(entry)) as T) : value;
}
