//! The capital budget of a dry-bulk barge: the hold items, each a design quantity times a rate
//! (issue #1105).
//!
//! The quantities come from the design and nothing else. The engine gives a dry-bulk hull one
//! lightship figure (a fitted factor for a box hold, a build-up for a sloped hopper hold), so the hull
//! steel and the outfit are that lightship, less the stern block, split by the build-up's own outfit
//! factors (`bulk_piping_factor`, `bulk_outfitting_factor`). For a sloped hopper hold the split gives
//! back the build-up's steel and outfit; for a box hold it is an estimate, and a check says so. The
//! hatch covers are priced on the area of the hatch opening (the engine has no hatch cover mass), and
//! the hold coating on the inside surface of the holds. The rates are inputs. The yard margin, delivery
//! and the powering items are the ones every containment shares ([`barge_cost::assemble`]).

use alloc::vec::Vec;

use crate::barge_capacity::{BargeCapacityInputs, BargeCapacityResult};
use crate::barge_cost::{self, BargeCostInputs, BargeCostRates, BargeCostResult, ComputeError};
use crate::checks::Check;
use crate::text;

/// What the hold items are priced on.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct DryBulkQuantities {
    /// The hull steel (t): the lightship less the stern block, less the outfit.
    pub hull_steel_t: f64,
    /// The outfit (t): piping and outfitting, the build-up's factors times the hull steel.
    pub outfit_t: f64,
    /// The hatch opening (m²): the hold's top width along the cargo zone, which the coamings enclose.
    pub hatch_opening_area_m2: f64,
    /// The inside surface of the holds (m²): the inner bottom, the two sides and the two ends of each
    /// hold.
    pub hold_surface_m2: f64,
}

/// The rates of the hold items. Each is an input the user replaces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DryBulkCostRates {
    /// Hatch covers, per m² of hatch opening.
    pub hatch_cover_rate: f64,
    /// Hold coating, per m² of hold surface.
    pub hold_coating_rate: f64,
    /// Outfit, per t of outfit.
    pub bulk_outfit_rate: f64,
    /// The tug's hull steel, per t (issue #1105, part 2). A caller with no rate of its own for the
    /// tug passes the barge's hull steel rate, as the shared assembly prices it.
    pub tug_hull_steel_rate: f64,
}

/// The hull steel and outfit of a hull lightship (t), split by the build-up's outfit factors: the
/// build-up makes the lightship `steel x (1 + piping + outfitting)`.
pub fn split_lightship(hull_lightship_t: f64, piping: f64, outfitting: f64) -> (f64, f64) {
    let steel = hull_lightship_t / (1.0 + piping + outfitting);
    (steel, steel * (piping + outfitting))
}

/// The inside surface (m²) of `holds` equal holds in a cargo zone `length` long, each a trapezoid
/// `w_top` wide at the top, `w_bot` at the inner bottom and `height` high: the inner bottom, the two
/// sides along the length, and the two ends of each hold.
pub fn hold_surface_m2(w_top: f64, w_bot: f64, height: f64, length: f64, holds: i64) -> f64 {
    let half = (w_top - w_bot) / 2.0;
    let side = libm::sqrt(height * height + half * half);
    let section = 0.5 * (w_top + w_bot) * height;
    w_bot * length + 2.0 * side * length + 2.0 * holds.max(1) as f64 * section
}

/// The quantities of a dry-bulk hull's result and its inputs; `None` for a hull that is not dry bulk
/// (no hold geometry).
pub fn quantities(inp: &BargeCapacityInputs, r: &BargeCapacityResult) -> Option<DryBulkQuantities> {
    let w_top = r.hold_top_width_m?;
    let w_bot = r.hold_bottom_width_m?;
    let height = r.hold_height_m?;
    let length = r.cargo_zone_length_m?;
    let hull_lightship = r.lightship_t - crate::weights::total_mass(&r.stern_block_items);
    let (hull_steel_t, outfit_t) = split_lightship(
        hull_lightship,
        inp.bulk_piping_factor,
        inp.bulk_outfitting_factor,
    );
    Some(DryBulkQuantities {
        hull_steel_t,
        outfit_t,
        hatch_opening_area_m2: w_top * length,
        hold_surface_m2: hold_surface_m2(w_top, w_bot, height, length, inp.n_holds),
    })
}

