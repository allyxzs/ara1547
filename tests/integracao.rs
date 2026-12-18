use ara1547::grafico::chart_svg;
use ara1547::json::parse_notebook;
use ara1547::nucleo::{
    date_to_days, days_between, demo_clauses, notebook, search, status_for, summary_json, themes,
    Clause, DEMO_DATE,
};
use ara1547::web::PAGE;

#[test]
fn demo_wall_most_urgent_first() {
    let s = notebook(&demo_clauses(), DEMO_DATE).unwrap();
    assert_eq!(s.count, 6);
    assert_eq!(s.nearest, "Working hours and overtime");
    assert_eq!(s.entries[0].status, "expired");
    assert!(s.entries[0].days_left < 0);
    assert_eq!(s.alerts, s.expired + s.renew_now);
    assert!(s.entries.windows(2).all(|w| w[0].days_left <= w[1].days_left));
}

#[test]
fn days_left_exact() {
    // 2026-12-18 -> 2026-12-31 is 13 days; -> 2027-01-15 is 28 days.
    let s = notebook(&demo_clauses(), DEMO_DATE).unwrap();
    let meal = s.entries.iter().find(|e| e.title == "Meal allowance").unwrap();
    assert_eq!(meal.days_left, 13);
    assert_eq!(meal.status, "renew_now");
    let contrib = s
        .entries
        .iter()
        .find(|e| e.title == "Union contribution window")
        .unwrap();
    assert_eq!(contrib.days_left, 28);
    assert_eq!(days_between("2026-12-18", "2027-12-18").unwrap(), 365);
    assert_eq!(days_between("2028-01-01", "2029-01-01").unwrap(), 366); // leap year
}

#[test]
fn status_thresholds() {
    assert_eq!(status_for(-1), "expired");
    assert_eq!(status_for(0), "renew_now");
    assert_eq!(status_for(30), "renew_now");
    assert_eq!(status_for(31), "watch");
    assert_eq!(status_for(90), "watch");
    assert_eq!(status_for(91), "active");
}

#[test]
fn date_validation() {
    assert!(date_to_days("2026-02-29").is_err()); // 2026 is not a leap year
    assert!(date_to_days("2028-02-29").is_ok());
    assert!(date_to_days("2026-13-01").is_err());
    assert!(date_to_days("18/12/2026").is_err());
}

#[test]
fn search_by_theme_and_keyword() {
    let clauses = demo_clauses();
    assert_eq!(search(&clauses, "health").len(), 1);
    assert_eq!(search(&clauses, "UNION").len(), 1);
    assert_eq!(search(&clauses, "clause 12").len(), 1);
    assert_eq!(search(&clauses, "").len(), 6);
    assert_eq!(search(&clauses, "nonexistent").len(), 0);
    assert_eq!(themes(&clauses).len(), 6);
}

#[test]
fn errors() {
    assert!(notebook(&[], DEMO_DATE).is_err());
    let backwards = vec![Clause {
        title: "x".into(),
        theme: "wages".into(),
        starts: "2027-01-01".into(),
        ends: "2026-01-01".into(),
        source: String::new(),
    }];
    assert!(notebook(&backwards, DEMO_DATE).is_err());
    assert!(parse_notebook("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/clausulas.json").unwrap();
    let (clauses, reference) = parse_notebook(&raw).unwrap();
    assert_eq!(clauses.len(), 6);
    assert_eq!(reference.as_deref(), Some("2026-12-18"));
    let s = notebook(&clauses, DEMO_DATE).unwrap();
    assert!(summary_json(&s).contains("\"agent\":\"ara1547\""));
    assert!(summary_json(&s).contains("\"nearest\":\"Working hours and overtime\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_clauses()), chart_svg(&demo_clauses()));
    assert!(chart_svg(&demo_clauses()).contains("Meal allowance"));
    assert!(chart_svg(&demo_clauses()).contains("#ef4444"));
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1547-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
        "lawyer", "advogado", "abogado",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let dict = PAGE.split("let lang=").next().unwrap();
    for key in [
        "title", "subtitle", "wall", "search", "alerts", "expired", "renew_now",
        "watch", "active", "days", "analyze", "limits", "wages", "union",
    ] {
        let n = dict.matches(&format!("{{{key}:\"")).count()
            + dict.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "15470"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
    // Explicit honest legal disclaimer in all three languages.
    assert!(std::fs::read_to_string("README.md").unwrap().contains("does not replace a lawyer"));
    assert!(std::fs::read_to_string("README.pt-BR.md").unwrap().contains("Não substitui advogado"));
    assert!(std::fs::read_to_string("README.es.md").unwrap().contains("No sustituye a un abogado"));
}
