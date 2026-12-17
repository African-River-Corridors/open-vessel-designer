//! Bottom-up ATB unit cost (cargo barge + electric pusher tug). Port of `core/barge_cost.py`.
//!
//! Rates are data, not code. The core does no I/O: a user's rates file is read by the caller and
//! passed in as text (`parse_flat_yaml` then `BargeCostRates::from_mapping`). With no rates given,
//! `compute` uses the example rates file, compiled in.
//!
//! Python traps copied here: `sum()` of floats is compensated (Neumaier), `round()` is half to
//! even and returns an `int` of any size (and raises for inf and nan), and `min` returns the first
//! of equal items.

use crate::checks::Check;
use crate::pyint::{self, PyInt, RoundError};
use crate::pystr;
use crate::text;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// `barge_cost_rates.example.yaml`, the illustrative rates (not market quotes).
pub const EXAMPLE_RATES_TEXT: &str =
    include_str!("../../../examples/barge_cost_rates.example.yaml");

/// Mass-model inputs (t, kWh, kW). Defaults are the Python dataclass defaults.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct BargeCostInputs {
    pub hull_steel_t: f64,
    pub wing_plate_t: f64,
    pub weather_shield_t: f64,
    pub tank_shell_t: f64,
    pub tank_supports_t: f64,
    pub insulation_t: f64,
    pub piping_machinery_t: f64,
    pub outfitting_t: f64,
    pub tug_hull_steel_t: f64,
    pub battery_kwh: f64,
    pub propulsion_kw: f64,
}

impl Default for BargeCostInputs {
    fn default() -> Self {
        Self {
            hull_steel_t: 253.2,
            wing_plate_t: 40.3,
            weather_shield_t: 50.1,
            tank_shell_t: 215.6,
            tank_supports_t: 64.7,
            insulation_t: 25.9,
            piping_machinery_t: 32.9,
            outfitting_t: 28.8,
            tug_hull_steel_t: 115.0,
            battery_kwh: 620.0,
            propulsion_kw: 230.0,
        }
    }
}

/// Fabrication and supply rates. No defaults: every rate comes from data you supply.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct BargeCostRates {
    pub hull_steel_rate: f64,
    pub tank_shell_rate: f64,
    pub tank_supports_rate: f64,
    pub insulation_rate: f64,
    pub piping_rate: f64,
    pub outfitting_rate: f64,
    pub cargo_system_lump: f64,
    pub paint_anodes_misc: f64,
    pub battery_rate_per_kwh: f64,
    pub propulsion_rate_per_kw: f64,
    pub wheelhouse_accom_lump: f64,
    pub tug_outfitting_lump: f64,
    pub yard_margin_fraction: f64,
    pub delivery_lump: f64,
    pub currency: String,
}

/// Why `from_mapping` failed: a Python exception class name and its `str()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappingError {
    pub type_name: &'static str,
    pub message: String,
}

impl MappingError {
    fn value(message: String) -> Self {
        Self {
            type_name: "ValueError",
            message,
        }
    }
}

/// A value in a rates mapping: what Python's `float(v)` and `str(v)` are applied to.
#[derive(Debug, Clone, PartialEq)]
pub enum MappingValue {
    Int(i64),
    /// A Python `int` too big for `i64`: its exact decimal digits, as `str(v)` prints them.
    BigInt(String),
    Float(f64),
    Text(String),
}

impl MappingValue {
    /// `float(v)`. The error is the exception Python raises: `OverflowError` for an int too big
    /// for a float, `ValueError` for text that is not a number.
    fn to_float(&self) -> Result<f64, MappingError> {
        match self {
            MappingValue::Int(i) => Ok(*i as f64),
            MappingValue::BigInt(d) => match d.parse::<f64>() {
                Ok(f) if f.is_finite() => Ok(f),
                _ => Err(MappingError {
                    type_name: "OverflowError",
                    message: "int too large to convert to float".to_string(),
                }),
            },
            MappingValue::Float(f) => Ok(*f),
            MappingValue::Text(s) => pystr::parse_float(s).ok_or_else(|| {
                MappingError::value(format!(
                    "could not convert string to float: {}",
                    pystr::repr_str(s)
                ))
            }),
        }
    }

    /// `str(v)`.
    fn to_text(&self) -> String {
        match self {
            MappingValue::Int(i) => i.to_string(),
            MappingValue::BigInt(d) => d.clone(),
            MappingValue::Float(f) => crate::pyfmt::py_str(*f),
            MappingValue::Text(s) => s.clone(),
        }
    }
}

