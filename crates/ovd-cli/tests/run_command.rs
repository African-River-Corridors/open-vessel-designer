//! Seam 2: `ovd run`, end to end through the real binary: the summary, `--json`, the results hash
//! and its warning, and the convoy message (issue #25).
//! Label: snapshot
//! The pinned numbers are what the code printed: the original Python, then each re-pinning named at its value.

use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn ovd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ovd"))
        .args(args)
        .output()
        .expect("ovd runs")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn temp_dir(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ovd-run-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn p(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn write_json(path: &Path, value: &Value) {
    std::fs::write(path, serde_json::to_string_pretty(value).unwrap()).unwrap();
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// A starter Design written by `ovd new`.
fn starter(dir: &Path) -> PathBuf {
    let file = dir.join("starter.vdesign");
    let out = ovd(&[
        "new",
        "--service-area",
        "river-only",
        "--draught-limit",
        "12",
        "--air-draft-limit",
        "40",
        p(&file),
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    file
}

/// Write a Design with one Option, `ovd fill` the left-out inputs in, and return the filled file.
fn filled(dir: &Path, name: &str, inputs: Value) -> PathBuf {
    let raw = dir.join(format!("{name}-raw.vdesign"));
    write_json(
        &raw,
        &json!({
            "format": "vdesign",
            "format_version": 2,
            "engine_version": "0.1.0",
            "options": [{ "name": "Option 1", "inputs": inputs }]
        }),
    );
    let out = dir.join(format!("{name}.vdesign"));
    let r = ovd(&[
        "fill",
        "--service-area",
        "river-only",
        "--draught-limit",
        "12",
        "--air-draft-limit",
        "40",
        p(&raw),
        p(&out),
    ]);
    assert!(r.status.success(), "{}", stderr(&r));
    out
}

#[test]
fn the_summary_names_the_option_and_its_main_numbers() {
    let dir = temp_dir("summary");
    let out = ovd(&["run", p(&starter(&dir))]);
    assert!(out.status.success(), "{}", stderr(&out));
    let text = stdout(&out);
    for needle in [
        "Option 'Option 1': Bauxite",
        "Cargo: ",
        "Lightship",
        "Draught",
        "Checks: all",
        "Results hash",
        "(matches the file)",
    ] {
        assert!(text.contains(needle), "missing {needle:?} in:\n{text}");
    }
    assert!(!text.trim_start().starts_with('{'), "summary is not JSON");
}

#[test]
fn the_summary_keeps_the_case_of_the_vessel_label() {
    // Issue #142. The Python label (frozen at ce96e66, ovd.simulate) is
    // "Box-hold dry bulk barge"; the summary used to lower-case it.
    let dir = temp_dir("label-case");
    let out = ovd(&["run", p(&starter(&dir))]);
    let v: Value = serde_json::from_str(&stdout(&ovd(&[
        "run",
        "--json",
        p(&dir.join("starter.vdesign")),
    ])))
    .unwrap();
    let label = v["options"][0]["results"]["vessel"].as_str().unwrap();
    assert!(label.chars().next().unwrap().is_uppercase(), "{label}");
    assert!(
        stdout(&out).contains(&format!(" in a {label} (")),
        "{}",
        stdout(&out)
    );
}

#[test]
fn running_the_same_file_twice_gives_the_same_hash() {
    let dir = temp_dir("twice");
    let file = starter(&dir);
    let a = ovd(&["run", "--json", p(&file)]);
    let b = ovd(&["run", "--json", p(&file)]);
    assert!(a.status.success() && b.status.success());
    assert_eq!(stdout(&a), stdout(&b));
    let first: Value = serde_json::from_str(&stdout(&a)).unwrap();
    let hash = first["options"][0]["results_hash"].as_str().unwrap();
    assert_eq!(hash.len(), 64);
    assert!(
        hash.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
    // The hash `ovd new` saved is the one run computes.
    assert_eq!(read_json(&file)["options"][0]["results_hash"], hash);
    assert_eq!(first["options"][0]["hash_status"], "matches");
}

#[test]
fn run_does_not_change_the_file() {
    let dir = temp_dir("readonly");
    let file = starter(&dir);
    let before = std::fs::read_to_string(&file).unwrap();
    assert!(ovd(&["run", p(&file)]).status.success());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
}

#[test]
fn a_tampered_stored_hash_warns_that_results_differ_from_the_saved_hash() {
    let dir = temp_dir("tamper");
    let file = starter(&dir);
    let mut design = read_json(&file);
    design["engine_version"] = json!("0.0.7");
    design["options"][0]["results_hash"] = json!("00".repeat(32));
    write_json(&file, &design);
    let out = ovd(&["run", p(&file)]);
    assert!(out.status.success(), "{}", stderr(&out));
    let err = stderr(&out);
    assert!(
        err.contains(
            "results differ from the hash saved in the file (saved with engine version 0.0.7"
        ),
        "{err}"
    );
    assert!(
        stdout(&out).contains("DIFFERS from the file"),
        "{}",
        stdout(&out)
    );
    // The results themselves are still printed.
    assert!(stdout(&out).contains("Cargo: "));
    let json_out = ovd(&["run", "--json", p(&file)]);
    let v: Value = serde_json::from_str(&stdout(&json_out)).unwrap();
    assert_eq!(v["options"][0]["hash_status"], "differs");
    assert!(stderr(&json_out).contains("results differ from the hash saved in the file"));
}

#[test]
fn an_edited_input_with_the_old_hash_warns_too() {
    let dir = temp_dir("edited");
    let file = starter(&dir);
    let mut design = read_json(&file);
    design["options"][0]["inputs"]["beam_m"]["value"] = json!(11.0);
    write_json(&file, &design);
    let out = ovd(&["run", p(&file)]);
    assert!(
        stderr(&out).contains("results differ from the hash saved in the file"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn a_file_with_no_stored_hash_runs_and_says_so() {
    let dir = temp_dir("nohash");
    let file = starter(&dir);
    let mut design = read_json(&file);
    design["options"][0]
        .as_object_mut()
        .unwrap()
        .remove("results_hash");
    write_json(&file, &design);
    let out = ovd(&["run", p(&file)]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("none saved in the file"));
    assert!(!stderr(&out).contains("results differ"));
}

/// The starter Design with its one Option turned into a pushed convoy, hash removed.
fn convoy_design(dir: &Path) -> (PathBuf, Value) {
    let file = starter(dir);
    let mut design = read_json(&file);
    design["options"][0]["inputs"]["formation"] = json!({ "value": { "kind": "pushed_convoy", "abreast": 2, "in_line": 2 }, "source": "typed" });
    design["options"][0]
        .as_object_mut()
        .unwrap()
        .remove("results_hash");
    write_json(&file, &design);
    (file, design)
}

#[test]
fn a_convoy_prints_its_totals_and_its_barge() {
    // Issue #358: a pushed convoy has results: the totals of every barge, then one barge's numbers.
    let dir = temp_dir("convoy");
    let (file, _) = convoy_design(&dir);
    let out = ovd(&["run", p(&file)]);
    assert!(out.status.success(), "{}", stderr(&out));
    let text = stdout(&out);
    assert!(
        text.contains("Convoy: 2 abreast x 2 in line = 4 barges"),
        "{text}"
    );
    assert!(!text.contains("not yet available"), "{text}");
    assert!(text.contains("Results hash"), "{text}");
    let j = ovd(&["run", "--json", p(&file)]);
    assert!(j.status.success());
    let v: Value = serde_json::from_str(&stdout(&j)).unwrap();
    assert_eq!(v["options"][0]["status"], "results");
    let c = &v["options"][0]["results"]["convoy"];
    assert_eq!(c["barges"], 4);
    assert_eq!(
        c["totals"]["cargo_t"].as_f64().unwrap(),
        4.0 * c["barge"]["cargo_t"].as_f64().unwrap()
    );
}

#[test]
fn json_tells_a_barge_and_a_convoy_apart() {
    let dir = temp_dir("status");
    let file = starter(&dir);
    let mut design = read_json(&file);
    let mut convoy = design["options"][0].clone();
    convoy["name"] = json!("Convoy");
    convoy["inputs"]["formation"] = json!({ "value": { "kind": "pushed_convoy", "abreast": 2, "in_line": 1 }, "source": "typed" });
    convoy.as_object_mut().unwrap().remove("results_hash");
    design["options"].as_array_mut().unwrap().push(convoy);
    write_json(&file, &design);
    let v: Value = serde_json::from_str(&stdout(&ovd(&["run", "--json", p(&file)]))).unwrap();
    assert_eq!(v["options"][0]["status"], "results");
    assert_eq!(v["options"][1]["status"], "results");
    assert!(v["options"][0]["results"].get("convoy").is_none());
    assert_eq!(v["options"][1]["results"]["convoy"]["barges"], 2);
}

#[test]
fn a_hash_stored_on_a_convoy_option_is_checked() {
    let dir = temp_dir("convoy-hash");
    let (file, mut design) = convoy_design(&dir);
    design["options"][0]["results_hash"] = json!("ab".repeat(32));
    write_json(&file, &design);
    let out = ovd(&["run", p(&file)]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("results differ from the hash saved in the file"),
        "{}",
        stderr(&out)
    );
    let v: Value = serde_json::from_str(&stdout(&ovd(&["run", "--json", p(&file)]))).unwrap();
    assert_eq!(v["options"][0]["hash_status"], "differs");
}

#[test]
fn a_file_with_a_hard_error_is_not_run() {
    let dir = temp_dir("invalid");
    let file = starter(&dir);
    let mut design = read_json(&file);
    design["options"][0]["inputs"]["beam_m"]["value"] = json!(-3.0);
    write_json(&file, &design);
    let out = ovd(&["run", p(&file)]);
    assert!(!out.status.success());
    assert!(stdout(&out).is_empty(), "{}", stdout(&out));
    assert!(stderr(&out).contains("error:"), "{}", stderr(&out));
}

#[test]
fn a_missing_file_fails_without_a_panic() {
    let out = ovd(&["run", "/no/such/file.vdesign"]);
    assert!(!out.status.success());
    assert!(stderr(&out).contains("cannot read"), "{}", stderr(&out));
}

#[test]
fn run_needs_exactly_one_file() {
    assert_eq!(ovd(&["run"]).status.code(), Some(2));
    assert_eq!(ovd(&["run", "a", "b"]).status.code(), Some(2));
}

/// What `simulate` answers for these params, through the library's own entry point.
fn simulate_answer(params: Value) -> Value {
    let case = json!({ "fn": "simulate", "args": { "params": params } });
    ovd_format::eval("simulate", &case).expect("simulate runs")["ok"].clone()
}

/// `a` and `b` are equal, numbers within 1e-9 (relative and absolute).
fn assert_close(a: f64, b: f64, what: &str) {
    assert!(
        (a - b).abs() <= 1e-9_f64.max(1e-9 * b.abs()),
        "{what}: {a} vs {b}"
    );
}

#[test]
fn json_results_are_what_simulate_answers_for_a_pushed_barge() {
    let dir = temp_dir("simulate-box");
    // A calibration-style box barge: 76.5 x 11.4 x 3.5 m, Cb 0.928, lightship factor 0.1093.
    let file = filled(
        &dir,
        "box",
        json!({
            "cargo": "bauxite",
            "hull_form": "raked_box",
            "formation": { "kind": "pushed_barge" },
            "length_overall_m": 76.5,
            "beam_m": 11.4,
            "moulded_depth_m": 3.5,
            "cargo_containment": "box_hold",
            "block_coefficient": 0.928,
            "lightship_factor_t_per_m3": 0.1093,
            "min_freeboard_m": 0.3
        }),
    );
    let out = ovd(&["run", "--json", p(&file)]);
    assert!(out.status.success(), "{}", stderr(&out));
    let v: Value = serde_json::from_str(&stdout(&out)).unwrap();
    // `run` adds the capital budget (`cost`; for dry bulk since issue #1105) to what `simulate` answers;
    // the rest is the same.
    let mut results = v["options"][0]["results"].clone();
    assert!(results["cost"].is_object());
    results.as_object_mut().unwrap().remove("cost");
    // And the Rule Trace (issue #269), outside the results hash.
    assert!(results["rule_trace"].is_object());
    results.as_object_mut().unwrap().remove("rule_trace");
    // And the calibration label (issue #434), outside the results hash.
    assert!(results["calibration"].is_object());
    results.as_object_mut().unwrap().remove("calibration");
    // And the gross tonnage (issue #777), outside the results hash.
    assert!(results["gross_tonnage"].is_object());
    results.as_object_mut().unwrap().remove("gross_tonnage");
    let results = &results;
    let expected = simulate_answer(json!({
        "vessel": "box_barge", "cargo": "bauxite", "loa_m": 76.5, "beam_m": 11.4, "depth_m": 3.5,
        "cb": 0.928, "lightship_k_t_per_m3": 0.1093, "freeboard_min_m": 0.3,
        "self_propelled": false, "eta_d": 0.45, "speed_max_kn": 10.0, "service_area": "river-only",
        "draught_limit_m": 12.0, "air_draft_limit_m": 40.0
    }));
    assert_eq!(results, &expected);
    // Pinned values from the original Python.
    let r = &results["results"];
    // Re-pinned (#448); was 2256.166305. The hull's sections give the volume, so the stored
    // block coefficient 0.928 no longer reduces it (the file gets one warning for it).
    assert_close(
        r["cargo_t"].as_f64().unwrap(),
        2346.1989450000005,
        "cargo_t",
    );
    assert_close(
        r["lightship_t"].as_f64().unwrap(),
        333.62185500000004,
        "lightship_t",
    );
    assert_close(r["draught_m"].as_f64().unwrap(), 3.2, "draught_m");
}

#[test]
fn json_results_are_what_simulate_answers_for_a_self_propelled_gas_hull() {
    let dir = temp_dir("simulate-gas");
    // A 90 x 14.8 x 6.5 m motor gas barge, the CN II benchmark.
    let file = filled(
        &dir,
        "gas",
        json!({
            "cargo": "LPG_propane",
            "hull_form": "raked_box",
            "formation": { "kind": "self_propelled" },
            "length_overall_m": 90.0,
            "beam_m": 14.8,
            "moulded_depth_m": 6.5,
            "cargo_containment": "type_c_tanks",
            "block_coefficient": 0.85,
            "min_freeboard_m": 0.3,
            "ruleset": "IGC_2G",
            "fill_ratio": 0.95,
            "max_tank_od_m": 16.0,
            "optimise_depth": false,
            "propulsive_efficiency": 0.45,
            "max_speed_kn": 10.0,
            "draught_limit_m": 4.4,
            // Issue #850: this test is about the IGC stack (the explicit `--rule-set` files below); a
            // river-only gas file is read with the ADN stack, tested on its own below.
            "service_area": "coastal-and-river"
        }),
    );
    // The file is a version 2 file, read with the stack of the time, in which every light condition
    // keeps the angle of max GZ. `simulate` has no Rule Sets: the angle of max GZ alone in a light
    // condition with no ballast is a warning (issue #498). The IS Code and IGC Rule Sets of that
    // kind make `run` answer the same.
    let rules = |set: &str| {
        format!(
            "{}/../ovd-format/rules/{set}.json",
            env!("CARGO_MANIFEST_DIR")
        )
    };
    let (is_code, igc) = (rules("is2008-a/2.0.0"), rules("igc-2g/2.0.0"));
    // The stack differs from the one the hash was stored with, so the stored hash is dropped.
    let mut saved: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    saved["options"][0]
        .as_object_mut()
        .unwrap()
        .remove("results_hash");
    write_json(&file, &saved);
    // `--steel-list`: the whole results, as `simulate` answers them (issue #745).
    let out = ovd(&[
        "run",
        "--json",
        "--steel-list",
        "--rule-set",
        &is_code,
        "--rule-set",
        &igc,
        p(&file),
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    let v: Value = serde_json::from_str(&stdout(&out)).unwrap();
    // `run` adds the capital budget (`cost`) to what `simulate` answers; the rest is the same.
    let mut results = v["options"][0]["results"].clone();
    assert!(results["cost"]["unit_total"].is_number());
    assert!(results["cost"]["unit_total"].is_number());
    results.as_object_mut().unwrap().remove("cost");
    // And the Rule Trace (issue #269), outside the results hash.
    assert!(results["rule_trace"].is_object());
    results.as_object_mut().unwrap().remove("rule_trace");
    // And the calibration label (issue #434), outside the results hash.
    assert!(results["calibration"].is_object());
    results.as_object_mut().unwrap().remove("calibration");
    // And the gross tonnage (issue #777), outside the results hash.
    assert!(results["gross_tonnage"].is_object());
    results.as_object_mut().unwrap().remove("gross_tonnage");
    // And the stern arrangement summary (issue #887), outside the results hash: `run` reads it from the
    // run's own inputs and the stern block; the plain `simulate` call does not answer it.
    assert_eq!(results["stern_arrangement"]["style"], "container_block");
    results.as_object_mut().unwrap().remove("stern_arrangement");
    // And whether damage ran (issue #923), outside the results hash: `run` reads the Rule Sets of the file, the
    // plain `simulate` call has none, so only `run` can say `run` and count the cases.
    assert!(results["damage_status"].is_string());
    results.as_object_mut().unwrap().remove("damage_status");
    results.as_object_mut().unwrap().remove("damage_cases");
    // And the tank Spaces table (issue #687), inside the results hash: one row per Type C tank.
    let spaces = results.as_object_mut().unwrap().remove("spaces").unwrap();
    assert!(spaces.as_array().is_some_and(|rows| !rows.is_empty()));
    // `drawing.tank` (issue #292) echoes the tank design values the file held; the plain `simulate`
    // call below is given none of them. The numbers are the same, so compare without it.
    let tank = results["drawing"].as_object_mut().unwrap().remove("tank");
    assert_eq!(tank.unwrap()["material"], "9Ni");
    let results = &results;
    let mut expected = simulate_answer(json!({
        "vessel": "gas_barge", "cargo": "LPG_propane", "loa_m": 90.0, "beam_m": 14.8,
        "depth_m": 6.5, "cb": 0.85, "freeboard_min_m": 0.3, "draught_limit_m": 4.4,
        "self_propelled": true, "ruleset": "IGC_2G", "fill_ratio": 0.95, "max_tank_od_m": 16.0,
        "optimise_depth": false, "eta_d": 0.45, "speed_max_kn": 10.0,
        "aft_end_space_m": 0.6, "fwd_end_space_m": 0.5,
        "opening_setback_basis": "tank_end",
        "service_area": "coastal-and-river",
        "entrance_distance_m": 2.0, "engine_room_vent_inlet_distance_m": 2.0,
        "funnel_outlet_distance_m": 2.0
    }));
    expected["drawing"].as_object_mut().unwrap().remove("tank");
    expected.as_object_mut().unwrap().remove("damage_status");
    expected.as_object_mut().unwrap().remove("damage_cases");
    assert_eq!(results, &expected);
    // Pinned values: the original Python, re-pinned (issue #237) to what the current code prints;
    // were 2058.228164213275 and 1813.9027562650056 under the stepped IGC_2G. `cargo_t` re-pinned
    // again (issue #264, the search keeps only arrangements that pass stability); was
    // 2943.4407266060916, and lightship_t 2038.2392733939087. Re-pinned again (issue #277, the
    // wheelhouse sightline blocks the search); was 2832.6643735601965 and 1893.6869533634328.
    // Re-pinned again (issue #410, the covering above D is in the lightship; the one-wide
    // arrangement fails the light-condition angle of max GZ); was 2021.2487121368047 and
    // 1604.5823133024817. Re-pinned again (issue #498, the angle of max GZ alone in the light
    // condition with no ballast is a warning; the one-wide arrangement is feasible again): was
    // 1405.8516419707348 and 1509.0556682648712; the lightship is what the code prints now (the
    // stern and covering inputs of the issues since #410 moved it from 1604.5823133024817).
    // Re-pinned again (issue #722, the hull steel from the panel model): lightship_t was
    // 1583.438359298561. Re-pinned again (issue #740, the scantlings take the rule length of ABS
    // 3-1-1/3.1): lightship_t was 1569.7907856537108. Re-pinned again (issue #745, the plate model's
    // ordered weight): lightship_t was 1537.517376832394.
    let r = &results["results"];
    assert_close(r["cargo_t"].as_f64().unwrap(), 2077.917858761847, "cargo_t");
    assert_close(
        r["lightship_t"].as_f64().unwrap(),
        // Re-pinned again (spec 0011 D17); was 1506.0673218519578.
        1521.630185591528,
        "lightship_t",
    );
    // Re-pinned (issue #264); was "tank volume" (stepped IGC_2G) and "draught — Draught limit" (issue #237).
    assert_eq!(r["governs"], "tank volume");
    // The summary of a gas Option lists the failed stability checks, if any, by name.
    let s = ovd(&["run", p(&file)]);
    assert!(stdout(&s).contains("Checks: "), "{}", stdout(&s));
}

/// Issue #850: the same hull on a river-only Service Area, on the stack a new river-only gas Option stores
/// (ADN 9.3.1 as the design Rule Set, the two IGC 2.4.1.2 rows beside it, at the highest versions). `run`
/// and `simulate` size the tank alike. The numbers differ from the IGC test above for one cause: the ADN
/// 9.3.1.11.2 (a) floors (a wing of 0.80 m, so at least 1.40 m of clear side gap with the 0.6 m wing gap,
/// and a double bottom of 0.60 m) size the hull, where IGC 2.4.1.2 alone asked for less.
#[test]
fn json_results_are_what_simulate_answers_for_a_river_only_gas_hull_on_the_adn_stack() {
    let dir = temp_dir("simulate-gas-adn");
    let file = filled(
        &dir,
        "gas-adn",
        json!({
            "cargo": "LPG_propane",
            "hull_form": "raked_box",
            "formation": { "kind": "self_propelled" },
            "length_overall_m": 90.0,
            "beam_m": 14.8,
            "moulded_depth_m": 6.5,
            "cargo_containment": "type_c_tanks",
            "block_coefficient": 0.85,
            "min_freeboard_m": 0.3,
            "ruleset": "IGC_2G",
            "fill_ratio": 0.95,
            "max_tank_od_m": 16.0,
            "optimise_depth": false,
            "propulsive_efficiency": 0.45,
            "max_speed_kn": 10.0,
            "draught_limit_m": 4.4,
            "service_area": "river-only"
        }),
    );
    // The file stores the stack a new Option takes, without `es-trin-2025` (its freeboard Rule reads inputs that
    // `simulate` is not given), so it is read as written; a version 2 file with none is read with the older set
    // versions.
    let mut saved: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let option = saved["options"][0].as_object_mut().unwrap();
    option.remove("results_hash");
    let mut stack = ovd_format::trace::default_rule_sets(
        &ovd_format::Profile::built_in(),
        "river-only",
        Some("type_c_tanks"),
    );
    stack
        .as_array_mut()
        .unwrap()
        .retain(|e| e["id"] != "es-trin-2025");
    option["inputs"]["rule_sets"] = json!({ "value": stack, "source": "default" });
    write_json(&file, &saved);
    let out = ovd(&["run", "--json", "--steel-list", p(&file)]);
    assert!(out.status.success(), "{}", stderr(&out));
    let v: Value = serde_json::from_str(&stdout(&out)).unwrap();
    let mut results = v["options"][0]["results"].clone();
    // `stern_arrangement` (issue #887) is a block `run` adds that `simulate` does not answer.
    for key in [
        "cost",
        "rule_trace",
        "calibration",
        "gross_tonnage",
        "spaces",
        "stern_arrangement",
    ] {
        assert!(!results[key].is_null(), "{key}");
        results.as_object_mut().unwrap().remove(key);
    }
    results["drawing"].as_object_mut().unwrap().remove("tank");
    let mut expected = simulate_answer(json!({
        "vessel": "gas_barge", "cargo": "LPG_propane", "loa_m": 90.0, "beam_m": 14.8,
        "depth_m": 6.5, "cb": 0.85, "freeboard_min_m": 0.3, "draught_limit_m": 4.4,
        "self_propelled": true, "ruleset": "IGC_2G", "fill_ratio": 0.95, "max_tank_od_m": 16.0,
        "optimise_depth": false, "eta_d": 0.45, "speed_max_kn": 10.0,
        "aft_end_space_m": 0.6, "fwd_end_space_m": 0.5,
        "opening_setback_basis": "tank_end",
        "service_area": "river-only", "air_draft_limit_m": 40.0,
        "entrance_distance_m": 2.0, "engine_room_vent_inlet_distance_m": 2.0,
        "funnel_outlet_distance_m": 2.0
    }));
    expected["drawing"].as_object_mut().unwrap().remove("tank");
    assert_eq!(results, expected);
    // Pinned (issue #850): what the code prints with the ADN floors; the IGC test above has 2077.917858761847
    // and 1521.630185591528 for the same hull.
    let r = &results["results"];
    assert_close(
        r["cargo_t"].as_f64().unwrap(),
        1815.3019802248543,
        "cargo_t",
    );
    assert_close(
        r["lightship_t"].as_f64().unwrap(),
        1505.4984725541242,
        "lightship_t",
    );
}

#[test]
fn fill_saves_a_hash_for_a_computable_option() {
    let dir = temp_dir("fill-hash");
    let file = filled(
        &dir,
        "f",
        json!({
            "cargo": "bauxite",
            "hull_form": "raked_box",
            "formation": { "kind": "pushed_barge" },
            "length_overall_m": 76.5,
            "beam_m": 11.4,
            "moulded_depth_m": 3.5
        }),
    );
    let design = read_json(&file);
    assert!(design["options"][0]["results_hash"].is_string());
    let out = ovd(&["run", p(&file)]);
    assert!(
        stdout(&out).contains("(matches the file)"),
        "{}",
        stdout(&out)
    );
}

#[test]
fn fill_names_this_engine_in_the_file_it_writes_a_hash_into() {
    // Issue #137: the file said 0.1.0 and kept saying it, beside a hash that 0.1.0 never made.
    let dir = temp_dir("fill-engine");
    let file = filled(
        &dir,
        "g",
        json!({
            "cargo": "bauxite", "hull_form": "raked_box", "formation": {"kind": "pushed_barge"},
            "length_overall_m": 76.5, "beam_m": 11.4, "moulded_depth_m": 3.5
        }),
    );
    let design = read_json(&file);
    assert_eq!(design["engine_version"], env!("CARGO_PKG_VERSION"));
    assert!(design["options"][0]["results_hash"].is_string());
    // An edit of an input, hash kept: the warning does not blame an engine version.
    let mut edited = design.clone();
    edited["options"][0]["inputs"]["beam_m"]["value"] = json!(11.0);
    write_json(&file, &edited);
    let err = stderr(&ovd(&["run", p(&file)]));
    assert!(
        err.contains("results differ from the hash saved in the file"),
        "{err}"
    );
}

/// Issue #274: the stored Rule Sets are the ones a run checks. A stored version the engine lacks
/// refuses the Option and names the set; a stored hash that differs from the built-in one is a
/// warning, and the run still computes.
#[test]
fn a_run_checks_the_stored_rule_sets_and_names_a_missing_or_changed_one() {
    let dir = temp_dir("stored-rule-sets");
    let file = starter(&dir);
    let design = read_json(&file);
    let sets = |version: &str, hash: &str| {
        json!([
            {"id": "ovd", "version": version, "hash": hash, "source": "typed"}
        ])
    };
    let built_in = design["options"][0]["inputs"]["rule_sets"]["value"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "ovd")
        .unwrap()
        .clone();
    let version = built_in["version"].as_str().unwrap();
    let hash = built_in["hash"].as_str().unwrap();

    let mut missing = design.clone();
    missing["options"][0]["inputs"]["rule_sets"]["value"] = sets("99.0.0", hash);
    let file_missing = dir.join("missing.vdesign");
    write_json(&file_missing, &missing);
    let out = ovd(&["run", p(&file_missing)]);
    assert!(
        stdout(&out).contains("Rule Set ovd@99.0.0 is not in this engine"),
        "{}",
        stdout(&out)
    );

    let mut changed = design.clone();
    changed["options"][0]["inputs"]["rule_sets"]["value"] = sets(version, &"0".repeat(64));
    let file_changed = dir.join("changed.vdesign");
    write_json(&file_changed, &changed);
    let out = ovd(&["run", p(&file_changed)]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(
        stdout(&out).contains("the rules differ from the file"),
        "{}",
        stdout(&out)
    );
    assert!(stdout(&out).contains("Results hash"), "{}", stdout(&out));
}

/// Issue #275: `fill` adds and removes Rule Sets, and `run` states the scope.
#[test]
fn fill_adds_and_removes_rule_sets_and_run_states_the_scope() {
    let dir = temp_dir("rule-set-flags");
    let file = starter(&dir);
    let stack = |path: &Path| -> Vec<(String, String, String)> {
        read_json(path)["options"][0]["inputs"]["rule_sets"]["value"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                let t = |k: &str| e[k].as_str().unwrap().to_string();
                (t("id"), t("version"), t("source"))
            })
            .collect()
    };
    // Add an older version of a set in the stack: it replaces the default one, marked typed.
    let added = dir.join("added.vdesign");
    let out = ovd(&[
        "fill",
        "--add-rule-set",
        "is2008-a@1.0.0",
        p(&file),
        p(&added),
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stack(&added).contains(&("is2008-a".into(), "1.0.0".into(), "typed".into())));
    // `ovd` cannot be removed; a refusal writes nothing.
    let refused = dir.join("refused.vdesign");
    let out = ovd(&[
        "fill",
        "--service-area",
        "river-only",
        "--draught-limit",
        "12",
        "--air-draft-limit",
        "40",
        "--remove-rule-set",
        "ovd",
        p(&file),
        p(&refused),
    ]);
    assert!(!out.status.success());
    assert!(
        stderr(&out).contains("cannot be removed"),
        "{}",
        stderr(&out)
    );
    assert!(!refused.exists());
    // An unknown set is refused too.
    let out = ovd(&[
        "fill",
        "--add-rule-set",
        "nope@1.0.0",
        p(&file),
        p(&refused),
    ]);
    assert!(
        stderr(&out).contains("not in this engine"),
        "{}",
        stderr(&out)
    );
    // The run says its scope, in the summary and in `--json`.
    let out = ovd(&["run", p(&file)]);
    assert!(
        stdout(&out).contains("Scope: Service Area river-only; Rule Sets is2008-a@"),
        "{}",
        stdout(&out)
    );
    assert!(
        stdout(&out).contains("no statutory technical code was checked, only these Rule Sets"),
        "{}",
        stdout(&out)
    );
    let out = ovd(&["run", "--json", p(&file)]);
    let json: Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert!(
        json["options"][0]["results"]["rule_trace"]["scope"]
            .as_str()
            .unwrap()
            .starts_with("Service Area river-only;")
    );
}

/// Issue #745: `ovd run --json` keeps the steel summary (`structure`: groups, scrap, purchase) and
/// leaves out the per-item steel list and its geometry, so a committed results file stays small;
/// `--steel-list` adds both. The results hash is the same either way: it covers the summary only.
#[test]
fn json_keeps_the_steel_summary_and_steel_list_adds_the_items() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../ovd-format/tests/fixtures/gas_igc_2g_exact.vdesign");
    let short = ovd(&["run", "--json", p(&fixture)]);
    assert!(short.status.success(), "{}", stderr(&short));
    let short: Value = serde_json::from_str(&stdout(&short)).unwrap();
    let full = ovd(&["run", "--json", "--steel-list", p(&fixture)]);
    assert!(full.status.success(), "{}", stderr(&full));
    let full: Value = serde_json::from_str(&stdout(&full)).unwrap();
    let (s, f) = (&short["options"][0], &full["options"][0]);
    assert_eq!(s["results_hash"], f["results_hash"]);
    assert_eq!(s["hash_status"], "matches");
    let sr = &s["results"];
    assert!(sr["structure"]["groups"]["ordered_t"].as_f64().unwrap() > 0.0);
    assert!(sr["structure"]["groups"]["scrap_t"].as_f64().is_some());
    assert!(sr["structure"]["purchase"]["plates"].is_array());
    assert!(sr.get("steel_list").is_none());
    assert!(sr.get("structure_geometry").is_none());
    assert!(sr["structure"].get("steel_list").is_none());
    let fr = &f["results"];
    assert_eq!(sr["structure"], fr["structure"]);
    let rows = fr["steel_list"].as_array().expect("the steel list");
    assert!(!rows.is_empty());
    assert_eq!(
        fr["structure_geometry"].as_object().unwrap().len(),
        rows.len()
    );
}

#[test]
fn steel_list_is_an_option_of_json_only() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../ovd-format/tests/fixtures/gas_igc_2g_exact.vdesign");
    let out = ovd(&["run", "--steel-list", p(&fixture)]);
    assert!(!out.status.success());
    assert!(stderr(&out).contains("--steel-list"), "{}", stderr(&out));
}

/// Issue #935: a file's hash belongs to a stage. `ovd fill` stamps the unscreened stage's hash and says so
/// (`results_stage`), and `ovd run` compares like with like: the damage run's search may pick another arrangement
/// than the file's, and the run says "the damage screen changes the pick" instead of a bare `differs`.
/// Label: snapshot, the 140 x 29 x 12 m coastal LNG design with a 12 m size cap (12.0 m unscreened, 11.5 m with
/// damage) and with an 11 m cap (11.0 m both ways).
#[test]
fn run_compares_the_unscreened_stamp_with_the_unscreened_stage_and_says_when_the_screen_changes_the_pick()
 {
    let dir = temp_dir("results-stage");
    for (cap, changes) in [(12.0, true), (11.0, false)] {
        let raw = dir.join(format!("cap-{cap}-raw.vdesign"));
        write_json(
            &raw,
            &json!({
                "format": "vdesign", "format_version": 3, "engine_version": "0.3.0",
                "options": [{ "name": "Option 1", "inputs": {
                    "cargo": { "value": "LNG", "source": "typed" },
                    "hull_form": { "value": "raked_box", "source": "typed" },
                    "formation": { "value": { "kind": "self_propelled" }, "source": "typed" },
                    "length_overall_m": { "value": 140.0, "source": "typed" },
                    "beam_m": { "value": 29.0, "source": "typed" },
                    "moulded_depth_m": { "value": 12.0, "source": "typed" },
                    "max_tank_od_m": { "value": cap, "source": "typed" },
                    "tanks_in_line": { "value": 2, "source": "typed" },
                    "service_area": { "value": "coastal-and-river", "source": "typed" },
                    "loading_conditions": { "value": "is_code_2008", "source": "typed" }
                } }]
            }),
        );
        let file = dir.join(format!("cap-{cap}.vdesign"));
        let r = ovd(&["fill", "--as-new", p(&raw), p(&file)]);
        assert!(r.status.success(), "{}", stderr(&r));
        let stamped = read_json(&file);
        assert_eq!(
            stamped["options"][0]["results_stage"], "unscreened",
            "cap {cap}"
        );
        // A run with damage compares with the unscreened stage: the hash matches either way.
        let json_out: Value =
            serde_json::from_str(&stdout(&ovd(&["run", "--json", p(&file)]))).unwrap();
        assert_eq!(
            json_out["options"][0]["hash_status"], "matches",
            "cap {cap}"
        );
        assert_eq!(
            json_out["options"][0]["screen_changes_pick"], changes,
            "cap {cap}"
        );
        let text = stdout(&ovd(&["run", p(&file)]));
        assert_eq!(
            text.contains("the damage screen changes the pick"),
            changes,
            "cap {cap}:\n{text}"
        );
        // A run that skips damage is the unscreened stage itself.
        let skipped: Value =
            serde_json::from_str(&stdout(&ovd(&["run", "--json", "--no-damage", p(&file)])))
                .unwrap();
        assert_eq!(skipped["options"][0]["hash_status"], "matches", "cap {cap}");
        assert_eq!(
            skipped["options"][0]["screen_changes_pick"], false,
            "cap {cap}"
        );
    }
}

#[test]
fn a_river_only_file_with_no_limit_is_refused_by_fill_and_the_run_hint_does_not_send_it_to_fill() {
    // Issue #1034: plain `ovd fill` must not fill a null and run with no limit.
    let dir = temp_dir("river-limit-way-round");
    let raw = dir.join("raw.vdesign");
    write_json(
        &raw,
        &json!({
            "format": "vdesign", "format_version": 3, "engine_version": "0.3.0", "units": "SI",
            "options": [{ "name": "Option 1", "inputs": {
                "cargo": { "value": "LNG", "source": "typed" },
                "hull_form": { "value": "raked_box", "source": "typed" },
                "formation": { "value": { "kind": "self_propelled" }, "source": "typed" },
                "length_overall_m": { "value": 110.0, "source": "typed" },
                "beam_m": { "value": 11.4, "source": "typed" },
                "service_area": { "value": "river-only", "source": "typed" },
                "draught_limit_m": null
            } }]
        }),
    );
    let out = dir.join("out.vdesign");
    let fill = ovd(&["fill", p(&raw), p(&out)]);
    assert_eq!(fill.status.code(), Some(1), "{}", stderr(&fill));
    assert!(stderr(&fill).contains("river-only Option needs a number"));
    assert!(!out.exists());
    let run = ovd(&["run", p(&raw)]);
    assert!(!run.status.success());
    let e = stderr(&run);
    assert!(e.contains("river-only Option needs a number"), "{e}");
    assert!(
        e.contains("Type a number") && e.contains("Vessel Class"),
        "{e}"
    );
    // The hint line (the last): the other left-out inputs' own error may name `ovd fill`, the hint must not.
    let hint = e.lines().rfind(|l| l.contains("nothing run")).unwrap();
    assert!(!hint.contains("run `ovd fill`"), "{hint}");
}
