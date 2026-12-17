use crate::nucleo::{curate, Collection};
pub fn chart_svg(list: &[Collection]) -> String {
    let s = curate(list).expect("chart data");
    let mut out = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 420\" font-family=\"sans-serif\">\n<rect width=\"900\" height=\"420\" fill=\"#04120a\"/>\n<text x=\"40\" y=\"48\" font-size=\"26\" font-weight=\"bold\" fill=\"#ecfdf5\">ARA 1375 — Folklore Curator · curation score</text>\n");
    for (i, it) in s.items.iter().enumerate() {
        let y = 84 + i * 52; let w = (it.score * 5.2) as i64;
        out += &format!("<text x=\"40\" y=\"{}\" font-size=\"16\" fill=\"#9fd8b4\">{}</text>\n", y + 18, crate::json::escape(&it.name));
        out += &format!("<rect x=\"330\" y=\"{}\" width=\"{}\" height=\"24\" rx=\"12\" fill=\"#4ade80\"/>\n", y, w);
        out += &format!("<text x=\"{}\" y=\"{}\" font-size=\"16\" fill=\"#ecfdf5\">{:.1}</text>\n", 342 + w, y + 18, it.score);
    }
    out += "</svg>\n"; out
}
