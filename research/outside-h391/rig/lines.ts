// The path a NAMED_FILES line lists: the line up to its first space.
export const listed = (line: string): string => line.split(" ")[0] ?? line;
