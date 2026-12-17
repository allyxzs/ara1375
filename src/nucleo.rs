//! Curation core: score = 0.6*completeness + min(sources,5)*6 + consent bonus 10.
#[derive(Debug, Clone)]
pub struct Collection { pub title: String, pub region: String, pub theme: String,
    pub completeness: f64, pub sources: f64, pub consent: bool }
#[derive(Debug, Clone)]
pub struct Item { pub name: String, pub score: f64, pub status: String, pub meta: String }
#[derive(Debug, Clone)]
pub struct Summary { pub count: usize, pub mean_score: f64, pub top: String,
    pub flagged: usize, pub regions: usize, pub items: Vec<Item> }
pub fn score(c: &Collection) -> f64 {
    let s = 0.6 * c.completeness + c.sources.min(5.0) * 6.0 + if c.consent { 10.0 } else { 0.0 };
    (s * 10.0).round() / 10.0
}
pub fn tier(s: f64) -> &'static str { if s >= 75.0 { "showcase" } else if s >= 50.0 { "review" } else { "hold" } }
pub fn demo_collections() -> Vec<Collection> {
    let mk = |t: &str, r: &str, th: &str, comp: f64, src: f64, consent: bool| Collection {
        title: t.into(), region: r.into(), theme: th.into(), completeness: comp, sources: src, consent };
    vec![
        mk("River Serpent Tales", "Amazon Basin", "river beings", 92.0, 5.0, true),
        mk("Headless Mule Accounts", "Southeast", "night riders", 78.0, 4.0, true),
        mk("Forest Guardian Songs", "Atlantic Forest", "forest guardians", 85.0, 3.0, true),
        mk("Drought Procession Chants", "Northeast", "rituals", 64.0, 2.0, false),
        mk("Pampas Ghost Lights", "South", "apparitions", 55.0, 1.0, true),
        mk("Unlabelled Field Tapes", "Central-West", "oral history", 30.0, 0.0, false),
    ]
}
pub fn curate(list: &[Collection]) -> Result<Summary, String> {
    if list.is_empty() { return Err("no collections".into()); }
    for c in list {
        if c.title.trim().is_empty() { return Err("empty title".into()); }
        if !(0.0..=100.0).contains(&c.completeness) { return Err("completeness out of 0..100".into()); }
        if c.sources < 0.0 { return Err("sources must be >= 0".into()); }
    }
    let mut items: Vec<Item> = list.iter().map(|c| {
        let s = score(c);
        Item { name: c.title.clone(), score: s, status: tier(s).into(),
               meta: format!("{} · {}", c.region, c.theme) }
    }).collect();
    items.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap().then(x.name.cmp(&y.name)));
    let mean = (items.iter().map(|i| i.score).sum::<f64>() / items.len() as f64 * 10.0).round() / 10.0;
    let mut regions: Vec<&str> = list.iter().map(|c| c.region.as_str()).collect();
    regions.sort(); regions.dedup();
    Ok(Summary { count: items.len(), mean_score: mean, top: items[0].name.clone(),
        flagged: items.iter().filter(|i| i.status == "hold").count(),
        regions: regions.len(), items })
}
pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.items.iter().map(|i| format!(
        "{{\"name\":\"{}\",\"score\":{:.1},\"status\":\"{}\",\"meta\":\"{}\"}}",
        crate::json::escape(&i.name), i.score, i.status, crate::json::escape(&i.meta))).collect();
    format!("{{\"count\":{},\"mean_score\":{:.1},\"top\":\"{}\",\"flagged\":{},\"regions\":{},\"items\":[{}]}}",
        s.count, s.mean_score, crate::json::escape(&s.top), s.flagged, s.regions, items.join(","))
}
