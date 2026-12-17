//! The capital budget of an Option: the core's `barge_cost::compute`, run where the results are
//! assembled, for a gas barge, a tank barge (issue #334) and a dry-bulk barge (issue #1105); any other
//! Cargo has no budget (`cost` is null). The mass inputs come from the Option's own weight breakdown.
//! The tug of a gas or tank barge keeps the core's defaults; the tug of a dry-bulk barge is priced on
//! its own Formation results where the Option includes it (issue #1105, part 2). The rates are the Option's
//! cost-rate inputs. Nothing here feeds `simulate`: the budget is an output, kept out of the results hash
//! (`UNHASHED_KEYS`), so saved Designs keep their hashes.

use crate::vdesign::TANK_INTERNALS_BASIS;
use crate::vdesign::{
    COST_RATES_BASIS, COST_RATES_BASIS_USER, DesignOption, Source, cost_prices_basis,
};
use ovd_core::barge_cost::{
    BargeCostInputs, BargeCostRates, BargeCostResult, ItemQuantities, ItemRates,
    compute_with_items, item_lines,
};
use ovd_core::dry_bulk_cost::{self, DryBulkCostRates, DryBulkQuantities};
use ovd_core::liquid_bulk::LiquidBulkResult;
use ovd_core::liquid_bulk::cost::{self as liquid_cost, CostQuantities, LiquidCostRates};
use ovd_core::models::WeightBreakdown;
use serde_json::{Value, json};

/// The 14 numeric rates, as `(input name, how to set it on the core's rates)`. The currency is a
/// text input of its own (issue #429).
type SetRate = fn(&mut BargeCostRates, f64);
pub const RATE_INPUTS: [(&str, SetRate); 14] = [
    ("hull_steel_rate", |r, v| r.hull_steel_rate = v),
    ("tank_shell_rate", |r, v| r.tank_shell_rate = v),
    ("tank_supports_rate", |r, v| r.tank_supports_rate = v),
    ("insulation_rate", |r, v| r.insulation_rate = v),
    ("piping_rate", |r, v| r.piping_rate = v),
    ("outfitting_rate", |r, v| r.outfitting_rate = v),
    ("cargo_system_lump", |r, v| r.cargo_system_lump = v),
    ("paint_anodes_misc", |r, v| r.paint_anodes_misc = v),
    ("battery_rate_per_kwh", |r, v| r.battery_rate_per_kwh = v),
    ("propulsion_rate_per_kw", |r, v| {
        r.propulsion_rate_per_kw = v
    }),
    ("wheelhouse_accom_lump", |r, v| r.wheelhouse_accom_lump = v),
    ("tug_outfitting_lump", |r, v| r.tug_outfitting_lump = v),
    ("yard_margin_fraction", |r, v| r.yard_margin_fraction = v),
    ("delivery_lump", |r, v| r.delivery_lump = v),
];

/// The rates of an Option: its cost-rate inputs and its currency. `None` if an input is missing or
/// not a number, or the currency is not text.
pub fn rates_of(option: &DesignOption) -> Option<BargeCostRates> {
    let mut rates = ovd_core::barge_cost::example_rates().ok()?;
    rates.currency = option.input("currency")?.value.as_str()?.to_string();
    for (name, set) in RATE_INPUTS {
        set(&mut rates, option.input(name)?.value.as_f64()?);
    }
    Some(rates)
}

/// The item rates of a self-propelled hull's own stern (spec 0011 D9, issue #773), as `(input name,
/// unit, how to set it)`. They are Option inputs only: the rates file of the ATB budget keeps its 14
/// keys (its tug has none of these items).
type SetItemRate = fn(&mut ItemRates, f64);
pub const ITEM_RATE_INPUTS: [(&str, SetItemRate); 4] = [
    ("genset_rate_per_kwe", |r, v| r.genset_rate_per_kwe = v),
    ("machinery_steel_rate", |r, v| r.machinery_steel_rate = v),
    ("deckhouse_rate_per_m2", |r, v| r.deckhouse_rate_per_m2 = v),
    ("gas_fuel_system_rate_per_kw", |r, v| {
        r.gas_fuel_system_rate_per_kw = v
    }),
];

/// What each item line prices, in the order of [`item_lines`]: (item, rate input, quantity unit,
/// what the quantity is).
const ITEM_BASES: [(&str, &str, &str, &str); 4] = [
    (
        "gensets",
        "genset_rate_per_kwe",
        "kWe",
        "Installed genset rating, every set and the reserve included: a gas-fuelled stern block's sets, \
         or a diesel-electric plant's N + 1 sets of P / N each. 0 where the stern has no gensets. The \
         propulsion line keeps the installed propulsion power (propulsors, drives, motors, switchboard); \
         the gensets that make the power were in no line before.",
    ),
    (
        "machinery_steel",
        "machinery_steel_rate",
        "t",
        "The engine-room steel and engine seats of the stern block mass (`stern_block_mass.machinery_steel`). \
         0 when the results have none.",
    ),
    (
        "deckhouse",
        "deckhouse_rate_per_m2",
        "m2",
        "Deckhouse deck area: the floor of every tier (issue #779), the accommodation. 0 for the container \
         block, whose wheelhouse and accommodation lump stands for it. A deckhouse keeps only the \
         wheelhouse and navigation share of that lump (see `wheelhouse_accommodation_split`).",
    ),
    (
        "gas_fuel_system",
        "gas_fuel_system_rate_per_kw",
        "kW",
        "The installed rating of the gas gensets the gas fuel system serves, the reserve set included \
         (`cost_masses.stern_items.gas_fuel_system_kw`). 0 for a hull that is not gas-fuelled. The \
         cost does not respond to the gas combustion unit; that input adds mass only.",
    ),
];

/// What an example item rate is (issue #773): no source was read for any of them.
pub const ITEM_RATE_EXAMPLE_BASIS: &str = "example rate: a round placeholder, not a market quote and not from a source. Replace it with your own.";

/// What a default item rate of 0 is: a file saved before the item rates (issue #773).
pub const ITEM_RATE_LEGACY_BASIS: &str = "0: the file was saved before this item rate existed, so the item is not priced, as before. Type a rate to price it.";

/// The item rates of an Option; `None` if one is missing or not a number.
fn item_rates_of(option: &DesignOption) -> Option<ItemRates> {
    let mut rates = ItemRates {
        genset_rate_per_kwe: 0.0,
        machinery_steel_rate: 0.0,
        deckhouse_rate_per_m2: 0.0,
        gas_fuel_system_rate_per_kw: 0.0,
    };
    for (name, set) in ITEM_RATE_INPUTS {
        set(&mut rates, option.input(name)?.value.as_f64()?);
    }
    Some(rates)
}

