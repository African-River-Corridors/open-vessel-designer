//! Seam: the capital budget of a dry-bulk barge (issue #1105). Each hold line is a design quantity
//! times a rate: the hull steel and the outfit from the lightship, the hatch covers from the hatch
//! opening, the hold coating from the hold surface. The rates are inputs; a rate with no cited source
//! says PLACEHOLDER and its open question. The yard margin, the delivery and the tug come from the
//! shared assembly. The budget is an output, kept out of the results hash.
//!
//! Label: property. Every test states a rule (a line is its quantity times its rate, an edit moves one
//! line, the hash does not move). No number here is a printed result.

use ovd_format::vdesign::INPUTS;
use ovd_format::{DesignSession, Profile, RunOutcome, UNHASHED_KEYS, input_schema, results_hash};
use serde_json::{Value, json};

/// The rates of the hold items, new with the dry-bulk budget.
const RATES: [&str; 3] = ["hatch_cover_rate", "hold_coating_rate", "bulk_outfit_rate"];

/// The two dry-bulk holds, and the generic test case: two covered box-hold barges in line, pushed by
/// a twin-screw pusher.
const DRY: [&str; 3] = [
    "dry_bulk_box_hold",
    "dry_bulk_sloped_hopper",
    "dry_bulk_covered_hold_convoy",
];

/// Each hold line, its rate input and the quantity it is priced on (a key of the budget's `masses`).
const LINES: [(&str, &str, &str); 4] = [
    ("hull_steel", "hull_steel_rate", "hull_steel_t"),
    ("hatch_covers", "hatch_cover_rate", "hatch_cover_area_m2"),
    ("hold_coating", "hold_coating_rate", "hold_surface_m2"),
    ("bulk_outfit", "bulk_outfit_rate", "outfit_t"),
];

