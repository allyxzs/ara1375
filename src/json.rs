//! Minimal JSON helpers (no external crates).
use crate::nucleo::Collection;
pub fn escape(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let rest = obj[obj.find(&pat)? + pat.len()..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}
fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let rest = obj[obj.find(&pat)? + pat.len()..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}
fn field_bool(obj: &str, key: &str) -> bool {
    let pat = format!("\"{}\"", key);
    match obj.find(&pat) {
        Some(i) => obj[i + pat.len()..].trim_start().strip_prefix(':')
            .map(|r| r.trim_start().starts_with("true")).unwrap_or(false),
        None => false,
    }
}
pub fn parse_collections(input: &str) -> Result<Vec<Collection>, String> {
    let mut out = Vec::new(); let mut depth = 0i32; let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => { if depth == 1 { start = Some(i); } depth += 1; }
            '}' => { depth -= 1;
                if depth == 1 { if let Some(s) = start.take() {
                    let obj = &input[s..=i];
                    if let Some(title) = field_str(obj, "title") {
                        out.push(Collection { title,
                            region: field_str(obj, "region").unwrap_or_default(),
                            theme: field_str(obj, "theme").unwrap_or_default(),
                            completeness: field_num(obj, "completeness").ok_or("missing completeness")?,
                            sources: field_num(obj, "sources").unwrap_or(0.0),
                            consent: field_bool(obj, "consent") });
                    } } } }
            _ => {}
        }
    }
    if out.is_empty() { return Err("no collections found".into()); }
    Ok(out)
}