/// The 14 numeric rate names, in the dataclass field order, then `currency`.
const RATE_NAMES: [&str; 14] = [
    "hull_steel_rate",
    "tank_shell_rate",
    "tank_supports_rate",
    "insulation_rate",
    "piping_rate",
    "outfitting_rate",
    "cargo_system_lump",
    "paint_anodes_misc",
    "battery_rate_per_kwh",
    "propulsion_rate_per_kw",
    "wheelhouse_accom_lump",
    "tug_outfitting_lump",
    "yard_margin_fraction",
    "delivery_lump",
];

impl BargeCostRates {
    /// `BargeCostRates.from_mapping`. Errors are the exceptions Python raises.
    pub fn from_mapping(data: &[(String, MappingValue)]) -> Result<Self, MappingError> {
        let is_name = |k: &str| k == "currency" || RATE_NAMES.contains(&k);
        let mut unknown: Vec<&str> = data
            .iter()
            .map(|(k, _)| k.as_str())
            .filter(|k| !is_name(k))
            .collect();
        unknown.sort_unstable();
        unknown.dedup();
        if !unknown.is_empty() {
            return Err(MappingError::value(format!(
                "unknown barge cost rate key(s): {}",
                pystr::repr_str_list(&unknown)
            )));
        }
        let mut missing: Vec<&str> = RATE_NAMES
            .iter()
            .copied()
            .filter(|n| !data.iter().any(|(k, _)| k == n))
            .collect();
        missing.sort_unstable();
        if !missing.is_empty() {
            return Err(MappingError::value(format!(
                "missing barge cost rate key(s): {}",
                pystr::repr_str_list(&missing)
            )));
        }
        // Convert in mapping order, so the first bad value is the one reported.
        let mut rates = Self {
            hull_steel_rate: 0.0,
            tank_shell_rate: 0.0,
            tank_supports_rate: 0.0,
            insulation_rate: 0.0,
            piping_rate: 0.0,
            outfitting_rate: 0.0,
            cargo_system_lump: 0.0,
            paint_anodes_misc: 0.0,
            battery_rate_per_kwh: 0.0,
            propulsion_rate_per_kw: 0.0,
            wheelhouse_accom_lump: 0.0,
            tug_outfitting_lump: 0.0,
            yard_margin_fraction: 0.0,
            delivery_lump: 0.0,
            currency: "USD".to_string(),
        };
        for (key, value) in data {
            if key == "currency" {
                rates.currency = value.to_text();
                continue;
            }
            let x = value.to_float()?;
            match key.as_str() {
                "hull_steel_rate" => rates.hull_steel_rate = x,
                "tank_shell_rate" => rates.tank_shell_rate = x,
                "tank_supports_rate" => rates.tank_supports_rate = x,
                "insulation_rate" => rates.insulation_rate = x,
                "piping_rate" => rates.piping_rate = x,
                "outfitting_rate" => rates.outfitting_rate = x,
                "cargo_system_lump" => rates.cargo_system_lump = x,
                "paint_anodes_misc" => rates.paint_anodes_misc = x,
                "battery_rate_per_kwh" => rates.battery_rate_per_kwh = x,
                "propulsion_rate_per_kw" => rates.propulsion_rate_per_kw = x,
                "wheelhouse_accom_lump" => rates.wheelhouse_accom_lump = x,
                "tug_outfitting_lump" => rates.tug_outfitting_lump = x,
                "yard_margin_fraction" => rates.yard_margin_fraction = x,
                _ => rates.delivery_lump = x,
            }
        }
        Ok(rates)
    }
}

/// `parse_flat_yaml`: `key: value` lines, `#` comments and blank lines; anything else is an
/// error. Values stay text. Pairs come back in file order.
pub fn parse_flat_yaml(text: &str) -> Result<Vec<(String, String)>, String> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (index, raw) in pystr::splitlines(text).into_iter().enumerate() {
        let n = index + 1;
        let before_hash = raw.split('#').next().unwrap_or("");
        let line = pystr::rstrip(before_hash);
        if pystr::strip(line).is_empty() {
            continue;
        }
        let (key, sep, value) = match line.split_once(':') {
            Some((k, v)) => (k, true, v),
            None => (line, false, ""),
        };
        let key = pystr::strip(key);
        let value = pystr::strip(value).trim_matches(['\'', '"']);
        let starts_with_space = raw.chars().next().is_some_and(pystr::is_space);
        if !sep
            || key.is_empty()
            || value.is_empty()
            || starts_with_space
            || !pystr::is_identifier(key)
        {
            return Err(format!(
                "rates file line {n}: expected flat 'key: value', got {}",
                pystr::repr_str(raw)
            ));
        }
        if out.iter().any(|(k, _)| k == key) {
            return Err(format!(
                "rates file line {n}: duplicate key {}",
                pystr::repr_str(key)
            ));
        }
        out.push((key.to_string(), value.to_string()));
    }
    Ok(out)
}

