//! Seam: the cited cost rates of a dry-bulk barge and its pusher, shipped as an example Defaults
//! Profile (issue #1105, part 2). `examples/dry-bulk-cost-rates.profile.json` is the built-in profile
//! with the rates of `docs/research/dry-bulk-cost-rates.yaml`: each value and its basis come from the
//! YAML, and a PLACEHOLDER stays a PLACEHOLDER. Every other entry is the built-in one, so the file is
//! written from the two and never edited by hand. The built-in profile keeps its own rates, so a gas or
//! tank barge budget does not move.
//!
//! To write the file again after the built-in profile or the YAML changes:
//! `OVD_WRITE_EXAMPLE=1 cargo test -p ovd-format --test dry_bulk_rates_profile`.
//!
//! Label: property. Every test states a rule (the file is the YAML over the built-in profile, a line is
//! its quantity times the cited rate). No number here is a printed result.

use ovd_format::{DesignSession, Profile, RunOutcome};
use serde_json::{Value, json};
use std::path::PathBuf;

/// Each rate of the example: (input, YAML key, read the YAML's `per_m2` value). OVD prices hatch covers
/// per m2 of hatch opening, so the hatch cover rate is the YAML's per-m2 figure, not its per-t one.
const RATES: [(&str, &str, bool); 10] = [
    ("hull_steel_rate", "hull_steel_rate", false),
    ("hatch_cover_rate", "hatch_cover_rate", true),
    ("hold_coating_rate", "hold_coating_rate", false),
    ("bulk_outfit_rate", "bulk_outfit_rate", false),
    ("tug_hull_steel_rate", "tug_hull_steel_rate", false),
    ("propulsion_rate_per_kw", "propulsion_rate_per_kw", false),
    ("wheelhouse_accom_lump", "wheelhouse_accom_lump", false),
    ("tug_outfitting_lump", "tug_outfitting_lump", false),
    ("yard_margin_fraction", "yard_margin_fraction", false),
    ("delivery_lump", "delivery_lump", false),
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn example_path() -> PathBuf {
    root().join("examples/dry-bulk-cost-rates.profile.json")
}

/// One entry of the YAML: its fields, and the fields of its `per_m2` block.
#[derive(Default)]
struct Entry {
    fields: Vec<(String, String)>,
    per_m2: Vec<(String, String)>,
}

impl Entry {
    fn get(&self, per_m2: bool, key: &str) -> &str {
        let list = if per_m2 { &self.per_m2 } else { &self.fields };
        list.iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
            .unwrap_or_else(|| panic!("no `{key}`"))
    }
}

/// The YAML of the research note: top-level keys, two-space fields, and a four-space `per_m2` block.
/// A quoted value loses its quotes.
fn yaml() -> Vec<(String, Entry)> {
    let path = root().join("docs/research/dry-bulk-cost-rates.yaml");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut out: Vec<(String, Entry)> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let (key, value) = line.trim().split_once(':').unwrap();
        let value = value.trim().trim_matches('"').to_string();
        match indent {
            0 => out.push((key.to_string(), Entry::default())),
            2 if key != "per_m2" => out.last_mut().unwrap().1.fields.push((key.into(), value)),
            2 => {}
            4 => out.last_mut().unwrap().1.per_m2.push((key.into(), value)),
            _ => panic!("unexpected indent: {line}"),
        }
    }
    out
}

/// The example profile: the built-in one, with each rate's value and basis from the YAML, the currency
/// and the price base date of the YAML.
fn expected() -> String {
    let yaml = yaml();
    let mut p: Value = serde_json::from_str(Profile::built_in_text()).unwrap();
    p["name"] = json!("dry-bulk-cost-rates");
    p["about"] = json!(
        "Example Defaults Profile (issue #1105): the built-in profile with the cited 2025 USD cost rates \
         of a dry-bulk barge and its pusher, from docs/research/dry-bulk-cost-rates.yaml (sources and \
         arithmetic in docs/research/dry-bulk-cost-rates.md). Concept estimates only: replace them with \
         yard quotes. A PLACEHOLDER rate has no source and asks its open question. Every other entry is \
         the built-in profile's. Written by crates/ovd-format/tests/dry_bulk_rates_profile.rs: do not edit."
    );
    let mut date = None;
    for (input, key, per_m2) in RATES {
        let entry = &yaml.iter().find(|(k, _)| k == key).unwrap().1;
        let value: f64 = entry.get(per_m2, "value").parse().unwrap();
        let basis = format!(
            "{}. Unit: {}. 2025 prices; the note is docs/research/dry-bulk-cost-rates.md",
            entry.get(per_m2, "basis"),
            entry.get(per_m2, "unit")
        );
        assert_eq!(
            entry.get(false, "currency") != "none",
            input != "yard_margin_fraction"
        );
        date = Some(entry.get(false, "price_date").to_string());
        let e = &mut p["inputs"][input];
        e["default"] = json!(value);
        e["basis"] = json!(basis);
    }
    p["inputs"]["currency"]["default"] = json!("USD");
    p["inputs"]["price_base_date"]["default"] = json!(date.unwrap());
    p["inputs"]["price_base_date"]["basis"] = json!(
        "The date the rates are priced at: YYYY, YYYY-MM or YYYY-MM-DD. 2025: the price year of the \
         cited rates (docs/research/dry-bulk-cost-rates.yaml, price_date)"
    );
    serde_json::to_string_pretty(&p).unwrap() + "\n"
}

