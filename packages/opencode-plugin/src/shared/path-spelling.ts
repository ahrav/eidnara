/** Whether the Unix pathname spells an exact parent-directory component. */
export function hasParentPathComponent(pathname: string): boolean {
    return pathname.includes("..") && pathname.split("/").includes("..");
}