/// `load_rates` for the built-in case (`rates=None`): the compiled-in example rates.
pub fn example_rates() -> Result<BargeCostRates, String> {
    let pairs = parse_flat_yaml(EXAMPLE_RATES_TEXT)?;
    let mapping: Vec<(String, MappingValue)> = pairs
        .into_iter()
        .map(|(k, v)| (k, MappingValue::Text(v)))
        .collect();
    BargeCostRates::from_mapping(&mapping).map_err(|e| e.message)
}

/// Unit cost and its parts. Rounded money is whole currency units: a Python `int`, so [`PyInt`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct BargeCostResult {
    pub barge_breakdown: Vec<(&'static str, PyInt)>,
    pub tug_breakdown: Vec<(&'static str, PyInt)>,
    pub barge_subtotal: PyInt,
    pub tug_subtotal: PyInt,
    pub yard_margin: PyInt,
    pub delivery: f64,
    pub unit_total: PyInt,
    pub checks: Vec<Check>,
    pub rates: BargeCostRates,
}

impl BargeCostResult {
    pub fn ok(&self) -> bool {
        crate::checks::all_ok(&self.checks)
    }
}

/// Python 3.12 `sum()` over floats: Neumaier compensated summation.
fn py_sum(values: &[f64]) -> f64 {
    let mut total = 0.0_f64;
    let mut compensation = 0.0_f64;
    for &x in values {
        let t = total + x;
        if libm::fabs(total) >= libm::fabs(x) {
            compensation += (total - t) + x;
        } else {
            compensation += (x - t) + total;
        }
        total = t;
    }
    if compensation != 0.0 && compensation.is_finite() {
        total += compensation;
    }
    total
}

/// Why `compute` failed: the exception Python's `round()` raises on a result that is nan or infinite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComputeError(pub RoundError);

impl ComputeError {
    /// The Python exception class name (`ValueError` or `OverflowError`).
    pub fn type_name(self) -> &'static str {
        self.0.type_name()
    }

    /// `str(exception)`.
    pub fn message(self) -> &'static str {
        self.0.message()
    }
}

/// Every priced mass is there (issue #404; it tested only the tank shell and the hull steel): the
/// masses every gas barge has are positive, and the ones a design may lack (a wing plate, a weather
/// shield, a battery, propulsion, a tug hull) are zero or more. A NaN fails.
fn masses_present(inp: &BargeCostInputs) -> bool {
    let required = [
        inp.hull_steel_t,
        inp.tank_shell_t,
        inp.tank_supports_t,
        inp.insulation_t,
        inp.piping_machinery_t,
        inp.outfitting_t,
    ];
    let optional = [
        inp.wing_plate_t,
        inp.weather_shield_t,
        inp.tug_hull_steel_t,
        inp.battery_kwh,
        inp.propulsion_kw,
    ];
    required.iter().all(|m| *m > 0.0) && optional.iter().all(|m| *m >= 0.0)
}

fn py_round(x: f64) -> Result<PyInt, ComputeError> {
    pyint::round(x).map_err(ComputeError)
}

/// `compute`: unit cost from the masses in `inp` and the `rates`. Fails where Python's `round()`
/// raises: a nan or infinite figure (a rate of `nan` or `inf`, or a mass so large the cost overflows).
pub fn compute(
    inp: &BargeCostInputs,
    rt: &BargeCostRates,
) -> Result<BargeCostResult, ComputeError> {
    compute_for(inp, rt, true)
}

/// [`compute`] for a Formation with a tug (`tug`) or without one (issue #403). With no tug there is
/// no tug breakdown: the tug's hull steel and outfitting lump are not costed, and the vessel's own
/// battery, propulsion and wheelhouse and accommodation are barge items.
pub fn compute_for(
    inp: &BargeCostInputs,
    rt: &BargeCostRates,
    tug: bool,
) -> Result<BargeCostResult, ComputeError> {
    compute_with_items(inp, rt, tug, &[])
}