#[test]
fn the_example_profile_is_the_built_in_one_with_the_cited_rates_of_the_yaml() {
    let want = expected();
    if std::env::var_os("OVD_WRITE_EXAMPLE").is_some() {
        std::fs::write(example_path(), &want).unwrap();
    }
    let have = std::fs::read_to_string(example_path()).unwrap();
    assert!(
        have == want,
        "examples/dry-bulk-cost-rates.profile.json is not the built-in profile with the YAML's rates; \
         run `OVD_WRITE_EXAMPLE=1 cargo test -p ovd-format --test dry_bulk_rates_profile`"
    );
    Profile::from_json(&have).expect("the example profile loads");
}

#[test]
fn every_example_rate_is_cited_or_a_placeholder_with_its_open_question() {
    let p: Value = serde_json::from_str(&expected()).unwrap();
    for (input, _, _) in RATES {
        let basis = p["inputs"][input]["basis"].as_str().unwrap();
        assert!(
            basis.starts_with("cited:") || basis.starts_with("PLACEHOLDER:"),
            "{input}: {basis}"
        );
        if basis.starts_with("PLACEHOLDER:") {
            assert!(basis.contains('?'), "{input}: no open question: {basis}");
        }
    }
    // No yard quote is known for the delivery: it stays a PLACEHOLDER.
    let delivery = p["inputs"]["delivery_lump"]["basis"].as_str().unwrap();
    assert!(delivery.starts_with("PLACEHOLDER:"), "{delivery}");
}

#[test]
fn the_built_in_profile_keeps_its_rates() {
    // A gas or tank barge budget reads the built-in rates, so they do not move with the example.
    let p: Value = serde_json::from_str(Profile::built_in_text()).unwrap();
    for (input, _, _) in RATES {
        let basis = p["inputs"][input]["basis"].as_str().unwrap();
        assert!(!basis.starts_with("cited:"), "{input}: {basis}");
    }
    assert_eq!(p["inputs"]["tug_hull_steel_rate"]["default"], Value::Null);
}

/// The fixture of the generic test case with every rate of the example left out, as a user does before
/// `ovd fill --as-new --profile examples/dry-bulk-cost-rates.profile.json`.
fn without_rates(text: &str) -> String {
    let mut v: Value = serde_json::from_str(text).unwrap();
    for option in v["options"].as_array_mut().unwrap() {
        let inputs = option["inputs"].as_object_mut().unwrap();
        for (input, _, _) in RATES {
            inputs.remove(input);
        }
        inputs.remove("currency");
        inputs.remove("price_base_date");
    }
    v.to_string()
}

#[test]
fn a_design_filled_from_the_example_profile_prices_the_cited_rates() {
    let path = format!(
        "{}/tests/fixtures/dry_bulk_covered_hold_convoy.vdesign",
        env!("CARGO_MANIFEST_DIR")
    );
    let profile = Profile::from_json(&std::fs::read_to_string(example_path()).unwrap()).unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    let filled = ovd_format::vdesign::fill_as_new(&without_rates(&text), &profile);
    let design = filled.design.expect("the fill has no hard error");
    let s = DesignSession::open(&design.to_text(), profile).unwrap().0;
    let r = match s.evaluate().options[0].outcome.as_ref() {
        Some(RunOutcome::Results { results, .. }) => results.clone(),
        other => panic!("{other:?}"),
    };
    let c = &r["cost"]["one_barge"];
    let p: Value = serde_json::from_str(&expected()).unwrap();
    let rate = |input: &str| p["inputs"][input]["default"].as_f64().unwrap();
    let amount = |side: &str, item: &str| {
        c[side]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["item"] == item)
            .unwrap()["amount"]
            .as_f64()
            .unwrap()
    };
    let m = &c["masses"];
    let near = |a: f64, b: f64| (a - b).abs() <= 0.5 + 1e-9 * b.abs();
    let cases = [
        (
            "barge",
            "hull_steel",
            m["hull_steel_t"].as_f64().unwrap() * rate("hull_steel_rate"),
        ),
        (
            "barge",
            "hatch_covers",
            m["hatch_cover_area_m2"].as_f64().unwrap() * rate("hatch_cover_rate"),
        ),
        (
            "barge",
            "hold_coating",
            m["hold_surface_m2"].as_f64().unwrap() * rate("hold_coating_rate"),
        ),
        (
            "barge",
            "bulk_outfit",
            m["outfit_t"].as_f64().unwrap() * rate("bulk_outfit_rate"),
        ),
        (
            "tug",
            "hull_steel",
            m["tug_hull_steel_t"].as_f64().unwrap() * rate("tug_hull_steel_rate"),
        ),
        (
            "tug",
            "propulsion",
            m["propulsion_kw"].as_f64().unwrap() * rate("propulsion_rate_per_kw"),
        ),
        (
            "tug",
            "wheelhouse_accommodation",
            rate("wheelhouse_accom_lump"),
        ),
        ("tug", "outfitting", rate("tug_outfitting_lump")),
    ];
    for (side, item, want) in cases {
        assert!(
            near(amount(side, item), want),
            "{side} {item}: {} vs {want}",
            amount(side, item)
        );
    }
    assert_eq!(c["price_base_date"], "2025");
    // A rate from the example is a default. Where its value is not the built-in one, the budget says it
    // is another profile's; where the two agree (the budget cannot see which profile filled it), it
    // keeps the built-in PLACEHOLDER: it never claims a source it cannot see.
    let built_in: Value = serde_json::from_str(Profile::built_in_text()).unwrap();
    for b in c["rate_bases"].as_array().unwrap() {
        let name = b["rate_input"].as_str().unwrap();
        if !RATES.iter().any(|(input, _, _)| *input == name) {
            continue;
        }
        let same = p["inputs"][name]["default"] == built_in["inputs"][name]["default"];
        let want = if same { "PLACEHOLDER" } else { "profile rate" };
        assert_eq!(b["status"], want, "{b}");
    }
}
