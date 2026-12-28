use base64::Engine;
fn main() {
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).unwrap();
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        let start = std::time::Instant::now();
        let as_b64 = tokenizer::estimate_tokens(&b64);
        let ms = start.elapsed().as_millis();
        let text = String::from_utf8_lossy(&bytes);
        println!("{path}\tbytes={}\tbase64_chars={}\testimate_tokens(base64)={as_b64}\t{ms} ms\testimate_tokens(bytes as text)={}", bytes.len(), b64.len(), tokenizer::estimate_tokens(&text));
    }
}