/// The item rates of a self-propelled hull's own stern (spec 0011 D9, issue #773). Like every rate,
/// they are data, not code: the caller supplies them (the Defaults Profile holds example rates). They
/// are not part of [`BargeCostRates`], whose fixed key list is the rates file of the ATB budget: that
/// tug is a battery-electric pusher with none of these items.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ItemRates {
    /// Per kWe of installed genset rating (the reserve set included).
    pub genset_rate_per_kwe: f64,
    /// Per t of machinery steel: the engine-room steel and the engine seats of the stern block.
    pub machinery_steel_rate: f64,
    /// Per m2 of deckhouse deck area.
    pub deckhouse_rate_per_m2: f64,
    /// Per kW of the gas fuel system.
    pub gas_fuel_system_rate_per_kw: f64,
}

/// What the item rates price. Each is zero where the design has none of it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ItemQuantities {
    /// Installed genset rating (kWe): every set, the reserve included.
    pub genset_kwe: f64,
    /// Machinery steel (t).
    pub machinery_steel_t: f64,
    /// Deckhouse deck area (m2).
    pub deckhouse_area_m2: f64,
    /// The power the gas fuel system serves (kW).
    pub gas_fuel_system_kw: f64,
}

/// The item lines, in the order the breakdown lists them: quantity times rate. The propulsion line
/// stays per kW of installed propulsion power; the gensets that make the power are a line of their
/// own (spec 0011 sec. 7: the propulsion rate's basis is split).
pub fn item_lines(q: &ItemQuantities, r: &ItemRates) -> [(&'static str, f64); 4] {
    [
        ("gensets", q.genset_kwe * r.genset_rate_per_kwe),
        (
            "machinery_steel",
            q.machinery_steel_t * r.machinery_steel_rate,
        ),
        ("deckhouse", q.deckhouse_area_m2 * r.deckhouse_rate_per_m2),
        (
            "gas_fuel_system",
            q.gas_fuel_system_kw * r.gas_fuel_system_rate_per_kw,
        ),
    ]
}

/// [`compute_for`] with the item lines of the vessel's own stern ([`item_lines`]). They follow the
/// propulsion line when there is no tug; with a tug the Formation's hull has no stern block, so a
/// caller passes none.
pub fn compute_with_items(
    inp: &BargeCostInputs,
    rt: &BargeCostRates,
    tug: bool,
    items: &[(&'static str, f64)],
) -> Result<BargeCostResult, ComputeError> {
    let barge: Vec<(&'static str, f64)> = alloc::vec![
        (
            "hull_steel",
            (inp.hull_steel_t + inp.wing_plate_t + inp.weather_shield_t) * rt.hull_steel_rate,
        ),
        ("type_c_tanks", inp.tank_shell_t * rt.tank_shell_rate),
        ("tank_supports", inp.tank_supports_t * rt.tank_supports_rate),
        ("insulation", inp.insulation_t * rt.insulation_rate),
        ("cargo_system", rt.cargo_system_lump),
        ("piping_machinery", inp.piping_machinery_t * rt.piping_rate),
        ("outfitting", inp.outfitting_t * rt.outfitting_rate),
        ("paint_anodes_misc", rt.paint_anodes_misc),
    ];
    let checks = alloc::vec![
        Check::new(
            "masses_positive",
            masses_present(inp),
            text!("check-masses-positive", "mass-model inputs present")
        ),
        Check::with_severity(
            "no_reliquefaction_in_scope",
            true,
            text!(
                "check-no-reliquefaction-in-scope",
                "cargo system excludes reliquefaction and nitrogen plant per the \
                 pressure-accumulation operating concept"
            ),
            "warning",
        ),
        Check::with_severity(
            "fabrication_rates_are_estimates",
            false,
            text!(
                "check-fabrication-rates-are-estimates",
                "fabrication/supply rates are user-supplied estimates; replace them with \
                 yard quotes before relying on the total"
            ),
            "warning",
        ),
    ];
    assemble_with_items(barge, inp, rt, tug, items, checks)
}

/// The budget from the barge items of one containment: the part every containment shares. The
/// powering items (battery, propulsion, wheelhouse and accommodation) are the tug's when there is a
/// tug and the vessel's own when there is not; the yard margin and the delivery follow. The caller
/// gives the barge items and the checks of its containment (issue #334).
pub fn assemble(
    barge: Vec<(&'static str, f64)>,
    inp: &BargeCostInputs,
    rt: &BargeCostRates,
    tug: bool,
    checks: Vec<Check>,
) -> Result<BargeCostResult, ComputeError> {
    assemble_with_items(barge, inp, rt, tug, &[], checks)
}

/// The steel mass of a pusher's hull per m³ of L x B x D (t/m³), for a hull up to
/// [`PUSHER_STEEL_MAX_DEPTH_M`] deep: Hekkenberg 2013 (PhD thesis, TU Delft, ISBN 978-94-6186-099-6),
/// p. 57, quoting the Germanischer Lloyd 2006 inland rules (Pt B, Ch 4, Sec 2, par 5.2), "a steel weight
/// of 0.15 * LBD for vessels with a depth of 3.7 m or less"; p. 76, "irrespective of ship type". Within
/// 10 % of the one built pusher checked (`docs/research/dry-bulk-cost-rates.md`, section 10). Concept
/// design only: a class steel figure, not a steel take-off (issue #1105).
pub const PUSHER_STEEL_T_PER_M3: f64 = 0.15;

/// The deepest hull (m) the [`PUSHER_STEEL_T_PER_M3`] figure is given for.
pub const PUSHER_STEEL_MAX_DEPTH_M: f64 = 3.7;

/// A pusher's hull steel mass (t) from its length, beam and moulded depth (m): W = 0.15 x L x B x D,
/// the cited figure of [`PUSHER_STEEL_T_PER_M3`]. Outside its depth range the caller warns.
pub fn pusher_hull_steel_t(length_m: f64, beam_m: f64, depth_m: f64) -> f64 {
    PUSHER_STEEL_T_PER_M3 * length_m * beam_m * depth_m
}

/// [`assemble`] with the item lines of the vessel's own stern (issue #773): with no tug they follow
/// the propulsion line; with a tug they are the barge's (a caller passes none: the barge of a tug
/// Formation has no stern block).
pub fn assemble_with_items(
    barge: Vec<(&'static str, f64)>,
    inp: &BargeCostInputs,
    rt: &BargeCostRates,
    tug: bool,
    items: &[(&'static str, f64)],
    checks: Vec<Check>,
) -> Result<BargeCostResult, ComputeError> {
    assemble_with_tug_rate(barge, inp, rt, rt.hull_steel_rate, tug, items, checks)
}

/// [`assemble_with_items`] with the tug's hull steel priced at `tug_hull_steel_rate` per t, not at the
/// barge's hull steel rate (issue #1105: a pusher hull costs more per t than a barge hull).
pub fn assemble_with_tug_rate(
    mut barge: Vec<(&'static str, f64)>,
    inp: &BargeCostInputs,
    rt: &BargeCostRates,
    tug_hull_steel_rate: f64,
    tug: bool,
    items: &[(&'static str, f64)],
    checks: Vec<Check>,
) -> Result<BargeCostResult, ComputeError> {
    let battery = ("battery", inp.battery_kwh * rt.battery_rate_per_kwh);
    let propulsion = ("propulsion", inp.propulsion_kw * rt.propulsion_rate_per_kw);
    let wheelhouse = ("wheelhouse_accommodation", rt.wheelhouse_accom_lump);
    let tug: Vec<(&'static str, f64)> = if tug {
        barge.extend_from_slice(items);
        let mut rows = alloc::vec![("hull_steel", inp.tug_hull_steel_t * tug_hull_steel_rate)];
        rows.extend([battery, propulsion, wheelhouse]);
        rows.push(("outfitting", rt.tug_outfitting_lump));
        rows
    } else {
        barge.extend([battery, propulsion]);
        barge.extend_from_slice(items);
        barge.push(wheelhouse);
        Vec::new()
    };
    let barge_values: Vec<f64> = barge.iter().map(|(_, v)| *v).collect();
    let tug_values: Vec<f64> = tug.iter().map(|(_, v)| *v).collect();
    let b_sub = py_sum(&barge_values);
    let t_sub = py_sum(&tug_values);
    let margin = rt.yard_margin_fraction * (b_sub + t_sub);
    let total = b_sub + t_sub + margin + rt.delivery_lump;

    // Python builds these in this order, so the first figure that cannot round is the error.
    let round_all =
        |rows: &[(&'static str, f64)]| -> Result<Vec<(&'static str, PyInt)>, ComputeError> {
            rows.iter().map(|(k, v)| Ok((*k, py_round(*v)?))).collect()
        };
    Ok(BargeCostResult {
        barge_breakdown: round_all(&barge)?,
        tug_breakdown: round_all(&tug)?,
        barge_subtotal: py_round(b_sub)?,
        tug_subtotal: py_round(t_sub)?,
        yard_margin: py_round(margin)?,
        delivery: rt.delivery_lump,
        unit_total: py_round(total)?,
        checks,
        rates: rt.clone(),
    })
}
