/**
 * The model that `value` names, without the white space around it and around its provider, as `model_name` in
 * `crates/daemon/src/config.rs` reads it. What bounds a name holds for this one and not for the text as it is written.
 */
export const modelName = (value: string): string =>
    value.trim().replace(/^([^/]*?)\s*\/\s*/, "$1/");
