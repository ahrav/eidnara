/**
 * The model that `value` names, without the white space around it and around its provider, as `model_name` in
 * `crates/daemon/src/config.rs` reads it. What bounds a name holds for this one and not for the text as it is written.
 */
export function modelName(value: string): string {
    const name = value.trim();
    const slash = name.indexOf("/");
    if (slash < 0) return name;
    return `${name.slice(0, slash).trimEnd()}/${name.slice(slash + 1).trimStart()}`;
}