/// The `stern_items` of `cost_masses` (issue #773): what the item rates price that the stern block
/// gives. The deckhouse area is 0 for the container block, and the gas fuel system power is the gas
/// gensets' rating. `v` is
/// returned as it is when it is null or the hull has no stern block (a barge of a tug Formation).
pub fn with_stern_items(
    mut v: Value,
    aft: Option<&ovd_core::aft_arrangement::AftArrangementResult>,
) -> Value {
    let Some(a) = aft else {
        return v;
    };
    if v.is_null() {
        return v;
    }
    v["stern_items"] = json!({
        "genset_kwe": ovd_core::aft_arrangement::installed_genset_kwe(a),
        // Issue #994: the forward house of `wheelhouse_forward` is priced on its floor too.
        "deckhouse_area_m2": a.deckhouse.as_ref().map_or(0.0, |d| d.area_m2)
            + a.forward_house.as_ref().map_or(0.0, |f| f.area_m2),
        "gas_fuel_system_kw": if a.propulsion == "gas_fuelled" {
            a.installed_kwe
        } else {
            0.0
        },
    });
    v
}

/// The item quantities of an Option's results: the stern items of `cost_masses`, and the machinery
/// steel of the stern block mass when the results hold it (else 0).
fn item_quantities_of(results: &Value) -> ItemQuantities {
    let s = &results["cost_masses"]["stern_items"];
    let g = |k: &str| s[k].as_f64().unwrap_or(0.0);
    let steel = &results["stern_block_mass"]["machinery_steel"];
    let t = |k: &str| steel[k].as_f64().unwrap_or(0.0);
    ItemQuantities {
        genset_kwe: g("genset_kwe"),
        machinery_steel_t: t("engine_room_steel_t") + t("seats_t"),
        deckhouse_area_m2: g("deckhouse_area_m2"),
        gas_fuel_system_kw: g("gas_fuel_system_kw"),
    }
}

