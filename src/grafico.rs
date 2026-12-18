use crate::nucleo::{clock, plan_all, Race};

/// Stacked split bars per race (swim/T1/bike/T2/run), deterministic byte-for-byte.
pub fn chart_svg(races: &[Race]) -> String {
    let s = plan_all(races).expect("demo races are valid");
    let max = s.plans.iter().map(|p| p.total_min).fold(0.0f64, f64::max);
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 920 470\" role=\"img\" aria-label=\"Triathlon splits by race\">\n");
    out.push_str("<rect width=\"920\" height=\"470\" fill=\"#04121f\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#e0f2fe\">ARA 1711 — Triathlon splits (swim · T1 · bike · T2 · run)</text>\n");
    // legend
    for (i, (label, color)) in [("swim", "#38bdf8"), ("T1", "#94a3b8"), ("bike", "#a3e635"),
                                ("T2", "#64748b"), ("run", "#fb7185")].iter().enumerate() {
        let x = 40 + i * 110;
        out.push_str(&format!(
            "<rect x=\"{x}\" y=\"62\" width=\"22\" height=\"14\" rx=\"4\" fill=\"{color}\"/><text x=\"{}\" y=\"74\" font-family=\"monospace\" font-size=\"15\" fill=\"#bae6fd\">{label}</text>",
            x + 28
        ));
    }
    out.push('\n');
    for (i, p) in s.plans.iter().enumerate() {
        let y = 120 + i * 108;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"17\" fill=\"#e0f2fe\">{} ({})</text>\n",
            y, p.name, p.category
        ));
        let segs = [(p.swim_min, "#38bdf8"), (p.t1_min, "#94a3b8"), (p.bike_min, "#a3e635"),
                    (p.t2_min, "#64748b"), (p.run_min, "#fb7185")];
        let mut x = 40.0f64;
        for (mins, color) in segs {
            let w = (mins / max * 700.0).max(3.0);
            out.push_str(&format!(
                "<rect x=\"{x:.1}\" y=\"{}\" width=\"{w:.1}\" height=\"40\" rx=\"8\" fill=\"{color}\"/>",
                y + 14
            ));
            x += w + 3.0;
        }
        out.push_str(&format!(
            "\n<text x=\"{x:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"18\" font-weight=\"700\" fill=\"#ffffff\">{}</text>\n",
            y + 40, clock(p.total_min)
        ));
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"14\" fill=\"#7dd3fc\">swim {} · bike {} · run {} · {} gels · {} bottles</text>\n",
            y + 82, clock(p.swim_min), clock(p.bike_min), clock(p.run_min), p.gels, p.bottles
        ));
    }
    out.push_str("</svg>\n");
    out
}
