//! Time of `analyze_query` on a chain of `UNION ALL`: `long_union <branches>`.
use polyglot_sql::query_analysis::{analyze_query, AnalyzeQueryOptions};
use polyglot_sql::DialectType;

fn main() {
    let branches: usize = std::env::args()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(200);
    let sql = vec!["SELECT k, n FROM s.t"; branches].join(" UNION ALL ");
    let work = move || {
        let start = std::time::Instant::now();
        let read = analyze_query(
            &sql,
            AnalyzeQueryOptions {
                complexity_guard: None,
                dialect: DialectType::DuckDB,
                schema: None,
            },
        );
        let bytes = read.map(|r| serde_json::to_string(&r).map(|s| s.len()).unwrap_or(0));
        println!(
            "{branches} branches: {:?}, answer {:?} bytes",
            start.elapsed(),
            bytes.map_err(|e| e.to_string())
        );
    };
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(work)
        .unwrap()
        .join()
        .unwrap();
}
