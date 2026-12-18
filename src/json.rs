//! Minimal JSON helpers (no external crates): parse race objects, escape strings.
use crate::nucleo::Race;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{key}\"");
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Parse {"races":[{...}, ...]} (also accepts a bare array).
/// Optional fields default: t1/t2 2/1.5 min, weight 70 kg, temp 22 °C, goal 0.
pub fn parse_races(input: &str) -> Result<Vec<Race>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "race") {
                            let req = |k: &str| field_num(obj, k).ok_or_else(|| format!("missing {k}"));
                            out.push(Race {
                                name,
                                swim_km: req("swim_km")?,
                                bike_km: req("bike_km")?,
                                run_km: req("run_km")?,
                                swim_min_km: req("swim_min_km")?,
                                bike_kmh: req("bike_kmh")?,
                                run_min_km: req("run_min_km")?,
                                t1_min: field_num(obj, "t1_min").unwrap_or(2.0),
                                t2_min: field_num(obj, "t2_min").unwrap_or(1.5),
                                weight_kg: field_num(obj, "weight_kg").unwrap_or(70.0),
                                temp_c: field_num(obj, "temp_c").unwrap_or(22.0),
                                goal_min: field_num(obj, "goal_min").unwrap_or(0.0),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no races found".into());
    }
    Ok(out)
}
