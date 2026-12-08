// Product-shaped probe (usage: cargo run --release --example rzn_parse_probe -- <pdf>...): parse_pdf as rzn-extract calls it (no OCR, LAParams all_texts, 512 tokens, spans on),
// then print chars per run plus the error, for each PDF given.
use pdf_extract::*;
fn main() {
    let _ = env_logger::try_init();
    for p in std::env::args().skip(1) {
        let opts = ExtractionOptions { emit_output_spans: true, max_output_bytes: Some(50 * 1024 * 1024), ..Default::default() };
        let t = std::time::Instant::now();
        let r = parse_pdf(&p, 0, "file", None, None, None, Some(512), Some(LAParams { all_texts: true, ..LAParams::default() }), Some(true), opts);
        match r {
            Ok(v) => {
                let chars: usize = v.iter().map(|x| x.content_core.content.trim().chars().count()).sum();
                let sample: String = v.iter().map(|x| x.content_core.content.as_str()).collect::<Vec<_>>().join(" ").chars().take(160).collect();
                println!("{p}\tok\tchunks={}\tchars={chars}\t{:.1}s\t{sample:?}", v.len(), t.elapsed().as_secs_f32());
            }
            Err(e) => println!("{p}\terr\t{e}\t{:.1}s", t.elapsed().as_secs_f32()),
        }
    }
}
