use ara1711::grafico::chart_svg;
use ara1711::json::parse_races;
use ara1711::nucleo::{
    carbs_per_hour, category, clock, demo_races, fluid_per_hour, plan_all, plan_race,
    summary_json,
};
use ara1711::web::PAGE;

#[test]
fn demo_plans_sorted() {
    let s = plan_all(&demo_races()).unwrap();
    assert_eq!(s.count, 3);
    assert_eq!(s.fastest, "Harbor Sprint");
    assert!(s.plans[0].total_min < s.plans[2].total_min);
    assert_eq!(s.plans[0].category, "sprint");
    assert_eq!(s.plans[1].category, "olympic");
    assert_eq!(s.plans[2].category, "half");
}

#[test]
fn split_math() {
    let r = &demo_races()[0]; // 0.75km@18, 20km@32kmh, 5km@4.6, T 1.8+1.2
    let p = plan_race(r).unwrap();
    assert_eq!(p.swim_min, 13.5);
    assert_eq!(p.bike_min, 37.5);
    assert_eq!(p.run_min, 23.0);
    assert_eq!(p.total_min, 77.0);
    assert_eq!(p.total_clock, "1:17:00");
    assert_eq!(p.goal_delta_min, 2.0); // goal 75
    let share_sum = p.swim_share + p.bike_share + p.run_share + p.transition_share;
    assert!((share_sum - 100.0).abs() < 0.3, "shares {share_sum}");
    assert_eq!(p.longest_leg, "bike");
}

#[test]
fn checkpoints_cumulative() {
    let p = plan_race(&demo_races()[1]).unwrap();
    assert_eq!(p.checkpoints.len(), 5);
    for w in p.checkpoints.windows(2) {
        assert!(w[1].1 > w[0].1);
    }
    assert_eq!(p.checkpoints[4].1, p.total_min);
    assert_eq!(p.checkpoints[0].0, "swim_exit");
}

#[test]
fn nutrition_bands() {
    assert_eq!(carbs_per_hour(60.0), 45.0);
    assert_eq!(carbs_per_hour(120.0), 60.0);
    assert_eq!(carbs_per_hour(300.0), 75.0);
    assert_eq!(carbs_per_hour(700.0), 90.0);
    assert_eq!(fluid_per_hour(20.0), 450.0);
    assert_eq!(fluid_per_hour(30.0), 700.0);
    assert_eq!(fluid_per_hour(45.0), 1000.0); // capped
    let hot = plan_race(&demo_races()[2]).unwrap(); // 29 °C half
    assert!(hot.advice.contains(&"salt_hot"));
    assert!(hot.gels > 0 && hot.bottles > 0);
    assert!(hot.total_carbs_g > 200.0);
}

#[test]
fn clock_format() {
    assert_eq!(clock(0.0), "0:00:00");
    assert_eq!(clock(61.5), "1:01:30");
    assert_eq!(clock(600.0), "10:00:00");
}

#[test]
fn categories() {
    let mut r = demo_races()[0].clone();
    assert_eq!(category(&r), "sprint");
    r.swim_km = 3.8; r.bike_km = 180.0; r.run_km = 42.2;
    assert_eq!(category(&r), "full");
    r.swim_km = 1.0; r.bike_km = 60.0;
    assert_eq!(category(&r), "custom");
}

#[test]
fn errors() {
    assert!(plan_all(&[]).is_err());
    let mut bad = demo_races()[0].clone();
    bad.bike_kmh = 200.0;
    assert!(plan_race(&bad).is_err());
    assert!(parse_races("{}").is_err());
    assert!(parse_races("{\"races\":[{\"race\":\"x\"}]}").is_err()); // missing fields
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/race.json").unwrap();
    let races = parse_races(&raw).unwrap();
    assert_eq!(races.len(), 3);
    let s = plan_all(&races).unwrap();
    let j = summary_json(&s);
    assert!(j.contains("\"agent\":\"ara1711\""));
    assert!(j.contains("\"fastest\":\"Harbor Sprint\""));
    assert!(j.contains("\"total_clock\":\"1:17:00\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_races()), chart_svg(&demo_races()));
    assert!(chart_svg(&demo_races()).contains("Iron Coast Half"));
    assert!(chart_svg(&demo_races()).contains("#38bdf8"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1711-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "arc-swim", "arc-bike", "arc-run"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in ["title", "subtitle", "swim", "bike", "run", "nutrition",
                "checkpoints", "plan", "limits", "fuel_early", "finish"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif",
                     "assets/print.png", "assets/grafico.svg", "17110"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
