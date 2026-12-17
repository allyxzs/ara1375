use ara1375::grafico::chart_svg;
use ara1375::json::parse_collections;
use ara1375::nucleo::{curate, demo_collections, score, summary_json, tier, Collection};
use ara1375::web::PAGE;
#[test] fn demo_ranking() {
    let s = curate(&demo_collections()).unwrap();
    assert_eq!(s.count, 6); assert_eq!(s.top, "River Serpent Tales");
    assert_eq!(s.items[0].score, 95.2); assert_eq!(s.flagged, 2); assert_eq!(s.regions, 6);
    assert_eq!(s.mean_score, 62.1);
}
#[test] fn scoring_and_tiers() {
    let c = Collection { title: "x".into(), region: "r".into(), theme: "t".into(),
        completeness: 100.0, sources: 9.0, consent: true };
    assert_eq!(score(&c), 100.0);
    assert_eq!(tier(75.0), "showcase"); assert_eq!(tier(50.0), "review"); assert_eq!(tier(49.9), "hold");
    let no_consent = Collection { consent: false, ..c.clone() };
    assert_eq!(score(&no_consent), 90.0);
}
#[test] fn errors() {
    assert!(curate(&[]).is_err());
    let bad = vec![Collection { title: "x".into(), region: "".into(), theme: "".into(),
        completeness: 101.0, sources: 0.0, consent: false }];
    assert!(curate(&bad).is_err());
    assert!(parse_collections("{}").is_err());
}
#[test] fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/dados.json").unwrap();
    let list = parse_collections(&raw).unwrap();
    assert_eq!(list.len(), 6); assert!(list[0].consent); assert!(!list[3].consent);
    assert!(summary_json(&curate(&list).unwrap()).contains("\"top\":\"River Serpent Tales\""));
}
#[test] fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_collections()), chart_svg(&demo_collections()));
    assert!(chart_svg(&demo_collections()).contains("River Serpent Tales"));
}
fn keys_of(block: &str) -> Vec<String> {
    let mut out = Vec::new(); let mut rest = block;
    while let Some(i) = rest.find('"') {
        let after = &rest[i + 1..];
        if let Some(j) = after.find('"') {
            if after[j + 1..].starts_with(':') { out.push(after[..j].to_string()); }
            rest = &after[j + 1..];
        } else { break; }
    }
    out
}
#[test] fn trilingual_page() {
    for needle in ["\"en\":{", "\"pt\":{", "\"es\":{", "localStorage", "ara1375-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let en = PAGE.split("\"en\":{").nth(1).unwrap().split("},\"pt\"").next().unwrap();
    let pt = PAGE.split("\"pt\":{").nth(1).unwrap().split("},\"es\"").next().unwrap();
    let es = PAGE.split("\"es\":{").nth(1).unwrap().split("}};").next().unwrap();
    assert_eq!(keys_of(en), keys_of(pt)); assert_eq!(keys_of(en), keys_of(es));
    assert!(keys_of(en).len() >= 15);
}
#[test] fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "assets/grafico.svg"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
