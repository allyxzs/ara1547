//! Minimal JSON helpers (no external crates): parse clause objects, escape strings.
use crate::nucleo::Clause;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => return None,
            },
            _ => out.push(c),
        }
    }
    None
}

/// Parse {"reference_date":"YYYY-MM-DD","clauses":[{...}, ...]}
/// (reference_date optional; a bare array of clauses is also accepted).
pub fn parse_notebook(input: &str) -> Result<(Vec<Clause>, Option<String>), String> {
    let reference = field_str(input, "reference_date");
    let bytes: Vec<(usize, char)> = input.char_indices().collect();
    let mut stack: Vec<usize> = Vec::new();
    let mut out = Vec::new();
    for (i, c) in bytes {
        match c {
            '{' => stack.push(i),
            '}' => {
                if let Some(s) = stack.pop() {
                    let obj = &input[s..=i];
                    // Clause objects are leaves: they carry a title and no nested array.
                    if obj.contains("\"title\"") && !obj.contains("\"clauses\"") {
                        out.push(Clause {
                            title: field_str(obj, "title").ok_or("missing title")?,
                            theme: field_str(obj, "theme").ok_or("missing theme")?,
                            starts: field_str(obj, "starts").ok_or("missing starts")?,
                            ends: field_str(obj, "ends").ok_or("missing ends")?,
                            source: field_str(obj, "source").unwrap_or_default(),
                        });
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no clauses found".into());
    }
    Ok((out, reference))
}
