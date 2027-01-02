fn decoded<T: Answer + Serialize>(line: &[u8]) -> Result<T, ProviderError> {
    let answer: T =
        decode_answer(line).ok_or_else(|| error("the gateway's answer does not decode"))?;
    let kept = (serde_json::to_value(&answer))
        .is_ok_and(|value| serde_json::from_slice::<Value>(line).is_ok_and(|read| read == value));
    // Seat h714, scratch only: with H714_NOTKEPT set, an answer that the tag's reading does not keep whole is
    // written to that file beside what the reading kept, and the case goes on with the reading, as a client does.
    if !kept && let Some(file) = std::env::var_os("H714_NOTKEPT") {
        use std::io::Write as _;
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(file) {
            let reading = serde_json::to_string(&answer).unwrap_or_default();
            let _ = writeln!(file, "{}\t{}", String::from_utf8_lossy(line).trim_end(), reading);
        }
        return Ok(answer);
    }
    kept.then_some(answer)
        .ok_or_else(|| error("the gateway's answer holds what its decoding does not keep"))
}