/// The item lines of a Formation with no tug, and what each prices (rate, quantity, unit, whether the
/// rate is the example's), for the results. With a tug: no lines.
fn items_of(
    option: &DesignOption,
    results: &Value,
    tug: bool,
) -> Option<(Vec<(&'static str, f64)>, Value)> {
    if tug {
        return Some((Vec::new(), Value::Null));
    }
    let rates = item_rates_of(option)?;
    let q = item_quantities_of(results);
    let lines = item_lines(&q, &rates);
    let quantity = [
        q.genset_kwe,
        q.machinery_steel_t,
        q.deckhouse_area_m2,
        q.gas_fuel_system_kw,
    ];
    let rate = [
        rates.genset_rate_per_kwe,
        rates.machinery_steel_rate,
        rates.deckhouse_rate_per_m2,
        rates.gas_fuel_system_rate_per_kw,
    ];
    let trace: Vec<Value> = ITEM_BASES
        .iter()
        .enumerate()
        .map(|(i, (item, input, unit, basis))| {
            let example = option
                .input(input)
                .is_some_and(|x| x.source == Source::Default);
            // A file saved before the item rates reads each as 0 (marked default): not priced.
            let (status, rate_basis) = match (example, rate[i] == 0.0) {
                (true, true) => ("not priced", ITEM_RATE_LEGACY_BASIS),
                (true, false) => ("example rate", ITEM_RATE_EXAMPLE_BASIS),
                (false, _) => ("user rate", COST_RATES_BASIS_USER),
            };
            json!({
                "item": item,
                "quantity": quantity[i],
                "unit": unit,
                "rate": rate[i],
                "rate_input": input,
                "rate_unit": format!("per {unit}"),
                "rate_status": status,
                "rate_basis": rate_basis,
                "quantity_basis": basis,
            })
        })
        .collect();
    Some((lines.to_vec(), Value::Array(trace)))
}

/// The cargo tank rates of a tank barge, as `(input name, how to set it)`: the inputs of the
/// `integral_tanks` containment (issue #334). The yard margin and the other rates are the 14 above.
type SetLiquidRate = fn(&mut LiquidCostRates, f64);
pub const LIQUID_RATE_INPUTS: [(&str, SetLiquidRate); 5] = [
    ("tank_coating_rate", |r, v| r.tank_coating_rate = v),
    ("cargo_pump_lump", |r, v| r.cargo_pump_lump = v),
    ("cargo_piping_lump", |r, v| r.cargo_piping_lump = v),
    ("cargo_heating_rate_per_kw", |r, v| {
        r.heating_rate_per_kw = v
    }),
    ("vents_gauging_lump", |r, v| r.vents_gauging_lump = v),
];

/// The cargo tank rates of an Option; `None` if one is missing or not a number.
fn liquid_rates_of(option: &DesignOption) -> Option<LiquidCostRates> {
    let mut rates = LiquidCostRates {
        tank_coating_rate: 0.0,
        cargo_pump_lump: 0.0,
        cargo_piping_lump: 0.0,
        heating_rate_per_kw: 0.0,
        vents_gauging_lump: 0.0,
    };
    for (name, set) in LIQUID_RATE_INPUTS {
        set(&mut rates, option.input(name)?.value.as_f64()?);
    }
    Some(rates)
}

/// The `cost_masses` of a tank barge: what its cargo tank items are priced on.
pub fn liquid_masses(l: &LiquidBulkResult) -> Value {
    let q = liquid_cost::quantities(l);
    json!({
        "liquid": {
            "hull_steel_t": q.hull_steel_t,
            "coating_area_m2": q.coating_area_m2,
            "cargo_tank_count": q.cargo_tank_count,
            "heating_kw": q.heating_kw,
        }
    })
}

fn liquid_quantities_of(m: &Value) -> Option<CostQuantities> {
    let l = m.get("liquid")?;
    Some(CostQuantities {
        hull_steel_t: l["hull_steel_t"].as_f64()?,
        coating_area_m2: l["coating_area_m2"].as_f64()?,
        cargo_tank_count: u32::try_from(l["cargo_tank_count"].as_u64()?).ok()?,
        heating_kw: l["heating_kw"].as_f64()?,
    })
}

/// The masses and which of them come from the design, as `simulate` reports them.
fn masses_json(m: &BargeCostInputs, from_design: &[&str]) -> Value {
    let all = [
        ("hull_steel_t", m.hull_steel_t),
        ("wing_plate_t", m.wing_plate_t),
        ("weather_shield_t", m.weather_shield_t),
        ("tank_shell_t", m.tank_shell_t),
        ("tank_supports_t", m.tank_supports_t),
        ("insulation_t", m.insulation_t),
        ("piping_machinery_t", m.piping_machinery_t),
        ("outfitting_t", m.outfitting_t),
        ("tug_hull_steel_t", m.tug_hull_steel_t),
        ("battery_kwh", m.battery_kwh),
        ("propulsion_kw", m.propulsion_kw),
    ];
    let core_default: Vec<&str> = all
        .iter()
        .map(|(n, _)| *n)
        .filter(|n| !from_design.contains(n))
        .collect();
    json!({
        "masses": all.iter().map(|(n, v)| ((*n).to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
        "from_design": from_design,
        "core_default": core_default,
    })
}

/// The masses of a self-propelled gas Option with its own powering (issue #353): the weight
/// breakdown, and its own battery energy and Installed Power in place of a tug's. The tug's hull
/// steel keeps the core's default.
pub fn self_propelled_gas_masses(
    w: &WeightBreakdown,
    battery_kwh: f64,
    propulsion_kw: f64,
) -> Value {
    let mut v = gas_masses(w);
    v["masses"]["battery_kwh"] = json!(battery_kwh);
    v["masses"]["propulsion_kw"] = json!(propulsion_kw);
    for name in ["battery_kwh", "propulsion_kw"] {
        if let Some(list) = v["from_design"].as_array_mut() {
            list.push(json!(name));
        }
        if let Some(list) = v["core_default"].as_array_mut() {
            list.retain(|n| n != name);
        }
    }
    v
}

/// The masses of a gas barge: its weight breakdown. The tug (hull steel, battery, propulsion) is a
/// separate vessel that the engine does not size, so those three keep the core's defaults.
pub fn gas_masses(w: &WeightBreakdown) -> Value {
    let m = BargeCostInputs {
        hull_steel_t: w.hull_steel_total,
        wing_plate_t: w.wing_plate,
        weather_shield_t: w.weather_shield,
        tank_shell_t: w.tank_shells,
        tank_supports_t: w.tank_internals_supports,
        insulation_t: w.insulation,
        piping_machinery_t: w.piping_machinery,
        outfitting_t: w.outfitting,
        ..BargeCostInputs::default()
    };
    let mut v = masses_json(
        &m,
        &[
            "hull_steel_t",
            "wing_plate_t",
            "weather_shield_t",
            "tank_shell_t",
            "tank_supports_t",
            "insulation_t",
            "piping_machinery_t",
            "outfitting_t",
        ],
    );
    v["steel"] = steel_json(w);
    v
}

/// The two hull steel figures of a gas barge (issue #401): the lightship uses the top-down one (a
/// rate per cubic metre of moulded volume); the budget prices the bottom-up one (hull plating and
/// structure, wing plate, weather shield). `delta_t` is top-down less bottom-up.
fn steel_json(w: &WeightBreakdown) -> Value {
    json!({
        "top_down_t": w.steel_top_down,
        "bottom_up_t": w.steel_bottom_up,
        "delta_t": w.steel_delta,
    })
}

/// Issue #722: the gas hull steel built up from its structural members, set beside the two steel
/// figures as `steel.panel_t`, and the panel table as `hull_panels`. Since issue #745 the table is the
/// plate model rolled up (`ovd_core::hull_plates::rolled_up`), and its total is the hull steel the
/// lightship and the cost take. Concept and preliminary design only; not a structural approval.
pub fn with_hull_panels(mut v: Value, m: Option<&ovd_core::hull_panels::HullPanelModel>) -> Value {
    let Some(m) = m else {
        return v;
    };
    if v.is_null() {
        return v;
    }
    v["steel"]["panel_t"] = json!(m.total_t);
    let members: Vec<Value> = m
        .members
        .iter()
        .map(|p| {
            json!({
                "member": p.member,
                "region": p.region,
                "x_m": [p.x_m.0, p.x_m.1],
                "y_m": [p.y_m.0, p.y_m.1],
                "z_m": [p.z_m.0, p.z_m.1],
                "count": p.count,
                "plate_area_m2": p.plate_area_m2,
                "plate_mm": p.plate_mm,
                "stiffener_direction": p.stiffener_direction.as_str(),
                "stiffener_spacing_mm": p.stiffener_spacing_mm,
                "stiffener": p.stiffener.as_ref().map(|s| json!({
                    "name": s.name,
                    "area_cm2": s.area_cm2(),
                })),
                "stiffener_length_m": p.stiffener_length_m,
                "primary_spacing_m": p.primary_spacing_m,
                "primary": p.primary,
                "plate_t": p.plate_t,
                "stiffeners_t": p.stiffeners_t,
                "total_t": p.total_t,
                "rule": p.rule,
                "rule_set": p.rule_set,
                "edition": p.edition,
                "paragraph": p.paragraph,
                "basis": p.basis,
                "note": p.note,
            })
        })
        .collect();
    let g = &m.hull_girder;
    v["hull_panels"] = json!({
        "scope": "Concept and preliminary design only (ADR 0011). Class minimum scantlings; not a structural approval.",
        "rule_edition": m.rule_edition,
        "members": members,
        "hull_girder": {
            "smr_cm2m": g.smr_cm2m,
            "sm_deck_cm2m": g.sm_deck_cm2m,
            "sm_bottom_cm2m": g.sm_bottom_cm2m,
            "deck_added_mm": g.deck_added_mm,
            "bottom_added_mm": g.bottom_added_mm,
            "neutral_axis_m": g.neutral_axis_m,
        },
        "net_t": m.net_t,
        "allowance_pct": m.allowance_pct,
        "allowance_t": m.allowance_t,
        "allowance_basis": "brackets, collars, welds and small items (an Estimate)",
        "total_t": m.total_t,
    });
    v
}

fn masses_of(m: &Value) -> Option<BargeCostInputs> {
    let g = |k: &str| m["masses"][k].as_f64();
    Some(BargeCostInputs {
        hull_steel_t: g("hull_steel_t")?,
        wing_plate_t: g("wing_plate_t")?,
        weather_shield_t: g("weather_shield_t")?,
        tank_shell_t: g("tank_shell_t")?,
        tank_supports_t: g("tank_supports_t")?,
        insulation_t: g("insulation_t")?,
        piping_machinery_t: g("piping_machinery_t")?,
        outfitting_t: g("outfitting_t")?,
        tug_hull_steel_t: g("tug_hull_steel_t")?,
        battery_kwh: g("battery_kwh")?,
        propulsion_kw: g("propulsion_kw")?,
    })
}

fn money(i: &ovd_core::pyint::PyInt) -> Value {
    serde_json::from_str(i.as_str()).expect("a PyInt is valid JSON integer text")
}

fn rows(list: &[(&str, ovd_core::pyint::PyInt)]) -> Value {
    Value::Array(
        list.iter()
            .map(|(item, amount)| json!({ "item": item, "amount": money(amount) }))
            .collect(),
    )
}

/// Which rates the budget uses (issue #404): `example` while every rate is the Defaults Profile's
/// (the example file's), `user` once any rate or the currency is typed: the example rates are in
/// USD, so they are not the rates of another currency.
fn rates_kind(option: &DesignOption) -> &'static str {
    let typed = RATE_INPUTS
        .iter()
        .map(|(name, _)| name)
        .chain(LIQUID_RATE_INPUTS.iter().map(|(name, _)| name))
        .chain(DRY_BULK_RATE_INPUTS.iter().map(|(name, _)| name))
        .chain(ITEM_RATE_INPUTS.iter().map(|(name, _)| name))
        .chain(["tug_hull_steel_rate", "currency"].iter())
        .any(|name| {
            option
                .input(name)
                .is_some_and(|i| i.source != Source::Default)
        });
    if typed { "user" } else { "example" }
}

fn result_json(
    r: &BargeCostResult,
    masses: &Value,
    tug: bool,
    rates: &str,
    price_base_date: Option<&str>,
) -> Value {
    // With no tug its hull steel is not costed, so it is not listed (issue #403).
    let mut masses = masses.clone();
    if !tug {
        if let Some(m) = masses["masses"].as_object_mut() {
            m.remove("tug_hull_steel_t");
        }
        if let Some(list) = masses["core_default"].as_array_mut() {
            list.retain(|n| n != "tug_hull_steel_t");
        }
    }
    json!({
        "currency": r.rates.currency,
        "rates": rates,
        "price_base_date": price_base_date,
        "basis": format!(
            "{} {}",
            if rates == "user" { COST_RATES_BASIS_USER } else { COST_RATES_BASIS },
            cost_prices_basis(price_base_date)
        ),
        "barge": rows(&r.barge_breakdown),
        "tug": rows(&r.tug_breakdown),
        "barge_subtotal": money(&r.barge_subtotal),
        "tug_subtotal": money(&r.tug_subtotal),
        "yard_margin_fraction": r.rates.yard_margin_fraction,
        "yard_margin": money(&r.yard_margin),
        "delivery": r.delivery,
        "unit_total": money(&r.unit_total),
        "checks": crate::eval::checks_json(&r.checks),
        "masses": masses["masses"],
        "from_design": masses["from_design"],
        "core_default": masses["core_default"],
        "steel": masses["steel"],
        "tank_internals": masses.get("tank_internals").cloned().unwrap_or(Value::Null),
    })
}

/// The share of the wheelhouse and accommodation lump that is the wheelhouse and its navigation and
/// controls, which a deckhouse keeps (its tier floors price the accommodation). An **estimate**: no
/// source was read for the split (issue #779).
pub const WHEELHOUSE_NAV_SHARE_OF_LUMP: f64 = 0.5;

/// The split of the lump, for the results of a deckhouse Option.
fn lump_split_json(lump: f64) -> Value {
    json!({
        "lump_rate": lump,
        "wheelhouse_and_navigation_share": WHEELHOUSE_NAV_SHARE_OF_LUMP,
        "wheelhouse_and_navigation_priced": lump * WHEELHOUSE_NAV_SHARE_OF_LUMP,
        "accommodation_priced_by": "deckhouse line (tier floor area x rate)",
        "status": "estimate",
        "basis": "a deckhouse prices its accommodation by the floor of its tiers, so the wheelhouse and accommodation lump keeps only the wheelhouse and its navigation and controls; the share is an estimate, with no source",
    })
}

/// Whether the stern of these `cost_masses` is a deckhouse (issue #779): it has deck area to price.
fn has_deckhouse(cost_masses: &Value) -> bool {
    cost_masses["stern_items"]["deckhouse_area_m2"]
        .as_f64()
        .is_some_and(|a| a > 0.0)
}

/// The `cost` of an Option: the budget, or `null` when the results have no masses (a gas hull that holds
/// no arrangement) or the figures cannot be rounded. One function for every containment: a tank barge's
/// cargo tank items, a dry-bulk barge's hold items (issue #1105), a gas barge's Type C items (issue #334).
pub fn cost_of(option: &DesignOption, results: &Value) -> Value {
    let masses = &results["cost_masses"];
    if masses.get("liquid").is_some() {
        return liquid_cost_of(option, results);
    }
    if masses.get("dry_bulk").is_some() {
        return dry_bulk_cost_of(option, results);
    }
    let (Some(mut inputs), Some(mut rates)) = (masses_of(masses), rates_of(option)) else {
        return Value::Null;
    };
    // Issue #779: a deckhouse prices its accommodation by floor area, so the lump for the wheelhouse
    // and accommodation of the container block keeps only the wheelhouse and navigation share.
    let split = has_deckhouse(masses).then(|| lump_split_json(rates.wheelhouse_accom_lump));
    if split.is_some() {
        rates.wheelhouse_accom_lump *= WHEELHOUSE_NAV_SHARE_OF_LUMP;
    }
    // Issue #402: part of the tank structure surplus is stiffeners and ring frames in tank steel, priced
    // at the tank shell rate; the rest (saddles) stays at the supports rate.
    let fraction = option
        .input("tank_internals_fraction")
        .and_then(|i| i.value.as_f64())
        .unwrap_or(0.0)
        .clamp(0.0, 1.0);
    let surplus = inputs.tank_supports_t;
    let internals = surplus * fraction;
    inputs.tank_shell_t += internals;
    inputs.tank_supports_t = surplus - internals;
    let mut masses = masses.clone();
    masses["masses"]["tank_shell_t"] = json!(inputs.tank_shell_t);
    masses["masses"]["tank_supports_t"] = json!(inputs.tank_supports_t);
    masses["tank_internals"] = json!({
        "fraction": fraction,
        "mass_t": internals,
        "status": "estimate",
        "source": null,
        "basis": TANK_INTERNALS_BASIS,
    });
    let masses = &masses;
    // Only a Formation with a tug costs one (issue #403): a self-propelled vessel has none.
    let tug = has_tug(option);
    let Some((lines, items)) = items_of(option, results, tug) else {
        return Value::Null;
    };
    match compute_with_items(&inputs, &rates, tug, &lines) {
        Ok(r) => {
            let date = option
                .input("price_base_date")
                .and_then(|i| i.value.as_str());
            with_split(
                with_items(
                    result_json(&r, masses, tug, rates_kind(option), date),
                    items,
                ),
                split,
            )
        }
        Err(_) => Value::Null,
    }
}

/// The budget of a tank barge. The tug (hull steel, battery, propulsion) keeps the core's defaults, as
/// for a gas barge; a self-propelled hull has its own battery energy and Installed Power.
fn liquid_cost_of(option: &DesignOption, results: &Value) -> Value {
    let masses = &results["cost_masses"];
    let (Some(q), Some(liquid_rates), Some(mut rates)) = (
        liquid_quantities_of(masses),
        liquid_rates_of(option),
        rates_of(option),
    ) else {
        return Value::Null;
    };
    let split = has_deckhouse(masses).then(|| lump_split_json(rates.wheelhouse_accom_lump));
    if split.is_some() {
        rates.wheelhouse_accom_lump *= WHEELHOUSE_NAV_SHARE_OF_LUMP;
    }
    let tug = has_tug(option);
    let mut inputs = BargeCostInputs::default();
    let mut from_design: Vec<&str> = Vec::new();
    if !tug {
        // The Installed Power the engine sized, and the battery it has (none: no battery).
        let power = &results["powering"];
        if let Some(kw) = power["installed_power_kw"].as_f64() {
            inputs.propulsion_kw = kw;
            inputs.battery_kwh = power["battery_energy_kwh"].as_f64().unwrap_or(0.0);
            from_design.extend(["battery_kwh", "propulsion_kw"]);
        }
    }
    let Some((lines, items)) = items_of(option, results, tug) else {
        return Value::Null;
    };
    match liquid_cost::compute_with_items(&q, &liquid_rates, &inputs, &rates, tug, &lines) {
        Ok(r) => {
            let date = option
                .input("price_base_date")
                .and_then(|i| i.value.as_str());
            let mut m = liquid_masses_json(&q, &inputs, &from_design);
            m["steel"] = Value::Null;
            with_split(
                with_items(result_json(&r, &m, tug, rates_kind(option), date), items),
                split,
            )
        }
        Err(_) => Value::Null,
    }
}

/// The quantities and the tug and powering figures of a tank barge, as `result_json` reads them.
fn liquid_masses_json(q: &CostQuantities, m: &BargeCostInputs, from_design: &[&str]) -> Value {
    let all = [
        ("hull_steel_t", q.hull_steel_t),
        ("coating_area_m2", q.coating_area_m2),
        ("cargo_tank_count", f64::from(q.cargo_tank_count)),
        ("heating_kw", q.heating_kw),
        ("tug_hull_steel_t", m.tug_hull_steel_t),
        ("battery_kwh", m.battery_kwh),
        ("propulsion_kw", m.propulsion_kw),
    ];
    let design: Vec<&str> = [
        "hull_steel_t",
        "coating_area_m2",
        "cargo_tank_count",
        "heating_kw",
    ]
    .into_iter()
    .chain(from_design.iter().copied())
    .collect();
    let core_default: Vec<&str> = all
        .iter()
        .map(|(n, _)| *n)
        .filter(|n| !design.contains(n))
        .collect();
    json!({
        "masses": all.iter().map(|(n, v)| ((*n).to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
        "from_design": design,
        "core_default": core_default,
    })
}

/// The hold rates of a dry-bulk barge, as `(input name, how to set it)`: the inputs of the two dry
/// holds (issue #1105). The yard margin and the other rates are the 14 above.
type SetDryBulkRate = fn(&mut DryBulkCostRates, f64);
pub const DRY_BULK_RATE_INPUTS: [(&str, SetDryBulkRate); 3] = [
    ("hatch_cover_rate", |r, v| r.hatch_cover_rate = v),
    ("hold_coating_rate", |r, v| r.hold_coating_rate = v),
    ("bulk_outfit_rate", |r, v| r.bulk_outfit_rate = v),
];

/// The hold rates of an Option; `None` if one is missing or not a number.
fn dry_bulk_rates_of(option: &DesignOption) -> Option<DryBulkCostRates> {
    let mut rates = DryBulkCostRates {
        hatch_cover_rate: 0.0,
        hold_coating_rate: 0.0,
        bulk_outfit_rate: 0.0,
        tug_hull_steel_rate: 0.0,
    };
    for (name, set) in DRY_BULK_RATE_INPUTS {
        set(&mut rates, option.input(name)?.value.as_f64()?);
    }
    Some(rates)
}

/// The tug's hull steel rate (issue #1105, part 2): `tug_hull_steel_rate`, or the hull steel rate when
/// it is none (or the Option has no such input), as before.
fn tug_hull_steel_rate_of(option: &DesignOption, hull_steel_rate: f64) -> f64 {
    option
        .input("tug_hull_steel_rate")
        .and_then(|i| i.value.as_f64())
        .unwrap_or(hull_steel_rate)
}

/// The `cost_masses` of a dry-bulk barge: what its hold items are priced on.
pub fn dry_bulk_masses(q: &DryBulkQuantities) -> Value {
    json!({
        "dry_bulk": {
            "hull_steel_t": q.hull_steel_t,
            "outfit_t": q.outfit_t,
            "hatch_opening_area_m2": q.hatch_opening_area_m2,
            "hold_surface_m2": q.hold_surface_m2,
        }
    })
}

fn dry_bulk_quantities_of(m: &Value) -> Option<DryBulkQuantities> {
    let d = m.get("dry_bulk")?;
    Some(DryBulkQuantities {
        hull_steel_t: d["hull_steel_t"].as_f64()?,
        outfit_t: d["outfit_t"].as_f64()?,
        hatch_opening_area_m2: d["hatch_opening_area_m2"].as_f64()?,
        hold_surface_m2: d["hold_surface_m2"].as_f64()?,
    })
}

/// What each hold line prices, in the order of [`dry_bulk_cost::lines`]: (item, rate input, quantity
/// unit, quantity key of `masses`, what the quantity is).
const HOLD_BASES: [(&str, &str, &str, &str, &str); 4] = [
    (
        "hull_steel",
        "hull_steel_rate",
        "t",
        "hull_steel_t",
        "The lightship less the stern block, less the outfit: the lightship over (1 + the build-up's \
         piping and outfitting factors). A sloped hopper hold's lightship is that build-up, so this is \
         its steel; a box hold's lightship is a fitted factor, so the split is an estimate. Any hatch \
         cover steel the fitted lightship holds is in this line too.",
    ),
    (
        "hatch_covers",
        "hatch_cover_rate",
        "m2",
        "hatch_cover_area_m2",
        "The hatch opening: the hold's top width along the cargo zone, which the coamings enclose. 0 \
         for an open hold. The engine has no hatch cover mass, so the covers are priced on area.",
    ),
    (
        "hold_coating",
        "hold_coating_rate",
        "m2",
        "hold_surface_m2",
        "The inside surface of the holds: the inner bottom, the two sides (sloped or vertical) along \
         the cargo zone, and the two ends of each hold, the hold section from the inner bottom to the \
         coaming top.",
    ),
    (
        "bulk_outfit",
        "bulk_outfit_rate",
        "t",
        "outfit_t",
        "The hull steel times the build-up's piping and outfitting factors: the outfit share of the \
         lightship.",
    ),
];

/// The open question of each rate a dry-bulk budget reads, while its value is the built-in Defaults
/// Profile's (issue #1105): no rate in the built-in profile cites a source. The cited rates are an
/// example profile of their own (`examples/dry-bulk-cost-rates.profile.json`).
const DRY_BULK_RATE_QUESTIONS: [(&str, &str); 16] = [
    (
        "hull_steel_rate",
        "what does hull steel, fabricated and erected, cost per t at a barge yard",
    ),
    (
        "hatch_cover_rate",
        "what does a steel hatch cover, supplied and fitted, cost per m2 of hatch opening",
    ),
    (
        "hold_coating_rate",
        "what do surface preparation and coating of a dry-bulk hold cost per m2",
    ),
    (
        "bulk_outfit_rate",
        "what does the outfit of a dry-bulk barge (piping, deck fittings, mooring gear) cost per t",
    ),
    (
        "paint_anodes_misc",
        "what do the outer hull paint, the anodes and the sundries of one barge cost",
    ),
    (
        "battery_rate_per_kwh",
        "what does an installed marine battery cost per kWh",
    ),
    (
        "propulsion_rate_per_kw",
        "what do the propulsors, drives, motors and switchboard cost per kW installed",
    ),
    (
        "genset_rate_per_kwe",
        "what does a marine genset, engine and alternator, cost per kWe",
    ),
    (
        "machinery_steel_rate",
        "what do the engine-room steel and the engine seats cost per t",
    ),
    (
        "deckhouse_rate_per_m2",
        "what does a deckhouse cost per m2 of deck area",
    ),
    (
        "gas_fuel_system_rate_per_kw",
        "what does a gas fuel system cost per kW it serves",
    ),
    (
        "wheelhouse_accom_lump",
        "what do the wheelhouse, crew spaces, navigation and controls cost as one lump",
    ),
    (
        "tug_hull_steel_rate",
        "what does the pusher's hull steel, fabricated and erected, cost per t",
    ),
    (
        "tug_outfitting_lump",
        "what does the outfit of the pusher cost as one lump",
    ),
    (
        "yard_margin_fraction",
        "what share of the subtotal do engineering, class, trials and the yard's margin take",
    ),
    (
        "delivery_lump",
        "what do the delivery voyage or the heavy lift of one unit cost",
    ),
];

/// What a rate is when it is a default, but not the built-in Defaults Profile's (issue #1105, part 2):
/// a Design made with another profile, such as the cited example rates.
pub const PROFILE_RATE_BASIS: &str = "a default from a Defaults Profile other than the built-in one (such as examples/dry-bulk-cost-rates.profile.json, the cited rates): its basis is in that profile; `ovd schema --profile <file>` prints it";

/// Every rate a dry-bulk budget reads, with its status and basis (issue #1105): `PLACEHOLDER` and its
/// open question while it is the built-in Defaults Profile's, `profile rate` when it is the default of
/// another profile, `user rate` once typed. With a tug the budget reads the tug's hull steel rate and
/// outfitting lump; without one, the item rates of the hull's own stern.
fn dry_bulk_rate_bases(option: &DesignOption, tug: bool) -> Value {
    let skip: &[&str] = if tug {
        &[
            "genset_rate_per_kwe",
            "machinery_steel_rate",
            "deckhouse_rate_per_m2",
            "gas_fuel_system_rate_per_kw",
        ]
    } else {
        &["tug_hull_steel_rate", "tug_outfitting_lump"]
    };
    let built_in: Value =
        serde_json::from_str(crate::Profile::built_in_text()).unwrap_or(Value::Null);
    let rows: Vec<Value> = DRY_BULK_RATE_QUESTIONS
        .iter()
        .filter(|(name, _)| !skip.contains(name))
        .map(|(name, question)| {
            let input = option.input(name);
            let typed = input.is_some_and(|i| i.source != Source::Default);
            let built_in_value =
                input.is_none_or(|i| i.value == built_in["inputs"][name]["default"]);
            let (status, basis) = if typed {
                ("user rate", COST_RATES_BASIS_USER.to_string())
            } else if !built_in_value {
                ("profile rate", PROFILE_RATE_BASIS.to_string())
            } else {
                (
                    "PLACEHOLDER",
                    format!(
                        "PLACEHOLDER: the Defaults Profile's rate, not from a cited source. \
                         Open question: {question}, by a cited source with its date and currency?"
                    ),
                )
            };
            // A tug hull steel rate of none is the hull steel rate.
            let rate = match input.and_then(|i| i.value.as_f64()) {
                None if *name == "tug_hull_steel_rate" => option
                    .input("hull_steel_rate")
                    .and_then(|i| i.value.as_f64()),
                r => r,
            };
            json!({
                "rate_input": name,
                "rate": rate,
                "status": status,
                "basis": basis,
            })
        })
        .collect();
    Value::Array(rows)
}

/// The tug of a dry-bulk Formation, priced on its own design (issue #1105, part 2): what the budget
/// reads from the Formation results and the tug inputs.
struct TugDesign {
    /// The installed power (kW): the typed `tug_installed_power_kw`, or the power the Formation sized.
    propulsion_kw: Option<f64>,
    /// The battery energy (kWh): 0 for a Power Source with no battery, `tug_battery_energy_kwh` when
    /// typed, else none (the core's default stays).
    battery_kwh: Option<f64>,
    /// A pusher's L, B and moulded depth (m); none for an ATB tug or a towing tug, which the pusher
    /// steel figure is not given for.
    pusher_lbd: Option<(f64, f64, f64)>,
}

/// The tug's own design figures, from the Formation results (`formation.tug`), which only an Option
/// that includes its tug has.
fn tug_design_of(option: &DesignOption, results: &Value) -> TugDesign {
    let t = &results["formation"]["tug"];
    let kind = option
        .input("formation")
        .and_then(|i| i.value.get("kind"))
        .and_then(Value::as_str);
    let pusher = matches!(kind, Some("pushed_barge" | "pushed_convoy"));
    let battery = option
        .input("tug_power_source")
        .and_then(|i| i.value.as_str())
        .map(|p| crate::vdesign::BATTERY_POWER_SOURCES.contains(&p));
    let battery_kwh = match battery {
        Some(false) if t.is_object() => Some(0.0),
        Some(true) if t.is_object() => option
            .input("tug_battery_energy_kwh")
            .and_then(|i| i.value.as_f64()),
        _ => None,
    };
    let lbd = (
        t["length_m"].as_f64(),
        t["beam_m"].as_f64(),
        t["depth_m"].as_f64(),
    );
    TugDesign {
        propulsion_kw: t["installed_power_kw"].as_f64(),
        battery_kwh,
        pusher_lbd: match lbd {
            (Some(l), Some(b), Some(d)) if pusher => Some((l, b, d)),
            _ => None,
        },
    }
}

/// How the pusher's hull steel was found (issue #1105, part 2), for the results.
fn tug_steel_json((l, b, d): (f64, f64, f64), mass_t: f64) -> Value {
    json!({
        "method": "W = 0.15 x L x B x D (t; L, B, D in m; D <= 3.7 m)",
        "coefficient_t_per_m3": ovd_core::barge_cost::PUSHER_STEEL_T_PER_M3,
        "max_depth_m": ovd_core::barge_cost::PUSHER_STEEL_MAX_DEPTH_M,
        "length_m": l,
        "beam_m": b,
        "depth_m": d,
        "mass_t": mass_t,
        "status": "cited",
        "source": "Hekkenberg 2013, Inland Ships for Efficient Transport Chains (PhD thesis, TU Delft), p. 57, quoting the Germanischer Lloyd 2006 inland rules, Pt B, Ch 4, Sec 2, par 5.2: 0.15 x LBD for a depth of 3.7 m or less (docs/research/dry-bulk-cost-rates.md, section 10)",
        "dimensions_basis": "the Formation's pusher (`formation.tug`): its length, beam and draught, typed or sized for its power",
        "depth_status": "PLACEHOLDER",
        "depth_basis": "PLACEHOLDER: the draught plus 1.0 m, an estimate with no source; OVD has no pusher depth input. Open question: what is the moulded depth of the pusher, from a built pusher or a yard drawing?",
    })
}

/// What each tug line prices (issue #1105, part 2), in the order of the tug breakdown: (item, rate
/// input, quantity unit, quantity key of `masses` or none for a lump, what the quantity is).
const TUG_BASES: [(&str, &str, &str, Option<&str>, &str); 5] = [
    (
        "hull_steel",
        "tug_hull_steel_rate",
        "t",
        Some("tug_hull_steel_t"),
        "A pusher's hull steel: 0.15 x L x B x D of the Formation's pusher (`tug_steel`). An ATB tug or a \
         towing tug keeps the core's default mass.",
    ),
    (
        "battery",
        "battery_rate_per_kwh",
        "kWh",
        Some("battery_kwh"),
        "The tug's battery energy: 0 for a Power Source with no battery; `tug_battery_energy_kwh` when \
         typed; else the core's default.",
    ),
    (
        "propulsion",
        "propulsion_rate_per_kw",
        "kW",
        Some("propulsion_kw"),
        "The tug's installed power, every propulsor together (`formation.tug.installed_power_kw`: the \
         typed tug_installed_power_kw, or the power the Formation sized).",
    ),
    (
        "wheelhouse_accommodation",
        "wheelhouse_accom_lump",
        "unit",
        None,
        "One lump per tug.",
    ),
    (
        "outfitting",
        "tug_outfitting_lump",
        "unit",
        None,
        "One lump per tug.",
    ),
];

/// The budget of a dry-bulk barge (issue #1105): the hold items, priced on the design's own
/// quantities, then the shared items. The tug is priced on its own design where the Option includes
/// it (part 2): its installed power, its battery, and a pusher's hull steel from its L x B x D; what the
/// design does not give keeps the core's default. A self-propelled hull has its own battery energy and
/// Installed Power.
fn dry_bulk_cost_of(option: &DesignOption, results: &Value) -> Value {
    let masses = &results["cost_masses"];
    let (Some(q), Some(mut dry_rates), Some(mut rates)) = (
        dry_bulk_quantities_of(masses),
        dry_bulk_rates_of(option),
        rates_of(option),
    ) else {
        return Value::Null;
    };
    dry_rates.tug_hull_steel_rate = tug_hull_steel_rate_of(option, rates.hull_steel_rate);
    let covered = option.input("hold_covering").and_then(|i| i.value.as_str()) != Some("open");
    let split = has_deckhouse(masses).then(|| lump_split_json(rates.wheelhouse_accom_lump));
    if split.is_some() {
        rates.wheelhouse_accom_lump *= WHEELHOUSE_NAV_SHARE_OF_LUMP;
    }
    let tug = has_tug(option);
    let mut inputs = BargeCostInputs::default();
    let mut from_design: Vec<&str> = Vec::new();
    let mut tug_steel = Value::Null;
    let mut tug_checks = Vec::new();
    if tug {
        let d = tug_design_of(option, results);
        if let Some(kw) = d.propulsion_kw {
            inputs.propulsion_kw = kw;
            from_design.push("propulsion_kw");
        }
        if let Some(kwh) = d.battery_kwh {
            inputs.battery_kwh = kwh;
            from_design.push("battery_kwh");
        }
        if let Some((l, b, depth)) = d.pusher_lbd {
            inputs.tug_hull_steel_t = ovd_core::barge_cost::pusher_hull_steel_t(l, b, depth);
            from_design.push("tug_hull_steel_t");
            tug_steel = tug_steel_json((l, b, depth), inputs.tug_hull_steel_t);
            tug_checks = dry_bulk_cost::pusher_steel_checks(depth);
        }
    } else {
        let power = &results["powering"];
        if let Some(kw) = power["installed_power_kw"].as_f64() {
            inputs.propulsion_kw = kw;
            inputs.battery_kwh = power["battery_energy_kwh"].as_f64().unwrap_or(0.0);
            from_design.extend(["battery_kwh", "propulsion_kw"]);
        }
    }
    let Some((lines, items)) = items_of(option, results, tug) else {
        return Value::Null;
    };
    match dry_bulk_cost::compute_with_items(&q, &dry_rates, covered, &inputs, &rates, tug, &lines) {
        Ok(mut r) => {
            r.checks.extend(tug_checks);
            let date = option
                .input("price_base_date")
                .and_then(|i| i.value.as_str());
            let hatch_area = if covered {
                q.hatch_opening_area_m2
            } else {
                0.0
            };
            let mut m = dry_bulk_masses_json(&q, hatch_area, &inputs, &from_design);
            m["steel"] = Value::Null;
            let mut v = result_json(&r, &m, tug, rates_kind(option), date);
            let rate = [
                rates.hull_steel_rate,
                dry_rates.hatch_cover_rate,
                dry_rates.hold_coating_rate,
                dry_rates.bulk_outfit_rate,
            ];
            v["hold_items"] = Value::Array(
                HOLD_BASES
                    .iter()
                    .enumerate()
                    .map(|(i, (item, input, unit, key, basis))| {
                        json!({
                            "item": item,
                            "quantity": m["masses"][*key],
                            "unit": unit,
                            "rate": rate[i],
                            "rate_input": input,
                            "rate_unit": format!("per {unit}"),
                            "quantity_basis": basis,
                        })
                    })
                    .collect(),
            );
            v["rate_bases"] = dry_bulk_rate_bases(option, tug);
            if tug {
                let tug_rate = [
                    dry_rates.tug_hull_steel_rate,
                    rates.battery_rate_per_kwh,
                    rates.propulsion_rate_per_kw,
                    rates.wheelhouse_accom_lump,
                    rates.tug_outfitting_lump,
                ];
                v["tug_items"] = Value::Array(
                    TUG_BASES
                        .iter()
                        .zip(tug_rate)
                        .map(|((item, input, unit, key, basis), rate)| {
                            json!({
                                "item": item,
                                "quantity": key.map_or(json!(1.0), |k| m["masses"][k].clone()),
                                "unit": unit,
                                "rate": rate,
                                "rate_input": input,
                                "rate_unit": format!("per {unit}"),
                                "quantity_from_design": key.is_some_and(|k| from_design.contains(&k)),
                                "quantity_basis": basis,
                            })
                        })
                        .collect(),
                );
                v["tug_steel"] = tug_steel;
            }
            with_split(with_items(v, items), split)
        }
        Err(_) => Value::Null,
    }
}

/// The quantities and the tug and powering figures of a dry-bulk barge, as `result_json` reads them.
/// `hatch_area` is the hatch opening of a covered hold, 0 for an open one.
fn dry_bulk_masses_json(
    q: &DryBulkQuantities,
    hatch_area: f64,
    m: &BargeCostInputs,
    from_design: &[&str],
) -> Value {
    let all = [
        ("hull_steel_t", q.hull_steel_t),
        ("outfit_t", q.outfit_t),
        ("hatch_cover_area_m2", hatch_area),
        ("hold_surface_m2", q.hold_surface_m2),
        ("tug_hull_steel_t", m.tug_hull_steel_t),
        ("battery_kwh", m.battery_kwh),
        ("propulsion_kw", m.propulsion_kw),
    ];
    let design: Vec<&str> = [
        "hull_steel_t",
        "outfit_t",
        "hatch_cover_area_m2",
        "hold_surface_m2",
    ]
    .into_iter()
    .chain(from_design.iter().copied())
    .collect();
    let core_default: Vec<&str> = all
        .iter()
        .map(|(n, _)| *n)
        .filter(|n| !design.contains(n))
        .collect();
    json!({
        "masses": all.iter().map(|(n, v)| ((*n).to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
        "from_design": design,
        "core_default": core_default,
    })
}

/// A deckhouse Option's results say how the wheelhouse and accommodation lump was split (issue #779).
fn with_split(mut v: Value, split: Option<Value>) -> Value {
    if let (Some(split), Some(o)) = (split, v.as_object_mut()) {
        o.insert("wheelhouse_accommodation_split".to_string(), split);
    }
    v
}

/// The budget with its `items` (issue #773): what each item line of a self-propelled hull prices, and
/// whether its rate is an example rate. A Formation with a tug has none, and no `items` key.
fn with_items(mut v: Value, items: Value) -> Value {
    if !items.is_null() {
        v["items"] = items;
    }
    v
}

/// Whether the Option's Formation has a tug: every one but `self_propelled`.
fn has_tug(option: &DesignOption) -> bool {
    let kind = option
        .input("formation")
        .and_then(|i| i.value.get("kind"))
        .and_then(Value::as_str);
    kind != Some("self_propelled")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Issue #773: the machinery steel line reads the stern block mass's machinery steel (the
    /// engine-room steel and the seats) when the results hold it, and 0 when they do not.
    /// Label: sourced - hand sum: 15.2560044 + 2.96562 = 18.2216244 t (the two figures are the
    /// machinery steel test's hand sums for two Cat 3512C, used here as plain inputs).
    #[test]
    fn the_machinery_steel_quantity_is_the_room_steel_and_the_seats_or_zero() {
        let mut r = json!({ "cost_masses": { "stern_items": { "genset_kwe": 3150.0 } } });
        let q = item_quantities_of(&r);
        assert_eq!(q.machinery_steel_t, 0.0);
        assert_eq!(q.genset_kwe, 3150.0);
        assert_eq!((q.deckhouse_area_m2, q.gas_fuel_system_kw), (0.0, 0.0));
        r["stern_block_mass"] = json!({
            "machinery_steel": { "engine_room_steel_t": 15.2560044, "seats_t": 2.96562 }
        });
        let q = item_quantities_of(&r);
        assert!((q.machinery_steel_t - 18.2216244).abs() < 1e-9);
    }
}
