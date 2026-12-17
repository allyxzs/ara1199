//! Deterministic SVG chart: agents per theme, rainbow neon bars.
use crate::catalogo::THEMES;

const RAINBOW: [&str; 10] = [
    "#f43f5e", "#fb923c", "#facc15", "#a3e635", "#34d399",
    "#22d3ee", "#38bdf8", "#818cf8", "#c084fc", "#f472b6",
];

pub fn chart_svg() -> String {
    let (w, h) = (980, 560);
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n<rect width=\"{w}\" height=\"{h}\" fill=\"#0b0714\"/>\n<text x=\"40\" y=\"48\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\" fill=\"#faf5ff\">ARA 11xx — agents per theme (99 + hub)</text>\n"
    );
    let base = 470.0;
    let bw = 38.0;
    let gap = (w as f64 - 80.0 - bw * 20.0) / 19.0;
    for (i, t) in THEMES.iter().enumerate() {
        let x = 40.0 + i as f64 * (bw + gap);
        let bh = t.count as f64 * 72.0;
        let color = RAINBOW[i % RAINBOW.len()];
        s += &format!(
            "<rect x=\"{x:.1}\" y=\"{:.1}\" width=\"{bw}\" height=\"{bh:.1}\" rx=\"9\" fill=\"{color}\"/>\n<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"sans-serif\" font-size=\"17\" font-weight=\"700\" fill=\"#faf5ff\" text-anchor=\"middle\">{}</text>\n<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#c4b5fd\" text-anchor=\"middle\">ara{}</text>\n",
            base - bh, x + bw / 2.0, base - bh - 10.0, t.count, x + bw / 2.0, base + 22.0, t.start
        );
    }
    s += &format!(
        "<rect x=\"40\" y=\"505\" width=\"900\" height=\"8\" rx=\"4\" fill=\"url(#rb)\"/><defs><linearGradient id=\"rb\" x1=\"0\" x2=\"1\"><stop offset=\"0\" stop-color=\"#f43f5e\"/><stop offset=\".25\" stop-color=\"#facc15\"/><stop offset=\".5\" stop-color=\"#34d399\"/><stop offset=\".75\" stop-color=\"#38bdf8\"/><stop offset=\"1\" stop-color=\"#c084fc\"/></linearGradient></defs>\n</svg>\n"
    );
    s
}
