use crate::nucleo::{notebook, Clause, DEMO_DATE};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Days left until each clause expires (most urgent first), deterministic.
pub fn chart_svg(clauses: &[Clause]) -> String {
    let s = notebook(clauses, DEMO_DATE).expect("demo clauses are valid");
    let colors = |status: &str| match status {
        "expired" => "#7f1d1d",
        "renew_now" => "#ef4444",
        "watch" => "#f59e0b",
        _ => "#22c55e",
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 520\" role=\"img\" aria-label=\"Days left per clause\">\n");
    out.push_str("<rect width=\"880\" height=\"520\" fill=\"#160404\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#fef2f2\">ARA 1547 — Days left per clause (from 2026-12-18)</text>\n");
    for (i, e) in s.entries.iter().enumerate() {
        let y = 82 + i * 68;
        // Scale: 0..540 days maps to 0..430 px; expired gets a stub bar.
        let w = if e.days_left <= 0 {
            18.0
        } else {
            (e.days_left.min(540) as f64) / 540.0 * 430.0
        };
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#fecaca\">{}</text>",
            y + 22,
            esc(&e.title)
        ));
        out.push_str(&format!(
            "<rect x=\"330\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"8\" fill=\"{}\"/>",
            y,
            w,
            colors(e.status)
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{}d {}</text>\n",
            342.0 + w,
            y + 22,
            e.days_left,
            e.status
        ));
    }
    out.push_str("</svg>\n");
    out
}