fn raw_fixture(name: &str) -> String {
    let path = format!(
        "{}/tests/fixtures/{name}.vdesign",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn open(name: &str) -> DesignSession {
    DesignSession::open(&raw_fixture(name), Profile::built_in())
        .unwrap()
        .0
}

fn results(s: &DesignSession) -> Value {
    match s.evaluate().options[0].outcome.as_ref() {
        Some(RunOutcome::Results { results, .. }) => results.clone(),
        other => panic!("{other:?}"),
    }
}

/// The budget of one barge: a convoy's `cost` is every barge, and keeps one barge as `one_barge`.
fn one_barge(r: &Value) -> &Value {
    let c = &r["cost"];
    if c["one_barge"].is_object() {
        &c["one_barge"]
    } else {
        c
    }
}

fn line(cost: &Value, item: &str) -> f64 {
    cost["barge"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["item"] == item)
        .unwrap_or_else(|| panic!("no `{item}` line"))["amount"]
        .as_f64()
        .unwrap()
}

fn input(s: &DesignSession, name: &str) -> f64 {
    s.design().options[0]
        .input(name)
        .unwrap()
        .value
        .as_f64()
        .unwrap()
}

fn set(s: &mut DesignSession, name: &str, value: Value) {
    let first = s.design().options[0].name.clone();
    s.set_input(&first, name, value).unwrap();
}

/// Each line is rounded to a whole unit.
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.5 + 1e-9 * b.abs()
}

#[test]
fn the_hold_rates_are_cost_rate_inputs_of_the_dry_holds_only_and_say_placeholder() {
    let schema = input_schema(&Profile::built_in());
    for name in RATES {
        let spec = INPUTS.iter().find(|s| s.name == name).unwrap();
        assert_eq!(
            spec.applies_to.containments(),
            ["box_hold", "sloped_hopper_hold"],
            "{name}"
        );
        let entry = schema["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["name"] == name)
            .unwrap();
        assert_eq!(entry["group"], "Cost rates", "{name}");
        // No rate is invented: until a cited rate is found, the default prices nothing and its basis
        // says PLACEHOLDER and asks the open question.
        assert_eq!(entry["default"].as_f64(), Some(0.0), "{name}");
        let basis = entry["basis"].as_str().unwrap();
        assert!(basis.starts_with("PLACEHOLDER"), "{name}: {basis}");
        assert!(basis.contains("Open question:"), "{name}: {basis}");
    }
}

#[test]
fn a_dry_bulk_budget_is_not_null_and_each_hold_line_is_a_design_quantity_times_its_rate() {
    for file in DRY {
        let mut s = open(file);
        // Typed rates, so no line is 0 by its rate.
        for (i, name) in RATES.iter().enumerate() {
            set(&mut s, name, json!(100.0 * (i + 1) as f64 + 0.37));
        }
        let r = results(&s);
        assert!(r["cost"].is_object(), "{file}: cost is {}", r["cost"]);
        let c = one_barge(&r);
        let from_design = c["from_design"].as_array().unwrap();
        for (item, rate, quantity) in LINES {
            assert!(from_design.contains(&json!(quantity)), "{file}: {quantity}");
            let q = c["masses"][quantity].as_f64().unwrap();
            assert!(q > 0.0, "{file}: {quantity}");
            assert!(
                near(line(c, item), q * input(&s, rate)),
                "{file}: {item} = {quantity} x {rate}"
            );
            // The trace of each line says the same.
            let trace = c["hold_items"]
                .as_array()
                .unwrap()
                .iter()
                .find(|t| t["item"] == item)
                .unwrap();
            assert_eq!(trace["quantity"].as_f64(), Some(q), "{file}: {item}");
            assert_eq!(trace["rate"].as_f64(), Some(input(&s, rate)), "{file}");
            assert_eq!(trace["rate_input"], rate, "{file}");
        }
        assert!(near(
            line(c, "paint_anodes_misc"),
            input(&s, "paint_anodes_misc")
        ));
        // The total is the sum of the parts: the barge and tug items, the margin and the delivery.
        let money = |v: &Value| v.as_f64().unwrap();
        let sum: f64 = c["barge"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| money(&row["amount"]))
            .sum();
        let rows = c["barge"].as_array().unwrap().len() as f64;
        assert!((sum - money(&c["barge_subtotal"])).abs() <= 0.5 * rows);
        let total = money(&c["barge_subtotal"])
            + money(&c["tug_subtotal"])
            + money(&c["yard_margin"])
            + money(&c["delivery"]);
        assert!((total - money(&c["unit_total"])).abs() <= 2.0, "{file}");
    }
}

#[test]
fn the_quantities_come_from_the_design() {
    for file in DRY {
        let r = results(&open(file));
        let c = one_barge(&r);
        let m = &c["masses"];
        let g = |k: &str| m[k].as_f64().unwrap();
        // A pushed barge has no stern block: its hull steel and outfit are its lightship.
        let lightship = r["results"]["lightship_t"].as_f64().unwrap();
        assert!(
            (g("hull_steel_t") + g("outfit_t") - lightship).abs() < 1e-9 * lightship,
            "{file}"
        );
        // The hatch opening is the hold's top width along the cargo zone.
        let geo = &r["geometry"];
        let opening = geo["hold_top_width_m"].as_f64().unwrap()
            * geo["cargo_zone_length_m"].as_f64().unwrap();
        assert!((g("hatch_cover_area_m2") - opening).abs() < 1e-9, "{file}");
        assert_eq!(
            r["cost_masses"]["dry_bulk"]["hatch_opening_area_m2"].as_f64(),
            Some(g("hatch_cover_area_m2"))
        );
        // The hold surface is more than the floor and the two sides at the hold height.
        let floor = geo["hold_bottom_width_m"].as_f64().unwrap()
            * geo["cargo_zone_length_m"].as_f64().unwrap();
        let sides = 2.0
            * geo["hold_height_m"].as_f64().unwrap()
            * geo["cargo_zone_length_m"].as_f64().unwrap();
        assert!(g("hold_surface_m2") > floor + sides, "{file}");
        // Issue #1105, part 2: a pusher the Option includes is priced from its own design; with no
        // pusher in the results, the tug keeps the core's default.
        let list = if r["formation"]["tug"].is_object() {
            "from_design"
        } else {
            "core_default"
        };
        assert!(listed(c, list, "tug_hull_steel_t"), "{file}: {list}");
    }
}

#[test]
fn an_open_hold_prices_no_hatch_covers() {
    let mut s = open("dry_bulk_box_hold");
    set(&mut s, "hatch_cover_rate", json!(500.0));
    assert!(line(&results(&s)["cost"], "hatch_covers") > 0.0);
    set(&mut s, "hold_covering", json!("open"));
    let r = results(&s);
    assert_eq!(line(&r["cost"], "hatch_covers"), 0.0);
    assert_eq!(
        r["cost"]["masses"]["hatch_cover_area_m2"].as_f64(),
        Some(0.0)
    );
}

#[test]
fn editing_one_hold_rate_moves_its_line_and_nothing_hashed() {
    for (item, name, _) in LINES {
        let mut s = open("dry_bulk_sloped_hopper");
        set(&mut s, name, json!(1000.0));
        let before = results(&s);
        set(&mut s, name, json!(2000.0));
        let after = results(&s);
        assert!(
            (line(&after["cost"], item) - 2.0 * line(&before["cost"], item)).abs() <= 1.0,
            "{name} doubles {item}"
        );
        let others = LINES.iter().filter(|(i, _, _)| *i != item);
        for (other, _, _) in others {
            assert_eq!(
                line(&before["cost"], other),
                line(&after["cost"], other),
                "{name} leaves {other}"
            );
        }
        assert_eq!(results_hash(&before), results_hash(&after), "{name}");
    }
}

#[test]
fn the_run_says_which_rates_are_placeholders() {
    let mut s = open("dry_bulk_covered_hold_convoy");
    let r = results(&s);
    let bases = one_barge(&r)["rate_bases"].as_array().unwrap().clone();
    let read: Vec<&str> = bases
        .iter()
        .map(|b| b["rate_input"].as_str().unwrap())
        .collect();
    for name in RATES.iter().chain(&[
        "hull_steel_rate",
        "paint_anodes_misc",
        "yard_margin_fraction",
        "delivery_lump",
    ]) {
        assert!(read.contains(name), "{name} in {read:?}");
    }
    // Every rate the budget reads has a basis: here every one is the Defaults Profile's, so every one
    // is a PLACEHOLDER with its open question.
    for b in &bases {
        assert_eq!(b["status"], "PLACEHOLDER", "{b}");
        let basis = b["basis"].as_str().unwrap();
        assert!(basis.starts_with("PLACEHOLDER"), "{basis}");
        assert!(basis.contains("Open question:"), "{basis}");
    }
    // A typed rate is the user's.
    set(&mut s, "hatch_cover_rate", json!(400.0));
    let r = results(&s);
    let typed = one_barge(&r)["rate_bases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["rate_input"] == "hatch_cover_rate")
        .unwrap()
        .clone();
    assert_eq!(typed["status"], "user rate");
}

#[test]
fn a_convoy_budget_is_every_barge_and_one_pusher() {
    let r = results(&open("dry_bulk_covered_hold_convoy"));
    let c = &r["cost"];
    assert_eq!(c["barges"], 2);
    for (item, _, _) in LINES {
        assert!(
            (line(c, item) - 2.0 * line(&c["one_barge"], item)).abs() <= 1.0,
            "{item}"
        );
    }
    assert_eq!(c["tug"], c["one_barge"]["tug"]);
    assert!(!c["tug"].as_array().unwrap().is_empty(), "a pusher");
}

#[test]
fn the_dry_bulk_budget_and_its_quantities_are_not_in_the_results_hash() {
    assert!(UNHASHED_KEYS.contains(&"cost") && UNHASHED_KEYS.contains(&"cost_masses"));
    let r = results(&open("dry_bulk_box_hold"));
    let mut other = r.clone();
    other["cost"] = json!(null);
    other["cost_masses"] = json!(null);
    assert_eq!(results_hash(&r), results_hash(&other));
}

/// A tug line of one budget.
fn tug_line(cost: &Value, item: &str) -> f64 {
    cost["tug"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["item"] == item)
        .unwrap_or_else(|| panic!("no tug `{item}` line"))["amount"]
        .as_f64()
        .unwrap()
}

fn listed(cost: &Value, list: &str, name: &str) -> bool {
    cost[list].as_array().unwrap().iter().any(|n| n == name)
}

#[test]
fn the_pusher_is_priced_on_its_own_installed_power_and_steel() {
    // Issue #1105, part 2: the test case's twin-screw pusher of 1,056 kW installed.
    let s = open("dry_bulk_covered_hold_convoy");
    let r = results(&s);
    let c = one_barge(&r);
    let m = &c["masses"];
    assert_eq!(m["propulsion_kw"], 1056.0);
    assert_eq!(
        m["propulsion_kw"],
        r["formation"]["tug"]["installed_power_kw"]
    );
    // The propulsion line is the installed power times the rate.
    assert!(near(
        tug_line(c, "propulsion"),
        1056.0 * input(&s, "propulsion_rate_per_kw")
    ));
    // The hull steel is 0.15 x L x B x D of the Formation's pusher, at the hull steel rate while the
    // tug hull steel rate is none.
    let t = &r["formation"]["tug"];
    let lbd = t["length_m"].as_f64().unwrap()
        * t["beam_m"].as_f64().unwrap()
        * t["depth_m"].as_f64().unwrap();
    let steel = m["tug_hull_steel_t"].as_f64().unwrap();
    assert!((steel - 0.15 * lbd).abs() < 1e-9, "{steel}");
    assert_ne!(steel, 115.0, "not the core's default");
    assert!(near(
        tug_line(c, "hull_steel"),
        steel * input(&s, "hull_steel_rate")
    ));
    assert_eq!(c["tug_steel"]["mass_t"], m["tug_hull_steel_t"]);
    assert_eq!(c["tug_steel"]["status"], "cited");
    assert!(c["tug_steel"]["source"].as_str().unwrap().contains("p. 57"));
    assert_eq!(c["tug_steel"]["depth_status"], "PLACEHOLDER");
    assert!(
        c["tug_steel"]["depth_basis"]
            .as_str()
            .unwrap()
            .contains("Open question:")
    );
    // A diesel-mechanical pusher has no battery to price.
    assert_eq!(m["battery_kwh"], 0.0);
    assert_eq!(tug_line(c, "battery"), 0.0);
    for name in ["propulsion_kw", "tug_hull_steel_t", "battery_kwh"] {
        assert!(listed(c, "from_design", name), "{name}");
        assert!(!listed(c, "core_default", name), "{name}");
    }
    // The depth the steel reads is an estimate: a warning says so. 3.0 m is within the figure's range.
    let check = |name: &str| {
        c["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|k| k["name"] == name)
            .unwrap_or_else(|| panic!("no check {name}"))
            .clone()
    };
    assert_eq!(check("pusher_depth_is_estimate")["ok"], false);
    assert_eq!(check("pusher_depth_is_estimate")["severity"], "warning");
    assert_eq!(check("pusher_steel_depth_in_range")["ok"], true);
    // Each tug line reconciles to its quantity times its rate.
    for row in c["tug_items"].as_array().unwrap() {
        let item = row["item"].as_str().unwrap();
        let want = row["quantity"].as_f64().unwrap() * row["rate"].as_f64().unwrap();
        assert!(near(tug_line(c, item), want), "{item}");
    }
}

#[test]
fn the_pusher_steel_follows_the_pusher_length() {
    let mut s = open("dry_bulk_covered_hold_convoy");
    let before = results(&s);
    let l = before["formation"]["tug"]["length_m"].as_f64().unwrap();
    set(&mut s, "tug_length_m", json!(l + 4.0));
    let after = results(&s);
    let steel = |r: &Value| one_barge(r)["masses"]["tug_hull_steel_t"].as_f64().unwrap();
    assert!(steel(&after) > steel(&before));
    assert!((steel(&after) / steel(&before) - (l + 4.0) / l).abs() < 1e-9);
    assert!(tug_line(one_barge(&after), "hull_steel") > tug_line(one_barge(&before), "hull_steel"));
}

#[test]
fn the_tug_hull_steel_rate_prices_the_pusher_steel_only() {
    let mut s = open("dry_bulk_covered_hold_convoy");
    let before = results(&s);
    set(&mut s, "tug_hull_steel_rate", json!(4000.0));
    let after = results(&s);
    let (b, a) = (one_barge(&before), one_barge(&after));
    let steel = a["masses"]["tug_hull_steel_t"].as_f64().unwrap();
    assert!(near(tug_line(a, "hull_steel"), steel * 4000.0));
    assert_eq!(
        a["barge"], b["barge"],
        "the barge's hull steel keeps its rate"
    );
    let row = a["rate_bases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["rate_input"] == "tug_hull_steel_rate")
        .unwrap()
        .clone();
    assert_eq!(
        (row["status"].clone(), row["rate"].clone()),
        (json!("user rate"), json!(4000.0))
    );
    assert_eq!(results_hash(&after), results_hash(&before));
}

#[test]
fn a_battery_pusher_prices_its_own_battery_energy() {
    let mut s = open("dry_bulk_covered_hold_convoy");
    set(&mut s, "tug_power_source", json!("battery_electric"));
    // With no energy typed, the core's default stays and is listed as such.
    let r = results(&s);
    let c = one_barge(&r);
    assert!(listed(c, "core_default", "battery_kwh"));
    set(&mut s, "tug_battery_energy_kwh", json!(2000.0));
    let r = results(&s);
    let c = one_barge(&r);
    assert_eq!(c["masses"]["battery_kwh"], 2000.0);
    assert!(listed(c, "from_design", "battery_kwh"));
    assert!(near(
        tug_line(c, "battery"),
        2000.0 * input(&s, "battery_rate_per_kwh")
    ));
}

#[test]
fn a_pusher_deeper_than_the_steel_figure_warns_and_is_still_priced() {
    // The depth is the draught + 1.0 m: a 3.0 m draught gives 4.0 m, deeper than 3.7 m.
    let mut s = open("dry_bulk_covered_hold_convoy");
    set(&mut s, "tug_draught_m", json!(3.0));
    let r = results(&s);
    let c = one_barge(&r);
    assert_eq!(r["formation"]["tug"]["depth_m"], 4.0);
    let check = c["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|k| k["name"] == "pusher_steel_depth_in_range")
        .unwrap()
        .clone();
    assert_eq!(
        (check["ok"].clone(), check["severity"].clone()),
        (json!(false), json!("warning"))
    );
    assert!(c["unit_total"].as_f64().unwrap() > 0.0);
}
