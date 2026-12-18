//! Core of ARA 1547 Union Rights Notebook: clauses of a collective
//! agreement with validity windows, days to expiry/renewal, deadline
//! alerts and search by theme. A personal organizer only — it does not
//! replace a lawyer, the union or any official body; always check the
//! agreement currently in force and current legislation.

#[derive(Debug, Clone, PartialEq)]
pub struct Clause {
    pub title: String,
    pub theme: String,
    pub starts: String, // YYYY-MM-DD
    pub ends: String,   // YYYY-MM-DD
    pub source: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub title: String,
    pub theme: String,
    pub starts: String,
    pub ends: String,
    pub source: String,
    pub days_left: i64,     // ends - reference date (negative = expired)
    pub total_days: i64,    // ends - starts
    pub status: &'static str, // expired|renew_now|watch|active
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub reference_date: String,
    pub count: usize,
    pub expired: usize,
    pub renew_now: usize,
    pub watch: usize,
    pub active: usize,
    pub alerts: usize, // expired + renew_now
    pub nearest: String,
    pub entries: Vec<Entry>, // sorted by days_left ascending (most urgent first)
}

pub const DEMO_DATE: &str = "2026-12-18";

/// Days since civil epoch (Howard Hinnant's algorithm), proleptic Gregorian.
pub fn date_to_days(s: &str) -> Result<i64, String> {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 {
        return Err(format!("invalid date {s} (want YYYY-MM-DD)"));
    }
    let y: i64 = parts[0].parse().map_err(|_| format!("invalid year in {s}"))?;
    let m: i64 = parts[1].parse().map_err(|_| format!("invalid month in {s}"))?;
    let d: i64 = parts[2].parse().map_err(|_| format!("invalid day in {s}"))?;
    if !(1..=12).contains(&m) {
        return Err(format!("month out of range in {s}"));
    }
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let dim = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if d < 1 || d > dim[(m - 1) as usize] {
        return Err(format!("day out of range in {s}"));
    }
    let yy = if m <= 2 { y - 1 } else { y };
    let era = if yy >= 0 { yy } else { yy - 399 } / 400;
    let yoe = yy - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Ok(era * 146097 + doe - 719468)
}

pub fn days_between(from: &str, to: &str) -> Result<i64, String> {
    Ok(date_to_days(to)? - date_to_days(from)?)
}

pub fn status_for(days_left: i64) -> &'static str {
    if days_left < 0 {
        "expired"
    } else if days_left <= 30 {
        "renew_now"
    } else if days_left <= 90 {
        "watch"
    } else {
        "active"
    }
}

pub fn notebook(clauses: &[Clause], reference_date: &str) -> Result<Summary, String> {
    if clauses.is_empty() {
        return Err("no clauses".into());
    }
    let ref_days = date_to_days(reference_date)?;
    let mut entries = Vec::new();
    for c in clauses {
        if c.title.trim().is_empty() {
            return Err("clause without title".into());
        }
        if c.theme.trim().is_empty() {
            return Err(format!("clause without theme: {}", c.title));
        }
        let start = date_to_days(&c.starts)?;
        let end = date_to_days(&c.ends)?;
        if end < start {
            return Err(format!("clause ends before it starts: {}", c.title));
        }
        let days_left = end - ref_days;
        entries.push(Entry {
            title: c.title.clone(),
            theme: c.theme.clone(),
            starts: c.starts.clone(),
            ends: c.ends.clone(),
            source: c.source.clone(),
            days_left,
            total_days: end - start,
            status: status_for(days_left),
        });
    }
    entries.sort_by(|a, b| a.days_left.cmp(&b.days_left).then(a.title.cmp(&b.title)));
    let count_status = |s: &str| entries.iter().filter(|e| e.status == s).count();
    let expired = count_status("expired");
    let renew_now = count_status("renew_now");
    Ok(Summary {
        reference_date: reference_date.to_string(),
        count: entries.len(),
        expired,
        renew_now,
        watch: count_status("watch"),
        active: count_status("active"),
        alerts: expired + renew_now,
        nearest: entries[0].title.clone(),
        entries,
    })
}

/// Case-insensitive search over title, theme and source (empty query = all).
pub fn search<'a>(clauses: &'a [Clause], query: &str) -> Vec<&'a Clause> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return clauses.iter().collect();
    }
    clauses
        .iter()
        .filter(|c| {
            c.title.to_lowercase().contains(&q)
                || c.theme.to_lowercase().contains(&q)
                || c.source.to_lowercase().contains(&q)
        })
        .collect()
}

/// Distinct themes, sorted.
pub fn themes(clauses: &[Clause]) -> Vec<String> {
    let mut out: Vec<String> = clauses.iter().map(|c| c.theme.clone()).collect();
    out.sort();
    out.dedup();
    out
}

pub fn demo_clauses() -> Vec<Clause> {
    let c = |title: &str, theme: &str, starts: &str, ends: &str, source: &str| Clause {
        title: title.into(),
        theme: theme.into(),
        starts: starts.into(),
        ends: ends.into(),
        source: source.into(),
    };
    vec![
        c("Wage adjustment", "wages", "2026-05-01", "2027-04-30", "Collective agreement, clause 3"),
        c("Meal allowance", "benefits", "2026-01-01", "2026-12-31", "Collective agreement, clause 12"),
        c("Working hours and overtime", "hours", "2025-09-01", "2026-08-31", "Collective agreement, clause 7"),
        c("Health plan coverage", "health", "2026-03-01", "2027-02-28", "Collective agreement, clause 18"),
        c("Job stability guarantee", "stability", "2026-06-01", "2028-05-31", "Collective agreement, clause 21"),
        c("Union contribution window", "union", "2026-11-01", "2027-01-15", "Union assembly notice"),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .entries
        .iter()
        .map(|e| {
            format!(
                "{{\"title\":\"{}\",\"theme\":\"{}\",\"starts\":\"{}\",\"ends\":\"{}\",\"source\":\"{}\",\"days_left\":{},\"total_days\":{},\"status\":\"{}\"}}",
                crate::json::escape(&e.title),
                crate::json::escape(&e.theme),
                e.starts, e.ends,
                crate::json::escape(&e.source),
                e.days_left, e.total_days, e.status
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1547\",\"reference_date\":\"{}\",\"count\":{},\"expired\":{},\"renew_now\":{},\"watch\":{},\"active\":{},\"alerts\":{},\"nearest\":\"{}\",\"entries\":[{}]}}",
        s.reference_date, s.count, s.expired, s.renew_now, s.watch, s.active, s.alerts,
        crate::json::escape(&s.nearest), items.join(",")
    )
}
