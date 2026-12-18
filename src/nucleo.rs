//! Core of ARA 1711 Triathlon Race Planner: splits, transitions, nutrition.

#[derive(Debug, Clone, PartialEq)]
pub struct Race {
    pub name: String,
    pub swim_km: f64,
    pub bike_km: f64,
    pub run_km: f64,
    pub swim_min_km: f64, // pace, minutes per km
    pub bike_kmh: f64,    // speed
    pub run_min_km: f64,  // pace, minutes per km
    pub t1_min: f64,
    pub t2_min: f64,
    pub weight_kg: f64,
    pub temp_c: f64,
    pub goal_min: f64, // 0 = no goal
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub name: String,
    pub category: &'static str, // sprint|olympic|half|full|custom
    pub swim_min: f64,
    pub bike_min: f64,
    pub run_min: f64,
    pub t1_min: f64,
    pub t2_min: f64,
    pub total_min: f64,
    pub total_clock: String,
    pub swim_share: f64, // % of total time
    pub bike_share: f64,
    pub run_share: f64,
    pub transition_share: f64,
    pub checkpoints: Vec<(String, f64)>, // label, cumulative minutes
    pub carbs_g_h: f64,
    pub fluid_ml_h: f64,
    pub sodium_mg_h: f64,
    pub total_carbs_g: f64,
    pub total_fluid_ml: f64,
    pub gels: u32,    // 25 g gels covering bike+run carbs
    pub bottles: u32, // 750 ml bottles covering total fluid
    pub energy_kcal: f64,
    pub goal_delta_min: f64, // total - goal (negative = under goal); 0 if no goal
    pub longest_leg: &'static str,
    pub advice: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub fastest: String,
    pub mean_total_min: f64,
    pub plans: Vec<Plan>, // sorted by total time ascending
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// Minutes -> "H:MM:SS" clock string.
pub fn clock(minutes: f64) -> String {
    let secs = (minutes * 60.0).round() as i64;
    format!("{}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60)
}

pub fn category(r: &Race) -> &'static str {
    if r.swim_km >= 3.5 && r.bike_km >= 150.0 {
        "full"
    } else if r.swim_km >= 1.7 && r.bike_km >= 70.0 {
        "half"
    } else if r.swim_km >= 1.2 && r.bike_km >= 35.0 {
        "olympic"
    } else if r.swim_km <= 0.9 && r.bike_km <= 30.0 {
        "sprint"
    } else {
        "custom"
    }
}

/// Carbohydrate target (g/h) by expected duration — common endurance guidance bands.
pub fn carbs_per_hour(total_min: f64) -> f64 {
    let h = total_min / 60.0;
    if h < 1.5 {
        45.0
    } else if h < 3.0 {
        60.0
    } else if h < 6.0 {
        75.0
    } else {
        90.0
    }
}

/// Fluid target (ml/h): base 450, +25 per °C above 20, capped at 1000.
pub fn fluid_per_hour(temp_c: f64) -> f64 {
    (450.0 + (temp_c - 20.0).max(0.0) * 25.0).min(1000.0)
}

pub fn plan_race(r: &Race) -> Result<Plan, String> {
    if r.name.is_empty() {
        return Err("race without name".into());
    }
    for (label, v, lo, hi) in [
        ("swim_km", r.swim_km, 0.1, 10.0),
        ("bike_km", r.bike_km, 1.0, 300.0),
        ("run_km", r.run_km, 0.5, 100.0),
        ("swim_min_km", r.swim_min_km, 8.0, 60.0),
        ("bike_kmh", r.bike_kmh, 10.0, 60.0),
        ("run_min_km", r.run_min_km, 2.5, 15.0),
        ("t1_min", r.t1_min, 0.0, 30.0),
        ("t2_min", r.t2_min, 0.0, 30.0),
        ("weight_kg", r.weight_kg, 35.0, 180.0),
        ("temp_c", r.temp_c, -5.0, 45.0),
    ] {
        if !(lo..=hi).contains(&v) {
            return Err(format!("{label} out of {lo}..{hi} in {}", r.name));
        }
    }
    let swim = r.swim_km * r.swim_min_km;
    let bike = r.bike_km / r.bike_kmh * 60.0;
    let run = r.run_km * r.run_min_km;
    let total = swim + r.t1_min + bike + r.t2_min + run;
    let share = |v: f64| round1(v / total * 100.0);
    // Fueling happens on bike + run (not in the water).
    let fuel_h = (bike + run) / 60.0;
    let carbs_h = carbs_per_hour(total);
    let fluid_h = fluid_per_hour(r.temp_c);
    let sodium_h = 500.0 + (r.temp_c - 20.0).max(0.0) * 40.0;
    let total_carbs = round1(carbs_h * fuel_h);
    let total_fluid = round1(fluid_h * fuel_h);
    // Rough energy: swim ~10, bike ~8, run ~1 kcal/kg/km style estimates.
    let kcal = r.weight_kg * (r.swim_km * 10.0 + r.bike_km * 0.55 + r.run_km * 1.0);
    let mut advice = vec!["fuel_early", "negative_split"];
    if r.temp_c >= 27.0 {
        advice.push("salt_hot");
        advice.push("ice_cooling");
    }
    if r.t1_min > 3.0 || r.t2_min > 2.0 {
        advice.push("practice_transitions");
    }
    if total >= 240.0 {
        advice.push("solid_food_bike");
    }
    if r.goal_min > 0.0 && total > r.goal_min {
        advice.push("goal_stretch");
    }
    let longest = if bike >= swim && bike >= run {
        "bike"
    } else if run >= swim {
        "run"
    } else {
        "swim"
    };
    Ok(Plan {
        name: r.name.clone(),
        category: category(r),
        swim_min: round2(swim),
        bike_min: round2(bike),
        run_min: round2(run),
        t1_min: r.t1_min,
        t2_min: r.t2_min,
        total_min: round2(total),
        total_clock: clock(total),
        swim_share: share(swim),
        bike_share: share(bike),
        run_share: share(run),
        transition_share: share(r.t1_min + r.t2_min),
        checkpoints: vec![
            ("swim_exit".into(), round2(swim)),
            ("bike_start".into(), round2(swim + r.t1_min)),
            ("bike_end".into(), round2(swim + r.t1_min + bike)),
            ("run_start".into(), round2(swim + r.t1_min + bike + r.t2_min)),
            ("finish".into(), round2(total)),
        ],
        carbs_g_h: carbs_h,
        fluid_ml_h: fluid_h,
        sodium_mg_h: round1(sodium_h),
        total_carbs_g: total_carbs,
        total_fluid_ml: total_fluid,
        gels: (total_carbs / 25.0).ceil() as u32,
        bottles: (total_fluid / 750.0).ceil() as u32,
        energy_kcal: round1(kcal),
        goal_delta_min: if r.goal_min > 0.0 { round2(total - r.goal_min) } else { 0.0 },
        longest_leg: longest,
        advice,
    })
}

pub fn plan_all(races: &[Race]) -> Result<Summary, String> {
    if races.is_empty() {
        return Err("no races".into());
    }
    let mut plans = Vec::new();
    for r in races {
        plans.push(plan_race(r)?);
    }
    plans.sort_by(|a, b| a.total_min.partial_cmp(&b.total_min).unwrap());
    let mean = round2(plans.iter().map(|p| p.total_min).sum::<f64>() / plans.len() as f64);
    Ok(Summary {
        count: plans.len(),
        fastest: plans[0].name.clone(),
        mean_total_min: mean,
        plans,
    })
}

pub fn demo_races() -> Vec<Race> {
    vec![
        Race { name: "Harbor Sprint".into(), swim_km: 0.75, bike_km: 20.0, run_km: 5.0,
               swim_min_km: 18.0, bike_kmh: 32.0, run_min_km: 4.6, t1_min: 1.8, t2_min: 1.2,
               weight_kg: 72.0, temp_c: 24.0, goal_min: 75.0 },
        Race { name: "Lakeside Olympic".into(), swim_km: 1.5, bike_km: 40.0, run_km: 10.0,
               swim_min_km: 19.0, bike_kmh: 33.5, run_min_km: 4.9, t1_min: 2.4, t2_min: 1.6,
               weight_kg: 72.0, temp_c: 27.0, goal_min: 150.0 },
        Race { name: "Iron Coast Half".into(), swim_km: 1.9, bike_km: 90.0, run_km: 21.1,
               swim_min_km: 20.0, bike_kmh: 34.0, run_min_km: 5.3, t1_min: 3.5, t2_min: 2.5,
               weight_kg: 72.0, temp_c: 29.0, goal_min: 330.0 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.plans.iter().map(|p| {
        let cps: Vec<String> = p.checkpoints.iter()
            .map(|(k, v)| format!("{{\"point\":\"{k}\",\"at_min\":{v},\"clock\":\"{}\"}}", clock(*v)))
            .collect();
        let adv: Vec<String> = p.advice.iter().map(|x| format!("\"{x}\"")).collect();
        format!(
            "{{\"race\":\"{}\",\"category\":\"{}\",\"swim_min\":{},\"bike_min\":{},\"run_min\":{},\"t1_min\":{},\"t2_min\":{},\"total_min\":{},\"total_clock\":\"{}\",\"swim_share\":{},\"bike_share\":{},\"run_share\":{},\"transition_share\":{},\"checkpoints\":[{}],\"carbs_g_h\":{},\"fluid_ml_h\":{},\"sodium_mg_h\":{},\"total_carbs_g\":{},\"total_fluid_ml\":{},\"gels\":{},\"bottles\":{},\"energy_kcal\":{},\"goal_delta_min\":{},\"longest_leg\":\"{}\",\"advice\":[{}]}}",
            crate::json::escape(&p.name), p.category, p.swim_min, p.bike_min, p.run_min,
            p.t1_min, p.t2_min, p.total_min, p.total_clock, p.swim_share, p.bike_share,
            p.run_share, p.transition_share, cps.join(","), p.carbs_g_h, p.fluid_ml_h,
            p.sodium_mg_h, p.total_carbs_g, p.total_fluid_ml, p.gels, p.bottles,
            p.energy_kcal, p.goal_delta_min, p.longest_leg, adv.join(",")
        )
    }).collect();
    format!(
        "{{\"agent\":\"ara1711\",\"date\":\"2026-12-18\",\"count\":{},\"fastest\":\"{}\",\"mean_total_min\":{},\"plans\":[{}]}}",
        s.count, crate::json::escape(&s.fastest), s.mean_total_min, items.join(",")
    )
}