/// The hold item lines, in the order the breakdown lists them: quantity times rate. `covered` is
/// whether the holds have hatch covers; an open hold has none to price.
pub fn lines(
    q: &DryBulkQuantities,
    dr: &DryBulkCostRates,
    rt: &BargeCostRates,
    covered: bool,
) -> Vec<(&'static str, f64)> {
    let hatch_area = if covered {
        q.hatch_opening_area_m2
    } else {
        0.0
    };
    alloc::vec![
        ("hull_steel", q.hull_steel_t * rt.hull_steel_rate),
        ("hatch_covers", hatch_area * dr.hatch_cover_rate),
        ("hold_coating", q.hold_surface_m2 * dr.hold_coating_rate),
        ("bulk_outfit", q.outfit_t * dr.bulk_outfit_rate),
        ("paint_anodes_misc", rt.paint_anodes_misc),
    ]
}

/// The budget of a dry-bulk barge: the hold items from `q` and `dr`, then the items every containment
/// shares, from `inp` (the tug and the powering) and `rt`, with the item lines of a self-propelled
/// hull's own stern ([`barge_cost::item_lines`]).
pub fn compute_with_items(
    q: &DryBulkQuantities,
    dr: &DryBulkCostRates,
    covered: bool,
    inp: &BargeCostInputs,
    rt: &BargeCostRates,
    tug: bool,
    items: &[(&'static str, f64)],
) -> Result<BargeCostResult, ComputeError> {
    let present = q.hull_steel_t > 0.0
        && q.outfit_t >= 0.0
        && q.hatch_opening_area_m2 > 0.0
        && q.hold_surface_m2 > 0.0
        && inp.tug_hull_steel_t >= 0.0
        && inp.battery_kwh >= 0.0
        && inp.propulsion_kw >= 0.0;
    let checks = alloc::vec![
        Check::new(
            "quantities_present",
            present,
            text!("check-hold-quantities-present", "hold quantities present"),
        ),
        Check::with_severity(
            "hull_steel_split_is_estimate",
            false,
            text!(
                "check-hull-steel-split-is-estimate",
                "the hull steel and outfit are the lightship split by the build-up's outfit \
                 factors, not a steel take-off; the hatch covers are priced on area, not mass"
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
    barge_cost::assemble_with_tug_rate(
        lines(q, dr, rt, covered),
        inp,
        rt,
        dr.tug_hull_steel_rate,
        tug,
        items,
        checks,
    )
}

/// The warnings of a pusher hull steel priced by [`barge_cost::pusher_hull_steel_t`] (issue #1105,
/// part 2): the depth it reads is the engine's estimate, not an input, and a hull deeper than
/// [`barge_cost::PUSHER_STEEL_MAX_DEPTH_M`] is outside the range the figure is given for.
pub fn pusher_steel_checks(depth_m: f64) -> Vec<Check> {
    alloc::vec![
        Check::with_severity(
            "pusher_depth_is_estimate",
            false,
            text!(
                "check-pusher-depth-is-estimate",
                "the pusher's moulded depth is its draught plus 1.0 m, an estimate with no source; \
                 the pusher hull steel (0.15 x L x B x D) follows it"
            ),
            "warning",
        ),
        Check::with_severity(
            "pusher_steel_depth_in_range",
            depth_m <= barge_cost::PUSHER_STEEL_MAX_DEPTH_M,
            text!(
                "check-pusher-steel-depth-in-range",
                "the pusher hull steel figure 0.15 x L x B x D is given for a depth of 3.7 m or \
                 less; a deeper pusher is outside its range"
            ),
            "warning",
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The split gives back the build-up: steel x (1 + piping + outfitting) is the lightship.
    /// Label: property.
    #[test]
    fn the_split_adds_back_to_the_lightship() {
        let (steel, outfit) = split_lightship(430.0, 0.04, 0.035);
        assert!((steel + outfit - 430.0).abs() < 1e-9);
        assert!((outfit - steel * 0.075).abs() < 1e-9);
        assert!((steel - 400.0).abs() < 1e-9);
    }

    /// A box hold (vertical sides) of 3 holds, 9.4 m wide, 3.3 m high and 66.9 m long.
    /// Label: sourced - hand sum: 9.4 x 66.9 + 2 x 3.3 x 66.9 + 2 x 3 x 9.4 x 3.3
    /// = 628.86 + 441.54 + 186.12 = 1256.52 m².
    #[test]
    fn a_box_hold_surface_is_its_floor_sides_and_ends() {
        let s = hold_surface_m2(9.4, 9.4, 3.3, 66.9, 3);
        assert!((s - 1256.52).abs() < 1e-9, "{s}");
    }

    /// A sloped side is longer than the hold height: (3, 4, 5) with a 6 m drop in width.
    /// Label: sourced - hand sum: floor 4 x 10 = 40, sides 2 x 5 x 10 = 100, ends 2 x 1 x 0.5 x
    /// (10 + 4) x 4 = 56; 196 m².
    #[test]
    fn a_sloped_side_is_priced_on_its_slope_length() {
        let s = hold_surface_m2(10.0, 4.0, 4.0, 10.0, 1);
        assert!((s - 196.0).abs() < 1e-9, "{s}");
    }

    fn rates() -> (DryBulkCostRates, BargeCostRates) {
        (
            DryBulkCostRates {
                hatch_cover_rate: 3.0,
                hold_coating_rate: 5.0,
                bulk_outfit_rate: 7.0,
                tug_hull_steel_rate: 11.0,
            },
            barge_cost::example_rates().unwrap(),
        )
    }

    /// Each hold line is its quantity times its rate, and an open hold prices no hatch covers.
    /// Label: property.
    #[test]
    fn each_line_is_its_quantity_times_its_rate() {
        let q = DryBulkQuantities {
            hull_steel_t: 100.0,
            outfit_t: 10.0,
            hatch_opening_area_m2: 20.0,
            hold_surface_m2: 30.0,
        };
        let (dr, rt) = rates();
        let covered = lines(&q, &dr, &rt, true);
        assert_eq!(
            covered,
            alloc::vec![
                ("hull_steel", 100.0 * rt.hull_steel_rate),
                ("hatch_covers", 60.0),
                ("hold_coating", 150.0),
                ("bulk_outfit", 70.0),
                ("paint_anodes_misc", rt.paint_anodes_misc),
            ]
        );
        let open = lines(&q, &dr, &rt, false);
        assert_eq!(open[1], ("hatch_covers", 0.0));
        let r =
            compute_with_items(&q, &dr, true, &BargeCostInputs::default(), &rt, true, &[]).unwrap();
        assert!(r.ok());
        assert_eq!(r.barge_breakdown.len(), 5);
        assert_eq!(r.tug_breakdown.len(), 5);
        // The tug's hull steel is priced at its own rate, not the barge's.
        let tug_steel = BargeCostInputs::default().tug_hull_steel_t * dr.tug_hull_steel_rate;
        assert_eq!(r.tug_breakdown[0].0, "hull_steel");
        assert_eq!(
            r.tug_breakdown[0].1,
            crate::pyint::round(tug_steel).unwrap()
        );
    }

    /// The pusher steel figure: 0.15 t per m³ of L x B x D.
    /// Label: sourced - hand sum: 0.15 x 20 x 8 x 3 = 72 t (the figure of Hekkenberg 2013, p. 57).
    #[test]
    fn a_pusher_hull_steel_is_0_15_t_per_m3_of_lbd() {
        let w = barge_cost::pusher_hull_steel_t(20.0, 8.0, 3.0);
        assert!((w - 72.0).abs() < 1e-9, "{w}");
    }

    /// A pusher deeper than 3.7 m is outside the figure's range: a warning, never an error.
    /// Label: property.
    #[test]
    fn a_pusher_deeper_than_3_7_m_warns() {
        let ok = |d: f64| {
            pusher_steel_checks(d)
                .iter()
                .find(|c| c.name == "pusher_steel_depth_in_range")
                .map(|c| (c.ok, c.severity.clone()))
                .unwrap()
        };
        assert_eq!(ok(3.7), (true, "warning".into()));
        assert_eq!(ok(3.71), (false, "warning".into()));
        assert!(
            pusher_steel_checks(4.0)
                .iter()
                .all(|c| c.severity == "warning")
        );
    }
}
