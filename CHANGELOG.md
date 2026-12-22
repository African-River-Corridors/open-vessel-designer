# Changelog

## Unreleased

## 0.3.1 (2026-12-22)

0.3.1 is a patch pre-release of Open Vessel Designer (OVD). It is published on GitHub only; it is not published to PyPI. It follows 0.3.0 (2026-10-30). Files saved by 0.3.0 still open. A file saved by 0.3.1 has `.vdesign` format version 4 and does not open in 0.3.0.

Highlights, since 0.3.0:

- Cost of a dry-bulk barge and its pusher (issue #1105). A dry-bulk barge has a capital budget, and its pusher is priced from its own design (installed power and hull steel), not from fixed defaults. Each rate is cited or marked as a placeholder. `examples/dry-bulk-cost-rates.profile.json` holds the cited rates; `ovd new --profile` and `ovd run --profile` use it.
- Setup and the Summary (spec 0017). A Start page and a step-by-step setup, a Summary view that is the first view, an Essentials / All inputs switch, plain wording in the app, and a "Calculating…" sign.
- Web app and command line only, English only, for now (issues #1094, #1095, ADR 0026). The desktop app is paused and removed; the app shows English only.
- Damage stability (spec 0012). The solver floods Flooded Volumes; a gas hull has one hold per tank in line; the damage cases are checked at 25, 50 and 75 % of flooding; a Damage stability view in the app; damage runs on demand. New Rule Set `adn-gas`.
- Hull steel (spec 0013). The gas hull's steel comes from a plate model, with the Rule Set `abs-steel-barges`, and it sets the lightship and the cost.
- Stern, deckhouse and crew (spec 0011). An Arrangement Style, a deckhouse sized from the rooms it holds, manning Rule Sets, gross tonnage, and IGC and MLC 2006 Rules for the stern.
- Resistance (issues #723, #735). A new input `resistance_method`. New Designs use `barge_form_factor`, checked against 22 published barge towing-tank points.
- Gas tanks and ships. The holding time of a Type C LNG tank (spec 0016), the cargo vent mast, air drafts per loading condition, and the forward house aft of the collision bulkhead (issue #1101).
- Speed. Gas damage cases run on worker threads, and loading conditions share the GZ curve.

Read this before you use this build:

- Results move for many designs. See the design-impact entries in `## Design changes`.
- The Service Area is a required input with no default (issue #925).
- Concept and preliminary design only. Results are not verified.

Calibration cases outside their band (issue #431). The same 15 cases (20 results) as in 0.3.0, with the same figures, are known for this release. Each is a held-out case, never used in a fit, that runs as a box barge because the core has no deck or pontoon model (`calibration/README.md`). No case has been investigated one by one, so each cause below is a likely cause, not confirmed.

- `cbc-1951-deck-195x35` (lightship -26.8 % against ±20 %): likely cause, not confirmed: a deck barge runs as a box hull, and the box k and box Cb may not carry over.
- `cbc-2762-deck-276x55` (lightship -20.4 % against ±20 %, deadweight +10.6 % against ±10 %): likely cause, not confirmed: a deck barge runs as a box hull, and the box k and box Cb may not carry over.
- `cbc-julius-deck-300x100` (deadweight +10.1 % against ±10 %): likely cause, not confirmed: a deck barge runs as a box hull, and the box k and box Cb may not carry over.
- `vl-deck-345ft` (deadweight +15.6 % against ±15 %): likely cause, not confirmed: a deck barge runs as a box hull, and the box k and box Cb may not carry over.
- `meb-dcb26-78x16.5` (deadweight +16.8 % against ±10 %): likely cause, not confirmed: a deck barge runs as a box hull, and the box k and box Cb may not carry over.
- `vl-pontoon-33.7x7.8x2.0` (lightship -45.6 % against ±30 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `vl-pontoon-30.0x11.2x2.5` (lightship -43.7 % against ±30 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `vl-pontoon-50.0x12.0x2.8` (lightship -44.4 % against ±30 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `vl-pontoon-80.0x24.0x5.0` (lightship -32.7 % against ±30 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `wilcarry-250-45x8` (lightship -39.7 % against ±20 %, deadweight +48.1 % against ±10 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `wilcarry-300-36x8` (lightship -45.3 % against ±20 %, deadweight +16.4 % against ±10 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `wilcarry-350-33x9.5` (lightship -61.8 % against ±30 %, deadweight +76.1 % against ±15 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `wilcarry-501-30x11.2` (lightship -33.9 % against ±20 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `wilcarry-1711-50x18.8` (lightship -28.9 % against ±20 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `wilcarry-1750-45x20` (lightship -47.1 % against ±20 %, deadweight +23.6 % against ±10 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.

Rule Sets released with 0.3.1 (27). From this release each listed file never changes; a fix is a new version. Every one is `draft`. "Blocking Rules unverified" counts the blocking Rules that have not been checked against the text of their source (from `ovd rules --provenance`).

| Rule Set | Version | Status | Rules | Blocking Rules unverified |
|---|---|---|---|---|
| `adn-tank` | 2.0.0 | draft | 18 | 0 |
| `normam-202` | 2.0.0 | draft | 8 | 0 |
| `adn-gas` | 1.0.0 | draft | 150 | 0 |
| `adn-gas` | 2.0.0 | draft | 158 | 4 |
| `es-trin-2025` | 2.0.0 | draft | 22 | 7 |
| `es-trin-2025` | 2.1.0 | draft | 30 | 15 |
| `es-trin-2025` | 2.2.0 | draft | 33 | 17 |
| `solas-v22` | 1.1.0 | draft | 3 | 0 |
| `solas-v22` | 2.0.0 | draft | 3 | 2 |
| `solas-ii-2` | 1.0.0 | draft | 2 | 0 |
| `abs-steel-barges` | 1.0.0 | draft | 34 | 0 |
| `igc-2g` | 3.0.0 | draft | 19 | 6 |
| `igc-2g` | 3.1.0 | draft | 22 | 9 |
| `igc-2g` | 3.2.0 | draft | 25 | 12 |
| `igc-2g` | 3.3.0 | draft | 28 | 12 |
| `igc-2g` | 4.0.0 | draft | 33 | 17 |
| `igc-2g` | 4.1.0 | draft | 36 | 19 |
| `igc-2g` | 4.2.0 | draft | 37 | 20 |
| `mlc-2006` | 1.0.0 | draft | 7 | 6 |
| `igc-tank-clearance` | 1.0.0 | draft | 2 | 0 |
| `liberia-man-001` | 1.0.0 | draft | 5 | 0 |
| `uk-msn-1868` | 1.0.0 | draft | 2 | 0 |
| `ccnr-rpn-19` | 1.0.0 | draft | 4 | 0 |
| `ovd` | 3.1.0 | draft | 49 | 25 |
| `ovd` | 3.2.0 | draft | 50 | 25 |
| `ovd` | 3.3.0 | draft | 51 | 26 |
| `ovd` | 3.4.0 | draft | 53 | 28 |


- App (issue #1090): the Summary says how many blocking Rules are not met and lists at most five, one per line and shortened at a word's end, each with a link to its row in the Checks panel or in the Rule checks view; "and N more" links to the Rule checks view. A group of views with one view (the Summary) shows one row of tabs.
- App (issue #1096): the "Calculating…" sign sits beside the Essentials / All inputs switch at the top of the Input panel, which stays in sight while the inputs scroll; with the Input panel hidden it shows in the views' tab row. Its line under the header is gone. It shows for every evaluation: an edit, Create, Open and an Option command. On the web, where the engine holds the page while it calculates, the sign is drawn before the run starts. Right after Create or Open the Summary says the Design is being calculated; while damage stability runs it says the answer may still change.
- App (issue #1097): the Summary view takes the full height of the main area. While it shows, the Outputs panel is closed unless the designer opens it there with the Outputs panel button; that choice is kept for the session, and "Show in Checks" still opens the panel. Every other view keeps the saved choice. Where the view is wide enough the Summary sets its three questions in two columns, and it leaves out the Principal strip, which repeated its numbers.
- A dry-bulk barge has a capital budget (issue #1105, part 1): `cost` is no longer null for a box hold or a sloped hopper hold. Each hold line is a design quantity times a rate: the hull steel and the outfit (the lightship less the stern block, split by the build-up's piping and outfitting factors), the hatch covers (the hatch opening of a covered hold), the hold coating (the inside surface of the holds), and the paint and anodes lump. Three new cost-rate inputs, `hatch_cover_rate` (per m2), `hold_coating_rate` (per m2) and `bulk_outfit_rate` (per t), default to 0 with a PLACEHOLDER basis until cited rates are found. The budget lists every rate it reads in `rate_bases`, each `PLACEHOLDER` with its open question or `user rate`, and traces each hold line in `hold_items`. The yard margin, delivery and tug come from the shared assembly; the tug keeps the core's default masses. The budget is outside the results hash, so no stored hash moves.
- A dry-bulk Formation's pusher is priced from its own design (issue #1105, part 2), not the core's 230 kW and 115 t defaults. The propulsion line is the tug's installed power (every propulsor together); the tug hull steel is 0.15 x L x B x D of the Formation's pusher, the figure Hekkenberg 2013 (p. 57) quotes from the Germanischer Lloyd 2006 inland rules for a depth of 3.7 m or less; a tug whose Power Source has no battery prices no battery, and a battery tug prices `tug_battery_energy_kwh` when typed. These are listed in `from_design`. The pusher depth is its draught plus 1.0 m, an estimate: a warning check says so, and another warns when the depth is over 3.7 m. A new cost-rate input, `tug_hull_steel_rate` (dry bulk with a tug only), prices the tug steel; none, the default, is the hull steel rate, as before. The budget traces each tug line in `tug_items` and the steel method in `tug_steel`; a default rate that is not the built-in profile's says `profile rate`. The cited rates of `docs/research/dry-bulk-cost-rates.yaml` ship as an example Defaults Profile, `examples/dry-bulk-cost-rates.profile.json`; the cost basis page says how to apply it. The built-in rates do not change, so gas and tank barge budgets do not move. The budget is outside the results hash, so no stored hash moves.
- A session call makes a Design from typed choices (issue #1079, spec 0017): one Option holds the typed inputs, every other input comes from the Defaults Profile, and the Design equals the one `ovd fill --as-new` makes from a short file of the same inputs. It is a Tauri command and a web session call, with one function each in the app. A second call lists the examples, as data in the core: one, the coastal LNG barge, 140 × 29 m. The app's screens, `ovd new` and New are unchanged.
- The app opens on a Start page after the first-run notice (issue #1080, spec 0017): "New Design, step by step", "Start from an example", "Open a Design file", and a link that opens the blank starter Design as before. The New button and its shortcut open the same page. The setup wizard asks for the Cargo, the Service Area, the Formation, the Hull and your own limits, one question to a step, with the schema's own limits, then makes the Design in one step. After Create the app runs damage stability once by itself where the Design says it has not been run.
- A Design made by Create counts as unsaved until you save it (issue #1080, a one-line change to the session call of #1079): the header shows "(unsaved)", New and a second Create ask before they discard it, and the web page warns before it closes. Ctrl+N and Ctrl+O wait while a dialog is open.
- App (issue #1081, spec 0017 D7): a Summary view is now the first view and the one shown when a Design is opened. It answers three questions from numbers the evaluation already holds: does it work (one verdict line, the scope sentence, the state of damage stability with a "Run damage stability" button), what did I get (cargo, draughts, freeboard, lightship, displacement, power and speed, air draft, and the tank lines for a Cargo in tanks), and what should I look at next (the warning checks not met, and the count of typed and default inputs). Each number reads as it does in the Outputs panel. No calculation, Rule, default or results hash changes.
- App (issue #1082, spec 0017): no message the app shows tells the designer to run a command-line program or use the Python API. The Service Area error now reads "Choose a Service Area: river only, or coastal and river."; the river-limit, saved-file and Vessel Class messages have app wording too. The command line and the Python API keep their own hints. No result moves.
- App (issue #1082, spec 0017): a thin line under the header shows "Calculating…" while an edit is being evaluated, once the wait passes about 200 ms. It is on screen at every window width and stays on while any evaluation still runs. The views keep their "out of date" mark.
- Input schema (issue #1083, spec 0017): Hull Form and the Service Area move into the Required group, after beam, so the Input panel shows all six required inputs together. Each schema entry also has an `essential` flag. Names, values, defaults and the saved file do not change.
- Input panel (issue #1084, spec 0017): a switch at the top picks Essentials (the required inputs, the inputs the designer typed, and the inputs the schema marks essential) or All inputs, and the app keeps the choice per user; a filter box finds inputs by label in every group; each input has an "About this input" button that opens its help under the field. Calculations, defaults and the saved file do not change.
- Drawing (issue #1042): on the plan and the side elevation of a self-propelled hull, the THRUSTERS label text now stands to the left of its label point, off the stern end, so it no longer overlaps END CLEARANCE. Moved sheets: the plan and side elevation of the three Options (A basis, B profile, C deep) of the coastal LNG example, `examples/gas-140x29-coastal-lng/ga/`. No result moves.
- App gate (issue #1089): the desktop end-to-end job now runs on `ubuntu-24.04`. On the new `ubuntu-latest` (26.04) the package `webkit2gtk-driver` is gone, so the set-up step failed before any test ran.
- Release: notes longer than 120,000 characters are cut at the end of a line, with a link to the full `CHANGELOG.md` at the released commit (`tools/release_notes.py`). A GitHub release body holds at most 125,000 characters. The first publish of 0.3.0 failed on this: its section was 139,695 characters. The section opens with its summary, so the cut keeps the summary and the calibration cases. No result moves.
- Design impact of #1101 (the forward house aft of the collision bulkhead): every case moves, but only by new output fields and a new check. Every result has three new fields (`geometry.forward_perpendicular_x_m`, `geometry.collision_bulkhead_from_fp_m`, `geometry.collision_bulkhead_x_m`), and every Design with a check list has the new check "house aft of collision bulkhead"; inserting it shifts the later checks one place, with no check changed by name except one message that now names it (an infeasible gas case, infeasible before and after). No feasibility, tank pick or cargo figure of an existing case moves. The three new `collision_bulkhead_m` cases (a 110 m river-only LNG barge with the forward wheelhouse) carry 0.8 to 5.1 % less cargo than on `main`, where the house sits over the bow.
- App (follow-up of issue #1096): after Create the new Design is evaluated once before damage stability and once after it. An evaluation still waiting to draw the "Calculating…" sign when a newer one is asked for no longer runs; before, the start-up evaluation could still be waiting and both evaluated the new Design, seconds each on the web. The damage progress says what it counts: "121 of about 1,824 cases, counting every layout the search tries"; the result says "106 cases of the layout chosen".
- Resistance (issue #723, ADR 0023): a new input `resistance_method`. `barge_fit` is today's bluff-barge fit and stays the default, so no saved or new Design moves. `holtrop_mennen` uses Holtrop 1984 (with the 1982 bulb, transom and correlation terms) at any fullness; `by_block_coefficient` uses it up to Cp 0.85 and the barge fit above. A Design that chooses a method gets a warning check per environment, `resistance method in range`, naming the method and each of Fn, Cp, L/B and B/T outside its declared range (Ortigosa et al. 2009, Table 1); Rule `ovd/resistance/method-in-range` in Rule Set `ovd` 3.1.0 reports it. Verified against the worked example of Holtrop and Mennen 1982 (total 1,792.1 kN against 1,793.3 kN).
- Example `gas-140x29-coastal-lng`: a Cb sweep (Options N1 to N9, Cb 0.97 to 0.74) at a fixed installed power of 1,729 kW, with `by_block_coefficient`.
- Reports (issue #727): `tools/concept_report.py` turns one Option of an `ovd run --json` output into a concept design report, an Open Report Designer document: particulars, lightship and both hull steel figures, hydrostatics, stability, powering with the method named, a compliance matrix and a note on each governing Rule, and run provenance. No result moves.
- Resistance (issue #735, ADR 0024): a fourth `resistance_method`, `barge_form_factor`: ITTC-1957 friction times (1 + k1 + dk + w), with the Holtrop 1984 form factor, the Millward (1989) shallow-water increase dk = 0.644 (T/h)^1.72 and the Froude-number rise of the bluff-barge fit. Checked against 22 barge towing-tank points (`calibration/resistance_cases.csv`, `calibration/resistance_results.md`): mean absolute error 17 %, against 26 % for Holtrop-Mennen and 32 % for the barge fit, which reads low on every point. Its declared range is that of the data (Fn up to 0.137, Cp 0.768 to 0.877, L/B 7.59 to 16.29, B/T 4.05 to 8.12, h/T from 1.2); Rule `ovd/resistance/method-in-range` warns outside it, now including a water depth below 1.2 times the draught.
- **Default resistance method** (issue #735): `barge_form_factor` is the default for new Designs; it is 17 % mean error against 22 published barge points; outside its range the speeds are indicative. `barge_fit` stays selectable. Saved Designs do not move: a file without `resistance_method` reads `barge_fit` (its legacy value), and a file that stores a method keeps it. A new Design's resistance is higher than under the barge fit, so its service speed falls or its sized power rises (the 140 x 29 m LNG hull of Cb 0.96: 8.71 kn at 1,729 kW instead of 11.19 kn). The design-impact case designs are filled as new Designs, so they move: 253 of 254, by a higher sized tug power and a new `resistance method in range` check (table below).
- Example `gas-140x29-coastal-lng`: the Cb sweep again as Options P1 to P9, with `barge_form_factor`. Every P Option is outside the method's range (L/B and Fn).
- Gas hull steel from structural panels (issue #722, maintainer decision): `ovd_core::hull_panels` weighs the hull member by member (bottom, inner bottom, side, inner side, wing tank top, deck, transverse bulkheads, double-bottom girders and floors, web frames, deck transverses, with their stiffeners) with the minimum scantlings of the ABS Steel Barge Rules (2021) cited per member, and a hull girder check (3-2-1/3.1) that thickens the deck or bottom of a shallow hull. Only continuous longitudinal structure up to D counts in the hull girder. The weight is the sum over the members plus 5 % for brackets, welds and small items (an Estimate). **This steel now drives the gas-hull lightship, piping, outfitting and cost**, so depth follows the plating, not L x B x D. The top-down rate is reported for comparison only. The cost prices the panel steel plus the covering's parts above D. The structure factor of 2.0 is retired, and the #404 steel-disagreement warning no longer applies to a gas hull. The result carries the panel table as `cost_masses.hull_panels`. On the 140 x 29 m coastal LNG example (Option A) the lightship falls from 6,620 t to 5,243 t, the laden draught from 3.96 m to 3.56 m, and the barge cost rises 19 %; the cargo does not move. Calibration record: `calibration/hull_steel_cases.yaml`. Concept and preliminary design only; not a structural approval.
- Speed (issue #921): the damage cases of a gas hull run on worker threads (not in WebAssembly). The results are the same bits.
- App: the Summary folds its long scope sentence behind one line with the two counts from the result ("8 Rule Sets checked; 4 blocking Rules were not evaluated. Show the scope"); the sentence opens on a click and stays open or closed for the session. The line always shows the count of blocking Rules not evaluated. The room it frees goes to the picture of the vessel, now under that line in the left column and about twice as tall (120 px), with the plan under it where there is room.
- App: the Summary shows the vessel. At the top of its right column, the side elevation of the Option, the Drawings view's own sheet framed on the hull, and the plan under it where the Summary is tall and wide enough. A click, or Enter, opens that drawing in the Drawings view. Its text names the Option and its length, beam and depth. While a new Design is calculated, the picture's place says so; with no result there is no picture. Its box has a fixed height, so nothing moves when damage stability ends and the drawing is redrawn.
- Arrangement search (issue #1031): the damage refinement of a (number across, number along) group stopped short of the largest size that passes, for two reasons. First, it built each size it tried from a side clearance worked out from its moving upper bound, not from the failing candidate's own. After the first size that failed, every later size came out as another diameter, was not offered, and pulled the upper bound down to the lower size untested. Second, a size that failed on a verdict kept from an earlier depth pass was never worked out again at the current lightship, although it can pass now (11.53 m on the reference design), and the bisect searched below it. Now each size is built from the failing candidate's clearance, and a failing size (the group's upper bound, or a bisect size) whose kept verdict is stale is worked out again. The 140 x 29 m coastal LNG reference design (tank top 2 m above the deck, two along) kept a 1-across 16.00 m tank (7,969 t); it now takes 2 across at 11.53 m (8,246 t). A group is bisected once, and the groups are refined after the numbers along that carry more cargo have been screened, the largest first, so a small damage-run limit goes where the cargo is. If the winner of the search fails at its own basis and no other size passed, the groups are bisected once more. The bisect still resolves the diameter to 0.1 m (issue #1045). Where the damage-run limit (24 + 1) is hit, `limit_note` says so. The refinement leaves four damage runs for the check of the winner at its own lightship, a re-screen of a stale failing size is skipped (not counted as a limit hit) when it may not run, a size built by the refinement from kept verdicts is checked again at the answer's own basis, and the second bisect needs four runs left. Damage runs, answer's run included, on main before and now: 140 x 29 m two along 8 and 17, 140 x 29 m 9 and 8, 89 x 16 m 17 and 22, 80 x 11.4 m 15 and 23, 80 x 10 m 18 and 23, 80 x 9 m forward wheelhouse 15 and 22, 110 x 11.4 m forward wheelhouse 16 and 22, 110 x 12 m 20 and 22, 80 x 12 m 22 and 21. Where the refinement stops at the reserve, `limit_note` says so (89 x 16, 80 x 11.4, 80 x 10 and 80 x 9 m forward wheelhouse do).
- Test (issue #1032): the damage refinement's draught cap for a candidate that stands its tank top by a share of the tank diameter (its own depth less the freeboard) now has a test: a coastal 140 x 29 m LNG design with a 0.2 share, a 7.24 m freeboard and no draught limit picks the refined 2-across size (8,614 t); without the share branch of the cap it picks the 1-across 16.00 m tank (7,969 t). No change in behaviour.
- Fix (issue #1033): a default coastal LNG design on a narrow hull (110 x 11.4 m, nothing typed but the size) failed with "beam and depth must be positive". The Defaults Profile stands the tank tops 2 m above the deck, so the depth follows the tank, and a tank smaller than 2 m at a trial depth took the depth to zero or below. Such a size is now refused, with the reason named ("The depth that follows the tank would be ... m"), and the search picks another arrangement; a hull where none fits is reported infeasible, not as a crash. The 110 x 11.4 m design now picks one tank across of 8.95 m.
- River-only Options need a number for the draught limit and the air-draft limit (issue #1034): typed, or filled by a Vessel Class. There is no "no limit" for them. A new Option, `ovd fill --as-new`, `ovd run`, `ovd validate`, the app and Python `simulate` give one message that names the limit that is not set (`simulate` raises `TypeError`, also for a key given as `None`). `ovd new` and `ovd fill` take `--draught-limit <m>` and `--air-draft-limit <m>`, in metres above 0. Plain `ovd fill` of a hand-written file gives the same message for a limit that is left out, or typed or bare `null`. Only a limit stored as `null` marked `default` (a file saved before this rule) keeps its results and hash, with one validation warning. The app shows the two fields empty, marked required, with no "none" choice for a river-only Option, even before a number is typed. An air-draft limit above a typed bridge clearance gives a warning.
- A deckhouse wheelhouse lifts only when a fixed one would break the air-draft limit (issue #1034, the maintainer's answer of 2026-11-09). A typed limit no longer makes it elevating by itself: where the fixed wheelhouse meets the limit, it stays fixed. The rule has no route condition, so it holds for coastal-and-river Options too. The run's `wheelhouse_basis` reads `limit_not_binding` for a fixed wheelhouse under a limit and `air_draft_limit` for one the limit lifted. Moves against main as shipped:
  - A river-only deckhouse design under a loose limit stays where main with no limit put it. "sweep gas river-only deckhouse 140x29" (limit 40 m) keeps its fixed wheelhouse, light air draft 24.29 m; the sweep set had given main a 40 m limit, which lifted it to 16.52 m. That is a move of the sweep, not of a main design.
  - A coastal-and-river deckhouse design with a typed loose limit now stays fixed. 140 x 29 x 9 m LNG, limit 40 m: main lifts the wheelhouse (6,783 t, 1 tier); this branch keeps it fixed (10,987 t, 5 tiers, a "deckhouse tier count" warning, still feasible). It is the same design as main with no limit.
  - A typed `wheelhouse_max_lift_m` of 0 with a limit now runs the two-pass tier sizing. 140 x 29 x 12 m LNG, limit 22 m: 7,630 t on main, 8,351 t here (3 tiers both). At 40 m nothing moves.
  - A gas design with its moulded depth left out and a draught limit takes its depth from the limit, and the limit is now required. "sweep default depth gas 90x14" (90 x 14 m LNG, limit 6.0 m): depth 6.3 m set by freeboard, 930.7 t; main with no limit: 5.2 m set by tank, 963.6 t. This is a real Phase 2 effect and it moves for any limit number. The check "boil-off within gas use" turns from pass to fail at the deeper hull; it is the only check that flips in the whole sweep against main as shipped. The dry-bulk and liquid default-depth designs keep their results; only the air-draft check and its flags are new.
  - "sweep optional deckhouse_openings" is a move of the sweep, not of a main design. On main as shipped (no limit) it carries 3,826.2 t and a light air draft of 9.61 m, the same as this branch; the sweep set had given main a 40 m limit, which lifted the wheelhouse.
- The river share of the tank diameter now climbs to the most cargo (issue #1034, the maintainer's decision of 2026-11-09). With the share searched, the search starts at the tallest share that passes the intact checks, goes down one share at a time while the next share passes and its cargo rises by 1 % or more of the cargo in hand, and keeps the last share that rose. A tie, a smaller gain, a fall or an infeasible share stops it, so the taller share (less depth, less steel) wins. Damage screens the share kept, as before, under the same budget of 24 runs. `ovd run` says "the most cargo within the limits" on the share line, and names the tallest passing share and its cargo when the climb moved the share; the results carry `arrangement.share_climb_from` only then. River-only designs whose tallest passing share is not the one with the most cargo move; coastal-and-river designs and designs with a typed standing height do not search the share and do not move. In the design-impact sweep one case moves because of this change: "sweep default depth gas 90x14", from share 0.5 (930.66 t, 6.3 m deep) to share 0.25 (1,742.14 t, 9.5 m deep).
- Fix (issue #1038): an arrangement could be reported feasible while its own IGC 2.7 damage rows failed (60 x 8, 80 x 9 and 80 x 10 m default coastal designs). A later depth pass of a standing height reused the damage verdicts of an earlier pass on a lightship that had since moved. Now the answer's own damage run decides feasibility: an arrangement is never feasible with a failing IGC 2.7 row, and one whose search only ran out of damage runs is feasible when the answer's run passes. The kept verdicts are still reused (they save the runs of a later pass), and the winner is worked out again at its own basis; if it fails there, the next best candidate is, within the budget.
- Fix (issue #1039): a coastal design with a typed minimum freeboard (110 x 11.4 m, `min_freeboard_m` 5.0) failed with "design_depth_m and ukc_m must be non-negative". With a standing tank top, a candidate's draught cap is its own depth less the freeboard, and a depth below the freeboard took the cap below zero. Such a candidate is now refused with the cause named ("The depth ... m is less than the minimum freeboard ... m"), and the search goes on; the same holds for the damage refinement and the no-fit placeholder. A freeboard at or above the typed depth is still refused by the inputs, as before.
- The 3D model and `ovd export` show the arrangement the results report, issue #1041. The Vessel Model came from a run of its own that skipped damage, so on a stack that screens by IGC 2.7 damage it showed the unscreened pick while the results and `ovd draw` showed the screened one (on the 140 x 29 x 12 m coastal LNG reference design: 2 x 2 tanks of 13.28 m in the model, 2 x 3 of 13.38 m in the results). The model now comes from the results' own run, at that run's stage. `ovd export` runs damage, as `ovd run` and `ovd draw` do (glTF about 15 s on the reference design, was about 3 s), except for an STL or OBJ with no `--below`: that is the hull alone, the same at both stages when the depth is typed and not optimised (`optimise_depth`), so it skips the damage search (a depth that follows the tank, because it is not typed, runs it). `ovd export --no-damage` skips damage and gives the unscreened model, as `ovd run --no-damage` does; it is about 2 to 3 times the time of `ovd export` on main for a glTF, because the model now comes from a run that settles the deckhouse rooms and lets the search choose tanks along (main's model ran neither). The app's 3D model, and the web build's model export, are of the stage the results show: the unscreened pick until damage runs (the web export runs no damage then), then the damage run's pick while it still matches the Option's inputs. The damage run hands back the Vessel Model of its own pick with its results, and the session keeps it beside them, so the page builds the screened 3D model from it with no second damage search (the web worker passes it as JSON; the desktop app keeps it the same way). `ovd mesh --hash` stays the unscreened stage, the app's first evaluation.
- The model moves on any design whose settled run differs from the model's old run, as a correction. `ovd mesh --hash` of `crates/ovd-format/tests/fixtures/gas_deckhouse_self_propelled.vdesign` goes from 6d7354ca to 7208da96: the model's waterlines now match the results (aft draught 4.1128 m, was 4.0790 m), because the model's run now settles the deckhouse rooms and lets the search choose tanks along, as the results' run does. The 140 x 29 x 12 m coastal LNG reference design moves too (147ca89e to 4f40d99e): its propulsors move by up to 25 mm and its four waterlines by about 35 mm, to the results' aft draughts. The other 17 tracked designs are unchanged. No results hash moves.
- A typed `lock_length_m` or `lock_width_m` is a hard route limit, like `draught_limit_m` and `air_draft_limit_m` (issue #1043). How a failed lock check blocks the Design is in `ticket-1043-locks-all-hulls`.
- A typed `lock_length_m` or `lock_width_m` the Formation does not fit blocks the Design on every hull (issue #1043): `ovd` 3.4.0 adds `ovd/waterway/within-lock-length` and `ovd/waterway/within-lock-width`, one blocking Rule per Waterway Limit check, so the Rule Trace names the lock as the cause. `arrangement.feasible` is the search's answer about the tanks, and the lock rows carry the block. New Designs take `ovd` 3.4.0; a saved file keeps its version, so a file saved at `ovd` 3.3.0 or older still passes its Rule Trace with a lock it does not fit (gas files included, which PR #1074's flag had caught): its lock check still fails in the checks list, and re-pinning the file to `ovd` 3.4.0 makes the lock rows block it. No lock, or a lock that fits: no change.
- Web app and command line only, for now (issue #1094, ADR 0026): the desktop app is paused and removed, with its tests, its CI and its installers. The web app is the app; the README and the website no longer offer a desktop download. A release now holds the `ovd` command line for Windows and macOS and the Python wheels that the release gate built and tested. The platform interface stays as the seam a desktop app returns through. No result changes.
- CI (issue #1094): the web app's end-to-end tests (`app-gate.yml`, `web-app`) run on every pull request and merge group that changes `app/`, `crates/`, `locales/`, the Cargo files, the toolchain, `tools/build_web.sh` or the workflow; any other pull request skips them, which counts as passed, so the job can become a required check. The desktop app is paused: its end-to-end job and its daily Linux and Windows checks (`app-checks.yml`) are gone.
- English only, for now (issue #1095, ADR 0026): the app and the web app show English only. The Spanish, Portuguese, Simplified Chinese and Twi drafts are out of `locales/`, with the reviewer guide and the Term List. Settings has no language control, and a language kept by an earlier version is ignored. Every text still goes through the Text Library, so a language can return. The Text Library check fails on any folder under `locales/` but `en/`. No result changes.
- Texts for designers (issue #1098). The help an input shows under "About this input" (its basis in the Defaults Profile) no longer cites issue numbers, spec numbers, repository files or code paths, and names another input by its label, not its key. 168 texts changed; no value, default or results hash moves. The minimum freeboard help is now four short sentences: what the safety clearance is, its default (ES-TRIN 2025/1 Article 4.01(1)), that it is not an ICLL freeboard, and its limit. The crude oil and diesel Cargo descriptions say their density in plain words, and the wizard no longer hides a description that holds `::`. A choice, a switch or a list input now carries its basis in the input schema too, and the four required choices (Cargo, Formation, Hull Form, Service Area) each have one, so each has "About this input". The example no longer states a tank count the search may change. A new test (`designer_texts.rs`) fails when a text for designers holds `::`, an issue number, a Rule Set id with a version, a spec number or a repository file.
- Speed (issue #567): loading conditions with the same mass and centre of gravity now solve each heel of the GZ curve once, and the hull cut reuses the section at the end of one sub-interval as the start of the next. The default ShipD Design in the IS Code 2008 conditions runs in about 0.43 s instead of 1.2 s (release build). No result changes: every results hash is the same.
- The calibration release check finds `calibration/` and `CHANGELOG.md` in the working directory after a non-editable `pip install .`, and fails with a clear message when they are truly missing (issue #664).
- The `structure` block of the Hull (issue #739, spec 0013): `.vdesign` format version 4 adds a group "Structure" with the frame spacing (3.66 m, the rule maximum of ABS Steel Barges 5-1-2/5.7.1, Part 5 July 2025), the longitudinal spacing (700 mm), the stock plate (3.0 x 12.0 m), the plate thickness step (0.5 mm), the steel grade (ordinary strength) and the structural wing deck switch (off); all but the frame spacing are estimates. A file saved before reads these defaults, marked default, with one note per Option, and keeps its results hash. The Vessel Model now holds the block and its frames: named reference planes FR0, FR1, ... at the frame spacing from the aft end. Inputs only: no result reads them yet.
- Rule Set `abs-steel-barges` 1.0.0 (issue #740, spec 0013): the hull steel scantlings of ABS Steel Barges at the current edition, the January 2026 Rules (Part 3 January 2026, Part 5 July 2025), every paragraph re-read in the July 2025 Rules. The formulas of the panel model are now Rules: formula shapes in the core with their coefficients as data, one Rule per formula, each with its paragraph and a worked example; the panel model sizes its members with them, and each member names its Rule Set, edition and paragraph. The numbers are the 2021 ones; 3-2-3/1.1.2 and 1.7 are now 2.1.2 and 2.7. The scantlings take the rule length of 3-1-1/3.1 (96 % of the length on a waterline at 85 % of the depth) in place of the length overall, so every gas hull's steel, lightship, draught, stability and cost move (on the 140 x 29 m example, the panel steel falls from 3,591 t to 3,522 t); 5-1-2/5.17 takes L without the 225 m cap, as its text says. The set joins the coastal default stacks; its Rules are sizing rows, listed as not evaluated. The 76.5 m LNG pushed barge of the test fixtures (`gas_igc_2g_exact`) now has no arrangement that passes every check: the lighter hull fails the light condition's angle of max GZ, so the search shows the closest one.
- Hull steel (issue #741, spec 0013): the gas hull's panel model builds from a `HullStructureSpec` assembled from the Vessel Model (its Sections Table, decks, wing ballast Spaces, Tank Layout and `structure` block), not from the gas arrangement directly. The lightship, which the capacity calculation weighs before the Vessel Model exists, builds the same spec from the converged arrangement; a test holds the two equal. The panels lay out on the `structure` block's frame and longitudinal spacing. Members are named by OCX `functionType` values (OCX schema v3.2.0, e.g. "DECK: Strength deck"), with a `region` ("midship 0.4L", "ends", "cargo zone", "end zones") where two members share one. Scantlings stay the `abs-steel-barges` Rule Set's. No result moves: the default spacings are today's, and the rule length stays 0.96 x the length overall (the lightship's raked box carries no rake); the rule's own length on the Sections Table is shorter and moves with the lightship switch (spec 0013, T7).
- Hull steel (issue #742, spec 0013): a plate model, `hull_plates`, re-cuts the gas hull's panel model into plates, stiffeners and primary members. Seams fall across the girth at the stock plate width and butts along the length at the stock plate length, each kept 50 mm clear of a longitudinal or a frame (an Estimate). Each stiffener is one trace line per spacing; each primary member one item per frame. The rule-net thickness is the panel's; the ordered thickness rounds it up to the `thickness_step_mm` of the `structure` block. The scrap is counted: like pieces of one panel are cut side by side from stock plates of the `structure` block's size, and the scrap is the stock bought less the net plate area. The results carry a `structure` block (`steel_list`, `groups`, `purchase`) and the item geometry (`structure_geometry`), both outside the results hash until the lightship reads the plate model (spec 0013, T7). `ovd export --format steel-csv` writes the steel list. Lightening holes are not deducted, and the list says so. No result moves.
- Hull steel ends (issue #743, spec 0013 "Ends", D6): the plate model is laid out on the hull's Sections Table. The shell follows the table, one strip per Station interval, the same ruled quads the hull mesh builds, so the rakes, bilges, sheer, camber, chine bottoms and Stern Forms carry real plate; a plate is flat on one quad or single-curved over a bilge or a camber, and its area is integrated on the ruled surface. The hull's two end faces (a transom, a square bow) are plated as their own group, "end plating". The transverse bulkheads (aft peak, holds at the Vessel Model's positions, collision), the floors, the inner bottom and the girders take the hull's section where they stand: a floor is the section below the inner bottom, none where the keel stands above it, and the inner bottom stops where the keel rises through it. The scantlings stay the panel model's. The plate model's rule-net weight now differs from the panel table at the ends; the lightship still reads the panel table (spec 0013, T7). The steel list stays outside the results hash. No result moves.
- Hull steel drives the lightship (issue #745, spec 0013 T7, D9, D16): a gas hull's lightship and cost take the plate model's ordered weight plus its allowance, the plate model laid out on the hull's Sections Table and its hold bulkheads where the Vessel Model puts them. The panel table is now the plate model rolled up, one row per member group at the group's ordered weight. The scantlings take the rule length of ABS 3-1-1/3.1 on the hull's own sections. On the 140 × 29 m worked example the lightship falls 266 t (Option A), 267 t (B) and 385 t (C); draught, stability, cost and power move with it; tanks and cargo do not. The lightship residuals of `calibration/hull_steel_cases.yaml` are re-reported, not tuned.
- Steel list storage (issue #745): the results keep the steel summary in `structure` (groups, totals, allowance, scrap, plates bought), in the results hash. The per-item list moves beside it as `steel_list`, outside the hash like `structure_geometry`. `ovd run --json` leaves both out unless `--steel-list` is given, so a committed results file stores the summary and its hash covers what it stores. `ovd export --format steel-csv` still writes the full list. In the table below, the `structure.steel_list` rows (3,256,915 of the 3,343,272 changed quantities) are the list leaving `structure`, not a design change. On 116 of 261 cases, all gas hulls, the rest follow the lighter hull: draught, hydrostatics, ballast plans, stability, sightline, the default propeller sized to the light draught (issue #355) and with it installed power, gas use and the stern block mass. One check changes outcome: the default-depth 90 × 14 m gas sweep case's boil-off now exceeds its gas use at the service speed.
- Plate-level hull steel benchmarks (issue #751, spec 0013 D16): `calibration/plate_steel_benchmarks.yaml` records five published barge midship sections and one steel weight list, ranked by fit, each value with its document, table, URL, retrieval date and SHA-256; the search line is in `docs/research/plate-steel-benchmarks.md`. The best fit is a built Lloyd's Register ocean deck barge of 122.45 x 30.5 x 7.6 m (CC BY 4.0, deck and bottom panels only). No source gives a plate-by-plate steel weight of a built barge. Data only: no code reads it and no result moves.
- Damage stability (issue #755, spec 0012): the solver floods Flooded Volumes, not boxes. A Flooded Volume is a Space shape (a prism or a Type C tank) with a permeability and a list of Intact Inclusions, Spaces inside it that keep their buoyancy, such as an intact tank in a flooded hold. A box is the prism with four corners, so no liquid result moves.
- Gas hull subdivision (issue #756, spec 0012 D6): one hold per tank in line (`H1C`, `H2C`, ...), with a watertight bulkhead midway between the heads of two tanks in line, placed from the Tank Layout. The double bottom and the wing tanks are cut at the same bulkheads (`DB1P`, `DB2P`, ...), and the strip above each wing tank, outboard of the hold, is a void Space (`WV1P`, ...). The cargo capacity does not move. The gas loading conditions list the cut ballast tanks; the ballast plan fills each kind together, so its mass and centre are the same, with last-digit changes in the stability numbers.
- Damage case generator (issue #757, spec 0012): a new `damage_cases` module holds one generator for every rule with box extents. The ADN and MARPOL generators moved there unchanged; the IGC generator adds the IGC 2.3.1 extents and the IGC 2.6.1 standard of damage for a type 2G ship, read from the new `igc-2g` 3.0.0 tables. No result moves.
- Permeability Tables (issue #758, spec 0012 D9): the permeability of a damaged Space by its kind is now Rule Set data: `igc-2g` 3.0.0 (IGC 2.5.2), `adn-tank` 2.0.0 (ADN 9.3.2.15.1 (c), the liquid 0/95 kept) and `es-trin-2025` 2.0.0 (ES-TRIN 28.03(4)(d)). Liquid spaces take their permeability from the condition's filling where the text says so. The ADN liquid damage path reads its table; no result moves.
- Gas damage stability, final stage (issue #759, spec 0012): every IS Code loading condition of a gas Option is damaged with the IGC 2.3 cases under the 2.6.1 standard, by lost buoyancy. An intact Type C tank keeps its buoyancy in a flooded hold; a breached tank loses its cargo, which leaves the condition (IGC 2.5.3); ballast floods by its filling. The unhashed `damage` block lists every case with its floating position, residual stability and a deck-edge test, and gives the governing case per condition with its righting lever after damage. In `igc-2g` 3.0.0, `igc/2.7/damage-survival` is evaluated per case (IGC 2.7.1.2 and 2.7.2.1); openings (2.7.1.1) and emergency power (2.7.2.2) are listed as not evaluated. Saved designs that pin `igc-2g` 2.0.0 do not change.
- Intermediate stages of flooding (issue #760, spec 0012 D5, D15-D18): every gas damage case is also checked at 25, 50 and 75 % of its final flood by added mass. All damaged Spaces fill together, the free surface is the gross surface (ES-TRIN 28.03(4)(e)), and a breached tank's cargo stays aboard until the final stage. `igc-2g` 3.0.0 evaluates IGC 2.7.1.2 (heel at any stage at most 30 degrees) and 2.7.1.3 (intermediate residual stability as 2.7.2.1). The stages are listed in the unhashed `damage` block.
- Damage case drawing (issue #761, spec 0012 D12, D19): `ovd draw` gives an Option with damage cases one sheet per governing case (per Rule Set and loading condition): the plan with the flooded Spaces hatched, and the transverse section at the middle of the damage with the flooded Spaces hatched and the damaged waterline. The `damage` block's governing entries now carry the Flooded Volumes' shapes and the damaged waterplane. Existing drawings do not change.
- Damage stability verification (issue #762, spec 0012 D13): new oracles in `crates/ovd-core/tests/damage_verification.rs`: a closed form for a Type C tank cut by the waterline in a flooded hold, an independent grid integral of a gas hold less its tank below a heeled and trimmed waterplane, and the wall-sided closed form of an intermediate stage of a one-sided flood. Tests only.
- Damage stability, phase 2 (issue #763, spec 0012 D2, D3): a new Rule Set `adn-gas` 1.0.0 lists every paragraph of ADN 2025 9.3.1 (type G, gas) and evaluates 9.3.1.15.1 and 9.3.1.15.2, the damage stability, on every IS Code loading condition, with the intermediate stages at 25, 50 and 75 %; every other paragraph is listed as not evaluated, with its reason. `es-trin-2025` 2.0.0 evaluates ES-TRIN 28.03(4) to (6) for a gas or liquid bulk craft over 110 m, and lists the heeling test, the openings and cross-flooding (28.03(2), (5)(c), (6)(a), (6)(d), (7) to (10)) as not evaluated. `normam-202` 2.0.0 evaluates NORMAM-202/DPC 5.23.8 and 5.23.9 on the laden departure of a liquid bulk hull, with the MARPOL Annex I 28.2 extents (the numbers are the same), the end bulkheads of the main engine room intact, and a full cargo tank at 0 % as 5.23.8 (f) says; its rules apply to a gross tonnage over 20 (new derived input `gross_tonnage_band`), and 5.23.7 (c), 5.23.8 (e) and (g) are listed as not evaluated. ES-TRIN 28.03 damages the full load departure only (28.03(3)). The cases of each rule are in the new unhashed `damage_by_rule` block, and each has its own object type and Measures. No liquid result moves, and `adn-gas` is not in a default stack. Saved designs that pin the earlier versions do not change. A gas hold with Type C tanks in it floods at the greater of 95 % of its net volume and 70 % of its gross volume (ES-TRIN 28.03(4)(d)).
- MARPOL I 28.4.1 (issue #764, spec 0012 D20): on the MARPOL damage path a breached cargo tank's oil now leaves the laden condition ("any outflow of liquids from damaged compartments"), taken out by volume share from the tank's centre. Crude results move in the unhashed `marpol_damage` block (the coastal crude fixture: 28 of 33 cases move, all still meet regulation 28.3); no hashed result moves.
- Capital budget (issue #773, spec 0011 D9 and sec. 7): a self-propelled hull prices its own stern with four item rates after the propulsion line: gensets per kWe of installed rating (every set and the reserve), machinery steel per t (the stern block's engine-room steel and engine seats of issue #774; 0 where the results hold none), deckhouse per m² (0 until the deckhouse model gives an area) and gas fuel system per kW (0 until the gas fuel system allowances give it). The defaults (500 per kWe, 2,500 per t, 3,000 per m², 200 per kW) are example rates with no source, and `cost.items` says so for each line. The propulsion rate keeps its value; its basis now reads propulsors, drives, motors and switchboard, and the gensets are their own line. A file saved before reads the new rates as 0 ("not priced"), so its budget does not move. The budget is not in the results hash: no stored hash moves.
- Machinery steel allowances (issue #774, spec 0011 D7, D19): a specified Propulsor's stern block, when its mass is in the lightship, gains two items the hull steel left out: engine-room steel (engine-room volume x 0.057 t/m3, a deckhouse coefficient from Schneekluth and Bertram Table 5.2 p. 164 taken for the engine room, marked "unverified estimate" until calibration) and engine seats (Schneekluth and Bertram sec. 5.1 p. 158, per engine). Lightship, centres and the dependent results move on those Options. The results gain `stern_block_mass.machinery_steel`, with Watson's diesel-electric machinery total beside OVD's machinery mass as a cross-check, never added. No funnel item (no source found); no machinery steel cost line yet (left to the item cost rates ticket).
- Gas fuel system allowances (issue #775, spec 0011 D8): a gas-fuelled stern block, when its mass is in the lightship, gains gas valve units (0.4 t per gas engine), a gas heater (0.2 kg per kWe) and a gas compressor (0.6 kg per kWe) as items of their own, and a gas combustion unit (2 t) when the new `gas_combustion_unit` input is true. No source was read for any of them, so each is marked "estimate" with its basis in `stern_block_mass.gas_fuel_system`; the calibration ticket replaces them. Reliquefaction is not modelled. The gas fuel system cost line now prices the installed gas genset rating. Lightship, centres and the dependent results move on gas-fuelled Options; the new input defaults to false, and a file saved before keeps false.
- IGC opening setback on the deckhouse, no setback void (issue #776, spec 0011 D17, D18). A gas hull keeps no empty length for the opening setback: the stern block starts at the hold's aft bulkhead, and the former 2.00 m service space becomes cargo zone. The 0.20 m end space is a hold end clearance inside the hold, not a cofferdam. A hold cofferdam is a core option that replaces the gastight A-60 bulkhead (IGC 3.1.2), never adds to it. Rule Set `igc-2g` 3.1.0 adds `igc/3.2.4.1/opening-setback`, `igc/3.2.4.1/air-inlet-setback` and `igc/3.1.2/hold-machinery-segregation`. The defaults of `entrance_distance_m` and `engine_room_vent_inlet_distance_m` are now 5 m, the most IGC 3.2.4.1 asks. `opening_setback_basis` no longer changes a result. The GA labels the END CLEARANCE; there is no SERVICE SPACE.
- Gross tonnage (issue #777, spec 0011 D15): every computed Design now shows its gross tonnage by ITC 1969 Annex I Regulation 3, GT = K1 V with K1 = 0.2 + 0.02 log10 V. V is the moulded hull volume to the deck plus the enclosed volume above the main deck of the stern block (40 ft units and wheelhouse); the deckhouse joins V with issue #779. A new input, `gross_tonnage` (none = computed), takes a typed GT that overrides it. The results get a `gross_tonnage` block (V by its parts, K1, computed, typed and used GT, the citation), and the Rule Trace a `measures` list with the new Measures `option.enclosed_volume`, `option.gross_tonnage_k1` and `option.gross_tonnage`. No Rule or result reads GT yet, so the block is outside the results hash: no saved Design moves.
- Manning Rule Sets and the crew model (issue #778, spec 0011 D5a, D13, D14, D16, 4.1): three new draft Rule Sets, each built from the tables of the notice with every value traced to a paragraph and page and every Rule unverified: `liberia-man-001` (Liberia Marine Notice MAN-001 Rev. 11/22, 12.2: the 13-column table by gross tonnage, power and unattended machinery, with 12.1.9 and the watch paragraphs 3.2.1 and 3.2.3), `uk-msn-1868` (UK MSN 1868 (M) Amendment 1, Annexes A and B: officers only) and `ccnr-rpn-19` (CCNR RPN edition 1 January 2026, 18.01, 19.02 and 19.03). A new `crew` block in the results of a self-propelled hull gives the minimum crew by role, the owner margin apart from it, the berths (the crew plus 2 spare berths), the Rule Set with its version and hash, and every choice made as a note. The UK guidance runs beside the Liberia scale as a cross-check on officers, and a difference over one person is flagged. Four new inputs: `crew` (none, the model works it; a typed crew overrides and a crew under the minimum is reported), `manning_rule_set` (`liberia-man-001` for a coastal Option, `ccnr-rpn-19` for a river-only one), `navigation_hours_per_day` (24 coastal, 14 river) and `unmanned_machinery_space` (true). Worked cases of spec 0011 4.1: the 140 x 29 m coastal LNG hull gives 13 and an 85 m inland Type G tanker in mode B gives 4. The Liberia grid has holes (no column for 750 to 3,000 kW above 5,000 GT, or without unattended machinery): the model takes the higher neighbour (spec 0011 4.1 step 6: the neighbour with more persons), and the results name the column used and the other neighbour. The 13 of the 140 x 29 m hull holds up to 8,000 GT; above it the higher neighbour gives 14. The power band of an electric drive takes the greater of the propulsion power and the total genset rating (D14). RPN 19.03 (pushers) is in the Rule Set and in `ovd_format::crew::rigid_convoy_crew`; no run selects it until the Formation reaches the model (wave 3). The block is outside the results hash and nothing reads it yet (the deckhouse rooms come with issue #780), so no saved Design moves.
- Arrangement Style and the deckhouse (issue #779, spec 0011 D3, D4, D6): a new input `arrangement_style` picks `container_block` (today's stern block, exactly; the value of every file saved before and of a river-only Option) or `deckhouse` (the default of a new coastal Option). A deckhouse stern has a deckhouse of tiers over the machinery space that holds the accommodation (aft only; the 40 ft accommodation units leave the deck), and a wheelhouse on its top: fixed, with tiers added until its eye clears the cargo and the Blind Distance limit, or elevating when an air-draft limit is set. The deckhouse and wheelhouse steel is volume x 0.057 t/m3 (Schneekluth and Bertram Table 5.2, an unverified estimate; no outfit item, no source rate was found), the deckhouse floor area prices the deckhouse cost line in place of the wheelhouse and accommodation lump, and its volume joins the gross tonnage. The tier height, side deck, tier limit and the accommodation floor each tier holds (the floor of the 40 ft accommodation units, until issue #780 sizes the rooms) are estimates. The GA and the 3D view do not draw the deckhouse yet (issue #783). A coastal deckhouse sizes its fixed wheelhouse to the stricter of ES-TRIN 7.02(2) (250 m) and SOLAS V/22.1.1 (min(2 L, 500 m)), in two passes (keel waterline, then the trimmed light waterline). A deckhouse keeps half of the wheelhouse and accommodation cost lump for the wheelhouse and navigation (an estimate). The deckhouse carries no outfit mass until the calibration set (issue #782), so lightship is under-stated and GM over-stated (a results warning says so). The SOLAS sizing follows the Service Area (coastal-and-river), not the `solas-v22` Rule Set, and applies only with the `blind_distance` sightline method. Stored results of the container block do not move.
- Rooms sized from the crew (issue #780, spec 0011 D5, section 2): the deckhouse floor now comes from a rooms table worked from the berths of the crew model, in place of the floor of the 40 ft accommodation units. Rooms are sized to ES-TRIN 2025/1 Chapter 15 (15.02(6), (8), (9), (10), 15.03(1), (3), 15.07(1)): one single cabin per berth of 3.50 m2 (7 m3 at 2.00 m headroom), a communal room and mess of 2 m2 a person and at least 8 m2, one toilet compartment of 1 m2 per six crew, and a corridor 0.60 m wide along the cabins. A new `rooms` block in the results lists each room with its count, area, clause, and whether the area is sourced, derived or an estimate (the galley, work-clothes room, washbasins, showers and one stairway are required but the text gives no floor area, so each has a stated ESTIMATE area, marked `estimate` with its working; a warning says so). Every berth has its own cabin in every mode: OVD's own cautious rule (ES-TRIN 15.02(10) allows two to a cabin); RPN 18.02(4), a derogation from (1) and (2) for modes A1 and A2, is mentioned as context only. MLC 2006 A3.1 is not applied: its text is not in the rule sources, so a hull whose Service Area reaches sea is sized to the ES-TRIN rooms with the interim floor as its lower bound, and the block and a warning say so. The crew needs the gross tonnage, which includes the deckhouse volume, so the run repeats until the berths stop changing. The `rooms` block is outside the results hash, like `crew`; no saved hash moved and no tier count moved in the sweep. The deckhouse still carries no outfit mass (issue #782).
- Stern Rules (issue #781, spec 0011 section 5): new Rule Set versions, every Rule `unverified`. `igc-2g` 3.3.0 adds `igc/3.6.1/airlock`, `-door-spacing-min` and `-door-spacing-max` (IGC 3.6.1; not evaluated: the model places no doors). `solas-v22` 1.1.0 adds `solas/V.22.1.3/conning-arc` (a gap row: no window geometry). A new set `mlc-2006` 1.0.0 (MLC 2006 as amended 2022, Standard A3.1) holds `A3.1.6(a)/headroom`, `A3.1.9(f)/cabin-area` (by gross tonnage) and `A3.1.11(c)` toilets, washbasins and showers and `A3.1.11(d)` a washbasin in each sleeping room, all checked against the deckhouse rooms table, and `A3.1.6(c)/sleeping-room-location` (not evaluated); it applies to coastal-and-river only and sits in those default stacks pending the maintainer's decision. `es-trin-2025` 2.1.0 adds the Chapter 15 rows `15.02(6)`, `15.02(8)` (two), `15.02(9)`, `15.03(1)(a)`-`(c)` and `15.03(3)`, checked against the same table. New Measures: `rooms.*` (headroom, cabin area and volume, communal area, toilet area, persons per fixture), `arrangement.airlock`, `arrangement.airlock_door_spacing_m`, `arrangement.sleeping_rooms_above_load_line`, `wheelhouse.conning_arc_deg`. Verdicts that change on a new Option: a coastal-and-river deckhouse Option now fails `mlc/A3.1.6(a)/headroom` (the rooms use 2.00 m, MLC asks 2.03 m), `mlc/A3.1.11(d)/sleeping-room-washbasin` (one washbasin per four berths, not one per cabin) and `mlc/A3.1.9(f)/cabin-area` (the rooms give 3.5 m2, MLC asks 4.5 m2 under 3,000 gross tonnage) until the rooms apply MLC; a river-only Option and a container-block Option change in no verdict. No saved results hash moves; the worked example's stored sets are unchanged.
- Stern Rules, decisions of 2026-11-05 (issue #781): (1) `mlc-2006` is in the three `coastal-and-river` default stacks (after `solas-v22`), and, since PR #906 sizes the rooms of a sea-reaching deckhouse to MLC A3.1, its headroom, cabin-floor and washbasin rows now pass on a coastal deckhouse Option (the rooms Measures read the deckhouse's clear height (2.60 m tier less a 0.50 m allowance, 2.10 m, checked against 2.03 m) and the table's smallest cabin). (2) SOLAS Chapter II-2 13.4.2.1 (two escapes from a Category A machinery space) and 9.2.4.2.5 (A-60 fronts facing cargo) are named gaps, not coded: a new set `solas-ii-2` 1.0.0 holds two `not evaluated` note rows, each saying the amendments to Chapter II-2 since MSC.99(73) (2000) are not yet read and the rows are not yet coded (issue #916); the A-60 front row applies to gas and liquid bulk only (a tanker paragraph, reaching gas carriers through IGC 11.1.1); it joins the coastal stacks after `solas-v22`. The released Rule Set versions are untouched; every new row is `unverified`.
- Research (issue #784): `docs/research/manning.md` compares the Liberia, UK, CCNR and US 46 CFR manning sets on three worked hulls (coastal LNG hull, inland Type G tanker, seagoing ATB tug) and finds tug and ATB rules are not simpler.
- CI (issue #819): the clip of a Space by the hull allocates once, not once per edge, and its fill level stops bisecting once a step changes nothing; the gas arrangement search runs about twice as fast with the same results to the bit. The Rust tests run in eight jobs, with the slow tests placed by measured time (`.config/rust-partitions.txt`), and the propulsor mesh tests run their Options in parallel.
- Cargo vent mast and the air drafts (issue #822): a gas hull now has a cargo PRV vent mast, placed by the engine at the forward end of the cargo zone, as far from the openings aft as the hull allows. Its exit stands, for a `coastal-and-river` Service Area, the greater of B/3 or 6 m above the weather deck (IGC 8.2.10.3) and 6 m above the working area (8.2.10.4: the weather shield top, or the tank top with no shield; the dome top is not a working area); for `river-only`, the greater of 2.00 m above the deck and the dome top plus `vent_stub_m` (ADN 9.3.1.22.3; its 1.00 m reduction clause is noted, not modelled). The mast stands at the forward end of the cargo area (where the bow rake begins) and keeps B or 25 m, whichever is less, from the nearest opening, air intake or outlet (IGC 8.2.11.1; the allowance for ships under 90 m is noted, not used), or 6.00 m from the accommodation (ADN); the results say whether it does (`vent_mast_distance_met`) and a warning says so when it does not. Two new inputs for gas hulls, `vent_stub_m` (1.0 m, a working value, no source) and `vent_mast_lowerable` (false). The river air drafts (`air_draft_loaded_m`, `air_draft_light_m`, `air_draft_ballast_m`, the river top that `air_draft_limit_m` is checked against at both check sites) rise to the exit unless the mast is lowerable; `air_draft_navigating_light_m` (the sea top, wheelhouse raised) always includes it. A lowerable mast adds a warning: no practice source was found for lowering cargo vent masts, and class or flag acceptance is needed. New result keys (hashed): `vent_mast_x_m`, `vent_exit_above_keel_m`, `vent_exit_above_deck_m`, `vent_exit_above_working_area_m`, `vent_working_area_top_m`, `vent_working_area`, `vent_exit_governed_by`, `vent_distance_to_openings_m`, `vent_distance_to_accommodation_m`, `vent_mast_distance_target_m`, `vent_mast_distance_met`, `vent_mast_lowerable`, `vent_mast_notes`. Four Measures for the Rule rows of #849 and #850: `vent.exit_above_deck`, `vent.exit_above_working_area`, `vent.distance_to_openings`, `vent.distance_to_accommodation`. The side elevation and the plan draw the mast with its exit height. No Rule row is added. Every gas Option's air draft and results hash moves; no other Cargo's result moves.
- Legacy gas files (issue #822): a file saved before has no `vent_stub_m` or `vent_mast_lowerable`; it reads 1.0 m and false with a note of its own. Unlike the other legacy inputs, these two do not keep the old results: the vent mast is now modelled, so a legacy gas file's air drafts and results hash move.
- Gas files whose stored results hash moved and was re-stamped from `ovd run --json` (issue #822): the fixtures `gas_igc_2g_exact` and `gas_igc_2g_self_propelled`; the website example `lrg-gas-89`; both files of `examples/gas-140x29-coastal-lng/` (3 and 23 Options); the legacy files `v2_gas_lng_before_292`, `v2_gas_lpg_before_292`, `v2_gas_lpg_before_313` and `v3_gas_before_739`. `v1_adn_g_self_propelled` keeps its old hash on purpose.
- Example (issue #822): `examples/gas-140x29-coastal-lng/` (results.json, ga/, trace.md, the README tables) is regenerated from the engine by `tools/refresh_gas_example.py`. It also moved for older reasons, because earlier changes had re-stamped hashes only: the stern void, lightship, draught, stability and cost figures changed for those reasons, not because of the vent mast.
- Drawings: an Option with Type C tanks gets a cargo detail sheet, `<option>-cargo-detail` (issue #844): an elevation and a cross-section of one cargo tank at one scale, with the shell and head wall thicknesses, the steel and insulated diameters, the dome, the insulation, the support block (labelled ESTIMATE), the pressures, the design temperature, the material and the volume at the filling limit (derived). An Option with a hold or liquid tanks has no such sheet. `GaViews` gains `cargo_detail`, and `GaViews::all()` returns a `Vec`. No result moves.
- CI (issue #847): the repository variables `CI_RUST_RUNNER` and `CI_RUST_PARTS` set the runner and the number of jobs of the Rust tests, for a runner trial. Unset, nothing changes.
- IGC cargo vent exit Rules (issue #849): Rule Set `igc-2g` 3.2.0 adds `igc/8.2.10.3/vent-exit-height` (the exit at least B/3 or 6 m, whichever is the greater, above the weather deck), `igc/8.2.10.4/vent-exit-above-working-areas` (6 m above working areas and walkways) and `igc/8.2.11.1/vent-exit-distance` (at least B or 25 m, whichever is less, from the nearest air intake, outlet or opening). They read the vent mast of #822 through `vent.exit_above_deck`, `vent.exit_above_working_area` and `vent.distance_to_openings`. Each applies on `coastal-and-river` only and blocks. The allowance of 8.2.11.1 for ships under 90 m in length is in the row title and is not applied. Text read: IGC Code, resolution MSC.370(93), 8.2.10.3, 8.2.10.4 and 8.2.11.1 (annex p. 112); the six amendments read change neither 8.2.10 nor 8.2.11. All three rows are `unverified` until a second reader checks them. Boundary cases (just meets, just fails) of each row, on three beams, are in the evaluation harness (`kind: vent`). `igc-2g` 3.2.0 is the highest built-in version, so a new gas Option takes it by default; a file that stores an older `igc-2g` keeps it, and its stored results do not move. **A new gas Option on a short hull can now fail `igc/8.2.11.1/vent-exit-distance` and so block**: the mast stands at the forward end of the cargo area, as far from the openings aft as the hull allows, and is not placed to meet the distance.
- Cargo vent mast, rounding (issue #849): the exit height above the deck and above the working area are never reported below B/3 or 6 m, and 6 m, when those terms set the exit (a gap of up to 1e-9 m is read as the term; `distance_met` is now exact, as the Rule has no tolerance). The height was the exit less the datum, which could fall one rounding step under the term (9.666666666666664 for 9.666666666666667), and a Rule with no tolerance read the mast the engine placed as failing it. Gas Options whose exit height rounded under the term now report the term, so `vent_exit_above_deck_m` and the results hash of those Options move; the worked example `examples/gas-140x29-coastal-lng/` is regenerated and its stored hashes re-stamped from `ovd run --json` (`tools/refresh_examples.py`).
- River-only gas barges take ADN 2025 9.3.1 as their design Rule Set (issue #850, part B of two; part A is `igc-tank-clearance` 1.0.0, #904). The default river-only gas stack is now `adn-gas`, `igc-tank-clearance`, `is2008-a`, `lr-inland-gas`, `es-trin-2025`, `ovd`: `igc-2g` is out, and its two IGC 2.4.1.2 rows stay (through `igc-tank-clearance`) as the tank clearance sizing rows. A coastal-and-river gas stack keeps `igc-2g` and has no `adn-gas` row. A river-only gas Option's trace therefore has no other `igc-2g` row (the IGC tank wall, steel, damage and opening rows leave it; the ADN damage rows of `adn-gas` take the place of the IGC damage rows).
- `adn-gas` 2.0.0 (major: the two catch-all rows `adn/9.3.1.11.2/hold-spaces-and-cargo` and `adn/9.3.1.22.3/cargo-tank-openings` are replaced by rows per requirement). New evaluated rows, all `unverified`, all `block`: `adn/9.3.1.11.2(a)/double-hull-width` (at least 0.80 m, Measure `tank.double_side_width`, sizes the hull), `adn/9.3.1.11.2(a)/double-bottom-height` (at least 0.60 m, Measure `tank.double_bottom_height`, sizes the hull), `adn/9.3.1.22.3/relief-valve-outlet-height` (outlet at least 2.00 m above the deck, `vent.exit_above_deck`) and `adn/9.3.1.22.3/relief-valve-outlet-distance` (at least 6.00 m from the accommodation, `vent.distance_to_accommodation`). The 1.00 m radius reduction of 9.3.1.22.3 is not applied. Not evaluated, with the reason: the saddles to 20 degrees below the tank centreline (the model has a support height, not a contact angle), the single-hull branch, and 9.3.1.11.2 (b) to (e). The rule id of the outlet rows is split in two (height, distance), because a Rule holds one requirement. Text read: ADN 2025 (ECE/TRANS/351) 9.3.1.11.2 (a) (printed p. 510) and 9.3.1.22.3 (printed p. 523). The two new Measures read the double-hull width (the clear side gap less the 0.6 m `wing_tank_gap_m`) and the double bottom height.
- Sizing (issue #850): the gas arrangement reads the 0.80 m and 0.60 m from the Rules of the stack, not from constants. The clear side gap is at least 0.80 m plus the wing gap (1.40 m by default) and the double bottom at least 0.60 m (a clear bottom height of 0.60 m plus the 0.5 m support), where IGC 2.4.1.2 asks for less; where it asks for more, IGC governs. A stack with no `adn-gas` 2.0.0 sizes as before. `simulate`, given no Rule Sets, now takes the stack `run` reads for a river-only gas Option that stores none, so the two agree on the same design. Every river-only gas Option with the default stack moves: tank diameter, cargo, lightship, draught and stability results change (the design-impact table lists the sweep cases).
- Files that move (issue #850): a gas file with no stored `rule_sets` and with no Service Area (read as river-only) or a river-only one is read with the ADN gas stack, the one the maintainer decided on. In this repository: `crates/ovd-format/tests/legacy/v1_adn_g_self_propelled.vdesign`, `v2_gas_lng_before_292.vdesign`, `v2_gas_lpg_before_292.vdesign`, `v2_gas_lpg_before_313.vdesign` and `website/assets/examples/lrg-gas-89.vdesign` (its stored results hash is re-stamped). A file that stores its Rule Sets (every file of format version 3 or later, such as `v3_gas_before_739.vdesign`, the fixtures and `examples/gas-140x29-coastal-lng/`) keeps them and does not move; a gas file that names the coastal-and-river Service Area and stores no Rule Sets keeps the IGC stack it was read with. The CLI test `json_results_are_what_simulate_answers_for_a_self_propelled_gas_hull` keeps its explicit IGC sets and its pins (2077.917858761847 t of cargo, 1521.630185591528 t lightship); only its file and its `simulate` call name the coastal-and-river Service Area, which keeps the IGC stack. A new test, `json_results_are_what_simulate_answers_for_a_river_only_gas_hull_on_the_adn_stack`, pins the same hull on a river-only Service Area with the ADN stack: `cargo_t` 1815.3019802248543 and `lightship_t` 1505.4984725541242, moved by the ADN 9.3.1.11.2 (a) floors. One sweep case becomes not feasible, and the Rule Set change explains it: the CN-derived LPG hull (130 x 17.2 m, `sweep CN-derived liquid 3`, which is an LPG gas hull) had two tanks across of 7.25 m outer diameter with 0.85 m of side clearance. ADN 9.3.1.11.2 (a) asks 0.80 m of wing, which with the 0.6 m wing gap is 1.40 m of clearance, so the two tanks across narrow to 6.70 m and the same volume needs 49.3 m of tank length: L/D is 7.41, over the 7 of ADN 9.3.1.11.1 (b) (pressure tanks), which the engine's length-over-diameter check applies. The one-across and three-across arrangements also fail, so no arrangement passes and the closest is shown. Boundary cases of the 9.3.1.22.3 rows (exactly on the limit, one float step under, outside) are in the evaluation harness (`kind: vent`, `vent_adn_river`).

- Old gas files, notes and tests (issue #850): opening such a file shows a note of its own (`msg-legacy-adn-stack`: it has no Rule Sets and, where it is missing, no Service Area, it is read with the ADN stack, and its results and hash move) in place of the "results are unchanged" note for those inputs. The three legacy gas files (`v2_gas_lng_before_292.vdesign`, `v2_gas_lpg_before_292.vdesign`, `v2_gas_lpg_before_313.vdesign`) are not changed: their stored hashes no longer match when they are opened, as for any real old file (`rule_sets_input.rs` asserts it). Also changed: `simulate`, given an explicit river-only Service Area and no Rule Sets, takes the stack a new gas Option stores (ADN 9.3.1, `igc-tank-clearance`, `is2008-a`, `lr-inland-gas`, `ovd`, at the latest versions; `es-trin-2025` is left out because its freeboard Rule reads Option inputs that `simulate` is not given), so its tank sizing agrees with `run` on a new design. A Service Area left out stays "not river-only" in `simulate`, so the Python API's results (pinned to the original Python) do not move; this differs from `run` and the Defaults Profile, which read a missing Service Area as river-only (since issue #925 it is an error). `run` reads an old gas file that stores no Rule Sets with the older set versions (`is2008-a` 1.0.0), as before. The `*_igc_stack` copies in `crates/ovd-format/tests/legacy/` hold the same three legacy gas files with the old IGC stack stored (and their old hashes), so the tests of their other inputs (dome, heads, stern, tug and so on) still prove those inputs leave results unchanged. A new fixture `gas_adn_river_two_wide.vdesign` keeps tanks side by side in the mesh sweeps. The wing row has a tolerance of 1e-9 m and reports the measured clearance less the gap. An ADN distance of the vent mast that a harness case does not give is not evaluated, not 0 m. Tests that need the IGC rows or the IGC damage cases now name the coastal-and-river Service Area or store the IGC stack; tests that pinned the river-only gas default stack pin the ADN one; the mesh sweeps keep their floors of 12 tanks.
- New Rule Set `igc-tank-clearance` 1.0.0 (issue #850, part A of two): the two IGC 2.4.1.2 rows, `igc/2.4.1.2/side-clearance` and `igc/2.4.1.2/bottom-clearance`, with the d(Vc) table, exactly as `igc-2g` holds them (the same rule ids and content, so a stack can hold both sets). It exists so that a Rule Set stack that takes ADN 9.3.1 (`adn-gas`) as its design Rule Set, in place of `igc-2g`, can keep the two rows that size the tank clearance, because the double-hull branch of ADN 9.3.1.11.2 (a) gives no distance from the tank to the hull. On a stack that holds `adn-gas` and `igc-tank-clearance` and not `igc-2g`, the Rule Trace rows of those two Rules carry a `note` that says they size the tank. No default stack holds the set yet (part B, the river-only gas stack, follows), so no design result changes. Text read: IGC Code, resolution MSC.370(93), 2.4.1.1, 2.4.1.2 and 2.4.2 (annex pp. 20-21); the six amendments read change neither 2.3 nor 2.4. The two rows keep their verified status (they are the same Rules as in `igc-2g`).
- CI (issue #852): the fixture-hash check runs in `gate-lint`, beside the Rule Set gate that builds the same `ovd`; `gate-impact` builds no Python extension and runs the design-impact cases on a release `ovd` (the same answers to the bit); the edge-sweep test runs its Options, and the mutant generator its base cases, in parallel processes (the same output); two slow evaluation tests move from pytest shard 3 to shard 1; the pytest shards upload their test times.
- CI: the generated files of every worked example (`results.json`, `trace.md`, the `ga/` drawings and the README tables) are checked against the engine on every pull request and merge group (issue #857). `python3 tools/refresh_examples.py --check <ovd>` regenerates each example in a temporary copy and names each stale file; `python3 tools/refresh_examples.py <ovd>` refreshes them. It replaces `tools/refresh_gas_example.py`. No result moves.
- Methane saturation properties (issue #867): pressure, densities, internal energies and enthalpies of saturated methane from -170 C to -100 C (NIST table in `catalogue/methane_saturation/`), an error outside the table, and the gauge and absolute pressure basis. The latent heat in the boil-off figure now reads this table; the figures do not move.
- The operation profile of a Type C tank's holding time (issue #869, spec 0016): eight new inputs in the group "Gas tanks" for Type C tank Options. `holding_profile` is a list of legs, each a state (`laden_passage` or `idle`), a length in days, for a passage leg a typed passage speed and for an idle leg a typed gas use; the default is the design basis of 20 days laden passage then 10 days idle, marked default. The others are a named preset (`none`, `bv_nr467`, `bv_nr217`; never applied by default), the minimum guaranteed gas use for the ADN row and the domestic load for the IGF row (both zero), the journey duration for ADN, the start pressure of the cargo tanks, the normal service pressure of a fuel tank and a typed fill (all none). A profile with an unknown state, a length of zero or less, or a negative speed or use is refused with a message. A passage leg with no typed speed takes the Option's design service speed, marked default; a typed speed overrides it. The passage credit is zero when the Option has no gas-fuelled consumer. A file saved before reads the defaults, marked default, with one note per Option, and keeps its results hash. Inputs only: no result reads them yet.
- The holding-time model of a Type C LNG tank (issue #870, spec 0016): the tank is stepped every 10 minutes (second order) through the operation profile as a closed homogeneous tank of methane (one saturation state, no thermal stratification, so the real pressure can rise faster), from the loading limit at the start pressure. The loading limit is LL = FL x rhoR / rhoL at the relief setting (IGC Code 15.1.3.1, always); a typed fill above it is refused. The heat leak is recomputed each step from the cargo temperature at the air ambient of the rule over the whole tank surface (IGC Code 7.2: 45 C; ADN 9.3.1.24.2: 30 C). A gas use above the vapour available is capped and reported; the pressure never falls below the start pressure. The result gains a `holding_time` block (the design-basis row, per-leg pressure and fill, the series (every 6 h, plus leg ends and the last point), the gas-use credit, each input with its source), kept out of the results hash. The model is not in the solve yet: no design pressure, wall, weight or other result moves.
- App (issue #886): a new "Damage stability" view in the Stability and Propulsion group. For each Rule Set that brings damage cases (IGC, ES-TRIN, NORMAM, ADN, MARPOL) it lists the cases of each loading condition (flooded Spaces, floating position, mean draught, maximum righting lever, range, area and verdict) and marks the governing case, as the Rule Trace shows it. A case with intermediate stages of flooding shows them. A gas Design with damage cases shows the damage case drawing of the governing case of the condition. Where the Rule Set has no damage cases, the view gives the reason the trace gives. The shell sends the damage drawings with the evaluation, only for an Option whose results hold them.
- River and sea air drafts per loading condition (issue #888): a gas hull's results gain an `air_drafts` block: the river top and the sea top above the keel, the typed `air_draft_limit_m`, and for the laden condition, the light condition and each loading condition the river air draft (the top the limit is checked against, with the vent mast exit unless the mast lowers) and the sea air draft (the sea top less the condition's draught: wheelhouse raised, vent exit always), with the outcome of the river air draft against the limit. The block is outside the results hash (`UNHASHED_KEYS`, now 18 keys): so that no saved hash moves. The intact stability view shows the river and sea air draft of each condition and, when a limit is typed, the limit outcome; `vent_mast_lowerable` changes the river column only. The side elevation of a gas hull labels the river and sea air drafts of the laden and light conditions, and draws the sea top when it stands above the river top. The example's results and side elevations are regenerated.
- App: a principal characteristics strip above every view of an Option (issue #889): length overall, beam, depth, laden and light draught, displacement, lightship, deadweight, cargo, gross tonnage, installed power, service speed, minimum crew and berths. The concept report summary has the same table. One data file, `catalogue/report/principal_characteristics.json`, holds the rows, units and decimals, and both read it; a value the run does not hold shows "not evaluated". No result moves.
- Crew rooms to MLC 2006 A3.1 for a sea-reaching Service Area (issue #892): a `coastal-and-river` deckhouse now sizes each room to the greater of Maritime Labour Convention 2006 as amended (ILO consolidated text including the 2022 amendments) Standard A3.1 and ES-TRIN 2025/1 Chapter 15, and each row of the `rooms` block gains `governing` (`mlc`, `es-trin` or `both`). Applied: A3.1.6(a) headroom 2.03 m; A3.1.9(a), (d), (e) one individual sleeping room and berth each, at least 1.98 x 0.80 m; A3.1.9(f) rating cabin floor 4.5, 5.5 or 7.0 m2 by gross tonnage (under 3,000; under 10,000; 10,000 and over); A3.1.9(k) officer cabin 7.5, 8.5 or 10.0 m2 where no day room is provided; A3.1.9(m) a day room (ESTIMATE 6.0 m2) and the (f) floor for the master, chief engineer and chief navigating officer; A3.1.11(c) one toilet and one shower per six persons; A3.1.11(d) a washbasin in every sleeping room; A3.1.12 a hospital (ESTIMATE 7.0 m2, with the toilet, washbasin and shower of Guideline B3.1.8(4)) from 15 seafarers. Sleeping-room sizes that change: the rating cabin from 3.50 m2 to 4.5, 5.5 or 7.0 m2, and the officer cabin likewise. Washbasins go from one per four crew to one per berth. **No exemption is applied by default**: not the under-3,000 GT ones of A3.1.9(a), (h), (m), 10(a), 11(b) and 15, not A3.1.20 (under 200 GT), and not the relaxation of A3.1.12 for coastal trade; the rooms block and a warning say so. The interim floor of the 40 ft accommodation units is no longer a lower bound for a sea-reaching hull. The crew block gains `officers`, the berths held by officers; the gross tonnage band and the officers join the berths in the rooms loop. River-only rooms are unchanged. The `rooms` and `crew` blocks are outside the results hash: no stored fixture hash moved. Tiers move on small coastal self-propelled hulls: the 60 x 10 m crude and bauxite sweep cases go from 1 to 2 deckhouse tiers (110.7 to 162.0 m2 of accommodation floor over a 131.2 m2 tier), and the lightship, GT and draught of those hulls move with them; the coastal 90 x 14 sweep cases stay at 1 tier (floor 110.7 to 158.5 m2). The floor areas are worked at 2.00 m of headroom (cautious for area); a new check `deckhouse_clear_height` tests the tier height of 2.6 m less 0.5 m for deck structure and services (ESTIMATE) against the 2.03 m of A3.1.6(a). Owner-margin persons who perform officers' duties (the electro-technical officer, a cargo engineer) are sized as officers, and the rooms block says the GT it used and settles only when berths, officers, seafarers and GT band all match the crew block.
- Deckhouse openings placed (issue #912, spec 0011 D17): on a `deckhouse` stern the engine now places the openings of the house: an accommodation entrance on the aft end for each tier, the machinery entrance, the engine room air inlet and the engine air intake, an accommodation air inlet, wheelhouse doors and openable windows on the sides marked gas-tight, and a fixed wheelhouse front window (the default layout: positions, door height and count are ESTIMATES). A typed list, the new input `deckhouse_openings` (rows of `kind`, `space`, `face`, `x_m`, `y_m`, `z_m`, optionally `openable`, `gas_tight`, `tier`, `name`), stands in for it, wholly; a file saved before reads null. Each opening is in `stern_arrangement.openings` with its position, face, kind and space, its distance from the deckhouse front, whether it faces the cargo area and whether it stands in the IGC 3.2.4.1 zone (4 % of L, not less than 3 m, not more than 5 m, from the deckhouse front; MSC.370(93) 3.2.4.1 and 3.2.4.2). L is the load line length (IGC 1.2.31; ICLL Regulation 3(1)(a)): 96 % of the waterline length at 85 % of the depth, without the rudder-stock alternative. New Measures on a new object type `opening`: `opening.distance_from_front`, `opening.faces_cargo_area`, `opening.in_zone`, `opening.openable`, `opening.gas_tight`, `opening.kind`, `opening.space`, `opening.face`; and on the Option `deckhouse.icll_length` and `deckhouse.opening_zone`. No Rule changes here (issue #913), so the four `igc/3.2.4.1/*` rows still read their typed inputs. The block is outside the results hash (it sits in `stern_arrangement`), so no saved hash moved.
- Evaluation cases for the IGC 3.2.4 opening Rules (issue #913, part 3): a new case kind `openings` in `evaluation/`, with an independent oracle `oracle/openings_oracle.py` that works each verdict from the IGC text. 31 base cases sit on each limit (4 % of L, 3 m at least, 5 m at most) and 0.01 m under it, at L = 70, 100 and 140 m, for side entrances, air inlets, openable windows and wheelhouse doors not designed gas-tight; and cases for a front door, a gas-tight wheelhouse side door (passes), one not gas-tight (fails) and a gas-tight wheelhouse door on the front (fails, the strict reading of 3.2.4.2). Every number of every new row is noticed by a rule mutant. The harness-only trace entry (`stern_trace`) takes a list of openings and L. No engine verdict and no Rule Set change.
- Opening inputs and a Measure for the IGC 3.2.4 Rules (issue #913, part 1): a Rule's Applicability may now name five object inputs of the `opening` object, `opening_kind`, `opening_space`, `opening_face`, `opening_openable` and `opening_gas_tight` (the last two take `yes` or `no`), so a Rule picks the openings it governs, as `loading_condition_kind` does for loading conditions. New Measure `opening.clear_of_cargo_face` (true when the opening is not on the deckhouse end that faces the cargo area: the negation of `opening.faces_cargo_area`, so a `check` Rule passes on it). No Rule Set changes in this step and no verdict moves.
- `igc-2g` 4.0.0 (issue #913, part 2): IGC 3.2.4.1 and 3.2.4.2 are checked on the placed deckhouse openings of #912, one row for each opening, with the limit 4 % of L of the load line length (ICLL Regulation 3(1)(a)), not less than 3 m, not more than 5 m. The four rows `igc/3.2.4.1/front-openings`, `side-opening-distance`, `opening-setback` and `air-inlet-setback`, which read typed numbers against the length overall, now apply to a container-block stern only (Applicability `arrangement_style`; a deckhouse stern has the placed openings checked instead), so the set is a major version. Five rows are added for a deckhouse stern, all `verified: false`: `igc/3.2.4.1/no-opening-faces-cargo`, `igc/3.2.4.1/side-opening-setback-placed`, `igc/3.2.4.1/air-inlet-setback-placed`, `igc/3.2.4.2/windows-fixed` and `igc/3.2.4.2/wheelhouse-gas-tight`. IGC 3.2.4.2 is read strictly: no wheelhouse door may face the cargo area, gas-tight or not. A stern with no placed openings (a container-block stern) has the new rows `not evaluated`, never `pass`, and is still checked on the four typed inputs. `igc/3.2.4.2/wheelhouse-gas-tight` covers the front as well as the sides, so an openable wheelhouse window on the front that is not designed gas-tight fails. Of the rows of one Rule on the openings, only the worst opening is the governing row. The coastal gas default stack takes 4.0.0 as the highest built-in version; `igc-2g` 1.0.0 to 3.3.0 are unchanged, and a file that stores one keeps it. No hull number moves.
- One insulation thickness (issue #919): the general-arrangement adapter reads the tank design's thickness where a capacity result carries none, not a stand-in of 350 mm. The 350 mm constant is now `LEGACY_SIMULATE_INSULATION_MM`, the original engine's value for a hand-built tank design and for `simulate` params without the key; a Design never reads it. No result moves.
- U-value and heat leak per tank in the results (issue #919): an LNG Design's results gain a `boil_off_detail` block with `heat_leak_per_tank_kw`, `tank_outer_area_m2`, `u_value_w_per_m2k` (the tank's heat leak over its outer area and the temperature difference; domes, saddles and pipes out) and `boil_off_pct_per_day` (of the cargo carried). The block is outside the results hash (it is worked from inputs and results already in it), so no stored hash moves. The Python `simulate` takes the new insulation inputs through the same path as `ovd run` (`tests/test_insulation_inputs.py`).
- Design change (issue #919): the default insulation density of the type C tanks is 96 kg/m3 for the insulation panel and polyurethane foam (the Defaults Profile table of `tank_insulation_density_kg_m3`; was 60 kg/m3, carried over from the original engine with no source). 96 kg/m3 is the foam the conductivity (0.026 W/m.K, Lee et al., J. Mar. Sci. Eng. 2021, 9, 36, Table 3) is for; the maintainer decided it on #919. The 140 x 29 m coastal LNG reference design's insulation goes from 133.8 t to 214.2 t (about +80 t), and its lightship and draught move with it, the cargo does not (table below). A file saved before the input keeps 60 kg/m3. A pressurised LPG tank has no insulation and does not move.
- Insulation as explicit inputs (issue #919): the tank insulation's thermal conductivity (`tank_insulation_conductivity_w_per_mk`) and density (`tank_insulation_density_kg_m3`) are inputs of the type C tanks, with Defaults Profile tables by Cargo and carriage condition (estimates: conductivity from Lee et al., J. Mar. Sci. Eng. 2021, 9, 36, Table 3; density 60 kg/m3 as before). The heat leak, the boil-off and the holding time read the conductivity; the insulation mass reads the density. A file saved before them reads 0.026 W/m.K and 60 kg/m3, marked default, so its results do not move. A typed insulation type other than the Cargo's default, with either value still the default, gets a soft warning. No existing design moves; the design-impact rows below are the two new sweep cases (a typed 0.052 W/m.K and a typed 120 kg/m3 on an LNG design), which the base cannot run.
- Damage status, issue #923: a run can skip damage stability, and its results and verdict say whether it ran. `ovd run --no-damage` skips it (the default still runs it). `results.json` gets `damage_status` (`run`, `not run`, `not evaluated` or `not applicable`) and `damage_cases` (the cases worked out, or skipped: a time estimate needs it); both are outside the results hash. The damage Rules of a skipped run read `not run`, a new outcome apart from `not evaluated`, and the verdict never says the design "meets every evaluated blocking Rule" then. The engine takes a progress hook (cases done and total, called on the calling thread, and it can cancel the run). The concept report states the status in its summary and in A.11. No result moves when damage runs. The Rule outcome `not run` is in the app's rule table and the damage view. Damage runs once per run: the propeller-sizing and deckhouse-rooms passes skip it.
- Damage on demand in the app (issue #924): open, edit and save run no damage, so they stay quick. The Damage view and the message bar offer "Run damage stability", with a progress bar, the cases done, the time left (measured from the first cases of the run, and kept per machine for the next run) and Cancel. An edit to the Option cancels the run. The web build runs it in a Web Worker. The results hashes do not move. The rule-check table shows an outcome it does not know in the engine's own words and warns, instead of reading "not evaluated".
- Service Area (issue #925): the Service Area is a required input with no default, read the same way by `ovd run`, `validate`, `fill`, the app and `simulate` (so the Python API), for every vessel type. A Design with none is an error with one message that names `river-only` and `coastal-and-river` and the fix. `ovd fill --service-area <value>` and `ovd new --service-area <value>` set it, as typed. Before, a missing one read as river-only in `run` and the app, and applied no Rule Sets in `simulate`. The app shows the field with nothing chosen. A file saved before the input existed is an error until it is set. `website/assets/examples/lrg-gas-89.vdesign` now states river-only (written with `ovd fill --service-area river-only`, which also writes the inputs a version 2 file lacks, as any `fill` does; its triangle budgets did not move). No design in the design-impact set moves.
- Defaults Profile (issue #926): on a coastal Service Area the default tank design pressure of an LNG or LNG and ethane Type C tank is the IGC 4.23.1.2 minimum of each tank (`null`, as for fully refrigerated LPG), not 0.40 MPa. A river-only Design keeps 0.40 MPa. A typed pressure is kept; a saved file that stores a pressure keeps it. A defaulted pressure follows the Service Area when it changes in a session.
- Results (issue #926): `drawing.tank.design_pressure_basis` says how the pressure was set: `typed`, `default` or `igc_4_23_1_2_minimum`. The key is outside the results hash.
- Rule Sets (issue #926): `ovd` 3.2.0 adds `ovd/4.23.1.2/min-design-pressure-reference`, for a river-only Type C gas Design: the design vapour pressure against the IGC 4.23.1.2 minimum Po = 0.2 + A C (rho_r)^1.5, as a `warn` row that never blocks (ADN 9.3.1.23.1 gives no number; the authority or the classification society decides). A coastal Design is checked by the IGC row, and the new row is not applicable there. New Designs take `ovd` 3.2.0 by default; a saved file keeps its version.
- Defaults Profile (issue #926): the Service Area is a key of every default table (`service_area`, after the carriage condition). A table row may name it; a row that leaves it out fits both Service Areas. A profile whose `by` list has the three older keys still loads and fits any Service Area. No default and no result changes in this step.
- Damage view, issue #928: the Damage stability view marks the governing case of each loading condition, and shows its drawing, for every `damage_by_rule` set that names one (the ADN 9.3.1.15 set of a river-only gas Option, and ES-TRIN 28.03 on a gas craft over 110 m). The engine already named these cases; the app dropped them. The damage sheets of an Option are numbered across all its damage sets (`OPTION-1-DC-1` to `-5` of 5), so no two share a document number; each governing case now carries its extent in the results (`x_m`, and `y_m` for a bottom damage that has a width; both unhashed), and the plan shows it as a dimension, and the leaders land at staggered points. `ovd draw` writes the per-set sheets too. No result moves; the coastal output is unchanged.
- Crew (issue #929): a river-only Option with no typed navigation hours now reads 24 h, RPN operating mode B (before, 14 h, mode A1); on a 140 x 29 m river-only deckhouse hull the manning minimum goes from 4 to 5 and the berths from 7 to 8. The RPN note no longer ties mode B to single rooms (RPN 18.02(4) is for modes A1 and A2 only). Type 14 h for the old default.
- Internal (issue #935): the gas damage case loop, the IGC damage data and the Permeability Tables moved into `ovd_core::gas_damage` as typed values, so the arrangement search can call them. `ovd-format` keeps the worker threads, the progress hook and the JSON block. No design change.
- Arrangement search (issue #935): on a stack that evaluates IGC 2.7 damage survival (`igc-2g` 3.0.0 and later), the search runs the damage cases on each candidate that passes the cheap checks and stability, from the most cargo down. A size that fails damage is refined downward, between it and the next size down, to about 0.1 m, and the pick is the most cargo among the candidates that pass. One search works out at most 24 damage runs; at the limit it keeps the best pass so far and says so. A candidate turned down by damage names the Rule, the condition and the case in the list of arrangements tried. On the 140 x 29 x 12 m coastal LNG reference design the pick is two across at about 11.5 m (the unscreened search gave 13.28 m, which fails a side breach across the hold bulkhead). A run that skips damage (the first stage of the app and the Python API) does not screen: it keeps the unscreened pick and says so in `damage_screening`, and the run that follows says what the first stage had picked when damage changes it. The damage progress is cumulative over the search's runs and the answer's, with a planned total that shrinks at the end, so the fraction done never falls. A `.vdesign` Option may now say which stage its stored hash belongs to (`results_stage`, `unscreened` or `screened`, unhashed): `ovd fill` and the app's save stamp the unscreened stage (a fill no longer runs the damage search), and `ovd run` compares like with like and says when the damage screen changes the pick. The size limit is provisional until #1009 (the free surface of the cargo in a breached tank) lands.
- Arrangement search (issue #935): when the stack screens by IGC 2.7 damage survival and the run works damage out, the search chooses the number of tanks along from 2, 3 and 4 (the profile's number first), by the most cargo among the candidates that pass damage; equal cargo goes to the fewest tanks, then the fewest along. A typed `tanks_in_line` pins it. The first evaluation (damage not run) keeps the profile's number, and the run that works damage out says what it changed, number along included (`damage_screening.tanks_along`). The whole run works out at most 24 damage runs over all numbers along, every share of the tank diameter and every depth pass, plus one for the answer; a later depth pass reuses the verdicts of the candidates an earlier one screened, so it keeps the pick the earlier pass found when the budget is gone. On the 140 x 29 x 12 m coastal LNG reference design the pick is two across by three along (13.38 m tanks, 23,101 m3) in place of two along (11.53 m, 18,324 m3). The size limits are provisional until #1009 (the free surface of the cargo in a breached tank) lands.
- Python (issue #937): `simulate(p, damage=False)` builds an Option the way `ovd fill --as-new` does and returns the results of `ovd run`. A key left out takes the Defaults Profile value, where it meant "the engine before that input existed". A required input left out (`cargo`, `hull_form`, `formation`, `length_overall_m`, `beam_m`, `service_area`) is an error that names it; no starter value is used. The old names (`loa_m`, `depth_m`, `freeboard_min_m`, `eta_d`, `speed_max_kn`, `lightship_k_t_per_m3`, `channel`, `vessel`, `self_propelled`, `atb`) and the glossary names are both accepted. `cb`, `midship_coefficient`, `ruleset` and the six `crew_*` keys are refused, each with its reason. An input that does not apply to the Cargo, Containment, Formation or `when` value raises, where it was ignored. A Cargo the Containment cannot carry raises `TypeError`, where it returned `{"error": ...}`. A dict that uses an old name and no `hull_form` is built as `raked_box`, and one with neither `formation` nor a flag as a pushed barge; a dict in glossary names must give both, as a file must. The result gains `rule_trace`, `cost`, `calibration`, `gross_tonnage`, `crew`, `rooms`, `stern_arrangement`, `spaces`, `gas_fuel`, `holding_time`, `damage_status` and the convoy, lock and pusher blocks. Damage stability is off by default: pass `damage=True`. The Python API page is `docs/python-api.md`. No saved file, the app or `ovd run` moves. The calibration of the installed-power factor still calls the old engine entry; a follow-up re-fits it on the new path.
- Tests (issue #939): a parity guard for the dict-to-Option step of Python `simulate` (`crates/ovd-format/tests/api_parity.rs`, `tests/test_parity.py`). It builds each example and fixture Option from its stored inputs as a dict and checks every input value against the file path (`ovd fill --as-new`); leaves out the Profile-defaulted inputs, all at once and one at a time; checks every schema input is accepted; and checks one Design of each Cargo Containment gives the same results by dict and by file (in Python, against `ovd run`). A river-only Option with no stored number for the river limits gets the design-impact sweep's non-binding pair (6.0 m draught, 40 m air draft) on both sides (issue #1034). The `api` entry has a new test seam, `option_inputs`, that returns an Option's input values with no run. No result moves.
- Damage is a second stage in the Python API, with progress and cancel, issue #940. `ovd.simulate.simulate_damage(params, progress=None, cancel=None)` builds the Option as `simulate` does and runs the damage cases. Its result equals `simulate(params, damage=True)` on the whole value. `progress(done, total)` is called as cases finish; `cancel()` returning true stops the run and the call returns the results with `damage_status` `not run`. Both are called on the calling thread, so Ctrl-C raises `KeyboardInterrupt` and an exception in either is raised from the call. The compiled core now lets go of the GIL while it calculates, in `eval` as well, so other Python threads run during a call. No result moves.
- The deckhouse openings and the app read the per-tier plan, issue #943 (step 3 of 3). On a stepped deckhouse the default layout puts each tier's entrance on that tier's own aft face and across that tier's own width (an access tier is the trunk under the wheelhouse, narrower than a room tier), and the machinery openings stand on tier 1. The front face is the same for every tier, so the zone measurements do not change. `default_layout` and `place` keep their signatures; `default_layout_stepped` and `place_stepped` take the tiers' faces. The stern results block gains `room_tiers` and `access_tiers`, and the Stern & crew view lists both.
- The deckhouse tier-count check says nothing of access tiers when there are none (it no longer reads "0 for access (0.0 m2 each)"), issue #943.
- Deckhouse tiers are sized from what they hold, issue #943 (step 2 of 3). Room tiers hold the rooms table, one stairway for each tier above the first and a service allowance of 20 m2 (an estimate: casing, workshop, stores); they keep the full width and the front face, and are shortened from the aft end. Tiers that only lift a fixed wheelhouse (access tiers) are the wheelhouse plan and a stairway. Deckhouse area, volume, steel, cost and gross tonnage are sums over the tiers; the steel's centre of gravity is the volume centre of the tiers. On the 140 x 29 m river-only case the wheelhouse front and the eye height are unchanged. A smaller house changes what the tank fit can pick, and a design can now take larger tanks, which add a tier and raise the air draft; cargo and lightship can then rise (a short machinery space can also need more tiers than before). Results gain `deckhouse.room_tiers`, `access_tiers` and `service_allowance_m2`. Lightship falls on the river-only deckhouse case.
- The deckhouse carries a plan for each tier, issue #943 (step 1 of 3). `deckhouse.tiers_plan` in the results lists each tier's kind (rooms or access), aft and forward x, width, floor height and area. The deckhouse area and volume are sums over the plan. No result moves: every tier is still the full footprint.
- Damage case sheets (issue #957): the leaders of the flooded-Space labels no longer cross, and no arrowhead lands on another leader (the arrowheads slide along their Spaces to clear them). A governing damage case with no `x_m` extent is now an error that names the case; before, the sheet lost its extent dimension without a word. `ovd draw` reports it too. Results and hashes do not change.
- Liquid hulls count, report and cancel damage like gas hulls, issue #961. The ADN, MARPOL, ES-TRIN and NORMAM damage cases of a liquid bulk hull now run through the same ordered runner as the gas cases: they spread over worker threads, the progress hook counts them on the calling thread, and a cancel ends the run with the same "cancelled" error and no results. `damage_cases` is given for a liquid hull whether damage runs or not, and a skipped run gives the count a full run works out. No result moves when damage runs.
- Damage (issue #987): a damage breaches a Type C tank only if it reaches the tank's steel, not the outside of its insulation (IGC 2.4.2 measures to the shell). On the 140 x 29 m coastal LNG reference design this removes every bottom-damage breach of a tank, which made the 11.0 m tank fail and 11.1 m pass; at a 12.0 m tank the failing damage rows fall from 26 to 8, and at 13.0 m from 58 to 24. The damage block is outside the results hash, so no hash moves.
- Damage (issue #988): at the intermediate stages (25, 50 and 75 %) of an IGC damage case, a breached Type C tank holds sea water to the stage's fraction of its flood and keeps its cargo for the rest, as its cargo leaves in step with the inflow (spec 0012 D18a, replacing D18). The method is in the damage block's `method` text and the rule trace. Liquid bulk stages are unchanged. The damage block is outside the results hash, so no hash moves.
- Blind Distance limit by Rule Set (issue #989): the limit the wheelhouse is sized to, in the arrangement search and in the Rule Trace alike, is read from the blocking Rules of the stack's Rule Sets (`blind_limits`), not from a constant. ES-TRIN 7.02(2), 250 m unladen, is in both default stacks; a coastal stack adds SOLAS V/22.1.1, two ship lengths or 500 m, whichever is less, light and laden, and the least limit of a condition binds. The wheelhouse lift now also meets the laden limit. The `solas-v22` Rule Set 2.0.0 makes the two blind-zone Rules block (1.0.0 and 1.1.0 warn, and stay as they were); a new Option takes 2.0.0. The sightline check and the tug's sightline notes name the Rule that sets the limit instead of citing ES-TRIN. Not modelled: the 10 degrees either side and the blind sectors of SOLAS V/22.1.2, the ES-TRIN supplies condition (half supplies), a ballast condition, and the ES-TRIN 25.01 exemption of a sea-going vessel.
- Wheelhouse eye height (issue #990): the helmsman's eye of a tug over its barges is 1.65 m above the wheelhouse floor, as ES-TRIN 2025/1 Art. 7.02(3) states (`ES_TRIN_EYE_ABOVE_FLOOR_M`); before it read 1.50 m, an estimate carried over from the original engine. A new Option already took 1.65 m for its own wheelhouse from the Defaults Profile. The engine default for a missing input, and the value a file saved before the input existed keeps, stay 1.50 m (ADR 0007), so those files do not move. The pushed and ATB fixtures' stored results hashes are re-stamped.
- Air draft report and bridge clearance (issue #991): the results carry an `air_draft_report` (outside the results hash) with the air draft light and laden and the highest point named (`tank_dome`, `hatch_coaming`, `deck`, `stern_block`, `deckhouse` or `vent_mast`). A new input, `bridge_clearance_m` (the clearance under the lowest fixed bridge on the route; none by default), gives a warning, never a block, when the light air draft (ballasted where ballast is carried) is over it; the warning names the highest point and the source of the limit. A file saved before has no bridge clearance. `air_draft_limit_m` is unchanged: it is a design limit and still blocks. Saved Designs and the fixtures store the new input as null.
- Damage and drawing with tanks above the deck (issue #992, phase 4): tests pin that with `tank_top_above_deck_m` set (0 m or above) a side breach across the bulkhead between the tank rows floods both holds, the governing damage case is named, each flooded hold ends at the deck (nothing above the deck, the tank tops or the weather shield, gives buoyancy), and the shield on or off leaves the hull's hydrostatic table as it was. The damage model needed no change. The side and section views label the shield "WEATHER SHIELD, NOT WATERTIGHT" when the input is set; without it the label and the drawings are unchanged.
- Review nits of #1023 (issue #992): when the weather shield is the high point of a river-only hull, the vent exit is reported as governed by `shield_top` (it was named `dome_top`); a warning says so when the depth that follows the tank has not settled after three runs; a test pins that a higher shield needs more wheelhouse lift for the Blind Distance limit.
- Tank top above the deck by default (issue #992, phase 5): a new gas Option now stands its tanks above the main deck, and the moulded depth follows the tank (the maintainer's decision of 2026-11-07). Coastal and river: `tank_top_above_deck_m` 2.0 m, with the weather shield (`weather_shield_thickness_mm` 6 mm). River only: the new input `tank_top_above_deck_od_fraction` 0.5 as the most the share may be (up to the tank's widest point, the deck at the tank axis), with no shield (`weather_shield_thickness_mm` 0, whose soft range now starts at 0). The three defaults are by Service Area in the Defaults Profile. A file saved before keeps none for the height and the share, and 6 mm for the shield, so its depth and its results are as they were; a typed `moulded_depth_m` wins over a default height with no warning (a typed height still warns). There is no calibration case for a coastal gas barge with its tanks standing above the deck; the 2.0 m is the maintainer's figure. The depth is the double bottom, the support and the tank diameter less the height, and never less than the draught limit plus the least freeboard. The stored `moulded_depth_m` of a new Option is the ratio default it started from; the engine's depth is `dims.depth_m`.
- Every new coastal gas Option moves: the depth falls and the tank diameter may grow (the depth no longer limits it), so the tank count, the cargo, the lightship, the draught, the air draft and the stability and damage results move, each from the standing height and the shield. A new river-only gas Option moves the same way, and loses its shield mass. The share search (river only): the search tries 0.5 first and steps down (0.375, 0.25, 0.125, none) only when the share above fails the intact checks; it then screens that share by damage, and the next share down too if it fails damage. The share chosen is in `arrangement.tank_top_above_deck_od_fraction` (the limit in `..._limit`), the height in `tank_top_above_deck_m`, and `ovd run` prints a line for it; the app shows both. At most two damage-screened searches share one damage budget (the limit of the search, 24 runs). The table below lists the moved designs of the design-impact case set.
- Files (issue #992): the current fixtures, the website gas example and the sensitivities example store `tank_top_above_deck_od_fraction` as none (default); their results do not move.
- Tank top above the deck (issue #992, phase 1): a new gas input `tank_top_above_deck_m`, the height of the top of the tank shell above the main deck at its highest point. 0 is tanks in hold. Left out (the default, and what a file saved before holds), nothing changes: the depth is the one typed, or the depth-to-beam ratio default, and every result is unchanged. Set, the depth of each arrangement the search tries follows its tank: the double bottom, the support and the tank outer diameter, less this height, to the millimetre, and never less than the draught limit plus the least freeboard (at 0 the deck stands 0.3 m above the tank top, an estimate). The depth is settled by repeating the build, because the bow rake, and so the tank, depends a little on it. A height above the tank diameter is turned down with the reason in the arrangements tried. A typed `moulded_depth_m` wins over the input, with a warning. Results carry `arrangement.tank_top_above_deck_m`, `tank_top_above_keel_m` and `depth_follows_tank` only when the input is set. The Defaults Profile holds the later default by Service Area as the rule `tank_top_above_deck_default_rule` (coastal 2.0 m, river only half the tank outer diameter); it is read and checked, and not applied yet.
- Hydrostatic table (issue #992): its last row is at the exact depth, not at `depth * 10 / 10`, which can be one floating-point step above the depth (14.684 m is one) and has no waterplane, so a hull of that depth failed. No fixture, website example or worked example hash moves (`tools/check_fixture_hashes.py` matches every one).
- Files (issue #992): the current fixtures, the website gas example and the sensitivities example store the new input as none (default); a file saved before still gets it as a fixed value with a note.
- Weather shield over tanks that stand above the deck (issue #992, phase 2): with `tank_top_above_deck_m` set, the result holds `arrangement.above_deck`: whether the shield is fitted, its mass (already in the lightship, the existing shield of issue #410), its top above the deck, the top of the highest thing above the deck (for the sightline), and the projected side and front areas above the deck as the windage (estimates, an upper bound for bare cylinders; there is no wind heel model yet). The shield is weight and windage only: it gives no freeboard (the freeboard is the depth at the side less the draught), no hull girder credit and no buoyancy, and the block says so (`weather_shield_watertight` false, `weather_shield_freeboard_credit_m` 0, `weather_shield_hull_girder_credit` false). With the tanks in hold (`tank_top_above_deck_m` 0) there is no shield, whatever `weather_shield_thickness_mm` is. Without `tank_top_above_deck_m` nothing changes.
- Sightline and air draft over standing tanks (issue #992, phase 3): with `tank_top_above_deck_m` set, a fitted weather shield that stands higher than the tank domes (its top is the tank top plus `weather_shield_clearance_m`) is the high point of the cargo area. It is the obstruction of the sightline and the top of the air draft, and the highest point is reported as `weather_shield`. Without the input the dome top stands as before. `arrangement.above_deck` also reports `dome_top_above_deck_m`, and its `top_above_deck_m` is the highest of the shield, the dome and the tank top; `weather_shield_mass_t` is never negative zero.
- The depth that follows the tank is found once (issue #992): a probe stops before the costly stability stage and takes the arrangement with the most cargo among those that pass the cheap checks, and the run is done once with that depth, so the draught limit, the design draught and the installed power come from it. The depth the run gives is checked against the probe, and the run is repeated with that depth (at most twice more) when stability turned the probe's pick down. `arrangement.depth_passes` says how many runs it took. Each arrangement is capped by its own depth less the freeboard, not the depth the run started from. The draught limit floor of the depth also applies with `optimise_depth`.
- The forward house stands aft of the collision bulkhead (issue #994, rework). Every result reports the forward perpendicular and the collision bulkhead plane under `geometry` (`forward_perpendicular_x_m`, `collision_bulkhead_from_fp_m`, `collision_bulkhead_x_m`). A new input `collision_bulkhead_m` (none gives 0.04 L, ES-TRIN 2025/1 Article 3.03(1)(a)) sets its distance. The `wheelhouse_forward` house has its front at the plane, or 3 m inside the stem if that is further aft, and the cargo zone ends at its aft face; the cargo length this costs is reported, and the warning says why. A new check, "house aft of collision bulkhead", and four Rule rows in two new Rule Set versions: `es-trin-2025` 2.2.0 (three rows) and `igc-2g` 4.2.0 (one row). The new `geometry` keys change every stored results hash, so the fixtures, the website example and `examples/` are re-stamped. The 80 x 9 m forward-house design in `damage_refine_bounds` carries 405 t, not 475 t: its cargo zone is 0.68 m shorter, its depth takes three passes, and the last pass has one damage run left. The arrangement search no longer stops its walk at the damage-run limit: it goes on with the verdicts an earlier depth pass kept, which cost no run (it took a 5.06 m tank, 294 t, before this fix). Why the table below moves every case: each change is an addition. The three `geometry` keys are new in all 291 cases; the three ES-TRIN 3.03 Rule rows are new in every Rule Trace, and every other row's Rule Set reads `es-trin-2025@2.2.0` (was 2.1.0); the check "house aft of collision bulkhead" is new in the 188 cases that report an arrangement; one gas case that already had no feasible arrangement lists that check among its failures. No cargo, mass, stability or cost figure moves in any case.
- The forward house of `wheelhouse_forward` (issue #994) has its own placed openings, read strictly against IGC 3.2.4: its aft end faces the cargo area, so no entrance or air inlet is there, the wheelhouse doors stand on the sides beyond the 4 % of L zone, and the entrances are on the fore face. The cargo vent mast now stands where it is as far as it can be from the openings of both houses, and its distance to the forward house is a new Measure (`vent.distance_to_forward_house`) and in the results (`vent_distance_to_forward_house_m`). New Rule Set versions: `igc-2g` 4.1.0 (three rows for the forward style: openable windows on the aft face, the 8.2.11.1 vent distance to the forward house, and the 3.2.5 A-60 boundary of the aft face as a not-evaluated note) and `ovd` 3.3.0 (the forward wheelhouse's Blind Distance check has its own Rule). New Options take them; saved files keep the versions they pin. No other style moves.
- A `wheelhouse_forward` Option is flagged for a hazard study, issue #994. The stern arrangement block holds `hazard_study` (`required`, and a list of reasons, each with an id and its text); every other style holds `required: false` and no reasons. The reasons: no gas-cargo vessel in service has this layout, the crew is split across the cargo deck, the view aft is not settled (the wings, and cameras as an open item), the bow motions where the Service Area reaches sea, and, for a file pinned to a stack with no Blind Distance Rule, that the forward eye has no Blind Distance check at all. On a Service Area that reaches sea the Option also gets a warning about the bow accelerations (about 1.2 times the stern's, IGC 4.28.2.1); no Service Area refuses the style. The concept report puts a boxed "Hazard study required" at the top of its summary and words the trace verdict as a verdict, not an approval. Nothing is hashed: no results hash moves. Correction to the entry for the forward house's rules (PR 3): on a forward design the old `ovd/aft-block/wheelhouse-sightline` row is not applicable, not "not evaluated", and the new forward Blind Distance Rule judges the check.
- A forward wheelhouse (`wheelhouse_forward`, issue #994) is always checked for its Blind Distance, on the ES-TRIN limit when the Option types none: with the eye ahead of the cargo, only what stands ahead of it (the bow) counts, so no lift over the cargo is asked. The results also say what the wings see aft along the hull side (`wing_view`, `stern_arrangement.rear_view`): a warning-level check, and two new Measures, `wheelhouse.wing_sees_hull_side` and `wheelhouse.wing_short_by`. Cameras for the view aft (ES-TRIN 7.02(3)) stay an open item; none is credited. No other style moves.
- The views draw the forward house of `wheelhouse_forward` (issue #994): an outline under the wheelhouse in the side elevation and the plan, labelled FORWARD HOUSE, and in the plan a dimension from the cargo vent mast to the forward house, the distance the Rule judges. The wheelhouse and house labels stand in the column of labels so no leader crosses another. The forward house and wheelhouse steel were already in the mass and the trim; tests now pin that the block's centre of mass moves forward and the ship in ballast floats more by the bow. Hazard-study wording corrected: the reason `no_forward_blind_distance_check` is now `no_blind_distance_check` ("No Blind Distance check was run"), the bow-motion words say the 1.2 is an estimate from the guidance formula of IGC 4.28.2.1, and the phrase about the ICLL 39 bow height is dropped. No other style moves.
- New Arrangement Style `wheelhouse_forward`, issue #994, flagged for a hazard study. The machinery and the main accommodation stay aft in a deckhouse; the wheelhouse stands in a small house over the forepeak, with a watch room and a muster point. If the bow rake is too short for the house, the house takes cargo length and a warning says how much. The house is steel by volume, joins the gross tonnage and is priced on its floor. No existing style moves: no design in the design-impact set changes and every fixture hash matches. The house sizes are estimates. First of several changes for this style.
- Dev and test builds optimise ovd-format, the rules kernel and every outside library, as they already did the core; debug assertions and overflow checks stay on. The Rust tests are spread over the twelve CI jobs again from current times: the suite has grown about six times since the last split. A slow unit test of a library stays in the hash share, since the split file names integration tests only.
- The web tests end every browser and driver they start, on every exit path, and keep their temp files in one folder per run that the run removes. One chromedriver serves each test file instead of one per test; each test's browser ends with the test. A test, a test file and the whole run each have a time limit, so a hang fails instead of waiting for ever, and the run fails if any process it started is still alive. Test files run three at a time.
- The web harness's own test file stops and removes only its own folder at its end; before, it killed every process that named the run's shared temp root, which took down the browsers of the test files running beside it.
- The web harness's own tests never leave a helper process behind: the stand-in writer exits when its test file's process is gone and after 30 s at most, every case stops whatever of it is still running, and the cases' folders live under the run's root, which the run script removes.
- The web tests remove a browser's profile only once no process uses it any more, so a Chrome still writing to it for a moment after its session ends no longer fails a test that passed (`ENOTEMPTY`). A removal that still fails is reported; the run's own clean-up removes the folder, and the run still fails if any of its processes is alive.
- Stern & crew view (issue #887): a new view in the Drawings group for a self-propelled Option. It shows the Arrangement Style, the deckhouse tiers, the wheelhouse type and why, the outfit warning of a deckhouse, the manning Rule Set, the crew, the minimum crew and the berths, the cross-check Rule Set, and, for a gas Option, the vent mast exit height and distance and the gas fuel system items. The rooms table of a deckhouse (issue #780) is in it; the deckhouse drawing comes with issue #783. The run has a new `stern_arrangement` block outside the results hash; no hash moves.
- Calibration (issue #317, part 2): eight more published tank weights are tank weight records in `calibration/tank_cases.yaml`, with their sources (`sources.yaml` P9 to P17). One is a 16,000 m3 bilobe tank of about 1,400 t (single shell and scope inferred, not stated) (0.0875 t per m3). Four are vacuum-insulated marine fuel tanks (147, 220, 400 and 900 m3 at 0.42 to 0.60 t per m3), tagged `vacuum_insulated` so they are never read against single-shell records; the 400 m3 mass is a forecast (`forecast_not_as_built`), and the sources disagree on the 147 m3 and 220 m3 tanks (the spread is in `flags`). Three land vacuum tanks are reference rows only, marked `not_imo`. All are low confidence, held out and not run. The published single-shell range in the report is now 0.087 to 0.115 t per m3 (the bilobe point is 1,400 / 16,000 = 0.0875), and it leaves out vacuum-insulated and not-IMO rows. No fit, factor or tolerance changes, as decided on the issue: no refit.

## 0.3.0 (2026-10-30)

OVCD is now Open Vessel Designer (OVD). The repository, crates, the `ovd` command, the Python package (`open-vessel-designer`, `import ovd`) and the app use the new name. The old names no longer work. Design files keep the `.vdesign` extension, but files saved by 0.2.x do not open in 0.3.0.

0.3.0 is the first release shared with expert reviewers.

Highlights, since 0.2.4:

- 3D model (spec 0009). A 3D view of each Option that reads as a vessel: the hull, the Type C tanks with their heads and domes, the weather shield, the Deck Items, the wheelhouse lowered and raised, and the propulsors. Three View Presets, a half-model cut, a deck cut, a section plane and the sea at the shown waterline. The model exports as glTF, STL, OBJ and an offsets table.
- Tank Spaces in the results. A gas Design's results list each Type C tank as a Space, from one Tank Layout that the drawings, the 3D view and the checks share.
- Propulsors. One Propulsor Layout places the drive units, shafts, rudders and bow thrusters for the drawings and the 3D view. The stern block of a specified Propulsor lays out one unit per propulsor. New propeller checks, and a default propeller at a transom or pram stern sized to the light draught.
- Bow rake cap. A new input, `bow_rake_max_length_m` (default 10 m, an estimate), caps the bow rake of deep hulls. A file saved before keeps no cap and its results.
- Draught cap. The draught a dry bulk hull reports now sits on its cap, so its freeboard meets `min_freeboard_m`.
- Settings dialog. The Display Language, the theme and the Defaults Profile move to a Settings dialog in the app bar. The theme is Dark by default.
- Liquid bulk. Crude oil and diesel are Cargoes, with integral tank hulls, a capital budget, loading conditions with cargo tanks, damage stability (ADN 9.3.2.15, MARPOL Annex I Reg. 28), oil outflow and a tank-barge calibration.
- Hull Forms. The hull gives its own Sections Table, and hydrostatics and stability read it. New Hull Forms: V-bottom, chine, offsets and `shipd` with bulbs. Bilge radius, sheer and camber shape the hull.
- Formations. Pushed, towed and ATB Formations that include their tug get a `formation` block: powering, the coupling force, the pusher's sightline over its convoy, an arrangement plan and a tug GA.
- Rules. New Rule Sets for liquid bulk, freeboard, stern, wheelhouse and ATB notes, and a default Rule Set stack by Service Area. The Rule Sets this release freezes are listed below.
- Gas barges. Tank arrangement inputs (`tanks_across` and more), the IGC minimum design pressure of each tank for refrigerated LPG, the tank plate as ordered and its dome, gas fuel and boil-off.
- App. The results hash of each Option in the Compare table, a Ballast tanks view, a Convoy totals view, and a bottom panel that follows its width.
- Release. The package can be published to PyPI from a `v*` tag with trusted publishing.

Read this before you use this build:

- Files saved by 0.2.x do not open (see above). The examples and fixtures in the repository are re-saved.
- Results move for many designs. See the design-impact entries in `## Design changes`.
- Concept and preliminary design only. Results are not verified.

Calibration cases outside their band (issue #431). These 15 cases (20 results) are known for this release. Each is a held-out case, never used in a fit, that runs as a box barge because the core has no deck or pontoon model (`calibration/README.md`). No case has been investigated one by one, so each cause below is a likely cause, not confirmed.

- `cbc-1951-deck-195x35` (lightship -26.8 % against ±20 %): likely cause, not confirmed: a deck barge runs as a box hull, and the box k and box Cb may not carry over.
- `cbc-2762-deck-276x55` (lightship -20.4 % against ±20 %, deadweight +10.6 % against ±10 %): likely cause, not confirmed: a deck barge runs as a box hull, and the box k and box Cb may not carry over.
- `cbc-julius-deck-300x100` (deadweight +10.1 % against ±10 %): likely cause, not confirmed: a deck barge runs as a box hull, and the box k and box Cb may not carry over.
- `vl-deck-345ft` (deadweight +15.6 % against ±15 %): likely cause, not confirmed: a deck barge runs as a box hull, and the box k and box Cb may not carry over.
- `meb-dcb26-78x16.5` (deadweight +16.8 % against ±10 %): likely cause, not confirmed: a deck barge runs as a box hull, and the box k and box Cb may not carry over.
- `vl-pontoon-33.7x7.8x2.0` (lightship -45.6 % against ±30 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `vl-pontoon-30.0x11.2x2.5` (lightship -43.7 % against ±30 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `vl-pontoon-50.0x12.0x2.8` (lightship -44.4 % against ±30 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `vl-pontoon-80.0x24.0x5.0` (lightship -32.7 % against ±30 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `wilcarry-250-45x8` (lightship -39.7 % against ±20 %, deadweight +48.1 % against ±10 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `wilcarry-300-36x8` (lightship -45.3 % against ±20 %, deadweight +16.4 % against ±10 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `wilcarry-350-33x9.5` (lightship -61.8 % against ±30 %, deadweight +76.1 % against ±15 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `wilcarry-501-30x11.2` (lightship -33.9 % against ±20 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `wilcarry-1711-50x18.8` (lightship -28.9 % against ±20 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.
- `wilcarry-1750-45x20` (lightship -47.1 % against ±20 %, deadweight +23.6 % against ±10 %): likely cause, not confirmed: a flat-top pontoon runs as a box hold.

The bow rake cap (issue #661) moved one held-out case inside its band: `meb-dcb23-ptich` (D = 8.0 m) now gives 6,327 t deadweight, not 6,167 t, against 6,222 t published (+1.7 %, was -0.9 %).

Rule Sets released with 0.3.0 (14). From this release each listed file never changes; a fix is a new version. Every one is `draft`. A Rule marked unverified has not been checked against the text of its source; the last column says who checked the others (an AI agent checks against the edition held; it is not a review by a person).

| Rule Set | Version | Status | Rules | Unverified | Checked, by |
|---|---|---|---|---|---|
| `is2008-a` | 2.0.0 | draft | 10 | 3 | 7 (agent) |
| `adn-tank` | 1.0.0 | draft | 18 | 18 | 0 |
| `marpol-i` | 1.0.0 | draft | 11 | 11 | 0 |
| `normam-202` | 1.0.0 | draft | 5 | 5 | 0 |
| `es-trin-2025` | 1.0.0 | draft | 12 | 11 | 1 (agent) |
| `icll-freeboard` | 1.0.0 | draft | 2 | 2 | 0 |
| `icll-freeboard` | 2.0.0 | draft | 2 | 2 | 0 |
| `rheinschpv` | 1.0.0 | draft | 1 | 1 | 0 |
| `solas-v22` | 1.0.0 | draft | 2 | 2 | 0 |
| `abs-barges` | 1.0.0 | draft | 2 | 2 | 0 |
| `igc-2g` | 1.1.0 | draft | 15 | 8 | 7 (agent) |
| `igc-2g` | 2.0.0 | draft | 15 | 8 | 7 (agent) |
| `lr-inland-gas` | 2.0.0 | draft | 9 | 8 | 1 (agent) |
| `ovd` | 3.0.0 | draft | 48 | 48 | 0 |

- Drawings: the title block names the owner "OPEN VESSEL DESIGNER" (it still said "OPEN VESSEL CONCEPT DESIGN" after the rename). The nine GA views of `examples/gas-140x29-coastal-lng/` are drawn again; only that title-block line changes. No result moves.
- `tools/old_name_gate.py` also fails on the old long name, with a space or a hyphen, so a missed "Open Vessel Concept …" or `open-vessel-concept-…` shows up in the fast gate.
- ICLL freeboard Rules read the real freeboard (issue #659): `icll-freeboard` 2.0.0 compares the freeboard at the laden draught (new Measure `freeboard.laden`, moulded depth less the laden draught, ICLL regulation 3(8)) with the type A table 28.1. Version 1.0.0 compared `min_freeboard_m`, which is the ES-TRIN safety clearance (default 0.3 m), so every coastal Option at the default failed the Rule and `fit` found no feasible arrangement, whatever the real freeboard. The Measure changed, so the two Rules have new ids: `icll/28(1)/type-a-tabular-freeboard-laden` (block, self-propelled) and `icll/28(1)/type-a-tabular-freeboard-laden-barge` (warn, barges). A new coastal Option takes 2.0.0. A file that stores 1.0.0 keeps it and its verdicts, with the usual "newer version built in" warning; re-select the default stack to take 2.0.0. A hull that loads down to the safety clearance still fails (a 76.5 m dry-bulk hull at 0.3 m against 0.793 m); a volume-bound hull, such as a 140 m LNG barge with about 8 m of freeboard, now passes. The gas arrangement search reads the same Measure for each candidate (depth less the carried draught, as `freeboard_at_payload` does). Results hashes do not move: the Rule Trace is outside the hash.
- Desktop app (issue #671): the app now declares the `.vdesign` file type (exported type `org.africanrivercorridors.ovcd.vdesign`, conforming to `public.json`) and registers as its editor. A Design handed to the app from outside now opens: on macOS from Finder, "Open With" or `open -a` (the opened-file event); on Windows and Linux as a path on the command line. If the open Design has unsaved changes, the app asks first, as **Open** does.
- Rename (spec 0010, ADR 0022): the crates are `ovd-core`, `ovd-format`, `ovd-cli`, `ovd-py`, `ovd-shell`, `ovd-web` and `ovd-app`; the command is `ovd` (`ovd.exe`, `ovd.wasm`); the app is OVD, with the identifier `org.africanrivercorridors.ovd` and the file type "OVD Design"; environment variables start `OVD_` and browser storage keys `ovd.`, and the old ones are not read, so the app shows the first-run notice again and starts with no stored Design or settings. The project Rule Set is `ovd` 3.0.0, with the Rules of the old 2.1.0 and ids that start `ovd/`; its earlier versions are gone, and `RELEASED.json` no longer lists the old id. A file that stores the old Rule Set id fails with one error that names the rename. Every `.vdesign` in the repository stores `ovd` 3.0.0 with its hash. No result and no results hash moves: every fixture and example gives the same results before and after, apart from the Rule Set id, version and hash. The website moves from `/ovcd` to `/ovd`, with no redirect. `tools/old_name_gate.py` (in the fast gate) fails on the old name outside the history. The design-impact table has one row, the case that types the Rule Set id: the engine before the rename cannot read `ovd`, so that case failed there and computes here; the other 252 cases do not move. The worked example `examples/gas-140x29-coastal-lng/` is re-run with `ovd`: `results.json`, the GA views and the README results hashes now match `main` (they predated #694, #702 and #708, which moved only the thruster and propulsor positions; no figure in its tables moves). `tools/design_impact.py` reads the CLI package and binary names from the tree it builds, so it can build the base of this change.
- Docs (issue #681): spec 0009, a 3D vessel you can read (Type C tanks, deck units, wheelhouse lowered and raised, propulsors, view presets and cuts), and ADR 0021 (tank-shaped Spaces and an Outfit layer). No code change.
- Release (issue #1): a new workflow, `publish-pypi.yml`, publishes the package to PyPI when a `v*` tag is pushed. It uses trusted publishing (no token), runs the release gate first, and waits for the maintainer to approve the `pypi` environment.
- Design change (issue #280, maintainer decision of 2026-10-22): the end-bulkhead space aft and forward of the gas tanks follows the type G rule, 0.20 m for domed tank ends (0.50 m for plane ends; Lloyd's Register inland waterways rules Pt 4 Ch 4 3.5.3, ADN 2025 9.3.1.11.3(a)), in place of 0.60 m aft (the type C cofferdam) and 0.50 m forward. They are now two stored inputs, `aft_end_space_m` and `fwd_end_space_m` (Gas tanks group). A new Option takes 0.20 m from the Defaults Profile; a file that lacks them keeps 0.60 m and 0.50 m with one note, so no existing file moves. The aft separation stays 2.00 m (the opening setback governs), so the cargo gain comes from the forward end: 0.30 m more cargo zone (issue #381 later measures the setback from the cargo area). User-visible change in the Python API: the defaults of `GasSeparationInputs` (cofferdam and forward end space) move from 0.60 m and 0.50 m to 0.20 m, and the cargo of `fit`, `compute` and `simulate` for a gas Design rises accordingly. Examples of new Options: the CN II motor gas barge 2,021.2 t to 2,033.4 t (+0.6 %), a 60 x 11 m hull 714.4 t to 726.2 t.
- Design change (issue #282, maintainer decision of 2026-10-22): the IS Code areas end at the angle of down-flooding where it is below 40 degrees (IS Code 2008, MSC.267(85), Part A 2.2.1). The angle is a new optional Option input, `downflooding_angle_deg` (Loading conditions group; none by default and for a file saved before). With an angle below 40 degrees typed, the 0-40 and 30-40 areas run to it (GZ interpolated between whole degrees) and the criteria are named for it; an angle not above 30 degrees leaves no area between 30 degrees and the angle, so that criterion fails. `is2008-a` 2.0.0 (unreleased, edited in place) replaces `is2008/A.2.2.1/area-0-40` and `area-30-40` with `area-to-40-or-downflooding` and `area-30-to-40-or-downflooding` (new Measure `gz.area_to_downflooding`; the gate needs new ids when a Measure changes), and adds the note Rule `is2008/A.2.2.1/downflooding-angle-not-given`, not evaluated, shown when no angle is typed: the areas then run to 40 degrees and a design may pass what 2.2.1 would fail with the angle. The engine has no openings with heights, so it does not compute the angle (issue #592). No result moves for a design that types none.
- Calibration (issue #335, spec 0006 section 7): the calibration runs tank barges. Every `hold_type: tank` record of `cases.yaml` (41) and 12 new reference vessels (`tank_barge_cases.yaml`: ROB21, RT63, 005ROB04, RST27, RST12, RST25, 005RST01, RST05, RST11, ST19, RST43C and the CDS Tanker 110) run through the tank-barge model of `tank_lightship.yaml` (lightship = k x L x B x D + outfit; deadweight from the box-barge Cb). Each new vessel was read on its source page, and the page checksums are in `sources.yaml` (M15 to M25, R1; no figure without its basis). `calibration/results.md` has a new section 5a. The 15 cases of the k-fit subset are labelled in-sample (mean absolute deadweight error 2.6 %); the 21 banded held-out cases are out of sample (mean absolute error 21.9 %, 8 inside the band). A self-propelled vessel and a cargo capacity have no band, and the report says why. New bands (`tank_barge_bands.yaml`) are starting values for the maintainer, equal to the dry-barge bands. A band miss is a warning only. No engine result moves.
- Damage stability (issue #341, spec 0006): a liquid bulk Option has the ADN 2025 9.3.2.15 and 9.3.3.15 damages, and the two `damage-stability` Rules of `adn-tank` are evaluated. The damages are a side damage 0.79 m (type C) or 0.59 m (type N) inboard of the side and a bottom damage 3.00 m wide and 0.59 m or 0.49 m high, each 0.10 L but not under 5.00 m long, at every position along the hull that floods a different set of compartments (a ballast space is cut at the cargo tank bulkheads beside it; cargo and slop tanks are full, ballast spaces, cofferdams and the pump room are empty at 95 % permeability). A new module, `damage_stability`, works out the floating position of the damaged hull by the lost buoyancy method on the Sections Table (waterplane height, trim and heel, damped Newton solves), and the righting lever beyond the equilibrium. The Measure `stability.damage` (object type `damage-case`) is true for a damage when the heel at equilibrium is at most 12 degrees and the righting lever beyond it reaches 0.05 m with an area of 0.0065 m.rad up to 27 degrees. Each damage is a row of the Rule Trace, and the results have a `damage` block (kept out of the results hash, like the Rule Trace, so no results hash moves). Not modelled, and said so in the Measure: the intermediate stages of flooding, the non-watertight openings (27 degrees stands in for the first), the flooding of undamaged compartments, and the end spaces beyond the cargo zone. MARPOL Regulation 28 and NORMAM-202 5.23.8 and 5.23.9 stay `not evaluated` (their extents reach the cargo tanks), with their gaps rewritten. The unreleased `adn-tank` 1.0.0 is changed in place: two Rules are evaluated and the gap text of two sets is new. The solver is checked against closed forms for a wall-sided box barge (the righting lever to 1e-6) and against an independent grid integral of the equilibrium conditions. No published damage case with righting lever figures was found, so that acceptance line is open.
- Damage stability (issue #341, spec 0006): the `damage-stability` Rule of `marpol-i` (Reg. 28) is evaluated for a liquid bulk Option under that Rule Set, for every size. The new Measure `stability.damage_marpol` (object `marpol-damage-case`) has the extents of Reg. 28.2, which reach the cargo tanks: a side damage `(1/3) L^(2/3)` long (at most 14.5 m) and `B/5` deep (at most 11.5 m); a bottom damage `(1/3) L^(2/3)` long (at most 14.5 m in the forward 0.3 L, at most 5 m elsewhere), `B/6` wide (at most 10 m forward, 5 m elsewhere) and `B/15` high (at most 6 m), placed along and across the hull at every position that floods a different set of compartments. A hull of more than 150 m has the damage anywhere in its length (28.1.1); at 150 m or less it lies between adjacent transverse bulkheads (28.1.3), and a bulkhead is damaged only beside a bay shorter than the damage (28.2.5.1). The criteria are 28.3.2 (heel at equilibrium at most 25 degrees) and 28.3.3 (a range of 20 degrees beyond equilibrium with a righting lever of 0.1 m and an area of 0.0175 m.rad within it); `DamageCriteria` has the new `range_beyond_deg` for it. A damaged cargo or slop tank floods at 95 % and the oil keeps its mass. The results have a `marpol_damage` block (outside the results hash, like `damage`). No result hash moves. Still missing for #341: a published damage case with righting lever figures to check the whole method against; and in the MARPOL step the openings (28.3.1), the intermediate stages (28.3.4), the 30 degree allowance of 28.3.2 (needs deck edge immersion), the machinery space of 28.1.2, steps and recesses (28.2.5.2), the bottom raking damage of 28.6 (20,000 t and above) and the oil kept in a damaged tank. Reg. 23 (oil outflow) is the next step; NORMAM-202 5.23.8 and 5.23.9 stay not evaluated.
- Oil outflow (issue #341, spec 0006): the `accidental-oil-outflow` Rule of `marpol-i` (Reg. 23) is evaluated, and the Rule Set has a Rule for the cargo tank length of 23.3.2. From 5,000 t deadweight, the new Measure `oil_outflow.ratio` (object `oil-outflow`) is the mean oil outflow parameter OM over the largest OM that 23.3.1 allows for the cargo volume (0.015 up to 200,000 m3). OM is worked out by the damaged tank method of 23.4 to 23.9: cargo at 98 % filling and permeability 0.99, the probabilities of breaching each cargo and slop tank by a side or a bottom damage, the side outflow as the whole tank, the bottom outflow by pressure balance at tides of 0 and -2.5 m, and `OM = (0.4 OMS + 0.6 OMB) / C`. Under 5,000 t the new Measure `cargo-tank.marpol_length_ratio` is the length of each cargo tank over the longest tank of 23.3.2.1 to 23.3.2.3 (10 m or the formula by the bulkheads abreast and bi/B). The method reproduces the tank barge worked in the explanatory notes (Res. MEPC.122(52), part C 1): C, the nominal density, the probabilities, the outflows of each tank, OMS, OMB and OM agree to the rounding of the notes (0.5 %). The results have an `oil_outflow` block (outside the results hash). No result hash moves. Model choices, written in `oil_outflow.rs`: the hull is a prism with a flat bottom shell, L is the overall length, the load line draught is the draught of the full load, the inert gas overpressure is 5 kPa, C3 is 1.0, fuel tanks in the cargo block are not modelled. Still missing for #341: a published damage case with righting lever figures to check the damage stability method against (the oil outflow now has its published case). Reg. 19.3 and 27 stay not evaluated above 5,000 t; NORMAM-202 5.23.8 and 5.23.9 stay not evaluated.
- Cargo (issue #342, spec 0006 section 8 row 15): a second oil, diesel fuel to EN 590 (`diesel_en590`, UN 1202), as data rows only: a Cargo row, a grade row (`DIESEL_GRADE`, in Python `CRUDE_GRADES` too), a fixture (`diesel_integral_tanks_pushed.vdesign`) and three design-impact cases. Its values come from the ADN 2025 Table C row for UN 1202, EN 590 (read in full: hazard labels 3+N2+F, type N, open cargo tank, tank walls distinct from the hull, relative density 0.82 to 0.85 at 20 deg C): the flowchart gives type N open with walls distinct from the hull, as that row does, and the `adn-tank` type N Rules apply by their existing applicability. What the table does not state (the flash point, the vapour pressure, the density inside the range) is an estimate with the basis written. It is `development` like crude oil. No Rust code branches on the Cargo: a test finds the new key in `cargo.rs` and `crude_grade.rs` only. Design gap, recorded as the ticket asks: the Table C maximum degree of filling for this cargo is 97 %, and the liquid fill ratio default is 0.98 for every liquid bulk Cargo (the Defaults Profile has no value keyed by Cargo); type 0.97 for diesel until the profile has one. No existing result moves.
- Rule (issue #355, after the Formation powering of #359): `es-trin/ESI-III-6.2.1/coupling-force` in the unreleased `es-trin-2025` 1.0.0 is now evaluated. It is a note whose value is `formation.coupling_force_kn`, the ES-TRIN ESI-III-6 2.1 force 270 x P_B x L_S / B_S x 10^-3 kN, with the pusher's installed power, length and beam. It applies to a pushed barge or convoy that includes its pusher; without the pusher it does not apply. An ATB no longer lists it (its linkage is rigid, and the Formation block has no coupling force). The Rule Trace is not hashed, so no results hash moves.
- Test (issue #359): `es-trin/5.06(1)/speed-13kmh` on a pushed barge or convoy reads the deep water service speed of the Formation powering (since #615), and does not apply without the pusher. A new test checks both sides of 13 km/h (a pusher sized to 7.1 kn passes, 6.9 kn fails). No result moves.
- Propeller Checks (issue #355): three new Rules in the unreleased `ovcd` 2.1.0, each a warning. `ovcd/propulsion/propeller-fits-stern`: the propeller diameter is at most the largest the Stern Form allows. `ovcd/propulsion/immersion-light`: the shaft axis is under the water by at least 0.76 diameters (0.71 ducted) at the lightest aft draught of the loading conditions; not for a tunnel stern; the axis is taken at half a diameter above the base. `ovcd/propulsion/blade-load`: the delivered power of one unit at the Installed Power is at most 400 kW per m2 of disc (500 ducted). The `powering` block of a self-propelled result gets five new keys that these read: `propeller_diameter_m`, `shaft_axis_height_m`, `blade_load_kw_m2`, `blade_load_limit_kw_m2`, `propeller_ducted`. Every self-propelled Option with a specified Propulsor gets a new results hash.
- Design change (issue #355, the maintainer's decision): a default propeller at a transom or pram stern is sized to the light draught, so a new self-propelled hull passes `ovcd/propulsion/immersion-light`. The diameter is the Stern Form's D_max, but no larger than keeps the shaft axis 0.76 D (0.71 D ducted) under the lightest aft draught of the loading conditions, rounded down to 0.05 m. The run is done again with that diameter until it fits (at most four runs), because a smaller propeller makes the stern block lighter and the light draught smaller. A new stored input, `propeller_diameter_basis` (`light_draught`, the default, an estimate; `stern_form`, D_max), keeps D_max for a file saved before. A typed diameter, a tunnel stern and an unspecified Propulsor do not change. A Design that a user changes can still warn. Every new gas Option moves (a transom stern is the gas default; dry and liquid bulk take a tunnel stern and do not move). On a 110 x 11.4 x 6.0 m propane hull: D 3.71 m to 1.05 m, stern block 251 t to 107 t, lightship 1,653 t to 1,508 t, installed power 621 kW to 941 kW (a smaller disc is less efficient), immersion ratio 0.01 (warn) to 1.07 (pass), blade load 0.88 of the limit (pass). A few gas cases still warn, where the light draught falls as fast as the diameter (an LNG hull, the tank head and tank liquid pressure sweep cases, and the gas down-flooding opening case). The Python API reads a left-out key as `light_draught`.
- Evaluation harness (issue #355): `kind: stern` cases keyed by rule id for the Blind Distance, speed, redundancy and propeller Rules of `es-trin-2025`, `solas-v22`, `rheinschpv` and `ovcd`, with an independent oracle (`evaluation/oracle/stern_oracle.py`) and generated boundary cases (the Blind Distance 249 and 251 m, the speed 12.9 and 13.1 km/h, a 110.1 m craft with and without a bow thruster). The engine has a new evaluation entry point, `gas_stability.stern_trace`. 0 false passes and 0 false fails.
- Calibration (issue #359, part 2): the pushed Formation allowance is fitted. `calibration/formation_cases.yaml` holds two pushers with a published installed power and a published convoy: the SDP 4600 (16 barges of 61 m x 15 m, 3,000 t each; in-sample) and the CDS 4115 (12 barges; held out). `python3 tools/formation_calibration.py <ovcd> --write` runs each as a pushed convoy, fits `formation_resistance_allowance` and writes `calibration/formation_results.md` and `calibration/formation_factors.yaml`. The fitted value is 1.6, with status `estimate`. Its basis says so: one vessel fitted, the convoy speed assumed at 7 kn, and a held-out miss of -12.4 %. The modelled pusher power is 5,368 kW for the published 5,369 kW (in-sample), and 3,494 kW for the published 3,990 kW of the held-out case (-12.4 %, inside its 30 % band). #647 fits it again when a second sourced convoy exists. The sources print no convoy speed for most pushers, so both cases run at 7 knots (the CDS 4115 design speed, published; assumed for the SDP 4600), and the barge sizes of the CDS 4115 are derived from its convoy size. Three more records (RApide 4600-Z3 and two others) cannot run yet and are listed with the reason. The Defaults Profile `formation_resistance_allowance` is 1.6 for a pushed barge and a pushed convoy (was 1.00) with the soft limit raised from 1.5 to 2.0; an ATB stays 1.05 and a towed barge 1.00. A new pushed Design that includes its pusher gets a larger pusher; a file that stores the input keeps its value.
- Feature (issue #359, part 1): a pushed Design that includes its pusher (`tug_included`, true for a new Design) gains a `formation` block in its results. The pusher is sized for the Formation in a loop of at most 5 passes (tolerance 1 %): its dimensions, machinery and steel come from the power it needs, and the power comes from the Equivalent Hull, which is the barges and the pusher taken as one hull. The block gives the power and the service speed in each environment, the bollard pull and the coupling force (ES-TRIN 2025/1 ESI-III-6 2.1, with the pusher length as L_S and the pusher beam as B_S). All of it is uncalibrated: the label is in the unhashed key `calibration.formation`, and the pusher depth (draught + 1.0 m) and the 0.5 m double bottom of its machinery items are Estimates. The fixture hashes of the pushed Designs moved because they gain the block. The calibration against built pushers is part 2.
- The pusher sees over its convoy (issue #360, part 1): with the tug's sightline method `blind_distance`, the result of a pushed barge, a pushed convoy or an ATB with its tug has `formation.sightline`. It gives the Blind Distance light and laden over every barge ahead (each barge's highest point at its forward end), the wheelhouse lift the ES-TRIN 7.02(2) limit of 250 m needs, and whether the lift is enough. The eye is at the forward face of the wheelhouse, at mid-length of the tug, with the floor on its deck (estimates). A tug that cannot see far enough gets the warning `warn-formation-blind-distance-lift`. A file with `margin` (the stored default) is as it was.
- New drawing `arrangement-plan` (issue #360, part 1): one sheet for a pushed convoy, or a pushed barge or an ATB with its tug. The plan shows the barges and the tug, the overall length and beam, the barge length and the coupling points. The profile below shows the light condition and the tug's sightline over the convoy, with the wheelhouse raised. `ovcd draw` writes it beside the GA views; a pushed convoy gets only this sheet in place of the message "no drawings of a pushed convoy yet". The pusher's own GA is not drawn yet.
- The tug gets its own GA (issue #360, part 2). `ovcd draw` writes `tug-ga` for a Formation that includes its tug: one sheet with the side elevation and the plan. It shows the push knees, the machinery spaces of the tug's sizing, the engines (hidden), the propellers with their shafts, nozzles, rudders and flanking rudders (an azimuth unit as leg and pod), and the wheelhouse, lowered and raised. Its data is the new `drawing.tug` block, which is not in the results hash. The positions of the propellers, rudders and push knees are drawing proportions, not results, and a note on the sheet says so.
- Feature (issue #361): a towed barge that includes its tug (`tug_included`) gains a `formation` block in its results. The barge and the tug are separate hulls: the resistance is the resistance of the barge plus that of the tug at each speed, times the Formation resistance allowance (1.00, an Estimate). The tug is sized by the sizing loop of #359 with the towing ratios: length 23 m x (P / 3,000 kW)^0.45, beam one 2.5th of its length, draught 0.42 of its beam (Estimates). The block holds the power and service speed in each environment and the bollard pull; it has no Equivalent Hull and no coupling force (a hawser is not a rigid link). One barge is towed until a Formation holds a count of barges. New Rule `es-trin/21.05(2)/no-downstream-towing-over-86m` in the unreleased `es-trin-2025` 1.0.0: a craft longer than 86 m is not authorised for towing downstream (a warning on a towed Option). New fixture `towed_barge`. The design-impact check shows no change: no existing Design is a towed barge with a tug.
- Formations (issue #362, spec 0007, part 1 of the ATB: the Notch and the tug sizing; the Equivalent Hull and the ATB powering come with #359): the barge of an `atb` Formation has a Notch. `ovcd-core::atb` sizes the ATB tug from the barge unless typed (length 0.28 of the barge length, beam 0.53 of its beam, draught beam over 2.33) and the Notch from the tug unless typed (0.50 of the tug length deep, the tug's beam and 0.30 m wide), and `Hull::build` cuts it into the Sections Table after the Stern Form (`HullShape.notch`; `apply_notch`, #465). The Notch takes its volume, LCB and waterplane from the sections, so the capacity, the draught and the stability of an ATB barge see it. A Notch of zero depth or width gives the plain barge bit for bit, and every other Formation is unchanged. Only `atb` Options move; the tug and Notch inputs were already in the file.
- Formations (issue #362, spec 0007, part 2 of the ATB: the powering): an `atb` Formation that includes its tug (`tug_included`) gets the `formation` block of a pushed one, with the tug sized from the barge (0.28 of its length, 0.53 of its beam, draught beam over 2.33; typed values kept) and the Equivalent Hull of the barge and the tug less the Notch the tug sits in (length barge + tug - notch depth, the barge's beam and draught, the block coefficient of the displaced volumes over L x B x T). The Formation's resistance is that hull's by the single-hull method times the Formation resistance allowance (1.05 for an ATB); the power and the service speed come in each environment from the tug's propulsor, with the tug's own lightship in the displacement. The block holds the Notch depth and has no coupling force (a pusher's formula; the ATB's linkage loads are approval items). The method is `unverified`. A pushed Formation's block is unchanged. Calibration: `calibration/atb.yaml` and `atb_powering.rs` compare the model with the Aveogan, the 550 Class and the Kim M. Bouchard: the still-water deep-water power the model needs at the service speed is 0.29 to 0.43 of the published installed power (which also covers shallow water, seaway and bollard pull; the barge depths are estimates).
- Rules (issue #363, spec 0007 "Rules"): the new Rule Set `abs-barges` 1.0.0 (draft) holds two notes for an ATB, from ABS Rules for Building and Classing Steel Barges, January 2024, Part 5 Chapter 3 Section 1: `abs-barges/5-3-1.1.3/two-vessels` (paragraph 1.3: the tug and the barge are classed as two separate vessels, so the approval of each is its own) and `abs-barges/5-3-1.11.3/notch-wing-walls` (paragraph 11.3: the barge's wing walls at a notch need an analysis that takes torsional shear as well as primary and secondary shear and bending, by finite element analysis). Both are approval items: `not evaluated` note rows with their gaps, `applies_when` the Formation kind is `atb`, so they appear in the Rule Trace of an ATB Option and not for any other Formation. The set is in each default stack of `coastal-and-river` (a file keeps the stack it stored; a new Option takes the new one); two new Measures, `formation.separate_vessels` and `formation.notch_wing_walls`, name what the notes are about. No result moves.
- Drawings (issue #363, spec 0007 "Drawings"): the GA plan and side elevation of an `atb` barge draw its Notch and the tug in it. In plan the outline has the Notch cut at the transom (full depth, the tug's beam and 0.3 m wide, half the tug's length deep, or as typed); the tug, when the Option includes it, is an outline with a pointed bow inside the Notch, its bow 0.3 m short of the Notch's end wall, and the coupler is two short bars across that gap (plain lines: the standard's symbol library has no coupler yet). In profile the Notch's end wall is a hidden line and the tug a side outline at its own draught. The results carry the dimensions in `drawing.atb` (not in the results hash). Another Formation draws what it drew. The new `arrangement-plan` view (spec 0007, #360) is not part of this.
- Calibration (issue #365): the stern block of a self-propelled Design with a specified Propulsor is calibrated against built ships. `calibration/propulsion_cases.yaml` gains `stern_block_case`: 28 ships and published standard designs (tugs, pushers, tankers, bulk carriers, gas tankers) whose aft peak and stern block are measured from the general arrangement on the maker's or designer's sheet (derived lengths with the source, its SHA-256, the scale and the reading tolerance; 23 are fitted, 5 are kept out with the reason). `python3 tools/stern_block_calibration.py <ovcd> --write` runs the layout against them and writes `calibration/stern_block_results.md`. The layout was 4.7 m (28 %) too short on average (RMS 5.8 m). Two fitted Estimates fix it: the aft peak is 2.5 m (was 1.5 m) and the drive room or shaft run plus the engine room are drawn 1.4 times as long, for the switchboard room, workshop, stores, auxiliaries and access. The mean error is now -0.3 m (RMS 3.3 m; inland ships only -0.7 m, RMS 2.8 m); 9 of the 28 ships are outside the new band (`stern_block_m` in `bands.yaml`, +-25/30/35 %, an estimate). The shaft mass, the gas rooms and the battery room do not take the factor. A Design with an unspecified Propulsor keeps its stern block, so no old file moves; the stern block of a Design with a specified Propulsor is longer, and the cargo zone shorter by as much.
- Gas opening setback (issue #381): the 2.00 m setback of an entrance or openable window is now measured from the end of the cargo area, so the aft end space counts as part of the aft separation, not toward the setback. New stored choice input `opening_setback_basis` (`tank_end` for a file saved before, `cargo_area` for a new Option). The aft separation grows by 0.20 m, which takes back about two thirds of the cargo gain of the end space change (CN II cargo 2,033.4 t to 2,025.3 t). `lr-inland-gas` 2.0.0 (unreleased) drops its setback Rule (`lr-inland/3.3.7/opening-setback`). The Python API default of the gas separation inputs changes with it.
- Cost (issue #401, step 2): the bottom-up hull steel of a gas barge, which the capital budget prices, is higher. Its structure factor is 2.0 times the plating, not 1.4 (an Estimate, `GAS_HULL_STRUCTURE_FACTOR`). The bottom-up steel is now about 0.10 t/m3 of L x B x D (median 0.102), where it was 0.077, so it agrees with the top-down steel of the lightship (median gap -2 %, was +30 %); the hull steel line of the budget is 43 % higher, the unit total 3 to 12 % higher (median 5.7 %). The reference vessel library (designer estimates, not weighed ships) gives 0.145 t/m3 for 92 to 110 m cargo vessels. The lightship, the stability and the results hash do not change: `cost`, `cost_masses` and `steel_delta` move, and none of them is in the hash. The legacy API keeps 1.4.
- Cost (issue #402, basis item 13): a new Cost rates input, `tank_internals_fraction` (default 0.5, an Estimate), splits the tank structure surplus (tank shells x (structure factor - 1)). That share is priced at the tank shell rate, as stiffeners and ring frames in tank steel; the rest, the saddles, stays at the supports rate. The share is an assumption: no source read gives the split. The maintainer decided to state the assumption (profile, basis page 10, the `cost.tank_internals` result and the app line) in place of waiting for a source. The capital budget of a new gas Option rises by the share of the surplus times (shell rate less supports rate); with the example rates and 0.5, about 0.5 x the supports mass x 8,000 per t. The lightship does not move, and the budget is outside the results hash, so no results hash moves (the design-impact check gives no design change). A file saved before takes 0 and keeps its budget; a share of 0 gives the earlier pricing.
- Cost (issue #404): a gas barge result now warns when the top-down hull steel of the lightship and the bottom-up hull steel that the cost prices differ by more than 20 % of the bottom-up steel. The limit is an Estimate, to calibrate against the reference vessel library. The message gives both masses and the delta. The cost keeps pricing the bottom-up steel. Only the `warnings` list changes.
- Hold section drawing (issue #408): the midship section of a dry bulk hold now draws the hold side from the inner bottom to the top of the hatch coaming, where the volume model takes the top width. Before, the drawing put the top width at the deck and drew a separate vertical coaming. For the sloped hopper fixture the drawn hold area was 16 % more than the model area; now they are equal. A box hold looks the same. No result changes.
- App (issue #426, part 4): a new "Ballast tanks" view in the Stability and Propulsion group. It lists the ballast tanks (name, kind, side, capacity, centre of gravity) and, for each condition that carries ballast, the plan: fill, mass, centre and free surface moment of each tank, with the ballast mass in the heading. A condition with no workable plan says so. A Design saved before the IS Code conditions shows a note instead. The drawings already show the ballast tanks of gas and liquid bulk hulls.
- Drawings (issue #426, part 4): the plan, side elevation and typical section of a dry bulk hull in the IS Code loading conditions show the ballast tanks: the wing tanks hatched in plan and section, the double bottom hatched in section, and both named. The tanks come from the compartment model through a new `drawing.ballast_spaces` block, which is outside the results hash. A Design saved with the legacy conditions draws none. No result moves.
- Freeboard Rules, second reading (issue #428): the ES-TRIN Rules now cite page 17. For a dry-bulk vessel with open holds, the safety clearance (Article 4.01(1) and (2)) is measured to the top of the hatch coaming, so the freeboard must be the clearance less the coaming height, not below 0. A hold that cannot be closed spray-proof and weathertight is typed as open. A covered hold, a tank vessel and a gas vessel keep the 300 mm check to the deck edge. The load line check (table 28.1, read at the length overall, which is the stricter reading) blocks only a self-propelled vessel. A barge with no propulsion of its own gets a warning, because an unmanned barge with small gasketed openings may take 25 % less (Reg. 27(14)(c)). The 150 mm Rule is now marked verified. No case design changes. The two Rule Sets are still unreleased, so they change in place.
- Design change (issue #431, the maintainer decision): the forum-sourced box-barge point `us-hopper-195x35-generic` (practitioner statements, not a primary source) is dropped from every fit: its case stays in `calibration/cases.yaml` with the new field `exclude_from_fit` (reason: forum source, not used in the fit), so it is still run and banded. The fitted box lightship factor k goes from 0.1093 t/m3 (n = 3) to 0.1086 (n = 2); the fitted box-barge Cb on LOA from 0.928 to 0.927; the tank lightship factor fitted from it from 0.1141 to 0.1134. The Defaults Profile follows: `lightship_factor_t_per_m3` is 0.1086 for a box hold and 0.1134 for integral tanks, and the engine constant for integral tanks is 0.1134. A new dry bulk or liquid Option without a typed factor has a hull lightship term 0.6 % lower (0.1086 against 0.1093). 93 of 230 case designs move (table below). A file that stores its own factor keeps its results hash.
- Calibration (issue #431): a calibration case outside its band blocks a release unless the CHANGELOG entry of that release names it and says why, or its case file already records why (`accepted_miss`, `exclude_from_fit_cb`). `python -m vessel_designer.calibration --release-check <version>` checks it, and the `calibration-bands` job of `release.yml` runs it. At this commit 20 cases outside their band have no recorded reason: the next release entry must name them.
- Hull Forms (issue #452, spec 0008): the `shipd` Hull Form is built, without bulbs. `ovcd-core::shipd` is a Sections Table generator written for OVCD from the Ship-D parameter and constraint definitions (Bagazinski and Ahmed; the dataset doi:10.7910/DVN/MMGAUS, CC0 1.0); each definition settled from the dataset's documents is recorded in the module header, and no code is copied. `shipd_parameters` (the dataset's header names; LOA, Bd and Dd come from the Option's length, beam and depth) reaches the hull; a Design's checks name each failed constraint by index and name, and refuse a bulb (#453). The Defaults Profile's parameters are a shallow, nearly flat-bottomed hull of the benchmark sample. A ShipD Design is cut at 41 stations and 20 height levels, so it stays fast; in the IS Code loading conditions a run still takes about 21 s (#567). The benchmark (`cargo run -p xtask -- shipd-benchmark`, `calibration/shipd/`): 100 hulls each of the dataset's Constrained Randomized Sets 2 and 3, at a finer cut; 95 % of Set 2 and 98 % of Set 3 pass, Set 2 exactly on the spec's 95 % line. New fixture `shipd_dry_bulk.vdesign`. Old files keep their hash; the design-impact table shows the new case.
- Hull Forms (issue #453, spec 0008): the `shipd` Hull Form has its bulbs. `bit_BB` and `bit_SB` now build a bow bulb and a stern bulb: ellipsoids with the 14 bulb terms, joined to the hull at each height below the design draught by a quartic fillet that matches value and slope at both ends. The fillet's curvature row is written from the definition (the dataset's code has `6 x^2` where the second derivative has `6 x`); the benchmark report lists the hulls where the two rows differ. The stern bulb starts a share `Kappa_SB` of `Ls` along the stern taper (the code and its comment say `Ls`, the overview PDF says `Lb`; the reading is `Ls`). The constraints 36 to 48 are built from the constraints PDF (the dataset's code has the sign of row 40 the other way round); a bulb needs a zero deadrise or a positive keel radius. A Design no longer refuses a bulb. The section check no longer reports two straight edges on one line as a crossing (a rounding difference of 1e-12 or less). Benchmark: 100 hulls of Constrained Randomized Set 1 with a bulb, at the finer cut: 82 pass the pass rule of #452 and each of the 18 outside is listed with the draughts where it is out: 12 only at the two lowest draughts (small immersed volume), 3 only at the deck-level waterplane, 3 between. Old files keep their hash; the design-impact table shows the new case.
- Vessel Model (issue #454): `vessel_model::assemble` builds the Vessel Model of an Option from what the engine already placed: the hull's Sections Table, the main deck and the inner bottom, the bulkheads the general arrangement draws, and the Spaces (holds or cargo tanks, ballast tanks, the gas separation, the machinery spaces of the aft block), each with a kind and a name. New Space kinds `cargo_hold`, `void`, `machinery` and `peak_void`. `ovcd_format::option_vessel_model` gives the model of a design Option. No new inputs; no result reads the model, so no results hash moves.
- Design change (issue #455): Spaces are clipped by the hull (`compartments::clip`, spec 0008 "One compartment model"). Each hull section is clipped by the Space's convex section and the result is integrated along x by Simpson's rule, split where the shape changes. A Space wholly inside the hull keeps its prism values bit for bit. The fore peak tank is now the whole bow void, clipped by the bow rake: with a rake that rises the full depth its volume is the same as before, but its centroid and its fills follow the rake (water in the rake sits higher and further aft). Bilge radii and rakes that cut the double-bottom, wing and aft peak tanks give their true volumes. The ballast capacities and centroids in `loading_conditions` move, and so do the ballast conditions that use them. The Vessel Model's Spaces are clipped too; a dry bulk hold loses its coaming part, which lies above the deck. No check changes its verdict on the design-impact cases.
- Vessel Model (issue #456): meshes from the core (`ovcd_core::mesh`). The hull is a closed mesh of the ruled quads, slot walls, step faces and end caps; there are deck and waterline strips, bulkheads, and each Space as its prism. Each part is one group. `ovcd mesh --hash <file>` prints the SHA-256 mesh hash of each Option (`ovcd_format::mesh_hash`), and the web parity check compares it with the WebAssembly session (`Session.mesh_hash`). The mesh is not in the results hash (ADR 0018), so no results hash moves.
- Vessel Model (issue #457): the front end reaches the Vessel Model through the platform layer, on both platforms. The calls are `meshes(option)` (typed arrays: f32 positions and u32 indices, with the group table and the mesh hash), `sectionAt(option, x)`, `spaceInfo(option, name)` and `waterlines(option)`. The web build uses `Session` methods; the desktop app uses Tauri commands, and its vertex data arrives as raw bytes, not JSON. `AppState` keeps the run of the Option the 3D view last asked about until that Option changes, so a moving section plane does not run the Option again. No result changes.
- App (issue #458): a new "3D" view in the Drawings group shows the Vessel Model of an Option in three.js (pinned to 0.186.1): orbit, zoom, pan, reset, the profile, plan and body plan views, and the arrow keys. Layers: the hull (translucent while an inner layer is on), decks, bulkheads and one per kind of Space, coloured by family from theme tokens. The structure layer is shown disabled ("from phase 3"). Click a Space, or pick it in the list, to read its volume and centroid from the core. Without WebGL the view says so and lists the Spaces. No result moves.
- App (issue #459): the 3D view has a section plane and a waterline. A switch and a slider move a clipping plane along the hull and draw the core's section outline at that position. A drop-down shows the waterline of each loading condition, with its draughts and trim as the results give them. No result moves.
- Exports (issue #460, spec 0008 "Phase 2: exports"): `ovcd export --format gltf -o <file.glb> [--option <name>] <file.vdesign>` writes the Vessel Model of an Option as a glTF 2.0 binary: one node for each layer (`hull`, `decks`, `bulkheads`, `spaces`, `waterlines`) with one child node for each part, named for it (a deck or bulkhead key, a Space name, a loading condition), one material for each layer, the meshes of #456 as the geometry. `--hash` prints the SHA-256 of the bytes instead, for the parity check. The writer is `ovcd_format::export::gltf_glb`; the web crate has `export_gltf` and the web app `exportModel` (the desktop shell has none yet). The `.glb` of every fixture passes the Khronos glTF validator with no error and no warning (CI job `gltf-validate`, `tools/gltf_validate.mjs`), and the WebAssembly parity check compares the bytes of the web build with the native ones. No result moves.
- Exports (issue #461, spec 0008 "Phase 2: exports"): `ovcd export --format stl|obj|offsets-csv` writes the closed hull to the deck as a binary STL or an OBJ (outward normals, watertight, in hull axes, metres), or the Sections Table as an offsets CSV in the import format of #451. With `--below <condition>` an STL or OBJ is the part of the hull under that loading condition's waterline, closed by a lid. The writers are in `ovcd_format::export` and the web crate has `export_model(option, format, below)` (the web app `exportModel`), so every surface writes the same bytes; the WebAssembly parity check compares them. The exported meshes are closed (every edge in two triangles, found from the file's own coordinates) with the sections' volume within the ruled-quad error, a clipped one holds the immersed volume of the sections within 1 %, and the offsets CSV of an offsets Option read back gives the same results hash. A Python test (skipped without Capytaine, meshio and trimesh) loads the clipped STL of gas and crude fixtures in Capytaine, which finds it closed with the displaced volume within 1 % of the condition's. No result moves.
- Feature (issue #464): a gas-fuelled Option (power source `gas_fuelled`) gets the gas its gensets burn and a boil-off check. Each environment of `powering` gains `fuel_gas_kg_per_h` and `fuel_gas_kj_per_kwh`: the shaft output (the electric need over an alternator efficiency of 0.955) at the load of the sets that run, at the fuel-gas consumption of the Wartsila 20DF Product Guide 1/2018 (p. 3-1, 6L20DF, gas mode: 8048, 8219, 8326 and 8862 kJ/kWh at 100, 85, 75 and 50 % load; gas lower calorific value 49,620 kJ/kg, Note 4 p. 3-3). **This is a stand-in Estimate:** the Weichai source of the genset table gives no gas consumption, and no maker's sheet for those sets was found. A new `boil_off` block holds the heat leak into the LNG tanks (conduction through the insulation at 45 C air, IGC Code 7.2; the conductivity is an Estimate from a polyurethane foam table) over the latent heat of methane (NIST saturation table, 511.77 kJ/kg at -162 C). Two warning checks join the result: "cargo as fuel" (IGC 16.1: methane only; 16.9.1: another cargo gas needs the Administration's acceptance) and "boil-off within gas use" (IGC 7.1.1 and 7.1.3: venting is not acceptable, so boil-off above the gas used needs reliquefaction, pressure accumulation or thermal oxidation). The boil-off is worked out for LNG only. The Weichai genset claim "dual-fuel" is corrected in the code and in the entry of the genset catalogue. A file that does not use a gas-fuelled power source does not move.
- Vessel Model (issue #465): the Notch of an ATB barge is a stern parameter of the Sections Table. `stern_form::apply_notch` cuts a full-depth slot of the Notch width on the centre line, from the aft end to the Notch depth; the forward end is a step. A slotted section is two polygons, port and starboard, and the integrator sums over both. A Notch of zero leaves the table unchanged; a Notch as wide as the beam or as long as the hull is a typed error. Not wired into any result yet: the ATB results come with #362.
- Design change (issue #522, maintainer decision of 2026-10-22): the default design pressure of fully refrigerated LPG (propane, butane and the mix) is 0.55 MPa, not 0.4 MPa. IGC Code, MSC.370(93), 4.23.1.2 asks for Po = 0.2 + A C (rho_r)^1.5 MPa; the minimum depends on the tank length (0.33 MPa for a 60 m hull, 0.44 to 0.48 MPa for 110 m, 0.54 MPa for butane on 120 m), so one constant cannot be the minimum, and 0.55 MPa covers tanks up to about 45 m (conservative for shorter tanks; the profile basis says so). A saved file that stores a design pressure keeps it. A per-design default is issue #577. New fully refrigerated LPG Options get a slightly thicker wall; the three fully refrigerated sweep cases move.
- Design change (issue #526): resistance, squat, waves and the bollard pull take one value of g (9.80665 m/s^2) and one knot (1852/3600 m/s) from one definition (`constants.rs`). Before, the resistance used 9.81 and 0.5144, and squat and waves used 9.80665 and 0.514444, so one speed point mixed both pairs. The speed to metres per second factor moves by 0.01 % and g by 0.03 %: small shifts in resistance, power, squat, wave resistance and bollard pull on every Design with a speed curve. The Python API (`squat`, `waves.compute`) differs from 0.1.0 in the same way and is listed in `KNOWN_DIFFERENCES`.
- Examples (issue #409): the dry bulk box hold and the two gas example files are saved in the IS Code loading conditions, so their drawings show the ballast waterline and the ballast tanks. The dry bulk example now has a stability result. The fitted bollard pull factor of an azimuth ducted propulsor is 0.974, not 0.975, because the calibration cases now use the shared g (the profile follows the fit). All stored results hashes are re-stamped.
- Design change (issue #534): the result key `stability.governing` is now `stability.lowest_gm_condition`; it names the Loading Condition with the lowest fluid GM. The app reads the new key. The other name the ticket listed, the check "Air draft (empty, governing)", no longer exists: #421 removed it, and the light air draft is checked by `air draft within limit`. The Python class `StabilityAssessment` keeps its `governing` method, because it is public API of 0.1.0. Every result that carries a stability block gets a new results hash; stored fixture hashes are re-stamped. No value or verdict changes.
- Design change (issue #549): when `trim_in_range` fails, its message says "no trim balances the load", names the condition, and gives its LCG and the furthest LCB the hull reaches (for example "Laden: LCG 53.78 m is forward of the furthest LCB the hull reaches (50.24 m)"), not the 10 degree limit, because the cause is that the deck goes under before any trim balances the load. The verdict does not change. Seven dry bulk sweep Options (self-propelled, 80 to 90 m long) show the new text; the message when the check passes is the same.
- App (issue #551): a pushed convoy has a "Convoy totals" view in the Drawings group. It shows the convoy (barges abreast and in line), the figures of one barge and the totals of the convoy (cargo, lightship, deadweight, displacement, cargo volume, overall length and beam), as the core gives them, and says that the pusher is not in the totals yet. No other Formation has the view. No result moves.
- Design change (issue #552): the `cost` block of a pushed convoy is the budget of every barge, not of one. The barge items and their subtotal are multiplied by the number of barges; the tug stays as one tug for the convoy; the yard margin is the same fraction of the new subtotals; the delivery stays one lump. `cost.barges` is the count and `cost.one_barge` keeps the budget of one barge, so the basis can be read. A convoy of one barge, and every other Formation, are unchanged. `cost` is outside the results hash, so no hash moves and no design-impact table is written.
- CI: the Linux and Windows app builds run in the daily 07:17 UTC run, as well as on request. They stay off pull requests and pushes to main. A failure in either opens the daily-failure issue.
- Speed (issue #567, spec 0008): the free-trim equilibrium solves stop at a tolerance. The inner solve (the height for the volume) stops when the volume is within 1e-13 of the target; the outer solve (the trim) stops when B - G is within 1e-11 m; the step caps stay at 16 and 12. The stop compares numbers the solve computes, so native and WebAssembly stop at the same step and give the same bits. A condition's GZ curve starts from the heel 0 equilibrium that the float already solved. The solve count falls by about 2.0 times on a ShipD Design (47,000 to 23,000 volume cuts) and by 2.2 times on a gas Design (179,000 to 81,000), and a ShipD barge in the IS Code conditions takes about half the time. Results change in the last bits only (the largest change in any number is about 1e-12 relative, on values near zero about 1e-16 absolute), but every results hash changes, so every fixture hash is stamped again. The design-impact tool finds no design change: every case agrees at its comparison precision.
- Speed (issue #567, spec 0008): a trial of the automatic ballast plan stops as soon as its heels decide an IS Code 2008 criterion. The GZ curve of a trial is worked in blocks: heels 30 to 40 (the area 30 to 40 degrees), then 41 to 60 (the greatest GZ at 30 degrees or more), then 25 to 29 and 24 down to 0 (the angle of maximum GZ is under 25 degrees as soon as a heel under 25 has a GZ at least the greatest at 25 or more). It stops only when a criterion is decided by the heels worked, so no reported number changes; a trial that is not decided gives the whole curve, bit for bit. Designs with failing trials do 20 to 25 % fewer heel solves (a gas Design 5,307 to 4,059; a crude Design 3,660 to 2,796); Designs whose first trial passes are unchanged. With an angle of down-flooding below 40 degrees (#282) the first block checks the area 30 to that angle, as the criterion does, so the screen never rejects a trial the criteria accept.
- Design change (issue #577): the default design pressure of fully refrigerated LPG is the IGC 4.23.1.2 minimum of each design's own tank (Po = 0.2 + A C (rho_r)^1.5 MPa), not the single 0.55 MPa of #522. The Defaults Profile row holds `none`, as the dome rules do, and the core works the value out from the tank's outer diameter and length. It needs no iteration, because neither depends on the wall. A 60 m hull takes about 0.35 MPa, an 85 m hull 0.47 MPa and a 110 m hull 0.54 MPa (9 % nickel steel), so short tanks get a thinner wall and more cargo. The input `tank_design_pressure_mpa` now accepts `none`. A file that stores a pressure keeps it; a file saved before keeps its own.
- Build: `tools/build_web.sh` finds the wasm file in `CARGO_TARGET_DIR` when it is set (issue #586).
- Stability (issue #592, spec 0004, IS Code 2008 Part A 2.2.1): the angle of down-flooding can be worked out from the Design's deck openings. The new optional Option input `downflooding_openings` (Loading conditions group) lists them, one row each: `x_m` from the aft end, `y_m` across from the centre line (either side), `height_above_deck_m` above the deck at the side; a row may carry a `name`. With no angle typed, the angle of each loading condition is the heel, from the hull's sections at that condition's free-trim equilibrium, at which the lowest opening is immersed (linear between whole degrees); the areas 0-40 and 30-40 then end there where it is below 40 degrees, as with a typed angle (#282), which still wins. The worked angle shows in each condition's results as `downflooding_deg` where there is one (a typed angle is the Option's input and is not repeated). The derived input `downflooding_angle` has a third value, `computed`, and the note Rule `is2008/A.2.2.1/downflooding-angle-not-given` shows only where nothing is typed or listed. The default is none listed, so no existing file moves and no hash changes; a Design that lists openings gets shorter areas and may fail. Openings outside the hull (x, y) or below the deck are named. The app shows the count; the openings are typed in the file. `is2008-a` 2.0.0 (unreleased) gets the new gap text in place.
- Hold inner bottom default (issue #597): a new dry bulk Option takes an inner bottom 0.80 m above the keel, not 1.20 m. Built barges and published designs show 0.38 to 1.0 m (0.80 m in two published inland designs). The hold is 0.40 m taller, so a 14 m beam, 4.5 m depth box hold gains 9 % cargo volume. A file saved before keeps 1.20 m. A new dry bulk Option already defaulted to the box hold (vertical inner sides); the 1.0 H:V slope applies only to a hold typed as sloped hopper, and it is unchanged.
- Docs (#602): ADR 0020 records the solver tolerance stop. Each equilibrium solve stops at the first step whose residual is within a tolerance (1e-13 of the target volume, 1e-11 m of B - G). This replaces the "no early stop" rule of spec 0008, which gets an amendment note. No result moves.
- Tooling (issue #625): the design-impact gate passes a changelog fragment whose table names the same (case, quantity) rows that the branch moves. The numbers may come from an earlier base, so a merge on main no longer forces every open pull request to regenerate its table. The gate still fails when a moved row is missing, when the table names a row that does not move, or when there is no table. The merge-group check is unchanged.
- Rules (issue #628): the per-condition checks "Air draft" and "Ballast plan" of the IS Code loading conditions now report a Rule. Two new Rules in the unreleased `ovcd` 2.1.0, each a block: `ovcd/loading/air-draft` (the air draft of each condition within the typed limit) and `ovcd/loading/ballast-plan` (a ballast plan meets every stability criterion in each ballast condition). A check is in the results only when a condition fails it, so the Rule is not applicable when every condition passes. The `ovcd_rules` test no longer skips the two checks. The Rule Trace is not hashed, so no results hash moves.
- Consumables tanks inside the hull (issue #631): under a raked stern bottom the consumables pair lay partly outside the hull. The pair is now clipped by the hull and made long enough that its volume inside the hull holds the stores, so the stores mass is kept. GM and GZ move a little in the self-propelled cases (148 of 250 design-impact cases); no check changes its result.
- Meshes (issue #633, spec 0008): a Space the hull cuts is meshed as the Space inside the hull, not as its uncut prism, so the 3D view and the exports do not show it sticking out of the hull (the fore peak in the bow rake, a tank under the rising keel). `ovcd_core::mesh::space_mesh` takes the clipped Space and the hull: a Space the hull does not cut keeps its prism mesh exactly; a cut one is the hull's own solid over its length, clipped by each side of its section (`mesh::clip_by`, which closes each cut with a lid). Every Space mesh is closed, lies inside the hull and holds the Space's clipped volume within the ruled-quad error. The mesh hash changes for a Design with a cut Space (the hash is not in the results hash). `clip_by` also gives the waterline clip of the STL and OBJ exports.
- ShipD benchmark (issue #648): the gate now compares the shape. `shipd::dataset_measures` measures OVCD's ShipD hull the way the dataset measured its own (101 waterlines, 1000 points each, the trapezoid rule, interpolation between waterlines). Measured this way, Sets 2 and 3 pass 100 of 100 (before: 95 and 98), and Set 1 (bulbs) passes 94 of 100 (before: 82). The other 6 Set 1 hulls are listed in `calibration/shipd/artefacts.csv`, each with its cause: two places where the dataset's code departs from the definitions (a mirrored stern ellipse where the transom is wider than the midbody; the bow bulb's crossing taken from a complex root or a root aft of `delta_bow`). For each, a test shows that the hull misses by the definitions and that reading that one place as the code does brings it within the limits (`Reading::DatasetCode`, benchmark only). Any other hull outside fails the gate, now for Set 1 too. OVCD's own integration stays in the report for information. Spec 0008 has an amendment note. No result moves: every Design takes the definitions.
- Formations (issue #649): the `formation` block of a Formation with its tug has a new `service_margins` object and a note. It shows the still-water power in deep water at the design speed, the sea margin 1.15 ("traditionally about 15 % of the propeller design PD power") and the engine margin 1/0.90 (the service point at 90 % of the specified MCR), both sourced from MAN B&W, Basic Principles of Ship Propulsion, p. 27 and Fig. 17, and the power with both margins. The margins are shown, not used: the tug is still sized with `tug_installed_power_margin` (1.20), so no power, size or speed moves and the pushed allowance fitted in #359 stands. No shallow-water margin: the shallow-water environments already carry that resistance. For the three reference ATBs the model gives 0.29 to 0.43 of the published installed power, and 0.31 to 0.46 with the margins; the rest is bollard pull and the owner's choice. Results hashes move (new keys only).
- Drawings of an Option with a wide name (issue #660): an Option named, for example, `140 x 29 x 9m LNG` gets its three hull views again in the app, in `ovcd draw` and in the web export. When `<OPTION>-GA-<n>` is too wide for the document number cell, the number uses a short id of the name, `OPTION-<6 hex digits>-GA-<n>`, which is the same on every run. The full name stays in the supplementary title. Names that fit keep their document numbers. The tug GA puts the tug after the name only when both fit.
- A name too wide even for the supplementary title (about 40 capitals) is refused when the user gives it (new, rename, duplicate), with a message that says how many of its characters fit. A file that already holds such a name gets the same message in place of its drawings, not a clause 14.6 fault.
- One hull view that the Drawing Format Standard refuses no longer hides the other views in the app or in `ovcd draw --out`. The message names the view and its clauses.
- Design change (issue #661, the maintainer's choice of 2026-10-30): a new input, `bow_rake_max_length_m` (Hull and containment, default 10 m, an estimate), caps the bow rake that `bow_rake_length_to_depth_ratio` x moulded depth gives. The rake is now `min(1.6 x D, 10 m)`, so it changes only hulls deeper than 6.25 m. A typed `bow_rake_length_m` is not capped. The rake rise is unchanged (the moulded depth), so a capped rake is steeper. A file saved before keeps no cap and its results. On the worked 140 x 29 m gas example (D = 12 m) a 10 m cap gives a 10 m rake instead of 19.2 m, 9.2 m more cargo zone and 15,862 m3 of cargo instead of 14,355 m3.
- Defaults Profile (issue #661): `bow_rake_length_to_depth_ratio` (1.6) is now marked `estimate`, and its basis says that no published source was found for any Service Area and that, on a deep hull, the rake it gives sets the cargo zone. The value is unchanged, so no Design moves. The coastal default waits on the maintainer's decision on #661.
- The app shows each Option's results hash (issue #666): a "Results hash" row at the foot of the Compare table, the first 12 characters with the full value on hover. A Design entered by hand can now be checked against `ovcd run --json` of a published example without saving the file. Out-of-date results show their last hash, marked like the other values.
- App, bottom panel (issue #669): the Outputs, Checks and Compare columns follow the panel's width. Below the width the three need, Compare goes under the other two; narrower still, one column. A table wider than its column scrolls inside it, so no text runs over the next column.
- App, bottom panel (issue #668): with the IS Code loading conditions, the Outputs draught and freeboard are for the full load, the cargo and the consumables (stores and fuel), and the two freeboard checks take the cargo alone. The panel now says so: Draught and Freeboard carry a † and a note under the Outputs table, and the two checks say "cargo alone, no stores or fuel". No number changes.
- App, intact stability (issue #667): the names at the ends of the GZ curves no longer overlap. They move up or down to stay one line apart inside the plot; a plot too short for all of them writes the first ones only, and the legend above the chart names every curve.
- Picking a value from a list marks the field typed, even when it is the default (issue #670). A list fires no change when the user picks the entry it already shows, so the app sent no edit and the field kept its "default" marker. While a list field is not typed it now shows its value in an entry of its own, for example "Type C tanks (default)", greyed and not pickable; picking "Type C tanks" is then a change, and the field is saved as typed. "reset" brings the default entry back. No result moves.
- Design change (issue #675, part 1): two new Gas tanks inputs. `tanks_across` (none: the search tries 1, 2 and 3 across, as before) fixes the number of tanks side by side for every arrangement the search tries; when that number cannot pass, the answer is infeasible and says which checks fail. `min_side_space_m` (0: the IGC 2.4 minimum alone, as before) is the least space from the side shell to the tank insulation: the search uses the larger of it and the IGC minimum, then tries up to 2 m more, as before. The wing ballast tank is the side space less `wing_tank_gap_m`. A file saved before reads none and 0, so its results do not move.
- Design change (issue #675, part 2): the result lists the gas tank arrangements the search tried (`fit_tried`, one row per depth and number of tanks across, outside the results hash), each with its tank diameter, side space, wing tank width, cargo volume and outcome: chosen, less cargo, fails (with the failing checks) or not built (with the reason). The app shows the list under Checks as "Arrangements tried". A failing `wheelhouse sees over cargo` check now says the lift needed beside the lift allowed ("blind distance ahead of the bow over 250 m, light (ES-TRIN 7.02(2)): lift needed 9.30 m of 6.00 m"); a passing one keeps its message. A gas arrangement with no wing ballast tank (side space not more than the wing tank gap) gets the warning `warn-fit-no-wing-tank`, which names `min_side_space_m`. These two texts are in the results, so a Design whose answer has no wing tank, or fails the blind distance, gets a new results hash. Design impact: 5 of 252 cases move, text only: four get the warning and one has the new failing blind distance message. The website example `lrg-gas-89` gets the warning too, so its stored hash is re-stamped (nothing else in it moves). No cargo, arrangement or feasibility moves.
- Issue #675, part 3: the Defaults Profile entry of `wheelhouse_max_lift_m` keeps its 6.0 m default and now cites the published range it sits in: the lifting-shaft wheelhouse lifts of BÜTER Hebetechnik have strokes of 2.5 m (9 t), 3.0 m (3 t), 4.0 m (8 t), 7.0 m (6 t), 8.8 m and 8.9 m (12 t). The soft range is that range, 2.5 to 8.9 m. The help text names the datum: the lift is measured from the lowered floor on the deck at moulded depth, which is the light air draft of a gas Design. No source gives one value, and the stroke that fits depends on the hull depth below the deck (the shaft goes into the hull), so the default stays an Estimate and the choice is a question for the maintainer (basis page 05, GA-A39a and question 11). Tried and not adopted: with 8.8 m, 95 of the 252 cases of the design-impact set carry 3 to 58 % more cargo (most of them 27 % or more), on hulls mostly 5.5 to 6 m deep; no case changes feasibility.
- The draught cap binds the draught a dry bulk hull reports (issue #680). With its stern block mass a dry bulk hull floats trimmed, and at the displacement of the level cap its mid-length draught could be a few centimetres deeper than the cap, so its freeboard was less than `min_freeboard_m` (76.5 m bauxite hull at 0.8 m: draught 2.737 m against a 2.70 m cap, freeboard 0.763 m). The cargo is now the most whose reported draught is at the cap, whichever cap governs (hull, draught limit or channel). Five sweep cases move: cargo 0.16 % to 0.81 % less, draught 5 mm to 14 mm less, and each draught now sits on its cap.
- The 3D view and the glTF export draw the vessel, not its mirror image (issue #682, spec 0009). The model axes (x forward, y to starboard, z up) are left-handed; three.js and glTF are right-handed, and both drew the raw positions, so the profile "from the starboard side" showed the bow on the left, and a part to port would have shown to starboard (a symmetric hull hid it). The view now holds every mesh under one root mirrored in y; the glTF has one root node, `vessel`, that maps model (x, y, z) to glTF (x, z, y), right-handed with y up. The STL and OBJ panel mesh stays in hull axes, for solvers. No result, mesh hash or drawing moves; the `.glb` bytes change (one more node).
- The 3D view reads as a vessel (issue #683, spec 0009). It opens on the outside: the hull opaque, the Spaces off (put a kind on, or pick a Space in the list, to see them; the hull and the decks then turn translucent). The hull, decks, bulkheads and Spaces are flat shaded, so the knuckles show, and the hull's edges are drawn (faces meeting at 30 degrees or more), clipped by the section plane like the faces. Lights: sky and ground from the theme, a key light from the aft-starboard quarter and a weaker fill from port, with no ambient flood. The default camera, and Reset view, stand at the aft-starboard quarter 25 degrees above the horizon, framed to the model with a 10 % margin. Each part is its own geometry, so transparent parts sort and frustum culling works. No result or mesh hash moves.
- The 3D view shows the sea (issue #684, spec 0009). A translucent sea plane lies at the shown loading condition's waterplane, through its aft and forward draughts as the waterline is drawn, and moves when the loading condition changes; with no waterline chosen there is no sea. The hull below that plane takes a wet colour and the hull above it the topside colour: the same hull geometry drawn twice, each copy clipped to its side of the plane. Nine colour tokens for the 3D view, light and dark, each at least 3:1 on the paper (WCAG 2.2, 1.4.11) and checked by `scripts/contrast.mjs`: `--model-hull`, `--model-hull-wet`, `--model-deck`, `--model-sea`, `--model-deck-item`, `--model-wheelhouse`, `--model-propulsor`, `--model-edge`, `--model-cut` (the last four for parts that later tickets add). No result or mesh hash moves.
- Tank Layout (issue #685, spec 0009, ADR 0021): one core function places the Type C cargo tanks and their domes. The IGC accelerations, the loading conditions, the stability, the weights and the GA drawer read it. A Space now has a shape, a prism or a tank, and the Vessel Model holds the tank Spaces and an empty Outfit layer. No result value and no drawing changes.
- Tank meshes (issue #686, spec 0009, ADR 0021): the 3D view and the meshes draw each Type C tank at its Tank Outer Diameter with its Tank Heads, each dome, and the weather shield when its inputs are set. Every mesh group carries a typed source (`PartSource::Tank`, `Dome`, `WeatherShield`). The tanks are drawn smooth in the cargo colour. A gas Design's `H1C` is named "Hold space (around tanks)". Picking a tank shows its outer diameter, length and head from the core. No result value changes.
- Results Spaces table (issue #687, spec 0009 D1 b, ADR 0021): a gas Design's results gain `spaces`, one row per Type C tank (name, kind, side, volume = the capacity's `volume_per_tank`, centroid = the middle of its axis). Added rows only: no existing value moves. The results hash of every gas Option changes, and the gas fixtures and examples are re-stamped.
- Deck Items (issue #688, spec 0009, ADR 0021): the Vessel Model's Outfit holds the stern block's accommodation and battery units, the wheelhouse lowered and raised, and its lift column. Each is a box mesh with a typed source (`PartSource`) in the new `deck_item` layer. A unit stands on the highest deck point under it, so camber and sheer are kept. The lift column's plan size is an estimate (basis DR-A45). No result value changes.
- 3D view (issue #689, spec 0009):
  - Three View Presets: Exterior (on open), Cargo and Arrangement. A moved toggle shows "Custom".
  - A half-model cut and a deck cut; the faces a cut opens are drawn in `--model-cut`.
  - The wheelhouse can be shown lowered, raised or both (the raised one as a ghost), with its lift and the light air draft.
  - A pick panel for the Deck Items, with values from the core; the side table lists the Deck Items.
  - No result value changes.
- glTF and triangle budget (issue #690, spec 0009): each tank, dome, weather shield and Deck Item is a named glTF node (the raised and lowered wheelhouse are two), with the Light theme colour of its kind as its material. A test pins each fixture layer's triangle count and fails above 1.5 times it, or above 200,000 for any Design. No result value changes.
- Propulsor Layout (issue #691, spec 0009): one set of named position functions in `machinery.rs` (`drive_unit_positions`, `shaft_positions`, `rudder_positions`, `bow_thruster_position`) places every propulsor, shaft line, rudder and the bow thruster. The mass items, and the default stern block's thrusters, take their centres from them, so no mass, centre or result moves. A self-propelled result gets `drawing.propulsors` (outside the results hash): each unit's disc centre (x from the aft end, y, the axis at D / 2, as `powering.shaft_axis_height_m`), its mass item and centre, and its nozzle, azimuth leg and pod or shaft line; two rudders per shaft; the bow thruster tunnel. Under a tunnel stern every type sits on its tunnel's axis; otherwise on the stern block's thruster offsets, and where those hold a different number of places than `propulsor_count`, the layout spreads the units at the thruster pitch and says so in `drawing.propulsors.warnings`. Nozzle length, the azimuth leg and pod, the rudder blade and the bow thruster tunnel are sized from D or the bow thruster power as estimates (`docs/basis/11-drawings.md` DR-A46 to DR-A50). Glossary: Propulsor Layout.
- Propulsors in the 3D view (issue #692, spec 0009): the Vessel Model's Outfit carries the Propulsor Layout of #691 (`machinery::layout_of`, the same function `drawing.propulsors` uses), and the meshes draw it: each propeller as a disc 0.05 D thick in 48 segments round (with an azimuth unit's pod on the same centre), its nozzle as a ring, an azimuth unit's leg and each rudder blade as a box, and the bow thruster tunnel as a cylinder across the beam. Typed sources `PartSource::Propulsor(i)`, `Nozzle(i)`, `Leg(i)`, `Rudder(i)` and `BowThruster`, all on the `propulsor` layer. The view draws them in `--model-propulsor` with their own layer toggle (the View Presets already name it); a click on one shows its type, propeller diameter, axis height above the keel, Installed Power per unit (a bow thruster: its power) and its mass item's centre, from the core (new call `propulsors`). The glTF export has a `propulsors` node with one named node per part, in the Light theme colour. `drawing.propulsors` gains `unit_power_kw` (outside the results hash). No result moves.
- Stern block (issue #702, option 1): with a specified Propulsor at a transom or pram stern, the stern block lays out `propulsor_count` units at a pitch of the Propulsor's own envelope (1.35 D) plus the thruster clearance. Before, it laid out the default block's three 2.60 m thrusters, so `thruster_offsets_m` and the Propulsor Layout disagreed, and the layout warned. Now they agree, and the layout warns only when the beam takes fewer units. Under a tunnel stern nothing changes. Moved: the text of the two thruster beam checks on 104 cases, and the requested-count check now passes on the two 60 x 10 gas hulls (two units fit where three did not). No cargo, mass, draught or stability value moves. The eight Options of `examples/gas-140x29-coastal-lng/` are re-stamped.
- Dependency: the website build pins `certifi` 2026.10.19, which fixes a critical advisory. The pin is younger than the usual two weeks; the file says so.
- Dependency: the Python bindings use `pyo3` 0.29, which fixes two high and two moderate advisories. The bindings build and pass clippy with no code change.
- Tests: `tools/check_fixture_hashes.py` also checks the website examples (`website/assets/examples/*.vdesign`) when it runs with no fixtures folder, so the pull request gate fails when a results change leaves an example with a stale hash. `lrg-gas-89.vdesign` is re-stamped: its stored hash was stale on main. No result moves.
- Examples (after #643): the eight Options of `examples/gas-140x29-coastal-lng/` (both files) are re-stamped. Their stored results hashes were stale because #643 added five `powering` keys to the results (`propeller_diameter_m`, `shaft_axis_height_m`, `blade_load_kw_m2`, `blade_load_limit_kw_m2`, `propeller_ducted`); no existing value changed. Their stored `ovcd` 2.1.0 Rule Set hash is re-stamped too: #643 added three warning Rules to that unreleased version, so each run warned that the rules differ from the file. `results.json` and `trace.md` are run again (the trace gains the three propeller Rules; `ovcd/propulsion/immersion-light` warns on these files, which keep the Stern Form diameter). `tools/check_fixture_hashes.py` now checks `examples/*/*.vdesign` too, so a results change that leaves a worked example stale fails the gate, as the website examples already do.
- CI: WebAssembly parity (`web-parity.yml`) is now a release gate only. `release.yml` calls it; it no longer runs on pull requests, on push or every day. It never failed on a parity mismatch, and it cost a web build on most pull requests. Start it by hand for a change to the web crate.
- App: a Settings dialog in the app bar holds the Display Language, the theme and the Defaults Profile. They leave the app bar and the input panel. The theme is now Dark by default; Auto still follows the operating system.
- Rule trace (issue #663): for a gas Cargo, the gap of `igc/2.7/damage-survival` now gives the real reason: the assumed damage of IGC 2.3 is not modelled yet, so survival to IGC 2.7 is not checked. It said the laden departure condition has no floating position, which was false: that condition floats. The outcome stays `not evaluated`; no result and no results hash moves (the Rule trace is not hashed).
- Examples: `examples/gas-140x29-coastal-lng/`, a worked review run of a 140 x 29 m self-propelled LNG Type C gas barge on the coastal-and-river stack (three Options, a sensitivities file, the results JSON, the Rule trace as a table and the three GA views of each Option as PDF and SVG). An example only: no code, no Defaults Profile value and no result of any other file changes. The run filed three findings on the register (#121): the ICLL freeboard Measure (#659), `ovcd draw` and Option names over 15 characters (#660), and the bow rake default with the river sightline Rule (#661).
- Fit (issue #340, spec 0006 section 5): `fit` for liquid bulk, `ovcd_format::trace::liquid_fit` and the `liquid_fit` entry of the evaluation API (`gas_stability`). For a hull and the selected Rule Sets it gives the double side, the double bottom and the cofferdam from the governing lower limit of the `sizes` Rules on `hull.double_side_width`, `hull.double_bottom_height` and `input.cofferdam_m` (the greatest, rounded up to the centimetre), a centreline bulkhead when the inner breadth is over 0.70 B, and the smallest count of tanks in line that meets the tank volume and length limits. It tries every count from 1 to 30, keeps only layouts that no Rule fails, prefers layouts that meet every `sizes` Rule, then the most cargo, then the fewest tanks. A layout that no Rule fails is `feasible`; if none is, the answer carries the failing rows of the closest one. An input the designer typed (`typed`) is kept, and the `sizes` Rule it breaks is named. `fit` never returns a feasible layout that a Rule fails, and a Rule added never raises the cargo (tested over a grid with blocking sets). No `run` calls `fit`, so no design moves and every results hash is unchanged: the design-impact table has no rows.
- Hull Forms (issue #450, spec 0008): `v_bottom` and `chine` are built. A V-bottom has a flat keel of `keel_half_width_m`, the bottom at `deadrise_deg` to a chine at the side, and a vertical side; a chine hull has the bottom to a chine at `chine_half_breadth_m` and `chine_height_m` (none: the side, and the deadrise line), then a straight side to the deck edge. With a typed chine height the bottom runs straight from the flat keel to the chine, and the deadrise sets only the default height. A bilge radius rounds the chine. Both keep the raked-box bow and the Stern Forms; a tunnel stern needs a flat bottom wider than its tunnels, so a V-bottom or chine dry bulk Option takes a transom or pram stern (the refusal says so). The deadrise (5 degrees) and keel half-width (0.5 m) defaults stay estimates for the maintainer to set. The GA midship section draws the hull's own section (`drawing.midship_outline`, outside the results hash), for a bilge radius too. Old files keep their hash; the design-impact table shows the two new cases.
- Cost (issue #334, spec 0006 section 4): a tank barge has a capital budget. The budget has one `compute` for each containment: the shared part (tug, powering, yard margin, delivery) is `barge_cost::assemble`, and a gas barge keeps its Type C items. A crude oil barge's cargo tank items are lump sums priced on quantities read from the tank layout: hull steel (the lightship hull item), tank coating (the inside surface of the cargo and slop tanks, m2), cargo pumps and vents and gauging (one for each cargo tank), the cargo piping, and cargo heating (kW installed). Five new cost-rate inputs, for the `integral_tanks` containment only, carry example rates that are not market quotes: `tank_coating_rate`, `cargo_pump_lump`, `cargo_piping_lump`, `cargo_heating_rate_per_kw` and `vents_gauging_lump`. The budget and its quantities (`cost_masses.liquid`) stay out of the results hash, so no results hash moves, and gas and dry bulk results are unchanged. The two crude fixtures store the new inputs. App: the Capital budget view shows the crude oil budget (the five new line names), and the Cargo picker adds "(work in development)" to a Cargo whose status is `development`.
- Rules (issue #339, spec 0006 section 5.1): the default Rule Set stack of a liquid bulk Option, by Service Area. The Defaults Profile has a `liquid_bulk` list in each Service Area of `rule_sets.default_stacks`: river only takes `is2008-a`, `es-trin-2025`, `adn-tank` and `ovcd`; coastal and river adds `icll-freeboard`, `solas-v22` and `marpol-i`. The ICLL Type A freeboard of the ticket is `icll-freeboard` (issue #428), so no `icll-type-a` set exists. A profile written before has no `liquid_bulk` list and takes its `other` list with `adn-tank` (and `marpol-i` on coastal and river) put in before `ovcd`. `normam-202` is in no default stack. Gas and dry bulk stacks are unchanged. A Rule Set changes no result and no hash: the design-impact check gives no design change; the crude oil Options now show the ADN rows (and the MARPOL and ICLL rows on coastal service) in their Rule Trace. The crude oil fixtures store the new stack, and `crude_integral_tanks_coastal.vdesign` is the fixture for the coastal Service Area. `Profile::default_liquid_stack` is new.
- Rules (issue #338, spec 0006 section 5.1): three new Rule Sets, `adn-tank`, `marpol-i` and `normam-202`, all 1.0.0, all `draft`, every Rule `unverified` and `warn` (none is in a default stack; select one with `ovcd run --rule-set` or the `rule_sets` input). `adn-tank` (ADN 2025, type C from 9.3.2, type N from 9.3.3, chosen by the new derived input `adn_vessel_type`, which comes from the Crude Grade of the Cargo): the vessel type as a note (Measure `option.adn_vessel_type`), the cargo tank capacity table of 9.3.x.11.1 (a) and the tank length limit of (d), the cofferdam of 9.3.x.11.3 (a), the double side and bottom of 9.3.2.11.7 (1.00 m; 0.70 m, never under 0.60 m) and 9.3.3.11.7 (0.60 m; 0.50 m); intact stability for tanks wider than 0.70 B, damage stability and the pump room below deck are listed as not evaluated. `marpol-i` (coastal-and-river service): the double bottom (Reg. 19.6.1, B/15, at least 0.76 m), the wing tank width (19.6.2, 0.4 + 2.4 DW / 20,000, at least 0.76 m) and the slop tanks (Reg. 29, 3 per cent) for tankers under 5,000 tonnes deadweight; Reg. 19.3, 23, 27 and 28 listed as not evaluated from 5,000 tonnes (decision D1), and 19.7 (collision bulkhead). `normam-202` (optional): the double bottom (max(B/15, 0.76 m)) and the double side (1.00 m) of 5.23.6 (a) (II), with 5.23.3 (l), 5.23.8 and 5.23.9 listed as not evaluated. The ICLL Type A freeboard of the ticket is `icll-freeboard` 1.0.0 (issue #428); no separate `icll-type-a` set was made, and Reg. 39 (minimum bow height) is not codified (no bow height Measure). On coastal-and-river service below 5,000 tonnes the strictest governs each Measure: ADN 1.00 m over MARPOL 0.76 m for the double side, MARPOL 0.76 m (or B/15) over ADN 0.70 m for the double bottom. Two Measures read by a cargo tank give a table its input on the same object: `cargo-tank.vessel_lbh` and `cargo-tank.vessel_length`. The evaluation harness has a new case kind, `tank` (`liquid_trace` in the engine, `evaluation/oracle/tank_oracle.py`, eight base cases and their boundary cases in `tank_mutants.yaml`): 0 false passes, 0 false fails, and every rule-data mutant of the two sets is noticed. No result moves.
- Hull Forms (issue #451, spec 0008): the `offsets` Hull Form is built. `ovcd-core::offsets` reads a typed offsets table (`from_rows`, `import`) and writes one (`to_rows`); each bad table is refused with its reason (too few stations, x not ascending, off the centre line, y below 0, a self-crossing station, too few points), and stations of unequal point counts are resampled by arc length with their own points kept, with a warning. `ovcd hull import <file.csv> --option <name> <in.vdesign> [<out.vdesign>]` and the app's Import CSV button write `hull_offsets` and set `hull_form = offsets`; the Option's length, beam and depth take the table's values, and the run takes them from the table (a typed value that differs is noted). The table is the whole hull: no rakes, Stern Form cut or bilge apply. New fixture `offsets_dry_bulk.vdesign`. Old files keep their hash; the design-impact table shows the new case.
- Design change (issue #449, spec 0008): the bilge radius, sheer and camber now shape the hull's Sections Table (they were inputs only). The bilge is an arc of `bilge_radius_m` written as 16 chords per quarter circle (at most half the beam and the moulded depth); the sheer is a parabola from `sheer_aft_m` and `sheer_fwd_m`, zero at mid-length, with 8 more Stations on each sheered half; the camber is a parabola of `camber_m` across the deck, 16 chords on each half. All three default to 0, which writes the same table as before, so no file moves and no hash changes. The freeboard stays at mid-length, where the sheer is 0. Design impact: only the design-impact cases of these inputs move, as they now carry a value (bilge 1.0 m, sheer 0.5 m aft and 1.0 m forward, camber 0.3 m).
- Format (issue #535, spec 0008): `midship_coefficient` leaves format version 3, as `block_coefficient` did in #448. The hull gives its own midship section from its Sections Table, so in a Design the input had no effect; Cm is a result (`hydrostatics.cm`, shown in the app). A file that stores it opens with one warning per Option ("the midship coefficient now comes from the hull shape; the stored value was dropped"), and its results do not move. The Python API keeps B x T x Cm where no hull section is given. The fixtures drop the input; their hashes do not move. Basis page 01 updated.
- Rules (issue #543, spec 0004): the derived input `length_band` (`under-45-m`, `45-to-110-m`, `over-110-m`, from the length overall; 45 m is in the band that starts at 45, 110 m in the band below 110), so a Rule can apply from a ship length. The two blind-zone Rules of the unreleased `solas-v22` 1.0.0 now apply from 45 m. That file is edited in place, with its content hash changing, because the set has not been released. No results hash moves.
- Drawings (issue #333, spec 0006 section 4): a crude oil hull has its three views. The plan draws every tank, slop tank, cofferdam and pump room as the outline of its Space, hatches the wing ballast, and names each tank position. The side elevation draws the same Spaces under the deck, and names the cofferdams, the pump room and the double bottom. The typical section is cut at the first cargo tank: the tank corners, the double bottom and double side hatched, the centreline bulkhead where the tank is split, and a heating note when the lightship has heating. Every drawn element is read from `drawing.liquid_tanks.spaces`, which now also carries each Space's section corners (`section_m`); that object stays out of the results hash, so no result moves. No pipe routing is drawn (ADR 0011), and a deepwell pump has no symbol, because the model has no size for one. The two liquid bulk skips in `tools/draw_crosscheck.py` and `tools/dxf_crosscheck.py` are gone: the crude fixtures are now part of both checks.
- Drawings (issues #406, #407, #409, #356 in part): the tank length and the two tank gaps come from `drawing.tank`, with no stand-in in `ga.rs`; the weather shield is drawn dashed; the forward separation, the service space, the hold bulkheads, the air draft (the top of the structure) and, with the IS Code loading conditions, the ballast waterline are drawn; each sheet has an ISO 7200 title block (view, Option name, sheet number) and notes that name the Rule Sets and the scope; the side elevation and the plan share one scale; the section is labelled TYPICAL SECTION; a tunnel stern shows its crown (elevation) and tunnels (plan), and a raised wheelhouse shows as a chain outline, with the Blind Distances in the notes. New `drawing` keys (not hashed): `drawing.tank.overall_tank_length_m`, `cylinder_length_m`, `tank_gap_longitudinal_m`, `tank_gap_transverse_m`, `drawing.weather_shield_thickness_mm`, `weather_shield_clearance_m`, `hold_count`. No results hash moves.
- Design change (issue #448, spec 0008): hydrostatics and stability come from the hull's Sections Table (the raked bow and the Stern Form), not from a box with a block coefficient. Draught: the level draught of the sections, or at free trim (Illinois secant, 16/12 steps, trim within 10 degrees) where the hull has LCG data; the reported `draught_m` is then the mid-length draught. KM_T is the upright cut's; GZ is the sections' free-trim curve. The main path, the IS Code and legacy loading conditions, `gas_stability::assess`, journey de-rating, the gas arrangement search, resistance and squat take the hull's displacement, Cb, L_WL and midship area. **Cb is a result** (V / (L_WL B_WL T) at the laden level draught, ES-TRIN 2025/1 Article 1.01, 4.9): `block_coefficient` leaves format v3, and a file that stores it opens with one warning per Option. New result keys `hydrostatics` (the upright values at the laden level draught) and `hydrostatic_table` (10 draughts, 0.1 D to D), shown in the app's results. A condition with no balance within 10 degrees of trim keeps its level draught and fails `trim_in_range`. The Design session no longer runs the engine on each edit (it stamped a hash it never read). The shaft-nozzle propulsor efficiency factor is refitted, 0.447 to 0.437 (the calibration harness writes it). Weights and the resistance wetted surface stay box-based. In a Design the midship section is the hull's own, so the `midship_coefficient` input of #425 has no effect there (it applies in the Python API); #535 takes it out of format v3. Python API: the legacy functions take the sections (Cb no longer counts twice); a NaN or infinite length is refused ("length, beam and moulded depth must be positive numbers"; 0.1.0 gave 0 t and inf t). Design impact: 224 of 224 cases move (`main e706115`; #546 since then adds liquid Measures only). Cb reads 0.79 to 0.99 (median 0.96). Dry bulk: 72 of 107 carry more cargo, median +13.3 %, up to +16.9 % (a draught-bound hold had the volume of Cb 0.85); 4 self-propelled 90 x 14 m cases now fail `trim_in_range` in the Laden condition, which they passed before. Gas: 91 of 99 feasible before and after; 7 carry more cargo (up to +27 %, the draught-bound channel cases). Crude oil: 17 of 18 feasible before and after; no case carries more cargo. Many more hulls now fail IS Code 2008 Part A 2.2.3 (angle of maximum GZ of at least 25 degrees) in the Light condition, narrow ones too (#498). Fixture and legacy hashes re-stamped from `ovcd run`.
- Rules (issue #337, spec 0006 section 5.3): the liquid bulk Measures, in the registry and read from the `LiquidBulkResult` only (`Measured::liquid`). `hull.double_side_width` (m), `hull.double_bottom_height` (m) and `hull.lbh` (m3; L x B x H as ADN 2025 9.3.2.11.1 (a) defines it for the tank capacity table: the overall length of the hull, the extreme breadth and the moulded depth) are on the hull object; `cargo-tank.volume` (m3) and `cargo-tank.length` (m) are on the cargo tank object, one per cargo tank (a port and a starboard tank beside a centreline bulkhead are two); `option.deadweight` (t), `option.cargo_capacity_m3` (the gross volume of the cargo tanks, slop excluded) and `option.slop_capacity_share` (the slop tanks over the cargo and slop tanks) are on the Option. The hull, cargo tank, ballast tank and slop tank objects now list the Spaces of the layout. A Rule on a liquid Measure is `not applicable` for a Design with no liquid layout. All are `unverified`. No Rule Set uses them yet, so no result and no Rule Trace moves; the loading condition Measures (`gz.*`, `gm0`) are unchanged.
- Stability (issue #332, spec 0006 sections 2 and 4): a crude oil run has the IS Code loading conditions with its cargo tanks, and a worst slack-tank condition. `loading_conditions` and `stability` are in the results of an `integral_tanks` Option (they were absent). The four conditions of IS Code 2008 Part B 3.4.1.2 are those of the dry bulk path: departure and arrival laden (10 % stores and fuel on arrival), ballast departure and arrival with the double bottom, peak and wing ballast Spaces, and "Lightship, no ballast" where the vessel may sail that way. The cargo is spread alike over the tanks of the layout (`loading_conditions::LiquidCargo`): a tank at 98 % or more is nominally full and has no free surface; a slack tank has the free surface of its section, rho x l x b^3 / 12, a quarter as much with a centreline bulkhead. The worst slack-tank condition (`assess_slack`, the new role `slack_cargo`, named "Slack cargo tanks, worst case") is the departure condition with the tanks filled alike to the part load, from 5 % to 95 % of the gross volume in steps of 5 %, whose fluid GM is the lowest. Every liquid condition lists its weights and where they are (`weights`: the lightship, the cargo, the stores and fuel, each ballast tank; their sum is the displacement and their mean KG is the condition's KG). Gas and dry bulk results are unchanged: the `weights` key is for liquid conditions only. The checks are warnings, and the liquid conditions stay out of the Rule Trace until the liquid Rule Sets exist (the angle of maximum GZ of a low-freeboard barge at light and slack loads misses 25 degrees, as for dry bulk, issue #498). The evaluation harness has two liquid cases in the `box` form with free surface (`liquid_slack`, `liquid_slack_centreline`), written by the oracle from closed forms: 0 false passes, 0 false fails. A warning that stability is computed with the IS Code conditions only replaces the one of the first crude oil ticket (`warn-liquid-legacy-conditions`). The design-impact cases of crude oil move (the table below); no other case moves.
- OVCD Checks of the stern, second slice (issue #355, part): three Rules folded into the unreleased `ovcd` 2.1.0 (minor, Rules added; no Measure is dropped or changed): `ovcd/powering/installed-covers-design-speed` (the lowest service speed of any environment over the Design Speed is at least 1, `block`), `ovcd/wheelhouse/lift-enough` (the lift the Blind Distance needs is within the maximum lift, a check, `block`) and `ovcd/powering/shallow-water-validity` (h/T of the design channel at least 2.0, `warn`, method-validity). New Measures `powering.speed_over_design`, `wheelhouse.lift_enough` and `powering.depth_over_draught`, read from the result's `powering` and `sightline` blocks and the channel input, so a candidate of the arrangement search has none and the fit is unchanged. The other OVCD Checks of the spec table wait for outputs the results do not carry: propeller fits the stern, immersion at the light draught and blade load (propulsor outputs), machinery fits and tug proportions (machinery and tug outputs). The stored hash of `ovcd` 2.1.0 changed (it is a draft), so the fixtures store the new one. No result moves.
- Design change (issue #498, the maintainer's option 2, decided by the coordinator for review): the angle of maximum GZ in a light condition with no ballast is a warning, not a failure. IS Code 2008 Part A 2.2.3 (25 degrees) stays in every standard condition; in the "Lightship, no ballast" condition OVCD adds for a vessel that may sail without ballast, and in the legacy "Light" condition of the Python API, a failure where 2.2.3 is the only failing criterion is a warning that names the ballast needed to sail light (the ballast of the "Ballast, departure" condition, which meets every criterion), and the Design stays feasible. A gas Design only; a dry-bulk Design keeps its checks (all of its stability checks are warnings already). The 2.2.3 alternative (alternative criteria of equivalent safety, with the approval of the Administration) is `not evaluated` with a gap, never taken as a pass (ADR 0011). Rule Sets: `is2008-a` 2.0.0, a major version (the Rule `is2008/A.2.2.3/angle-max-gz` gets an object-scoped Applicability: it applies to the standard conditions; new Rule `is2008/A.2.2.3/alternative-criteria`, a note, `not evaluated`); `igc-2g` 2.0.0 (its unreleased 1.1.0 renumbered, because it includes `is2008-a` 2.0.0); the new warning Rule `ovcd/stability/light-angle-of-max-gz` is folded into the unreleased `ovcd` 2.1.0. The kernel's object-scoped inputs are used for the first time: the object input `loading_condition_kind` (`standard`, `lightship-no-ballast`, `legacy-light`). `is2008-a` 1.0.0 and `igc-2g` 1.0.0 are kept; a file that stores them keeps their Rules, and the fixtures store the new versions and hashes. A saved file with no stored stack, and a new Option, take the new versions. Python API 0.1.0: `fit` and `simulate` call an arrangement feasible whose Light condition fails the angle of max GZ alone (the check is a warning); `assess().ok` and the `stability` block are unchanged, and still say the Light condition does not pass. Snapshots re-pinned to what the code prints (they return to the values before issue #410): the CN II benchmark 1,405.85 to 2,021.25 t, and the 60 x 10 x 6 m hull is feasible. Design impact: four of 224 case designs move, each by `arrangement.feasible` (False to True) and the check list, with no change in cargo: sweep gas channel 60x10, sweep gas channel 90x14, sweep gas cargo LNG pushed and sweep gas cargo LNG_ethane pushed. The before/after table is under "Design changes" below.
- Stern and wheelhouse Rules, first slice (issue #355; the OVCD Checks of spec 0007 and the evaluation-harness cases are not in this slice, so the ticket stays open): `es-trin-2025` 1.0.0 (unreleased, so the Rules are folded in) gains `es-trin/7.02(2)/blind-zone-unladen` (Blind Distance, light, at most 250 m, `block`), `es-trin/5.06(1)/speed-13kmh` (speed through the water at the installed power, laden, deep water, at least 13 km/h, `block`), `es-trin/28.04(1)(a)/propulsion-redundancy` (a check Rule, `block`: a craft over 110 m has a bow thruster with one or more propulsors; equal power, independence and a thruster that works unladen are assumed), `es-trin/7.02(3)/field-of-view` and `es-trin/7.12(2)/elevating-wheelhouse-stability` (`not evaluated`, with their gaps, self-propelled Options) and `es-trin/ESI-III-6.2.1/coupling-force` (a note, `not evaluated` until the Formation powering is built, pushed Options). New `solas-v22` 1.0.0 (`solas/V.22.1.1/blind-zone-light` and `-laden`: at most min(2 L, 500 m), a `clamp` formula; `warn` for every length until the rule data can say "45 m and more", #543; the 10 degree side check is a gap) and `rheinschpv` 1.0.0 (`rheinschpv/1.07(2)/blind-zone-laden`, at most 350 m, `block`, in no default stack: a Designer adds it). All unverified until a second reader checks them. The default stacks: `es-trin-2025` in both Service Areas (as before), `solas-v22` in `coastal-and-river`. New Measures `wheelhouse.blind_distance(condition)`, `powering.speed_through_water_kmh(environment)`, `propulsion.redundancy_28_04`, and the ones named by the `not evaluated` Rules; the Blind Distance and the speed come from the result's `sightline` and `powering` blocks, so a candidate of the arrangement search does not evaluate them (the fit is unchanged, and the 250 m Blind Distance stays sized by `ovcd/aft-block/wheelhouse-sightline`). The Applicability gains the derived input `formation_kind`. A saved file keeps its stored stack, so no old result or trace changes; the new Rules show on a new Option. No result moves.
- Design change (issue #412): a gas tank weighs the plate as ordered and its dome. Two new Gas tanks inputs: `tank_forming_allowance_pct` (default 5) adds a share of the required thickness to the shell and head plate weight, because IGC 4.23.2.1.1 makes the calculated thickness a minimum after forming, without a negative tolerance. `tank_dome_wall_thickness_mm` (default 25) weighs each tank's dome (a cylinder with a flat top, from the dome diameter and height of #316) as a lightship item, "tank domes", at its own height and tank-zone LCG; the gas stability and the loading conditions take it there. **Both defaults are placeholder Estimates: no source was read for either value.** A file saved before keeps 0 for both, so its results do not move (every v1 and v2 fixture keeps its hash). Effect on a new gas Design: lightship up, light KG up, cargo down where the draught binds. 100 of 226 design-impact cases move (all new gas and liquid sweeps); some ballast and stability messages change with them.
- Format (issue #331, spec 0006 sections 3.2 and 4): the Cargo Containment `integral_tanks` for a liquid bulk Cargo (crude oil), and a crude oil run. `ovcd-core` `barge_capacity::compute` has a `LiquidBulk` volume branch that calls `liquid_bulk::compute` (so the stern block, trim, sightline, draught and freeboard are those of the dry hull); `takes_gas_path` is gone, and a liquid Cargo with no tank layout is infeasible with a reason. New Hull and containment inputs for `integral_tanks`, in the group `Liquid cargo tanks`: `double_side_m` (1.0), `double_bottom_m` (0.7), `liquid_tanks_in_line` (4), `centreline_bulkhead` (true), `cofferdam_m` (0.6, ADN 2025 9.3.2.11.3), `pump_arrangement` (`deepwell`, or `pump_room` with `pump_room_length_m`, 4.0), `slop_share` (0 river only, 0.03 coastal and river, MARPOL Annex I Reg. 29), `heating_kw_per_m3` (0) and `liquid_fill_ratio` (0.98). The names differ from the spec's table where an input of the same name already exists for Type C tanks (`tanks_in_line`, `fill_ratio`), which has its own group and note. `lightship_factor_t_per_m3` now also applies to `integral_tanks` (0.1141, the fitted tank-barge k). Every keyed default has a `liquid_bulk` row. Results of a crude oil run (`phase` `liquid_bulk`) carry a `liquid` block (Spaces, volumes, free surface of each tank, lightship items, the ADN Tank Vessel Type of the Cargo) and `drawing.liquid_tanks`; the stability and loading conditions, the cost and the drawing come with their own tickets, so the Stability and Capital budget views show Work in development. Gas and dry bulk results have no `liquid` key. Two fixtures, `crude_integral_tanks_pushed` and `crude_integral_tanks_self_propelled`, pin the results hash, and the design-impact set has 18 crude oil cases (a pushed and a self-propelled hull, a channel, coastal service, a hull that carries nothing, the default depth and one case for each new input). Every earlier case gives the results it gave before (the design-impact table below).
- Design change (issue #280): the check "cofferdam min width" (0.60 m, inland class rules Pt 4 Ch 4 3.6.13) is replaced, for every gas Design, by "aft end bulkhead space": the space between the tanks and the aft end bulkhead of the hold is at least 0.20 m, or 0.50 m for plane tank ends (3.5.3, the type G clause; ADN 2025 9.3.1.11.3(a)), as the forward space already was. 3.6.13 is in the type C (liquid cargo) part and asks 0.60 m of a cofferdam; ADN 9.3.2.11.3(a) has the same split, so no gas source asked for 0.60 m. The value checked is the same input as before (`cofferdam_m`, 0.60 m in every Design, which cannot type it), so every verdict stays and every gas results hash moves (the check's name and message): 99 of 224 case designs, each by those two quantities only (the table below). The A-60 class of the bulkhead to the spaces outside the cargo area (3.5.3) is not checked. Rule Sets: `lr-inland-gas` 2.0.0 (unreleased) gains `lr-inland/3.5.3/aft-end-space` on the same Measure, `unverified`; the dropped cofferdam Rule is in 1.0.0 and 1.1.0 only. Python API 0.1.0: `gas_separation.compute` and every result that holds its checks (`simulate`, `barge_capacity.compute`, `gas_arrangement.fit`, the GA adapter) list `aft_end_bulkhead_space` where they listed `cofferdam_min_width`, and a cofferdam between 0.20 m and 0.60 m no longer fails; the 13 scenarios of the API oracle that hold it are in `KNOWN_DIFFERENCES` with the issue. Fixture hashes of the gas fixtures and of the three version 2 legacy gas files were re-stamped from `ovcd run`; the version 1 file keeps its old hash on purpose. #381 (the distance to each opening) is covered by the typed openings of #417 and its review, not by this change.
- Freeboard Rules (issue #428, the maintainer's option A): two new Rule Sets, `es-trin-2025` 1.0.0 and `icll-freeboard` 1.0.0, on the input `min_freeboard_m`. `es-trin-2025` holds ES-TRIN 2025/1 Article 4.01(1) (safety clearance at least 300 mm), 4.01(2) (at least 500 mm for a vessel that sails with its holds uncovered) and 4.02(1) (freeboard at least 150 mm); `icll-freeboard` holds the ICLL type A tabular freeboard of Regulation 28(1), Table 28.1 (24 m to 365 m, linear interpolation between the printed lengths, as the text says), for barges by Regulation 27(14), at the overall length; corrections of Regulations 29 to 40, type B (Table 28.2) and the 25 % reduction for unmanned barges are not applied, so for a self-propelled dry-bulk vessel the limit is a lower bound, not the full requirement. All four Rules are `block` and unverified until a second reader has read ICLL 27(14) and 28 and ES-TRIN 4.01 and 4.02. The default stacks in the Defaults Profile: `river-only` adds `es-trin-2025`; `coastal-and-river` adds `es-trin-2025` and `icll-freeboard` (a coastal vessel also sails on rivers, and the strictest governs). A new dry-bulk input, `hold_covering` (`covered` or `open`, default `covered`, an estimate; a file saved before reads `covered`), makes the 500 mm Rule apply. `min_freeboard_m` is relabelled "Minimum freeboard (safety clearance)": its basis now says it is the ES-TRIN number, not an ICLL freeboard. A file saved before keeps its stored stack, so none of its results change; the engine's `rule_sets` default of a file with no stored stack is the stack the engine checked before. A new coastal Option longer than about 36 m, left at the 0.30 m default, now fails the ICLL Rule and shows the table value (0.793 m at 76.5 m); that is the intended verdict change, and it shows only where a Design chooses `coastal-and-river`. The case set of `tools/design_impact.py` has no coastal Design, so its table is empty.
- Service Area and default stacks (issue #275, spec 0004 Rules engine 8): the Defaults Profile holds the default Rule Set stack by Service Area and Cargo (`rule_sets.default_stacks`; gas: `igc-2g`, `is2008-a`, `lr-inland-gas`, `ovcd`; others: `is2008-a`, `ovcd`; the same for `river-only` and `coastal-and-river` for now). A copy of the profile that lacks them takes the built-in ones; one that leaves out the `ovcd` set is refused. Changing the Service Area or the Cargo in a session resets the `default` sets to the new stack and keeps the `typed` ones. The session API and `ovcd fill` add and remove sets (`add_rule_set`, `remove_rule_set`; `--add-rule-set <id>@<version>`, `--remove-rule-set <id>`); the `ovcd` set cannot be removed, and a set that a selected set includes stays while that set is selected. Every result states its scope (`rule_trace.scope`, in the `ovcd run` summary and in the app's results): the Service Area, the sets, that a river-only result checked no statutory technical code, only the named Rule Sets (ADR 0011), and the count and names of the blocking Rules not evaluated. The app shows the Service Area as a choice and the sets as a list. No result moves.
- Typed openings and their Rules (issue #417, a trial: the maintainer chose option 1 and keeps the ticket open for a review of the openings model; this is part of it, not all). Five new inputs in a new group "Openings", for a gas Option: `deckhouse_front_opening` (false), `deckhouse_side_opening_distance_m` (5 m), `entrance_distance_m`, `engine_room_vent_inlet_distance_m` and `funnel_outlet_distance_m` (2 m each), all estimates; the engine does not place openings, the Designer types where they are. A file saved before reads the same values, marked default, with the one existing note, and keeps its results hash. `igc-2g` 1.1.0 (not yet released, so the Rules are folded in): `igc/3.2.4.1/front-openings` (no entrance, air inlet or opening faces the cargo area) and `igc/3.2.4.1/side-opening-distance` (at least 4 % of L, not less than 3 m, not more than 5 m, from the deckhouse end facing the cargo area; L taken as the overall length), both `block`; and `igc/3.1.1`, `igc/3.1.2` and `igc/3.2.1`, `not evaluated` with their gaps (the model has no machinery, accommodation or store spaces and no division to class). `lr-inland-gas` 2.0.0, a major version: the 0.60 m cofferdam Rule `lr-inland/3.6.13/cofferdam` is dropped (its clause is in the type C, liquid cargo, part; the type G part, 3.5.3, asks for an A-60 bulkhead and 0.20 m, which `lr-inland/3.5.3/end-space` already checks); new `lr-inland/3.3.7/entrance-setback`, `lr-inland/3.3.8/vent-inlet-setback`, `lr-inland/3.3.11/opening-setback` and `lr-inland/3.4.1/funnel-setback` (each at least 2.00 m from the cargo area, on the typed distances), `block`. All new Rules are unverified until a second reader checks them. A deep cofferdam with a door on its aft bulkhead no longer passes: the door's typed distance fails the opening Rule (#381). A new Option takes these versions; a saved file keeps the versions it stores. No result moves: the engine's cofferdam check stays in the check list, because the Python API of 0.1.0 has it and a Design cannot type the cofferdam (it is 0.60 m), so no Design could fail it; the stored hashes are unchanged.
- Core (issue #330, spec 0006 sections 3.2 to 3.3): the `liquid_bulk` module, `ovcd-core/src/liquid_bulk/`, with one interface, `compute(&LiquidBulkInputs) -> LiquidBulkResult`. From a hull, a cargo zone and a layout it gives typed Spaces (cargo tanks, slop tanks, double bottom and wing ballast, cofferdams, pump room) as `compartments::Space`, with volumes, the cargo volume and mass at the fill ratio, the free surface of each slack tank (rectangular, `i = l b^3 / 12`, split by an optional centreline bulkhead) and a lightship. `SpaceKind` has four new kinds. The lightship is `k x LOA x B x D` plus outfit items for pumps, piping, vents and gauging, and heating. k = 0.1141 t/m3 is fitted by `tools/fit_tank_lightship.py` on a declared subset of 15 of the 41 tank-barge records (`calibration/tank_lightship_inputs.yaml`), and written to `calibration/tank_lightship.yaml`; the other records are held out, with a mean error of 41 % against their implied lightship (reported, not tuned). k and the outfit coefficients are Estimates: a record gives a deadweight, not a lightship, and no published outfit weight was found. Nothing calls `compute` yet (the `integral_tanks` ticket does), so no Design and no result moves.
- Cargo (issue #329, spec 0006 section 3.1): crude oil is a seventh Cargo, `crude_oil`, with Cargo Class `liquid_bulk` and a new `status` field (`released` or `development`; crude oil is `development`, every other Cargo `released`). The app cargo list and the cargo picker data carry `status` so the picker can tag it. The default Crude Grade (`ovcd-core/src/liquid_bulk/crude_grade.rs`, kept equal by `tests/test_crude_grade.py` in Python `CRUDE_GRADES`) gives density at 15 C 870 kg/m3 and design density 1,025 kg/m3 (both estimates, with their basis), the sour flag, the CMR, benzene, aquatic toxicity, flash point and vapour pressure flags, pour point, carriage temperature and vapour pressure class. Each value says `sourced` or `estimate` and why. `liquid_bulk::adn_vessel_type` derives the ADN Tank Vessel Type (N open, N closed, C) from the ADN 2025 3.2.3.3 flowchart, with UN 3494 as type C, an unknown flag as type C (decision D2) and a user override. No Design can use crude oil yet: it has no Cargo Containment until the `integral_tanks` ticket, and a Design with it is refused. The six existing Cargos and every saved file keep their results (the design-impact check gives no design change). API changes (Python): `CargoProperties.status`, `Graded`, `CrudeGrade` and `CRUDE_GRADES` are new, and an unknown-cargo error lists `crude_oil`, so the `cargo.get_cargo` and `simulate.cargo_options` scenarios of the API oracle are known differences.
- Text (issue #432, basis item 31): the `convoy_beam_consistent` check of the Vessel Class catalogue says that for the built-in catalogue it is an identity, because the built-in unit beam is the convoy beam over the number abreast. A catalogue given through the API with its own unit beam is still checked independently. The passing message changes, so the two catalogue scenarios of the API oracle are known differences. No Design result moves. An independent unit beam per convoy row (a sourced value) is a separate ticket.
- Input (issue #429, basis item 26, part 2): two new Cost rates inputs, `currency` (a three-letter code in capitals, default `USD`) and `price_base_date` (`YYYY`, `YYYY-MM` or `YYYY-MM-DD`, default none). The capital budget shows both: its basis line now ends "Current estimates." with no date, or "Prices as of <date>." with one. A typed currency makes the rates "Your rates.", as the example rates are in USD. Nothing converts a currency. No figure moves and the results hash is unchanged: the budget is kept out of the hash (the design-impact check gives no design change). A file saved before takes USD and no date, with one note.
- Result (issue #434, basis item 46, labels): every result now carries `calibration`, with `lightship` set to `uncalibrated` for a sloped-hopper hull and a gas barge (no calibration case covers their lightship) and `calibrated` for a box-hold barge, with its basis text. The key is an output, kept out of the results hash (`UNHASHED_KEYS`): no number and no saved hash moves (the design-impact check gives no design change). Not in this change: fitting k and Cb together, and a weight margin.
- Proofs (issue #482): the Lean model proves two properties of sizing, for the waterway designer's use of `arc-rules`. The value sized from the governing Criterion of a Requirement meets every Criterion of it (a strict Criterion: any value strictly beyond the limit), and adding Criteria never lowers the sized value of a lower bound or raises that of an upper bound (`proofs/lean/OvcdRules/Sizing.lean`; core Lean, no Mathlib; names in `proofs/lean/README.md`). The oracle now reports the governing effective bound of each `sizes` Requirement, and the differential test `crates/arc-rules/tests/lean_oracle.rs` compares it with the evaluator. The Lean job stays outside the required checks. No Design moves.
- Rules (issue #317, items 1 and 2): `igc-2g` 1.1.0, a minor version (Rules added; 1.0.0 is kept). `igc/4.23.1.2/min-design-pressure`: the design vapour pressure is not less than Po = 0.2 + A C (rho_r)^1.5 MPa, with A = 0.00185 (sigma_m / 55)^2, C the greatest of the tank diameter, 0.75 times it and 0.45 times the tank length, rho_r the liquid density at the design temperature, and sigma_m taken as the allowable stress the wall formula used. `igc/6.4.1.1/steel-design-temperature`: 9 % Ni, 304L and 316L are steels IGC Table 6.3 permits down to -165 C, so the design temperature is not lower. `igc/6.4.1.1/steel-by-approval`: S690QL1 has a yield stress above the 410 N/mm2 of the carbon-manganese tables, so no permitted temperature can be read; `not evaluated`, with the gap. All three are `warn` and unverified until a second reader checks them. New Measures `tank.design_pressure`, `tank.design_temperature` and `tank.dynamic_pressure_term`. No result moves (the Rule Trace is not hashed). Finding: the default design pressure of fully refrigerated LPG tanks, 0.4 MPa (an estimate), is below the IGC minimum for a large tank (0.444 MPa for propane in the 110 m case), so those Options show a `warn` row. A new Option takes `igc-2g` 1.1.0; a saved file keeps the version it stores.
- Input (issue #425, basis item 1 step 2): a new Hull and containment input, `midship_coefficient` (Cm, default 1.0, an Estimate), sets the midship section area to B x T x Cm for the blockage ratio in squat, the shallow-water resistance and the Schijf limiting speed. At Cm = 1 the section is B x T, as before: no Design moves, and a file saved before takes Cm = 1 with one note. A shaped hull may type a lower value. No source held gives a value of Cm. The Python API has no Cm.
- Rules inputs (issue #274, spec 0004 Rules engine 7): format version 3 gains the rules block, in a new group "Rules". `service_area` (`river-only` or `coastal-and-river`, default `river-only`) and `rule_sets`, the list of Rule Sets an Option is checked against, each `{id, version, hash, source}` with `source` `default` or `typed`. A new Option takes the default stack of its Cargo Containment (gas: `igc-2g`, `is2008-a`, `lr-inland-gas`, `ovcd`; others: `is2008-a`, `ovcd`), each set at its highest built-in version. A run checks the stored sets at the stored versions: a stored version the engine lacks (and no `--rule-set` file supplies) refuses the Option, naming the set; a stored hash that differs from the built-in hash of that version, and a newer built-in version with other content, each give a warning in the Rule Trace, never a swap. The `ruleset` input is removed (its one value, `IGC_2G`, is the rule the gas search always used): a file that names it is read with the name dropped, and a value other than `IGC_2G` is still refused. A file saved before gets `river-only` and the default stack with one warning per Option, and keeps its results hash (the first draft of the spec said version `1.0.0` for each set; `ovcd` and `lr-inland-gas` are past it, so the stack is the highest built-in version, which is what the engine checked). The six fixtures were refilled with `ovcd fill`. Inputs only: no result moves.
- Design change (issue #420, part b): the resistance method's validity checks reach the Design result. The checks part a keeps at each service speed (squat, waves, the resistance fits, the Schijf limit) are now in the run's `checks`, named `<check>[<environment>]` in a channel, with their own severity. `power within installed` is left out: the run gives the resistance model a stand-in installed power, so it would test nothing. The Rule Trace reads each check that comes once per environment under its plain name too, passing only when every environment passes, so the `ovcd/squat/*` Rules now evaluate in a channel (they were all `not applicable`). A channel with a depth but no bottom width gets a warning that its squat, Schijf limit and blockage are not checked (new Message Id `warn-channel-no-bottom-width`, draft `es`, `pt` and `zh-Hans`). `ovcd` 2.1.0, a minor version: six Rules added for the new checks; 2.0.0 is kept. Of the 196 design-impact cases, all move: each gets `coefficients are first order`, and the 10 with a channel get 8 more. No error check fails; 5 warnings fail (`methods agree within 50pct` in 4 cases, `froude depth subcritical` in 1). Fixture and legacy hashes re-stamped from `ovcd run`.
- Input (issue #410, part 1b): two new Gas tanks inputs set the weather shield over the tanks: `weather_shield_thickness_mm` (default 6) and `weather_shield_clearance_m` (the shield top over the tank top, default 1.5). Part 1a fixed both values in the engine. A file saved before format v3 keeps them, with one note. At the defaults no Design moves (the design-impact check gives no design change).
- Design change (issue #411): an insulated 2:1 semi-ellipsoidal tank head is R_s/2 + t_ins long (R_s the shell outer radius, t_ins the insulation), not (R_s + t_ins)/2: the insulation adds its full thickness at the crown. The cylinder is t_ins shorter per tank, so the tank volume and the cargo fall a little. Only insulated LPG Options with 2:1 heads move (semi-pressurised and fully refrigerated LPG; fully pressurised LPG has no insulation; hemispheres were already right): cargo -0.5 % on the LPG carriage sweeps, -0.9 % on the `tank_head_type` sweep. No saved file moves.
- Design change (issue #410, part 1a, the maintainer decision on #410): the covering above the moulded depth D is a non-structural weather covering by default. The hull steel is weighed to D only (`steel_rate_per_cbm` x LOA x B x D; the wing plate no longer raises the moulded depth). The wing plate, the side plating from D up to it, and the weather shield (6 mm, top at the tank top + 1.5 m) are lightship items, each with its own VCG and LCG (`weights::covering_items`); only the parts above D count, so a D set over the tanks makes the covering structural. The gas stability and the IS Code loading conditions take the items at their own heights. The bottom-up steel and the cost do not change. Effect, on top of the IS Code loading conditions of #426 part 3: the light KG rises by about 0.5 to 0.6 m on gas designs with a wing tank. 86 gas cases move (lightship, KG, GM); the cargo moves on three: -21 % on the `tank_material` sweep (1,754 t to 1,378 t), and the two gas channel cases (+6 % and +25 %, both now infeasible). Four sweeps turn infeasible: LNG and LNG/ethane pushed, and the two gas channel cases. The new failures are the IS Code 2008 Part A 2.2.3 angle of maximum GZ of at least 25 degrees, in the Light condition. That criterion on wide, shallow hulls is #498. In the `gas_arrangement::fit` API (the legacy gas stability) the CN II benchmark falls from 2,021 t to 1,406 t: one tank abreast fails that criterion, so the search takes two. Part 1b (the shield thickness and clearance as inputs) follows.
- Text fix (issue #433, item 1): the limitation `stab-limit-no-wind-or-damage` cited ADN 9.3.1.15 for wind heel, but ADN 9.3.1.15 is the damaged-condition stability only. It now cites ADN 9.3.1.15 and IGC 2.7 for damage stability and the IS Code 2008 weather criterion (Part A 2.3) for wind heel. Every result with a stability block moves by this text (107 design-impact cases move by it alone).
- Change (issue #420, part a, the resistance side): `resistance::compute` now keeps the method checks at the service speed of each environment. Where squat applies: the `squat.rs` checks (`keel_clears_bed`, `keel_clears_bed_with_margin`, `froude_depth_subcritical`, and `blockage_within_barrass_range` and `methods_agree_within_50pct` when they apply); where there are waves: the STAwave-1 checks (`stawave1_short_wave_validity`, `wave_height_within_screening_range`, `bow_length_supplied`); in shallow water: a new warning `lackenby_fit_subcritical` (the shallow-water fit holds below a depth Froude number of 0.95, `LACKENBY_FNH_MAX`; above it a fixed factor stands in, an OVCD choice). Each is named for its environment, as `keel_clears_bed[<environment>]`. They are in `ResistanceResults.checks` (and the Python API); the Design run does not copy them yet (part b, the rules lane), so no result or hash moves. New message `check-lackenby-fit-subcritical`.
- Design change (issue #421): one air draft verdict per Design. With an air draft limit, a run listed two checks of the hull's air draft: the capacity result's `air draft within limit`, which takes the ballasted light condition when the hull carries ballast, and the run's own `Air draft (empty, governing)`, which always took the empty light condition. The second is removed (its Message Ids `check-air-draft-limit` and `name-check-air-draft` too). The IS Code loading conditions keep their own air draft per condition. `ovcd` 2.0.0, still unreleased since #415, drops the Rule `ovcd/capacity/air-draft-empty`, so 2.0.0 is the one major version for both. Of the 194 design-impact cases, the 3 with an air draft limit move: one check fewer, and the checks after it move up one place; no value and no verdict moves.
- Change (issue #419): severity on every check of a run, and a failed warning reads as a warning. Four checks of `simulate.rs` had no `severity` and were read as errors: `Cargo > 0` (dry and gas), `Feasible arrangement`, and the gas stability check of each legacy loading condition; each now says `error` (the fifth, `Air draft (empty, governing)`, goes in #421). No verdict changes: a check with no severity was already an error. The app's check list (`BottomPanel.svelte`) shows a failed warning check with the warning tag, not FAIL, after the failures that gate; the CLI summary already listed failed warnings apart (#418) and now has a test for it. Every results hash moves (194 of 194 design-impact cases, only in `checks[n].severity`, absent to `error`); fixture and legacy hashes re-stamped from `ovcd run`.
- Docs (issue #431, part 1): `calibration/README.md` no longer says the barge database is unreachable; sources K1 to K39 cite archived copies of its pages. The Yangtze motor vessel note in `calibration/results.md` (and the harness text that writes it) says the harness takes Lwl = 0.97 x LOA while the app uses Lwl = LOA. A new test fails when the committed `calibration/results.md` or `factors.yaml` is not what the harness writes (`python -m vessel_designer.calibration` writes them). No result moves.
- Drawings (issue #407, part 1): the GA draws the wing tank top at the wing plate level the weights carry (tank bottom + wing tank height ratio x tank outer diameter), no longer clamped at the deck. Where it stands above the Moulded Depth, the midship section draws the side shell up to it, and the side elevation shows the wing plate in view (hidden below the deck). Both gas fixtures have the wing plate above the deck (6.05 m and 5.35 m on a 4.5 m depth), so their drawings change. The weather shield outline waits for its values in the `drawing` block. No result moves.
- API change (issue #413), Python API only; no Design moves (the design-impact check gives no design change). The legacy chain `hydrostatics.calculate_stability` / `tanks.free_surface_moment_cylindrical` took the fill as a height ratio (h = fill x 2r); it now takes it as a volume ratio and finds the liquid height of the circular segment (`gas_stability.segment_fill`), as the gas stability does. At 0.95 to 0.98 fill the free surface moment is about 12 times larger, so the legacy GM_fluid is much lower. `to_ga` no longer sets three flags to a constant true: `min_freeboard_ok` is the drawn freeboard against the required freeboard, `air_draft_ok` the air draft against its limit (true with no limit), `stability_ok` the gas stability criteria (a dry result: GM at least 0.15 m; false with no GM). Its drawn tank cylinder holds the volume the two heads do not (the heads counted twice). The doc comments say what the legacy chain leaves out (Cb applied to the raked hull volume; KG items that do not sum to the lightship).
- Design change (issue #415): the dry bulk hold GM is checked at the cargo and the draught the Design reports, in every dry bulk Option. It ran only at the volume-bound load, and only when that load floated, so a dense cargo that a draught limit cuts (bauxite in the default box hold) got no GM figure at all. The check is renamed `intact gm at reported cargo` (it tests GM >= 0.15 m; "gm positive" said less) and stays a warning. The first-order method is unchanged (`barge_capacity::bulk_gm_at`; the cargo KG of the full hold, on the safe side for a smaller load). The core `barge_capacity` result keeps its own `gm_positive` check (Python API unchanged). The `ovcd` Rule Set is 2.0.0, a major version: `ovcd/capacity/hopper-gm` is replaced by `ovcd/capacity/intact-gm`, which cites IS Code 2008 Part A 2.2.4 as the origin of the 0.15 m value (read in MSC.267(85), annex p. 12); it is a tool limit, not a sourced Rule. `ovcd` 1.0.0 is kept. New Message Ids `check-intact-gm-reported-cargo` and `check-name-intact-gm-at-reported-cargo` (draft `es`, `pt` and `zh-Hans`). Of the 194 design-impact cases, the 104 dry bulk ones move: only `checks` (the new check, and the checks after it move one place) and `warnings` (the first-order GM note, now in all 104); no cargo, draught or feasibility value moves, and no new check fails. Dry bulk fixture and legacy hashes re-stamped from `ovcd run`.
- Drawings (issue #499): the drawing crate moved to its own repository, [open-technical-drawer](https://github.com/African-River-Corridors/open-technical-drawer), as `otd` 0.1.0, so other tools can draw through it. OVCD pins it by tag and keeps the name `ovcd_draw` in its code. The code is the same and the standard is still 1.0, so no drawing and no result changes. `tools/otd.py` says where cargo keeps the pinned crate; `tools/vendor_standard.py` moved there.
- Docs (issue #430): one glossary pass for the engineering basis. The two Moulded Depth entries are one. New terms in new groups (Hull and stability; Gas cargo arrangement; Waterway and powering; Cost; Drawings; Evidence), tank and cargo terms in Design, and Origin, Consequence, Sizing Rule, Not Evaluated, Set Version, Edition and Selection Order in Rules. Side Clearance is the one term for the clear distance from the moulded side to the insulation ("clear gap" is to be avoided). "Governing" is kept for the Governing Rule. Waterway Limit now names the draught and air draft limits too. No result moves.
- Drawings (issue #406, part 1): the GA draws a dome only at the dome diameter the results give (`drawing.tank.dome_diameter_m`, the core's rule or the typed size, #316). The three `DOME_*` proportion constants that stood in when it was missing are removed; results with a dome and no diameter are refused with a message, as for any other missing value. The engine always gives the diameter with a tank, so no drawing moves. No result moves.
- Rules (issue #424): `lr-inland-gas` 1.1.0, a minor version (Rules added; 1.0.0 is kept). The tank length over diameter limit of Pt 4 Ch 4 3.5.1 is now a class Rule, `lr-inland/3.5.1/tank-l-over-d`, on the engine check "tank length over diameter" (the inner shell diameter since #416); the `ovcd` tool limit stays. 3.2.1 (tank capacity, Table 4.3.1) and 3.5.2 (the hull in the cargo area) are listed as not evaluated, each with what the engine lacks. The three are codified and wait for a second reader. Gas Options now select 1.1.0. In `fit`, the Rules on one engine check now count once when the search ranks candidates that all fail (`failing_groups`; the kernel `Failure` carries its Measure), so a check that two sets report does not count twice. No case of the design-impact set moves.
- Design change (issue #426, part 3): the IS Code 2008 loading conditions are the default, and the gas arrangement search checks its candidates in them. A new Option gets `loading_conditions = is_code_2008` (the four conditions of Part B 3.4.1.2, with stores and fuel and water ballast, and "Lightship, no ballast" where the vessel may sail that way); a file saved before keeps `legacy`, and every fixture and legacy results hash still matches. With the IS Code conditions, `fit` judges each candidate by them (stability, ballast plan and air draft of each condition, by the same core functions the results use, `gas_arrangement::is_code_conditions` and `is_code_cargo`) and ranks it by the cargo it carries with its stores and fuel aboard. The Python API keeps the legacy search. The stores and fuel are now worked out before the search, at the design draught (the draught the installed power is sized at); part 2 used the answer's draught. Design impact (194 cases, `main b8e3059`): 190 move, most only by the new `loading_conditions` and `stability` blocks. Gas: 87 of 90 keep their arrangement and cargo. On main, run with `is_code_2008`, none of the 86 feasible gas answers fails an IS Code condition, so the 43 of 89 failures PR #440 found no longer occur (`fit` has changed since: #418, #422, #277). Three gas cases move: the two 110 x 24 m wide hulls become feasible (a 3-wide arrangement, 4,161 t to 3,011 t; before, no arrangement passed and the closest failed the sightline), and the 200 x 12 m hull, infeasible both before and after, shows a different closest candidate (4,333 t to 2,111 t). Every feasible gas answer meets every IS Code condition (86 of 86). Dry bulk: 7 of 103 cases carry up to 0.75 % less cargo (a self-propelled, draught-bound hold now carries its stores and fuel); their condition checks stay warnings. Tests: `trim_results` now sets `legacy`, as its point is the legacy trim fields.
- Docs (issue #433, the parts outside the rules lane's files): the head thickness formulas no longer cite ASME UG-27, which is the cylindrical shell paragraph; the head paragraph is not in the rule-source library, so none is cited (Rust and Python). The `resistance.rs` header no longer says nothing is fixed in the port, and states that it keeps g = 9.81 m/s^2 and 1 kn = 0.5144 m/s while `squat.rs` and `waves.rs` use 9.80665 and 0.514444 (making them one would move results; not done). The LPG mix density comment uses butane at 600, the value the blend is worked out with (it said 601). Comments only: no result moves.

## 0.2.4 (2026-10-21)

Highlights, since 0.2.3:

- Rule Sets. Checks are now Rules in versioned, content-hashed Rule Sets: `is2008-a`, `igc-2g`, `lr-inland-gas` and `ovcd` (1.0.0), and `lr-inland-gas` 1.1.0. Every applicable Rule applies and the strictest governs. Every result carries a Rule Trace, and the app shows it. This release is the first to ship Rule Set versions, so their files are now frozen (`RELEASED.json`).
- `arc-rules`: the domain-free part of the rules engine is its own crate, so other tools can share it.
- Type C tanks follow the IGC Code more closely: cited allowable stresses, the design liquid pressure on the wall, the tank head type as an input, the dome rule, and LPG at its loading temperature.
- Stern and propulsion for self-propelled hulls: stern form, propulsor, machinery, installed power, trim per loading condition, and the wheelhouse Blind Distance.
- Tug inputs and two new Formations: ATB and towed barge.
- Confined water: one midship section, the Schijf limiting speed, and installed power.
- The IS Code 2008 loading conditions are the default for new files, and the gas arrangement search checks its candidates in them.
- The first Vessel Model steps: the Sections Table, equilibrium with free trim, and the GZ curve on the sections.

Read this before you use this build:

- Format version 3 is not final. Files saved as version 3 may need changes before 0.3. Version 2 files still open.
- Results move for most gas designs. See the design-impact entries below.
- Known open finding: the gas hull steel KG is low when the wing plate is above the moulded depth D (issue #410), so GM is high on those designs.
- Concept and preliminary design only. Results are not verified.
- This build also carries the changes listed under "Unreleased" at the `v0.2.4` tag. They were merged after these notes were cut.

- Change (issue #401, step 1): the capital budget shows its two hull steel figures. The lightship, piping and outfitting use the top-down steel (`steel_rate_per_cbm` x moulded volume); the budget prices the bottom-up steel (hull plating and structure, wing plate, weather shield). The `cost` block has a new `steel` field (`top_down_t`, `bottom_up_t`, `delta_t` = top-down less bottom-up), and the app shows it under the hull steel line (new message `app-cost-steel-delta`, English). The doc comments of `calculate_weights` and `piping_factor` now say which steel each uses. The budget is outside the results hash, so no result or hash moves.
- Change (issue #403): the capital budget adds a tug only for a Formation that has one. A self-propelled Option has no tug breakdown: the tug's hull steel (the core default, 115 t) and its outfitting lump are no longer costed, and the vessel's own battery, propulsion and wheelhouse and accommodation are barge items. At the example rates that is 487,500 less in the subtotal (115 t x 2,500 + 200,000), 536,250 less in the unit total with the 10 % yard margin, for a self-propelled gas Option. Every other Formation keeps the tug line. New core function `barge_cost::compute_for(inputs, rates, tug)`; `compute` is unchanged, so the Python API does not move. The app hides an empty tug table. The budget is outside the results hash, so no result or hash moves.
- Change (issue #404, part 1, reading A): cost labels and the mass check. The capital budget's basis line follows the rates: "Example rates — replace with yours." only while every cost rate is the Defaults Profile's; once any rate is typed it reads "Your rates." The `cost` block has a new `rates` field (`example` or `user`), and the app shows the line from it (new messages `app-cost-basis-example`, `app-cost-basis-user`). The `masses_positive` check now covers every priced mass: the hull steel, tank shell, tank supports, insulation, piping and outfitting must be positive; the wing plate, weather shield, tug hull, battery and propulsion must be zero or more (it tested only the tank shell and the hull steel). No case of the Python API oracle changes. The budget is outside the results hash, so no result or hash moves.
- Design change (issue #399): the residuary resistance fit is continuous at Fn 0.20. Cr/Cf rose to about 0.179 just below Fn 0.20 and stepped down to 0.150 at Fn 0.20; the part above Fn 0.20 now starts at 0.179 (0.10 + 2.5 x 0.10^1.5), the higher and so conservative of the two ways to close the step. The fit is an OVCD Estimate, not from a source: the Python module no longer names the Guldhammer-Harvald charts, which the code does not use. At Fn 0.20 and above the residuary resistance rises by 0.029 x the frictional resistance (19.4 % of the residuary part at Fn 0.20, less above), and power and fuel follow; points below Fn 0.20 do not move. Tests re-pinned to what the code prints. No sourced test changed.
- Change (issue #400): speed governing labels. A service speed at the top of the speed grid is governed by `speed grid` (it was `power`). A sweep that stops at the channel cap is `channel` even when the grid step stops it more than 0.05 kn below the cap (it was `power`). A new warning check, `service_speed_clears_squat[<environment>]`, flags a service speed whose point fails the under-keel clearance (no speed point clears it, so the first point stands in); new message `check-service-speed-fails-squat`. No number moves.
- Rules engine (issue #463): the domain-free part of the engine is a new crate, `arc-rules` (ADR 0019), so another tool can share it. It holds the Rule Set model, the schema and the loader, the content hash, the library and selection checks, the version classes, Applicability and the evaluator (strictest governs, the Rule Trace). Object types are string keys; the caller passes in its Measure registry, its applicability vocabulary and its formula shapes, and the evaluator reads values only through `MeasureSource`. OVCD registers its side in `ovcd-core::rule_trace` (object types, Measures, the five formula shapes) and `ovcd-format::rule_set` (the vocabulary, the built-in sets, the provenance gate). The crate is `no_std` with `alloc` and depends on no OVCD crate. Rule Set schema 1.x is now frozen for outside users (additive changes only); two additive changes join it: object-scoped inputs for Applicability (`MeasureSource::object_input`, by default the design's value) and the origins `guideline` and `national-practice` (published, like `regulation` and `class`; OVCD uses neither). The Lean differential test now exists and runs against `arc-rules` in the weekly Lean job. No result moves: every results hash, fixture hash, Rule Set content hash and Rule Trace is the same (194 design-impact cases, 11 fixture and legacy files, compared in full).
- Design change (issues #396, #397, #398): confined water. One midship section, B x T, for squat and resistance (resistance used B x T x Cb, so its blockage ratio was low by Cb). The Schijf limiting speed is the first critical speed proved by Delefortrie, Verwilligen, Vantorre and Lataire (35th PIANC World Congress, 2024, Paper 8): Fr_h = [2 sin(arcsin(1 - m) / 3)]^(3/2) on the water depth, which is 1 in open water (the old sqrt(2/3)(1 - m)^(1/3) gave 0.816). One margin, 0.95 of the limit (an OVCD choice), in the resistance sweep, its check and the electric check (which used 1.0). The electric installed power follows the environment with the highest battery power (it followed the lowest service speed). The open-water environment reports a blockage of 0 (maintainer decision on #396), so every results hash moves once; numbers move only with a channel. In the 10 design-impact cases with a channel the limit falls by 9 % to 53 % (box 90 x 14 m: 10.60 to 7.24 kn; the narrowest sweep channel: 7.73 to 3.61 kn) and the speed curves stop lower. Python, known differences from 0.1.0: the `resistance`, `electric_energy.compute`, `simulate.box` and `simulate.hopper_channel` scenarios. Tests re-pinned to what the code prints; three knife-edge inputs solved again; fixture and legacy hashes re-stamped from `ovcd run`. No sourced test changed.
- Feature (issue #426, part 2): the IS Code 2008 loading conditions, opt-in by the new format v3 input `loading_conditions` (`legacy` stays the default until the gas arrangement search uses the new conditions; a file saved before reads `legacy`). With `is_code_2008`, gas and dry bulk Options are checked in the four standard conditions of Part B 3.4.1.2 (full load and ballast, departure and arrival), and in "Lightship, no ballast" where `may_sail_without_ballast` (default: barges yes, self-propelled no). Stores and fuel (self-propelled only: `fixed_stores_t` plus fuel for `endurance_h` at the service speed; none for battery-electric) are 100 % at departure and 10 % at arrival, with their largest free surface (3.1.3.2, 3.1.4); the full load carries them, so a draught-bound cargo is that much less and the deadweight holds them. Each ballast condition has a ballast plan, the least ballast that meets every criterion or user fills, stated per tank (3.4.2.3), with the free surface of slack tanks. Dry bulk condition checks are warnings and stay out of the Rule Trace until a dry bulk Rule Set exists. New results blocks `loading_conditions` and (for dry bulk too) `stability`, only when opted in. Five design-impact sweep cases opt in; their table is under "Design changes".
- Design change (issue #423), design grid only: each cell fills its tanks to the Filling Limit, 98 % (IGC 15.3; `tanks::DEFAULT_FILLING_LIMIT`, which `simulate` now also uses), not the 0.95 default of the capacity inputs. The grid has no loading-limit inputs, so it fills as a `.vdesign` run does when none is typed. A cell's cargo rises by 0.98 / 0.95 (60 x 11 m propane: 692.6 t to 714.4 t). The spacing part of the issue was already built: #391 (#277) took the 1.0 m override out, so the side clearance is IGC 2.4.1.2 per tank. Single-Design results do not move (177 designs, no change).
- Design change (issue #422): two small fixes in the gas arrangement search. (1) A tank put on the diameter cap now leaves the n - 1 transverse gaps (1.0 m each, `DEFAULT_TANK_GAP_TRANSVERSE_M`) between n tanks across; the side clearance took all the spare beam before, so two or more capped tanks came out below the cap (for example 7.5 m on an 8 m cap, 22 m beam, two across). (2) `smallest_viable_loa` returns only a length it has tested: the rounded length when it passes, else the length rounded up to 0.1 m when that passes, else the tested length itself. Rounding to nearest could return an untested length below the one the search found. No case of the design-impact set moves (177 designs); results move only for capped hulls with two or more tanks across.
- Design change (issue #416, maintainer decision on the reviewer's question): the tank length over diameter limit (at most 7; ADN 2025 9.3.1.11.1 (b), inland class rules Pt 4 Ch 4 3.5.1) takes the inner diameter of the steel shell, as ADN 2025 1.2.1 defines the diameter of a tank shell. It took the outer diameter over the insulation, the most lenient datum. The length stays the overall tank length, heads included. Stricter: a long, thin tank can now fail. The check message names the inner diameter (new Message Id `check-tank-length-over-inner-diameter`; draft `es`, `pt` and `zh-Hans`), and the design grid's `slenderness` uses the same datum. Of the 194 design-impact cases, the 89 gas ones move in that message only; no verdict, cargo or feasibility changes. Gas fixture and legacy hashes re-stamped from `ovcd run`. A run-time Rule test moved to a 90 m hull, where a narrowed tank still meets the limit.
- Design change (issue #418, two maintainer decisions): no hidden check gates `fit`. The two capacity checks that test the full tank volume, `not overloaded` and `freeboard ok`, no longer remove candidates: a candidate is de-rated to its payload, and the carried draught is gated by `freeboard at payload` (with the user's freeboard) and the journey `floats` check. `freeboard ok` now reads the user's freeboard, not a hidden 0.3 m. Every result lists the two as warnings (they were hidden), and a gas result now also lists the search's own checks of the answer (`capacity is volume bound`, `floats`, `ukc consistent`, `utilisation reasonable` as a warning, `tank length over diameter`, `freeboard at payload`), so every check that can remove a candidate is visible. The `ovcd` Rules `ovcd/capacity/freeboard` and `ovcd/capacity/not-overloaded` are `warn`. The CLI summary and the drawing's failed-checks note count failed errors only; the CLI lists failed warnings on their own line. Every results hash moves (177 of 177 design-impact cases; no cargo, draught or feasibility value moves); the fixtures and the legacy test files are re-stamped from `ovcd run` (the v1 ADN file keeps its old hash, as its test expects a difference). API: `simulate.box` and `simulate.hopper_channel` are new known differences from 0.1.0. New core function `gas_arrangement::answer_search_checks`.
- Trademark policy: new `TRADEMARKS.md` says how the OVCD and ARC names and logos may be used. The Apache licence covers the code; this policy covers the marks. `NOTICE` names the copyright holder by its new name, African River Corridors Limited (company no. 541064, formerly Mobile Clipboard Limited). No result moves.
- Known limitation (issue #282, as the maintainer decided): the 0 to 40 degree and 30 to 40 degree areas of IS Code 2008 Part A 2.2.1 always run to 40 degrees, because the model has no down-flooding angle yet. The README says so, and the app's Stability view lists it under Limitations for every gas design (new message `app-stab-limit-downflooding`; draft `es`, `pt` and `zh-Hans`). The Rule Trace rows of the two areas already link the finding. The engine's own limitation list is part of the results and is not changed, so no result or hash moves.
- Evaluation harness (issue #279): rule data mutation. For each numeric limit and coefficient of each evaluated Rule of the selected sets, the harness writes a mutated copy of the set with that number moved one step to each side, loads it at run time, and runs the corpus. A mutant that no case notices is a weak-corpus warning; `results.md` lists every mutant and the cases that notice it. The steps are the big steps of the boundary mutants per unit (m rad 0.002, m 0.01, degrees 2; 1 % for coefficients and table values). On `is2008-a` all 12 mutants are noticed. The harness runs in about a second, so it stays in the pull-request gate. No result moves.
- Evaluation harness (issue #278): the harness reads the engine's Rule Trace and compares by rule id. A case's `expected` entries are keyed by the `is2008-a` rule ids (`area_0_30` is now `is2008/A.2.2.1/area-0-30`, and so on); `oracle/write_cases.py` and `oracle/mutants.py` write the new keys, and no value changed. A new eval function, `gas_stability.box_trace`, gives the Rule Trace of one box loading condition under the selected Rule Sets (built-in, or loaded at run time); it is the harness's, not part of the Python API. Each disagreement goes in one triage bucket: `model-gap`, `known-limitation`, `code-bug`, `rule-suspect` or `needs-expert`. `results.md` lists coverage per Rule Set and per Rule by id, and the buckets. A false pass on a blocking Rule still fails the build; a `not evaluated` row against an expected `fail` is a model gap, never a pass. The corpus result is unchanged: 253 known-good and 108 known-bad verdicts, 0 false fails, 0 false passes, no disagreement. No result moves.
- Design change (issue #277): the gas arrangement search (`fit`) reads the Rule Trace of each candidate. With Rule Sets selected (every `.vdesign` run), a candidate wins only if no blocking Rule fails; the answer's trace is the one shown, and the failing Rules of an infeasible answer are named in "Feasible arrangement". The `ovcd` set gains Rules for the search-only checks (overload, freeboard, journey, utilisation as a warning, freeboard at payload, stability not assessed). A Rule Set loaded at run time now constrains `fit`. Two maintainer decisions are built here. (1) Issue #264: the wheelhouse sightline is an error check, so it blocks `fit`, the design grid and `smallest_viable_loa`; `ovcd/aft-block/wheelhouse-sightline` is `block`. (2) Issue #283, step 2: the design grid sizes each cell's side clearance with the IGC 2.4.1.2 rule (d(Vc) per tank less the insulation), not the 1.0 m default, and the wing ballast tank width is that clearance less the gap. Of the 177 designs of the design-impact set, 107 move: 92 only by the sightline check's severity (`warning` to `error`); 11 gas designs carry 14 % to 31 % less cargo, because a taller tank hid the view from the raised wheelhouse (the CN II benchmark, 90 x 14.8 x 6.5 m propane at a 4.4 m draught cap: 2,832.66 t to 2,021.25 t, a 10.70 m tank); 2 sweep designs have no feasible arrangement now (130 x 16.3 m: the eye cannot clear the tanks at any depth; the optional tank head type case: each arrangement that clears the view fails the light-condition angle of maximum GZ); the other 2 move in other quantities. The before/after table is under "Design changes" below. API: `aft_arrangement.compute`, `barge_capacity.compute` (dry bulk) and `ga_adapter.to_ga` (dry bulk) list the sightline with severity `error` (known differences from 0.1.0); the 0.1.0 constant `design_grid.SIDE_CLEARANCE_M` is kept but not read. Tests re-pinned to what the code prints (the CN II benchmark, the gas snapshots, the README example and the design grid cells, which now pick cells the sightline does not block). Fixture hashes re-stamped from `ovcd run`. No sourced test changed.
- Rules engine (issue #273): every released Rule Set version is kept. `crates/ovcd-format/rules/RELEASED.json` lists the versions a tagged release has shipped, with their content hashes (none yet: the next version bump adds the four built-in sets). A new fast-gate step, `ovcd rules --provenance`, fails on a changed released file, a version number below its class (patch, minor or major by content hash), a rule id that changes its Measure or direction or comes back after it was dropped, and a regulation or class Rule with no paragraph; it prints the unverified blocking Rules of each set. A `v*` release fails if a built-in set version is not listed. No result moves.
- Design change (issue #281): the space between the gas cargo tanks and the hold end bulkhead is keyed to the shape of the tank ends, as the inland class rules (Pt 4 Ch 4 3.5.3) and ADN 9.3.1.11.3(a) say: 0.50 m for plane tank ends, 0.20 m for any other end. It was keyed to "pressure tank" (0.20 m) or "standard" (0.50 m), citing 3.6.3, a type C (liquid cargo) clause. Every tank OVCD models has domed heads, so no length, volume or verdict moves. The check message of every gas design changes ("domed tank ends, cl. 3.5.3" for "pressure tank, cl. 3.5.3 / 3.6.3"), so every gas results hash moves. The before/after table is under "Design changes" below. In the Python API, `GasSeparationInputs.is_pressure_tank` is kept but no longer read, and the new Rust field `plane_tank_ends` (default false) sets plane ends. The Rule `lr-inland/3.5.3/end-space` of `lr-inland-gas` follows the tank end shape and no longer links a finding. Fixture hashes re-stamped from `ovcd run` (two gas fixtures and three gas files of `tests/legacy`; the v1 file keeps its old hash, as its test expects a difference). No sourced test changed.
- App and web app (issue #276): the Rule check calculations tab shows the Rule Trace: one row per Rule per object, with Result, Rule (title, id, sets), Object, Value, Limit, Margin, Citation (with any finding or gap) and Status (verified, unverified, OVCD Check, method unverified). Failures come first, then warnings, passes, notes, not evaluated and not applicable. Tags differ by word and shape, not colour only; the governing Rule and the Rules that size the arrangement are marked. The verdict line names any blocking Rule that is not evaluated. The app computes nothing: every field comes from the trace.
- Rules engine (issue #272): two more built-in Rule Sets. `lr-inland-gas` 1.0.0 (draft) holds the three gas separation checks of the inland class rules as Rules, with the code's 1e-9 m tolerance: the opening setback (3.3.7, 3.3.11, unverified, finding #381), the cofferdam (3.6.13, unverified, finding #280) and the end-bulkhead space (3.5.3, unverified, finding #281). `ovcd` 1.0.0 holds every other check as an OVCD Check with an honest origin (physical, tool limit or method validity), never shown as a published rule. `is2008-a` gains a note that shows each loading condition's stability check. Every check of a result reports exactly one Rule (the table `CHECK_RULES`; the check list itself does not change, so no results hash moves). No result moves.
- Rules engine (issue #271): the built-in Rule Set `igc-2g` 1.0.0, the IGC Code as amended for ship type 2G. It includes `is2008-a` and applies to Type C tanks only. Each gas Option's Rule Trace lists, per tank, the side and bottom distances (IGC 2.4.1.2 with d(Vc) of 2.4.1.1, less the insulation as 2.4.2 measures), the minimum wall thickness (4.23.2.1.2), the weld factor (4.23.2.1.3) and the allowable stress (4.23.3.1, `warn` for files that keep the old 285 MPa basis, #313), and damage survival (2.7) as not evaluated. Every Rule was verified by a second reader. Issue #283, step 1: the 1.0 m side clearance default of the design sweep no longer claims to be an IGC value; its basis now says it is a design default with no published source (the `clearance_basis` text of `design_grid`). No result moves.
- Rules engine (issue #270): the first built-in Rule Set, `is2008-a` 1.0.0, the IS Code 2008 Part A 2.2 criteria and the 2.3 weather criterion (not evaluated). Every gas Option's Rule Trace lists the six criteria per loading condition, with the same numbers and verdicts as the stability checks; a dry bulk Option lists them as not evaluated (its stability is first-order only). Six Rules and the weather Rule were verified by a second reader against MSC.267(85). The 0 to 40 and 30 to 40 degree areas link the down-flooding finding (#282). No result moves and no check changes.
- Rules engine (issue #336, the spec 0004 additions for liquid cargo Rules): the formula shapes `clamp` and `at-least` (the MARPOL Annex I Reg. 19 double-hull widths), the derived inputs `cargo_class` and `deadweight_band` that an Applicability can name, and one object type per liquid bulk tank role (`cargo-tank`, `ballast-tank`, `slop-tank`). The loader now refuses an Applicability that names an unknown input or value. No result moves.
- Type C tanks, summary (issues #313 to #317, from the maintainer's decisions on #292): the allowable stress of each tank steel is the IGC 4.23.3.1 limit, with cited strengths (S690QL1 285 to 256.7 MPa); the 2:1 elliptical head area is half an oblate spheroid (it was 21.5 % low); an LPG Cargo is loaded at its loading temperature, at the saturated density there, to the IGC 15.5.1 loading limit (fully pressurised propane 569 to 432 kg per m3 of tank); the dome default is the dome rule, not a fixed 2.0 m; two published tank weights per m3 are held-out calibration records (0.096 to 0.115 t per m3). A saved file keeps its results in every case. Two Rules wait for the rules engine: IGC 4.23.1.2 minimum design pressure and steel by design temperature (#317), and the IGC 4.28.1.2 dome volume check. New glossary terms: Allowable Stress Basis, Filling Limit, Loading Limit, Dome Rule. Each change has its own entry below.
- Rules engine (issue #269): every result has a Rule Trace, `rule_trace`, outside the results hash (ADR 0007). It lists each Rule of each selected Rule Set per object, with value, limit, Margin, outcome, verification status and the governing Rule of each Requirement; its verdict names any blocking Rule that is not evaluated. A Measure registry (`ovcd rules --measures`) and the loader now refuse an unknown Measure, wrong arguments, a limit in another unit and an unknown table or formula shape. `ovcd run --rule-set` evaluates the loaded sets. There are no built-in sets yet, so no result moves and no check changes.
- Design change (issue #316): the tank dome default is the dome rule, not a fixed 2.0 m. Dome diameter = the larger of 1.2 m and 0.17 x the steel outer diameter of each tank; dome height above the tank = the dome diameter in force. It is an estimate on two published points (a 2,500 mm dome, 2,500 mm high, on a 14.6 m lobe, Heo, Kang and Park 2017, Fig. 19; the 1,200 mm valve dome of a 4.73 m river LPG tank, Senjanovic et al., DESIGN 2006), shown as an `estimate` row in the Defaults Profile. `tank_dome_diameter_m` and `tank_dome_height_m` stay as optional overrides (none: the rule). The same dome sets the tank top and the air draft, counts in Vc (IGC 2.4.1.1), and is drawn at its diameter in the section and the elevation; `drawing.tank` shows the dome in force and where it came from. On a 110 x 11.4 m hull (tank about 9.6 to 10.3 m outside) the dome falls from 2.0 to 1.64 m and the loaded air draft by 0.36 m; on 90 x 14 m (12.2 to 12.9 m tanks) it rises to 2.08 m. Cargo moves by under 0.01 %. A saved file keeps its stored dome and its results; a file that lacks the inputs keeps 2.0 m. The IGC 4.28.1.2 dome volume check waits for the rules engine. Sourced test added: `crates/ovcd-core/tests/dome_rule.rs`. The before/after table is under "Design changes" below.
- Rules engine (issue #268): Rule Set files, their JSON Schema (`crates/ovcd-format/rules/rule-set.schema.json`) and a loader. `ovcd rules` lists the Rule Sets and `ovcd rules show <id>[@<version>]` prints one; `ovcd run`, `fill` and `validate` take `--rule-set <file>` (repeatable). A file is refused with a message that names the field when it is malformed. Nothing reads the sets yet, so no result moves. There are no built-in sets yet; an example set for the tests is in `crates/ovcd-format/rules/examples/`.
- Calibration (issue #317, part 1): two published empty weights of marine LNG Type C tanks are tank weight records in `calibration/tank_cases.yaml` (`tank_weight_records`), with their sources (`sources.yaml` P6 to P8): 155 t for a 1,350 m3 bunker barge tank (0.115 t per m3) and 240 t for a 2,500 m3 bilobe bunker vessel tank (0.096 t per m3). They are held out, and neither is run: one gives only a transport envelope with no datum, the other is a bilobe tank with no diameter. The report lists them with the published range, 0.096 to 0.115 t per m3, as the check on the tank structure factor before it is tuned. No result changes. The two Rules of the issue (IGC 4.23.1.2 minimum design pressure, steel by design temperature) wait for the rules engine (#268, #269).
- Design change (issue #315): an LPG Cargo is loaded at its loading temperature, at the saturated liquid density there (NIST Chemistry WebBook tables of propane and n-butane, `catalogue/lpg_saturation/`; the 60/40 mix as an ideal solution of the two, an estimate), to the loading limit of IGC 15.5.1, LL = FL x rhoR / rhoL. `fill_ratio` is the filling limit FL (98 %). The reference temperature follows IGC 15.1.3: a fully pressurised tank (no temperature control) takes the temperature at which the vapour pressure is the MARVS (15.1.3.1, the maintainer's choice); semi-pressurised and fully refrigerated tanks (with temperature control) take the loading temperature (15.1.3.2), so LL = FL. Two new LPG inputs: `lpg_loading_limit_basis` (`igc_15_1_3` default; `igc_15_5_2`, a 45 C reference for a pressurised tank, which IGC 15.5.2 lets an Administration allow; `refrigerated_density`, the old way) and `lpg_loading_temperature_c` (by carriage condition: 15 C pressurised and -10 C semi-pressurised, both estimates; the boiling point at one atmosphere when fully refrigerated). Cargo per m3 of tank: propane fully pressurised 569 to 432 kg (LL 85.1 %, reference 54.1 C), semi-pressurised 569 to 531 kg, fully refrigerated 569 kg (no change); butane fully pressurised 588 to 437 kg (LL 74.9 %, reference 110.7 C), semi-pressurised 588 to 599 kg, fully refrigerated 588 to 589 kg; mix fully pressurised 577 to 440 kg, semi-pressurised 556 kg, fully refrigerated 584 kg. On a 110 x 11.4 m hull, fully pressurised propane carries 2,166 t (was 2,316 t); the search now takes a wider tank because a lighter cargo frees displacement. LNG does not move. A file saved before keeps `refrigerated_density`, so its results do not change. Loading warmer than the MARVS allows is a soft warning. No sourced test changed; one new sourced test, `crates/ovcd-core/tests/lpg_saturation.rs` (the IGC worked case on the NIST rows). The before/after table is under "Design changes" below.
- Engine fix (issue #314): the surface area of a 2:1 semi-ellipsoidal tank head is the closed-form area of half an oblate spheroid, 4.336 R^2 = 1.084 D^2 (MathWorld, "Oblate Spheroid", eq. 11). The engine took 1.084 pi R^2, the 1.084 D^2 rule with pi R^2 in place of D^2, so the head steel and head insulation were 21.5 % low (the true area is 27.3 % above the old one: the 21 % and 27 % of the two reviews are the same error, measured from different bases). The steel area is at the steel outer surface and the insulation area at the tank outer diameter, as before. Hemispherical heads (2 pi R^2) were right and do not move; the engine has no torispherical head. No design of the fixed set moves: every Design uses hemispherical heads. The Python API and the tank calibration move: the river LPG tank (run with 2:1 heads) has 37.4 t of steel against 36.2 t (34.4 t published, inside its band). Snapshot re-pinned: `crates/ovcd-core/tests/tanks.rs::an_ellipsoidal_head_is_half_as_long_and_uses_the_oblate_spheroid_area` (shell 105.55 to 108.52 t, insulation 43.36 to 44.72 t). No sourced test changed; one new sourced test, `crates/ovcd-core/tests/head_area.rs`.
- Design change (issue #313): the allowable stress of each tank steel is the IGC 4.23.3.1 limit, the lesser of Rm/A and Re/B, with cited Rm and Re. S690QL1, the fully pressurised LPG steel, moves from 285 MPa (Rm/2.7, an inland basis) to 256.7 MPa (Rm/3). 304L, 316L (113 MPa) and 9Ni (230 MPa) do not move. Fully pressurised LPG walls get about 10 % thicker (29.0 to 32.0 mm on a 110 x 11.4 m hull, 40.5 to 45.0 mm on 90 x 14 m), tank steel and lightship rise (+52 t and +69 t), and cargo falls a little. A new input, `tank_allowable_stress_basis`, keeps 285 MPa for a file saved before, so its results do not change; a stress above the IGC limit is a soft warning. The river LPG tank calibration wall is now outside its band (15.5 mm against 13.1 mm printed), recorded as an accepted miss: the paper designs to the inland basis. Sourced tests changed: `tank_wall_formula.rs` (the paper's 285 MPa is now typed; new hand calculation at 256.7 MPa) and `test_the_published_river_tank_gives_the_published_wall_by_the_formula`. The before/after table is under "Design changes" below.
- App and web app (issue #300): dropdowns draw their own arrow and look the same on Linux as on macOS and Windows. The 30° and 40° labels on the stability chart have a ground, so a curve does not cross them. The bundled fonts are woff2 (0.95 MB, was 2.56 MB), with no change to the glyphs.
- Design change (issue #374): the Type C tank wall takes the design liquid pressure on top of the design vapour pressure: Peq = Po + Pgd (IGC 4.13.2.4, 4.23.2.2), Pgd = a x Z x rho / 1.02e5 MPa (IGC 4.28.1.2), with Z the steel outer diameter and rho the largest cargo density at the design temperature. A new input, `tank_liquid_pressure`: `static` (a = 1, gravity only, the default, an estimate for inland and sheltered service: the maintainer's choice), `igc_4_28_2` (a = 1 + az, the IGC 4.28.2 guidance vertical acceleration for the North Atlantic, at the tank farthest from amidships) or `none` (the vapour pressure only, what the engine did before). On a 110 x 11.4 m hull the LNG wall goes from 9.5 to 10.5 mm (lightship +22 t), fully refrigerated propane 9.5 to 11.0 mm, fully pressurised propane 35.5 to 36.5 mm; cargo falls by under 0.1 %. A file saved before keeps `none` and its results. No sourced test changed; new sourced test `crates/ovcd-core/tests/liquid_pressure.rs`. The before/after table is under "Design changes" below.
- Design change (issue #375): the tank head type is an input, `tank_head_type` (`hemisphere`, `ellipsoidal_2to1`), with a Defaults Profile table by Cargo and carriage condition (the maintainer's choice): the LPG Cargos take 2:1 semi-ellipsoidal heads (estimates: the published river LPG tank has dished ends with a toroidal connection, a published 22,000 m3 LPG/NH3 carrier tank torispherical heads; 2:1 is the engine's nearest head) and LNG keeps hemispherical heads (estimate: the old value). The head type reaches the wall, the volume, the steel and the drawings (2:1 ends are drawn as half-ellipses, R/2 long), so the head-area fix of #314 now reaches Designs. Where stability does not govern, LPG cargo rises: fully refrigerated propane on a 110 x 11.4 m hull 2,850 to 2,992 t, fully pressurised propane on 90 x 14 m 2,260 to 2,450 t. Where it governs, cargo falls: fully pressurised propane on 110 x 11.4 m moves from a 9.65 m to an 8.64 m tank and from 2,165 t to 1,821 t, because the 2:1 heads put more cargo in a tank of the same length, the 9.65 m tank then fails laden stability, and the search takes the smaller one. LNG designs do not move. A file saved before keeps hemispherical heads and its results. No sourced test changed. The before/after table is under "Design changes" below.
- Format version 3 and the stern inputs (issue #347, spec 0007 stern 1): 18 inputs for the stern and propulsion of a self-propelled hull, in a new group "Stern and propulsion" (`stern_form`, `stern_run_length_m`, `stern_transom_height_m`, `tunnel_crown_height_m`, `propulsor_type`, `propulsor_count`, `propeller_diameter_m`, `power_source`, `installed_power_kw`, `design_speed_kn`, `installed_power_margin`, `bow_thruster`, `bow_thruster_power_kw`, `battery_energy_kwh`, `battery_unit_energy_kwh`, `wheelhouse_type`, `sightline_method`, `stern_block_mass_included`). Inputs only: the engine reads none of them yet; later spec 0007 tickets give them effect. A file of version 1 or 2 gets the values that reproduce today's stern block, with one warning per Option, and keeps its results; a new Option takes the Defaults Profile values (by Cargo phase: gas a transom stern, ducted azimuth thrusters and gas-fuelled gensets, dry bulk a tunnel stern, shafts in nozzles and diesel-mechanical), each `sourced` or `estimate` in the profile and the schema (`default_status`). `thruster_count` and `propulsive_efficiency` now apply only with an `unspecified` propulsor (`applies_when` in the schema). The one result that moves: a new Option's wheelhouse eye height is 1.65 m (ES-TRIN 7.02; was 1.50 m), so the sightline check of every new self-propelled Design reads 0.15 m higher (104 of 177 case designs, the sightline message only; no feasibility changes). Saving writes format version 3. The stern block API takes `power_source` as the new name of `propulsion`. No sourced test changed. The before/after table is under "Design changes" below.
- Design change (issue #348, spec 0007 stern 2): the stern block of a self-propelled hull has mass and centres, at the rates of spec 0007 (Hekkenberg 2013, Appendix B): ducted azimuth units 1.5 x D^3 t (D the thruster envelope / 1.35), batteries 6 kg/kWh, accommodation 0.17 t per m3 of unit, wheelhouse 8 t and its column 5 t, gas gensets (the published engine mass plus an alternator at 9 kg/kVA less the engine's 4.9 kg/kW), small items 1 kg/kW and piping and cabling 3 t + 2.5 kg/kW. Until the installed power is sized (#353) the per-kW items take a typed installed power, else the installed genset power, else none. The items enter the lightship and the KG of the gas and dry branches when `stern_block_mass_included` is true (a new Option), and the results show the breakdown (`stern_block_mass`); the stability limitation "the stern block's mass is not in the gas lightship" goes. On a 110 x 11.4 m hull today's battery-electric block weighs 107.4 t (three thrusters 32.1 t, one battery unit 30 t, two accommodation units 29.3 t, wheelhouse and column 13 t, piping 3 t): the lightship of every new self-propelled Design rises by about that much and its draught follows. One case changes feasibility: fully refrigerated propane on 110 x 11.4 m is now feasible with a 9.04 m tank (2,414 t), as the low block lowers the laden KG. A file saved before keeps the switch off and its results. No sourced test changed; new sourced test `crates/ovcd-core/tests/stern_block_mass.rs`. The before/after table is under "Design changes" below.
- Design change (issue #349, spec 0007 stern 3): trim for each loading condition. Every lightship item and the cargo get an LCG (the hull steel and the piping at the middle of the length, the tanks and the cargo at the middle of their zone, the outfitting in the stern zone, the stern block items at their zones). `hydrostatics::trim` gives the trim and the aft and forward draughts from the LCG, the LCB and the MTC, as the legacy `calculate_trim` does; positive trim is bow deeper. Each gas stability condition, and a dry bulk hull laden and light, gains `trim_m`, `draught_aft_m` and `draught_fwd_m`, only when the stern block mass is in the lightship (a new self-propelled Option). No other number moves. On a 110 x 11.4 m hull: LNG laden 0.79 m by the bow, light 0.53 m by the stern; bauxite on a 4.0 m depth laden 2.03 m by the bow. The hull is still the raked box with no Stern Form cut (#350), so the laden trims are by the bow. A file saved before gets no new field and keeps its results. No sourced test changed. The before/after table is under "Design changes" below.
- Design change (issue #350, spec 0007 stern 4): the Stern Form of a self-propelled hull has a shape. A new module, `stern_form`, gives in closed form the volume each form removes below a waterline and its moment, the waterplane cut, the extra wetted surface of the tunnels, the outlines for the drawings and the largest propeller D_max. Transom: the stern rake of the raked box, run 1.0 x depth up to the design draught (estimates). Pram: a parabolic bottom rise, run 1.6 x depth (estimate). Tunnel: a flat bottom with one tunnel per propulsor, a circular segment of radius D with its crown 0.10 D above the tip (estimate), tapering over the Heuser run (Rotteveel 2019 sec. 2.3.1), twin shafts 0.45 B apart (parallel) or 0.28 B (converging). D_max is 0.80 x the design draught under a tunnel (estimate) and 0.65 x at a transom or pram stern (sourced: MAN); under a tunnel it is also capped so the tunnels meet but do not overlap and stay inside the beam (the maintainer's decision on this issue; 2.58 m in place of 2.80 m on a 110 x 11.4 m hull at 3.5 m). A typed D is used as typed. The block coefficient default is now none, the rule: the raked box with its bow rake and Stern Form at the design draught over L x B x T, or 0.85 with no Stern Form. The trim takes the Stern Form's LCB, and the resistance its extra wetted surface. The results gain `geometry.stern_form`, `stern_run_length_m`, `stern_transom_height_m`, `propeller_diameter_m` and `propeller_d_max_m`, and `stern_rake_length_m` for a transom or pram stern, which the drawings read (finding G15); the drawing data gains the stern outlines. 106 of 177 case designs move, every new self-propelled one. On a 110 x 11.4 m hull: a gas hull (transom) takes Cb 0.927 (was 0.85); fully pressurised propane then carries 2,257 t (was 1,821 t) in a 9.64 m tank (was 8.64 m), which now passes stability; LNG keeps its cargo but fails light-condition stability (angle of max GZ 24 degrees, under 25), so no arrangement passes and the closest is shown; bauxite on a 4.0 m depth (tunnel) takes Cb 0.906 and carries 3,532 t (was 3,273 t), laden trim 0.77 m by the bow (was 2.03 m). In the case set two designs turn infeasible, both on light-condition stability: gas on 90 x 14 m and one tank liquid pressure sweep. A barge and a file saved before keep 0.85 and their results. No sourced test changed; new sourced test `crates/ovcd-core/tests/stern_form.rs`. The before/after table is under "Design changes" below.
- Propulsor model and calibration (issue #351, spec 0007 stern 5): a new module, `propulsor`, is the actuator disc of spec 0007 per unit: thrust, advance speed, thrust loading, the ideal efficiency of the open and the ducted disc (the propeller carries 0.75 of the thrust in a duct, an estimate), eta_D = kappa x eta_i x 0.98 x eta_H with eta_H = 1, delivered power per speed, the bollard pull kappa_b x (2 rho A)^(1/3) x P_D^(2/3), and the blade load against the Veth limits (400 kW/m2 open, 500 kW/m2 ducted). With kappa_b 0.77 the bollard pull is the Wartsila open-propeller estimate within 0.5 %. New calibration cases, `calibration/propulsion_cases.yaml`: 11 tugs and pushers with a published bollard pull and propeller or nozzle diameter, each with its source file and SHA-256, and 9 records that cannot run yet (no diameter printed, or a pod). The band `bollard_pull_t` (+-10/15/20 %) is in `bands.yaml`. Five in-sample tugs fit kappa_b: 0.951 for shafts in nozzles, 0.975 for ducted azimuth units; the other types take 0.77 (estimate). Every case is inside its band but one held-out shallow-draught pusher, CDS 4115 (+31 %), an accepted miss: its rudders and tunnel cut the nozzle thrust. The ASD 2312 pulls more than the ASD 2811 at the same power, as published, both within 4 %. Two new inputs, held only with a specified Propulsor type: `propulsor_efficiency_factor` (kappa, 0.80 for every type, an estimate until #353 fits it) and `bollard_pull_factor` (kappa_b, the fit), by Propulsor type in the Defaults Profile. The engine does not use the model yet (#353), so no result moves.
- Design change (issue #352, spec 0007 stern 6): the machinery space and its mass follow the Power Source and the Propulsor. A new module, `machinery`, lays out the stern block below deck for a specified Propulsor (Hekkenberg 2013 sec. 4.2.4 as the method): the aft peak with the steering gear (1.5 m, estimate), the drive room (an azimuth unit's room) or the shaft run (2 D, estimate), the engine room (A 1.0 m + engine + gearbox 1.2 m, or 2.8 m with a PTI motor, + C 0.8 m) for diesel-mechanical and battery hybrid, the diesel genset room (N + 1 sets), the hybrid's battery room (70 kWh per m3, estimate) and the gas genset and GVU rooms of a gas-fuelled block. The engine is the first of the maker table that covers the power per engine (Cat 3512C, Cat 3516C, Cummins QSK60, Everllence 12V/16V/20V 175D), below 955 kW the Cat 3512C scaled by (P / 955)^(1/3) (estimate). The stern block is the longest of the run below deck, the deck items and the stern run of the Stern Form. The mass items of spec 0007 replace the thrusters, small items and piping of #348 for a specified Propulsor: engines 4.9 kg/kW, gearboxes 2 kg/kW, diesel gensets 9 kg/kVA, switchboards and converters, electric motors 6 kg/kW, PTI motors 8 kg/kWe, ducted or open azimuth units 1.5 x D^3, Voith Schneider 22 kg/kW, pump jets by their formula, shaft lines 1.0 t/m, two rudders per shaft and the steering gear, the bow thruster 5.4 kg/kW (0.11 kW per m3 of L x B x T when none is typed), the battery room, small items and piping. The new Option's Power Source now takes effect: a gas hull is gas-fuelled, with no battery unit. Until the installed power is sized (#353), an Option with no typed installed power gets no engine room, with a warning. The default propeller diameter is capped at the largest unit of the maker range, 4.2 m for an azimuth unit (Schottel SRP), the maintainer's decision on this issue. Machinery checks: the engines fit the beam and fit under the deck. 106 of 177 case designs move, every new self-propelled one; an unspecified Propulsor and a file saved before keep today's stern block and their results. On 110 x 11.4 x 6 m, LNG: stern block 19.9 to 21.4 m, its mass 107 to 275 t (two 3.7 m ducted azimuth units, 152 t), cargo 2,193 to 2,147 t, and now feasible (the heavy low block lowers the KG). On 60 x 10 m, gas cargo doubles (259 to 529 t): the block loses its battery unit and shortens from 34.9 to 23.4 m. Bauxite on 110 x 11.4 x 4 m: stern block 19.9 to 24.8 m, set by the tunnel run; on 88 x 16.3 x 6 m 19.9 to 35.4 m and cargo 5,792 to 4,960 t. No sourced test changed; new sourced test `crates/ovcd-core/tests/machinery.rs`. The before/after table is under "Design changes" below.
- Design change (issue #353, spec 0007 stern 7): installed power, transmission and service speed. A new module, `powering`, takes the resistance of each environment through the Propulsor (#351) to the delivered power, the shaft power (shaft line 0.99, azimuth unit 0.95) and the power the engines, gensets or battery give (gearbox 0.97; the electric chain loss 15 % at 1 MW to 9.4 % at 5 MW on log power, Wartsila; battery drivetrain 0.92). A new self-propelled Option with a specified Propulsor sizes its Installed Power for the Design Speed (9.7 kn) x the margin (1.20), on the highest power over deep water and the design channel, at the design draught, and rounds it up to the engine table where engines drive; a typed Installed Power is used as typed. The sized power places the engines of #352 below deck. The results gain a `powering` block: the Installed Power, the bollard pull, and per environment the service speed (the highest speed where the power needed is at most P_B / margin, within today's squat and channel caps), the power there, the diesel fuel (195 g/kWh) and the battery energy per trip. A new input, `trip_length_km` (battery Power Sources, none by default): with a trip length the battery energy follows the energy per trip x 1.25 / 0.8, and the battery units or the hybrid's battery room follow the energy; the cost of a self-propelled gas Option takes the same battery energy and the Installed Power, not a tug's 620 kWh and 230 kW. Calibration: two inland tankers that print both their power and their design speed (CDS 110 and CDS 135 Tanker, 18 km/h) are installed power cases in `calibration/propulsion_cases.yaml`, band `installed_power_kw` (+-15/20/30 %); the CDS 110 fits the efficiency factor kappa of shafts in nozzles, 0.447 (it was 0.80, an estimate), and the held-out CDS 135 comes out at -13.9 %. The app shows the Installed Power, the bollard pull, the service speed in deep water and in the channel, and the battery energy. 106 of 177 case designs move, every new self-propelled one; an unspecified Propulsor and a file saved before get no block and keep their results. On 110 x 11.4 x 4 m, bauxite: 876 kW for 9.7 kn. On 110 x 11.4 x 6 m, LNG: 623 kW; its lighter electrical plant (sized on 623 kW, not on the gensets) raises the laden KG, so the search takes a 9.32 m tank (was 10.32 m) and cargo falls from 2,147 to 1,742 t. No sourced test changed; new sourced test `crates/ovcd-core/tests/powering.rs`. The before/after table is under "Design changes" below.
- Engine fix (issue #414): the LCB of the raked box's stern rake was mirrored. The rake was integrated from x = 0 forward, although its deep end is at its forward end and it rises aft. `HullGeometry::LCB` now takes it from its forward end, and a prism-and-wedge hand case checks it (`crates/ovcd-core/tests/stern_rake_lcb.rs`). No Design reaches this branch: every hull on the `.vdesign` path has no stern rake (the Stern Forms of #350 have their own LCB), so no result moves. In the Python API, `HullGeometry.LCB` of a hull with a stern rake moves (the `hull.methods` answer of the 0.1.0 oracle).
- Design change (issue #354, spec 0007 stern 8): the wheelhouse sightline as a Blind Distance. A new module, `wheelhouse`, works the view ahead as ES-TRIN 7.02(2) states the rule: the ray from the eye over each obstruction forward of it (the deck units, the cargo or tank top at the forward end of the cargo zone, the deck at the bow) meets the waterline, trimmed where the trim is known (#349); the Blind Distance is the farthest such point ahead of the bow (on an even keel, the similar triangles of research note sec. 9.2). The lift needed is the smallest that keeps the Blind Distance within 250 m in the light condition (ES-TRIN 7.02(2): unladen). A new Option (`sightline_method: blind_distance`) lifts its wheelhouse that far, up to its maximum lift; a fixed wheelhouse (`wheelhouse_type: fixed`) does not lift. Its check keeps the name "wheelhouse sees over cargo", so the blocking Rule of #277 keeps the fit (and the design grid and `smallest_viable_loa`) to arrangements that meet 250 m (the maintainer's decision on #264). The results gain a `sightline` block (the Blind Distance light and laden, the lift needed and used, the raised eye and floor), and the navigating air draft carries the raised wheelhouse. The margin method and every file saved before are unchanged. 109 of 182 case designs move, every new self-propelled one. Many gas designs lose cargo: the light draught is shallow, so a tall tank needs more than the 6 m column to keep 250 m, and the fit takes a lower tank. On 110 x 11.4 x 6 m, LNG 1,742 to 1,376 t (tank 9.32 to 8.32 m), fully pressurised propane 2,213 to 1,403 t (9.64 to 7.64 m); on 90 x 14 x 7.7 m, fully refrigerated propane 2,670 to 1,829 t. Two wide-hull sweeps (110 x 24 m) turn infeasible. No sourced test changed; new sourced test `crates/ovcd-core/tests/wheelhouse.rs`. The before/after table is under "Design changes" below.
- Tug inputs (issue #357, spec 0007 tug 1): every barge Formation has a tug as inputs, in a new group "Tug". Two new Formation kinds, `atb` (one barge with a Notch and its ATB tug) and `towed_barge` (barges on a hawser), so the ATB and towed-barge Vessel Classes can be picked; until the Formation powering (#359) they compute as the barge alone. The inputs: `tug_included` (true for a new Option), `tug_preset`, the tug's length, beam and draught (none: the sizing rules of #359), its stern and propulsion inputs prefixed `tug_` (by Formation kind: a pusher a tunnel stern and shafts in nozzles, an ATB tug and a towing tug a transom and ducted azimuth units; diesel-mechanical), `formation_resistance_allowance` (ATB 1.05 from Yanakiev 2025 Table 3, others 1.00, estimates) and the Notch of an ATB barge. 18 Reference Vessel pushers, tugs and ATB tugs of the research note are tug presets (`ovcd_core::tug_presets`), with their power, size, propulsor and source; picking one fills the tug inputs marked `reference`, a new source marker. A file saved before reads `tug_included: false` and keeps its results; the fixtures were refilled with `ovcd fill`. Inputs only: no result moves.
- Hull Form inputs (issue #446, spec 0008 Vessel Model 4): format version 3 gains the hull block, in a new group "Hull Form". `hull_form` picks the Hull Form (`box`, `raked_box`, `v_bottom`, `chine`, `shipd`, `offsets`); its parameters are the bow rake length and rise, the bilge radius, the sheer aft and forward, the camber, the deadrise, the keel half-width, the chine half-breadth and height, `shipd_parameters` (an object of named numbers) and `hull_offsets` (a table of points). Each applies only to the Hull Forms that use it, and the schema gives the shape of the two object-valued inputs. Every Defaults Profile value is an estimate with its basis; `shipd_parameters` is none until the ShipD ticket (#452) brings the dataset rows. A file saved before gets `raked_box`, its own bow rake, a square bilge, no sheer and no camber, with one warning per Option, and keeps its results. A Hull Form other than `raked_box` is refused with "not built yet" until its generator ticket. The app shows the Hull Form group. Inputs only: no result moves.

## 0.2.3 (2026-10-16)

Highlights, since 0.2.2:

- The web app. OVCD now also runs in the browser, at `/ovcd/app`, with no install. The engine is compiled to WebAssembly and runs fully in the page. Its results hashes equal the native ones.
- Gas tanks follow the IGC Code only. One rule set, `IGC_2G`, sets the side clearance per tank. The inland type-G checks are gone.
- A new calculations table lists each rule check with its working.
- A capital budget is worked out from 14 cost rates, which are now inputs.
- 38 more design values are inputs, for the dry-bulk hold, the hull ends, the gas tank arrangement, the waterway and the aft block (thrusters, battery and accommodation units).
- The search for the best gas arrangement now returns a design that meets every check, stability included.
- A gas-fuelled self-propelled stern, with gas gensets and the accommodation beside the wheelhouse.
- The general arrangement drawings show much more of the hull and tanks, and their labels and leaders are easier to read.
- The Views tabs fit to the panel, zoom and pan, and the side panels can be hidden.
- An evaluation harness tests the checks against a corpus, and the calibration now has held-out cases.
- The app has a new look: style guide, tokens, fonts, icon, splash, app bar and tabs, input and output panels, charts and the drawing canvas. It has light and dark themes and follows the system setting by default.

Notes:

- 17 aft block values are now inputs, in a new "Aft block" group (issue #4, fourth slice), for a self-propelled Formation only: `thruster_count` (3, the most the beam takes), `thruster_envelope_m` (2.6 m), `thruster_clearance_m` (0.6 m), `thruster_room_length_m` (3.5 m), `battery_unit_count` and `accommodation_unit_count` (default by Cargo phase: gas 1 and 2, dry bulk 2 and 1), `unit_height_m` (2.896 m, a high-cube 40 ft unit), `unit_side_gap_m` (0.9 m), `unit_row_gap_m` (0.8 m), `unit_foundation_m` (0.3 m), `wheelhouse_length_m` (3.6 m), `wheelhouse_width_m` (6.4 m), `wheelhouse_height_m` (3.4 m), `wheelhouse_gap_m` (0.3 m), `wheelhouse_eye_height_m` (1.5 m), `sightline_margin_m` (0.5 m) and `wheelhouse_max_lift_m` (6 m). Each default is the value the engine used before. A self-propelled file that lacks them opens with the same values, marked `default`, with one warning; a pushed file has none of them. The gas search carries the values to every candidate. The ISO container length and width, the genset data and the gas-fuelled stern allowances stay in the engine (propulsion is not yet an input). Not a design change: no calculation result moves. The evaluation entry point `fit` accepts the new values under the core's names.
- Design change (issue #264): `fit` returns the arrangement with the most cargo among those that meet every check, stability included (IS Code 2008 Part A 2.2, each loading condition). Before, it ranked by cargo and ran stability afterwards, so it could return a design that failed it. If no arrangement passes, `feasible` is false, the closest candidate (fewest failed checks, then most cargo) comes back, and `failed_checks` lists what it fails. The before/after table is under "Design changes" below.
  - The check list of the search is one place, `gas_arrangement.rs` ("THE CHECKS THE SEARCH USES"; the rules engine, #176, will replace it): the capacity, journey and gas-separation checks the engine already ran, tank length over diameter, the air draft limit (new `FitOptions::air_draft_limit_m`, passed from `air_draft_limit_m`), freeboard at the carried draught (new `required_freeboard_m`, passed from `freeboard_min_m`), and stability. Cheap checks run first; stability runs only for the candidates that pass them, from the most cargo down. A check of warning severity (the wheelhouse sightline, for one) is advisory and does not gate, as before.
  - `failed_checks` lists failed error checks only (it also listed failed warnings). `smallest_viable_loa` asks for a length with a passing arrangement and scans up from `lo` in 2 m steps before halving to 0.1 m, because viability is not monotone in length. The design sweep (`design_grid`) does not search arrangements (one fixed arrangement per cell) and is unchanged. `ovcd run`: the "Feasible arrangement" check now says no arrangement passes and names the failed checks of the closest one.
  - Tests re-pinned to what the code prints now (no tolerance loosened; old values in the history). Rust: `the_cn_ii_benchmark_is_reproduced` (2,832.6643735601965 t, binding "volume"), `the_smallest_viable_loa_is_found_to_a_tenth_of_a_metre` (39.9 m), `a_hull_too_short_for_a_tank_is_reported_infeasible_not_raised` (2 failed checks), `json_results_are_what_simulate_answers_for_a_self_propelled_gas_hull` (cargo 2,832.6643735601965 t, lightship 1,893.6869533634328 t, governs "tank volume"), the stored results hashes of the two gas fixtures. Python: `test_cn_ii_benchmark_is_reproduced`, the two regression snapshots `(90, 12.9)` (12 m cap) and `(90, 14.8)` (16 m cap), the quickstart example (README). Tests changed in meaning, not re-pinned: `the_default_cap_lets_a_tank_pass_the_old_12_m`, `max_tank_od_m_reaches_the_arrangement_search`, the failed-checks note test (now a hull where nothing passes), the section drawing test (also draws a 6 m deep hull), `test_tender_gas_barge_shows_failed_stability_checks` and the two stability tests that need a failing design (now a 60 x 10 x 6 m hull). No sourced test changed.
- Design change (issue #237): one gas rule set, `IGC_2G`, the per-tank distance d(Vc) of IGC Code 2.4.1.1. The stepped reading (d from the total tank volume: 0.8 m up to 1,000 m3, 1.0 m up to 5,000 m3, 2.0 m above) is removed: it is not in the IGC or IGF text. The text was checked against the Code as adopted by MSC.370(93) and every amendment in force; none changes 2.4. The before/after table is under "Design changes" below.
  - The rule. d is read per individual tank: up to 1,000 m3 0.8 m; 1,000 to 5,000 m3 0.75 + Vc x 0.2 / 4,000 m; 5,000 to 30,000 m3 0.8 + Vc / 25,000 m; 30,000 m3 and over 2 m. The datum is 2.4.2: d runs "plate to plate, from the moulded line to the moulded line, excluding insulation", so the clear gap from the outer face of the insulation is d less the insulation thickness (as `IGC_2G_EXACT` already did). Every gas search now takes the per-tank loop.
  - The dome counts in Vc (2.4.1.1: "100 % of the gross design volume of the individual cargo tank at 20 C, including domes and appendages"). New input `tank_dome_diameter_m` in the Gas tanks group, 2.0 m by default: a nominal cylindrical dome as wide as it is high; there is no published source for the size yet, and the maintainer is to confirm it. The dome volume, pi/4 x diameter^2 x dome height per tank, goes into Vc only, not into the cargo volume, the fill ratio, the weights or `containment_inner_volume_m3`. Appendages (nozzles, manways and the like) are not modelled: no volume is added for them. At 2 m by 2 m the dome adds 6.3 m3 per tank, which moves d by 0.3 mm.
  - Names. `IGC_2G_EXACT` is no longer offered; the Defaults Profile ruleset default is `IGC_2G` (fill ratio 0.98). A file of any format version that names `IGC_2G_EXACT` opens as `IGC_2G` with the warning "IGC_2G_EXACT is now IGC_2G: the same per-tank rule of IGC 2.4.1.1". A version 1 file that names `IGC_2G` meant the stepped reading: it opens as `IGC_2G` with a warning that the per-tank rule applies now and results may change. (A version 2 file gets no such warning: version 2 is unreleased and this build wrote it.) The version 1 `ADN_G` mapping to `IGC_2G` still works. A file that lacks `tank_dome_diameter_m` gets 2.0 m, marked `default`, with a warning that results may change, because the engine had no dome in Vc before. ADR 0007 is updated.
  - Python, known changes from 0.1.0: removed names `distance_d_vc` (`core.protective_location`, and the copies `core.barge_capacity` and `core.gas_arrangement` imported) and the enum member `VesselType.IGC_2G_EXACT`; `RULESETS` is `("IGC_2G",)`. `check_protective_location` reads the volume of one tank (its argument keeps the name `total_tank_volume`). `required_side_clearance` ignores `total_m3` and takes the per-tank volume. `BargeCapacityInputs` has the new field `dome_diameter` (2.0 m). The scenarios of `tests/data/api_ce96e66.json` that hold a gas stability result, the side clearance rule or the protective location are listed as known differences in `tests/test_api_oracle.py`.
  - Stability. A design that carries more because it has less side clearance can be less stable. In the fixed design set, `sweep gas passes all checks IGC_2G 110x11.4` and `sweep gas tank longer than 7 diameters IGC_2G 200x12` now fail the laden stability check. The CN II hull (90 x 14.8 m, propane, 4.4 m draught) with the default 16 m tank cap carries 2,943 t in one 13.7 m tank and fails the laden angle of maximum GZ (21 degrees, limit 25); the search does not gate on stability. The arrangement search itself is unchanged.
  - Tests re-pinned to what the engine prints now (never by hand, no tolerance loosened; the old values are in the history). Rust: `the_cn_ii_benchmark_is_reproduced` (2,943.4407266060916 t, binding "draft"), `the_smallest_viable_loa_is_found_to_a_tenth_of_a_metre` (36.1 m), `the_quickstart_propane_barge_matches_python`, `json_results_are_what_simulate_answers_for_a_self_propelled_gas_hull`, the stored results hashes of the two gas fixtures. Python: the CN II and 16 m cap snapshots, the gas stability values of `tests/test_api_passed_objects.py` and `tests/test_api_reused_inputs.py`, `tests/test_api_ints_numpy.py`, `tests/test_simulate.py`, `tests/test_api_small_changes.py` and the quickstart example (README). The gas fixture `gas_igc_2g_exact.vdesign` keeps its name and now names `IGC_2G`. New tests: the d(Vc) boundaries at 1,000, 5,000 and 30,000 m3 and either side (sourced, IGC Code 2.4.1.1), the 2.4.2 datum, the dome in Vc, and the opening of files that name the old rule sets.
- Design change (issue #215): the two inland "type G" checks are removed. Gas tanks are sized under IGC only (#175), and these floors came from the inland ADN rules. The before/after table is under "Design changes" below. ADN may return later as a selectable rule set, not as fixed checks (#176).
  - Removed checks: `side_clearance_type_g_floor` (side clearance at least 0.80 m) and `double_bottom_type_g_floor` (double bottom at least 0.60 m). A gas result lists two checks fewer. A design that failed only these checks now passes its feasibility, and the arrangement search can pick an arrangement it used to reject (for example 120 x 18 m, LNG, `IGC_2G_EXACT`: two 8 m tanks abreast, 2,922 t, where it picked one 11 m tank, 2,813 t). The IGC side clearance d(Vc) is not changed here (issue #237).
  - Python, known changes from 0.1.0: removed names `SIDE_MIN_TYPE_G_M` and `DOUBLE_BOTTOM_MIN_TYPE_G_M` (`core.gas_separation`). The inputs `side_clearance_m` and `double_bottom_m` of `GasSeparationInputs` stay, so older code still runs, but no check reads them. The scenarios of `tests/data/api_ce96e66.json` that hold a gas check list or fit are listed as known differences in `tests/test_api_oracle.py`.
  - The second run of the gas separation in `barge_capacity.compute` is removed. It existed only to pass the as-designed clearances to the type-G checks; the separation lengths, checks and warnings do not depend on them, so no other output changes.
  - Tests: the stored results hashes of the two gas fixtures (`gas_igc_2g_exact`, `gas_igc_2g_self_propelled`) are re-pinned to the values the engine prints now, and 120 x 18 m LNG (`IGC_2G_EXACT`) is pinned at 2,922 t (two 8 m tanks) again, the value of 0.1.0. The failed-check note test of the self-propelled LNG case now needs 3 failed checks, not 6 (two of the six were the removed floors).
- The 14 cost rates of the capital budget are now inputs, in a new "Cost rates" group, and each Option has a capital budget (issue #233). The inputs are `hull_steel_rate`, `tank_shell_rate`, `tank_supports_rate`, `insulation_rate`, `piping_rate`, `outfitting_rate`, `cargo_system_lump`, `paint_anodes_misc`, `battery_rate_per_kwh`, `propulsion_rate_per_kw`, `wheelhouse_accom_lump`, `tug_outfitting_lump`, `yard_margin_fraction` and `delivery_lump`. Each default is the value in `examples/barge_cost_rates.example.yaml` (illustrative rates, not market quotes: the group says "Example rates — replace with yours"; a test keeps the two equal). The currency stays that of the example file. `ovcd run` runs the core's `barge_cost` for each gas Option and puts the budget in a new `cost` results key, with the masses it used in `cost_masses` (a gas barge takes its masses from its weight breakdown; the tug masses keep the core's defaults). The core models a gas barge, so a Cargo that is not gas has `cost` and `cost_masses` null, and the app says the budget is work in development. Both keys are left out of the results hash, as `drawing` and `stability_marks` are. The rates do not reach `simulate`. A file that lacks the rates opens with the example values, marked `default`, with a warning. Not a design change: no calculation result moves.
- Two environment values are now inputs, in the Waterway Limits group (issue #4, sixth slice): `water_density_t_per_m3` (1.0 t/m3, fresh water; sea water is about 1.025) and `squat_safety_margin_m` (0.15 m). The water density was held in four places (the `simulate` constant, the capacity inputs, the stability default and the journey de-rating); on the `ovcd run` path all four, and the resistance curves, now read the one input, so a changed value moves the draught, the stability and the speed curves together. A file that lacks them opens with the old values, marked `default`, with a warning. Not a design change: no calculation result moves. The utilisation floor (advisory, 0.5) is not an input yet: it only sets a warning check that no `ovcd run` result shows.
- Six gas tank arrangement values are now inputs, in the Gas tanks group (issue #4, third slice): `tanks_in_line` (2), `tank_support_height_m` (0.5 m), `tank_dome_height_m` (2.0 m), `wing_tank_gap_m` (0.6 m), `wing_tank_height_ratio` (0.66) and `tank_wall_thickness_mm` (25 mm). Each default is the value the engine used before. A gas file that lacks them opens with the same values, marked `default`, with a warning. A different `tanks_in_line` changes the tanks along the hull for every candidate: fewer tanks are longer and may break the length over diameter limit of 7, more tanks are shorter and may leave no room for their heads (the hull is then infeasible). The drawing follows each input through the results. Not a design change: no calculation result moves. The evaluation entry points `barge_capacity` and `gas_arrangement` accept the new fields (and `bow_rake_to_depth_ratio` from the second slice).
- Three hull end values are now inputs (issue #4, second slice): `bow_rake_length_to_depth_ratio` (1.6, the bow rake as a multiple of the moulded depth, every hull), `pushed_stern_void_m` (3.0 m, the aft void of a pushed barge or convoy) and `bulk_end_bulkhead_m` (0.5 m, the end bulkhead allowance at each end of a dry-bulk hold). Each default is the value the engine used before. An input can now apply to some Formations only: `ovcd schema` gives `applies_to_formation` for every input, and the app shows the stern void for a pushed Formation only. A file that lacks them opens with the same values, marked `default`, with a warning. Also: in the app and the Design session, an input that a reset, a new Option or a changed Cargo Containment or Formation brings back takes the Defaults Profile value (slice 1 gave it the fixed value of an old file, so an edited profile entry for a dry-bulk hold input was ignored there). Not a design change: no calculation result moves.
- Ten dry-bulk hold values are now inputs, in a new "Dry-bulk hold" group (issue #4, first slice): `hold_wing_void_width_m` (1.0 m), `hold_double_bottom_m` (1.2 m), `hatch_coaming_height_m` (1.0 m) and `hold_fill_ratio` (0.95) for box and sloped hopper holds, and `hopper_slope_h_per_v` (1.0), `n_holds` (3) and the four plate thicknesses `inner_bottom_plate_mm` (14), `hopper_plate_mm` (14), `hold_bulkhead_plate_mm` (11) and `hatch_coaming_plate_mm` (10) for the sloped hopper hold. Each default is the value the engine used before, with a basis in the Defaults Profile, `ovcd schema` and the app. A file that lacks them (version 1, or a version 2 file from a test build) opens with those same values marked `default` and a warning, and an older Defaults Profile copy takes the built-in entries. Not a design change: no calculation result moves.
- Fix: `vessel_designer.calibration` imports from an installed wheel (issue #217). Importing it reads no file: the bands are read from `CAL` when first used, and the new environment variable `OVCD_CALIBRATION_DIR` sets `CAL` (default: the checkout's `calibration/`, as before). The release gate's wheel check runs the held-out calibration tests and the public API snapshot test again. No public name changes and no calculation result changes.
- Default moulded depth (issue #120). Moulded depth is keel to main deck at the side. It is no longer a required input: left out, it is the beam times a depth-to-beam ratio by Cargo, a rule in the Defaults Profile (`depth_to_beam_ratio`: dry bulk and container 0.33, liquid 0.30, gas 0.55), rounded to the millimetre, stored as used and marked `default`. A class-defined Option (issue #94) picks it up like any other. A depth on its default follows a change of beam or Cargo; a typed depth is never changed.
  - Which Cargo is in which group: a dry-bulk Cargo (`bauxite`) is dry bulk, and every liquefied-gas Cargo (`LNG`, `LNG_ethane`, `LPG_propane`, `LPG_butane`, `LPG_mix`) is gas. Container shares the dry-bulk ratio. The liquid group has a ratio in the profile but no Cargo in it yet.
  - The rule and its basis are in `ovcd schema` (`moulded_depth_m.default_rule`) and on hover over Moulded depth in the app. The profile's basis text "the catalogue holds no depths" is replaced. `catalogue/depth_rule.md` is generated by `tools/gen_depth_rule.py` (`--check`, tested in the fast gate) and lists every Reference Vessel with a published depth with the rule's value beside it.
  - New soft warning: length over depth above about 25 (`length_to_depth_ratio` in the profile). Note that a default depth gives length over depth above 25 for a hull whose length is more than 8.25 times its beam.
  - Moulded depth moves from the Required group to Hull and containment. `ovcd validate` of a file that leaves it out now says it is not stored (like any default) instead of "required for now"; a null depth is "must be a number". `ovcd new` still writes an example typed depth, and `ovcd new --class` leaves it to the rule. No calculation result changes for a design that types its depth; `.vdesign` stays at version 2.
- Vessel Class (issue #94): an Option is defined by typed dimensions or by a standard Vessel Class.
  - New inputs `vessel_scheme` (the Class Scheme) and `vessel_class`, held only by an Option defined by a class. **Length and beam decide the class**: the vessel sits in the smallest class of the scheme (and Formation kind) whose length and beam maxima hold it, moves up or down as they change, and past the largest class of the scheme there is a warning, "beyond the largest <scheme> class". The scheme never changes by itself. Motor and convoy classes are separate ladders; the `CEMT` `-W` and `-E` classes share one.
  - Picking a class sets length and beam to its maxima and the Formation (a convoy class also its abreast and in-line counts), and fills the draught limit (top of the class draught range) and the air-draft limit (bottom of its air-draft range, the lowest bridge clearance), unless a limit was typed; a typed limit above the class's is a warning. A class that gives no value fills nothing. Moulded depth stays typed. These inputs carry the new source marker `class` in the file and the left panel. The class's reference deadweight is shown beside the computed cargo and is never an input. The `.vdesign` format stays at version 2 (ADR 0007); version 1 files open unchanged. No calculation result changes for a given set of dimensions.
  - The same in the app (left panel: "Typed dimensions" or "Standard class"), `ovcd new --class <id>`, `ovcd fill` (a class named in a hand-written file gives the dimensions it leaves out), the Design session and `ovcd schema`.
  - One catalogue: `catalogue/vessel_classes.yaml` is the only source of the classes. The core's list is generated from it by `tools/gen_vessel_classes.py` (`--check`; a test in the fast gate fails on drift), and the Python `VESSEL_STANDARDS` is read from the core. Not every class can define a vessel: one with no length or beam, or a towed barge, ATB, pusher, tug or towboat (no Formation kind), is not offered. Cargo does not filter the list; `cargo_modes` stay catalogue data.
  - Python `vessel_standards`, known changes from 0.1.0: the list is the catalogue's 292 classes, with the catalogue's ids (`CEMT-Va`, `CN-II-MOTOR`). The 12 old ids (`CEMT_Va`, `CN_II_motor`, `CEMT_VIa_motor_NL2011`, ...) still work in `get_standard` (the NL2011 class is `RWS-M12`) but are not keys of `VESSEL_STANDARDS`. `standards_for` returns every class for either cargo mode (it still rejects other modes), because Cargo is not a class property. The catalogue's figures replace the hand-typed ones: CEMT Va draught is 2.5 to 2.8 m (was 2.5 to 4.5), the NL2011 class is 135 m and 5601 t (was 110 to 135 m and 6000 t) with no bridge clearance (the 7.0 m had no source), `CN_II_motor` has no moulded depth (the 6.5 m had no source), and `family`, `class_name`, `source`, `notes` and `cargo_modes` are the catalogue's. `loa_m`, `beam_m`, `draught_m` and `dwt_t` can be `None` when a class gives no figure, `beam_m` is the largest beam, `min_bridge_clearance_m` is the bottom of the air-draft range, and `VesselStandard` has four new fields (`air_draft_m`, `region`, `waters`, `confidence`). The `vessel_standards` oracle scenario is a known difference.
- Calibration Bands (issue #119): `calibration/bands.yaml` gives each figure a band per confidence (lightship ±15 / 20 / 30 %, deadweight ±7.5 / 10 / 15 % at high / medium / low). `calibration/results.md` shows each calibrated result against its band and marks cases outside it, and says the errors are in-sample. `python -m vessel_designer.calibration --check` prints a `::warning` annotation per case outside its band; the `test` CI job runs it (about a second). A band miss is a warning only and never fails the build; a crash fails. No calculation result changes.
- Addition (issue #180): a gas-fuelled self-propelled stern. The default stays battery-electric, and its results do not change.
  - New input `propulsion` on `AftArrangementInputs` and `BargeCapacityInputs`: `battery_electric` (default, as 0.1.0) or `gas_fuelled`. Any other value is a `ValueError`. `BargeCapacityInputs.propulsion` sets the default stern block when `aft` is not given; a given `aft` must agree.
  - Gas-fuelled: no battery units. Gas gensets in an engine room below deck burn the cargo boil-off, with a gas valve unit (GVU) room forward of it. The accommodation units stand beside the wheelhouse when the beam takes them (check `accom_beside_wheelhouse`, a warning; else they go in a row aft of the cab). The block is as long as the longer of the deck items and the rooms below. New checks `gensets_fit_beam`, `gensets_fit_under_deck` (warning) and `gensets_carry_load_with_one_in_reserve`.
  - Genset catalogue `aft_arrangement.GAS_GENSETS` (Rust and Python): eight Weichai WH20/WH25 sets, 900 to 2200 kWe (the source lists DF as a fuel option of the engine family; it does not mark these sets as dual-fuel and gives no gas consumption), from Weichai Power, "Weichai Medium Speed Marine Engine" (April 2023), slides 12, 15, 30 and 31. Input `electrical_load_kwe` selects the set and count: the least installed power with one set in reserve, 2 to 6 sets, fewer sets on a tie. The alternator and base-frame allowances and the room clearances are ESTIMATES and the result says so.
  - New inputs `electrical_load_kwe`, `n_gensets`, `genset_model`, `genset_kwe`, `genset_length_m`, `genset_width_m`, `genset_height_m`, `genset_engine_mass_t`, `genset_clear_m`, `engine_room_end_clear_m`, `gvu_room_length_m`. New result fields `propulsion`, `container_layout`, `container_units`, `engine_room_x0_m`, `engine_room_x1_m`, `gvu_room_x0_m`, `gvu_room_x1_m`, `n_gensets`, `genset_model`, `genset_engine_model`, `genset_kwe`, `installed_kwe`, `genset_offsets_m`, `genset_x0_m`, `genset_length_m`, `genset_width_m`, `genset_height_m`, `genset_engine_mass_t`, `below_deck_length_m`, `deck_length_m`.
  - Python, known change from 0.1.0: `AftArrangementInputs.n_battery_units` is `Optional[int]`, default `None`, which means the propulsion's own default (1 battery-electric, 0 gas-fuelled). A given int is used as before.
  - Tests: the API oracle drops only these added keys before it compares, so every 0.1.0 key and value is still checked; `tests/data/public_api.json` lists the new names.
- Design change (issue #175): gas tanks follow IGC rules only. The before/after table is under "Design changes" below.
  - The `ADN_G` ruleset is removed: its per-tank volume cap, the tanks-along search, the wide-tank (0.70 B) check, the ADN stability criteria set and the ADN vessel type. The remaining rulesets are `IGC_2G` and `IGC_2G_EXACT`. The input `adn_tank_cap_m3` is removed.
  - New input `max_tank_od_m`, the cap on a tank's outer diameter, 16 m by default (it was the fixed constant `MAX_TANK_OD_M`, 12 m). It applies under both rulesets and is shown with its basis in `ovcd schema` and the app.
  - Length over diameter is at most 7 for every pressure tank under both rulesets (it was only under `ADN_G`). A candidate over it fails the check `tank_length_over_diameter`, so a hull with no compliant arrangement is reported infeasible. The check is listed in a `simulate` result only when it fails.
  - The 28 m tank-length cap of `design_grid` is removed. Every grid cell has two tanks along the hull, a cell is infeasible when its tank is longer than 7 diameters, and a cell's `tank_length_m` and `slenderness` are the engine's own figures (they were worked out from the hull length).
  - `.vdesign` `format_version` is 2 (ADR 0007). Version 1 files still open. A file that names `ADN_G` is read as `IGC_2G`, its `adn_tank_cap_m3` is dropped, and a gas Option with no `max_tank_od_m` gets the Defaults Profile value (16 m), marked `default` (version 1 used a fixed 12 m cap, so results may change). Each change is a warning, in `ovcd validate`, `ovcd fill`, `ovcd run`, the Design session and the app. Saving writes version 2.
  - Python, known changes from 0.1.0: removed names `MAX_TANK_OD_M` (now `barge_capacity.DEFAULT_MAX_TANK_OD_M`, 16.0), `MAX_TANK_LENGTH_M`, `n_tanks_for_length`, `ADN_G_MAX_L_OVER_D`, `ADN_G_TANK_CAP_9_3_4_M3`, `ADN_G_WIDE_TANK_FRACTION`, `ADN_LONGITUDINAL_GAP_M`, `ADN_G_BOTTOM_M`, `ADN_G_DOUBLE_BOTTOM_M`, `ADN_G_DOUBLE_HULL_M`, `ADN_G_INSPECTION_GAP_M`, `ADN_G_SADDLE_M`, `ADN_G_SIDE_M`, `ADN_G_TANK_CAP_M3`, and the field `DesignGrid.max_tank_length_m` (`max_tank_length_m`). `VesselType` has no `ADN_G`. `RULESETS` has two entries. `gas_arrangement.fit` has no `adn_tank_cap_m3`, and its `max_tank_od_m` defaults to 16.0. `BargeCapacityInputs` has a new last field `max_tank_od_m` (16.0), and `tanks_wide_for_beam` defaults `max_od_m` to 16.0. `criteria_set_for` gives `IS_CODE_2008` for every ruleset, and `assess` refuses `ADN_9_3_1_14_2`.
  - Tests: cases of 0.1.0 that depend on the tank cap now set `max_tank_od_m=12.0` (same numbers as before); `tests/data/api_ce96e66.json` was regenerated by `tests/data/make_api_ce96e66.py` from the frozen Python, and only the scenarios that used ADN or the tank-length cap changed. The `design_grid` scenario is a known difference.
- Fix: the release gate's wheel job skips the tests that read files it does not copy (the label guard, and two single tests that read `src/` and `CHANGELOG.md`), so the first `latest` build can publish (#171). No calculation result changes.
- Installers are built and published only on a version bump (a merge to `main` that changes the version publishes `v<version>`) or a pushed `test-<name>` tag (a test pre-release). Other merges publish nothing. The rolling `latest` build from #169 was reversed before it published (#173). No calculation result changes.
- Names importable in 0.1.0 are importable again (issue #143). Old modules re-exported names they imported, and scripts used them: `simulate.RULESETS`, `DEFAULT_DEPTHS_M`, `CARGO_DATABASE`, `gas_fit`, `capacity`, `BargeCapacityInputs`, `assess_stability`, `criteria_set_for`, `resistance` and the resistance input classes; `hydrostatics.free_surface_moment_cylindrical`; in `gas_arrangement` `ADN_G_MAX_L_OVER_D`, `ADN_G_WIDE_TANK_FRACTION`, `derate`, `capacity`, `JourneyDeratingInputs`, `all_ok` and the protective-location functions; in `barge_capacity` `HullGeometry`, `get_cargo`, `find_equilibrium_draft`, `calculate_tank_arrangement`, `calculate_weights`, `distance_d_vc`, `d_vc_exact`, `compute_required_clearances`, `compute_aft_arrangement` and `compute_gas_separation`; `design_grid.BargeCapacityInputs`, `electric_energy.R`, `ga_adapter.TankResult`, `journey_derating.HullGeometry`. Not kept (they came from the standard library or numpy, and the modules no longer need them): `math`, `np`, `replace`, `asdict`, `dataclass`, `field`, `Optional` and `Tuple` where a module no longer imports them.
- Known change from 0.1.0: the type hint of a result's list field (`checks`, `warnings`, `zones`, `gz`, ...) is `List[...]` where 0.1.0 said plain `list`. The bridge reads the item type to build the result objects. The values are lists as before (issue #143).
- Fix: `vessel_standards.validate_catalogue` checks any catalogue it is given again, as 0.1.0 did, including one without the built-in standards (it raised `NotImplementedError`).
- Fix: a capacity result no longer depends on the inputs object it came from, so editing or reusing that object after `barge_capacity.compute` no longer changes `journey_derating`, `gas_stability.assess` or `ga_adapter.is_gas` (issue #125). No calculation result changes.
- Fix: whole numbers (`90` for `90.0`) and numpy numbers are accepted again wherever a float is taken, on every public path (`HullGeometry` methods, `JourneyDeratingInputs` and the dataclass inputs). A whole float, a numpy integer or a `bool` is accepted for an int field such as `n_holds` (issue #127). No calculation result changes.
- Fix: functions use the object they are given again, as 0.1.0 did. `hydrostatics.calculate_stability` and `calculate_trim` use the hull, tanks and weights passed in; `weights.calculate_weights` uses the hull and tanks; `ga_adapter.to_ga`, `journey_derating.compute` and `gas_stability.assess` use the capacity result passed in. A result rebuilt with `dataclasses.replace` or built by hand works (issue #126). No calculation result changes.
- Behaviour back to 0.1.0 (issue #128, the rows of the ticket):
  - `simulate` reports a `ruleset` that is not text (`None`, a number) as `{"error": "Unknown ruleset None."}`, and reads numbers written as text (`"loa_m": "80"`) as `float()` does; text that is not a number raises `ValueError`.
  - `protective_location.required_side_protection` raises `ValueError` for plain text such as `"IGC_2G"`; `required_bottom_protection` treats plain text `"ADN_G"` as not ADN, as 0.1.0 did.
  - `cargo.get_cargo(5)` raises `ValueError`; `smallest_viable_loa(..., depth=6.5)` raises the same `TypeError` message as 0.1.0 (`fit() got an unexpected keyword argument 'depth'`).
  - `BargeCapacityInputs(loa=float("nan"))` and `inf` compute again, with the same answers and errors as 0.1.0. (`loa=True` is accepted again by the fix for issue #127.)
- Known changes from 0.1.0 (decided, not matched; issue #128):
  - A whole number given for a float field comes back as a float in echoed fields (`90` in, `90.0` out) in `gas_arrangement.fit`, `barge_cost`, `aft_arrangement`, `resistance`, `tanks`, `gas_separation` and `protective_location`. The values are equal (`90 == 90.0`). Matching would mean the core tracking int against float for every echo.
  - A zero container pitch raises `ZeroDivisionError` with the text "float floor division by zero". 0.1.0 said "integer division or modulo by zero" when the inputs were ints. The type is the same.
  - A numpy `float32` input is computed in float64 and returns a Python float. 0.1.0 did the sums in float32 and returned a numpy float32, so its answer differed in the last digits.
  - A float that is not whole in an int field (`n_holds=4.5`) raises `TypeError`. 0.1.0 let it through and often ignored it.
- Fix: publishing the app installers now needs `test` and `release-guard` to pass on a tagged commit that is on `main`, and runs the release gate (wheels, binaries, pytest on each system) first. No calculation result changes.
- Tests: `tests/test_test_labels.py` requires a `Label: sourced|snapshot|property` line on every Python calculation test, and on new Rust test files that hold fixed numbers. The PR template asks whether a sourced test changed; build-process.md says how a snapshot is re-pinned. No result changes (#141).
- Docs: build notes go in a closing comment on the ticket and PR evidence must be reachable; squash merges use `--author-email`; CONTRIBUTING matches the real branch protection (#140, #136). No code or result changes.
- Tests: two new `gas_arrangement` tests kill two mutation survivors from PR #56 (values from the original Python at `ce96e66`); the other two are recorded as equivalent in the code. No calculation or result changes (#146).
- Docs: ADR 0007, spec 0001, the help text and the profile say a `.vdesign` file is SI except speeds, which are in knots (`max_speed_kn`, `channel_current_kn`). No format change; no calculation result changes (#134).
- Fix: the `ovcd run` summary keeps the case of the vessel label ("Gas barge, IMO Type C tanks"); a null `moulded_depth_m` gets the same "required for now; a default rule by Cargo is planned" text as a missing one; the roadmap names the package `vessel-designer`. No calculation result changes (#142).
- Fix: `ovcd fill` sets `engine_version` to this engine when it writes a results hash (and writes none beside a hash from another version). The hash warning now says "results differ from the hash saved in the file". A stored hash must be 64 hex digits, compared without regard to case; an empty `engine_version` is an error. No calculation result changes (#137).
- Change: `ovcd run` exits 0 for a valid file whose only gap is an Option that is not yet computable (a pushed convoy). The "convoy results not yet available" message stays in the summary and goes to stderr as a warning. In `--json` each Option has a `status`: `results`, `not_yet_supported` or `failed`. A hash stored on a convoy Option gets a note that it is not checked. Hard errors and failed computations still exit 1. No calculation result changes (#138).
- Fix: a `.vdesign` file with a duplicate JSON key (anywhere in the file) is now a hard validation error that names the key, instead of silently taking the last value. No calculation result changes (#139).
- Web app (issues #245 and #266): `ovcd-web` is the Design session compiled to WebAssembly, with a platform adapter and a web build of the app. The release gate checks that the fixture results hashes match on WebAssembly under wasmtime. No calculation result changes.
- App restyle, so far (issues #248, #250, #251, #255, #257): a style guide, tokens, bundled fonts, a new icon, splash and first-run notice, a new app bar, panel toggles, theme control and two-level tabs, and new input fields with source tags. The theme setting `Auto` shows light until the restyle is complete. No calculation result changes.
- Views (issues #234, #235): tabs, fit to the panel with zoom and pan, and hide the side panels; a click on a point of the power and speed curves reads its values. Intact stability shows GZ curves with marks from the engine (#236), and a rule check calculations table was added with two Intact stability fixes (#232).
- GA views (issues #192 to #198, #213, #214): the drawing is an object in `simulate` results; tank, double bottom, wing tanks, voids, cradles, domes, cofferdam, zone limits, the dry-bulk hold and the aft block are drawn; a failed-checks note sits in the strip; leaders in a column do not cross and labels keep clear of each other and the frame.
- Evaluation harness (issue #184): a box-condition check, an oracle, a corpus format, a mutant set, a runner and a CI gate. The corpus includes the Navy LCU, empty and loaded, from published inputs.
- Calibration (issue #3): 126 cited held-out cases (62 and 64), with an out-of-sample section in `calibration/results.md`.

## 0.2.2 (2026-10-15)

- Fix: the macOS app is now signed as a whole bundle (ad-hoc), so macOS no longer reports it as damaged. No calculation result changes.

## 0.2.1 (2026-10-14)

- Windows and macOS installers: the `app-build` workflow builds an NSIS `-setup.exe` and `.dmg` files, and a pushed `v*` tag publishes them as a GitHub pre-release (unsigned) with a SHA-256 checksum file. The README says how to run the app.
- A first-run notice in the app (concept design tool, unverified results, no warranty), shown once and reachable from About.
- The desktop app: a Design with one Option at a time, live results, a compare table, and the side elevation, plan and midship section of the active Option.
- Messages in the app use the plain input labels. When an input has a hard error, the app says why the results are out of date and links to the input.
- Fix: switching Formation back from a pushed convoy no longer leaves a hard error; the convoy counts come back when the convoy does.
- The drawing crate follows the Drawing Format Standard at commit 4936998: the status is a small line of text, not a diagonal watermark. DXF files are written with every drawing.
- No calculation result changes.
- Add the Design session to `ovcd-format` and the `ovcd schema` command, which prints the input schema (no result changes).
- Add the `ovcd-draw` crate (the Drawing Format Standard in Rust, first part) with the standard's conformance suite vendored at a pinned commit, and `ovcd draw run` (no result changes).
- Finish the standard in `ovcd-draw`: hatches, dimensions and leaders, symbols, title block, register and strips. All 194 conformance cases pass (no result changes).
- Add the SVG and PDF writers of `ovcd-draw` (from normalised content only; the PDF embeds the standard's font) and `ovcd draw build` (no result changes).
- Add the GA view builder to `ovcd-format` (side elevation, plan and midship section of an Option, as drawing documents) and `ovcd draw <file.vdesign>` to write them as SVG, PDF and normalised content, with a CI check that the Rust and Python implementations of the standard agree on every fixture view (no result changes).
- Show the side elevation, plan and midship section of the active Option in the app, drawn in Rust to the Drawing Format Standard (no result changes).
- Add the DXF writer of `ovcd-draw` (model space in metres, a paper-space layout `SHEET` with viewports at their scales) and write a DXF with every drawing from `ovcd draw` (no result changes).
- Update the vendored Drawing Format Standard to the version with a small status line instead of the diagonal watermark; the GA views show it as one line in their notes strip, and the strip is 3 mm higher to hold it. All 200 conformance cases pass (no result changes).

## Design changes

Each entry is a before/after table written by `python3 tools/design_impact.py changelog` when a
branch moved the results of the fixed design set. No sign-off is needed; the entries are kept so
a change can be traced later. Newest first.

### collision-bulkhead-new-fields (2026-11-20)

Between `main 3271b02` and `this branch 3442460c`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration amaggi-box-2000 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration amaggi-box-2000 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x25x12-pb2230 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x25x12-pb2230 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x25x12-pb2230 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x12-cby222 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x12-cby222 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x12-cby222 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x12-imt201 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x12-imt201 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x12-imt201 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x12-imt205 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x12-imt205 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x12-imt205 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x12-pb2012 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x12-pb2012 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x12-pb2012 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x12-rci250 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x12-rci250 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x12-rci250 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x13-cby252 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x13-cby252 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x13-cby252 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x13-cby400 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x13-cby400 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x13-cby400 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x13-cby433 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x13-cby433 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x13-cby433 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x13-pb2352 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x13-pb2352 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x13-pb2352 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration cargill-amazon-jumbo | `geometry.collision_bulkhead_from_fp_m` | absent | 2.44 | changed |
| calibration cargill-amazon-jumbo | `geometry.collision_bulkhead_x_m` | absent | 58.08 | changed |
| calibration cargill-amazon-jumbo | `geometry.forward_perpendicular_x_m` | absent | 60.52 | changed |
| calibration danube-barge-77 | `geometry.collision_bulkhead_from_fp_m` | absent | 3.08 | changed |
| calibration danube-barge-77 | `geometry.collision_bulkhead_x_m` | absent | 73.44 | changed |
| calibration danube-barge-77 | `geometry.forward_perpendicular_x_m` | absent | 76.52 | changed |
| calibration dsb-holdbarge-1997-76.5 | `geometry.collision_bulkhead_from_fp_m` | absent | 3.06 | changed |
| ... | 13336 more changed quantities | | | |

### feat/resistance-barge-calibration (2026-10-30)

Between `main 06f4a35` and `this branch bb0b606`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `checks[10].name` | Stability — ballast, arrival | Stability — ballast, departure | changed |
| calibration amaggi-box-2000 | `checks[11].message` | GM 15.93 m (fluid), max GZ 2.81 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | GM 6.42 m (fluid), max GZ 1.85 m at 25° | changed |
| calibration amaggi-box-2000 | `checks[11].name` | Stability — lightship, no ballast | Stability — ballast, arrival | changed |
| calibration amaggi-box-2000 | `checks[11].ok` | False | True | changed |
| calibration amaggi-box-2000 | `checks[12].message` | absent | GM 15.93 m (fluid), max GZ 2.81 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[12].name` | absent | Stability — lightship, no ballast | changed |
| calibration amaggi-box-2000 | `checks[12].ok` | absent | False | changed |
| calibration amaggi-box-2000 | `checks[12].severity` | absent | warning | changed |
| calibration amaggi-box-2000 | `checks[6].message` | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | barge form factor at the service speed: Fn 0.212, Cp 0.952, L/B 5.61, B/T 3.00; outside its range: Fn 0.21 (range 0.00 to 0.14), Cp 0.95 (range 0.77 to 0.88), L/B 5.61 (range 7.59 to 16.29), B/T 3.00 (range 4.05 to 8.12) | changed |
| calibration amaggi-box-2000 | `checks[6].name` | coefficients are first order | resistance method in range[Deep water] | changed |
| calibration amaggi-box-2000 | `checks[6].ok` | True | False | changed |
| calibration amaggi-box-2000 | `checks[7].message` | GM 1.70 m (fluid), max GZ 0.31 m at 14° — fails: Area 30–40° 0.019 < 0.03, GZ at ≥ 30° 0.176 < 0.2, Angle of max GZ 14.000 < 25.0 | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | changed |
| calibration amaggi-box-2000 | `checks[7].name` | Stability — full load, departure | coefficients are first order | changed |
| calibration amaggi-box-2000 | `checks[7].ok` | False | True | changed |
| calibration amaggi-box-2000 | `checks[8].name` | Stability — full load, arrival | Stability — full load, departure | changed |
| calibration amaggi-box-2000 | `checks[9].message` | GM 6.42 m (fluid), max GZ 1.85 m at 25° | GM 1.70 m (fluid), max GZ 0.31 m at 14° — fails: Area 30–40° 0.019 < 0.03, GZ at ≥ 30° 0.176 < 0.2, Angle of max GZ 14.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[9].name` | Stability — ballast, departure | Stability — full load, arrival | changed |
| calibration amaggi-box-2000 | `checks[9].ok` | True | False | changed |
| calibration amaggi-box-2000 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 208 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 476 kW, L_S 9.5 m taken as the pusher length, B_S 5.8 m). | Coupling force between the pusher and the pushed craft: 260 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 571 kW, L_S 10.7 m taken as the pusher length, B_S 6.3 m). | changed |
| calibration amaggi-box-2000 | `formation.notes[2]` | Service margins, shown and not used to size the tug: the still-water power in deep water at the design speed, 397 kW, x the sea margin 1.15 x the engine margin 1/0.90 (MAN B&W, Basic Principles of Ship Propulsion, p. 27 and Fig. 17) = 507 kW, for an installed power of 476 kW. | Service margins, shown and not used to size the tug: the still-water power in deep water at the design speed, 476 kW, x the sea margin 1.15 x the engine margin 1/0.90 (MAN B&W, Basic Principles of Ship Propulsion, p. 27 and Fig. 17) = 608 kW, for an installed power of 571 kW. | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[10].name` | Stability — ballast, arrival | Stability — ballast, departure | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[11].message` | GM 9.26 m (fluid), max GZ 1.81 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 3.96 m (fluid), max GZ 1.22 m at 26° | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[11].name` | Stability — lightship, no ballast | Stability — ballast, arrival | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[11].ok` | False | True | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[12].message` | absent | GM 9.26 m (fluid), max GZ 1.81 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[12].name` | absent | Stability — lightship, no ballast | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[12].ok` | absent | False | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[12].severity` | absent | warning | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[6].message` | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | barge form factor at the service speed: Fn 0.213, Cp 0.963, L/B 7.81, B/T 2.78; outside its range: Fn 0.21 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), B/T 2.78 (range 4.05 to 8.12) | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[6].name` | coefficients are first order | resistance method in range[Deep water] | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[6].ok` | True | False | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[7].message` | GM 0.63 m (fluid), max GZ 0.19 m at 19° — fails: Area 0–40° 0.085 < 0.09, Area 30–40° 0.015 < 0.03, GZ at ≥ 30° 0.138 < 0.2, Angle of max GZ 19.000 < 25.0 | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[7].name` | Stability — full load, departure | coefficients are first order | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[7].ok` | False | True | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[8].name` | Stability — full load, arrival | Stability — full load, departure | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[9].message` | GM 3.96 m (fluid), max GZ 1.22 m at 26° | GM 0.63 m (fluid), max GZ 0.19 m at 19° — fails: Area 0–40° 0.085 < 0.09, Area 30–40° 0.015 < 0.03, GZ at ≥ 30° 0.138 < 0.2, Angle of max GZ 19.000 < 25.0 | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[9].name` | Stability — ballast, departure | Stability — full load, arrival | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[9].ok` | True | False | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 128 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 319 kW, L_S 7.3 m taken as the pusher length, B_S 4.9 m). | Coupling force between the pusher and the pushed craft: 153 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 370 kW, L_S 8.0 m taken as the pusher length, B_S 5.2 m). | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.notes[2]` | Service margins, shown and not used to size the tug: the still-water power in deep water at the design speed, 266 kW, x the sea margin 1.15 x the engine margin 1/0.90 (MAN B&W, Basic Principles of Ship Propulsion, p. 27 and Fig. 17) = 340 kW, for an installed power of 319 kW. | Service margins, shown and not used to size the tug: the still-water power in deep water at the design speed, 308 kW, x the sea margin 1.15 x the engine margin 1/0.90 (MAN B&W, Basic Principles of Ship Propulsion, p. 27 and Fig. 17) = 394 kW, for an installed power of 370 kW. | changed |
| ... | 119067 more changed quantities | | | |

### fix/722-gas-hull-steel (2026-10-30)

Between `main 0422419` and `this branch 9c20b6b9` (the table of CI's design-impact run on the pull request, run 41125670189).

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.55 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.53 m of 6.00 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[22].message` | freeboard 3.05 m at the carried draught 2.65 m >= required 0.3 m | freeboard 3.01 m at the carried draught 2.69 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 6.17 m (fluid), max GZ 2.57 m at 29° | GM 6.07 m (fluid), max GZ 2.53 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[24].message` | GM 6.18 m (fluid), max GZ 2.56 m at 29° | GM 6.08 m (fluid), max GZ 2.53 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 13.07 m (fluid), max GZ 3.50 m at 27° | GM 12.60 m (fluid), max GZ 3.48 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 13.16 m (fluid), max GZ 3.49 m at 27° | GM 12.69 m (fluid), max GZ 3.48 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[3].message` | freeboard 3.05 m >= required 0.3 m | freeboard 3.01 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[5].message` | 2 x 1.35 m thrusters need 4.50 m across a 16.30 m beam | 2 x 1.42 m thrusters need 4.64 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[6].message` | 2 of 2 requested thrusters fit; 2 would need 4.50 m of 16.30 m beam | 2 of 2 requested thrusters fit; 2 would need 4.64 m of 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | blind distance ahead of the bow over 250 m, light (ES-TRIN 7.02(2)): lift needed 10.03 m of 6.00 m | blind distance ahead of the bow over 250 m, light (ES-TRIN 7.02(2)): lift needed 9.88 m of 6.00 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[23].message` | freeboard 2.58 m at the carried draught 3.12 m >= required 0.3 m | freeboard 2.21 m at the carried draught 3.49 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[24].message` | GM 3.85 m (fluid), max GZ 1.56 m at 26° | GM 3.52 m (fluid), max GZ 1.28 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[25].message` | GM 3.85 m (fluid), max GZ 1.56 m at 26° | GM 3.52 m (fluid), max GZ 1.29 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[26].message` | GM 10.62 m (fluid), max GZ 2.92 m at 25° | GM 8.30 m (fluid), max GZ 2.86 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[27].message` | GM 10.67 m (fluid), max GZ 2.92 m at 25° | GM 8.33 m (fluid), max GZ 2.86 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | freeboard 2.58 m >= required 0.3 m | freeboard 2.21 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[6].message` | 2 x 1.55 m thrusters need 4.91 m across a 16.30 m beam | 2 x 2.03 m thrusters need 5.85 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[7].message` | 2 of 2 requested thrusters fit; 2 would need 4.91 m of 16.30 m beam | 2 of 2 requested thrusters fit; 2 would need 5.85 m of 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[1]` | The blind distance needs 10.03 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | The blind distance needs 9.88 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.47 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.28 m of 6.00 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[22].message` | freeboard 2.68 m at the carried draught 3.02 m >= required 0.3 m | freeboard 2.21 m at the carried draught 3.49 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[23].message` | GM 5.82 m (fluid), max GZ 2.31 m at 27° | GM 5.14 m (fluid), max GZ 1.87 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[24].message` | GM 5.82 m (fluid), max GZ 2.31 m at 27° | GM 5.14 m (fluid), max GZ 1.87 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[25].message` | GM 13.81 m (fluid), max GZ 3.66 m at 27° | GM 10.13 m (fluid), max GZ 3.50 m at 29° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[26].message` | GM 13.88 m (fluid), max GZ 3.66 m at 27° | GM 10.16 m (fluid), max GZ 3.50 m at 29° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[3].message` | freeboard 2.68 m >= required 0.3 m | freeboard 2.21 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[5].message` | 2 x 1.55 m thrusters need 4.91 m across a 17.20 m beam | 2 x 2.09 m thrusters need 5.99 m across a 17.20 m beam | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[6].message` | 2 of 2 requested thrusters fit; 2 would need 4.91 m of 17.20 m beam | 2 of 2 requested thrusters fit; 2 would need 5.99 m of 17.20 m beam | changed |
| sweep default depth gas 90x14 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.05 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.07 m of 6.00 m | changed |
| sweep default depth gas 90x14 | `checks[22].message` | freeboard 5.14 m at the carried draught 2.56 m >= required 0.3 m | freeboard 5.22 m at the carried draught 2.48 m >= required 0.3 m | changed |
| sweep default depth gas 90x14 | `checks[23].message` | GM 3.39 m (fluid), max GZ 1.89 m at 39° | GM 3.55 m (fluid), max GZ 1.90 m at 39° | changed |
| sweep default depth gas 90x14 | `checks[24].message` | GM 3.40 m (fluid), max GZ 1.88 m at 39° | GM 3.56 m (fluid), max GZ 1.88 m at 38° | changed |
| sweep default depth gas 90x14 | `checks[25].message` | GM 7.96 m (fluid), max GZ 2.36 m at 26° | GM 8.63 m (fluid), max GZ 2.41 m at 25° | changed |
| sweep default depth gas 90x14 | `checks[26].message` | GM 8.03 m (fluid), max GZ 2.35 m at 25° | GM 6.12 m (fluid), max GZ 1.87 m at 25° | changed |
| sweep default depth gas 90x14 | `checks[29].message` | boil-off 176 kg/h > gas use 86 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | boil-off 176 kg/h > gas use 123 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | changed |
| sweep default depth gas 90x14 | `checks[3].message` | freeboard 5.14 m >= required 0.3 m | freeboard 5.22 m >= required 0.3 m | changed |
| sweep default depth gas 90x14 | `checks[5].message` | 2 x 1.62 m thrusters need 5.04 m across a 14.00 m beam | 2 x 0.81 m thrusters need 3.42 m across a 14.00 m beam | changed |
| sweep default depth gas 90x14 | `checks[6].message` | 2 of 2 requested thrusters fit; 2 would need 5.04 m of 14.00 m beam | 2 of 2 requested thrusters fit; 2 would need 3.42 m of 14.00 m beam | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[3].ballast[2].fill` | absent | 0.45 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[3].ballast[2].free_surface_moment_tm` | absent | 1564.98905356 | changed |
| ... | 82464 more changed quantities | | | |

### ticket/1031-refine-stops-short (2026-11-09)

Between `main b763c7d` and `this branch 80e4a830`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep gas coastal-and-river 110x11.4 | `checks[14].message` | blind distance ahead of the bow 198.9 m <= 220 m, light (limit from the Rule Sets of the stack: solas/V.22.1.1/blind-zone-light); lift used 0.00 m of 0.00 m | blind distance ahead of the bow 215.4 m <= 220 m, light (limit from the Rule Sets of the stack: solas/V.22.1.1/blind-zone-light); lift used 0.00 m of 0.00 m | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[22].message` | tank length 19.04 m / inner diameter 8.77 m = 2.17 <= 7.0 | tank length 19.04 m / inner diameter 8.96 m = 2.13 <= 7.0 | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[23].message` | freeboard 3.27 m at the carried draught 2.73 m >= required 0.3 m | freeboard 3.20 m at the carried draught 2.80 m >= required 0.3 m | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[24].message` | GM 1.43 m (fluid), max GZ 1.08 m at 36° | GM 1.33 m (fluid), max GZ 1.02 m at 36° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[25].message` | GM 1.42 m (fluid), max GZ 1.07 m at 36° | GM 1.32 m (fluid), max GZ 1.02 m at 35° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[26].message` | GM 5.04 m (fluid), max GZ 1.56 m at 25° | GM 4.92 m (fluid), max GZ 1.53 m at 25° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[28].message` | barge form factor at the service speed: Fn 0.163, Cp 0.964, L/B 8.92, B/T 4.15; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88) | barge form factor at the service speed: Fn 0.163, Cp 0.963, L/B 8.94, B/T 4.04; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), B/T 4.04 (range 4.05 to 8.12) | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[31].message` | boil-off 246 kg/h > gas use 140 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | boil-off 251 kg/h > gas use 140 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[3].message` | freeboard 3.27 m >= required 0.3 m | freeboard 3.20 m >= required 0.3 m | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.purchase.plates[1].scrap_t` | 0.667986571217 | 2.61086157122 | +291 % |
| sweep gas coastal-and-river 110x11.4 | `structure.purchase.plates[1].scrap_m2` | 8.50938307283 | 33.2593830728 | +291 % |
| sweep gas coastal-and-river 110x11.4 | `structure.purchase.plates[8].scrap_m2` | 52.3757240027 | 26.002304893 | -50.4 % |
| sweep gas coastal-and-river 110x11.4 | `structure.purchase.plates[8].scrap_t` | 35.9755754243 | 20.0035731542 | -44.4 % |
| sweep gas coastal-and-river 110x11.4 | `structure.purchase.plates[8].bought_m2` | 144 | 108 | -25 % |
| sweep gas coastal-and-river 110x11.4 | `structure.purchase.plates[8].count` | 4 | 3 | -25 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[6].capacity_m3` | 45.3179760103 | 34.0443510103 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[6].capacity_t` | 45.3179760103 | 34.0443510103 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[7].capacity_m3` | 45.3179760103 | 34.0443510103 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[7].capacity_t` | 45.3179760103 | 34.0443510103 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[2].capacity_m3` | 47.579126395 | 35.743001395 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[2].capacity_t` | 47.579126395 | 35.743001395 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[3].capacity_m3` | 47.579126395 | 35.743001395 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[3].capacity_t` | 47.579126395 | 35.743001395 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[4].capacity_m3` | 47.579126395 | 35.743001395 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[4].capacity_t` | 47.579126395 | 35.743001395 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[5].capacity_m3` | 47.579126395 | 35.743001395 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[5].capacity_t` | 47.579126395 | 35.743001395 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[0].capacity_m3` | 45.3179760103 | 34.0443510103 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[0].capacity_t` | 45.3179760103 | 34.0443510103 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[1].capacity_m3` | 45.3179760103 | 34.0443510103 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[1].capacity_t` | 45.3179760103 | 34.0443510103 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `structure.purchase.plates[1].net_m2` | 99.4906169272 | 74.7406169272 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[7].ordered_t` | 7.81001342878 | 5.86713842878 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[7].rule_net_t` | 7.81001342878 | 5.86713842878 | -24.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[1].gz[60][1]` | 0.399594416532 | 0.338442567123 | -15.3 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[1].gz[60][1]` | 0.399594416532 | 0.338442567123 | -15.3 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[0].gz[60][1]` | 0.413707112207 | 0.352253950653 | -14.9 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[0].gz[60][1]` | 0.413707112207 | 0.352253950653 | -14.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[3].trim_m` | 0.693715744786 | 0.590861856695 | -14.8 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[3].trim_m` | 0.693715744786 | 0.590861856695 | -14.8 % |
| ... | 764 more changed quantities | | | |

### ticket/1034-p2-required-limits (2026-11-10)

Between `main 6b39849` and `this branch 1ae9234c`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep gas river-only deckhouse 140x29 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 5.49 m of 6.00 m | blind distance ahead of the bow 200.8 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 0.00 m of 0.00 m | changed |
| sweep gas river-only deckhouse 140x29 | `checks[17].message` | light air draft 16.52 m <= limit 40.00 m (laden is 13.97 m and is NOT the governing case) | light air draft 24.29 m <= limit 40.00 m (laden is 21.53 m and is NOT the governing case) | changed |
| sweep gas river-only deckhouse 140x29 | `checks[22].message` | tank length 54.88 m / inner diameter 11.41 m = 4.81 <= 7.0 | tank length 54.88 m / inner diameter 11.91 m = 4.61 <= 7.0 | changed |
| sweep gas river-only deckhouse 140x29 | `checks[23].message` | freeboard 7.97 m at the carried draught 4.03 m >= required 0.3 m | freeboard 7.73 m at the carried draught 4.27 m >= required 0.3 m | changed |
| sweep gas river-only deckhouse 140x29 | `checks[24].message` | GM 13.44 m (fluid), max GZ 5.79 m at 35° | GM 12.47 m (fluid), max GZ 5.60 m at 35° | changed |
| sweep gas river-only deckhouse 140x29 | `checks[25].message` | GM 13.47 m (fluid), max GZ 5.79 m at 35° | GM 12.49 m (fluid), max GZ 5.60 m at 35° | changed |
| sweep gas river-only deckhouse 140x29 | `checks[26].message` | GM 25.45 m (fluid), max GZ 7.57 m at 35° | GM 25.15 m (fluid), max GZ 7.52 m at 35° | changed |
| sweep gas river-only deckhouse 140x29 | `checks[27].message` | GM 25.57 m (fluid), max GZ 7.57 m at 35° | GM 25.26 m (fluid), max GZ 7.51 m at 35° | changed |
| sweep gas river-only deckhouse 140x29 | `checks[28].message` | barge form factor at the service speed: Fn 0.147, Cp 0.970, L/B 4.33, B/T 7.16; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88), L/B 4.33 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.146, Cp 0.968, L/B 4.34, B/T 6.77; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88), L/B 4.34 (range 7.59 to 16.29) | changed |
| sweep gas river-only deckhouse 140x29 | `checks[31].message` | boil-off 925 kg/h > gas use 487 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | boil-off 965 kg/h > gas use 486 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | changed |
| sweep gas river-only deckhouse 140x29 | `checks[3].message` | freeboard 7.97 m >= required 0.3 m | freeboard 7.73 m >= required 0.3 m | changed |
| sweep gas river-only deckhouse 140x29 | `checks[9].message` | 1 tier(s) for rooms (98.6 m2 each, holding the 63.4 m2 of accommodation floor); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 4 tier(s): 1 for rooms (98.6 m2 each, holding the 63.4 m2 of accommodation floor) and 3 for access (24.6 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[10].label` | electric motors | bow thruster | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[11].label` | bow thruster | small items | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[12].label` | small items | piping and cabling | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[13].label` | piping and cabling | engine-room steel | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[14].label` | engine-room steel | engine seats | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[15].kcg_m` | 1.10333333333 | absent | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[15].label` | engine seats | absent | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[15].lcg_m` | 11.616 | absent | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[15].mass_t` | 3.2 | absent | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[2].label` | lift column | gensets | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[3].label` | gensets | gas valve units | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[4].label` | gas valve units | gas heater | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[5].label` | gas heater | gas compressor | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[6].label` | gas compressor | propulsors | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[7].label` | propulsors | switchboards | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[8].label` | switchboards | frequency converters | changed |
| sweep gas river-only deckhouse 140x29 | `stern_block_mass.items[9].label` | frequency converters | electric motors | changed |
| sweep gas river-only deckhouse 140x29 | `structure.purchase.sections[9].section` | T 400x9.5+180x18 | T 400x9.5+130x13 | changed |
| sweep optional deckhouse_openings | `checks[14].message` | blind distance ahead of the bow 156.4 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 0.00 m of 6.00 m | blind distance ahead of the bow 154.6 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 0.00 m of 0.00 m | changed |
| sweep optional deckhouse_openings | `checks[15].message` | light air draft 9.60 m <= limit 40.00 m (laden is 6.15 m and is NOT the governing case) | light air draft 9.61 m <= limit 40.00 m (laden is 6.15 m and is NOT the governing case) | changed |
| sweep optional deckhouse_openings | `checks[16].message` | no trim balances the load: Laden: LCG 54.42 m is forward of the furthest LCB the hull reaches (47.98 m) | no trim balances the load: Laden: LCG 54.46 m is forward of the furthest LCB the hull reaches (48.02 m) | changed |
| sweep optional deckhouse_openings | `checks[17].message` | intact GM 3.61 m >= 0.15 m at the reported cargo 3821 t, draught 4.20 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 3.61 m >= 0.15 m at the reported cargo 3826 t, draught 4.20 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep optional deckhouse_openings | `checks[22].message` | GM 17.68 m (fluid), max GZ 3.81 m at 27° | GM 17.81 m (fluid), max GZ 3.83 m at 27° | changed |
| sweep optional deckhouse_openings | `checks[23].message` | GM 18.04 m (fluid), max GZ 3.81 m at 26° | GM 18.18 m (fluid), max GZ 3.83 m at 26° | changed |
| sweep optional deckhouse_openings | `stern_block_mass.items[10].label` | small items | piping and cabling | changed |
| sweep optional deckhouse_openings | `stern_block_mass.items[11].label` | piping and cabling | engine-room steel | changed |
| sweep optional deckhouse_openings | `stern_block_mass.items[12].label` | engine-room steel | engine seats | changed |
| sweep optional deckhouse_openings | `stern_block_mass.items[13].kcg_m` | 0.8 | absent | changed |
| ... | 1222 more changed quantities | | | |

### ticket/1034-p3-climb (2026-11-10)

Between `main 2b25ee7` and `this branch 324f733b`.

The table lists only this change's move: the 90x14 case, from share 0.5, 930.66 t, 6.3 m deep to share 0.25, 1,742.14 t, 9.5 m deep.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep default depth gas 90x14 | `arrangement.depth_set_by` | freeboard | tank | changed |
| sweep default depth gas 90x14 | `arrangement.share_climb_from.cargo_t` | absent | 930.658943234 | changed |
| sweep default depth gas 90x14 | `arrangement.share_climb_from.share` | absent | 0.5 | changed |
| sweep default depth gas 90x14 | `checks[12].message` | genset 2.89 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 6.30 m | genset 2.89 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 9.50 m | changed |
| sweep default depth gas 90x14 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 4.67 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 5.67 m of 6.00 m | changed |
| sweep default depth gas 90x14 | `checks[17].message` | light air draft 10.47 m <= limit 40.00 m (laden is 9.62 m and is NOT the governing case) | light air draft 13.67 m <= limit 40.00 m (laden is 12.04 m and is NOT the governing case) | changed |
| sweep default depth gas 90x14 | `checks[22].message` | tank length 26.90 m / inner diameter 7.52 m = 3.58 <= 7.0 | tank length 26.90 m / inner diameter 10.52 m = 2.56 <= 7.0 | changed |
| sweep default depth gas 90x14 | `checks[23].message` | freeboard 4.33 m at the carried draught 1.97 m >= required 0.3 m | freeboard 6.45 m at the carried draught 3.05 m >= required 0.3 m | changed |
| sweep default depth gas 90x14 | `checks[24].message` | GM 5.46 m (fluid), max GZ 2.29 m at 35° | GM 1.86 m (fluid), max GZ 1.36 m at 45° | changed |
| sweep default depth gas 90x14 | `checks[25].message` | GM 5.49 m (fluid), max GZ 2.28 m at 34° | GM 1.85 m (fluid), max GZ 1.34 m at 44° | changed |
| sweep default depth gas 90x14 | `checks[26].message` | GM 11.60 m (fluid), max GZ 2.81 m at 25° | GM 4.15 m (fluid), max GZ 1.47 m at 25° | changed |
| sweep default depth gas 90x14 | `checks[27].message` | GM 6.87 m (fluid), max GZ 2.10 m at 25° | GM 5.81 m (fluid), max GZ 2.26 m at 32° | changed |
| sweep default depth gas 90x14 | `checks[28].message` | barge form factor at the service speed: Fn 0.185, Cp 0.967, L/B 5.64, B/T 7.05; outside its range: Fn 0.18 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88), L/B 5.64 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.185, Cp 0.948, L/B 5.61, B/T 4.55; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.95 (range 0.77 to 0.88), L/B 5.61 (range 7.59 to 16.29) | changed |
| sweep default depth gas 90x14 | `checks[31].message` | boil-off 151 kg/h > gas use 150 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | boil-off 208 kg/h > gas use 135 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | changed |
| sweep default depth gas 90x14 | `checks[3].message` | freeboard 4.33 m >= required 0.3 m | freeboard 6.45 m >= required 0.3 m | changed |
| sweep default depth gas 90x14 | `checks[5].message` | 2 x 1.62 m thrusters need 5.04 m across a 14.00 m beam | 2 x 2.16 m thrusters need 6.12 m across a 14.00 m beam | changed |
| sweep default depth gas 90x14 | `checks[6].message` | 2 of 2 requested thrusters fit; 2 would need 5.04 m of 14.00 m beam | 2 of 2 requested thrusters fit; 2 would need 6.12 m of 14.00 m beam | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[0].fill` | absent | 0.95 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[0].free_surface_moment_tm` | absent | 797.589333333 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[0].lcg_m` | absent | 37.944 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[0].mass_t` | absent | 111.33696 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[0].name` | absent | DB1P | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[0].tcg_m` | absent | -3.5 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[0].vcg_m` | absent | 0.285 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[1].fill` | absent | 0.95 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[1].free_surface_moment_tm` | absent | 797.589333333 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[1].lcg_m` | absent | 37.944 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[1].mass_t` | absent | 111.33696 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[1].name` | absent | DB1S | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[1].tcg_m` | absent | 3.5 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[1].vcg_m` | absent | 0.285 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[2].fill` | absent | 0.95 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[2].free_surface_moment_tm` | absent | 797.589333333 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[2].lcg_m` | absent | 65.848 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[2].mass_t` | absent | 111.33696 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[2].name` | absent | DB2P | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[2].tcg_m` | absent | -3.5 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[2].vcg_m` | absent | 0.285 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[3].fill` | absent | 0.95 | changed |
| sweep default depth gas 90x14 | `loading_conditions.conditions[2].ballast[3].free_surface_moment_tm` | absent | 797.589333333 | changed |
| ... | 1219 more changed quantities | | | |

### ticket-1043-locks-all-hulls (2026-11-10)

One new case moves, and the cause is design call C1, the withdrawn gas-only flip of PR #1074: 1 of 291 case designs, `sweep optional lock_length_m gas` (a case this branch adds). Before, the lock set `arrangement.feasible` false and added a failing "Feasible arrangement" check; now `arrangement.feasible` is true, as with no lock, and the lock's own check still fails. No stored fixture or example hash moves. The two new Rule rows sit in the unhashed `rule_trace`, so the sweep cannot see them; the done-tests (`lock_rule_rows`, `lock_fits_unchanged`) carry that proof.

Between `main 87adb92` and `this branch 4f7080bd`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep optional lock_length_m gas | `arrangement.feasible` | False | True | changed |
| sweep optional lock_length_m gas | `checks[31].message` | The arrangement fails a lock limit of the route: within lock length. | only methane (LNG) vapour may fuel an engine in a machinery space of category A (IGC Code 16.1); another cargo gas needs the Administration's acceptance (16.9.1) | changed |
| sweep optional lock_length_m gas | `checks[31].name` | Feasible arrangement | cargo as fuel | changed |
| sweep optional lock_length_m gas | `checks[31].severity` | error | warning | changed |
| sweep optional lock_length_m gas | `checks[32].message` | only methane (LNG) vapour may fuel an engine in a machinery space of category A (IGC Code 16.1); another cargo gas needs the Administration's acceptance (16.9.1) | absent | changed |
| sweep optional lock_length_m gas | `checks[32].name` | cargo as fuel | absent | changed |
| sweep optional lock_length_m gas | `checks[32].ok` | False | absent | changed |
| sweep optional lock_length_m gas | `checks[32].severity` | warning | absent | changed |

### ticket/740-abs-steel-barges (2026-11-01)

Between `main 5c9f613` and `this branch 26b26d5c`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.53 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.54 m of 6.00 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[22].message` | freeboard 3.00 m at the carried draught 2.70 m >= required 0.3 m | freeboard 3.04 m at the carried draught 2.66 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 6.05 m (fluid), max GZ 2.53 m at 29° | GM 6.13 m (fluid), max GZ 2.56 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[24].message` | GM 6.07 m (fluid), max GZ 2.53 m at 29° | GM 6.14 m (fluid), max GZ 2.55 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 12.53 m (fluid), max GZ 3.48 m at 28° | GM 12.88 m (fluid), max GZ 3.49 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 12.63 m (fluid), max GZ 3.47 m at 28° | GM 12.99 m (fluid), max GZ 3.49 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[27].message` | barge form factor at the service speed: Fn 0.191, Cp 0.951, L/B 4.98, B/T 6.00; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.95 (range 0.77 to 0.88), L/B 4.98 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.192, Cp 0.951, L/B 4.98, B/T 6.08; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.95 (range 0.77 to 0.88), L/B 4.98 (range 7.59 to 16.29) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[3].message` | freeboard 3.00 m >= required 0.3 m | freeboard 3.04 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[5].message` | 2 x 1.42 m thrusters need 4.64 m across a 16.30 m beam | 2 x 1.35 m thrusters need 4.50 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[6].message` | 2 of 2 requested thrusters fit; 2 would need 4.64 m of 16.30 m beam | 2 of 2 requested thrusters fit; 2 would need 4.50 m of 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | blind distance ahead of the bow over 250 m, light (ES-TRIN 7.02(2)): lift needed 9.88 m of 6.00 m | blind distance ahead of the bow over 250 m, light (ES-TRIN 7.02(2)): lift needed 9.90 m of 6.00 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[23].message` | freeboard 2.21 m at the carried draught 3.49 m >= required 0.3 m | freeboard 2.26 m at the carried draught 3.44 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[24].message` | GM 3.52 m (fluid), max GZ 1.28 m at 25° | GM 3.55 m (fluid), max GZ 1.32 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[25].message` | GM 3.52 m (fluid), max GZ 1.28 m at 25° | GM 3.55 m (fluid), max GZ 1.32 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[26].message` | GM 8.27 m (fluid), max GZ 2.86 m at 29° | GM 8.53 m (fluid), max GZ 2.87 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[27].message` | GM 8.31 m (fluid), max GZ 2.86 m at 29° | GM 8.57 m (fluid), max GZ 2.86 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[28].message` | barge form factor at the service speed: Fn 0.154, Cp 0.959, L/B 7.70, B/T 4.65; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88) | barge form factor at the service speed: Fn 0.154, Cp 0.959, L/B 7.69, B/T 4.72; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | freeboard 2.21 m >= required 0.3 m | freeboard 2.26 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[6].message` | 2 x 2.03 m thrusters need 5.85 m across a 16.30 m beam | 2 x 1.96 m thrusters need 5.72 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[7].message` | 2 of 2 requested thrusters fit; 2 would need 5.85 m of 16.30 m beam | 2 of 2 requested thrusters fit; 2 would need 5.72 m of 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[1]` | The blind distance needs 9.88 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | The blind distance needs 9.90 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.28 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.30 m of 6.00 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[22].message` | freeboard 2.21 m at the carried draught 3.49 m >= required 0.3 m | freeboard 2.27 m at the carried draught 3.43 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[23].message` | GM 5.13 m (fluid), max GZ 1.86 m at 27° | GM 5.21 m (fluid), max GZ 1.93 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[24].message` | GM 5.13 m (fluid), max GZ 1.86 m at 27° | GM 5.22 m (fluid), max GZ 1.93 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[25].message` | GM 10.09 m (fluid), max GZ 3.50 m at 29° | GM 10.49 m (fluid), max GZ 3.53 m at 30° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[26].message` | GM 10.14 m (fluid), max GZ 3.50 m at 29° | GM 10.55 m (fluid), max GZ 3.53 m at 30° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[27].message` | barge form factor at the service speed: Fn 0.154, Cp 0.959, L/B 7.30, B/T 4.90; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 7.30 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.154, Cp 0.959, L/B 7.29, B/T 5.00; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 7.29 (range 7.59 to 16.29) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[3].message` | freeboard 2.21 m >= required 0.3 m | freeboard 2.27 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[5].message` | 2 x 2.09 m thrusters need 5.99 m across a 17.20 m beam | 2 x 2.03 m thrusters need 5.85 m across a 17.20 m beam | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[6].message` | 2 of 2 requested thrusters fit; 2 would need 5.99 m of 17.20 m beam | 2 of 2 requested thrusters fit; 2 would need 5.85 m of 17.20 m beam | changed |
| sweep default depth gas 90x14 | `checks[22].message` | freeboard 5.21 m at the carried draught 2.49 m >= required 0.3 m | freeboard 5.22 m at the carried draught 2.48 m >= required 0.3 m | changed |
| sweep default depth gas 90x14 | `checks[23].message` | GM 3.54 m (fluid), max GZ 1.90 m at 39° | GM 3.55 m (fluid), max GZ 1.90 m at 39° | changed |
| sweep default depth gas 90x14 | `checks[24].message` | GM 3.54 m (fluid), max GZ 1.89 m at 38° | GM 3.56 m (fluid), max GZ 1.89 m at 38° | changed |
| sweep default depth gas 90x14 | `checks[25].message` | GM 8.56 m (fluid), max GZ 2.41 m at 25° | GM 8.61 m (fluid), max GZ 2.41 m at 25° | changed |
| sweep default depth gas 90x14 | `checks[26].message` | GM 6.09 m (fluid), max GZ 1.87 m at 25° | GM 6.12 m (fluid), max GZ 1.87 m at 25° | changed |
| sweep default depth gas 90x14 | `checks[27].message` | barge form factor at the service speed: Fn 0.186, Cp 0.962, L/B 5.58, B/T 5.58; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 5.58 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.186, Cp 0.963, L/B 5.58, B/T 5.60; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 5.58 (range 7.59 to 16.29) | changed |
| sweep default depth gas 90x14 | `checks[3].message` | freeboard 5.21 m >= required 0.3 m | freeboard 5.22 m >= required 0.3 m | changed |
| sweep downflooding opening gas 90x11.4 | `checks[22].message` | freeboard 3.18 m at the carried draught 1.82 m >= required 0.3 m | freeboard 3.22 m at the carried draught 1.78 m >= required 0.3 m | changed |
| sweep downflooding opening gas 90x11.4 | `checks[23].message` | GM 3.56 m (fluid), max GZ 1.67 m at 33° | GM 3.64 m (fluid), max GZ 1.68 m at 33° | changed |
| ... | 85277 more changed quantities | | | |

### ticket/741-hull-structure-spec (2026-11-01)

Between `main 567f829` and `this branch 7b1c21b6`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep optional frame_spacing_m | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.55 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.57 m of 6.00 m | changed |
| sweep optional frame_spacing_m | `checks[22].message` | freeboard 3.26 m at the carried draught 2.74 m >= required 0.3 m | freeboard 3.30 m at the carried draught 2.70 m >= required 0.3 m | changed |
| sweep optional frame_spacing_m | `checks[23].message` | GM 1.54 m (fluid), max GZ 1.12 m at 36° | GM 1.56 m (fluid), max GZ 1.12 m at 36° | changed |
| sweep optional frame_spacing_m | `checks[24].message` | GM 1.53 m (fluid), max GZ 1.10 m at 36° | GM 1.56 m (fluid), max GZ 1.11 m at 36° | changed |
| sweep optional frame_spacing_m | `checks[25].message` | GM 3.93 m (fluid), max GZ 1.51 m at 29° | GM 4.08 m (fluid), max GZ 1.52 m at 28° | changed |
| sweep optional frame_spacing_m | `checks[26].message` | GM 3.96 m (fluid), max GZ 1.50 m at 29° | GM 4.10 m (fluid), max GZ 1.51 m at 28° | changed |
| sweep optional frame_spacing_m | `checks[27].message` | barge form factor at the service speed: Fn 0.163, Cp 0.964, L/B 8.92, B/T 4.14; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88) | barge form factor at the service speed: Fn 0.163, Cp 0.965, L/B 8.91, B/T 4.20; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88) | changed |
| sweep optional frame_spacing_m | `checks[3].message` | freeboard 3.26 m >= required 0.3 m | freeboard 3.30 m >= required 0.3 m | changed |
| sweep optional longitudinal_spacing_mm | `checks[22].message` | freeboard 3.26 m at the carried draught 2.74 m >= required 0.3 m | freeboard 3.27 m at the carried draught 2.73 m >= required 0.3 m | changed |
| sweep optional longitudinal_spacing_mm | `checks[24].message` | GM 1.53 m (fluid), max GZ 1.10 m at 36° | GM 1.53 m (fluid), max GZ 1.11 m at 36° | changed |
| sweep optional longitudinal_spacing_mm | `checks[25].message` | GM 3.93 m (fluid), max GZ 1.51 m at 29° | GM 3.95 m (fluid), max GZ 1.51 m at 29° | changed |
| sweep optional longitudinal_spacing_mm | `checks[26].message` | GM 3.96 m (fluid), max GZ 1.50 m at 29° | GM 3.97 m (fluid), max GZ 1.50 m at 29° | changed |
| sweep optional longitudinal_spacing_mm | `checks[3].message` | freeboard 3.26 m >= required 0.3 m | freeboard 3.27 m >= required 0.3 m | changed |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gz[1][1]` | 0.0692031725093 | 0.0717459279455 | +3.67 % |
| sweep optional frame_spacing_m | `stability.conditions[3].gz[1][1]` | 0.0692031725093 | 0.0717459279455 | +3.67 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gz[2][1]` | 0.138498470745 | 0.143586185346 | +3.67 % |
| sweep optional frame_spacing_m | `stability.conditions[3].gz[2][1]` | 0.138498470745 | 0.143586185346 | +3.67 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gz[3][1]` | 0.207978367593 | 0.215615458006 | +3.67 % |
| sweep optional frame_spacing_m | `stability.conditions[3].gz[3][1]` | 0.207978367593 | 0.215615458006 | +3.67 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].criteria[5].value` | 3.95898316867 | 4.1043405984 | +3.67 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gm_fluid_m` | 3.95898316867 | 4.1043405984 | +3.67 % |
| sweep optional frame_spacing_m | `stability.conditions[3].criteria[5].value` | 3.95898316867 | 4.1043405984 | +3.67 % |
| sweep optional frame_spacing_m | `stability.conditions[3].gm_fluid_m` | 3.95898316867 | 4.1043405984 | +3.67 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gz[4][1]` | 0.277736032627 | 0.287929146859 | +3.67 % |
| sweep optional frame_spacing_m | `stability.conditions[3].gz[4][1]` | 0.277736032627 | 0.287929146859 | +3.67 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gz[5][1]` | 0.347865686385 | 0.360623731621 | +3.67 % |
| sweep optional frame_spacing_m | `stability.conditions[3].gz[5][1]` | 0.347865686385 | 0.360623731621 | +3.67 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gz[6][1]` | 0.41846296185 | 0.433797141836 | +3.66 % |
| sweep optional frame_spacing_m | `stability.conditions[3].gz[6][1]` | 0.41846296185 | 0.433797141836 | +3.66 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gm_solid_m` | 3.99545391159 | 4.14181237937 | +3.66 % |
| sweep optional frame_spacing_m | `stability.conditions[3].gm_solid_m` | 3.99545391159 | 4.14181237937 | +3.66 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gz[7][1]` | 0.489625275647 | 0.507549137895 | +3.66 % |
| sweep optional frame_spacing_m | `stability.conditions[3].gz[7][1]` | 0.489625275647 | 0.507549137895 | +3.66 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gz[8][1]` | 0.56145221159 | 0.581981704727 | +3.66 % |
| sweep optional frame_spacing_m | `stability.conditions[3].gz[8][1]` | 0.56145221159 | 0.581981704727 | +3.66 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gz[9][1]` | 0.634045919347 | 0.657199461001 | +3.65 % |
| sweep optional frame_spacing_m | `stability.conditions[3].gz[9][1]` | 0.634045919347 | 0.657199461001 | +3.65 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gz[10][1]` | 0.707511531156 | 0.733310086863 | +3.65 % |
| sweep optional frame_spacing_m | `stability.conditions[3].gz[10][1]` | 0.707511531156 | 0.733310086863 | +3.65 % |
| sweep optional frame_spacing_m | `loading_conditions.conditions[3].gz[11][1]` | 0.781957599742 | 0.810424773416 | +3.64 % |
| ... | 1375 more changed quantities | | | |

### ticket/745-lightship-plate-steel (2026-11-02)

Between `main aacda4a` and `this branch c6a0b63a`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.54 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.55 m of 6.00 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[22].message` | freeboard 3.04 m at the carried draught 2.66 m >= required 0.3 m | freeboard 3.07 m at the carried draught 2.63 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 6.13 m (fluid), max GZ 2.56 m at 29° | GM 6.21 m (fluid), max GZ 2.59 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[24].message` | GM 6.14 m (fluid), max GZ 2.55 m at 29° | GM 6.23 m (fluid), max GZ 2.58 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 12.88 m (fluid), max GZ 3.49 m at 27° | GM 13.30 m (fluid), max GZ 3.51 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 12.99 m (fluid), max GZ 3.49 m at 27° | GM 13.42 m (fluid), max GZ 3.50 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[27].message` | barge form factor at the service speed: Fn 0.192, Cp 0.951, L/B 4.98, B/T 6.08; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.95 (range 0.77 to 0.88), L/B 4.98 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.192, Cp 0.952, L/B 4.97, B/T 6.17; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.95 (range 0.77 to 0.88), L/B 4.97 (range 7.59 to 16.29) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[3].message` | freeboard 3.04 m >= required 0.3 m | freeboard 3.07 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[8].bought_m2` | 864 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[8].count` | 24 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[8].net_m2` | 585.826402621 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[8].ordered_mm` | 21 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[8].scrap_m2` | 278.173597379 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[8].scrap_t` | 45.8569175279 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[8].stock_m[0]` | 3 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[8].stock_m[1]` | 12 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[9].bought_m2` | 180 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[9].count` | 5 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[9].net_m2` | 121.476540689 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[9].ordered_mm` | 34.5 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[9].scrap_m2` | 58.5234593109 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[9].scrap_t` | 15.8496158679 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[9].stock_m[0]` | 3 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.plates[9].stock_m[1]` | 12 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].area_m2` | 36 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].basis` | rule | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].centre_m[0]` | 32.4 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].centre_m[1]` | 1.5 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].centre_m[2]` | 0 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].edition` | ABS Rules for Building and Classing Steel Barges, January 2026 (Part 3 January 2026, Part 5 July 2025) | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].grade` | ordinary | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].id` | PL1 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].kind` | plate | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].length_m` | 12 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].member` | SHELL: Bottom shell | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].ordered_mm` | 11 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].ordered_t` | 3.1086 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].paragraph` | 3-2-2/3.5.1 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].pieces` | 1 | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.steel_list[0].region` | midship 0.4L | absent | changed |
| ... | 3343232 more changed quantities | | | |

### ticket/756-gas-subdivision (2026-10-31)

Between `main 0bab67f` and `this branch b3ce955b`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[2].kind` | wing_ballast | double_bottom_ballast | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[2].name` | WB1P | DB2P | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[3].kind` | wing_ballast | double_bottom_ballast | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[3].name` | WB1S | DB2S | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[4].kind` | peak_ballast | wing_ballast | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[4].name` | FP1C | WB1P | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[4].side` | centre | port | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[5].capacity_m3` | absent | 28.4128348 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[5].capacity_t` | absent | 28.4128348 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[5].kind` | absent | wing_ballast | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[5].lcg_m` | absent | 36.239 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[5].name` | absent | WB1S | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[5].side` | absent | starboard | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[5].tcg_m` | absent | 8.05 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[5].vcg_m` | absent | 3.09716666667 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[6].capacity_m3` | absent | 28.4128348 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[6].capacity_t` | absent | 28.4128348 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[6].kind` | absent | wing_ballast | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[6].lcg_m` | absent | 64.533 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[6].name` | absent | WB2P | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[6].side` | absent | port | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[6].tcg_m` | absent | -8.05 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[6].vcg_m` | absent | 3.09716666667 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[7].capacity_m3` | absent | 28.4128348 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[7].capacity_t` | absent | 28.4128348 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[7].kind` | absent | wing_ballast | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[7].lcg_m` | absent | 64.533 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[7].name` | absent | WB2S | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[7].side` | absent | starboard | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[7].tcg_m` | absent | 8.05 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[7].vcg_m` | absent | 3.09716666667 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[8].capacity_m3` | absent | 442.2516 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[8].capacity_t` | absent | 442.2516 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[8].kind` | absent | peak_ballast | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[8].lcg_m` | absent | 81.7880672269 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[8].name` | absent | FP1C | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[8].side` | absent | centre | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[8].tcg_m` | absent | 1.38814404221e-16 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `loading_conditions.ballast_tanks[8].vcg_m` | absent | 3.76008403361 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `loading_conditions.ballast_tanks[2].kind` | wing_ballast | double_bottom_ballast | changed |
| ... | 7133 more changed quantities | | | |

### ticket/774-machinery-steel (2026-11-02)

Between `main 96c9fb8` and `this branch 6d424c86`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 1 (88x16.3) | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.46 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.55 m of 6.00 m | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[14].message` | intact GM 4.82 m >= 0.15 m at the reported cargo 3057 t, draught 3.80 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 4.79 m >= 0.15 m at the reported cargo 3057 t, draught 3.83 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[15].message` | barge form factor at the service speed: Fn 0.169, Cp 0.845, L/B 5.20, B/T 4.30; outside its range: Fn 0.17 (range 0.00 to 0.14), L/B 5.20 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.169, Cp 0.846, L/B 5.21, B/T 4.27; outside its range: Fn 0.17 (range 0.00 to 0.14), L/B 5.21 (range 7.59 to 16.29) | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[17].message` | GM 4.80 m (fluid), max GZ 1.30 m at 25° | GM 4.76 m (fluid), max GZ 1.30 m at 25° | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[18].message` | GM 4.81 m (fluid), max GZ 1.28 m at 25° | GM 4.77 m (fluid), max GZ 1.29 m at 25° | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[19].message` | GM 15.80 m (fluid), max GZ 4.16 m at 31° | GM 15.47 m (fluid), max GZ 4.13 m at 31° | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[20].message` | GM 15.95 m (fluid), max GZ 4.15 m at 30° | GM 15.60 m (fluid), max GZ 4.13 m at 31° | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[3].message` | freeboard 2.02 m >= required 0.3 m | freeboard 1.99 m >= required 0.3 m | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[12].kcg_m` | absent | 3.3 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[12].label` | absent | engine-room steel | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[12].lcg_m` | absent | 15.7636120126 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[12].mass_t` | absent | 33.7413072095 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[13].kcg_m` | absent | 0.8 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[13].label` | absent | engine seats | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[13].lcg_m` | absent | 15.7636120126 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[13].mass_t` | absent | 0.973747503982 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.machinery_steel.engine_room_rate_basis` | absent | Schneekluth and Bertram, Ship Design for Efficiency and Economy, sec. 5, Table 5.2, p. 164: deckhouse coefficient C_DH, layer I, Fo/Fu = 1.0, taken for the engine room (edition not shown on the pages read) | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.machinery_steel.engine_room_rate_status` | absent | unverified estimate | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.machinery_steel.engine_room_rate_t_per_m3` | absent | 0.057 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.machinery_steel.engine_room_steel_t` | absent | 33.7413072095 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.machinery_steel.engine_room_volume_m3` | absent | 591.952758061 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.machinery_steel.prime_movers.count` | absent | 2 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.machinery_steel.prime_movers.kw_each` | absent | 575.779570032 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.machinery_steel.prime_movers.rpm` | absent | 1800 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.machinery_steel.prime_movers.rpm_status` | absent | estimate | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.machinery_steel.seats_basis` | absent | Schneekluth and Bertram, sec. 5.1, p. 158: W = 27 P_B / ((n + 250) (15 + P_B / 1000)) t per engine | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.machinery_steel.seats_t` | absent | 0.973747503982 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.machinery_steel.watson_cross_check` | absent | none | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 2.27 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 2.36 m of 6.00 m | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[14].message` | intact GM 3.81 m >= 0.15 m at the reported cargo 5935 t, draught 4.29 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 3.82 m >= 0.15 m at the reported cargo 5896 t, draught 4.29 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[15].message` | barge form factor at the service speed: Fn 0.138, Cp 0.905, L/B 7.83, B/T 3.79; outside its range: Fn 0.14 (range 0.00 to 0.14), Cp 0.91 (range 0.77 to 0.88), B/T 3.79 (range 4.05 to 8.12) | barge form factor at the service speed: Fn 0.138, Cp 0.906, L/B 7.83, B/T 3.79; outside its range: Fn 0.14 (range 0.00 to 0.14), Cp 0.91 (range 0.77 to 0.88), B/T 3.79 (range 4.05 to 8.12) | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[17].message` | GM 3.79 m (fluid), max GZ 0.84 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 3.79 m (fluid), max GZ 0.86 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[18].message` | GM 3.79 m (fluid), max GZ 0.84 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 3.79 m (fluid), max GZ 0.85 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[19].message` | GM 16.34 m (fluid), max GZ 4.12 m at 29° | GM 16.06 m (fluid), max GZ 4.10 m at 30° | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[20].message` | GM 16.49 m (fluid), max GZ 4.12 m at 29° | GM 16.20 m (fluid), max GZ 4.10 m at 29° | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[3].message` | freeboard 1.46 m >= required 0.3 m | freeboard 1.44 m >= required 0.3 m | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[12].kcg_m` | absent | 3.3 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[12].label` | absent | engine-room steel | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[12].lcg_m` | absent | 15.9336110575 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[12].mass_t` | absent | 35.3207683351 | changed |
| ... | 116930 more changed quantities | | | |

### ticket/775-gas-fuel-allowances (2026-11-02)

Between `main 9141340` and `this branch a80ec453`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 5.98 m (fluid), max GZ 2.54 m at 29° | GM 5.97 m (fluid), max GZ 2.54 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 12.80 m (fluid), max GZ 3.48 m at 27° | GM 12.78 m (fluid), max GZ 3.48 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 12.91 m (fluid), max GZ 3.47 m at 27° | GM 12.89 m (fluid), max GZ 3.47 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.gas_combustion_unit` | absent | False | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.items[0].basis` | absent | estimate: 0.4 t per gas engine, the reserve set included; no source read | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.items[0].label` | absent | gas valve units | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.items[0].mass_t` | absent | 0.8 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.items[0].status` | absent | estimate | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.items[1].basis` | absent | estimate: 0.2 kg per kWe of the gas gensets; no source read | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.items[1].label` | absent | gas heater | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.items[1].mass_t` | absent | 0.48 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.items[1].status` | absent | estimate | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.items[2].basis` | absent | estimate: 0.6 kg per kWe of the gas gensets; no source read | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.items[2].label` | absent | gas compressor | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.items[2].mass_t` | absent | 1.44 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.items[2].status` | absent | estimate | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.reliquefaction` | absent | not modelled | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.served_kwe` | absent | 2400 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.gas_fuel_system.total_t` | absent | 2.72 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[10].label` | small items | frequency converters | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[11].label` | piping and cabling | electric motors | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[12].label` | engine-room steel | bow thruster | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[13].label` | engine seats | small items | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[14].kcg_m` | absent | 0.586666666667 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[14].label` | absent | piping and cabling | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[14].lcg_m` | absent | 8.916 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[14].mass_t` | absent | 6.14961129407 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[15].kcg_m` | absent | 3.14333333333 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[15].label` | absent | engine-room steel | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[15].lcg_m` | absent | 11.616 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[15].mass_t` | absent | 40.058728736 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[16].kcg_m` | absent | 0.586666666667 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[16].label` | absent | engine seats | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[16].lcg_m` | absent | 11.616 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[16].mass_t` | absent | 3.2 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[5].label` | propulsors | gas valve units | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[6].label` | switchboards | gas heater | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[7].label` | frequency converters | gas compressor | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[8].label` | electric motors | propulsors | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stern_block_mass.items[9].label` | bow thruster | switchboards | changed |
| ... | 86876 more changed quantities | | | |

### ticket/776-igc-opening-setback (2026-11-02)

Between `main 85f8ef9` and `this branch b402b66a`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[15].message` | distance 2.00 m from the cargo area (end space included) to any entrance or openable window >= 2.00 m (cl. 3.3.7 / 3.3.11) | hold segregated from the stern block by a gastight A-60 bulkhead (IGC 3.1.2) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[15].name` | opening setback | hold machinery segregation | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[21].message` | tank length 27.29 m / inner diameter 6.80 m = 4.02 <= 7.0 | tank length 28.29 m / inner diameter 6.80 m = 4.16 <= 7.0 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[22].message` | freeboard 3.04 m at the carried draught 2.66 m >= required 0.3 m | freeboard 2.98 m at the carried draught 2.72 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 6.14 m (fluid), max GZ 2.58 m at 29° | GM 5.98 m (fluid), max GZ 2.54 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[24].message` | GM 6.16 m (fluid), max GZ 2.57 m at 29° | GM 5.99 m (fluid), max GZ 2.53 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 12.98 m (fluid), max GZ 3.50 m at 27° | GM 12.80 m (fluid), max GZ 3.48 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 13.09 m (fluid), max GZ 3.49 m at 27° | GM 12.91 m (fluid), max GZ 3.47 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[27].message` | barge form factor at the service speed: Fn 0.192, Cp 0.951, L/B 4.97, B/T 6.09; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.95 (range 0.77 to 0.88), L/B 4.97 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.191, Cp 0.950, L/B 4.99, B/T 5.95; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.95 (range 0.77 to 0.88), L/B 4.99 (range 7.59 to 16.29) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[3].message` | freeboard 3.04 m >= required 0.3 m | freeboard 2.98 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[4].message` | cargo zone 56.59 m = LOA 88.0 - bow void 9.32 m - stern void 22.09 m | cargo zone 58.59 m = LOA 88.0 - bow void 9.32 m - stern void 20.09 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[5].message` | 2 x 1.49 m thrusters need 4.77 m across a 16.30 m beam | 2 x 1.55 m thrusters need 4.91 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[6].message` | 2 of 2 requested thrusters fit; 2 would need 4.77 m of 16.30 m beam | 2 of 2 requested thrusters fit; 2 would need 4.91 m of 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | blind distance ahead of the bow over 250 m, light (ES-TRIN 7.02(2)): lift needed 9.91 m of 6.00 m | blind distance ahead of the bow over 250 m, light (ES-TRIN 7.02(2)): lift needed 9.88 m of 6.00 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[16].message` | distance 2.00 m from the cargo area (end space included) to any entrance or openable window >= 2.00 m (cl. 3.3.7 / 3.3.11) | hold segregated from the stern block by a gastight A-60 bulkhead (IGC 3.1.2) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[16].name` | opening setback | hold machinery segregation | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[22].message` | tank length 48.29 m / inner diameter 10.05 m = 4.80 <= 7.0 | tank length 49.29 m / inner diameter 10.04 m = 4.91 <= 7.0 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[23].message` | freeboard 2.27 m at the carried draught 3.43 m >= required 0.3 m | freeboard 2.23 m at the carried draught 3.47 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[24].message` | GM 3.56 m (fluid), max GZ 1.33 m at 25° | GM 3.50 m (fluid), max GZ 1.30 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[25].message` | GM 3.56 m (fluid), max GZ 1.34 m at 25° | GM 3.50 m (fluid), max GZ 1.30 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[26].message` | GM 8.58 m (fluid), max GZ 2.87 m at 29° | GM 8.51 m (fluid), max GZ 2.86 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[27].message` | GM 8.62 m (fluid), max GZ 2.86 m at 29° | GM 8.55 m (fluid), max GZ 2.85 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[28].message` | barge form factor at the service speed: Fn 0.154, Cp 0.959, L/B 7.69, B/T 4.73; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88) | barge form factor at the service speed: Fn 0.154, Cp 0.959, L/B 7.70, B/T 4.68; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | freeboard 2.27 m >= required 0.3 m | freeboard 2.23 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].message` | cargo zone 98.59 m = LOA 130.0 - bow void 9.32 m - stern void 22.09 m | cargo zone 100.59 m = LOA 130.0 - bow void 9.32 m - stern void 20.09 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[6].message` | 2 x 2.03 m thrusters need 5.85 m across a 16.30 m beam | 2 x 2.09 m thrusters need 5.99 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[7].message` | 2 of 2 requested thrusters fit; 2 would need 5.85 m of 16.30 m beam | 2 of 2 requested thrusters fit; 2 would need 5.99 m of 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `stability.lowest_gm_condition` | Full load, departure | Full load, arrival | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[1]` | The blind distance needs 9.91 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | The blind distance needs 9.88 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[15].message` | distance 2.00 m from the cargo area (end space included) to any entrance or openable window >= 2.00 m (cl. 3.3.7 / 3.3.11) | hold segregated from the stern block by a gastight A-60 bulkhead (IGC 3.1.2) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[15].name` | opening setback | hold machinery segregation | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[21].message` | tank length 48.29 m / inner diameter 7.20 m = 6.71 <= 7.0 | tank length 49.29 m / inner diameter 7.20 m = 6.85 <= 7.0 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[22].message` | freeboard 2.27 m at the carried draught 3.43 m >= required 0.3 m | freeboard 2.24 m at the carried draught 3.46 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[23].message` | GM 5.21 m (fluid), max GZ 1.94 m at 27° | GM 5.15 m (fluid), max GZ 1.91 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[24].message` | GM 5.22 m (fluid), max GZ 1.94 m at 27° | GM 5.16 m (fluid), max GZ 1.91 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[25].message` | GM 10.51 m (fluid), max GZ 3.53 m at 30° | GM 10.48 m (fluid), max GZ 3.52 m at 30° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[26].message` | GM 10.56 m (fluid), max GZ 3.53 m at 30° | GM 10.54 m (fluid), max GZ 3.52 m at 30° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[27].message` | barge form factor at the service speed: Fn 0.154, Cp 0.959, L/B 7.29, B/T 5.00; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 7.29 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.154, Cp 0.959, L/B 7.29, B/T 4.95; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 7.29 (range 7.59 to 16.29) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[3].message` | freeboard 2.27 m >= required 0.3 m | freeboard 2.24 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[4].message` | cargo zone 98.59 m = LOA 130.0 - bow void 9.32 m - stern void 22.09 m | cargo zone 100.59 m = LOA 130.0 - bow void 9.32 m - stern void 20.09 m | changed |
| ... | 107839 more changed quantities | | | |

### ticket/779-arrangement-style (2026-11-02)

Between `main e8c9e15` and `this branch a6624f88`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep crude coastal service 90x14 | `checks[10].message` | 2 x 1.71 m engines abreast need 6.41 m across a 14.00 m beam | deckhouse 18.60 m over the machinery space x 12.40 m wide (the 14.00 m beam less a side deck each side) | changed |
| sweep crude coastal service 90x14 | `checks[10].name` | machinery fits beam | deckhouse has a footprint | changed |
| sweep crude coastal service 90x14 | `checks[11].message` | engine 1.59 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 4.50 m | 1 tier(s) of 230.6 m2 hold the 29.7 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep crude coastal service 90x14 | `checks[11].name` | machinery fits under deck | deckhouse tier count | changed |
| sweep crude coastal service 90x14 | `checks[12].message` | blind distance ahead of the bow 0.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 6.00 m | 2 x 1.71 m engines abreast need 6.41 m across a 14.00 m beam | changed |
| sweep crude coastal service 90x14 | `checks[12].name` | wheelhouse sees over cargo | machinery fits beam | changed |
| sweep crude coastal service 90x14 | `checks[13].message` | the hull floats within 10 degrees of trim (every condition) | engine 1.59 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 4.50 m | changed |
| sweep crude coastal service 90x14 | `checks[13].name` | trim in range | machinery fits under deck | changed |
| sweep crude coastal service 90x14 | `checks[13].severity` | error | warning | changed |
| sweep crude coastal service 90x14 | `checks[14].message` | barge form factor at the service speed: Fn 0.176, Cp 0.840, L/B 6.22, B/T 5.15; outside its range: Fn 0.18 (range 0.00 to 0.14), L/B 6.22 (range 7.59 to 16.29) | blind distance ahead of the bow 0.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | changed |
| sweep crude coastal service 90x14 | `checks[14].name` | resistance method in range[Deep water] | wheelhouse sees over cargo | changed |
| sweep crude coastal service 90x14 | `checks[14].ok` | False | True | changed |
| sweep crude coastal service 90x14 | `checks[14].severity` | warning | error | changed |
| sweep crude coastal service 90x14 | `checks[15].message` | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | the hull floats within 10 degrees of trim (every condition) | changed |
| sweep crude coastal service 90x14 | `checks[15].name` | coefficients are first order | trim in range | changed |
| sweep crude coastal service 90x14 | `checks[15].severity` | warning | error | changed |
| sweep crude coastal service 90x14 | `checks[16].message` | GM 5.29 m (fluid), max GZ 1.69 m at 26° | barge form factor at the service speed: Fn 0.176, Cp 0.839, L/B 6.22, B/T 5.21; outside its range: Fn 0.18 (range 0.00 to 0.14), L/B 6.22 (range 7.59 to 16.29) | changed |
| sweep crude coastal service 90x14 | `checks[16].name` | Stability — full load, departure | resistance method in range[Deep water] | changed |
| sweep crude coastal service 90x14 | `checks[16].ok` | True | False | changed |
| sweep crude coastal service 90x14 | `checks[17].message` | GM 5.31 m (fluid), max GZ 1.68 m at 26° | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | changed |
| sweep crude coastal service 90x14 | `checks[17].name` | Stability — full load, arrival | coefficients are first order | changed |
| sweep crude coastal service 90x14 | `checks[18].message` | GM 16.33 m (fluid), max GZ 3.72 m at 27° | GM 5.89 m (fluid), max GZ 1.96 m at 28° | changed |
| sweep crude coastal service 90x14 | `checks[18].name` | Stability — ballast, departure | Stability — full load, departure | changed |
| sweep crude coastal service 90x14 | `checks[19].message` | GM 16.60 m (fluid), max GZ 3.72 m at 27° | GM 5.92 m (fluid), max GZ 1.95 m at 28° | changed |
| sweep crude coastal service 90x14 | `checks[19].name` | Stability — ballast, arrival | Stability — full load, arrival | changed |
| sweep crude coastal service 90x14 | `checks[20].message` | GM 5.42 m (fluid), max GZ 1.77 m at 26° | GM 16.11 m (fluid), max GZ 3.69 m at 27° | changed |
| sweep crude coastal service 90x14 | `checks[20].name` | Stability — slack cargo tanks, worst case | Stability — ballast, departure | changed |
| sweep crude coastal service 90x14 | `checks[21].message` | absent | GM 16.37 m (fluid), max GZ 3.69 m at 27° | changed |
| sweep crude coastal service 90x14 | `checks[21].name` | absent | Stability — ballast, arrival | changed |
| sweep crude coastal service 90x14 | `checks[21].ok` | absent | True | changed |
| sweep crude coastal service 90x14 | `checks[21].severity` | absent | warning | changed |
| sweep crude coastal service 90x14 | `checks[22].message` | absent | GM 5.47 m (fluid), max GZ 1.79 m at 26° | changed |
| sweep crude coastal service 90x14 | `checks[22].name` | absent | Stability — slack cargo tanks, worst case | changed |
| sweep crude coastal service 90x14 | `checks[22].ok` | absent | True | changed |
| sweep crude coastal service 90x14 | `checks[22].severity` | absent | warning | changed |
| sweep crude coastal service 90x14 | `checks[4].message` | cargo zone 52.37 m = LOA 90.0 - bow void 7.20 m - stern void 30.43 m | cargo zone 51.21 m = LOA 90.0 - bow void 7.20 m - stern void 31.59 m | changed |
| sweep crude coastal service 90x14 | `checks[7].message` | 3 x 40 ft units abreast need 10.91 m across a 14.00 m beam | 2 x 40 ft units abreast need 7.58 m across a 14.00 m beam | changed |
| sweep crude coastal service 90x14 | `checks[8].message` | 3 units in 1 row(s) of 3; a second row adds 12.99 m to the stern block and comes straight off the cargo zone | 2 units in 1 row(s) of 2; a second row adds 12.99 m to the stern block and comes straight off the cargo zone | changed |
| sweep crude coastal service 90x14 | `stability.lowest_gm_condition` | Full load, departure | Slack cargo tanks, worst case | changed |
| sweep crude coastal service 90x14 | `stern_block_mass.deckhouse_steel.outfit` | absent | not in the mass: no outfit rate was found in a source read (spec 0011 D7); the calibration set (D11) gives one | changed |
| ... | 3069 more changed quantities | | | |

### ticket/780-rooms (2026-11-02)

Between `main b347516` and `this branch cd49d5f1`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep crude coastal service 90x14 | `checks[11].message` | 1 tier(s) of 230.6 m2 hold the 29.7 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 1 tier(s) of 230.6 m2 hold the 110.7 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep crude coastal service 90x14 | `warnings[1]` | Deckhouse stern: the tier height, the side deck and the tier limit are ESTIMATES, and the accommodation floor it holds is an interim stand-in (the floor of the 40 ft accommodation units the Option holds) until the rooms are sized from MLC A3.1 and ES-TRIN 15. A fixed wheelhouse is given the tiers its Blind Distance needs, to the stricter of ES-TRIN 7.02(2) and, on a coastal Option, SOLAS V/22.1.1: the first pass sizes the eye for a waterline at the keel, which is never too low and can add a tier; a second pass on the trimmed light waterline of the first keeps the lower tier count only if the sightline still passes. | Deckhouse stern: the tier height, the side deck and the tier limit are ESTIMATES. A fixed wheelhouse is given the tiers its Blind Distance needs, to the stricter of ES-TRIN 7.02(2) and, on a coastal Option, SOLAS V/22.1.1: the first pass sizes the eye for a waterline at the keel, which is never too low and can add a tier; a second pass on the trimmed light waterline of the first keeps the lower tier count only if the sightline still passes. | changed |
| sweep crude coastal service 90x14 | `warnings[2]` | absent | Deckhouse rooms (ES-TRIN 2025/1 Chapter 15): the galley, the work-clothes room, the washbasins, the showers and the stairway are required but the text gives no floor area, so each has a stated ESTIMATE area, marked estimate in the rooms table with its working. The cabin, communal room, toilet and corridor areas are worked from the paragraphs the table cites. | changed |
| sweep crude coastal service 90x14 | `warnings[3]` | absent | This Service Area reaches sea, so MLC 2006 Standard A3.1 sets the cabin sizes. Its text is not in the rule sources, so it is not applied: the rooms are sized to ES-TRIN 2025/1 Chapter 15, and the deckhouse floor is no smaller than the interim floor of the 40 ft accommodation units. | changed |
| sweep diesel coastal service 90x14 | `checks[11].message` | 1 tier(s) of 230.6 m2 hold the 29.7 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 1 tier(s) of 230.6 m2 hold the 110.7 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep diesel coastal service 90x14 | `warnings[1]` | Deckhouse stern: the tier height, the side deck and the tier limit are ESTIMATES, and the accommodation floor it holds is an interim stand-in (the floor of the 40 ft accommodation units the Option holds) until the rooms are sized from MLC A3.1 and ES-TRIN 15. A fixed wheelhouse is given the tiers its Blind Distance needs, to the stricter of ES-TRIN 7.02(2) and, on a coastal Option, SOLAS V/22.1.1: the first pass sizes the eye for a waterline at the keel, which is never too low and can add a tier; a second pass on the trimmed light waterline of the first keeps the lower tier count only if the sightline still passes. | Deckhouse stern: the tier height, the side deck and the tier limit are ESTIMATES. A fixed wheelhouse is given the tiers its Blind Distance needs, to the stricter of ES-TRIN 7.02(2) and, on a coastal Option, SOLAS V/22.1.1: the first pass sizes the eye for a waterline at the keel, which is never too low and can add a tier; a second pass on the trimmed light waterline of the first keeps the lower tier count only if the sightline still passes. | changed |
| sweep diesel coastal service 90x14 | `warnings[2]` | absent | Deckhouse rooms (ES-TRIN 2025/1 Chapter 15): the galley, the work-clothes room, the washbasins, the showers and the stairway are required but the text gives no floor area, so each has a stated ESTIMATE area, marked estimate in the rooms table with its working. The cabin, communal room, toilet and corridor areas are worked from the paragraphs the table cites. | changed |
| sweep diesel coastal service 90x14 | `warnings[3]` | absent | This Service Area reaches sea, so MLC 2006 Standard A3.1 sets the cabin sizes. Its text is not in the rule sources, so it is not applied: the rooms are sized to ES-TRIN 2025/1 Chapter 15, and the deckhouse floor is no smaller than the interim floor of the 40 ft accommodation units. | changed |
| sweep optional service_area | `checks[11].message` | 1 tier(s) of 230.6 m2 hold the 29.7 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 1 tier(s) of 230.6 m2 hold the 110.7 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep optional service_area | `warnings[1]` | Deckhouse stern: the tier height, the side deck and the tier limit are ESTIMATES, and the accommodation floor it holds is an interim stand-in (the floor of the 40 ft accommodation units the Option holds) until the rooms are sized from MLC A3.1 and ES-TRIN 15. A fixed wheelhouse is given the tiers its Blind Distance needs, to the stricter of ES-TRIN 7.02(2) and, on a coastal Option, SOLAS V/22.1.1: the first pass sizes the eye for a waterline at the keel, which is never too low and can add a tier; a second pass on the trimmed light waterline of the first keeps the lower tier count only if the sightline still passes. | Deckhouse stern: the tier height, the side deck and the tier limit are ESTIMATES. A fixed wheelhouse is given the tiers its Blind Distance needs, to the stricter of ES-TRIN 7.02(2) and, on a coastal Option, SOLAS V/22.1.1: the first pass sizes the eye for a waterline at the keel, which is never too low and can add a tier; a second pass on the trimmed light waterline of the first keeps the lower tier count only if the sightline still passes. | changed |
| sweep optional service_area | `warnings[2]` | Bulk GM is first-order (assumed lightship KG); cargo-shift/angle-of-repose not modelled — confirm with a full intact-stability booklet. | Deckhouse rooms (ES-TRIN 2025/1 Chapter 15): the galley, the work-clothes room, the washbasins, the showers and the stairway are required but the text gives no floor area, so each has a stated ESTIMATE area, marked estimate in the rooms table with its working. The cabin, communal room, toilet and corridor areas are worked from the paragraphs the table cites. | changed |
| sweep optional service_area | `warnings[3]` | absent | This Service Area reaches sea, so MLC 2006 Standard A3.1 sets the cabin sizes. Its text is not in the rule sources, so it is not applied: the rooms are sized to ES-TRIN 2025/1 Chapter 15, and the deckhouse floor is no smaller than the interim floor of the 40 ft accommodation units. | changed |
| sweep optional service_area | `warnings[4]` | absent | Bulk GM is first-order (assumed lightship KG); cargo-shift/angle-of-repose not modelled — confirm with a full intact-stability booklet. | changed |

### ticket/822-cargo-vent-mast (2026-11-02)

Between `main 8e3675c` and `this branch 31ddf416`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_distance_to_accommodation_m` | absent | 63.988 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_distance_to_openings_m` | absent | 60.988 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_exit_above_deck_m` | absent | 4.43666666667 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_exit_above_keel_m` | absent | 10.1366666667 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_exit_above_working_area_m` | absent | 0.7 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_exit_governed_by` | absent | dome_top | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_mast_distance_met` | absent | True | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_mast_distance_target_m` | absent | 6 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_mast_lowerable` | absent | False | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_mast_notes[0]` | absent | ADN 9.3.1.22.3: the height of the outlet above the deck may be reduced where nothing stands, no work is done and signs mark a radius of 1.00 m round it; this is not modelled. | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_mast_x_m` | absent | 78.88 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_working_area` | absent | weather_shield | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_working_area_top_m` | absent | 9.43666666667 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_distance_to_accommodation_m` | absent | 105.988 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_distance_to_openings_m` | absent | 102.988 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_exit_above_deck_m` | absent | 8.22761590787 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_exit_above_keel_m` | absent | 13.9276159079 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_exit_above_working_area_m` | absent | 1.22047980428 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_exit_governed_by` | absent | dome_top | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_mast_distance_met` | absent | True | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_mast_distance_target_m` | absent | 6 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_mast_lowerable` | absent | False | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_mast_notes[0]` | absent | ADN 9.3.1.22.3: the height of the outlet above the deck may be reduced where nothing stands, no work is done and signs mark a radius of 1.00 m round it; this is not modelled. | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_mast_x_m` | absent | 120.88 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_working_area` | absent | weather_shield | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_working_area_top_m` | absent | 12.7071361036 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_distance_to_accommodation_m` | absent | 105.988 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_distance_to_openings_m` | absent | 102.988 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_exit_above_deck_m` | absent | 4.93168378545 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_exit_above_keel_m` | absent | 10.6316837854 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_exit_above_working_area_m` | absent | 0.732865735208 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_exit_governed_by` | absent | dome_top | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_mast_distance_met` | absent | True | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_mast_distance_target_m` | absent | 6 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_mast_lowerable` | absent | False | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_mast_notes[0]` | absent | ADN 9.3.1.22.3: the height of the outlet above the deck may be reduced where nothing stands, no work is done and signs mark a radius of 1.00 m round it; this is not modelled. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_mast_x_m` | absent | 120.88 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_working_area` | absent | weather_shield | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.vent_working_area_top_m` | absent | 9.89881805024 | changed |
| sweep default depth gas 90x14 | `results.vent_distance_to_accommodation_m` | absent | 61.208 | changed |
| ... | 3064 more changed quantities | | | |

### ticket/850-adn-river-stack (2026-11-03)

Between `main 5575bfb` and `this branch 6e179850`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.54 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 2.84 m of 6.00 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[21].message` | tank length 28.29 m / inner diameter 6.80 m = 4.16 <= 7.0 | tank length 28.29 m / inner diameter 6.20 m = 4.56 <= 7.0 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[22].message` | freeboard 2.98 m at the carried draught 2.72 m >= required 0.3 m | freeboard 3.28 m at the carried draught 2.42 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 5.97 m (fluid), max GZ 2.54 m at 29° | GM 7.01 m (fluid), max GZ 2.91 m at 30° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[24].message` | GM 5.99 m (fluid), max GZ 2.53 m at 29° | GM 7.03 m (fluid), max GZ 2.91 m at 30° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 12.78 m (fluid), max GZ 3.48 m at 28° | GM 14.03 m (fluid), max GZ 3.61 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 12.89 m (fluid), max GZ 3.47 m at 27° | GM 14.16 m (fluid), max GZ 3.61 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[27].message` | barge form factor at the service speed: Fn 0.191, Cp 0.950, L/B 4.99, B/T 5.95; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.95 (range 0.77 to 0.88), L/B 4.99 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.192, Cp 0.955, L/B 4.93, B/T 6.69; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 4.93 (range 7.59 to 16.29) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[3].message` | freeboard 2.98 m >= required 0.3 m | freeboard 3.28 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[5].message` | 2 x 1.55 m thrusters need 4.91 m across a 16.30 m beam | 2 x 1.49 m thrusters need 4.77 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[6].message` | 2 of 2 requested thrusters fit; 2 would need 4.91 m of 16.30 m beam | 2 of 2 requested thrusters fit; 2 would need 4.77 m of 16.30 m beam | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.sections[6].section` | T 639x9.5+170x17 | T 638x9.5+170x17 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `structure.purchase.sections[9].section` | T 639x9.5+80x8 | T 638x9.5+80x8 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | blind distance ahead of the bow over 250 m, light (ES-TRIN 7.02(2)): lift needed 9.88 m of 6.00 m | blind distance ahead of the bow over 250 m, light (ES-TRIN 7.02(2)): lift needed 8.93 m of 6.00 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[22].message` | tank length 49.29 m / inner diameter 10.04 m = 4.91 <= 7.0 | tank length 49.29 m / inner diameter 9.43 m = 5.23 <= 7.0 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[23].message` | freeboard 2.23 m at the carried draught 3.47 m >= required 0.3 m | freeboard 2.50 m at the carried draught 3.20 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[24].message` | GM 3.50 m (fluid), max GZ 1.30 m at 25° | GM 4.12 m (fluid), max GZ 1.68 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[25].message` | GM 3.50 m (fluid), max GZ 1.30 m at 25° | GM 4.12 m (fluid), max GZ 1.69 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[26].message` | GM 8.50 m (fluid), max GZ 2.86 m at 29° | GM 9.23 m (fluid), max GZ 3.00 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[27].message` | GM 8.54 m (fluid), max GZ 2.85 m at 29° | GM 9.28 m (fluid), max GZ 2.99 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[28].message` | barge form factor at the service speed: Fn 0.154, Cp 0.959, L/B 7.70, B/T 4.68; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88) | barge form factor at the service speed: Fn 0.154, Cp 0.962, L/B 7.65, B/T 5.07; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | freeboard 2.23 m >= required 0.3 m | freeboard 2.50 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[6].message` | 2 x 2.09 m thrusters need 5.99 m across a 16.30 m beam | 2 x 2.03 m thrusters need 5.85 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[7].message` | 2 of 2 requested thrusters fit; 2 would need 5.99 m of 16.30 m beam | 2 of 2 requested thrusters fit; 2 would need 5.85 m of 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `stability.lowest_gm_condition` | Full load, arrival | Full load, departure | changed |
| sweep CN-derived liquid 2 (130x16.3) | `structure.purchase.sections[5].section` | T 639x9.5+160x16 | T 638x9.5+160x16 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `structure.purchase.sections[6].section` | T 400x9.0+120x12 | T 400x9.0+140x14 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `structure.purchase.sections[8].section` | T 639x9.5+80x8 | T 638x9.5+80x8 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[1]` | The blind distance needs 9.88 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | The blind distance needs 8.93 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `arrangement.feasible` | True | False | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[10].message` | 2 x 40 ft units beside a 6.40 m wheelhouse need 14.88 m of 17.20 m beam | wheelhouse 6.40 m wide on a 17.20 m beam | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[10].name` | accom beside wheelhouse | wheelhouse fits beam | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[10].severity` | warning | error | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[11].message` | 2 x 1.90 m gensets abreast need 6.80 m across a 17.20 m beam | 2 x 40 ft units beside a 6.40 m wheelhouse need 14.88 m of 17.20 m beam | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[11].name` | gensets fit beam | accom beside wheelhouse | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[11].severity` | error | warning | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].message` | genset 2.89 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 5.70 m | 2 x 1.90 m gensets abreast need 6.80 m across a 17.20 m beam | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].name` | gensets fit under deck | gensets fit beam | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].severity` | warning | error | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.30 m of 6.00 m | genset 2.89 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 5.70 m | changed |
| ... | 130033 more changed quantities | | | |

### ticket/892-mlc-rooms (2026-11-03)

Between `main 07533c1` and `this branch bdd170f4`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep bauxite coastal service 60x10 | `checks[11].message` | 1 tier(s) of 131.2 m2 hold the 110.7 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 2 tier(s) of 131.2 m2 hold the 162.0 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep bauxite coastal service 60x10 | `checks[14].message` | blind distance ahead of the bow 98.1 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | tier height 2.60 m less 0.50 m for deck structure and overhead services (ESTIMATE) = 2.10 m clear >= 2.03 m headroom (MLC 2006 A3.1.6(a)) | changed |
| sweep bauxite coastal service 60x10 | `checks[14].name` | wheelhouse sees over cargo | deckhouse clear height | changed |
| sweep bauxite coastal service 60x10 | `checks[15].message` | the hull floats within 10 degrees of trim (every condition) | blind distance ahead of the bow 36.9 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | changed |
| sweep bauxite coastal service 60x10 | `checks[15].name` | trim in range | wheelhouse sees over cargo | changed |
| sweep bauxite coastal service 60x10 | `checks[16].message` | intact GM 1.56 m >= 0.15 m at the reported cargo 1242 t, draught 3.34 m (first-order; cargo KG of the full hold; KG_light @0.5D) | the hull floats within 10 degrees of trim (every condition) | changed |
| sweep bauxite coastal service 60x10 | `checks[16].name` | intact gm at reported cargo | trim in range | changed |
| sweep bauxite coastal service 60x10 | `checks[16].severity` | warning | error | changed |
| sweep bauxite coastal service 60x10 | `checks[17].message` | bluff-barge fit at the service speed: Fn 0.215, Cp 1.046, L/B 5.81, B/T 2.49; outside its range: Cp 1.05 (range 0.85 to 1.00) | intact GM 1.48 m >= 0.15 m at the reported cargo 1242 t, draught 3.37 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep bauxite coastal service 60x10 | `checks[17].name` | resistance method in range[Deep water] | intact gm at reported cargo | changed |
| sweep bauxite coastal service 60x10 | `checks[17].ok` | False | True | changed |
| sweep bauxite coastal service 60x10 | `checks[18].message` | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | bluff-barge fit at the service speed: Fn 0.215, Cp 1.020, L/B 5.82, B/T 2.53; outside its range: Cp 1.02 (range 0.85 to 1.00) | changed |
| sweep bauxite coastal service 60x10 | `checks[18].name` | coefficients are first order | resistance method in range[Deep water] | changed |
| sweep bauxite coastal service 60x10 | `checks[18].ok` | True | False | changed |
| sweep bauxite coastal service 60x10 | `checks[19].message` | GM 1.44 m (fluid), max GZ 0.00 m at 0° — fails: Trim within the solver's range 10.000 < 10.0 | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | changed |
| sweep bauxite coastal service 60x10 | `checks[19].name` | Stability — full load, departure | coefficients are first order | changed |
| sweep bauxite coastal service 60x10 | `checks[19].ok` | False | True | changed |
| sweep bauxite coastal service 60x10 | `checks[20].message` | GM 1.41 m (fluid), max GZ 0.00 m at 0° — fails: Trim within the solver's range 10.000 < 10.0 | GM 1.37 m (fluid), max GZ 0.00 m at 0° — fails: Trim within the solver's range 10.000 < 10.0 | changed |
| sweep bauxite coastal service 60x10 | `checks[20].name` | Stability — full load, arrival | Stability — full load, departure | changed |
| sweep bauxite coastal service 60x10 | `checks[21].message` | GM 5.16 m (fluid), max GZ 1.64 m at 25° | GM 1.35 m (fluid), max GZ 0.00 m at 0° — fails: Trim within the solver's range 10.000 < 10.0 | changed |
| sweep bauxite coastal service 60x10 | `checks[21].name` | Stability — ballast, departure | Stability — full load, arrival | changed |
| sweep bauxite coastal service 60x10 | `checks[21].ok` | True | False | changed |
| sweep bauxite coastal service 60x10 | `checks[22].message` | GM 5.16 m (fluid), max GZ 1.63 m at 25° | GM 4.69 m (fluid), max GZ 1.55 m at 25° | changed |
| sweep bauxite coastal service 60x10 | `checks[22].name` | Stability — ballast, arrival | Stability — ballast, departure | changed |
| sweep bauxite coastal service 60x10 | `checks[23].message` | absent | GM 4.68 m (fluid), max GZ 1.54 m at 25° | changed |
| sweep bauxite coastal service 60x10 | `checks[23].name` | absent | Stability — ballast, arrival | changed |
| sweep bauxite coastal service 60x10 | `checks[23].ok` | absent | True | changed |
| sweep bauxite coastal service 60x10 | `checks[23].severity` | absent | warning | changed |
| sweep bauxite coastal service 60x10 | `checks[3].message` | freeboard 0.70 m >= required 0.3 m | freeboard 0.74 m >= required 0.3 m | changed |
| sweep bauxite coastal service 60x10 | `warnings[3]` | This Service Area reaches sea, so MLC 2006 Standard A3.1 sets the cabin sizes. Its text is not in the rule sources, so it is not applied: the rooms are sized to ES-TRIN 2025/1 Chapter 15, and the deckhouse floor is no smaller than the interim floor of the 40 ft accommodation units. | This Service Area reaches sea, so each room is sized to the greater of MLC 2006 Standard A3.1 (as amended, 2022 consolidated text) and ES-TRIN 2025/1 Chapter 15; the rooms table names the governing source of each. No exemption is applied: not those for ships under 3,000 GT or 200 GT, nor the coastal-trade relaxation of the hospital. The day rooms and the hospital have ESTIMATE areas, as the text gives none. | changed |
| sweep crude coastal service 60x10 | `checks[11].message` | 1 tier(s) of 131.2 m2 hold the 110.7 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 2 tier(s) of 131.2 m2 hold the 162.0 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep crude coastal service 60x10 | `checks[14].message` | blind distance ahead of the bow 0.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | tier height 2.60 m less 0.50 m for deck structure and overhead services (ESTIMATE) = 2.10 m clear >= 2.03 m headroom (MLC 2006 A3.1.6(a)) | changed |
| sweep crude coastal service 60x10 | `checks[14].name` | wheelhouse sees over cargo | deckhouse clear height | changed |
| sweep crude coastal service 60x10 | `checks[15].message` | the hull floats within 10 degrees of trim (every condition) | blind distance ahead of the bow 0.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | changed |
| sweep crude coastal service 60x10 | `checks[15].name` | trim in range | wheelhouse sees over cargo | changed |
| sweep crude coastal service 60x10 | `checks[16].message` | barge form factor at the service speed: Fn 0.219, Cp 0.835, L/B 5.63, B/T 4.52; outside its range: Fn 0.22 (range 0.00 to 0.14), L/B 5.63 (range 7.59 to 16.29) | the hull floats within 10 degrees of trim (every condition) | changed |
| sweep crude coastal service 60x10 | `checks[16].name` | resistance method in range[Deep water] | trim in range | changed |
| sweep crude coastal service 60x10 | `checks[16].ok` | False | True | changed |
| sweep crude coastal service 60x10 | `checks[16].severity` | warning | error | changed |
| sweep crude coastal service 60x10 | `checks[17].message` | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | barge form factor at the service speed: Fn 0.219, Cp 0.837, L/B 5.64, B/T 4.45; outside its range: Fn 0.22 (range 0.00 to 0.14), L/B 5.64 (range 7.59 to 16.29) | changed |
| ... | 1564 more changed quantities | | | |

### ticket/919-insulation-inputs-5-density-96 (2026-11-07)

Between `main e2bf630` and `this branch 6f2a50d2`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep default depth gas 90x14 | `checks[22].message` | freeboard 5.34 m at the carried draught 2.36 m >= required 0.3 m | freeboard 5.32 m at the carried draught 2.38 m >= required 0.3 m | changed |
| sweep default depth gas 90x14 | `checks[23].message` | GM 3.67 m (fluid), max GZ 1.84 m at 37° | GM 3.62 m (fluid), max GZ 1.83 m at 37° | changed |
| sweep default depth gas 90x14 | `checks[24].message` | GM 3.68 m (fluid), max GZ 1.82 m at 36° | GM 3.63 m (fluid), max GZ 1.81 m at 37° | changed |
| sweep default depth gas 90x14 | `checks[25].message` | GM 5.33 m (fluid), max GZ 1.76 m at 25° | GM 5.24 m (fluid), max GZ 1.75 m at 25° | changed |
| sweep default depth gas 90x14 | `checks[26].message` | GM 7.11 m (fluid), max GZ 2.63 m at 34° | GM 5.27 m (fluid), max GZ 1.74 m at 25° | changed |
| sweep default depth gas 90x14 | `checks[27].message` | barge form factor at the service speed: Fn 0.186, Cp 0.964, L/B 5.56, B/T 5.87; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 5.56 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.186, Cp 0.964, L/B 5.57, B/T 5.83; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 5.57 (range 7.59 to 16.29) | changed |
| sweep default depth gas 90x14 | `checks[3].message` | freeboard 5.34 m >= required 0.3 m | freeboard 5.32 m >= required 0.3 m | changed |
| sweep downflooding opening gas 90x11.4 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.00 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.99 m of 6.00 m | changed |
| sweep downflooding opening gas 90x11.4 | `checks[22].message` | freeboard 3.21 m at the carried draught 1.79 m >= required 0.3 m | freeboard 3.20 m at the carried draught 1.80 m >= required 0.3 m | changed |
| sweep downflooding opening gas 90x11.4 | `checks[23].message` | GM 3.57 m (fluid), max GZ 1.65 m at 33° | GM 3.52 m (fluid), max GZ 1.64 m at 33° | changed |
| sweep downflooding opening gas 90x11.4 | `checks[24].message` | GM 3.59 m (fluid), max GZ 1.64 m at 33° | GM 3.54 m (fluid), max GZ 1.63 m at 33° | changed |
| sweep downflooding opening gas 90x11.4 | `checks[25].message` | GM 6.93 m (fluid), max GZ 2.00 m at 26° | GM 6.80 m (fluid), max GZ 1.98 m at 27° | changed |
| sweep downflooding opening gas 90x11.4 | `checks[26].message` | GM 7.02 m (fluid), max GZ 1.99 m at 26° | GM 6.88 m (fluid), max GZ 1.98 m at 26° | changed |
| sweep downflooding opening gas 90x11.4 | `checks[27].message` | barge form factor at the service speed: Fn 0.182, Cp 0.971, L/B 7.18, B/T 6.31; outside its range: Fn 0.18 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88), L/B 7.18 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.182, Cp 0.970, L/B 7.18, B/T 6.26; outside its range: Fn 0.18 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88), L/B 7.18 (range 7.59 to 16.29) | changed |
| sweep downflooding opening gas 90x11.4 | `checks[30].message` | boil-off 124 kg/h <= gas use 125 kg/h at the service speed | boil-off 124 kg/h <= gas use 126 kg/h at the service speed | changed |
| sweep downflooding opening gas 90x11.4 | `checks[3].message` | freeboard 3.21 m >= required 0.3 m | freeboard 3.20 m >= required 0.3 m | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.conditions[0].criteria[1].name` | Area 0–31.9° | Area 0–31.7° | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.conditions[0].criteria[2].name` | Area 30–31.9° | Area 30–31.7° | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.conditions[1].criteria[1].name` | Area 0–32.1° | Area 0–31.9° | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.conditions[1].criteria[2].name` | Area 30–32.1° | Area 30–31.9° | changed |
| sweep downflooding opening gas 90x11.4 | `stability.conditions[0].criteria[1].name` | Area 0–31.9° | Area 0–31.7° | changed |
| sweep downflooding opening gas 90x11.4 | `stability.conditions[0].criteria[2].name` | Area 30–31.9° | Area 30–31.7° | changed |
| sweep downflooding opening gas 90x11.4 | `stability.conditions[1].criteria[1].name` | Area 0–32.1° | Area 0–31.9° | changed |
| sweep downflooding opening gas 90x11.4 | `stability.conditions[1].criteria[2].name` | Area 30–32.1° | Area 30–31.9° | changed |
| sweep gas cargo LNG | `checks[22].message` | freeboard 3.53 m at the carried draught 1.97 m >= required 0.3 m | freeboard 3.52 m at the carried draught 1.98 m >= required 0.3 m | changed |
| sweep gas cargo LNG | `checks[23].message` | GM 5.45 m (fluid), max GZ 2.25 m at 31° | GM 5.39 m (fluid), max GZ 2.23 m at 31° | changed |
| sweep gas cargo LNG | `checks[24].message` | GM 5.48 m (fluid), max GZ 2.24 m at 31° | GM 5.41 m (fluid), max GZ 2.22 m at 31° | changed |
| sweep gas cargo LNG | `checks[25].message` | GM 6.89 m (fluid), max GZ 2.09 m at 25° | GM 6.79 m (fluid), max GZ 2.08 m at 25° | changed |
| sweep gas cargo LNG | `checks[26].message` | GM 6.86 m (fluid), max GZ 2.09 m at 25° | GM 6.76 m (fluid), max GZ 2.08 m at 25° | changed |
| sweep gas cargo LNG | `checks[27].message` | barge form factor at the service speed: Fn 0.164, Cp 0.967, L/B 5.78, B/T 7.06; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88), L/B 5.78 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.164, Cp 0.967, L/B 5.79, B/T 7.01; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88), L/B 5.79 (range 7.59 to 16.29) | changed |
| sweep gas cargo LNG | `checks[3].message` | freeboard 3.53 m >= required 0.3 m | freeboard 3.52 m >= required 0.3 m | changed |
| sweep gas cargo LNG pushed | `checks[13].message` | freeboard 2.69 m at the carried draught 3.31 m >= required 0.3 m | freeboard 2.67 m at the carried draught 3.33 m >= required 0.3 m | changed |
| sweep gas cargo LNG pushed | `checks[14].message` | GM 1.50 m (fluid), max GZ 0.85 m at 28° | GM 1.47 m (fluid), max GZ 0.83 m at 28° | changed |
| sweep gas cargo LNG pushed | `checks[15].message` | GM 1.50 m (fluid), max GZ 0.85 m at 28° | GM 1.47 m (fluid), max GZ 0.83 m at 28° | changed |
| sweep gas cargo LNG pushed | `checks[16].message` | GM 7.12 m (fluid), max GZ 2.66 m at 34° | GM 6.93 m (fluid), max GZ 2.62 m at 34° | changed |
| sweep gas cargo LNG pushed | `checks[17].message` | GM 7.12 m (fluid), max GZ 2.66 m at 34° | GM 6.93 m (fluid), max GZ 2.62 m at 34° | changed |
| sweep gas cargo LNG pushed | `checks[18].message` | GM 9.88 m (fluid), max GZ 2.35 m at 21° — warning, not a failure: angle of max GZ 21 < 25 (IS Code 2.2.3) with no ballast; every other criterion holds. To sail light, take 647 t of ballast (the Ballast, departure condition meets every criterion) | GM 9.52 m (fluid), max GZ 2.31 m at 21° — warning, not a failure: angle of max GZ 21 < 25 (IS Code 2.2.3) with no ballast; every other criterion holds. To sail light, take 647 t of ballast (the Ballast, departure condition meets every criterion) | changed |
| sweep gas cargo LNG pushed | `checks[19].message` | barge form factor at the service speed: Fn 0.177, Cp 0.969, L/B 6.12, B/T 4.23; outside its range: Fn 0.18 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88), L/B 6.12 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.177, Cp 0.969, L/B 6.12, B/T 4.20; outside its range: Fn 0.18 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88), L/B 6.12 (range 7.59 to 16.29) | changed |
| sweep gas cargo LNG pushed | `checks[3].message` | freeboard 2.69 m >= required 0.3 m | freeboard 2.67 m >= required 0.3 m | changed |
| sweep gas cargo LNG pushed | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 494 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 967 kW, L_S 15.2 m taken as the pusher length, B_S 8.0 m). | Coupling force between the pusher and the pushed craft: 496 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 971 kW, L_S 15.3 m taken as the pusher length, B_S 8.1 m). | changed |
| ... | 24789 more changed quantities | | | |

### ticket/919-insulation-inputs (2026-11-07)

Between `main 669689c` and `this branch 6e74e34d`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep optional tank_insulation_conductivity_w_per_mk | `checks[30].message` | boil-off 193 kg/h > gas use 141 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | boil-off 385 kg/h > gas use 141 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | changed |
| sweep optional tank_insulation_density_kg_m3 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.78 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.77 m of 6.00 m | changed |
| sweep optional tank_insulation_density_kg_m3 | `checks[22].message` | freeboard 3.69 m at the carried draught 2.31 m >= required 0.3 m | freeboard 3.66 m at the carried draught 2.34 m >= required 0.3 m | changed |
| sweep optional tank_insulation_density_kg_m3 | `checks[23].message` | GM 2.02 m (fluid), max GZ 1.27 m at 37° | GM 1.96 m (fluid), max GZ 1.26 m at 37° | changed |
| sweep optional tank_insulation_density_kg_m3 | `checks[24].message` | GM 2.02 m (fluid), max GZ 1.26 m at 37° | GM 1.96 m (fluid), max GZ 1.24 m at 37° | changed |
| sweep optional tank_insulation_density_kg_m3 | `checks[25].message` | GM 5.19 m (fluid), max GZ 1.67 m at 26° | GM 4.99 m (fluid), max GZ 1.64 m at 27° | changed |
| sweep optional tank_insulation_density_kg_m3 | `checks[26].message` | GM 5.24 m (fluid), max GZ 1.66 m at 26° | GM 5.03 m (fluid), max GZ 1.63 m at 26° | changed |
| sweep optional tank_insulation_density_kg_m3 | `checks[27].message` | barge form factor at the service speed: Fn 0.164, Cp 0.969, L/B 8.82, B/T 4.90; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88) | barge form factor at the service speed: Fn 0.164, Cp 0.969, L/B 8.83, B/T 4.84; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88) | changed |
| sweep optional tank_insulation_density_kg_m3 | `checks[3].message` | freeboard 3.69 m >= required 0.3 m | freeboard 3.66 m >= required 0.3 m | changed |
| sweep optional tank_insulation_conductivity_w_per_mk | `boil_off.boil_off_kg_per_h` | 192.52894703 | 385.05789406 | +100 % |
| sweep optional tank_insulation_conductivity_w_per_mk | `boil_off.conductivity_w_per_mk` | 0.026 | 0.052 | +100 % |
| sweep optional tank_insulation_conductivity_w_per_mk | `boil_off.heat_leak_kw` | 27.3695942282 | 54.7391884564 | +100 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[3].trim_m` | -0.493075960514 | -0.454656255212 | +7.79 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[3].trim_m` | -0.493075960514 | -0.454656255212 | +7.79 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[2].trim_m` | -0.609147265904 | -0.57049143461 | +6.35 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[2].trim_m` | -0.609147265904 | -0.57049143461 | +6.35 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[0].trim_m` | 0.528243258035 | 0.559984755364 | +6.01 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[0].trim_m` | 0.528243258035 | 0.559984755364 | +6.01 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[2].draught_fwd_m` | 1.0089006165 | 1.06031734393 | +5.1 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[2].draught_fwd_m` | 1.0089006165 | 1.06031734393 | +5.1 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[1].trim_m` | 0.636789620629 | 0.668314639188 | +4.95 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[1].trim_m` | 0.636789620629 | 0.668314639188 | +4.95 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[3].draught_fwd_m` | 1.05095211389 | 1.10223118851 | +4.88 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[3].draught_fwd_m` | 1.05095211389 | 1.10223118851 | +4.88 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[3].criteria[5].value` | 5.24232466832 | 5.03336507649 | -3.99 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[3].gm_fluid_m` | 5.24232466832 | 5.03336507649 | -3.99 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[3].criteria[5].value` | 5.24232466832 | 5.03336507649 | -3.99 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[3].gm_fluid_m` | 5.24232466832 | 5.03336507649 | -3.99 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[3].gm_solid_m` | 5.28568728846 | 5.07568916142 | -3.97 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[3].gm_solid_m` | 5.28568728846 | 5.07568916142 | -3.97 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[2].criteria[5].value` | 5.19418941943 | 4.98918365033 | -3.95 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[2].gm_fluid_m` | 5.19418941943 | 4.98918365033 | -3.95 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[2].criteria[5].value` | 5.19418941943 | 4.98918365033 | -3.95 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[2].gm_fluid_m` | 5.19418941943 | 4.98918365033 | -3.95 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[2].gm_solid_m` | 5.23695711886 | 5.03094078372 | -3.93 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[2].gm_solid_m` | 5.23695711886 | 5.03094078372 | -3.93 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[3].gz[1][1]` | 0.0907118971405 | 0.0871633066162 | -3.91 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[3].gz[1][1]` | 0.0907118971405 | 0.0871633066162 | -3.91 % |
| sweep optional tank_insulation_density_kg_m3 | `loading_conditions.conditions[3].gz[2][1]` | 0.181529696725 | 0.174430522723 | -3.91 % |
| sweep optional tank_insulation_density_kg_m3 | `stability.conditions[3].gz[2][1]` | 0.181529696725 | 0.174430522723 | -3.91 % |
| ... | 674 more changed quantities | | | |

### ticket/926-coastal-igc-default (2026-11-06)

Between `main 5ee9e06` and `this branch dc7aed83`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep gas coastal-and-river 110x11.4 | `checks[14].message` | blind distance ahead of the bow 153.9 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | blind distance ahead of the bow 154.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[23].message` | freeboard 2.55 m at the carried draught 3.45 m >= required 0.3 m | freeboard 2.56 m at the carried draught 3.44 m >= required 0.3 m | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[24].message` | GM 0.66 m (fluid), max GZ 0.55 m at 34° | GM 0.67 m (fluid), max GZ 0.55 m at 34° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[25].message` | GM 0.65 m (fluid), max GZ 0.54 m at 34° | GM 0.66 m (fluid), max GZ 0.55 m at 34° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[26].message` | GM 4.29 m (fluid), max GZ 1.45 m at 27° | GM 4.34 m (fluid), max GZ 1.46 m at 27° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[27].message` | GM 4.32 m (fluid), max GZ 1.44 m at 26° | GM 4.37 m (fluid), max GZ 1.45 m at 26° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[28].message` | barge form factor at the service speed: Fn 0.161, Cp 0.956, L/B 9.09, B/T 3.29; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), B/T 3.29 (range 4.05 to 8.12) | barge form factor at the service speed: Fn 0.161, Cp 0.956, L/B 9.09, B/T 3.30; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), B/T 3.30 (range 4.05 to 8.12) | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[3].message` | freeboard 2.55 m >= required 0.3 m | freeboard 2.56 m >= required 0.3 m | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[1].gz[56][1]` | 0.00754692586604 | 0.0141602060329 | +87.6 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[1].gz[56][1]` | 0.00754692586604 | 0.0141602060329 | +87.6 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[0].gz[56][1]` | 0.0165217213693 | 0.0231622300366 | +40.2 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[0].gz[56][1]` | 0.0165217213693 | 0.0231622300366 | +40.2 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[0].gz[57][1]` | -0.0198260632711 | -0.0132381428353 | +33.2 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[0].gz[57][1]` | -0.0198260632711 | -0.0132381428353 | +33.2 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[1].gz[57][1]` | -0.0291391489482 | -0.0225786002629 | +22.5 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[1].gz[57][1]` | -0.0291391489482 | -0.0225786002629 | +22.5 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[1].gz[55][1]` | 0.0437195857693 | 0.0503822673382 | +15.2 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[1].gz[55][1]` | 0.0437195857693 | 0.0503822673382 | +15.2 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[0].gz[55][1]` | 0.0523559337831 | 0.0590457059127 | +12.8 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[0].gz[55][1]` | 0.0523559337831 | 0.0590457059127 | +12.8 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[0].gz[58][1]` | -0.0566407370272 | -0.0501086224229 | +11.5 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[0].gz[58][1]` | -0.0566407370272 | -0.0501086224229 | +11.5 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[1].gz[58][1]` | -0.066291670923 | -0.0597870756464 | +9.81 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[1].gz[58][1]` | -0.066291670923 | -0.0597870756464 | +9.81 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[1].gz[54][1]` | 0.0793288844212 | 0.0860375221126 | +8.46 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[1].gz[54][1]` | 0.0793288844212 | 0.0860375221126 | +8.46 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[0].gz[54][1]` | 0.0876269283223 | 0.0943625250089 | +7.69 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[0].gz[54][1]` | 0.0876269283223 | 0.0943625250089 | +7.69 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[0].gz[59][1]` | -0.0938782790604 | -0.0874050869141 | +6.9 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[0].gz[59][1]` | -0.0938782790604 | -0.0874050869141 | +6.9 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[1].gz[59][1]` | -0.103866349113 | -0.0974208272861 | +6.21 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[1].gz[59][1]` | -0.103866349113 | -0.0974208272861 | +6.21 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[1].gz[53][1]` | 0.114321554541 | 0.121072579944 | +5.91 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[1].gz[53][1]` | 0.114321554541 | 0.121072579944 | +5.91 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[0].gz[53][1]` | 0.12228175618 | 0.129059616539 | +5.54 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[0].gz[53][1]` | 0.12228175618 | 0.129059616539 | +5.54 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[0].gz[60][1]` | -0.131497065549 | -0.125085817027 | +4.88 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[0].gz[60][1]` | -0.131497065549 | -0.125085817027 | +4.88 % |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.conditions[1].gz[52][1]` | 0.148640618678 | 0.155430331313 | +4.57 % |
| sweep gas coastal-and-river 110x11.4 | `stability.conditions[1].gz[52][1]` | 0.148640618678 | 0.155430331313 | +4.57 % |
| ... | 780 more changed quantities | | | |

### ticket/929-crew-mode-b (2026-11-05)

Between `main 960b606` and `this branch d6636191`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep gas river-only deckhouse 140x29 | `checks[9].message` | 4 tier(s) of 488.6 m2 hold the 57.7 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 4 tier(s) of 488.6 m2 hold the 63.4 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |

### ticket/935-damage-search-2 (2026-11-08)

Between `main c2d51c9` and `this branch 806827af`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep gas coastal-and-river 110x11.4 | `checks[14].message` | blind distance ahead of the bow 154.6 m <= 220 m, light (limit from the Rule Sets of the stack: solas/V.22.1.1/blind-zone-light); lift used 0.00 m of 0.00 m | blind distance ahead of the bow 158.5 m <= 220 m, light (limit from the Rule Sets of the stack: solas/V.22.1.1/blind-zone-light); lift used 0.00 m of 0.00 m | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[22].message` | tank length 40.08 m / inner diameter 9.62 m = 4.17 <= 7.0 | tank length 40.08 m / inner diameter 6.62 m = 6.05 <= 7.0 | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[23].message` | freeboard 2.59 m at the carried draught 3.41 m >= required 0.3 m | freeboard 3.87 m at the carried draught 2.13 m >= required 0.3 m | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[24].message` | GM 0.80 m (fluid), max GZ 0.64 m at 34° | GM 2.73 m (fluid), max GZ 1.57 m at 39° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[25].message` | GM 0.79 m (fluid), max GZ 0.63 m at 34° | GM 2.74 m (fluid), max GZ 1.56 m at 39° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[26].message` | GM 4.79 m (fluid), max GZ 1.64 m at 28° | GM 6.58 m (fluid), max GZ 1.86 m at 25° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[27].message` | GM 4.83 m (fluid), max GZ 1.63 m at 27° | GM 6.66 m (fluid), max GZ 1.86 m at 25° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[28].message` | barge form factor at the service speed: Fn 0.161, Cp 0.956, L/B 9.08, B/T 3.33; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), B/T 3.33 (range 4.05 to 8.12) | barge form factor at the service speed: Fn 0.164, Cp 0.972, L/B 8.78, B/T 5.31; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88) | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[31].message` | boil-off 285 kg/h > gas use 146 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | boil-off 199 kg/h > gas use 135 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[3].message` | freeboard 2.59 m >= required 0.3 m | freeboard 3.87 m >= required 0.3 m | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[9].message` | 4 tier(s): 2 for rooms (97.1 m2 each, holding the 172.6 m2 of accommodation floor) and 2 for access (24.6 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 2 tier(s) for rooms (97.1 m2 each, holding the 172.6 m2 of accommodation floor); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[0].kind` | double_bottom_ballast | wing_ballast | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[0].name` | DB1P | WB1P | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[1].kind` | double_bottom_ballast | wing_ballast | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[1].name` | DB1S | WB1S | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[2].kind` | double_bottom_ballast | wing_ballast | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[2].name` | DB2P | WB2P | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[3].kind` | double_bottom_ballast | wing_ballast | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[3].name` | DB2S | WB2S | changed |
| sweep gas coastal-and-river 110x11.4 | `stability.lowest_gm_condition` | Full load, arrival | Full load, departure | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[10].region` | cargo zone | end zones | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[11].member` | WEB_FRAME: Side | WEB_FRAME: Deck transverse frame | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[11].region` | end zones |  | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[12].member` | WEB_FRAME: Deck transverse frame | TRANSVERSAL_BULKHEAD | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[13].member` | TRANSVERSAL_BULKHEAD | SHELL | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[13].region` |  | end plating | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[14].centre_m[0]` | 0 | absent | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[14].centre_m[1]` | 0 | absent | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[14].centre_m[2]` | 5.85 | absent | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[14].items` | 1 | absent | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[14].member` | SHELL | absent | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[14].ordered_t` | 0.3087405 | absent | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[14].region` | end plating | absent | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[14].rule_net_t` | 0.3087405 | absent | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[6].member` | SHELL: Inner bottom shell | SHELL: Inner side shell | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[7].member` | LONGITUDINAL: Centerline girder | DECK: Platform deck | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[8].member` | LONGITUDINAL: Side girder | WEB_FRAME: General web-frame | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[9].member` | WEB_FRAME: Floor frame | WEB_FRAME: Side | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.groups.members[9].region` |  | cargo zone | changed |
| sweep gas coastal-and-river 110x11.4 | `structure.purchase.plates[8].bought_m2` | absent | 288 | changed |
| ... | 904 more changed quantities | | | |

### ticket/935-tanks-along (2026-11-08)

Between `main bc28adf` and `this branch 106ceaa8`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep gas coastal-and-river 110x11.4 | `checks[14].message` | blind distance ahead of the bow 158.5 m <= 220 m, light (limit from the Rule Sets of the stack: solas/V.22.1.1/blind-zone-light); lift used 0.00 m of 0.00 m | blind distance ahead of the bow 198.9 m <= 220 m, light (limit from the Rule Sets of the stack: solas/V.22.1.1/blind-zone-light); lift used 0.00 m of 0.00 m | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[22].message` | tank length 40.08 m / inner diameter 6.62 m = 6.05 <= 7.0 | tank length 19.04 m / inner diameter 8.77 m = 2.17 <= 7.0 | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[23].message` | freeboard 3.87 m at the carried draught 2.13 m >= required 0.3 m | freeboard 3.27 m at the carried draught 2.73 m >= required 0.3 m | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[24].message` | GM 2.73 m (fluid), max GZ 1.57 m at 39° | GM 1.43 m (fluid), max GZ 1.08 m at 36° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[25].message` | GM 2.74 m (fluid), max GZ 1.56 m at 39° | GM 1.42 m (fluid), max GZ 1.07 m at 36° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[26].message` | GM 6.58 m (fluid), max GZ 1.86 m at 25° | GM 5.04 m (fluid), max GZ 1.56 m at 25° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[27].message` | GM 6.66 m (fluid), max GZ 1.86 m at 25° | GM 3.61 m (fluid), max GZ 1.25 m at 25° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[28].message` | barge form factor at the service speed: Fn 0.164, Cp 0.972, L/B 8.78, B/T 5.31; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.97 (range 0.77 to 0.88) | barge form factor at the service speed: Fn 0.163, Cp 0.964, L/B 8.92, B/T 4.15; outside its range: Fn 0.16 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88) | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[31].message` | boil-off 199 kg/h > gas use 135 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | boil-off 246 kg/h > gas use 140 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[3].message` | freeboard 3.87 m >= required 0.3 m | freeboard 3.27 m >= required 0.3 m | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[9].message` | 2 tier(s) for rooms (97.1 m2 each, holding the 172.6 m2 of accommodation floor); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 3 tier(s): 2 for rooms (97.1 m2 each, holding the 172.6 m2 of accommodation floor) and 1 for access (24.6 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[4].kind` | peak_ballast | wing_ballast | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[4].name` | FP1C | WB3P | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[4].side` | centre | port | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[5].capacity_m3` | absent | 47.579126395 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[5].capacity_t` | absent | 47.579126395 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[5].kind` | absent | wing_ballast | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[5].lcg_m` | absent | 69.637 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[5].name` | absent | WB3S | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[5].side` | absent | starboard | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[5].tcg_m` | absent | 5.51157080127 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[5].vcg_m` | absent | 3 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[6].capacity_m3` | absent | 45.3179760103 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[6].capacity_t` | absent | 45.3179760103 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[6].kind` | absent | wing_ballast | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[6].lcg_m` | absent | 90.179 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[6].name` | absent | WB4P | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[6].side` | absent | port | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[6].tcg_m` | absent | -5.51157080127 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[6].vcg_m` | absent | 3 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[7].capacity_m3` | absent | 45.3179760103 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[7].capacity_t` | absent | 45.3179760103 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[7].kind` | absent | wing_ballast | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[7].lcg_m` | absent | 90.179 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[7].name` | absent | WB4S | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[7].side` | absent | starboard | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[7].tcg_m` | absent | 5.51157080127 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[7].vcg_m` | absent | 3 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[8].capacity_m3` | absent | 342 | changed |
| sweep gas coastal-and-river 110x11.4 | `loading_conditions.ballast_tanks[8].capacity_t` | absent | 342 | changed |
| ... | 931 more changed quantities | | | |

### ticket/943-openings (2026-11-07)

Between `main f719f16` and `this branch ef5327df`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep bauxite coastal service 60x10 | `checks[11].message` | 2 tier(s): 2 for rooms (91.8 m2 each, holding the 162.0 m2 of accommodation floor) and 0 for access (0.0 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 2 tier(s) for rooms (91.8 m2 each, holding the 162.0 m2 of accommodation floor); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep crude coastal service 60x10 | `checks[11].message` | 2 tier(s): 2 for rooms (91.8 m2 each, holding the 162.0 m2 of accommodation floor) and 0 for access (0.0 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 2 tier(s) for rooms (91.8 m2 each, holding the 162.0 m2 of accommodation floor); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep crude coastal service 90x14 | `checks[11].message` | 1 tier(s): 1 for rooms (182.0 m2 each, holding the 162.0 m2 of accommodation floor) and 0 for access (0.0 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 1 tier(s) for rooms (182.0 m2 each, holding the 162.0 m2 of accommodation floor); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep diesel coastal service 90x14 | `checks[11].message` | 1 tier(s): 1 for rooms (182.0 m2 each, holding the 162.0 m2 of accommodation floor) and 0 for access (0.0 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 1 tier(s) for rooms (182.0 m2 each, holding the 162.0 m2 of accommodation floor); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep optional deckhouse_openings | `checks[11].message` | 1 tier(s): 1 for rooms (77.7 m2 each, holding the 57.7 m2 of accommodation floor) and 0 for access (0.0 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 1 tier(s) for rooms (77.7 m2 each, holding the 57.7 m2 of accommodation floor); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep optional service_area | `checks[11].message` | 1 tier(s): 1 for rooms (182.0 m2 each, holding the 162.0 m2 of accommodation floor) and 0 for access (0.0 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 1 tier(s) for rooms (182.0 m2 each, holding the 162.0 m2 of accommodation floor); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |

### ticket/943-sized-tiers (2026-11-07)

Between `main 732d2d4` and `this branch 8494ce8d`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep bauxite coastal service 60x10 | `checks[10].message` | deckhouse 15.62 m over the machinery space x 8.40 m wide (the 10.00 m beam less a side deck each side) | deckhouse 10.93 m over the machinery space x 8.40 m wide (the 10.00 m beam less a side deck each side) | changed |
| sweep bauxite coastal service 60x10 | `checks[11].message` | 2 tier(s) of 131.2 m2 hold the 162.0 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 2 tier(s): 2 for rooms (91.8 m2 each, holding the 162.0 m2 of accommodation floor) and 0 for access (0.0 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep bauxite coastal service 60x10 | `checks[15].message` | blind distance ahead of the bow 36.9 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | blind distance ahead of the bow 35.6 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | changed |
| sweep bauxite coastal service 60x10 | `checks[17].message` | intact GM 1.48 m >= 0.15 m at the reported cargo 1242 t, draught 3.37 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 1.51 m >= 0.15 m at the reported cargo 1242 t, draught 3.35 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep bauxite coastal service 60x10 | `checks[18].message` | bluff-barge fit at the service speed: Fn 0.215, Cp 1.020, L/B 5.82, B/T 2.53; outside its range: Cp 1.02 (range 0.85 to 1.00) | bluff-barge fit at the service speed: Fn 0.215, Cp 1.046, L/B 5.82, B/T 2.48; outside its range: Cp 1.05 (range 0.85 to 1.00) | changed |
| sweep bauxite coastal service 60x10 | `checks[20].message` | GM 1.37 m (fluid), max GZ 0.00 m at 0° — fails: Trim within the solver's range 10.000 < 10.0 | GM 1.39 m (fluid), max GZ 0.00 m at 0° — fails: Trim within the solver's range 10.000 < 10.0 | changed |
| sweep bauxite coastal service 60x10 | `checks[21].message` | GM 1.35 m (fluid), max GZ 0.00 m at 0° — fails: Trim within the solver's range 10.000 < 10.0 | GM 1.37 m (fluid), max GZ 0.00 m at 0° — fails: Trim within the solver's range 10.000 < 10.0 | changed |
| sweep bauxite coastal service 60x10 | `checks[22].message` | GM 4.69 m (fluid), max GZ 1.55 m at 25° | GM 4.91 m (fluid), max GZ 1.59 m at 25° | changed |
| sweep bauxite coastal service 60x10 | `checks[23].message` | GM 4.68 m (fluid), max GZ 1.54 m at 25° | GM 4.90 m (fluid), max GZ 1.57 m at 25° | changed |
| sweep bauxite coastal service 60x10 | `checks[3].message` | freeboard 0.74 m >= required 0.3 m | freeboard 0.69 m >= required 0.3 m | changed |
| sweep crude coastal service 60x10 | `checks[10].message` | deckhouse 15.62 m over the machinery space x 8.40 m wide (the 10.00 m beam less a side deck each side) | deckhouse 10.93 m over the machinery space x 8.40 m wide (the 10.00 m beam less a side deck each side) | changed |
| sweep crude coastal service 60x10 | `checks[11].message` | 2 tier(s) of 131.2 m2 hold the 162.0 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 2 tier(s): 2 for rooms (91.8 m2 each, holding the 162.0 m2 of accommodation floor) and 0 for access (0.0 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep crude coastal service 60x10 | `checks[17].message` | barge form factor at the service speed: Fn 0.219, Cp 0.837, L/B 5.64, B/T 4.45; outside its range: Fn 0.22 (range 0.00 to 0.14), L/B 5.64 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.219, Cp 0.836, L/B 5.64, B/T 4.49; outside its range: Fn 0.22 (range 0.00 to 0.14), L/B 5.64 (range 7.59 to 16.29) | changed |
| sweep crude coastal service 60x10 | `checks[19].message` | GM 2.69 m (fluid), max GZ 1.30 m at 33° | GM 2.77 m (fluid), max GZ 1.32 m at 33° | changed |
| sweep crude coastal service 60x10 | `checks[20].message` | GM 2.70 m (fluid), max GZ 1.28 m at 33° | GM 2.78 m (fluid), max GZ 1.30 m at 33° | changed |
| sweep crude coastal service 60x10 | `checks[21].message` | GM 4.55 m (fluid), max GZ 1.52 m at 25° | GM 4.75 m (fluid), max GZ 1.55 m at 25° | changed |
| sweep crude coastal service 60x10 | `checks[22].message` | GM 4.54 m (fluid), max GZ 1.51 m at 25° | GM 4.75 m (fluid), max GZ 1.54 m at 25° | changed |
| sweep crude coastal service 60x10 | `checks[23].message` | GM 2.57 m (fluid), max GZ 1.24 m at 32° | GM 2.65 m (fluid), max GZ 1.26 m at 32° | changed |
| sweep crude coastal service 90x14 | `checks[10].message` | deckhouse 18.60 m over the machinery space x 12.40 m wide (the 14.00 m beam less a side deck each side) | deckhouse 14.68 m over the machinery space x 12.40 m wide (the 14.00 m beam less a side deck each side) | changed |
| sweep crude coastal service 90x14 | `checks[11].message` | 1 tier(s) of 230.6 m2 hold the 162.0 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 1 tier(s): 1 for rooms (182.0 m2 each, holding the 162.0 m2 of accommodation floor) and 0 for access (0.0 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep crude coastal service 90x14 | `checks[17].message` | barge form factor at the service speed: Fn 0.176, Cp 0.839, L/B 6.22, B/T 5.21; outside its range: Fn 0.18 (range 0.00 to 0.14), L/B 6.22 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.176, Cp 0.839, L/B 6.22, B/T 5.22; outside its range: Fn 0.18 (range 0.00 to 0.14), L/B 6.22 (range 7.59 to 16.29) | changed |
| sweep crude coastal service 90x14 | `checks[19].message` | GM 5.89 m (fluid), max GZ 1.96 m at 28° | GM 5.92 m (fluid), max GZ 1.96 m at 29° | changed |
| sweep crude coastal service 90x14 | `checks[20].message` | GM 5.92 m (fluid), max GZ 1.95 m at 28° | GM 5.94 m (fluid), max GZ 1.95 m at 28° | changed |
| sweep crude coastal service 90x14 | `checks[21].message` | GM 16.11 m (fluid), max GZ 3.69 m at 27° | GM 16.26 m (fluid), max GZ 3.71 m at 27° | changed |
| sweep crude coastal service 90x14 | `checks[22].message` | GM 16.37 m (fluid), max GZ 3.69 m at 27° | GM 16.53 m (fluid), max GZ 3.71 m at 27° | changed |
| sweep crude coastal service 90x14 | `checks[23].message` | GM 5.47 m (fluid), max GZ 1.79 m at 26° | GM 5.49 m (fluid), max GZ 1.79 m at 26° | changed |
| sweep diesel coastal service 90x14 | `checks[10].message` | deckhouse 18.60 m over the machinery space x 12.40 m wide (the 14.00 m beam less a side deck each side) | deckhouse 14.68 m over the machinery space x 12.40 m wide (the 14.00 m beam less a side deck each side) | changed |
| sweep diesel coastal service 90x14 | `checks[11].message` | 1 tier(s) of 230.6 m2 hold the 162.0 m2 of accommodation floor and, for a fixed wheelhouse, lift the eye over the cargo; over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | 1 tier(s): 1 for rooms (182.0 m2 each, holding the 162.0 m2 of accommodation floor) and 0 for access (0.0 m2 each, lifting the wheelhouse eye over the cargo); over 4 tiers is a tall house over a short machinery space (ESTIMATE limit) | changed |
| sweep diesel coastal service 90x14 | `checks[17].message` | barge form factor at the service speed: Fn 0.176, Cp 0.837, L/B 6.21, B/T 5.33; outside its range: Fn 0.18 (range 0.00 to 0.14), L/B 6.21 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.176, Cp 0.837, L/B 6.21, B/T 5.35; outside its range: Fn 0.18 (range 0.00 to 0.14), L/B 6.21 (range 7.59 to 16.29) | changed |
| sweep diesel coastal service 90x14 | `checks[19].message` | GM 5.48 m (fluid), max GZ 1.80 m at 26° | GM 5.51 m (fluid), max GZ 1.80 m at 26° | changed |
| sweep diesel coastal service 90x14 | `checks[20].message` | GM 5.50 m (fluid), max GZ 1.79 m at 26° | GM 5.53 m (fluid), max GZ 1.79 m at 26° | changed |
| sweep diesel coastal service 90x14 | `checks[21].message` | GM 16.11 m (fluid), max GZ 3.69 m at 27° | GM 16.26 m (fluid), max GZ 3.71 m at 27° | changed |
| sweep diesel coastal service 90x14 | `checks[22].message` | GM 16.37 m (fluid), max GZ 3.69 m at 27° | GM 16.53 m (fluid), max GZ 3.71 m at 27° | changed |
| sweep diesel coastal service 90x14 | `checks[23].message` | GM 5.61 m (fluid), max GZ 1.88 m at 27° | GM 5.64 m (fluid), max GZ 1.89 m at 27° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[14].message` | blind distance ahead of the bow 154.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | blind distance ahead of the bow 155.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[23].message` | freeboard 2.56 m at the carried draught 3.44 m >= required 0.3 m | freeboard 2.62 m at the carried draught 3.38 m >= required 0.3 m | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[24].message` | GM 0.67 m (fluid), max GZ 0.55 m at 34° | GM 0.83 m (fluid), max GZ 0.66 m at 34° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[25].message` | GM 0.66 m (fluid), max GZ 0.55 m at 34° | GM 0.82 m (fluid), max GZ 0.65 m at 34° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[26].message` | GM 4.34 m (fluid), max GZ 1.46 m at 27° | GM 4.97 m (fluid), max GZ 1.67 m at 28° | changed |
| sweep gas coastal-and-river 110x11.4 | `checks[27].message` | GM 4.37 m (fluid), max GZ 1.45 m at 26° | GM 5.02 m (fluid), max GZ 1.66 m at 27° | changed |
| ... | 5807 more changed quantities | | | |

### ticket/989-blind-distance-by-rule-set (2026-11-07)

Between `main 61ee374` and `this branch e6659d13`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration meb-dcb23-ptich | `formation.notes[3]` | The tug's view over the barges needs 8.94 m of wheelhouse lift; the tug gives 6.00 m. The Blind Distance light is 1458.4 m, more than 250 m (ES-TRIN 7.02(2)). | The tug's view over the barges needs 8.94 m of wheelhouse lift; the tug gives 6.00 m. The Blind Distance light is 1458.4 m, more than 250 m (limit from the Rule Sets of the stack). | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.55 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 1.55 m of 6.00 m | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 2.36 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 2.36 m of 6.00 m | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 2.32 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 2.32 m of 6.00 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 2.84 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 2.84 m of 6.00 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | blind distance ahead of the bow over 250 m, light (ES-TRIN 7.02(2)): lift needed 8.93 m of 6.00 m | blind distance ahead of the bow over 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen): lift needed 8.93 m of 6.00 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[14].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.56 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 4.56 m of 6.00 m | changed |
| sweep atb notch 100x20 | `formation.notes[2]` | The tug's view over the barges needs 6.06 m of wheelhouse lift; the tug gives 6.00 m. The Blind Distance light is 255.8 m, more than 250 m (ES-TRIN 7.02(2)). | The tug's view over the barges needs 6.06 m of wheelhouse lift; the tug gives 6.00 m. The Blind Distance light is 255.8 m, more than 250 m (limit from the Rule Sets of the stack). | changed |
| sweep bauxite coastal service 60x10 | `checks[15].message` | blind distance ahead of the bow 35.6 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | blind distance ahead of the bow 35.6 m <= 120 m, light (limit from the Rule Sets of the stack: solas/V.22.1.1/blind-zone-light); lift used 0.00 m of 0.00 m | changed |
| sweep bauxite coastal service 60x10 | `sightline.limit_laden_m` | absent | 120 | changed |
| sweep box self-propelled 60x10 | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.03 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 0.03 m of 6.00 m | changed |
| sweep box self-propelled 90x14 | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.56 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 1.56 m of 6.00 m | changed |
| sweep crude coastal service 60x10 | `checks[15].message` | blind distance ahead of the bow 0.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | blind distance ahead of the bow 0.0 m <= 120 m, light (limit from the Rule Sets of the stack: solas/V.22.1.1/blind-zone-light); lift used 0.00 m of 0.00 m | changed |
| sweep crude coastal service 60x10 | `sightline.limit_laden_m` | absent | 120 | changed |
| sweep crude coastal service 90x14 | `checks[15].message` | blind distance ahead of the bow 0.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | blind distance ahead of the bow 0.0 m <= 180 m, light (limit from the Rule Sets of the stack: solas/V.22.1.1/blind-zone-light); lift used 0.00 m of 0.00 m | changed |
| sweep crude coastal service 90x14 | `sightline.limit_laden_m` | absent | 180 | changed |
| sweep crude self-propelled 60x10 | `checks[12].message` | blind distance ahead of the bow 0.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 6.00 m | blind distance ahead of the bow 0.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 0.00 m of 6.00 m | changed |
| sweep crude self-propelled 90x14 | `checks[12].message` | blind distance ahead of the bow 0.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 6.00 m | blind distance ahead of the bow 0.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 0.00 m of 6.00 m | changed |
| sweep default depth dry bulk 90x14 | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.58 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 1.58 m of 6.00 m | changed |
| sweep default depth gas 90x14 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.66 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 4.66 m of 6.00 m | changed |
| sweep default depth liquid 90x14 | `checks[12].message` | blind distance ahead of the bow 0.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 6.00 m | blind distance ahead of the bow 0.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 0.00 m of 6.00 m | changed |
| sweep diesel coastal service 90x14 | `checks[15].message` | blind distance ahead of the bow 0.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 0.00 m | blind distance ahead of the bow 0.0 m <= 180 m, light (limit from the Rule Sets of the stack: solas/V.22.1.1/blind-zone-light); lift used 0.00 m of 0.00 m | changed |
| sweep diesel coastal service 90x14 | `sightline.limit_laden_m` | absent | 180 | changed |
| sweep downflooding opening gas 90x11.4 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.99 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 3.99 m of 6.00 m | changed |
| sweep gas IGC_2G 60x10 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.22 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 3.22 m of 6.00 m | changed |
| sweep gas IGC_2G 90x14 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.59 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 5.59 m of 6.00 m | changed |
| sweep gas IGC_2G_EXACT 60x10 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.22 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 3.22 m of 6.00 m | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.59 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 5.59 m of 6.00 m | changed |
| sweep gas cargo LNG | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.52 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 5.52 m of 6.00 m | changed |
| sweep gas cargo LNG pushed | `formation.notes[3]` | The tug's view over the barges needs 16.72 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | The tug's view over the barges needs 16.72 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (limit from the Rule Sets of the stack: at most 250 m). | changed |
| sweep gas cargo LNG_ethane | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.52 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 5.52 m of 6.00 m | changed |
| sweep gas cargo LNG_ethane pushed | `formation.notes[3]` | The tug's view over the barges needs 16.73 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | The tug's view over the barges needs 16.73 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (limit from the Rule Sets of the stack: at most 250 m). | changed |
| sweep gas cargo LPG_butane | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.60 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 5.60 m of 6.00 m | changed |
| sweep gas cargo LPG_butane pushed | `formation.notes[3]` | The tug's view over the barges needs 13.10 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | The tug's view over the barges needs 13.10 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (limit from the Rule Sets of the stack: at most 250 m). | changed |
| sweep gas cargo LPG_mix | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.60 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 5.60 m of 6.00 m | changed |
| sweep gas cargo LPG_mix pushed | `formation.notes[3]` | The tug's view over the barges needs 13.10 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | The tug's view over the barges needs 13.10 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (limit from the Rule Sets of the stack: at most 250 m). | changed |
| sweep gas cargo LPG_propane | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.60 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 5.60 m of 6.00 m | changed |
| sweep gas cargo LPG_propane pushed | `formation.notes[3]` | The tug's view over the barges needs 14.53 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | The tug's view over the barges needs 14.53 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (limit from the Rule Sets of the stack: at most 250 m). | changed |
| sweep gas carriage LPG_butane fully_pressurised | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.80 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 4.80 m of 6.00 m | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.79 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 4.79 m of 6.00 m | changed |
| ... | 182 more changed quantities | | | |

### ticket/990-eye-height (2026-11-07)

Between `main 3559dc1` and `this branch de5df87d`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration meb-dcb23-ptich | `formation.notes[3]` | The tug's view over the barges needs 9.09 m of wheelhouse lift; the tug gives 6.00 m. The Blind Distance light is 1935.1 m, more than 250 m (ES-TRIN 7.02(2)). | The tug's view over the barges needs 8.94 m of wheelhouse lift; the tug gives 6.00 m. The Blind Distance light is 1458.4 m, more than 250 m (ES-TRIN 7.02(2)). | changed |
| sweep atb notch 100x20 | `formation.notes[2]` | The tug's view over the barges needs 6.21 m of wheelhouse lift; the tug gives 6.00 m. The Blind Distance light is 272.6 m, more than 250 m (ES-TRIN 7.02(2)). | The tug's view over the barges needs 6.06 m of wheelhouse lift; the tug gives 6.00 m. The Blind Distance light is 255.8 m, more than 250 m (ES-TRIN 7.02(2)). | changed |
| sweep gas cargo LNG pushed | `formation.notes[3]` | The tug's view over the barges needs 16.91 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | The tug's view over the barges needs 16.76 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | changed |
| sweep gas cargo LNG_ethane pushed | `formation.notes[3]` | The tug's view over the barges needs 16.92 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | The tug's view over the barges needs 16.77 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | changed |
| sweep gas cargo LPG_butane pushed | `formation.notes[3]` | The tug's view over the barges needs 13.25 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | The tug's view over the barges needs 13.10 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | changed |
| sweep gas cargo LPG_mix pushed | `formation.notes[3]` | The tug's view over the barges needs 13.25 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | The tug's view over the barges needs 13.10 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | changed |
| sweep gas cargo LPG_propane pushed | `formation.notes[3]` | The tug's view over the barges needs 14.68 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | The tug's view over the barges needs 14.53 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | changed |
| sweep gas channel 60x10 | `formation.notes[3]` | The tug's view over the barges needs 9.58 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | The tug's view over the barges needs 9.43 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | changed |
| sweep gas channel 90x14 | `formation.notes[3]` | The tug's view over the barges needs 16.92 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | The tug's view over the barges needs 16.77 m of wheelhouse lift; the tug gives 6.00 m. At that height the barges hide the water ahead (ES-TRIN 7.02(2): at most 250 m). | changed |
| sweep hull shipd bulbs 80 m | `formation.notes[3]` | The tug's view over the barges needs 6.31 m of wheelhouse lift; the tug gives 6.00 m. The Blind Distance light is 287.6 m, more than 250 m (ES-TRIN 7.02(2)). | The tug's view over the barges needs 6.16 m of wheelhouse lift; the tug gives 6.00 m. The Blind Distance light is 268.3 m, more than 250 m (ES-TRIN 7.02(2)). | changed |
| sweep gas channel 60x10 | `formation.sightline.blind_distance_laden_m` | 28719.5644766 | 3237.86319653 | -88.7 % |
| calibration meb-dcb23-ptich | `formation.sightline.blind_distance_light_m` | 1935.09115235 | 1458.44199288 | -24.6 % |
| calibration danube-barge-77 | `formation.sightline.lift_needed_m` | 2.12835010377 | 1.97835010377 | -7.05 % |
| calibration danube-barge-77 | `formation.sightline.lift_used_m` | 2.12835010377 | 1.97835010377 | -7.05 % |
| sweep hull shipd bulbs 80 m | `formation.sightline.blind_distance_light_m` | 287.550313707 | 268.309179102 | -6.69 % |
| sweep crude pushed 60x10 | `formation.sightline.lift_needed_m` | 2.38570800347 | 2.23570800347 | -6.29 % |
| sweep crude pushed 60x10 | `formation.sightline.lift_used_m` | 2.38570800347 | 2.23570800347 | -6.29 % |
| sweep atb notch 100x20 | `formation.sightline.blind_distance_light_m` | 272.587856781 | 255.770727292 | -6.17 % |
| calibration amaggi-box-2000 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration canal-box-200x35x12-imt201 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration canal-box-200x35x12-imt205 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration canal-box-200x35x12-pb2012 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration canal-box-200x35x12-rci250 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration canal-box-200x35x13-cby252 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration canal-box-200x35x13-cby400 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration canal-box-200x35x13-cby433 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration canal-box-200x35x13-pb2352 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration cargill-amazon-jumbo | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration danube-barge-77 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration dsb-holdbarge-1997-76.5 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration europa-iib-1635ou | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration europa-iib-rdb06 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration hidrovia-lhg-3200 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration jeffboat-am2100 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration mcdonough-195x35x12 | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration meb-dcb23-ptich | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration meb-dcb24-pola | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| calibration meb-rdb12-samarskaya | `formation.sightline.eye_lowered_above_water_m` | 2.5 | 2.65 | +6 % |
| ... | 379 more changed quantities | | | |

### ticket/991-air-draft-bridge-limit (2026-11-07)

Between `main 970fd84` and `this branch 230cbb49`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep optional bridge_clearance_m | `warnings[2]` | absent | The light air draft 10.45 m (laden 9.60 m) is over the bridge limit 9.10 m by 1.35 m (typed input bridge_clearance_m). The highest point is the vent mast exit, 11.58 m above the keel. The vessel cannot pass under a bridge of that clearance. The wheelhouse of a tug is not counted for a pushed or ATB design. | changed |

### ticket/992-defaults (2026-11-08)

Between `main a0d17bb` and `this branch 300a1d06`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 2.84 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 2.85 m of 6.00 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[22].message` | freeboard 3.28 m at the carried draught 2.42 m >= required 0.3 m | freeboard 3.33 m at the carried draught 2.37 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 7.01 m (fluid), max GZ 2.91 m at 30° | GM 7.28 m (fluid), max GZ 3.01 m at 30° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[24].message` | GM 7.03 m (fluid), max GZ 2.91 m at 30° | GM 7.31 m (fluid), max GZ 3.01 m at 30° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 14.03 m (fluid), max GZ 3.61 m at 27° | GM 14.92 m (fluid), max GZ 3.74 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 14.16 m (fluid), max GZ 3.61 m at 27° | GM 15.07 m (fluid), max GZ 3.73 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[27].message` | barge form factor at the service speed: Fn 0.192, Cp 0.955, L/B 4.93, B/T 6.69; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 4.93 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.193, Cp 0.956, L/B 4.92, B/T 6.83; outside its range: Fn 0.19 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 4.92 (range 7.59 to 16.29) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[3].message` | freeboard 3.28 m >= required 0.3 m | freeboard 3.33 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.vent_working_area` | weather_shield | tank_top | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | blind distance ahead of the bow over 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen): lift needed 8.93 m of 6.00 m | blind distance ahead of the bow over 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen): lift needed 10.52 m of 6.00 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[22].message` | tank length 49.29 m / inner diameter 9.43 m = 5.23 <= 7.0 | tank length 49.29 m / inner diameter 10.42 m = 4.73 <= 7.0 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[23].message` | freeboard 2.50 m at the carried draught 3.20 m >= required 0.3 m | freeboard 2.12 m at the carried draught 3.58 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[24].message` | GM 4.12 m (fluid), max GZ 1.68 m at 26° | GM 3.35 m (fluid), max GZ 1.18 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[25].message` | GM 4.12 m (fluid), max GZ 1.69 m at 26° | GM 3.35 m (fluid), max GZ 1.18 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[26].message` | GM 9.23 m (fluid), max GZ 3.00 m at 29° | GM 8.73 m (fluid), max GZ 2.93 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[27].message` | GM 9.28 m (fluid), max GZ 2.99 m at 29° | GM 8.77 m (fluid), max GZ 2.93 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[28].message` | barge form factor at the service speed: Fn 0.154, Cp 0.962, L/B 7.65, B/T 5.07; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88) | barge form factor at the service speed: Fn 0.154, Cp 0.958, L/B 7.72, B/T 4.54; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | freeboard 2.50 m >= required 0.3 m | freeboard 2.12 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[6].message` | 2 x 2.03 m thrusters need 5.85 m across a 16.30 m beam | 2 x 2.09 m thrusters need 5.99 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[7].message` | 2 of 2 requested thrusters fit; 2 would need 5.85 m of 16.30 m beam | 2 of 2 requested thrusters fit; 2 would need 5.99 m of 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.vent_working_area` | weather_shield | tank_top | changed |
| sweep CN-derived liquid 2 (130x16.3) | `sightline.blind_distance_laden_m` | 790.926389712 | float:inf | changed |
| sweep CN-derived liquid 2 (130x16.3) | `sightline.blind_distance_light_m` | 918.760740978 | float:inf | changed |
| sweep CN-derived liquid 2 (130x16.3) | `stability.lowest_gm_condition` | Full load, departure | Full load, arrival | changed |
| sweep CN-derived liquid 2 (130x16.3) | `structure.purchase.sections[6].section` | T 400x9.0+140x14 | T 400x9.0+110x11 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[1]` | The blind distance needs 8.93 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | The blind distance needs 10.52 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[14].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen); lift used 4.56 m of 6.00 m | blind distance ahead of the bow over 250 m, light (limit from the Rule Sets of the stack: es-trin/7.02(2)/blind-zone-unladen): lift needed 10.45 m of 6.00 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[14].ok` | True | False | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[1].message` | No arrangement passes every check on this hull. The closest one is shown. It fails: tank_length_over_diameter. | No arrangement passes every check on this hull. The closest one is shown. It fails: wheelhouse_sees_over_cargo. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[22].message` | tank length 49.29 m / inner diameter 6.65 m = 7.41 <= 7.0 | tank length 49.29 m / inner diameter 10.32 m = 4.78 <= 7.0 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[22].ok` | False | True | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[23].message` | freeboard 2.65 m at the carried draught 3.05 m >= required 0.3 m | freeboard 2.29 m at the carried draught 3.41 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[24].message` | GM 6.09 m (fluid), max GZ 2.46 m at 28° | GM 4.36 m (fluid), max GZ 1.58 m at 25° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[25].message` | GM 6.10 m (fluid), max GZ 2.47 m at 28° | GM 4.36 m (fluid), max GZ 1.59 m at 25° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[26].message` | GM 12.05 m (fluid), max GZ 3.72 m at 30° | GM 10.54 m (fluid), max GZ 3.32 m at 29° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[27].message` | GM 12.12 m (fluid), max GZ 3.71 m at 30° | GM 10.59 m (fluid), max GZ 3.32 m at 29° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[28].message` | barge form factor at the service speed: Fn 0.155, Cp 0.964, L/B 7.22, B/T 5.62; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 7.22 (range 7.59 to 16.29) | barge form factor at the service speed: Fn 0.154, Cp 0.960, L/B 7.28, B/T 5.03; outside its range: Fn 0.15 (range 0.00 to 0.14), Cp 0.96 (range 0.77 to 0.88), L/B 7.28 (range 7.59 to 16.29) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[4].message` | freeboard 2.65 m >= required 0.3 m | freeboard 2.29 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[6].message` | 2 x 1.89 m thrusters need 5.58 m across a 17.20 m beam | 2 x 2.03 m thrusters need 5.85 m across a 17.20 m beam | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[7].message` | 2 of 2 requested thrusters fit; 2 would need 5.58 m of 17.20 m beam | 2 of 2 requested thrusters fit; 2 would need 5.85 m of 17.20 m beam | changed |
| ... | 103596 more changed quantities | | | |

### ticket/994-collision-bulkhead (2026-11-20)

Between `main ef36c07` and `this branch 875adec7`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration amaggi-box-2000 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration amaggi-box-2000 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x25x12-pb2230 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x25x12-pb2230 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x25x12-pb2230 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x12-cby222 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x12-cby222 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x12-cby222 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x12-imt201 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x12-imt201 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x12-imt201 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x12-imt205 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x12-imt205 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x12-imt205 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x12-pb2012 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x12-pb2012 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x12-pb2012 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x12-rci250 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x12-rci250 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x12-rci250 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x13-cby252 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x13-cby252 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x13-cby252 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x13-cby400 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x13-cby400 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x13-cby400 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x13-cby433 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x13-cby433 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x13-cby433 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration canal-box-200x35x13-pb2352 | `geometry.collision_bulkhead_from_fp_m` | absent | 2.4384 | changed |
| calibration canal-box-200x35x13-pb2352 | `geometry.collision_bulkhead_x_m` | absent | 58.0416 | changed |
| calibration canal-box-200x35x13-pb2352 | `geometry.forward_perpendicular_x_m` | absent | 60.48 | changed |
| calibration cargill-amazon-jumbo | `geometry.collision_bulkhead_from_fp_m` | absent | 2.44 | changed |
| calibration cargill-amazon-jumbo | `geometry.collision_bulkhead_x_m` | absent | 58.08 | changed |
| calibration cargill-amazon-jumbo | `geometry.forward_perpendicular_x_m` | absent | 60.52 | changed |
| calibration danube-barge-77 | `geometry.collision_bulkhead_from_fp_m` | absent | 3.08 | changed |
| calibration danube-barge-77 | `geometry.collision_bulkhead_x_m` | absent | 73.44 | changed |
| calibration danube-barge-77 | `geometry.forward_perpendicular_x_m` | absent | 76.52 | changed |
| calibration dsb-holdbarge-1997-76.5 | `geometry.collision_bulkhead_from_fp_m` | absent | 3.06 | changed |
| ... | 10697 more changed quantities | | | |

### rename/open-vessel-designer (2026-10-30)

Between `main 26d5710` and `this branch 124893fb`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep optional rule_sets | `result` | fill: warning: Option 'sweep optional rule_sets': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep optional rule_sets': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |

### ticket/280-type-g-default (2026-10-22)

Between `main fc7e931` and `this branch dc51879`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.59 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.60 m of 6.00 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].message` | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | aft end-bulkhead space 0.20 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[16].message` | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | forward end-bulkhead space 0.20 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[21].message` | tank length 28.44 m / inner diameter 6.80 m = 4.18 <= 7.0 | tank length 28.59 m / inner diameter 6.80 m = 4.21 <= 7.0 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[22].message` | freeboard 2.93 m at the carried draught 2.77 m >= required 0.3 m | freeboard 2.92 m at the carried draught 2.78 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 5.90 m (fluid), max GZ 2.52 m at 29° | GM 5.87 m (fluid), max GZ 2.51 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[24].message` | GM 5.91 m (fluid), max GZ 2.52 m at 29° | GM 5.89 m (fluid), max GZ 2.51 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 12.49 m (fluid), max GZ 3.47 m at 28° | GM 12.46 m (fluid), max GZ 3.46 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 12.58 m (fluid), max GZ 3.46 m at 28° | GM 12.54 m (fluid), max GZ 3.46 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[3].message` | freeboard 2.93 m >= required 0.3 m | freeboard 2.92 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[4].message` | cargo zone 58.89 m = LOA 88.0 - bow void 9.62 m - stern void 19.49 m | cargo zone 59.19 m = LOA 88.0 - bow void 9.32 m - stern void 19.49 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | blind distance ahead of the bow 2747.3 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 6.00 m of 6.00 m | blind distance ahead of the bow 2741.8 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 6.00 m of 6.00 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].message` | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | aft end-bulkhead space 0.20 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[17].message` | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | forward end-bulkhead space 0.20 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[22].message` | tank length 49.44 m / inner diameter 10.04 m = 4.92 <= 7.0 | tank length 49.59 m / inner diameter 10.04 m = 4.94 <= 7.0 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[23].message` | freeboard 2.51 m at the carried draught 3.19 m >= required 0.3 m | freeboard 2.50 m at the carried draught 3.20 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[24].message` | GM 3.74 m (fluid), max GZ 1.52 m at 25° | GM 3.73 m (fluid), max GZ 1.51 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[25].message` | GM 3.74 m (fluid), max GZ 1.52 m at 25° | GM 3.73 m (fluid), max GZ 1.51 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[26].message` | GM 10.32 m (fluid), max GZ 2.90 m at 25° | GM 10.30 m (fluid), max GZ 2.90 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[27].message` | GM 10.37 m (fluid), max GZ 2.90 m at 25° | GM 10.35 m (fluid), max GZ 2.90 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | freeboard 2.51 m >= required 0.3 m | freeboard 2.50 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].message` | cargo zone 100.89 m = LOA 130.0 - bow void 9.62 m - stern void 19.49 m | cargo zone 101.19 m = LOA 130.0 - bow void 9.32 m - stern void 19.49 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[1]` | The blind distance needs 10.08 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | The blind distance needs 10.10 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.51 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.52 m of 6.00 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[14].message` | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | aft end-bulkhead space 0.20 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[16].message` | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | forward end-bulkhead space 0.20 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[21].message` | tank length 49.44 m / inner diameter 7.20 m = 6.87 <= 7.0 | tank length 49.59 m / inner diameter 7.20 m = 6.89 <= 7.0 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[22].message` | freeboard 2.60 m at the carried draught 3.10 m >= required 0.3 m | freeboard 2.59 m at the carried draught 3.11 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[23].message` | GM 5.67 m (fluid), max GZ 2.26 m at 27° | GM 5.66 m (fluid), max GZ 2.25 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[24].message` | GM 5.68 m (fluid), max GZ 2.27 m at 27° | GM 5.67 m (fluid), max GZ 2.26 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[25].message` | GM 13.44 m (fluid), max GZ 3.64 m at 27° | GM 13.42 m (fluid), max GZ 3.64 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[26].message` | GM 13.51 m (fluid), max GZ 3.64 m at 27° | GM 13.49 m (fluid), max GZ 3.64 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[3].message` | freeboard 2.60 m >= required 0.3 m | freeboard 2.59 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[4].message` | cargo zone 100.89 m = LOA 130.0 - bow void 9.62 m - stern void 19.49 m | cargo zone 101.19 m = LOA 130.0 - bow void 9.32 m - stern void 19.49 m | changed |
| sweep default depth gas 90x14 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.96 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.98 m of 6.00 m | changed |
| sweep default depth gas 90x14 | `checks[14].message` | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | aft end-bulkhead space 0.20 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep default depth gas 90x14 | `checks[16].message` | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | forward end-bulkhead space 0.20 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep default depth gas 90x14 | `checks[21].message` | tank length 25.89 m / inner diameter 9.23 m = 2.81 <= 7.0 | tank length 26.04 m / inner diameter 9.23 m = 2.82 <= 7.0 | changed |
| sweep default depth gas 90x14 | `checks[22].message` | freeboard 4.88 m at the carried draught 2.82 m >= required 0.3 m | freeboard 4.87 m at the carried draught 2.83 m >= required 0.3 m | changed |
| sweep default depth gas 90x14 | `checks[23].message` | GM 3.02 m (fluid), max GZ 1.89 m at 40° | GM 3.00 m (fluid), max GZ 1.89 m at 40° | changed |
| ... | 78661 more changed quantities | | | |

### ticket/342-second-oil (2026-10-22)

Between `main 5d5ec18` and `this branch d6efec6`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep diesel carries nothing (draught limit) | `result` | fill: warning: Option 'sweep diesel carries nothing (draught limit)': `slop_share` was not stored in the file; wrote in the Defaults Profile value 0, marked default \| warning: Option 'sweep diesel carries nothing (draught limit)': `rule_sets` was not stored in the file; wrote in the Defaults Profile value [{"id":"is2008-a","version":"2.0.0","hash":"7dfa155b0d58383f73d35b9b0c037c89dbd928ad4bf22fe93a0a32b1eaee744f","source":"default"},{"id":"es-trin-2025","version":"1.0.0","hash":"a37a0c98b24d77e205b4cc04d4803b2de27912ba81232cc695a1984ef8e58d6a","source":"default"},{"id":"adn-tank","version":"1.0.0","hash":"3c73961fe949a0a2088322a68fa66cb20115870967db94d4593d5a532c73e783","source":"default"},{"id":"ovcd","version":"2.1.0","hash":"7daa76a269bcad107d2e87ca16df70669aa985aab05473296555b853124cce96","source":"default"}], marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep diesel coastal service 90x14 | `result` | fill: warning: Option 'sweep diesel coastal service 90x14': `slop_share` was not stored in the file; wrote in the Defaults Profile value 0.03, marked default \| warning: Option 'sweep diesel coastal service 90x14': `rule_sets` was not stored in the file; wrote in the Defaults Profile value [{"id":"is2008-a","version":"2.0.0","hash":"7dfa155b0d58383f73d35b9b0c037c89dbd928ad4bf22fe93a0a32b1eaee744f","source":"default"},{"id":"es-trin-2025","version":"1.0.0","hash":"a37a0c98b24d77e205b4cc04d4803b2de27912ba81232cc695a1984ef8e58d6a","source":"default"},{"id":"icll-freeboard","version":"1.0.0","hash":"0c28cbf1fd6be1a40e4c6520735c1df432902f234692a375602115feaca2eb7d","source":"default"},{"id":"solas-v22","version":"1.0.0","hash":"75030377beb5e74d6641cd536669159dea2dccf2e884f2372786d0b880f1b0fc","source":"default"},{"id":"adn-tank","version":"1.0.0","hash":"3c73961fe949a0a2088322a68fa66cb20115870967db94d4593d5a532c73e783","source":"default"},{"id":"marpol-i","version":"1.0.0","hash":"884e740d0f325c3367c3309e69a801b4e89991ddfb4f0d4fbcece4cd45b2d410","source":"default"},{"id":"ovcd","version":"2.1.0","hash":"7daa76a269bcad107d2e87ca16df70669aa985aab05473296555b853124cce96","source":"default"}], marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep diesel pushed 90x14 | `result` | fill: warning: Option 'sweep diesel pushed 90x14': `slop_share` was not stored in the file; wrote in the Defaults Profile value 0, marked default \| warning: Option 'sweep diesel pushed 90x14': `rule_sets` was not stored in the file; wrote in the Defaults Profile value [{"id":"is2008-a","version":"2.0.0","hash":"7dfa155b0d58383f73d35b9b0c037c89dbd928ad4bf22fe93a0a32b1eaee744f","source":"default"},{"id":"es-trin-2025","version":"1.0.0","hash":"a37a0c98b24d77e205b4cc04d4803b2de27912ba81232cc695a1984ef8e58d6a","source":"default"},{"id":"adn-tank","version":"1.0.0","hash":"3c73961fe949a0a2088322a68fa66cb20115870967db94d4593d5a532c73e783","source":"default"},{"id":"ovcd","version":"2.1.0","hash":"7daa76a269bcad107d2e87ca16df70669aa985aab05473296555b853124cce96","source":"default"}], marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |

### ticket/355-propulsor-checks (2026-10-30)

Between `main c0446ef` and `this branch 9b8c3e9c`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 1 (88x16.3) | `powering.blade_load_kw_m2` | absent | 45.9347097366 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.blade_load_limit_kw_m2` | absent | 500 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.propeller_diameter_m` | absent | 3.44 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.propeller_ducted` | absent | True | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.shaft_axis_height_m` | absent | 1.72 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `powering.blade_load_kw_m2` | absent | 64.1288506566 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `powering.blade_load_limit_kw_m2` | absent | 500 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `powering.propeller_diameter_m` | absent | 3.44 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `powering.propeller_ducted` | absent | True | changed |
| sweep CN-derived bulk 2 (130x16.3) | `powering.shaft_axis_height_m` | absent | 1.72 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `powering.blade_load_kw_m2` | absent | 66.7412389576 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `powering.blade_load_limit_kw_m2` | absent | 500 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `powering.propeller_diameter_m` | absent | 3.44 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `powering.propeller_ducted` | absent | True | changed |
| sweep CN-derived bulk 3 (130x17.2) | `powering.shaft_axis_height_m` | absent | 1.72 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.54 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.55 m of 6.00 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[22].message` | freeboard 3.01 m at the carried draught 2.69 m >= required 0.3 m | freeboard 3.05 m at the carried draught 2.65 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 6.08 m (fluid), max GZ 2.56 m at 29° | GM 6.17 m (fluid), max GZ 2.57 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[24].message` | GM 6.09 m (fluid), max GZ 2.56 m at 29° | GM 6.18 m (fluid), max GZ 2.56 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 12.69 m (fluid), max GZ 3.48 m at 28° | GM 13.07 m (fluid), max GZ 3.50 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 12.78 m (fluid), max GZ 3.48 m at 27° | GM 13.16 m (fluid), max GZ 3.49 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[3].message` | freeboard 3.01 m >= required 0.3 m | freeboard 3.05 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `powering.blade_load_kw_m2` | absent | 427.881368069 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `powering.blade_load_limit_kw_m2` | absent | 500 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `powering.propeller_diameter_m` | absent | 1 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `powering.propeller_ducted` | absent | True | changed |
| sweep CN-derived liquid 1 (88x16.3) | `powering.shaft_axis_height_m` | absent | 0.5 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | blind distance ahead of the bow 2800.2 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 6.00 m of 6.00 m | blind distance ahead of the bow 2806.8 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 6.00 m of 6.00 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[23].message` | freeboard 2.56 m at the carried draught 3.14 m >= required 0.3 m | freeboard 2.58 m at the carried draught 3.12 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[24].message` | GM 3.82 m (fluid), max GZ 1.55 m at 26° | GM 3.85 m (fluid), max GZ 1.56 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[25].message` | GM 3.82 m (fluid), max GZ 1.55 m at 26° | GM 3.85 m (fluid), max GZ 1.56 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[26].message` | GM 10.43 m (fluid), max GZ 2.92 m at 25° | GM 10.62 m (fluid), max GZ 2.92 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[27].message` | GM 10.48 m (fluid), max GZ 2.91 m at 25° | GM 10.67 m (fluid), max GZ 2.92 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | freeboard 2.56 m >= required 0.3 m | freeboard 2.58 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `powering.blade_load_kw_m2` | absent | 452.868361704 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `powering.blade_load_limit_kw_m2` | absent | 500 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `powering.propeller_diameter_m` | absent | 1.15 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `powering.propeller_ducted` | absent | True | changed |
| sweep CN-derived liquid 2 (130x16.3) | `powering.shaft_axis_height_m` | absent | 0.575 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[1]` | The blind distance needs 10.02 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | The blind distance needs 10.03 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| ... | 73601 more changed quantities | | | |

### ticket/358-convoy-totals-fix (2026-10-22)

Between `main 54e0b1f` and `this branch 1efe004`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep box convoy 2x3 | `result` | convoy results not yet available | computed | changed |
| sweep box convoy 2x3 in a lock | `result` | convoy results not yet available | computed | changed |
| sweep optional lock_length_m | `checks[20].message` | absent | overall length 90.00 m <= lock length 85.0 m | changed |
| sweep optional lock_length_m | `checks[20].name` | absent | within lock length | changed |
| sweep optional lock_length_m | `checks[20].ok` | absent | False | changed |
| sweep optional lock_length_m | `checks[20].severity` | absent | error | changed |
| sweep optional lock_width_m | `checks[12].message` | absent | overall beam 14.00 m <= lock width 13.0 m | changed |
| sweep optional lock_width_m | `checks[12].name` | absent | within lock width | changed |
| sweep optional lock_width_m | `checks[12].ok` | absent | False | changed |
| sweep optional lock_width_m | `checks[12].severity` | absent | error | changed |

### ticket/359-formation-calibration (2026-10-23)

Between `main de050d9` and `this branch 4cd4910e`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 99 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 259 kW, L_S 6.3 m taken as the pusher length, B_S 4.5 m). | Coupling force between the pusher and the pushed craft: 208 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 476 kW, L_S 9.5 m taken as the pusher length, B_S 5.8 m). | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 63 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 178 kW, L_S 4.9 m taken as the pusher length, B_S 3.8 m). | Coupling force between the pusher and the pushed craft: 128 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 319 kW, L_S 7.3 m taken as the pusher length, B_S 4.9 m). | changed |
| calibration canal-box-200x35x12-cby222 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 86 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 230 kW, L_S 5.9 m taken as the pusher length, B_S 4.2 m). | Coupling force between the pusher and the pushed craft: 178 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 419 kW, L_S 8.7 m taken as the pusher length, B_S 5.5 m). | changed |
| calibration canal-box-200x35x12-imt201 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 86 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 230 kW, L_S 5.9 m taken as the pusher length, B_S 4.2 m). | Coupling force between the pusher and the pushed craft: 178 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 419 kW, L_S 8.7 m taken as the pusher length, B_S 5.5 m). | changed |
| calibration canal-box-200x35x12-imt205 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 86 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 230 kW, L_S 5.9 m taken as the pusher length, B_S 4.2 m). | Coupling force between the pusher and the pushed craft: 178 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 419 kW, L_S 8.7 m taken as the pusher length, B_S 5.5 m). | changed |
| calibration canal-box-200x35x12-pb2012 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 86 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 230 kW, L_S 5.9 m taken as the pusher length, B_S 4.2 m). | Coupling force between the pusher and the pushed craft: 178 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 419 kW, L_S 8.7 m taken as the pusher length, B_S 5.5 m). | changed |
| calibration canal-box-200x35x12-rci250 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 86 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 230 kW, L_S 5.9 m taken as the pusher length, B_S 4.2 m). | Coupling force between the pusher and the pushed craft: 178 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 419 kW, L_S 8.7 m taken as the pusher length, B_S 5.5 m). | changed |
| calibration canal-box-200x35x13-cby252 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 86 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 230 kW, L_S 5.9 m taken as the pusher length, B_S 4.2 m). | Coupling force between the pusher and the pushed craft: 178 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 419 kW, L_S 8.7 m taken as the pusher length, B_S 5.5 m). | changed |
| calibration canal-box-200x35x13-cby400 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 86 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 230 kW, L_S 5.9 m taken as the pusher length, B_S 4.2 m). | Coupling force between the pusher and the pushed craft: 178 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 419 kW, L_S 8.7 m taken as the pusher length, B_S 5.5 m). | changed |
| calibration canal-box-200x35x13-cby433 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 86 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 230 kW, L_S 5.9 m taken as the pusher length, B_S 4.2 m). | Coupling force between the pusher and the pushed craft: 178 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 419 kW, L_S 8.7 m taken as the pusher length, B_S 5.5 m). | changed |
| calibration canal-box-200x35x13-pb2352 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 86 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 230 kW, L_S 5.9 m taken as the pusher length, B_S 4.2 m). | Coupling force between the pusher and the pushed craft: 178 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 419 kW, L_S 8.7 m taken as the pusher length, B_S 5.5 m). | changed |
| calibration cargill-amazon-jumbo | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 147 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 358 kW, L_S 7.8 m taken as the pusher length, B_S 5.1 m). | Coupling force between the pusher and the pushed craft: 319 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 675 kW, L_S 12.0 m taken as the pusher length, B_S 6.9 m). | changed |
| calibration danube-barge-77 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 109 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 280 kW, L_S 6.7 m taken as the pusher length, B_S 4.6 m). | Coupling force between the pusher and the pushed craft: 228 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 512 kW, L_S 10.0 m taken as the pusher length, B_S 6.1 m). | changed |
| calibration dsb-holdbarge-1997-76.5 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 139 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 341 kW, L_S 7.6 m taken as the pusher length, B_S 5.0 m). | Coupling force between the pusher and the pushed craft: 295 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 632 kW, L_S 11.5 m taken as the pusher length, B_S 6.7 m). | changed |
| calibration europa-iib-1635ou | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 121 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 304 kW, L_S 7.0 m taken as the pusher length, B_S 4.8 m). | Coupling force between the pusher and the pushed craft: 254 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 561 kW, L_S 10.6 m taken as the pusher length, B_S 6.3 m). | changed |
| calibration europa-iib-rdb06 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 120 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 304 kW, L_S 7.0 m taken as the pusher length, B_S 4.8 m). | Coupling force between the pusher and the pushed craft: 254 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 559 kW, L_S 10.6 m taken as the pusher length, B_S 6.3 m). | changed |
| calibration hidrovia-lhg-3200 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 147 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 358 kW, L_S 7.8 m taken as the pusher length, B_S 5.1 m). | Coupling force between the pusher and the pushed craft: 319 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 675 kW, L_S 12.0 m taken as the pusher length, B_S 6.9 m). | changed |
| calibration jeffboat-am2100 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 104 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 270 kW, L_S 6.5 m taken as the pusher length, B_S 4.5 m). | Coupling force between the pusher and the pushed craft: 219 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 496 kW, L_S 9.7 m taken as the pusher length, B_S 6.0 m). | changed |
| calibration mcdonough-195x35x12 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 88 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 236 kW, L_S 5.9 m taken as the pusher length, B_S 4.3 m). | Coupling force between the pusher and the pushed craft: 184 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 430 kW, L_S 8.8 m taken as the pusher length, B_S 5.6 m). | changed |
| calibration meb-dcb23-ptich | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 331 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 696 kW, L_S 12.2 m taken as the pusher length, B_S 7.0 m). | Coupling force between the pusher and the pushed craft: 743 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1350 kW, L_S 19.1 m taken as the pusher length, B_S 9.4 m). | changed |
| calibration meb-dcb24-pola | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 522 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1012 kW, L_S 15.7 m taken as the pusher length, B_S 8.2 m). | Coupling force between the pusher and the pushed craft: 1196 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1997 kW, L_S 24.7 m taken as the pusher length, B_S 11.1 m). | changed |
| calibration meb-rdb12-samarskaya | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 264 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 578 kW, L_S 10.8 m taken as the pusher length, B_S 6.4 m). | Coupling force between the pusher and the pushed craft: 583 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1107 kW, L_S 16.7 m taken as the pusher length, B_S 8.6 m). | changed |
| calibration meb-rdb20-belmax9 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 456 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 905 kW, L_S 14.6 m taken as the pusher length, B_S 7.8 m). | Coupling force between the pusher and the pushed craft: 1035 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1774 kW, L_S 22.8 m taken as the pusher length, B_S 10.6 m). | changed |
| calibration para-mississippi-2200 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 101 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 263 kW, L_S 6.4 m taken as the pusher length, B_S 4.5 m). | Coupling force between the pusher and the pushed craft: 212 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 483 kW, L_S 9.6 m taken as the pusher length, B_S 5.9 m). | changed |
| calibration stretch-hopper-light | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 96 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 252 kW, L_S 6.2 m taken as the pusher length, B_S 4.4 m). | Coupling force between the pusher and the pushed craft: 200 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 462 kW, L_S 9.3 m taken as the pusher length, B_S 5.8 m). | changed |
| calibration taf-danube-2008 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 137 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 338 kW, L_S 7.6 m taken as the pusher length, B_S 5.0 m). | Coupling force between the pusher and the pushed craft: 290 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 624 kW, L_S 11.4 m taken as the pusher length, B_S 6.6 m). | changed |
| calibration taf-mississippi-2011 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 101 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 263 kW, L_S 6.4 m taken as the pusher length, B_S 4.5 m). | Coupling force between the pusher and the pushed craft: 212 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 483 kW, L_S 9.6 m taken as the pusher length, B_S 5.9 m). | changed |
| calibration taf-parana-2013 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 141 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 346 kW, L_S 7.6 m taken as the pusher length, B_S 5.1 m). | Coupling force between the pusher and the pushed craft: 305 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 650 kW, L_S 11.7 m taken as the pusher length, B_S 6.8 m). | changed |
| calibration taf-rhin-1980-covered | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 148 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 359 kW, L_S 7.9 m taken as the pusher length, B_S 5.2 m). | Coupling force between the pusher and the pushed craft: 315 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 669 kW, L_S 11.9 m taken as the pusher length, B_S 6.8 m). | changed |
| calibration taf-rhin-2000 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 144 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 352 kW, L_S 7.8 m taken as the pusher length, B_S 5.1 m). | Coupling force between the pusher and the pushed craft: 308 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 656 kW, L_S 11.8 m taken as the pusher length, B_S 6.8 m). | changed |
| calibration taf-rhin-2001 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 145 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 354 kW, L_S 7.8 m taken as the pusher length, B_S 5.1 m). | Coupling force between the pusher and the pushed craft: 310 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 658 kW, L_S 11.8 m taken as the pusher length, B_S 6.8 m). | changed |
| calibration taf-rhin-2008-covered | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 186 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 433 kW, L_S 8.9 m taken as the pusher length, B_S 5.6 m). | Coupling force between the pusher and the pushed craft: 401 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 814 kW, L_S 13.6 m taken as the pusher length, B_S 7.5 m). | changed |
| calibration taf-rhin-2019-covered | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 175 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 412 kW, L_S 8.6 m taken as the pusher length, B_S 5.5 m). | Coupling force between the pusher and the pushed craft: 375 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 772 kW, L_S 13.1 m taken as the pusher length, B_S 7.3 m). | changed |
| calibration taf-seine-1973 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 126 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 315 kW, L_S 7.2 m taken as the pusher length, B_S 4.9 m). | Coupling force between the pusher and the pushed craft: 267 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 582 kW, L_S 10.9 m taken as the pusher length, B_S 6.4 m). | changed |
| calibration taf-seine-1981 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 89 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 238 kW, L_S 6.0 m taken as the pusher length, B_S 4.3 m). | Coupling force between the pusher and the pushed craft: 188 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 438 kW, L_S 9.0 m taken as the pusher length, B_S 5.6 m). | changed |
| calibration taf-seine-1993 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 137 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 337 kW, L_S 7.5 m taken as the pusher length, B_S 5.0 m). | Coupling force between the pusher and the pushed craft: 290 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 624 kW, L_S 11.4 m taken as the pusher length, B_S 6.6 m). | changed |
| calibration taf-seine-1996 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 120 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 304 kW, L_S 7.0 m taken as the pusher length, B_S 4.8 m). | Coupling force between the pusher and the pushed craft: 253 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 559 kW, L_S 10.6 m taken as the pusher length, B_S 6.3 m). | changed |
| calibration taf-seine-1997 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 139 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 342 kW, L_S 7.6 m taken as the pusher length, B_S 5.1 m). | Coupling force between the pusher and the pushed craft: 296 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 634 kW, L_S 11.5 m taken as the pusher length, B_S 6.7 m). | changed |
| calibration taf-seine-2000 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 139 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 341 kW, L_S 7.6 m taken as the pusher length, B_S 5.0 m). | Coupling force between the pusher and the pushed craft: 295 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 633 kW, L_S 11.5 m taken as the pusher length, B_S 6.7 m). | changed |
| calibration taf-seine-2008 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 137 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 337 kW, L_S 7.6 m taken as the pusher length, B_S 5.0 m). | Coupling force between the pusher and the pushed craft: 291 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 625 kW, L_S 11.4 m taken as the pusher length, B_S 6.6 m). | changed |
| ... | 1302 more changed quantities | | | |

### ticket/359-formation-powering-1 (2026-10-22)

Between `main f9f99bb` and `this branch 74b6e30`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `formation.coupling_force_kn` | absent | 99.4132392689 | changed |
| calibration amaggi-box-2000 | `formation.design_speed_kn` | absent | 9.7 | changed |
| calibration amaggi-box-2000 | `formation.environments[0].name` | absent | Deep water | changed |
| calibration amaggi-box-2000 | `formation.environments[0].power_at_service_kw` | absent | 216.156116384 | changed |
| calibration amaggi-box-2000 | `formation.environments[0].service_speed_kn` | absent | 9.7 | changed |
| calibration amaggi-box-2000 | `formation.equivalent_hull.beam_m` | absent | 10.67 | changed |
| calibration amaggi-box-2000 | `formation.equivalent_hull.block_coefficient` | absent | 0.85831807902 | changed |
| calibration amaggi-box-2000 | `formation.equivalent_hull.draught_m` | absent | 3.56 | changed |
| calibration amaggi-box-2000 | `formation.equivalent_hull.length_m` | absent | 67.3018471817 | changed |
| calibration amaggi-box-2000 | `formation.method_status` | absent | unverified | changed |
| calibration amaggi-box-2000 | `formation.notes[0]` | absent | The Formation's resistance is that of its Equivalent Hull (the barges and the pusher as one hull) by the single-hull method, times the Formation resistance allowance. The method is unverified. | changed |
| calibration amaggi-box-2000 | `formation.notes[1]` | absent | Coupling force between the pusher and the pushed craft: 99 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 259 kW, L_S 6.3 m taken as the pusher length, B_S 4.5 m). | changed |
| calibration amaggi-box-2000 | `formation.resistance_allowance` | absent | 1 | changed |
| calibration amaggi-box-2000 | `formation.sizing.converged` | absent | True | changed |
| calibration amaggi-box-2000 | `formation.sizing.max_passes` | absent | 5 | changed |
| calibration amaggi-box-2000 | `formation.sizing.passes` | absent | 3 | changed |
| calibration amaggi-box-2000 | `formation.sizing.tolerance` | absent | 0.01 | changed |
| calibration amaggi-box-2000 | `formation.tug.beam_m` | absent | 4.46770086056 | changed |
| calibration amaggi-box-2000 | `formation.tug.bollard_pull_t` | absent | 8.08533603776 | changed |
| calibration amaggi-box-2000 | `formation.tug.depth_m` | absent | 3 | changed |
| calibration amaggi-box-2000 | `formation.tug.draught_m` | absent | 2 | changed |
| calibration amaggi-box-2000 | `formation.tug.hull_steel_t` | absent | 8.50004283343 | changed |
| calibration amaggi-box-2000 | `formation.tug.installed_power_kw` | absent | 259.387339661 | changed |
| calibration amaggi-box-2000 | `formation.tug.installed_power_sized` | absent | True | changed |
| calibration amaggi-box-2000 | `formation.tug.length_m` | absent | 6.34184718175 | changed |
| calibration amaggi-box-2000 | `formation.tug.lightship_t` | absent | 30.0232053222 | changed |
| calibration amaggi-box-2000 | `formation.tug.machinery_t` | absent | 21.5231624888 | changed |
| calibration amaggi-box-2000 | `formation.tug.propeller_diameter_m` | absent | 1.6 | changed |
| calibration amaggi-box-2000 | `formation.tug.propulsor_count` | absent | 2 | changed |
| calibration amaggi-box-2000 | `formation.tug.propulsor_type` | absent | shaft_nozzle | changed |
| calibration amaggi-box-2000 | `formation.tug_included` | absent | True | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.coupling_force_kn` | absent | 62.8975612704 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.design_speed_kn` | absent | 9.7 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.environments[0].name` | absent | Deep water | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.environments[0].power_at_service_kw` | absent | 148.553198483 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.environments[0].service_speed_kn` | absent | 9.7 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.equivalent_hull.beam_m` | absent | 7.62 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.equivalent_hull.block_coefficient` | absent | 0.888731283183 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.equivalent_hull.draught_m` | absent | 2.7432 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.equivalent_hull.length_m` | absent | 65.8895597403 | changed |
| ... | 3097 more changed quantities | | | |

### ticket/360-arrangement-plan (2026-10-23)

Between `main 71c00cd` and `this branch d13f6d4d`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `formation.sightline.blind_distance_laden_m` | absent | 26.1838360534 | changed |
| calibration amaggi-box-2000 | `formation.sightline.blind_distance_light_m` | absent | 249.999999999 | changed |
| calibration amaggi-box-2000 | `formation.sightline.bow_x_m` | absent | 70.4299869491 | changed |
| calibration amaggi-box-2000 | `formation.sightline.enough` | absent | True | changed |
| calibration amaggi-box-2000 | `formation.sightline.eye_lowered_above_water_m` | absent | 2.5 | changed |
| calibration amaggi-box-2000 | `formation.sightline.eye_raised_above_water_m` | absent | 6.00037359585 | changed |
| calibration amaggi-box-2000 | `formation.sightline.eye_x_m` | absent | 4.73499347453 | changed |
| calibration amaggi-box-2000 | `formation.sightline.floor_raised_above_water_m` | absent | 4.50037359585 | changed |
| calibration amaggi-box-2000 | `formation.sightline.lift_needed_m` | absent | 3.50037359584 | changed |
| calibration amaggi-box-2000 | `formation.sightline.lift_used_m` | absent | 3.50037359585 | changed |
| calibration amaggi-box-2000 | `formation.sightline.limit_m` | absent | 250 | changed |
| calibration amaggi-box-2000 | `formation.sightline.max_lift_m` | absent | 6 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.blind_distance_laden_m` | absent | 36.4053494856 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.blind_distance_light_m` | absent | 250 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.bow_x_m` | absent | 68.2531043046 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.enough` | absent | True | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.eye_lowered_above_water_m` | absent | 2.5 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.eye_raised_above_water_m` | absent | 5.31177937385 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.eye_x_m` | absent | 3.64655215229 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.floor_raised_above_water_m` | absent | 3.81177937385 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.lift_needed_m` | absent | 2.81177937385 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.lift_used_m` | absent | 2.81177937385 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.limit_m` | absent | 250 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.sightline.max_lift_m` | absent | 6 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.blind_distance_laden_m` | absent | 36.6716508473 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.blind_distance_light_m` | absent | 250 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.bow_x_m` | absent | 69.6501065412 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.enough` | absent | True | changed |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.eye_lowered_above_water_m` | absent | 2.5 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.eye_raised_above_water_m` | absent | 5.32357278314 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.eye_x_m` | absent | 4.34505327061 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.floor_raised_above_water_m` | absent | 3.82357278314 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.lift_needed_m` | absent | 2.82357278314 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.lift_used_m` | absent | 2.82357278314 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.limit_m` | absent | 250 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.sightline.max_lift_m` | absent | 6 | changed |
| calibration canal-box-200x35x12-imt201 | `formation.sightline.blind_distance_laden_m` | absent | 36.6716508473 | changed |
| calibration canal-box-200x35x12-imt201 | `formation.sightline.blind_distance_light_m` | absent | 250 | changed |
| calibration canal-box-200x35x12-imt201 | `formation.sightline.bow_x_m` | absent | 69.6501065412 | changed |
| calibration canal-box-200x35x12-imt201 | `formation.sightline.enough` | absent | True | changed |
| ... | 1182 more changed quantities | | | |

### ticket/362-atb-notch (2026-10-22)

Between `main c4dd7c9` and `this branch 40d82b0`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep atb notch 100x20 | `checks[10].message` | GM 21.76 m (fluid), max GZ 6.01 m at 34° | GM 21.59 m (fluid), max GZ 6.10 m at 34° | changed |
| sweep atb notch 100x20 | `checks[11].message` | GM 42.71 m (fluid), max GZ 5.99 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 42.79 m (fluid), max GZ 6.04 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep atb notch 100x20 | `checks[5].message` | intact GM 5.23 m >= 0.15 m at the reported cargo 9514 t, draught 5.70 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 5.63 m >= 0.15 m at the reported cargo 8644 t, draught 5.70 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep atb notch 100x20 | `checks[7].message` | GM 5.23 m (fluid), max GZ 0.26 m at 6° — fails: Area 0–40° 0.060 < 0.09, Area 30–40° -0.017 < 0.03, GZ at ≥ 30° -0.025 < 0.2, Angle of max GZ 6.000 < 25.0 | GM -1.00 m (fluid), max GZ 0.00 m at 0° — fails: Trim within the solver's range 10.000 < 10.0 | changed |
| sweep atb notch 100x20 | `checks[8].message` | GM 5.23 m (fluid), max GZ 0.26 m at 6° — fails: Area 0–40° 0.060 < 0.09, Area 30–40° -0.017 < 0.03, GZ at ≥ 30° -0.025 < 0.2, Angle of max GZ 6.000 < 25.0 | GM -1.00 m (fluid), max GZ 0.00 m at 0° — fails: Trim within the solver's range 10.000 < 10.0 | changed |
| sweep atb notch 100x20 | `checks[9].message` | GM 21.76 m (fluid), max GZ 6.01 m at 34° | GM 21.59 m (fluid), max GZ 6.10 m at 34° | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[0].name` | Area 0–30° | Trim within the solver's range | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[0].ok` | True | False | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[0].source` | IMO IS Code 2008, Part A 2.2.1 | the hull would trim more than 10 degrees | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[1].limit` | 0.09 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[1].name` | Area 0–40° | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[1].ok` | False | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[1].source` | IMO IS Code 2008, Part A 2.2.1 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[1].value` | 0.0595769450525 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[2].limit` | 0.03 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[2].name` | Area 30–40° | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[2].ok` | False | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[2].source` | IMO IS Code 2008, Part A 2.2.1 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[2].value` | -0.0174270075878 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[3].limit` | 0.2 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[3].name` | GZ at ≥ 30° | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[3].ok` | False | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[3].source` | IMO IS Code 2008, Part A 2.2.2 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[3].value` | -0.0245749165226 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[4].limit` | 25 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[4].name` | Angle of max GZ | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[4].ok` | False | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[4].source` | IMO IS Code 2008, Part A 2.2.3 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[4].value` | 6 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[5].limit` | 0.15 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[5].name` | Initial GM (fluid) | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[5].ok` | True | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[5].source` | IMO IS Code 2008, Part A 2.2.4 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].criteria[5].value` | 5.23385487843 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].deck_edge_deg` | 1.72303841447 | none | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].gz[0][0]` | 0 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].gz[0][1]` | 1.03852450522e-17 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].gz[10][0]` | 10 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].gz[10][1]` | 0.236966966582 | absent | changed |
| sweep atb notch 100x20 | `loading_conditions.conditions[0].gz[11][0]` | 11 | absent | changed |
| ... | 1249 more changed quantities | | | |

### ticket/362-atb-powering (2026-10-22)

Between `main 263faba` and `this branch 7476161`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep atb notch 100x20 | `formation.design_speed_kn` | absent | 9.7 | changed |
| sweep atb notch 100x20 | `formation.environments[0].name` | absent | Deep water | changed |
| sweep atb notch 100x20 | `formation.environments[0].power_at_service_kw` | absent | 580.247565277 | changed |
| sweep atb notch 100x20 | `formation.environments[0].service_speed_kn` | absent | 9.7 | changed |
| sweep atb notch 100x20 | `formation.equivalent_hull.beam_m` | absent | 20 | changed |
| sweep atb notch 100x20 | `formation.equivalent_hull.block_coefficient` | absent | 0.785483185914 | changed |
| sweep atb notch 100x20 | `formation.equivalent_hull.draught_m` | absent | 5.7 | changed |
| sweep atb notch 100x20 | `formation.equivalent_hull.length_m` | absent | 114 | changed |
| sweep atb notch 100x20 | `formation.method_status` | absent | unverified | changed |
| sweep atb notch 100x20 | `formation.notch_depth_m` | absent | 14 | changed |
| sweep atb notch 100x20 | `formation.notes[0]` | absent | The ATB's resistance is that of its Equivalent Hull (the barge and the tug as one hull, as long as the barge and the tug less the Notch the tug sits in) by the single-hull method, times the Formation resistance allowance. The method is unverified. | changed |
| sweep atb notch 100x20 | `formation.resistance_allowance` | absent | 1.05 | changed |
| sweep atb notch 100x20 | `formation.sizing.converged` | absent | True | changed |
| sweep atb notch 100x20 | `formation.sizing.max_passes` | absent | 5 | changed |
| sweep atb notch 100x20 | `formation.sizing.passes` | absent | 2 | changed |
| sweep atb notch 100x20 | `formation.sizing.tolerance` | absent | 0.01 | changed |
| sweep atb notch 100x20 | `formation.tug.beam_m` | absent | 10.6 | changed |
| sweep atb notch 100x20 | `formation.tug.bollard_pull_t` | absent | 22.881426297 | changed |
| sweep atb notch 100x20 | `formation.tug.depth_m` | absent | 5.54935622318 | changed |
| sweep atb notch 100x20 | `formation.tug.draught_m` | absent | 4.54935622318 | changed |
| sweep atb notch 100x20 | `formation.tug.hull_steel_t` | absent | 164.704892704 | changed |
| sweep atb notch 100x20 | `formation.tug.installed_power_kw` | absent | 696.297078333 | changed |
| sweep atb notch 100x20 | `formation.tug.installed_power_sized` | absent | True | changed |
| sweep atb notch 100x20 | `formation.tug.length_m` | absent | 28 | changed |
| sweep atb notch 100x20 | `formation.tug.lightship_t` | absent | 252.519484134 | changed |
| sweep atb notch 100x20 | `formation.tug.machinery_t` | absent | 87.8145914302 | changed |
| sweep atb notch 100x20 | `formation.tug.propeller_diameter_m` | absent | 2.95708154506 | changed |
| sweep atb notch 100x20 | `formation.tug.propulsor_count` | absent | 2 | changed |
| sweep atb notch 100x20 | `formation.tug.propulsor_type` | absent | azimuth_ducted | changed |
| sweep atb notch 100x20 | `formation.tug_included` | absent | True | changed |

### ticket/365-stern-block-calibration (2026-10-22)

Between `main b68ecb7` and `this branch d416dac`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 1 (88x16.3) | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.65 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.45 m of 6.00 m | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[16].message` | GM 4.82 m (fluid), max GZ 1.31 m at 25° | GM 4.82 m (fluid), max GZ 1.30 m at 25° | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[17].message` | GM 4.83 m (fluid), max GZ 1.30 m at 25° | GM 4.83 m (fluid), max GZ 1.29 m at 25° | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[19].message` | GM 16.04 m (fluid), max GZ 4.18 m at 30° | GM 16.03 m (fluid), max GZ 4.18 m at 30° | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 2.40 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 2.26 m of 6.00 m | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[16].message` | GM 3.79 m (fluid), max GZ 0.84 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 3.79 m (fluid), max GZ 0.83 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 2.35 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 2.21 m of 6.00 m | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[18].message` | GM 18.96 m (fluid), max GZ 4.52 m at 30° | GM 18.96 m (fluid), max GZ 4.52 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.60 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.54 m of 6.00 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[21].message` | tank length 28.49 m / inner diameter 6.80 m = 4.19 <= 7.0 | tank length 27.29 m / inner diameter 6.80 m = 4.02 <= 7.0 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[22].message` | freeboard 2.93 m at the carried draught 2.77 m >= required 0.3 m | freeboard 3.01 m at the carried draught 2.69 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 5.89 m (fluid), max GZ 2.51 m at 29° | GM 6.09 m (fluid), max GZ 2.57 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[24].message` | GM 5.90 m (fluid), max GZ 2.51 m at 29° | GM 6.10 m (fluid), max GZ 2.56 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 12.48 m (fluid), max GZ 3.47 m at 28° | GM 12.70 m (fluid), max GZ 3.49 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 12.56 m (fluid), max GZ 3.46 m at 28° | GM 12.79 m (fluid), max GZ 3.48 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[3].message` | freeboard 2.93 m >= required 0.3 m | freeboard 3.01 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[4].message` | cargo zone 58.99 m = LOA 88.0 - bow void 9.32 m - stern void 19.69 m | cargo zone 56.59 m = LOA 88.0 - bow void 9.32 m - stern void 22.09 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | blind distance ahead of the bow 2751.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 6.00 m of 6.00 m | blind distance ahead of the bow 2800.2 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 6.00 m of 6.00 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[22].message` | tank length 49.49 m / inner diameter 10.04 m = 4.93 <= 7.0 | tank length 48.29 m / inner diameter 10.05 m = 4.80 <= 7.0 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[23].message` | freeboard 2.51 m at the carried draught 3.19 m >= required 0.3 m | freeboard 2.56 m at the carried draught 3.14 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[24].message` | GM 3.74 m (fluid), max GZ 1.51 m at 25° | GM 3.82 m (fluid), max GZ 1.55 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[25].message` | GM 3.74 m (fluid), max GZ 1.52 m at 25° | GM 3.82 m (fluid), max GZ 1.55 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[26].message` | GM 10.31 m (fluid), max GZ 2.90 m at 25° | GM 10.44 m (fluid), max GZ 2.92 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[27].message` | GM 10.36 m (fluid), max GZ 2.90 m at 25° | GM 10.49 m (fluid), max GZ 2.91 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | freeboard 2.51 m >= required 0.3 m | freeboard 2.56 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].message` | cargo zone 100.99 m = LOA 130.0 - bow void 9.32 m - stern void 19.69 m | cargo zone 98.59 m = LOA 130.0 - bow void 9.32 m - stern void 22.09 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[1]` | The blind distance needs 10.10 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | The blind distance needs 10.02 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.52 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.46 m of 6.00 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[21].message` | tank length 49.49 m / inner diameter 7.20 m = 6.88 <= 7.0 | tank length 48.29 m / inner diameter 7.20 m = 6.71 <= 7.0 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[22].message` | freeboard 2.60 m at the carried draught 3.10 m >= required 0.3 m | freeboard 2.65 m at the carried draught 3.05 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[23].message` | GM 5.67 m (fluid), max GZ 2.26 m at 27° | GM 5.78 m (fluid), max GZ 2.30 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[24].message` | GM 5.68 m (fluid), max GZ 2.26 m at 27° | GM 5.79 m (fluid), max GZ 2.30 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[25].message` | GM 13.43 m (fluid), max GZ 3.64 m at 27° | GM 13.58 m (fluid), max GZ 3.66 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[26].message` | GM 13.50 m (fluid), max GZ 3.64 m at 27° | GM 13.65 m (fluid), max GZ 3.65 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[3].message` | freeboard 2.60 m >= required 0.3 m | freeboard 2.65 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[4].message` | cargo zone 100.99 m = LOA 130.0 - bow void 9.32 m - stern void 19.69 m | cargo zone 98.59 m = LOA 130.0 - bow void 9.32 m - stern void 22.09 m | changed |
| sweep box self-propelled 60x10 | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.17 m of 6.00 m | blind distance ahead of the bow 245.1 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 0.00 m of 6.00 m | changed |
| sweep box self-propelled 60x10 | `checks[14].message` | intact GM 1.98 m >= 0.15 m at the reported cargo 878 t, draught 2.68 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.28 m >= 0.15 m at the reported cargo 728 t, draught 2.41 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep box self-propelled 60x10 | `checks[16].message` | GM 2.03 m (fluid), max GZ 0.49 m at 25° | GM 2.37 m (fluid), max GZ 0.68 m at 28° | changed |
| sweep box self-propelled 60x10 | `checks[17].message` | GM 2.03 m (fluid), max GZ 0.46 m at 25° | GM 2.39 m (fluid), max GZ 0.65 m at 27° | changed |
| ... | 107489 more changed quantities | | | |

### ticket/381-opening-setback (2026-10-22)

Between `main 33e1cb2` and `this branch 6adfac4`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[15].message` | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | distance 2.00 m from the cargo area (end space included) to any entrance or openable window >= 2.00 m (cl. 3.3.7 / 3.3.11) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[21].message` | tank length 28.59 m / inner diameter 6.80 m = 4.21 <= 7.0 | tank length 28.49 m / inner diameter 6.80 m = 4.19 <= 7.0 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[22].message` | freeboard 2.92 m at the carried draught 2.78 m >= required 0.3 m | freeboard 2.93 m at the carried draught 2.77 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 5.87 m (fluid), max GZ 2.51 m at 29° | GM 5.89 m (fluid), max GZ 2.51 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[24].message` | GM 5.89 m (fluid), max GZ 2.51 m at 29° | GM 5.90 m (fluid), max GZ 2.51 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 12.46 m (fluid), max GZ 3.46 m at 28° | GM 12.48 m (fluid), max GZ 3.47 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 12.54 m (fluid), max GZ 3.46 m at 28° | GM 12.56 m (fluid), max GZ 3.46 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[3].message` | freeboard 2.92 m >= required 0.3 m | freeboard 2.93 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[4].message` | cargo zone 59.19 m = LOA 88.0 - bow void 9.32 m - stern void 19.49 m | cargo zone 58.99 m = LOA 88.0 - bow void 9.32 m - stern void 19.69 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | blind distance ahead of the bow 2741.8 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 6.00 m of 6.00 m | blind distance ahead of the bow 2751.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 6.00 m of 6.00 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[16].message` | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | distance 2.00 m from the cargo area (end space included) to any entrance or openable window >= 2.00 m (cl. 3.3.7 / 3.3.11) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[22].message` | tank length 49.59 m / inner diameter 10.04 m = 4.94 <= 7.0 | tank length 49.49 m / inner diameter 10.04 m = 4.93 <= 7.0 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[23].message` | freeboard 2.50 m at the carried draught 3.20 m >= required 0.3 m | freeboard 2.51 m at the carried draught 3.19 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[24].message` | GM 3.73 m (fluid), max GZ 1.51 m at 25° | GM 3.74 m (fluid), max GZ 1.51 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[25].message` | GM 3.73 m (fluid), max GZ 1.51 m at 25° | GM 3.74 m (fluid), max GZ 1.52 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[26].message` | GM 10.30 m (fluid), max GZ 2.90 m at 25° | GM 10.31 m (fluid), max GZ 2.90 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[27].message` | GM 10.35 m (fluid), max GZ 2.90 m at 25° | GM 10.36 m (fluid), max GZ 2.90 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | freeboard 2.50 m >= required 0.3 m | freeboard 2.51 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].message` | cargo zone 101.19 m = LOA 130.0 - bow void 9.32 m - stern void 19.49 m | cargo zone 100.99 m = LOA 130.0 - bow void 9.32 m - stern void 19.69 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[15].message` | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | distance 2.00 m from the cargo area (end space included) to any entrance or openable window >= 2.00 m (cl. 3.3.7 / 3.3.11) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[21].message` | tank length 49.59 m / inner diameter 7.20 m = 6.89 <= 7.0 | tank length 49.49 m / inner diameter 7.20 m = 6.88 <= 7.0 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[22].message` | freeboard 2.59 m at the carried draught 3.11 m >= required 0.3 m | freeboard 2.60 m at the carried draught 3.10 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[23].message` | GM 5.66 m (fluid), max GZ 2.25 m at 27° | GM 5.67 m (fluid), max GZ 2.26 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[24].message` | GM 5.67 m (fluid), max GZ 2.26 m at 27° | GM 5.68 m (fluid), max GZ 2.26 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[25].message` | GM 13.42 m (fluid), max GZ 3.64 m at 27° | GM 13.43 m (fluid), max GZ 3.64 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[26].message` | GM 13.49 m (fluid), max GZ 3.64 m at 27° | GM 13.50 m (fluid), max GZ 3.64 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[3].message` | freeboard 2.59 m >= required 0.3 m | freeboard 2.60 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[4].message` | cargo zone 101.19 m = LOA 130.0 - bow void 9.32 m - stern void 19.49 m | cargo zone 100.99 m = LOA 130.0 - bow void 9.32 m - stern void 19.69 m | changed |
| sweep default depth gas 90x14 | `checks[15].message` | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | distance 2.00 m from the cargo area (end space included) to any entrance or openable window >= 2.00 m (cl. 3.3.7 / 3.3.11) | changed |
| sweep default depth gas 90x14 | `checks[21].message` | tank length 26.04 m / inner diameter 9.23 m = 2.82 <= 7.0 | tank length 25.94 m / inner diameter 9.23 m = 2.81 <= 7.0 | changed |
| sweep default depth gas 90x14 | `checks[23].message` | GM 3.00 m (fluid), max GZ 1.89 m at 40° | GM 3.01 m (fluid), max GZ 1.89 m at 40° | changed |
| sweep default depth gas 90x14 | `checks[24].message` | GM 3.00 m (fluid), max GZ 1.88 m at 40° | GM 3.01 m (fluid), max GZ 1.88 m at 40° | changed |
| sweep default depth gas 90x14 | `checks[26].message` | GM 6.99 m (fluid), max GZ 2.11 m at 27° | GM 7.00 m (fluid), max GZ 2.11 m at 27° | changed |
| sweep default depth gas 90x14 | `checks[4].message` | cargo zone 54.09 m = LOA 90.0 - bow void 12.52 m - stern void 23.39 m | cargo zone 53.89 m = LOA 90.0 - bow void 12.52 m - stern void 23.59 m | changed |
| sweep gas IGC_2G 60x10 | `checks[15].message` | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | distance 2.00 m from the cargo area (end space included) to any entrance or openable window >= 2.00 m (cl. 3.3.7 / 3.3.11) | changed |
| sweep gas IGC_2G 60x10 | `checks[21].message` | tank length 12.80 m / inner diameter 8.34 m = 1.54 <= 7.0 | tank length 12.70 m / inner diameter 8.34 m = 1.52 <= 7.0 | changed |
| sweep gas IGC_2G 60x10 | `checks[22].message` | freeboard 2.65 m at the carried draught 2.85 m >= required 0.3 m | freeboard 2.66 m at the carried draught 2.84 m >= required 0.3 m | changed |
| sweep gas IGC_2G 60x10 | `checks[23].message` | GM 0.57 m (fluid), max GZ 0.58 m at 35° | GM 0.57 m (fluid), max GZ 0.59 m at 35° | changed |
| sweep gas IGC_2G 60x10 | `checks[24].message` | GM 0.54 m (fluid), max GZ 0.57 m at 35° | GM 0.55 m (fluid), max GZ 0.57 m at 35° | changed |
| sweep gas IGC_2G 60x10 | `checks[25].message` | GM 1.73 m (fluid), max GZ 0.86 m at 33° | GM 1.74 m (fluid), max GZ 0.87 m at 33° | changed |
| ... | 79448 more changed quantities | | | |

### ticket/404-steel-warning (2026-10-23)

Between `main e4b0ce9` and `this branch 7effe71d`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep default depth gas 90x14 | `warnings[2]` | absent | The lightship uses 970.2 t of hull steel (top-down); the cost prices 777.7 t (bottom-up). They differ by 192.5 t (24.7 %), more than the 20 % limit (an Estimate). The cost keeps the bottom-up mass. | changed |
| sweep gas wide hull IGC_2G 110x24 | `warnings[2]` | absent | The lightship uses 1716.0 t of hull steel (top-down); the cost prices 1136.4 t (bottom-up). They differ by 579.6 t (51.0 %), more than the 20 % limit (an Estimate). The cost keeps the bottom-up mass. | changed |
| sweep gas wide hull IGC_2G_EXACT 110x24 | `warnings[2]` | absent | The lightship uses 1716.0 t of hull steel (top-down); the cost prices 1136.4 t (bottom-up). They differ by 579.6 t (51.0 %), more than the 20 % limit (an Estimate). The cost keeps the bottom-up mass. | changed |

### ticket/431-box-k (2026-10-22)

Between `main ae3413f` and `this branch f9bf82a`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `checks[10].message` | GM 6.40 m (fluid), max GZ 1.85 m at 25° | GM 6.42 m (fluid), max GZ 1.85 m at 25° | changed |
| calibration amaggi-box-2000 | `checks[11].message` | GM 15.82 m (fluid), max GZ 2.80 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | GM 15.93 m (fluid), max GZ 2.81 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[5].message` | intact GM 1.70 m >= 0.15 m at the reported cargo 1861 t, draught 3.56 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 1.70 m >= 0.15 m at the reported cargo 1863 t, draught 3.56 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration amaggi-box-2000 | `checks[7].message` | GM 1.70 m (fluid), max GZ 0.31 m at 15° — fails: Area 30–40° 0.019 < 0.03, GZ at ≥ 30° 0.177 < 0.2, Angle of max GZ 15.000 < 25.0 | GM 1.70 m (fluid), max GZ 0.31 m at 14° — fails: Area 30–40° 0.019 < 0.03, GZ at ≥ 30° 0.176 < 0.2, Angle of max GZ 14.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[8].message` | GM 1.70 m (fluid), max GZ 0.31 m at 15° — fails: Area 30–40° 0.019 < 0.03, GZ at ≥ 30° 0.177 < 0.2, Angle of max GZ 15.000 < 25.0 | GM 1.70 m (fluid), max GZ 0.31 m at 14° — fails: Area 30–40° 0.019 < 0.03, GZ at ≥ 30° 0.176 < 0.2, Angle of max GZ 14.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[9].message` | GM 6.40 m (fluid), max GZ 1.85 m at 25° | GM 6.42 m (fluid), max GZ 1.85 m at 25° | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[10].message` | GM 3.94 m (fluid), max GZ 1.22 m at 26° | GM 3.96 m (fluid), max GZ 1.22 m at 26° | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[11].message` | GM 9.19 m (fluid), max GZ 1.80 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 9.26 m (fluid), max GZ 1.81 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[5].message` | intact GM 0.63 m >= 0.15 m at the reported cargo 1012 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 0.63 m >= 0.15 m at the reported cargo 1013 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[9].message` | GM 3.94 m (fluid), max GZ 1.22 m at 26° | GM 3.96 m (fluid), max GZ 1.22 m at 26° | changed |
| calibration canal-box-200x35x12-cby222 | `checks[10].message` | GM 6.97 m (fluid), max GZ 1.94 m at 25° | GM 6.99 m (fluid), max GZ 1.94 m at 25° | changed |
| calibration canal-box-200x35x12-cby222 | `checks[11].message` | GM 19.56 m (fluid), max GZ 3.03 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 19.69 m (fluid), max GZ 3.03 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| calibration canal-box-200x35x12-cby222 | `checks[5].message` | intact GM 2.39 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.39 m >= 0.15 m at the reported cargo 1419 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x12-cby222 | `checks[9].message` | GM 6.97 m (fluid), max GZ 1.94 m at 25° | GM 6.99 m (fluid), max GZ 1.94 m at 25° | changed |
| calibration canal-box-200x35x12-imt201 | `checks[10].message` | GM 6.97 m (fluid), max GZ 1.94 m at 25° | GM 6.99 m (fluid), max GZ 1.94 m at 25° | changed |
| calibration canal-box-200x35x12-imt201 | `checks[11].message` | GM 19.56 m (fluid), max GZ 3.03 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 19.69 m (fluid), max GZ 3.03 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| calibration canal-box-200x35x12-imt201 | `checks[5].message` | intact GM 2.39 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.39 m >= 0.15 m at the reported cargo 1419 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x12-imt201 | `checks[9].message` | GM 6.97 m (fluid), max GZ 1.94 m at 25° | GM 6.99 m (fluid), max GZ 1.94 m at 25° | changed |
| calibration canal-box-200x35x12-imt205 | `checks[10].message` | GM 6.97 m (fluid), max GZ 1.94 m at 25° | GM 6.99 m (fluid), max GZ 1.94 m at 25° | changed |
| calibration canal-box-200x35x12-imt205 | `checks[11].message` | GM 19.56 m (fluid), max GZ 3.03 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 19.69 m (fluid), max GZ 3.03 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| calibration canal-box-200x35x12-imt205 | `checks[5].message` | intact GM 2.39 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.39 m >= 0.15 m at the reported cargo 1419 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x12-imt205 | `checks[9].message` | GM 6.97 m (fluid), max GZ 1.94 m at 25° | GM 6.99 m (fluid), max GZ 1.94 m at 25° | changed |
| calibration canal-box-200x35x12-pb2012 | `checks[10].message` | GM 6.97 m (fluid), max GZ 1.94 m at 25° | GM 6.99 m (fluid), max GZ 1.94 m at 25° | changed |
| calibration canal-box-200x35x12-pb2012 | `checks[11].message` | GM 19.56 m (fluid), max GZ 3.03 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 19.69 m (fluid), max GZ 3.03 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| calibration canal-box-200x35x12-pb2012 | `checks[5].message` | intact GM 2.39 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.39 m >= 0.15 m at the reported cargo 1419 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x12-pb2012 | `checks[9].message` | GM 6.97 m (fluid), max GZ 1.94 m at 25° | GM 6.99 m (fluid), max GZ 1.94 m at 25° | changed |
| calibration canal-box-200x35x12-rci250 | `checks[10].message` | GM 6.97 m (fluid), max GZ 1.94 m at 25° | GM 6.99 m (fluid), max GZ 1.94 m at 25° | changed |
| calibration canal-box-200x35x12-rci250 | `checks[11].message` | GM 19.56 m (fluid), max GZ 3.03 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 19.69 m (fluid), max GZ 3.03 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| calibration canal-box-200x35x12-rci250 | `checks[5].message` | intact GM 2.39 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.39 m >= 0.15 m at the reported cargo 1419 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x12-rci250 | `checks[9].message` | GM 6.97 m (fluid), max GZ 1.94 m at 25° | GM 6.99 m (fluid), max GZ 1.94 m at 25° | changed |
| calibration canal-box-200x35x13-cby252 | `checks[10].message` | GM 6.79 m (fluid), max GZ 1.89 m at 25° | GM 6.60 m (fluid), max GZ 1.91 m at 25° | changed |
| calibration canal-box-200x35x13-cby252 | `checks[11].message` | GM 17.56 m (fluid), max GZ 2.92 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 17.68 m (fluid), max GZ 2.92 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| calibration canal-box-200x35x13-cby252 | `checks[5].message` | intact GM 2.25 m >= 0.15 m at the reported cargo 1381 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.25 m >= 0.15 m at the reported cargo 1383 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x13-cby252 | `checks[9].message` | GM 6.79 m (fluid), max GZ 1.89 m at 25° | GM 6.60 m (fluid), max GZ 1.91 m at 25° | changed |
| calibration canal-box-200x35x13-cby400 | `checks[10].message` | GM 6.79 m (fluid), max GZ 1.89 m at 25° | GM 6.60 m (fluid), max GZ 1.91 m at 25° | changed |
| calibration canal-box-200x35x13-cby400 | `checks[11].message` | GM 17.56 m (fluid), max GZ 2.92 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 17.68 m (fluid), max GZ 2.92 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| calibration canal-box-200x35x13-cby400 | `checks[5].message` | intact GM 2.25 m >= 0.15 m at the reported cargo 1381 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.25 m >= 0.15 m at the reported cargo 1383 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x13-cby400 | `checks[9].message` | GM 6.79 m (fluid), max GZ 1.89 m at 25° | GM 6.60 m (fluid), max GZ 1.91 m at 25° | changed |
| calibration canal-box-200x35x13-cby433 | `checks[10].message` | GM 6.79 m (fluid), max GZ 1.89 m at 25° | GM 6.60 m (fluid), max GZ 1.91 m at 25° | changed |
| calibration canal-box-200x35x13-cby433 | `checks[11].message` | GM 17.56 m (fluid), max GZ 2.92 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 17.68 m (fluid), max GZ 2.92 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| ... | 80848 more changed quantities | | | |

### ticket/452-shipd-hull (2026-10-22)

Between `main ae4ba7f` and `this branch 2bc82c6`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep hull shipd 80x14 | `result` | fill: warning: Option 'sweep hull shipd 80x14': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| warning: Option 'sweep hull shipd 80x14': `rule_sets` was not stored in the file; wrote in the Defaults Profile value [{"id":"is2008-a","version":"2.0.0","hash":"7dfa155b0d58383f73d35b9b0c037c89dbd928ad4bf22fe93a0a32b1eaee744f","source":"default"},{"id":"es-trin-2025","version":"1.0.0","hash":"a37a0c98b24d77e205b4cc04d4803b2de27912ba81232cc695a1984ef8e58d6a","source":"default"},{"id":"ovcd","version":"2.1.0","hash":"7daa76a269bcad107d2e87ca16df70669aa985aab05473296555b853124cce96","source":"default"}], marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |

### ticket/453-shipd-bulbs (2026-10-22)

Between `main 5d5ec18` and `this branch 8f81496`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep hull shipd bulbs 80 m | `result` | fill: warning: Option 'sweep hull shipd bulbs 80 m': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| warning: Option 'sweep hull shipd bulbs 80 m': `rule_sets` was not stored in the file; wrote in the Defaults Profile value [{"id":"is2008-a","version":"2.0.0","hash":"7dfa155b0d58383f73d35b9b0c037c89dbd928ad4bf22fe93a0a32b1eaee744f","source":"default"},{"id":"es-trin-2025","version":"1.0.0","hash":"a37a0c98b24d77e205b4cc04d4803b2de27912ba81232cc695a1984ef8e58d6a","source":"default"},{"id":"ovcd","version":"2.1.0","hash":"7daa76a269bcad107d2e87ca16df70669aa985aab05473296555b853124cce96","source":"default"}], marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |

### ticket/455-clipped-spaces (2026-10-22)

Between `main 54e0b1f` and `this branch 8c69483`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep gas cargo LNG pushed | `checks[16].message` | GM 5.74 m (fluid), max GZ 1.88 m at 25° | GM 4.60 m (fluid), max GZ 1.62 m at 25° | changed |
| sweep gas cargo LNG pushed | `checks[17].message` | GM 5.74 m (fluid), max GZ 1.88 m at 25° | GM 4.60 m (fluid), max GZ 1.62 m at 25° | changed |
| sweep gas cargo LNG pushed | `checks[18].message` | GM 9.52 m (fluid), max GZ 2.34 m at 21° — warning, not a failure: angle of max GZ 21 < 25 (IS Code 2.2.3) with no ballast; every other criterion holds. To sail light, take 537 t of ballast (the Ballast, departure condition meets every criterion) | GM 9.52 m (fluid), max GZ 2.34 m at 21° — warning, not a failure: angle of max GZ 21 < 25 (IS Code 2.2.3) with no ballast; every other criterion holds. To sail light, take 708 t of ballast (the Ballast, departure condition meets every criterion) | changed |
| sweep gas cargo LNG_ethane pushed | `checks[16].message` | GM 5.68 m (fluid), max GZ 1.88 m at 25° | GM 4.74 m (fluid), max GZ 1.64 m at 25° | changed |
| sweep gas cargo LNG_ethane pushed | `checks[17].message` | GM 5.68 m (fluid), max GZ 1.88 m at 25° | GM 4.74 m (fluid), max GZ 1.64 m at 25° | changed |
| sweep gas cargo LNG_ethane pushed | `checks[18].message` | GM 9.42 m (fluid), max GZ 2.33 m at 21° — warning, not a failure: angle of max GZ 21 < 25 (IS Code 2.2.3) with no ballast; every other criterion holds. To sail light, take 537 t of ballast (the Ballast, departure condition meets every criterion) | GM 9.42 m (fluid), max GZ 2.33 m at 21° — warning, not a failure: angle of max GZ 21 < 25 (IS Code 2.2.3) with no ballast; every other criterion holds. To sail light, take 665 t of ballast (the Ballast, departure condition meets every criterion) | changed |
| sweep gas channel 60x10 | `checks[16].message` | GM 4.35 m (fluid), max GZ 1.38 m at 25° | GM 3.30 m (fluid), max GZ 1.11 m at 25° | changed |
| sweep gas channel 60x10 | `checks[17].message` | GM 4.35 m (fluid), max GZ 1.38 m at 25° | GM 3.30 m (fluid), max GZ 1.11 m at 25° | changed |
| sweep gas channel 60x10 | `checks[18].message` | GM 8.76 m (fluid), max GZ 1.96 m at 21° — warning, not a failure: angle of max GZ 21 < 25 (IS Code 2.2.3) with no ballast; every other criterion holds. To sail light, take 241 t of ballast (the Ballast, departure condition meets every criterion) | GM 8.76 m (fluid), max GZ 1.96 m at 21° — warning, not a failure: angle of max GZ 21 < 25 (IS Code 2.2.3) with no ballast; every other criterion holds. To sail light, take 310 t of ballast (the Ballast, departure condition meets every criterion) | changed |
| sweep gas channel 90x14 | `checks[16].message` | GM 5.92 m (fluid), max GZ 1.92 m at 25° | GM 4.78 m (fluid), max GZ 1.64 m at 25° | changed |
| sweep gas channel 90x14 | `checks[17].message` | GM 5.92 m (fluid), max GZ 1.92 m at 25° | GM 4.78 m (fluid), max GZ 1.64 m at 25° | changed |
| sweep gas channel 90x14 | `checks[18].message` | GM 9.92 m (fluid), max GZ 2.38 m at 21° — warning, not a failure: angle of max GZ 21 < 25 (IS Code 2.2.3) with no ballast; every other criterion holds. To sail light, take 552 t of ballast (the Ballast, departure condition meets every criterion) | GM 9.92 m (fluid), max GZ 2.38 m at 21° — warning, not a failure: angle of max GZ 21 < 25 (IS Code 2.2.3) with no ballast; every other criterion holds. To sail light, take 713 t of ballast (the Ballast, departure condition meets every criterion) | changed |
| sweep hull offsets 76.5x11.4 | `checks[10].message` | GM 7.87 m (fluid), max GZ 2.10 m at 25° | GM 7.89 m (fluid), max GZ 2.10 m at 25° | changed |
| sweep hull offsets 76.5x11.4 | `checks[9].message` | GM 7.87 m (fluid), max GZ 2.10 m at 25° | GM 7.89 m (fluid), max GZ 2.10 m at 25° | changed |
| sweep optional ballast_plan | `checks[9].message` | GM 8.57 m (fluid), max GZ 2.35 m at 24° — fails: Angle of max GZ 24.000 < 25.0 | GM 8.45 m (fluid), max GZ 2.31 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| sweep optional vessel_class | `checks[19].message` | GM 4.43 m (fluid), max GZ 2.12 m at 37° | GM 4.37 m (fluid), max GZ 2.08 m at 36° | changed |
| sweep optional vessel_class | `checks[22].message` | GM 4.45 m (fluid), max GZ 2.11 m at 37° | GM 4.39 m (fluid), max GZ 2.07 m at 36° | changed |
| sweep optional vessel_scheme | `checks[19].message` | GM 4.90 m (fluid), max GZ 2.26 m at 36° | GM 4.84 m (fluid), max GZ 2.22 m at 36° | changed |
| sweep optional vessel_scheme | `checks[22].message` | GM 4.92 m (fluid), max GZ 2.25 m at 36° | GM 4.86 m (fluid), max GZ 2.21 m at 36° | changed |
| sweep gas channel 60x10 | `loading_conditions.conditions[2].gz[60][1]` | 0.168113603517 | -0.250941565353 | -249 % |
| sweep gas channel 60x10 | `loading_conditions.conditions[3].gz[60][1]` | 0.168113603517 | -0.250941565353 | -249 % |
| sweep gas channel 60x10 | `stability.conditions[2].gz[60][1]` | 0.168113603517 | -0.250941565353 | -249 % |
| sweep gas channel 60x10 | `stability.conditions[3].gz[60][1]` | 0.168113603517 | -0.250941565353 | -249 % |
| sweep gas channel 60x10 | `loading_conditions.conditions[2].gz[59][1]` | 0.224266750108 | -0.192253538973 | -186 % |
| sweep gas channel 60x10 | `loading_conditions.conditions[3].gz[59][1]` | 0.224266750108 | -0.192253538973 | -186 % |
| sweep gas channel 60x10 | `stability.conditions[2].gz[59][1]` | 0.224266750108 | -0.192253538973 | -186 % |
| sweep gas channel 60x10 | `stability.conditions[3].gz[59][1]` | 0.224266750108 | -0.192253538973 | -186 % |
| sweep gas channel 90x14 | `loading_conditions.conditions[2].gz[60][1]` | 0.26193543596 | -0.159957719097 | -161 % |
| sweep gas channel 90x14 | `loading_conditions.conditions[3].gz[60][1]` | 0.26193543596 | -0.159957719097 | -161 % |
| sweep gas channel 90x14 | `stability.conditions[2].gz[60][1]` | 0.26193543596 | -0.159957719097 | -161 % |
| sweep gas channel 90x14 | `stability.conditions[3].gz[60][1]` | 0.26193543596 | -0.159957719097 | -161 % |
| sweep gas channel 60x10 | `loading_conditions.conditions[2].gz[58][1]` | 0.279934618547 | -0.133882399651 | -148 % |
| sweep gas channel 60x10 | `loading_conditions.conditions[3].gz[58][1]` | 0.279934618547 | -0.133882399651 | -148 % |
| sweep gas channel 60x10 | `stability.conditions[2].gz[58][1]` | 0.279934618547 | -0.133882399651 | -148 % |
| sweep gas channel 60x10 | `stability.conditions[3].gz[58][1]` | 0.279934618547 | -0.133882399651 | -148 % |
| sweep gas cargo LNG pushed | `loading_conditions.conditions[2].gz[60][1]` | 0.306991545658 | -0.0846694905296 | -128 % |
| sweep gas cargo LNG pushed | `loading_conditions.conditions[3].gz[60][1]` | 0.306991545658 | -0.0846694905296 | -128 % |
| sweep gas cargo LNG pushed | `stability.conditions[2].gz[60][1]` | 0.306991545658 | -0.0846694905296 | -128 % |
| sweep gas cargo LNG pushed | `stability.conditions[3].gz[60][1]` | 0.306991545658 | -0.0846694905296 | -128 % |
| sweep gas cargo LNG_ethane pushed | `loading_conditions.conditions[2].gz[60][1]` | 0.298784061272 | -0.0698614353302 | -123 % |
| ... | 3205 more changed quantities | | | |

### ticket/464-gas-consumption (2026-10-22)

Between `main b68ecb7` and `this branch ad7d92a`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `boil_off.evaluated` | absent | False | changed |
| sweep CN-derived liquid 1 (88x16.3) | `boil_off.reason` | absent | the boil-off is worked out for LNG only (the latent heat of methane is the data held) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[28].message` | absent | only methane (LNG) vapour may fuel an engine in a machinery space of category A (IGC Code 16.1); another cargo gas needs the Administration's acceptance (16.9.1) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[28].name` | absent | cargo as fuel | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[28].ok` | absent | False | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[28].severity` | absent | warning | changed |
| sweep CN-derived liquid 1 (88x16.3) | `powering.environments[0].fuel_gas_kg_per_h` | absent | 89.5686094878 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `powering.environments[0].fuel_gas_kj_per_kwh` | absent | 8862 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `powering.fuel_gas.alternator_efficiency` | absent | 0.955 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `powering.fuel_gas.basis` | absent | Wartsila 20DF Product Guide 1/2018 p. 3-1 (6L20DF, gas mode, 160 kW per cylinder), a published dual-fuel genset of the same size class: a stand-in Estimate until a maker's sheet for the chosen genset is found | changed |
| sweep CN-derived liquid 1 (88x16.3) | `powering.fuel_gas.lower_calorific_value_kj_per_kg` | absent | 49620 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `boil_off.evaluated` | absent | False | changed |
| sweep CN-derived liquid 2 (130x16.3) | `boil_off.reason` | absent | the boil-off is worked out for LNG only (the latent heat of methane is the data held) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[29].message` | absent | only methane (LNG) vapour may fuel an engine in a machinery space of category A (IGC Code 16.1); another cargo gas needs the Administration's acceptance (16.9.1) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[29].name` | absent | cargo as fuel | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[29].ok` | absent | False | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[29].severity` | absent | warning | changed |
| sweep CN-derived liquid 2 (130x16.3) | `powering.environments[0].fuel_gas_kg_per_h` | absent | 125.508350798 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `powering.environments[0].fuel_gas_kj_per_kwh` | absent | 8714.65666838 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `powering.fuel_gas.alternator_efficiency` | absent | 0.955 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `powering.fuel_gas.basis` | absent | Wartsila 20DF Product Guide 1/2018 p. 3-1 (6L20DF, gas mode, 160 kW per cylinder), a published dual-fuel genset of the same size class: a stand-in Estimate until a maker's sheet for the chosen genset is found | changed |
| sweep CN-derived liquid 2 (130x16.3) | `powering.fuel_gas.lower_calorific_value_kj_per_kg` | absent | 49620 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `boil_off.evaluated` | absent | False | changed |
| sweep CN-derived liquid 3 (130x17.2) | `boil_off.reason` | absent | the boil-off is worked out for LNG only (the latent heat of methane is the data held) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[28].message` | absent | only methane (LNG) vapour may fuel an engine in a machinery space of category A (IGC Code 16.1); another cargo gas needs the Administration's acceptance (16.9.1) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[28].name` | absent | cargo as fuel | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[28].ok` | absent | False | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[28].severity` | absent | warning | changed |
| sweep CN-derived liquid 3 (130x17.2) | `powering.environments[0].fuel_gas_kg_per_h` | absent | 129.922498711 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `powering.environments[0].fuel_gas_kj_per_kwh` | absent | 8664.45951741 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `powering.fuel_gas.alternator_efficiency` | absent | 0.955 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `powering.fuel_gas.basis` | absent | Wartsila 20DF Product Guide 1/2018 p. 3-1 (6L20DF, gas mode, 160 kW per cylinder), a published dual-fuel genset of the same size class: a stand-in Estimate until a maker's sheet for the chosen genset is found | changed |
| sweep CN-derived liquid 3 (130x17.2) | `powering.fuel_gas.lower_calorific_value_kj_per_kg` | absent | 49620 | changed |
| sweep default depth gas 90x14 | `boil_off.ambient_air_c` | absent | 45 | changed |
| sweep default depth gas 90x14 | `boil_off.basis` | absent | Conduction through the insulation at the upper ambient design air temperature (IGC Code 7.2), over the latent heat of methane (NIST saturation table); domes, saddles and pipes are not in the heat leak. The conductivity is an Estimate. | changed |
| sweep default depth gas 90x14 | `boil_off.boil_off_kg_per_h` | absent | 176.765923467 | changed |
| sweep default depth gas 90x14 | `boil_off.cargo_temperature_c` | absent | -162 | changed |
| sweep default depth gas 90x14 | `boil_off.conductivity_w_per_mk` | absent | 0.026 | changed |
| sweep default depth gas 90x14 | `boil_off.evaluated` | absent | True | changed |
| sweep default depth gas 90x14 | `boil_off.gas_use_kg_per_h` | absent | 66.6792680576 | changed |
| ... | 1192 more changed quantities | | | |

### ticket/522-igc-min-pressure (2026-10-22)

Between `main fc7e931` and `this branch abbf71f`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep gas carriage LPG_butane fully_refrigerated | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.97 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.95 m of 6.00 m | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[21].message` | tank length 37.25 m / inner diameter 7.63 m = 4.88 <= 7.0 | tank length 37.25 m / inner diameter 7.62 m = 4.89 <= 7.0 | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[22].message` | freeboard 3.09 m at the carried draught 2.91 m >= required 0.3 m | freeboard 3.05 m at the carried draught 2.95 m >= required 0.3 m | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[23].message` | GM 1.50 m (fluid), max GZ 1.13 m at 36° | GM 1.45 m (fluid), max GZ 1.10 m at 36° | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[24].message` | GM 1.49 m (fluid), max GZ 1.12 m at 36° | GM 1.45 m (fluid), max GZ 1.09 m at 36° | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[25].message` | GM 5.77 m (fluid), max GZ 1.69 m at 26° | GM 5.43 m (fluid), max GZ 1.64 m at 26° | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[26].message` | GM 5.82 m (fluid), max GZ 1.68 m at 26° | GM 5.47 m (fluid), max GZ 1.64 m at 26° | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[3].message` | freeboard 3.09 m >= required 0.3 m | freeboard 3.05 m >= required 0.3 m | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.97 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.95 m of 6.00 m | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[21].message` | tank length 37.25 m / inner diameter 7.63 m = 4.88 <= 7.0 | tank length 37.25 m / inner diameter 7.62 m = 4.89 <= 7.0 | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[22].message` | freeboard 3.11 m at the carried draught 2.89 m >= required 0.3 m | freeboard 3.07 m at the carried draught 2.93 m >= required 0.3 m | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[23].message` | GM 1.51 m (fluid), max GZ 1.13 m at 36° | GM 1.46 m (fluid), max GZ 1.10 m at 36° | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[24].message` | GM 1.50 m (fluid), max GZ 1.13 m at 36° | GM 1.46 m (fluid), max GZ 1.10 m at 36° | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[25].message` | GM 5.77 m (fluid), max GZ 1.69 m at 26° | GM 5.43 m (fluid), max GZ 1.64 m at 26° | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[26].message` | GM 5.82 m (fluid), max GZ 1.68 m at 26° | GM 5.47 m (fluid), max GZ 1.64 m at 26° | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[3].message` | freeboard 3.11 m >= required 0.3 m | freeboard 3.07 m >= required 0.3 m | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.97 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.95 m of 6.00 m | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[21].message` | tank length 37.25 m / inner diameter 7.63 m = 4.88 <= 7.0 | tank length 37.25 m / inner diameter 7.62 m = 4.89 <= 7.0 | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[22].message` | freeboard 3.15 m at the carried draught 2.85 m >= required 0.3 m | freeboard 3.11 m at the carried draught 2.89 m >= required 0.3 m | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[23].message` | GM 1.54 m (fluid), max GZ 1.15 m at 36° | GM 1.49 m (fluid), max GZ 1.12 m at 36° | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[24].message` | GM 1.54 m (fluid), max GZ 1.15 m at 36° | GM 1.49 m (fluid), max GZ 1.12 m at 36° | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[25].message` | GM 5.77 m (fluid), max GZ 1.69 m at 26° | GM 5.43 m (fluid), max GZ 1.64 m at 26° | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[26].message` | GM 5.82 m (fluid), max GZ 1.68 m at 26° | GM 5.47 m (fluid), max GZ 1.64 m at 26° | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[3].message` | freeboard 3.15 m >= required 0.3 m | freeboard 3.11 m >= required 0.3 m | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `loading_conditions.conditions[2].draught_fwd_m` | 0.582449890263 | 0.653952017041 | +12.3 % |
| sweep gas carriage LPG_butane fully_refrigerated | `stability.conditions[2].draught_fwd_m` | 0.582449890263 | 0.653952017041 | +12.3 % |
| sweep gas carriage LPG_mix fully_refrigerated | `loading_conditions.conditions[2].draught_fwd_m` | 0.582449890263 | 0.653952017041 | +12.3 % |
| sweep gas carriage LPG_mix fully_refrigerated | `stability.conditions[2].draught_fwd_m` | 0.582449890263 | 0.653952017041 | +12.3 % |
| sweep gas carriage LPG_propane fully_refrigerated | `loading_conditions.conditions[2].draught_fwd_m` | 0.582449890263 | 0.653952017041 | +12.3 % |
| sweep gas carriage LPG_propane fully_refrigerated | `stability.conditions[2].draught_fwd_m` | 0.582449890263 | 0.653952017041 | +12.3 % |
| sweep gas carriage LPG_butane fully_refrigerated | `loading_conditions.conditions[3].draught_fwd_m` | 0.622107621598 | 0.693418765958 | +11.5 % |
| sweep gas carriage LPG_butane fully_refrigerated | `stability.conditions[3].draught_fwd_m` | 0.622107621598 | 0.693418765958 | +11.5 % |
| sweep gas carriage LPG_mix fully_refrigerated | `loading_conditions.conditions[3].draught_fwd_m` | 0.622107621598 | 0.693418765958 | +11.5 % |
| sweep gas carriage LPG_mix fully_refrigerated | `stability.conditions[3].draught_fwd_m` | 0.622107621598 | 0.693418765958 | +11.5 % |
| sweep gas carriage LPG_propane fully_refrigerated | `loading_conditions.conditions[3].draught_fwd_m` | 0.622107621598 | 0.693418765958 | +11.5 % |
| sweep gas carriage LPG_propane fully_refrigerated | `stability.conditions[3].draught_fwd_m` | 0.622107621598 | 0.693418765958 | +11.5 % |
| sweep gas carriage LPG_propane fully_refrigerated | `loading_conditions.conditions[0].trim_m` | 0.485692462593 | 0.515445476217 | +6.13 % |
| sweep gas carriage LPG_propane fully_refrigerated | `stability.conditions[0].trim_m` | 0.485692462593 | 0.515445476217 | +6.13 % |
| sweep gas carriage LPG_butane fully_refrigerated | `loading_conditions.conditions[3].criteria[5].value` | 5.81786874375 | 5.46585415334 | -6.05 % |
| sweep gas carriage LPG_butane fully_refrigerated | `loading_conditions.conditions[3].gm_fluid_m` | 5.81786874375 | 5.46585415334 | -6.05 % |
| ... | 2156 more changed quantities | | | |

### ticket/526-one-g-knot (2026-10-22)

Between `main 263faba` and `this branch ced6c75`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration europa-iib-rdb06 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 120 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 303 kW, L_S 7.0 m taken as the pusher length, B_S 4.8 m). | Coupling force between the pusher and the pushed craft: 120 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 304 kW, L_S 7.0 m taken as the pusher length, B_S 4.8 m). | changed |
| calibration mcdonough-195x35x12 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 88 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 235 kW, L_S 5.9 m taken as the pusher length, B_S 4.3 m). | Coupling force between the pusher and the pushed craft: 88 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 236 kW, L_S 5.9 m taken as the pusher length, B_S 4.3 m). | changed |
| calibration taf-seine-1973 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 126 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 314 kW, L_S 7.2 m taken as the pusher length, B_S 4.9 m). | Coupling force between the pusher and the pushed craft: 126 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 315 kW, L_S 7.2 m taken as the pusher length, B_S 4.9 m). | changed |
| calibration taf-seine-1996 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 120 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 303 kW, L_S 7.0 m taken as the pusher length, B_S 4.8 m). | Coupling force between the pusher and the pushed craft: 120 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 304 kW, L_S 7.0 m taken as the pusher length, B_S 4.8 m). | changed |
| calibration taf-seine-1997 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 139 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 341 kW, L_S 7.6 m taken as the pusher length, B_S 5.1 m). | Coupling force between the pusher and the pushed craft: 139 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 342 kW, L_S 7.6 m taken as the pusher length, B_S 5.1 m). | changed |
| calibration taf-seine-2008 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 137 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 337 kW, L_S 7.5 m taken as the pusher length, B_S 5.0 m). | Coupling force between the pusher and the pushed craft: 137 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 337 kW, L_S 7.6 m taken as the pusher length, B_S 5.0 m). | changed |
| sweep box convoy 2x3 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 1118 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1889 kW, L_S 23.8 m taken as the pusher length, B_S 10.9 m). | Coupling force between the pusher and the pushed craft: 1118 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1890 kW, L_S 23.8 m taken as the pusher length, B_S 10.9 m). | changed |
| sweep box convoy 2x3 in a lock | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 1118 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1889 kW, L_S 23.8 m taken as the pusher length, B_S 10.9 m). | Coupling force between the pusher and the pushed craft: 1118 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1890 kW, L_S 23.8 m taken as the pusher length, B_S 10.9 m). | changed |
| sweep crude carries nothing (draught limit) | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 672 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1245 kW, L_S 18.0 m taken as the pusher length, B_S 9.0 m). | Coupling force between the pusher and the pushed craft: 673 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1245 kW, L_S 18.0 m taken as the pusher length, B_S 9.0 m). | changed |
| sweep crude channel 90x14 | `checks[5].message` | Channel: service 7.5 kn <= 0.95 x Schijf limit 8.07 kn | Channel: service 7.5 kn <= 0.95 x Schijf limit 8.06 kn | changed |
| sweep diesel carries nothing (draught limit) | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 672 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1245 kW, L_S 18.0 m taken as the pusher length, B_S 9.0 m). | Coupling force between the pusher and the pushed craft: 673 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 1245 kW, L_S 18.0 m taken as the pusher length, B_S 9.0 m). | changed |
| sweep gas cargo LPG_mix pushed | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 204 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 468 kW, L_S 9.4 m taken as the pusher length, B_S 5.8 m). | Coupling force between the pusher and the pushed craft: 204 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 469 kW, L_S 9.4 m taken as the pusher length, B_S 5.8 m). | changed |
| sweep gas channel 90x14 | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 197 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 455 kW, L_S 9.2 m taken as the pusher length, B_S 5.7 m). | Coupling force between the pusher and the pushed craft: 197 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 456 kW, L_S 9.2 m taken as the pusher length, B_S 5.7 m). | changed |
| sweep hopper channel 60x10 | `checks[15].message` | Channel: service 9.0 kn <= 0.95 x Schijf limit 9.69 kn | Channel: service 9.0 kn <= 0.95 x Schijf limit 9.68 kn | changed |
| sweep optional channel_bank_slope | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 169 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 401 kW, L_S 8.5 m taken as the pusher length, B_S 5.4 m). | Coupling force between the pusher and the pushed craft: 169 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 402 kW, L_S 8.5 m taken as the pusher length, B_S 5.4 m). | changed |
| sweep optional channel_current_kn | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 169 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 401 kW, L_S 8.5 m taken as the pusher length, B_S 5.4 m). | Coupling force between the pusher and the pushed craft: 169 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 402 kW, L_S 8.5 m taken as the pusher length, B_S 5.4 m). | changed |
| sweep optional channel_under_keel_clearance_m | `checks[6].message` | Channel: service 4.0 kn <= 0.95 x Schijf limit 4.25 kn | Channel: service 4.0 kn <= 0.95 x Schijf limit 4.24 kn | changed |
| sweep optional cofferdam_m | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 187 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 435 kW, L_S 9.0 m taken as the pusher length, B_S 5.6 m). | Coupling force between the pusher and the pushed craft: 187 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 436 kW, L_S 9.0 m taken as the pusher length, B_S 5.6 m). | changed |
| sweep optional double_bottom_m | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 184 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 429 kW, L_S 8.9 m taken as the pusher length, B_S 5.6 m). | Coupling force between the pusher and the pushed craft: 184 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 430 kW, L_S 8.9 m taken as the pusher length, B_S 5.6 m). | changed |
| sweep optional slop_share | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 185 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 433 kW, L_S 8.9 m taken as the pusher length, B_S 5.6 m). | Coupling force between the pusher and the pushed craft: 186 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 433 kW, L_S 8.9 m taken as the pusher length, B_S 5.6 m). | changed |
| sweep optional squat_safety_margin_m | `formation.notes[1]` | Coupling force between the pusher and the pushed craft: 169 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 401 kW, L_S 8.5 m taken as the pusher length, B_S 5.4 m). | Coupling force between the pusher and the pushed craft: 169 kN (ES-TRIN 2025/1, ESI-III-6 2.1: 270 x P_B x L_S / B_S, with P_B 402 kW, L_S 8.5 m taken as the pusher length, B_S 5.4 m). | changed |
| sweep CN-derived liquid 2 (130x16.3) | `loading_conditions.conditions[0].gz[57][1]` | -8.211692023e-05 | -8.30334010178e-05 | -1.12 % |
| sweep CN-derived liquid 2 (130x16.3) | `stability.conditions[0].gz[57][1]` | -8.211692023e-05 | -8.30334010178e-05 | -1.12 % |
| sweep box self-propelled 60x10 | `loading_conditions.conditions[0].gz[58][1]` | -0.000988771695421 | -0.000984665289963 | +0.415 % |
| sweep box self-propelled 60x10 | `stability.conditions[0].gz[58][1]` | -0.000988771695421 | -0.000984665289963 | +0.415 % |
| sweep gas IGC_2G 60x10 | `loading_conditions.conditions[1].gz[59][1]` | 0.000803167014991 | 0.000802304002826 | -0.107 % |
| sweep gas IGC_2G 60x10 | `stability.conditions[1].gz[59][1]` | 0.000803167014991 | 0.000802304002826 | -0.107 % |
| sweep gas IGC_2G_EXACT 60x10 | `loading_conditions.conditions[1].gz[59][1]` | 0.000803167014991 | 0.000802304002826 | -0.107 % |
| sweep gas IGC_2G_EXACT 60x10 | `stability.conditions[1].gz[59][1]` | 0.000803167014991 | 0.000802304002826 | -0.107 % |
| sweep hopper 90x14 | `loading_conditions.conditions[1].gz[57][1]` | 0.00114481196123 | 0.00114364597197 | -0.102 % |
| sweep hopper 90x14 | `stability.conditions[1].gz[57][1]` | 0.00114481196123 | 0.00114364597197 | -0.102 % |
| sweep optional accommodation_unit_count_dry | `loading_conditions.conditions[1].gz[57][1]` | 0.00114481196123 | 0.00114364597197 | -0.102 % |
| sweep optional accommodation_unit_count_dry | `stability.conditions[1].gz[57][1]` | 0.00114481196123 | 0.00114364597197 | -0.102 % |
| sweep optional battery_unit_count_dry | `loading_conditions.conditions[1].gz[57][1]` | 0.00114481196123 | 0.00114364597197 | -0.102 % |
| sweep optional battery_unit_count_dry | `stability.conditions[1].gz[57][1]` | 0.00114481196123 | 0.00114364597197 | -0.102 % |
| sweep optional bow_rake_length_m | `loading_conditions.conditions[1].gz[57][1]` | 0.00114481196123 | 0.00114364597197 | -0.102 % |
| sweep optional bow_rake_length_m | `stability.conditions[1].gz[57][1]` | 0.00114481196123 | 0.00114364597197 | -0.102 % |
| sweep optional bow_rake_length_to_depth_ratio | `loading_conditions.conditions[1].gz[57][1]` | 0.00114481196123 | 0.00114364597197 | -0.102 % |
| sweep optional bow_rake_length_to_depth_ratio | `stability.conditions[1].gz[57][1]` | 0.00114481196123 | 0.00114364597197 | -0.102 % |
| sweep optional bow_rake_rise_m | `loading_conditions.conditions[1].gz[57][1]` | 0.00114481196123 | 0.00114364597197 | -0.102 % |
| ... | 110658 more changed quantities | | | |

### ticket/534-governing-names (2026-10-22)

Between `main 54e0b1f` and `this branch 4d0d141`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `stability.governing` | Full load, departure | absent | changed |
| calibration amaggi-box-2000 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration canal-box-200x25x12-pb2230 | `stability.governing` | Full load, departure | absent | changed |
| calibration canal-box-200x25x12-pb2230 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration canal-box-200x35x12-cby222 | `stability.governing` | Full load, departure | absent | changed |
| calibration canal-box-200x35x12-cby222 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration canal-box-200x35x12-imt201 | `stability.governing` | Full load, departure | absent | changed |
| calibration canal-box-200x35x12-imt201 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration canal-box-200x35x12-imt205 | `stability.governing` | Full load, departure | absent | changed |
| calibration canal-box-200x35x12-imt205 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration canal-box-200x35x12-pb2012 | `stability.governing` | Full load, departure | absent | changed |
| calibration canal-box-200x35x12-pb2012 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration canal-box-200x35x12-rci250 | `stability.governing` | Full load, departure | absent | changed |
| calibration canal-box-200x35x12-rci250 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration canal-box-200x35x13-cby252 | `stability.governing` | Full load, departure | absent | changed |
| calibration canal-box-200x35x13-cby252 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration canal-box-200x35x13-cby400 | `stability.governing` | Full load, departure | absent | changed |
| calibration canal-box-200x35x13-cby400 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration canal-box-200x35x13-cby433 | `stability.governing` | Full load, departure | absent | changed |
| calibration canal-box-200x35x13-cby433 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration canal-box-200x35x13-pb2352 | `stability.governing` | Full load, departure | absent | changed |
| calibration canal-box-200x35x13-pb2352 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration cargill-amazon-jumbo | `stability.governing` | Full load, departure | absent | changed |
| calibration cargill-amazon-jumbo | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration danube-barge-77 | `stability.governing` | Full load, departure | absent | changed |
| calibration danube-barge-77 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration dsb-holdbarge-1997-76.5 | `stability.governing` | Full load, departure | absent | changed |
| calibration dsb-holdbarge-1997-76.5 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration europa-iib-1635ou | `stability.governing` | Full load, departure | absent | changed |
| calibration europa-iib-1635ou | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration europa-iib-rdb06 | `stability.governing` | Full load, departure | absent | changed |
| calibration europa-iib-rdb06 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration hidrovia-lhg-3200 | `stability.governing` | Full load, departure | absent | changed |
| calibration hidrovia-lhg-3200 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration jeffboat-am2100 | `stability.governing` | Full load, departure | absent | changed |
| calibration jeffboat-am2100 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration mcdonough-195x35x12 | `stability.governing` | Full load, departure | absent | changed |
| calibration mcdonough-195x35x12 | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| calibration meb-dcb23-ptich | `stability.governing` | Full load, departure | absent | changed |
| calibration meb-dcb23-ptich | `stability.lowest_gm_condition` | absent | Full load, departure | changed |
| ... | 442 more changed quantities | | | |

### ticket/549-trim-message (2026-10-22)

Between `main fc7e931` and `this branch c6ef045`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep box self-propelled 90x14 | `checks[13].message` | the hull floats within 10 degrees of trim (Laden) | no trim balances the load: Laden: LCG 53.78 m is forward of the furthest LCB the hull reaches (50.24 m) | changed |
| sweep default depth dry bulk 90x14 | `checks[13].message` | the hull floats within 10 degrees of trim (Laden) | no trim balances the load: Laden: LCG 53.73 m is forward of the furthest LCB the hull reaches (50.24 m) | changed |
| sweep hull midship section in a channel 80x11.4 | `checks[13].message` | the hull floats within 10 degrees of trim (Laden) | no trim balances the load: Laden: LCG 45.77 m is forward of the furthest LCB the hull reaches (43.23 m) | changed |
| sweep optional aft_block_all_dry | `checks[13].message` | the hull floats within 10 degrees of trim (Laden) | no trim balances the load: Laden: LCG 53.78 m is forward of the furthest LCB the hull reaches (50.24 m) | changed |
| sweep optional propulsive_efficiency | `checks[13].message` | the hull floats within 10 degrees of trim (Laden) | no trim balances the load: Laden: LCG 53.80 m is forward of the furthest LCB the hull reaches (50.25 m) | changed |
| sweep optional vessel_class | `checks[14].message` | the hull floats within 10 degrees of trim (Laden) | no trim balances the load: Laden: LCG 59.80 m is forward of the furthest LCB the hull reaches (54.41 m) | changed |
| sweep optional vessel_scheme | `checks[14].message` | the hull floats within 10 degrees of trim (Laden) | no trim balances the load: Laden: LCG 61.10 m is forward of the furthest LCB the hull reaches (55.21 m) | changed |

### ticket/577-igc-pressure (2026-10-22)

Between `main 2bd64c3` and `this branch cc0d426`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep gas carriage LPG_butane fully_refrigerated | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.96 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.97 m of 6.00 m | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[22].message` | freeboard 3.05 m at the carried draught 2.95 m >= required 0.3 m | freeboard 3.07 m at the carried draught 2.93 m >= required 0.3 m | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[23].message` | GM 1.45 m (fluid), max GZ 1.09 m at 36° | GM 1.47 m (fluid), max GZ 1.11 m at 36° | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[24].message` | GM 1.44 m (fluid), max GZ 1.09 m at 36° | GM 1.46 m (fluid), max GZ 1.10 m at 36° | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[25].message` | GM 5.42 m (fluid), max GZ 1.65 m at 26° | GM 5.56 m (fluid), max GZ 1.66 m at 26° | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[26].message` | GM 5.46 m (fluid), max GZ 1.64 m at 26° | GM 5.60 m (fluid), max GZ 1.66 m at 26° | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[3].message` | freeboard 3.05 m >= required 0.3 m | freeboard 3.07 m >= required 0.3 m | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.96 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.97 m of 6.00 m | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[22].message` | freeboard 3.06 m at the carried draught 2.94 m >= required 0.3 m | freeboard 3.09 m at the carried draught 2.91 m >= required 0.3 m | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[23].message` | GM 1.46 m (fluid), max GZ 1.10 m at 36° | GM 1.49 m (fluid), max GZ 1.12 m at 36° | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[24].message` | GM 1.45 m (fluid), max GZ 1.10 m at 36° | GM 1.48 m (fluid), max GZ 1.11 m at 36° | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[25].message` | GM 5.42 m (fluid), max GZ 1.65 m at 26° | GM 5.63 m (fluid), max GZ 1.67 m at 26° | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[26].message` | GM 5.46 m (fluid), max GZ 1.64 m at 26° | GM 5.67 m (fluid), max GZ 1.67 m at 26° | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[3].message` | freeboard 3.06 m >= required 0.3 m | freeboard 3.09 m >= required 0.3 m | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.96 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.97 m of 6.00 m | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[22].message` | freeboard 3.10 m at the carried draught 2.90 m >= required 0.3 m | freeboard 3.13 m at the carried draught 2.87 m >= required 0.3 m | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[23].message` | GM 1.49 m (fluid), max GZ 1.12 m at 36° | GM 1.52 m (fluid), max GZ 1.14 m at 36° | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[24].message` | GM 1.48 m (fluid), max GZ 1.12 m at 36° | GM 1.51 m (fluid), max GZ 1.13 m at 36° | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[25].message` | GM 5.42 m (fluid), max GZ 1.65 m at 26° | GM 5.63 m (fluid), max GZ 1.67 m at 26° | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[26].message` | GM 5.46 m (fluid), max GZ 1.64 m at 26° | GM 5.67 m (fluid), max GZ 1.67 m at 26° | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[3].message` | freeboard 3.10 m >= required 0.3 m | freeboard 3.13 m >= required 0.3 m | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `loading_conditions.conditions[2].draught_fwd_m` | 0.659937267646 | 0.616548668958 | -6.57 % |
| sweep gas carriage LPG_mix fully_refrigerated | `stability.conditions[2].draught_fwd_m` | 0.659937267646 | 0.616548668958 | -6.57 % |
| sweep gas carriage LPG_propane fully_refrigerated | `loading_conditions.conditions[2].draught_fwd_m` | 0.659937267646 | 0.616548668958 | -6.57 % |
| sweep gas carriage LPG_propane fully_refrigerated | `stability.conditions[2].draught_fwd_m` | 0.659937267646 | 0.616548668958 | -6.57 % |
| sweep gas carriage LPG_mix fully_refrigerated | `loading_conditions.conditions[3].draught_fwd_m` | 0.699399778504 | 0.656126019518 | -6.19 % |
| sweep gas carriage LPG_mix fully_refrigerated | `stability.conditions[3].draught_fwd_m` | 0.699399778504 | 0.656126019518 | -6.19 % |
| sweep gas carriage LPG_propane fully_refrigerated | `loading_conditions.conditions[3].draught_fwd_m` | 0.699399778504 | 0.656126019518 | -6.19 % |
| sweep gas carriage LPG_propane fully_refrigerated | `stability.conditions[3].draught_fwd_m` | 0.699399778504 | 0.656126019518 | -6.19 % |
| sweep gas carriage LPG_butane fully_refrigerated | `loading_conditions.conditions[2].draught_fwd_m` | 0.659937267646 | 0.631027442165 | -4.38 % |
| sweep gas carriage LPG_butane fully_refrigerated | `stability.conditions[2].draught_fwd_m` | 0.659937267646 | 0.631027442165 | -4.38 % |
| sweep gas carriage LPG_butane fully_refrigerated | `loading_conditions.conditions[3].draught_fwd_m` | 0.699399778504 | 0.670566461121 | -4.12 % |
| sweep gas carriage LPG_butane fully_refrigerated | `stability.conditions[3].draught_fwd_m` | 0.699399778504 | 0.670566461121 | -4.12 % |
| sweep gas carriage LPG_mix fully_refrigerated | `loading_conditions.conditions[3].criteria[5].value` | 5.46166547222 | 5.66938141668 | +3.8 % |
| sweep gas carriage LPG_mix fully_refrigerated | `loading_conditions.conditions[3].gm_fluid_m` | 5.46166547222 | 5.66938141668 | +3.8 % |
| sweep gas carriage LPG_mix fully_refrigerated | `stability.conditions[3].criteria[5].value` | 5.46166547222 | 5.66938141668 | +3.8 % |
| sweep gas carriage LPG_mix fully_refrigerated | `stability.conditions[3].gm_fluid_m` | 5.46166547222 | 5.66938141668 | +3.8 % |
| sweep gas carriage LPG_propane fully_refrigerated | `loading_conditions.conditions[3].criteria[5].value` | 5.46166547222 | 5.66938141668 | +3.8 % |
| sweep gas carriage LPG_propane fully_refrigerated | `loading_conditions.conditions[3].gm_fluid_m` | 5.46166547222 | 5.66938141668 | +3.8 % |
| sweep gas carriage LPG_propane fully_refrigerated | `stability.conditions[3].criteria[5].value` | 5.46166547222 | 5.66938141668 | +3.8 % |
| ... | 2153 more changed quantities | | | |

### ticket/592-downflooding-openings (2026-10-22)

Between `main 8b47128` and `this branch 73cf6bf`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep downflooding opening gas 90x11.4 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.67 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.06 m of 6.00 m | changed |
| sweep downflooding opening gas 90x11.4 | `checks[21].message` | tank length 28.10 m / inner diameter 7.70 m = 3.65 <= 7.0 | tank length 28.10 m / inner diameter 4.06 m = 6.92 <= 7.0 | changed |
| sweep downflooding opening gas 90x11.4 | `checks[22].message` | freeboard 2.78 m at the carried draught 2.22 m >= required 0.3 m | freeboard 3.40 m at the carried draught 1.60 m >= required 0.3 m | changed |
| sweep downflooding opening gas 90x11.4 | `checks[23].message` | GM 2.45 m (fluid), max GZ 1.34 m at 32° | GM 5.01 m (fluid), max GZ 2.20 m at 37° | changed |
| sweep downflooding opening gas 90x11.4 | `checks[24].message` | GM 2.46 m (fluid), max GZ 1.33 m at 32° | GM 5.04 m (fluid), max GZ 2.19 m at 37° | changed |
| sweep downflooding opening gas 90x11.4 | `checks[25].message` | GM 6.76 m (fluid), max GZ 1.87 m at 25° | GM 9.17 m (fluid), max GZ 2.33 m at 28° | changed |
| sweep downflooding opening gas 90x11.4 | `checks[26].message` | GM 6.84 m (fluid), max GZ 1.87 m at 25° | GM 9.30 m (fluid), max GZ 2.33 m at 27° | changed |
| sweep downflooding opening gas 90x11.4 | `checks[3].message` | freeboard 2.78 m >= required 0.3 m | freeboard 3.40 m >= required 0.3 m | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[0].kind` | wing_ballast | peak_ballast | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[0].name` | WB1P | FP1C | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[0].side` | port | centre | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[1].capacity_m3` | 319.341818054 | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[1].capacity_t` | 319.341818054 | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[1].kind` | wing_ballast | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[1].lcg_m` | 52.696 | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[1].name` | WB1S | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[1].side` | starboard | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[1].tcg_m` | 5.24518729454 | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[1].vcg_m` | 3.01564722879 | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[2].capacity_m3` | 239.4 | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[2].capacity_t` | 239.4 | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[2].kind` | peak_ballast | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[2].lcg_m` | 83.9 | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[2].name` | FP1C | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[2].side` | centre | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[2].tcg_m` | 0 | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.ballast_tanks[2].vcg_m` | 2.5 | absent | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.conditions[0].criteria[1].name` | Area 0–40° | Area 0–34.8° | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.conditions[0].criteria[2].name` | Area 30–40° | Area 30–34.8° | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.conditions[0].downflooding_deg` | absent | 34.84653041 | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.conditions[1].criteria[1].name` | Area 0–40° | Area 0–35.1° | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.conditions[1].criteria[2].name` | Area 30–40° | Area 30–35.1° | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.conditions[1].downflooding_deg` | absent | 35.1142534465 | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.conditions[2].downflooding_deg` | absent | 50.291477078 | changed |
| sweep downflooding opening gas 90x11.4 | `loading_conditions.conditions[3].downflooding_deg` | absent | 50.6898479268 | changed |
| sweep downflooding opening gas 90x11.4 | `stability.conditions[0].criteria[1].name` | Area 0–40° | Area 0–34.8° | changed |
| sweep downflooding opening gas 90x11.4 | `stability.conditions[0].criteria[2].name` | Area 30–40° | Area 30–34.8° | changed |
| sweep downflooding opening gas 90x11.4 | `stability.conditions[0].downflooding_deg` | absent | 34.84653041 | changed |
| sweep downflooding opening gas 90x11.4 | `stability.conditions[1].criteria[1].name` | Area 0–40° | Area 0–35.1° | changed |
| sweep downflooding opening gas 90x11.4 | `stability.conditions[1].criteria[2].name` | Area 30–40° | Area 30–35.1° | changed |
| ... | 739 more changed quantities | | | |

### ticket/597-box-hold-default (2026-10-22)

Between `main 5d5ec18` and `this branch 612dd5a`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `checks[10].message` | GM 6.49 m (fluid), max GZ 1.84 m at 25° | GM 6.40 m (fluid), max GZ 1.85 m at 25° | changed |
| calibration amaggi-box-2000 | `checks[5].message` | intact GM 1.53 m >= 0.15 m at the reported cargo 1861 t, draught 3.56 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 1.70 m >= 0.15 m at the reported cargo 1861 t, draught 3.56 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration amaggi-box-2000 | `checks[7].message` | GM 1.53 m (fluid), max GZ 0.26 m at 13° — fails: Area 30–40° 0.002 < 0.03, GZ at ≥ 30° 0.091 < 0.2, Angle of max GZ 13.000 < 25.0 | GM 1.70 m (fluid), max GZ 0.31 m at 15° — fails: Area 30–40° 0.019 < 0.03, GZ at ≥ 30° 0.177 < 0.2, Angle of max GZ 15.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[8].message` | GM 1.53 m (fluid), max GZ 0.26 m at 13° — fails: Area 30–40° 0.002 < 0.03, GZ at ≥ 30° 0.091 < 0.2, Angle of max GZ 13.000 < 25.0 | GM 1.70 m (fluid), max GZ 0.31 m at 15° — fails: Area 30–40° 0.019 < 0.03, GZ at ≥ 30° 0.177 < 0.2, Angle of max GZ 15.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[9].message` | GM 6.49 m (fluid), max GZ 1.84 m at 25° | GM 6.40 m (fluid), max GZ 1.85 m at 25° | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[10].message` | GM 3.86 m (fluid), max GZ 1.23 m at 26° | GM 3.94 m (fluid), max GZ 1.22 m at 26° | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[2].ok` | True | False | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[3].message` | freeboard 0.04 m >= required 0.3 m | freeboard 0.00 m >= required 0.3 m | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[5].message` | intact GM 0.46 m >= 0.15 m at the reported cargo 1012 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 0.63 m >= 0.15 m at the reported cargo 1012 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[7].message` | GM 0.46 m (fluid), max GZ 0.14 m at 18° — fails: Area 0–30° 0.047 < 0.055, Area 0–40° 0.045 < 0.09, Area 30–40° -0.001 < 0.03, GZ at ≥ 30° 0.054 < 0.2, Angle of max GZ 18.000 < 25.0 | GM 0.63 m (fluid), max GZ 0.19 m at 19° — fails: Area 0–40° 0.085 < 0.09, Area 30–40° 0.015 < 0.03, GZ at ≥ 30° 0.138 < 0.2, Angle of max GZ 19.000 < 25.0 | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[8].message` | GM 0.46 m (fluid), max GZ 0.14 m at 18° — fails: Area 0–30° 0.047 < 0.055, Area 0–40° 0.045 < 0.09, Area 30–40° -0.001 < 0.03, GZ at ≥ 30° 0.054 < 0.2, Angle of max GZ 18.000 < 25.0 | GM 0.63 m (fluid), max GZ 0.19 m at 19° — fails: Area 0–40° 0.085 < 0.09, Area 30–40° 0.015 < 0.03, GZ at ≥ 30° 0.138 < 0.2, Angle of max GZ 19.000 < 25.0 | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[9].message` | GM 3.86 m (fluid), max GZ 1.23 m at 26° | GM 3.94 m (fluid), max GZ 1.22 m at 26° | changed |
| calibration canal-box-200x25x12-pb2230 | `loading_conditions.conditions[0].criteria[0].ok` | False | True | changed |
| calibration canal-box-200x25x12-pb2230 | `loading_conditions.conditions[1].criteria[0].ok` | False | True | changed |
| calibration canal-box-200x25x12-pb2230 | `stability.conditions[0].criteria[0].ok` | False | True | changed |
| calibration canal-box-200x25x12-pb2230 | `stability.conditions[1].criteria[0].ok` | False | True | changed |
| calibration canal-box-200x35x12-cby222 | `checks[5].message` | intact GM 2.22 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.39 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x12-cby222 | `checks[7].message` | GM 2.22 m (fluid), max GZ 0.53 m at 19° — fails: Angle of max GZ 19.000 < 25.0 | GM 2.39 m (fluid), max GZ 0.58 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| calibration canal-box-200x35x12-cby222 | `checks[8].message` | GM 2.22 m (fluid), max GZ 0.53 m at 19° — fails: Angle of max GZ 19.000 < 25.0 | GM 2.39 m (fluid), max GZ 0.58 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| calibration canal-box-200x35x12-imt201 | `checks[5].message` | intact GM 2.22 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.39 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x12-imt201 | `checks[7].message` | GM 2.22 m (fluid), max GZ 0.53 m at 19° — fails: Angle of max GZ 19.000 < 25.0 | GM 2.39 m (fluid), max GZ 0.58 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| calibration canal-box-200x35x12-imt201 | `checks[8].message` | GM 2.22 m (fluid), max GZ 0.53 m at 19° — fails: Angle of max GZ 19.000 < 25.0 | GM 2.39 m (fluid), max GZ 0.58 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| calibration canal-box-200x35x12-imt205 | `checks[5].message` | intact GM 2.22 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.39 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x12-imt205 | `checks[7].message` | GM 2.22 m (fluid), max GZ 0.53 m at 19° — fails: Angle of max GZ 19.000 < 25.0 | GM 2.39 m (fluid), max GZ 0.58 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| calibration canal-box-200x35x12-imt205 | `checks[8].message` | GM 2.22 m (fluid), max GZ 0.53 m at 19° — fails: Angle of max GZ 19.000 < 25.0 | GM 2.39 m (fluid), max GZ 0.58 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| calibration canal-box-200x35x12-pb2012 | `checks[5].message` | intact GM 2.22 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.39 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x12-pb2012 | `checks[7].message` | GM 2.22 m (fluid), max GZ 0.53 m at 19° — fails: Angle of max GZ 19.000 < 25.0 | GM 2.39 m (fluid), max GZ 0.58 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| calibration canal-box-200x35x12-pb2012 | `checks[8].message` | GM 2.22 m (fluid), max GZ 0.53 m at 19° — fails: Angle of max GZ 19.000 < 25.0 | GM 2.39 m (fluid), max GZ 0.58 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| calibration canal-box-200x35x12-rci250 | `checks[5].message` | intact GM 2.22 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.39 m >= 0.15 m at the reported cargo 1417 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x12-rci250 | `checks[7].message` | GM 2.22 m (fluid), max GZ 0.53 m at 19° — fails: Angle of max GZ 19.000 < 25.0 | GM 2.39 m (fluid), max GZ 0.58 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| calibration canal-box-200x35x12-rci250 | `checks[8].message` | GM 2.22 m (fluid), max GZ 0.53 m at 19° — fails: Angle of max GZ 19.000 < 25.0 | GM 2.39 m (fluid), max GZ 0.58 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| calibration canal-box-200x35x13-cby252 | `checks[10].message` | GM 6.58 m (fluid), max GZ 1.90 m at 26° | GM 6.79 m (fluid), max GZ 1.89 m at 25° | changed |
| calibration canal-box-200x35x13-cby252 | `checks[5].message` | intact GM 2.09 m >= 0.15 m at the reported cargo 1381 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.25 m >= 0.15 m at the reported cargo 1381 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x13-cby252 | `checks[7].message` | GM 2.08 m (fluid), max GZ 0.67 m at 25° | GM 2.25 m (fluid), max GZ 0.74 m at 27° | changed |
| calibration canal-box-200x35x13-cby252 | `checks[8].message` | GM 2.08 m (fluid), max GZ 0.67 m at 25° | GM 2.25 m (fluid), max GZ 0.74 m at 27° | changed |
| calibration canal-box-200x35x13-cby252 | `checks[9].message` | GM 6.58 m (fluid), max GZ 1.90 m at 26° | GM 6.79 m (fluid), max GZ 1.89 m at 25° | changed |
| calibration canal-box-200x35x13-cby400 | `checks[10].message` | GM 6.58 m (fluid), max GZ 1.90 m at 26° | GM 6.79 m (fluid), max GZ 1.89 m at 25° | changed |
| calibration canal-box-200x35x13-cby400 | `checks[5].message` | intact GM 2.09 m >= 0.15 m at the reported cargo 1381 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.25 m >= 0.15 m at the reported cargo 1381 t, draught 2.74 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x13-cby400 | `checks[7].message` | GM 2.08 m (fluid), max GZ 0.67 m at 25° | GM 2.25 m (fluid), max GZ 0.74 m at 27° | changed |
| calibration canal-box-200x35x13-cby400 | `checks[8].message` | GM 2.08 m (fluid), max GZ 0.67 m at 25° | GM 2.25 m (fluid), max GZ 0.74 m at 27° | changed |
| ... | 70154 more changed quantities | | | |

### ticket/631-consumables-inside (2026-10-23)

Between `main 584d862` and `this branch e651eb1e`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 1 (88x16.3) | `checks[16].message` | GM 4.82 m (fluid), max GZ 1.30 m at 25° | GM 4.81 m (fluid), max GZ 1.30 m at 25° | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[17].message` | GM 4.83 m (fluid), max GZ 1.29 m at 25° | GM 4.81 m (fluid), max GZ 1.28 m at 25° | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[18].message` | GM 15.90 m (fluid), max GZ 4.19 m at 31° | GM 15.85 m (fluid), max GZ 4.16 m at 31° | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[19].message` | GM 16.03 m (fluid), max GZ 4.18 m at 30° | GM 15.99 m (fluid), max GZ 4.16 m at 30° | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[16].message` | GM 3.79 m (fluid), max GZ 0.83 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 3.78 m (fluid), max GZ 0.83 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[17].message` | GM 3.79 m (fluid), max GZ 0.83 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 3.78 m (fluid), max GZ 0.83 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[18].message` | GM 16.43 m (fluid), max GZ 4.14 m at 30° | GM 16.40 m (fluid), max GZ 4.13 m at 29° | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[19].message` | GM 16.56 m (fluid), max GZ 4.14 m at 29° | GM 16.53 m (fluid), max GZ 4.12 m at 29° | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[16].message` | GM 4.48 m (fluid), max GZ 0.93 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 4.46 m (fluid), max GZ 0.92 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[17].message` | GM 4.48 m (fluid), max GZ 0.93 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 4.46 m (fluid), max GZ 0.92 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[18].message` | GM 18.96 m (fluid), max GZ 4.52 m at 29° | GM 18.91 m (fluid), max GZ 4.50 m at 29° | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[19].message` | GM 19.11 m (fluid), max GZ 4.52 m at 29° | GM 19.06 m (fluid), max GZ 4.50 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 6.09 m (fluid), max GZ 2.57 m at 29° | GM 6.08 m (fluid), max GZ 2.56 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[24].message` | GM 6.10 m (fluid), max GZ 2.56 m at 29° | GM 6.09 m (fluid), max GZ 2.56 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 12.70 m (fluid), max GZ 3.49 m at 28° | GM 12.69 m (fluid), max GZ 3.48 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 12.79 m (fluid), max GZ 3.48 m at 28° | GM 12.78 m (fluid), max GZ 3.48 m at 27° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[26].message` | GM 10.44 m (fluid), max GZ 2.92 m at 25° | GM 10.43 m (fluid), max GZ 2.92 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[27].message` | GM 10.49 m (fluid), max GZ 2.91 m at 25° | GM 10.48 m (fluid), max GZ 2.91 m at 25° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[23].message` | GM 5.78 m (fluid), max GZ 2.30 m at 27° | GM 5.77 m (fluid), max GZ 2.30 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[24].message` | GM 5.79 m (fluid), max GZ 2.30 m at 27° | GM 5.78 m (fluid), max GZ 2.30 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[25].message` | GM 13.58 m (fluid), max GZ 3.66 m at 27° | GM 13.57 m (fluid), max GZ 3.65 m at 27° | changed |
| sweep box self-propelled 60x10 | `checks[16].message` | GM 2.37 m (fluid), max GZ 0.68 m at 28° | GM 2.35 m (fluid), max GZ 0.67 m at 28° | changed |
| sweep box self-propelled 60x10 | `checks[17].message` | GM 2.39 m (fluid), max GZ 0.65 m at 27° | GM 2.37 m (fluid), max GZ 0.64 m at 27° | changed |
| sweep box self-propelled 60x10 | `checks[18].message` | GM 5.92 m (fluid), max GZ 1.78 m at 25° | GM 5.87 m (fluid), max GZ 1.76 m at 25° | changed |
| sweep box self-propelled 60x10 | `checks[19].message` | GM 5.95 m (fluid), max GZ 1.77 m at 25° | GM 5.86 m (fluid), max GZ 1.75 m at 25° | changed |
| sweep box self-propelled 90x14 | `checks[19].message` | GM 18.47 m (fluid), max GZ 3.84 m at 26° | GM 18.46 m (fluid), max GZ 3.84 m at 26° | changed |
| sweep crude coastal service 90x14 | `checks[19].message` | GM 5.47 m (fluid), max GZ 1.78 m at 26° | GM 5.47 m (fluid), max GZ 1.77 m at 26° | changed |
| sweep crude self-propelled 60x10 | `checks[15].message` | GM 3.62 m (fluid), max GZ 1.53 m at 33° | GM 3.60 m (fluid), max GZ 1.51 m at 33° | changed |
| sweep crude self-propelled 60x10 | `checks[16].message` | GM 3.66 m (fluid), max GZ 1.50 m at 33° | GM 3.64 m (fluid), max GZ 1.49 m at 33° | changed |
| sweep crude self-propelled 60x10 | `checks[17].message` | GM 6.85 m (fluid), max GZ 1.95 m at 25° | GM 6.80 m (fluid), max GZ 1.93 m at 25° | changed |
| sweep crude self-propelled 60x10 | `checks[18].message` | GM 5.78 m (fluid), max GZ 1.74 m at 25° | GM 5.74 m (fluid), max GZ 1.72 m at 25° | changed |
| sweep crude self-propelled 60x10 | `checks[19].message` | GM 3.69 m (fluid), max GZ 1.56 m at 33° | GM 3.67 m (fluid), max GZ 1.54 m at 33° | changed |
| sweep crude self-propelled 90x14 | `checks[15].message` | GM 5.22 m (fluid), max GZ 1.66 m at 26° | GM 5.22 m (fluid), max GZ 1.65 m at 26° | changed |
| sweep default depth dry bulk 90x14 | `checks[19].message` | GM 18.05 m (fluid), max GZ 3.80 m at 26° | GM 18.04 m (fluid), max GZ 3.79 m at 26° | changed |
| sweep default depth gas 90x14 | `checks[25].message` | GM 7.02 m (fluid), max GZ 2.14 m at 28° | GM 7.01 m (fluid), max GZ 2.14 m at 28° | changed |
| sweep default depth liquid 90x14 | `checks[15].message` | GM 6.30 m (fluid), max GZ 1.98 m at 27° | GM 6.29 m (fluid), max GZ 1.97 m at 27° | changed |
| sweep default depth liquid 90x14 | `checks[17].message` | GM 18.03 m (fluid), max GZ 3.86 m at 27° | GM 18.02 m (fluid), max GZ 3.85 m at 27° | changed |
| sweep default depth liquid 90x14 | `checks[18].message` | GM 18.37 m (fluid), max GZ 3.86 m at 26° | GM 18.35 m (fluid), max GZ 3.85 m at 26° | changed |
| sweep default depth liquid 90x14 | `checks[19].message` | GM 5.82 m (fluid), max GZ 1.79 m at 25° | GM 5.81 m (fluid), max GZ 1.79 m at 25° | changed |
| sweep diesel coastal service 90x14 | `checks[18].message` | GM 17.12 m (fluid), max GZ 3.75 m at 26° | GM 17.11 m (fluid), max GZ 3.75 m at 26° | changed |
| ... | 90828 more changed quantities | | | |

### ticket/649-service-margins (2026-10-23)

Between `main bd497d9` and `this branch 7ab01434`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `formation.notes[2]` | absent | Service margins, shown and not used to size the tug: the still-water power in deep water at the design speed, 397 kW, x the sea margin 1.15 x the engine margin 1/0.90 (MAN B&W, Basic Principles of Ship Propulsion, p. 27 and Fig. 17) = 507 kW, for an installed power of 476 kW. | changed |
| calibration amaggi-box-2000 | `formation.service_margins.engine_margin` | absent | 1.11111111111 | changed |
| calibration amaggi-box-2000 | `formation.service_margins.environment` | absent | Deep water | changed |
| calibration amaggi-box-2000 | `formation.service_margins.power_with_margins_kw` | absent | 506.790640598 | changed |
| calibration amaggi-box-2000 | `formation.service_margins.sea_margin` | absent | 1.15 | changed |
| calibration amaggi-box-2000 | `formation.service_margins.still_water_power_kw` | absent | 396.618762207 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.notes[2]` | absent | Service margins, shown and not used to size the tug: the still-water power in deep water at the design speed, 266 kW, x the sea margin 1.15 x the engine margin 1/0.90 (MAN B&W, Basic Principles of Ship Propulsion, p. 27 and Fig. 17) = 340 kW, for an installed power of 319 kW. | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.service_margins.engine_margin` | absent | 1.11111111111 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.service_margins.environment` | absent | Deep water | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.service_margins.power_with_margins_kw` | absent | 340.09577544 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.service_margins.sea_margin` | absent | 1.15 | changed |
| calibration canal-box-200x25x12-pb2230 | `formation.service_margins.still_water_power_kw` | absent | 266.161911214 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.notes[2]` | absent | Service margins, shown and not used to size the tug: the still-water power in deep water at the design speed, 349 kW, x the sea margin 1.15 x the engine margin 1/0.90 (MAN B&W, Basic Principles of Ship Propulsion, p. 27 and Fig. 17) = 446 kW, for an installed power of 419 kW. | changed |
| calibration canal-box-200x35x12-cby222 | `formation.service_margins.engine_margin` | absent | 1.11111111111 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.service_margins.environment` | absent | Deep water | changed |
| calibration canal-box-200x35x12-cby222 | `formation.service_margins.power_with_margins_kw` | absent | 445.812977657 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.service_margins.sea_margin` | absent | 1.15 | changed |
| calibration canal-box-200x35x12-cby222 | `formation.service_margins.still_water_power_kw` | absent | 348.897112949 | changed |
| calibration canal-box-200x35x12-imt201 | `formation.notes[2]` | absent | Service margins, shown and not used to size the tug: the still-water power in deep water at the design speed, 349 kW, x the sea margin 1.15 x the engine margin 1/0.90 (MAN B&W, Basic Principles of Ship Propulsion, p. 27 and Fig. 17) = 446 kW, for an installed power of 419 kW. | changed |
| calibration canal-box-200x35x12-imt201 | `formation.service_margins.engine_margin` | absent | 1.11111111111 | changed |
| calibration canal-box-200x35x12-imt201 | `formation.service_margins.environment` | absent | Deep water | changed |
| calibration canal-box-200x35x12-imt201 | `formation.service_margins.power_with_margins_kw` | absent | 445.812977657 | changed |
| calibration canal-box-200x35x12-imt201 | `formation.service_margins.sea_margin` | absent | 1.15 | changed |
| calibration canal-box-200x35x12-imt201 | `formation.service_margins.still_water_power_kw` | absent | 348.897112949 | changed |
| calibration canal-box-200x35x12-imt205 | `formation.notes[2]` | absent | Service margins, shown and not used to size the tug: the still-water power in deep water at the design speed, 349 kW, x the sea margin 1.15 x the engine margin 1/0.90 (MAN B&W, Basic Principles of Ship Propulsion, p. 27 and Fig. 17) = 446 kW, for an installed power of 419 kW. | changed |
| calibration canal-box-200x35x12-imt205 | `formation.service_margins.engine_margin` | absent | 1.11111111111 | changed |
| calibration canal-box-200x35x12-imt205 | `formation.service_margins.environment` | absent | Deep water | changed |
| calibration canal-box-200x35x12-imt205 | `formation.service_margins.power_with_margins_kw` | absent | 445.812977657 | changed |
| calibration canal-box-200x35x12-imt205 | `formation.service_margins.sea_margin` | absent | 1.15 | changed |
| calibration canal-box-200x35x12-imt205 | `formation.service_margins.still_water_power_kw` | absent | 348.897112949 | changed |
| calibration canal-box-200x35x12-pb2012 | `formation.notes[2]` | absent | Service margins, shown and not used to size the tug: the still-water power in deep water at the design speed, 349 kW, x the sea margin 1.15 x the engine margin 1/0.90 (MAN B&W, Basic Principles of Ship Propulsion, p. 27 and Fig. 17) = 446 kW, for an installed power of 419 kW. | changed |
| calibration canal-box-200x35x12-pb2012 | `formation.service_margins.engine_margin` | absent | 1.11111111111 | changed |
| calibration canal-box-200x35x12-pb2012 | `formation.service_margins.environment` | absent | Deep water | changed |
| calibration canal-box-200x35x12-pb2012 | `formation.service_margins.power_with_margins_kw` | absent | 445.812977657 | changed |
| calibration canal-box-200x35x12-pb2012 | `formation.service_margins.sea_margin` | absent | 1.15 | changed |
| calibration canal-box-200x35x12-pb2012 | `formation.service_margins.still_water_power_kw` | absent | 348.897112949 | changed |
| calibration canal-box-200x35x12-rci250 | `formation.notes[2]` | absent | Service margins, shown and not used to size the tug: the still-water power in deep water at the design speed, 349 kW, x the sea margin 1.15 x the engine margin 1/0.90 (MAN B&W, Basic Principles of Ship Propulsion, p. 27 and Fig. 17) = 446 kW, for an installed power of 419 kW. | changed |
| calibration canal-box-200x35x12-rci250 | `formation.service_margins.engine_margin` | absent | 1.11111111111 | changed |
| calibration canal-box-200x35x12-rci250 | `formation.service_margins.environment` | absent | Deep water | changed |
| calibration canal-box-200x35x12-rci250 | `formation.service_margins.power_with_margins_kw` | absent | 445.812977657 | changed |
| ... | 566 more changed quantities | | | |

### ticket/661-bow-rake-cap (2026-10-30)

Between `main 6f8c7e7` and `this branch a4943a6d`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration meb-dcb23-ptich | `checks[10].message` | GM 11.77 m (fluid), max GZ 4.28 m at 40° | GM 12.02 m (fluid), max GZ 4.28 m at 40° | changed |
| calibration meb-dcb23-ptich | `checks[11].message` | GM 19.19 m (fluid), max GZ 3.93 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | GM 20.24 m (fluid), max GZ 3.96 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| calibration meb-dcb23-ptich | `checks[4].message` | cargo zone 83.18 m = LOA 100.0 - bow void 13.30 m - stern void 3.50 m | cargo zone 85.98 m = LOA 100.0 - bow void 10.50 m - stern void 3.50 m | changed |
| calibration meb-dcb23-ptich | `checks[5].message` | intact GM 2.67 m >= 0.15 m at the reported cargo 6167 t, draught 5.00 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.61 m >= 0.15 m at the reported cargo 6327 t, draught 5.00 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration meb-dcb23-ptich | `checks[7].message` | GM 2.66 m (fluid), max GZ 1.44 m at 35° | GM 2.60 m (fluid), max GZ 1.41 m at 35° | changed |
| calibration meb-dcb23-ptich | `checks[8].message` | GM 2.66 m (fluid), max GZ 1.44 m at 35° | GM 2.60 m (fluid), max GZ 1.41 m at 35° | changed |
| calibration meb-dcb23-ptich | `checks[9].message` | GM 11.77 m (fluid), max GZ 4.28 m at 40° | GM 12.02 m (fluid), max GZ 4.28 m at 40° | changed |
| calibration meb-dcb23-ptich | `formation.notes[3]` | The tug's view over the barges needs 9.02 m of wheelhouse lift; the tug gives 6.00 m. The Blind Distance light is 1800.4 m, more than 250 m (ES-TRIN 7.02(2)). | The tug's view over the barges needs 9.06 m of wheelhouse lift; the tug gives 6.00 m. The Blind Distance light is 1918.8 m, more than 250 m (ES-TRIN 7.02(2)). | changed |
| sweep default depth gas 90x14 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.95 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.05 m of 6.00 m | changed |
| sweep default depth gas 90x14 | `checks[21].message` | tank length 24.74 m / inner diameter 9.24 m = 2.68 <= 7.0 | tank length 25.90 m / inner diameter 9.23 m = 2.81 <= 7.0 | changed |
| sweep default depth gas 90x14 | `checks[23].message` | GM 3.43 m (fluid), max GZ 1.93 m at 39° | GM 3.39 m (fluid), max GZ 1.89 m at 39° | changed |
| sweep default depth gas 90x14 | `checks[24].message` | GM 3.44 m (fluid), max GZ 1.91 m at 39° | GM 3.40 m (fluid), max GZ 1.88 m at 39° | changed |
| sweep default depth gas 90x14 | `checks[25].message` | GM 7.80 m (fluid), max GZ 2.35 m at 26° | GM 7.96 m (fluid), max GZ 2.36 m at 26° | changed |
| sweep default depth gas 90x14 | `checks[26].message` | GM 7.86 m (fluid), max GZ 2.35 m at 26° | GM 8.03 m (fluid), max GZ 2.35 m at 25° | changed |
| sweep default depth gas 90x14 | `checks[29].message` | boil-off 169 kg/h > gas use 86 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | boil-off 176 kg/h > gas use 86 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | changed |
| sweep default depth gas 90x14 | `checks[4].message` | cargo zone 51.49 m = LOA 90.0 - bow void 12.52 m - stern void 25.99 m | cargo zone 53.81 m = LOA 90.0 - bow void 10.20 m - stern void 25.99 m | changed |
| sweep default depth gas 90x14 | `warnings[2]` | The lightship uses 970.2 t of hull steel (top-down); the cost prices 777.7 t (bottom-up). They differ by 192.5 t (24.7 %), more than the 20 % limit (an Estimate). The cost keeps the bottom-up mass. | The lightship uses 970.2 t of hull steel (top-down); the cost prices 778.6 t (bottom-up). They differ by 191.6 t (24.6 %), more than the 20 % limit (an Estimate). The cost keeps the bottom-up mass. | changed |
| sweep gas wide hull IGC_2G 110x24 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.91 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.93 m of 6.00 m | changed |
| sweep gas wide hull IGC_2G 110x24 | `checks[21].message` | tank length 37.65 m / inner diameter 6.34 m = 5.94 <= 7.0 | tank length 37.85 m / inner diameter 6.34 m = 5.97 <= 7.0 | changed |
| sweep gas wide hull IGC_2G 110x24 | `checks[23].message` | GM 18.68 m (fluid), max GZ 5.66 m at 27° | GM 18.67 m (fluid), max GZ 5.65 m at 27° | changed |
| sweep gas wide hull IGC_2G 110x24 | `checks[24].message` | GM 18.73 m (fluid), max GZ 5.66 m at 27° | GM 18.72 m (fluid), max GZ 5.65 m at 27° | changed |
| sweep gas wide hull IGC_2G 110x24 | `checks[25].message` | GM 27.48 m (fluid), max GZ 6.96 m at 31° | GM 27.51 m (fluid), max GZ 6.96 m at 31° | changed |
| sweep gas wide hull IGC_2G 110x24 | `checks[26].message` | GM 27.60 m (fluid), max GZ 6.96 m at 31° | GM 27.63 m (fluid), max GZ 6.96 m at 31° | changed |
| sweep gas wide hull IGC_2G 110x24 | `checks[29].message` | boil-off 539 kg/h > gas use 175 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | boil-off 542 kg/h > gas use 176 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | changed |
| sweep gas wide hull IGC_2G 110x24 | `checks[4].message` | cargo zone 77.31 m = LOA 110.0 - bow void 10.60 m - stern void 22.09 m | cargo zone 77.71 m = LOA 110.0 - bow void 10.20 m - stern void 22.09 m | changed |
| sweep gas wide hull IGC_2G_EXACT 110x24 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.91 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.93 m of 6.00 m | changed |
| sweep gas wide hull IGC_2G_EXACT 110x24 | `checks[21].message` | tank length 37.65 m / inner diameter 6.34 m = 5.94 <= 7.0 | tank length 37.85 m / inner diameter 6.34 m = 5.97 <= 7.0 | changed |
| sweep gas wide hull IGC_2G_EXACT 110x24 | `checks[23].message` | GM 18.68 m (fluid), max GZ 5.66 m at 27° | GM 18.67 m (fluid), max GZ 5.65 m at 27° | changed |
| sweep gas wide hull IGC_2G_EXACT 110x24 | `checks[24].message` | GM 18.73 m (fluid), max GZ 5.66 m at 27° | GM 18.72 m (fluid), max GZ 5.65 m at 27° | changed |
| sweep gas wide hull IGC_2G_EXACT 110x24 | `checks[25].message` | GM 27.48 m (fluid), max GZ 6.96 m at 31° | GM 27.51 m (fluid), max GZ 6.96 m at 31° | changed |
| sweep gas wide hull IGC_2G_EXACT 110x24 | `checks[26].message` | GM 27.60 m (fluid), max GZ 6.96 m at 31° | GM 27.63 m (fluid), max GZ 6.96 m at 31° | changed |
| sweep gas wide hull IGC_2G_EXACT 110x24 | `checks[29].message` | boil-off 539 kg/h > gas use 175 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | boil-off 542 kg/h > gas use 176 kg/h at the service speed: the excess needs reliquefaction, pressure accumulation or thermal oxidation, as venting is not acceptable (IGC Code 7.1.1, 7.1.3) | changed |
| sweep gas wide hull IGC_2G_EXACT 110x24 | `checks[4].message` | cargo zone 77.31 m = LOA 110.0 - bow void 10.60 m - stern void 22.09 m | cargo zone 77.71 m = LOA 110.0 - bow void 10.20 m - stern void 22.09 m | changed |
| sweep hull shipd bulbs 80 m | `checks[4].message` | cargo zone 63.15 m = LOA 80.0 - bow void 13.35 m - stern void 3.50 m | cargo zone 66.00 m = LOA 80.0 - bow void 10.50 m - stern void 3.50 m | changed |
| sweep optional bow_rake_max_length_m | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.44 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.53 m of 6.00 m | changed |
| sweep optional bow_rake_max_length_m | `checks[14].message` | intact GM 4.08 m >= 0.15 m at the reported cargo 2512 t, draught 3.39 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 4.01 m >= 0.15 m at the reported cargo 2570 t, draught 3.41 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep optional bow_rake_max_length_m | `checks[16].message` | GM 4.08 m (fluid), max GZ 0.79 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | GM 4.01 m (fluid), max GZ 0.73 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| sweep optional bow_rake_max_length_m | `checks[17].message` | GM 4.09 m (fluid), max GZ 0.78 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | GM 4.02 m (fluid), max GZ 0.73 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| sweep optional bow_rake_max_length_m | `checks[18].message` | GM 13.40 m (fluid), max GZ 3.63 m at 29° | GM 13.34 m (fluid), max GZ 3.63 m at 29° | changed |
| sweep optional bow_rake_max_length_m | `checks[19].message` | GM 13.56 m (fluid), max GZ 3.63 m at 29° | GM 13.49 m (fluid), max GZ 3.63 m at 29° | changed |
| ... | 4752 more changed quantities | | | |

### ticket/675-gas-arrangement-inputs (2026-10-30)

Between `main 913ae6d` and `this branch aade37e7`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | blind distance ahead of the bow 2806.8 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 6.00 m of 6.00 m | blind distance ahead of the bow over 250 m, light (ES-TRIN 7.02(2)): lift needed 10.03 m of 6.00 m | changed |
| sweep gas channel 60x10 | `warnings[2]` | absent | No wing ballast tank: the side space 0.47 m is not more than the wing tank gap 0.60 m. For a wing tank, set `min_side_space_m` above 0.60 m. | changed |
| sweep gas tank longer than 7 diameters IGC_2G 200x12 | `warnings[2]` | absent | No wing ballast tank: the side space 0.48 m is not more than the wing tank gap 0.60 m. For a wing tank, set `min_side_space_m` above 0.60 m. | changed |
| sweep gas wide hull IGC_2G 110x24 | `warnings[3]` | absent | No wing ballast tank: the side space 0.48 m is not more than the wing tank gap 0.60 m. For a wing tank, set `min_side_space_m` above 0.60 m. | changed |
| sweep gas wide hull IGC_2G_EXACT 110x24 | `warnings[3]` | absent | No wing ballast tank: the side space 0.48 m is not more than the wing tank gap 0.60 m. For a wing tank, set `min_side_space_m` above 0.60 m. | changed |

### ticket/680-laden-draught-cap (2026-10-30)

Between `main c0446ef` and `this branch 8b298a15`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 2 (130x16.3) | `checks[14].message` | intact GM 3.80 m >= 0.15 m at the reported cargo 5956 t, draught 4.30 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 3.81 m >= 0.15 m at the reported cargo 5941 t, draught 4.29 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[16].message` | GM 3.78 m (fluid), max GZ 0.83 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 3.79 m (fluid), max GZ 0.84 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[17].message` | GM 3.78 m (fluid), max GZ 0.83 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 3.79 m (fluid), max GZ 0.83 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[14].message` | intact GM 4.49 m >= 0.15 m at the reported cargo 6333 t, draught 4.30 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 4.49 m >= 0.15 m at the reported cargo 6323 t, draught 4.30 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[16].message` | GM 4.46 m (fluid), max GZ 0.92 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 4.47 m (fluid), max GZ 0.93 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[17].message` | GM 4.46 m (fluid), max GZ 0.92 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | GM 4.47 m (fluid), max GZ 0.93 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep hull midship section in a channel 80x11.4 | `checks[14].message` | intact GM 3.24 m >= 0.15 m at the reported cargo 1488 t, draught 2.50 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 3.26 m >= 0.15 m at the reported cargo 1476 t, draught 2.49 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep hull midship section in a channel 80x11.4 | `checks[15].message` | Channel: service 4.0 kn <= 0.95 x Schijf limit 4.47 kn | Channel: service 4.0 kn <= 0.95 x Schijf limit 4.48 kn | changed |
| sweep hull midship section in a channel 80x11.4 | `checks[16].message` | Channel: blockage n = 0.244 must be in (0, 1) | Channel: blockage n = 0.242 must be in (0, 1) | changed |
| sweep hull midship section in a channel 80x11.4 | `checks[17].message` | dynamic UKC 0.23 m = static 0.49 m - squat 0.26 m (Barrass II) at 4.00 kn | dynamic UKC 0.24 m = static 0.50 m - squat 0.26 m (Barrass II) at 4.00 kn | changed |
| sweep hull midship section in a channel 80x11.4 | `checks[18].message` | dynamic UKC 0.23 m against a 0.15 m working margin | dynamic UKC 0.24 m against a 0.15 m working margin | changed |
| sweep hull midship section in a channel 80x11.4 | `checks[20].message` | blockage 0.244; Barrass is fitted below about 0.35 and extrapolates above it | blockage 0.242; Barrass is fitted below about 0.35 and extrapolates above it | changed |
| sweep hull midship section in a channel 80x11.4 | `checks[24].message` | GM 3.19 m (fluid), max GZ 1.05 m at 26° | GM 3.21 m (fluid), max GZ 1.07 m at 26° | changed |
| sweep hull midship section in a channel 80x11.4 | `checks[25].message` | GM 3.20 m (fluid), max GZ 1.04 m at 26° | GM 3.22 m (fluid), max GZ 1.06 m at 26° | changed |
| sweep optional vessel_class | `checks[15].message` | intact GM 2.30 m >= 0.15 m at the reported cargo 2280 t, draught 2.80 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.31 m >= 0.15 m at the reported cargo 2264 t, draught 2.79 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep optional vessel_class | `checks[17].message` | GM 2.28 m (fluid), max GZ 0.93 m at 29° | GM 2.29 m (fluid), max GZ 0.94 m at 29° | changed |
| sweep optional vessel_class | `checks[18].message` | GM 2.27 m (fluid), max GZ 0.93 m at 29° | GM 2.29 m (fluid), max GZ 0.94 m at 29° | changed |
| sweep optional vessel_scheme | `checks[15].message` | intact GM 2.58 m >= 0.15 m at the reported cargo 2422 t, draught 2.80 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 2.60 m >= 0.15 m at the reported cargo 2406 t, draught 2.79 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep optional vessel_scheme | `checks[17].message` | GM 2.55 m (fluid), max GZ 1.01 m at 29° | GM 2.57 m (fluid), max GZ 1.03 m at 29° | changed |
| sweep optional vessel_scheme | `checks[18].message` | GM 2.55 m (fluid), max GZ 1.01 m at 29° | GM 2.57 m (fluid), max GZ 1.02 m at 29° | changed |
| sweep CN-derived bulk 2 (130x16.3) | `loading_conditions.conditions[1].gz[56][1]` | 0.00755512662723 | 0.0141691054871 | +87.5 % |
| sweep CN-derived bulk 2 (130x16.3) | `stability.conditions[1].gz[56][1]` | 0.00755512662723 | 0.0141691054871 | +87.5 % |
| sweep CN-derived bulk 2 (130x16.3) | `loading_conditions.conditions[0].gz[56][1]` | 0.0139170081043 | 0.0205422516975 | +47.6 % |
| sweep CN-derived bulk 2 (130x16.3) | `stability.conditions[0].gz[56][1]` | 0.0139170081043 | 0.0205422516975 | +47.6 % |
| sweep CN-derived bulk 3 (130x17.2) | `loading_conditions.conditions[1].gz[58][1]` | 0.00990580070599 | 0.0143666646264 | +45 % |
| sweep CN-derived bulk 3 (130x17.2) | `stability.conditions[1].gz[58][1]` | 0.00990580070599 | 0.0143666646264 | +45 % |
| sweep CN-derived bulk 2 (130x16.3) | `loading_conditions.conditions[0].gz[57][1]` | -0.020605547047 | -0.0141157465983 | +31.5 % |
| sweep CN-derived bulk 2 (130x16.3) | `stability.conditions[0].gz[57][1]` | -0.020605547047 | -0.0141157465983 | +31.5 % |
| sweep CN-derived bulk 3 (130x17.2) | `loading_conditions.conditions[0].gz[58][1]` | 0.016312250089 | 0.0207781605855 | +27.4 % |
| sweep CN-derived bulk 3 (130x17.2) | `stability.conditions[0].gz[58][1]` | 0.016312250089 | 0.0207781605855 | +27.4 % |
| sweep CN-derived bulk 2 (130x16.3) | `loading_conditions.conditions[1].gz[57][1]` | -0.0270454921323 | -0.0205671812516 | +24 % |
| sweep CN-derived bulk 2 (130x16.3) | `stability.conditions[1].gz[57][1]` | -0.0270454921323 | -0.0205671812516 | +24 % |
| sweep CN-derived bulk 3 (130x17.2) | `loading_conditions.conditions[0].gz[59][1]` | -0.0190954299044 | -0.014732810639 | +22.8 % |
| sweep CN-derived bulk 3 (130x17.2) | `stability.conditions[0].gz[59][1]` | -0.0190954299044 | -0.014732810639 | +22.8 % |
| sweep CN-derived bulk 3 (130x17.2) | `loading_conditions.conditions[1].gz[59][1]` | -0.0255659216254 | -0.0212085872571 | +17 % |
| sweep CN-derived bulk 3 (130x17.2) | `stability.conditions[1].gz[59][1]` | -0.0255659216254 | -0.0212085872571 | +17 % |
| sweep CN-derived bulk 2 (130x16.3) | `loading_conditions.conditions[1].gz[55][1]` | 0.0419894983221 | 0.0487360280749 | +16.1 % |
| sweep CN-derived bulk 2 (130x16.3) | `stability.conditions[1].gz[55][1]` | 0.0419894983221 | 0.0487360280749 | +16.1 % |
| sweep CN-derived bulk 2 (130x16.3) | `loading_conditions.conditions[0].gz[55][1]` | 0.0482703905943 | 0.0550279475037 | +14 % |
| sweep CN-derived bulk 2 (130x16.3) | `stability.conditions[0].gz[55][1]` | 0.0482703905943 | 0.0550279475037 | +14 % |
| ... | 1931 more changed quantities | | | |

### ticket/687-tank-spaces-results (2026-10-30)

Between `main 6f8c7e7` and `this branch d0c40c25`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `spaces[0].kind` | absent | cargo_tank | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[0].lcg_m` | absent | 35.739 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[0].name` | absent | CT1P | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[0].side` | absent | port | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[0].tcg_m` | absent | -3.925 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[0].vcg_m` | absent | 4.51166666667 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[0].volume_m3` | absent | 948.581622 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[1].kind` | absent | cargo_tank | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[1].lcg_m` | absent | 35.739 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[1].name` | absent | CT1S | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[1].side` | absent | starboard | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[1].tcg_m` | absent | 3.925 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[1].vcg_m` | absent | 4.51166666667 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[1].volume_m3` | absent | 948.581622 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[2].kind` | absent | cargo_tank | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[2].lcg_m` | absent | 65.033 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[2].name` | absent | CT2P | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[2].side` | absent | port | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[2].tcg_m` | absent | -3.925 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[2].vcg_m` | absent | 4.51166666667 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[2].volume_m3` | absent | 948.581622 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[3].kind` | absent | cargo_tank | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[3].lcg_m` | absent | 65.033 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[3].name` | absent | CT2S | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[3].side` | absent | starboard | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[3].tcg_m` | absent | 3.925 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[3].vcg_m` | absent | 4.51166666667 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `spaces[3].volume_m3` | absent | 948.581622 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `spaces[0].kind` | absent | cargo_tank | changed |
| sweep CN-derived liquid 2 (130x16.3) | `spaces[0].lcg_m` | absent | 46.239 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `spaces[0].name` | absent | CT1C | changed |
| sweep CN-derived liquid 2 (130x16.3) | `spaces[0].side` | absent | centre | changed |
| sweep CN-derived liquid 2 (130x16.3) | `spaces[0].tcg_m` | absent | 0 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `spaces[0].vcg_m` | absent | 6.15261830238 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `spaces[0].volume_m3` | absent | 3698.64119127 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `spaces[1].kind` | absent | cargo_tank | changed |
| sweep CN-derived liquid 2 (130x16.3) | `spaces[1].lcg_m` | absent | 96.533 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `spaces[1].name` | absent | CT2C | changed |
| sweep CN-derived liquid 2 (130x16.3) | `spaces[1].side` | absent | centre | changed |
| sweep CN-derived liquid 2 (130x16.3) | `spaces[1].tcg_m` | absent | 0 | changed |
| ... | 1626 more changed quantities | | | |

### ticket/702-stern-block-propulsor-count (2026-10-30)

Between `main 2e0eafc` and `this branch a7b10c12`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 16.30 m beam | 2 x 1.35 m thrusters need 4.50 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 16.30 m beam | 2 of 2 requested thrusters fit; 2 would need 4.50 m of 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[6].message` | 3 x 2.60 m thrusters need 10.20 m across a 16.30 m beam | 2 x 1.55 m thrusters need 4.91 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[7].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 16.30 m beam | 2 of 2 requested thrusters fit; 2 would need 4.91 m of 16.30 m beam | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 17.20 m beam | 2 x 1.55 m thrusters need 4.91 m across a 17.20 m beam | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 17.20 m beam | 2 of 2 requested thrusters fit; 2 would need 4.91 m of 17.20 m beam | changed |
| sweep default depth gas 90x14 | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 14.00 m beam | 2 x 1.62 m thrusters need 5.04 m across a 14.00 m beam | changed |
| sweep default depth gas 90x14 | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 14.00 m beam | 2 of 2 requested thrusters fit; 2 would need 5.04 m of 14.00 m beam | changed |
| sweep downflooding opening gas 90x11.4 | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 11.40 m beam | 2 x 1.55 m thrusters need 4.91 m across a 11.40 m beam | changed |
| sweep downflooding opening gas 90x11.4 | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 11.40 m beam | 2 of 2 requested thrusters fit; 2 would need 4.91 m of 11.40 m beam | changed |
| sweep gas IGC_2G 60x10 | `checks[5].message` | 2 x 2.60 m thrusters need 7.00 m across a 10.00 m beam | 2 x 1.22 m thrusters need 4.23 m across a 10.00 m beam | changed |
| sweep gas IGC_2G 60x10 | `checks[6].message` | 2 of 3 requested thrusters fit; 3 would need 10.20 m of 10.00 m beam | 2 of 2 requested thrusters fit; 2 would need 4.23 m of 10.00 m beam | changed |
| sweep gas IGC_2G 60x10 | `checks[6].ok` | False | True | changed |
| sweep gas IGC_2G 90x14 | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 14.00 m beam | 2 x 1.35 m thrusters need 4.50 m across a 14.00 m beam | changed |
| sweep gas IGC_2G 90x14 | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 14.00 m beam | 2 of 2 requested thrusters fit; 2 would need 4.50 m of 14.00 m beam | changed |
| sweep gas IGC_2G_EXACT 60x10 | `checks[5].message` | 2 x 2.60 m thrusters need 7.00 m across a 10.00 m beam | 2 x 1.22 m thrusters need 4.23 m across a 10.00 m beam | changed |
| sweep gas IGC_2G_EXACT 60x10 | `checks[6].message` | 2 of 3 requested thrusters fit; 3 would need 10.20 m of 10.00 m beam | 2 of 2 requested thrusters fit; 2 would need 4.23 m of 10.00 m beam | changed |
| sweep gas IGC_2G_EXACT 60x10 | `checks[6].ok` | False | True | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 14.00 m beam | 2 x 1.35 m thrusters need 4.50 m across a 14.00 m beam | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 14.00 m beam | 2 of 2 requested thrusters fit; 2 would need 4.50 m of 14.00 m beam | changed |
| sweep gas cargo LNG | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 14.00 m beam | 2 x 1.22 m thrusters need 4.23 m across a 14.00 m beam | changed |
| sweep gas cargo LNG | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 14.00 m beam | 2 of 2 requested thrusters fit; 2 would need 4.23 m of 14.00 m beam | changed |
| sweep gas cargo LNG_ethane | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 14.00 m beam | 2 x 1.22 m thrusters need 4.23 m across a 14.00 m beam | changed |
| sweep gas cargo LNG_ethane | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 14.00 m beam | 2 of 2 requested thrusters fit; 2 would need 4.23 m of 14.00 m beam | changed |
| sweep gas cargo LPG_butane | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 14.00 m beam | 2 x 1.28 m thrusters need 4.37 m across a 14.00 m beam | changed |
| sweep gas cargo LPG_butane | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 14.00 m beam | 2 of 2 requested thrusters fit; 2 would need 4.37 m of 14.00 m beam | changed |
| sweep gas cargo LPG_mix | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 14.00 m beam | 2 x 1.28 m thrusters need 4.37 m across a 14.00 m beam | changed |
| sweep gas cargo LPG_mix | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 14.00 m beam | 2 of 2 requested thrusters fit; 2 would need 4.37 m of 14.00 m beam | changed |
| sweep gas cargo LPG_propane | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 14.00 m beam | 2 x 1.28 m thrusters need 4.37 m across a 14.00 m beam | changed |
| sweep gas cargo LPG_propane | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 14.00 m beam | 2 of 2 requested thrusters fit; 2 would need 4.37 m of 14.00 m beam | changed |
| sweep gas carriage LPG_butane fully_pressurised | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 11.40 m beam | 2 x 1.42 m thrusters need 4.64 m across a 11.40 m beam | changed |
| sweep gas carriage LPG_butane fully_pressurised | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 11.40 m beam | 2 of 2 requested thrusters fit; 2 would need 4.64 m of 11.40 m beam | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 11.40 m beam | 2 x 1.35 m thrusters need 4.50 m across a 11.40 m beam | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 11.40 m beam | 2 of 2 requested thrusters fit; 2 would need 4.50 m of 11.40 m beam | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 11.40 m beam | 2 x 1.35 m thrusters need 4.50 m across a 11.40 m beam | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 11.40 m beam | 2 of 2 requested thrusters fit; 2 would need 4.50 m of 11.40 m beam | changed |
| sweep gas carriage LPG_mix fully_pressurised | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 11.40 m beam | 2 x 1.42 m thrusters need 4.64 m across a 11.40 m beam | changed |
| sweep gas carriage LPG_mix fully_pressurised | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 11.40 m beam | 2 of 2 requested thrusters fit; 2 would need 4.64 m of 11.40 m beam | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[5].message` | 3 x 2.60 m thrusters need 10.20 m across a 11.40 m beam | 2 x 1.35 m thrusters need 4.50 m across a 11.40 m beam | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[6].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 11.40 m beam | 2 of 2 requested thrusters fit; 2 would need 4.50 m of 11.40 m beam | changed |
| ... | 170 more changed quantities | | | |

### ticket/451-offsets-import (2026-10-22)

Between `main 8fc1d4c` and `this branch 730d0e2`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep hull offsets 76.5x11.4 | `result` | fill: warning: Option 'sweep hull offsets 76.5x11.4': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| warning: Option 'sweep hull offsets 76.5x11.4': `rule_sets` was not stored in the file; wrote in the Defaults Profile value [{"id":"is2008-a","version":"2.0.0","hash":"7dfa155b0d58383f73d35b9b0c037c89dbd928ad4bf22fe93a0a32b1eaee744f","source":"default"},{"id":"es-trin-2025","version":"1.0.0","hash":"a37a0c98b24d77e205b4cc04d4803b2de27912ba81232cc695a1984ef8e58d6a","source":"default"},{"id":"ovcd","version":"2.1.0","hash":"7daa76a269bcad107d2e87ca16df70669aa985aab05473296555b853124cce96","source":"default"}], marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |

### ticket/450-v-bottom-chine (2026-10-22)

Between `main 7feae25` and `this branch b3365c3`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep hull chine gas 90x11.4 | `result` | fill: warning: Option 'sweep hull chine gas 90x11.4': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| warning: Option 'sweep hull chine gas 90x11.4': `rule_sets` was not stored in the file; wrote in the Defaults Profile value [{"id":"igc-2g","version":"2.0.0","hash":"bdab7d84a4e89aa293f241f752bffb67725ebd1c51b98f5bd264c124e759b2b5","source":"default"},{"id":"is2008-a","version":"2.0.0","hash":"7dfa155b0d58383f73d35b9b0c037c89dbd928ad4bf22fe93a0a32b1eaee744f","source":"default"},{"id":"lr-inland-gas","version":"2.0.0","hash":"4e5586139fcf5bec3f7182f708bf11e834ff8e5616836dea7827014cb2b5bed3","source":"default"},{"id":"es-trin-2025","version":"1.0.0","hash":"a37a0c98b24d77e205b4cc04d4803b2de27912ba81232cc695a1984ef8e58d6a","source":"default"},{"id":"ovcd","version":"2.1.0","hash":"7daa76a269bcad107d2e87ca16df70669aa985aab05473296555b853124cce96","source":"default"}], marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep hull v_bottom gas 90x11.4 | `result` | fill: warning: Option 'sweep hull v_bottom gas 90x11.4': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| warning: Option 'sweep hull v_bottom gas 90x11.4': `rule_sets` was not stored in the file; wrote in the Defaults Profile value [{"id":"igc-2g","version":"2.0.0","hash":"bdab7d84a4e89aa293f241f752bffb67725ebd1c51b98f5bd264c124e759b2b5","source":"default"},{"id":"is2008-a","version":"2.0.0","hash":"7dfa155b0d58383f73d35b9b0c037c89dbd928ad4bf22fe93a0a32b1eaee744f","source":"default"},{"id":"lr-inland-gas","version":"2.0.0","hash":"4e5586139fcf5bec3f7182f708bf11e834ff8e5616836dea7827014cb2b5bed3","source":"default"},{"id":"es-trin-2025","version":"1.0.0","hash":"a37a0c98b24d77e205b4cc04d4803b2de27912ba81232cc695a1984ef8e58d6a","source":"default"},{"id":"ovcd","version":"2.1.0","hash":"7daa76a269bcad107d2e87ca16df70669aa985aab05473296555b853124cce96","source":"default"}], marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |

### ticket/412-forming-allowance (2026-10-22)

Between `main b338d03` and `this branch 6f5e0bb`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.60 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 3.59 m of 6.00 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[22].message` | freeboard 2.96 m at the carried draught 2.74 m >= required 0.3 m | freeboard 2.93 m at the carried draught 2.77 m >= required 0.3 m | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[23].message` | GM 5.98 m (fluid), max GZ 2.56 m at 29° | GM 5.90 m (fluid), max GZ 2.52 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[24].message` | GM 5.99 m (fluid), max GZ 2.55 m at 29° | GM 5.91 m (fluid), max GZ 2.52 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[25].message` | GM 12.81 m (fluid), max GZ 3.49 m at 28° | GM 12.49 m (fluid), max GZ 3.47 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[26].message` | GM 12.90 m (fluid), max GZ 3.49 m at 27° | GM 12.58 m (fluid), max GZ 3.46 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[3].message` | freeboard 2.96 m >= required 0.3 m | freeboard 2.93 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | blind distance ahead of the bow 2755.3 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 6.00 m of 6.00 m | blind distance ahead of the bow 2747.3 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 6.00 m of 6.00 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[23].message` | freeboard 2.54 m at the carried draught 3.16 m >= required 0.3 m | freeboard 2.51 m at the carried draught 3.19 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[24].message` | GM 3.81 m (fluid), max GZ 1.56 m at 26° | GM 3.74 m (fluid), max GZ 1.52 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[25].message` | GM 3.81 m (fluid), max GZ 1.56 m at 26° | GM 3.74 m (fluid), max GZ 1.52 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[26].message` | GM 10.64 m (fluid), max GZ 2.94 m at 25° | GM 10.32 m (fluid), max GZ 2.90 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[27].message` | GM 10.69 m (fluid), max GZ 2.94 m at 25° | GM 10.37 m (fluid), max GZ 2.90 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | freeboard 2.54 m >= required 0.3 m | freeboard 2.51 m >= required 0.3 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[1]` | The blind distance needs 10.10 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | The blind distance needs 10.08 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.52 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.51 m of 6.00 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[22].message` | freeboard 2.63 m at the carried draught 3.07 m >= required 0.3 m | freeboard 2.60 m at the carried draught 3.10 m >= required 0.3 m | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[23].message` | GM 5.75 m (fluid), max GZ 2.30 m at 27° | GM 5.67 m (fluid), max GZ 2.26 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[24].message` | GM 5.75 m (fluid), max GZ 2.30 m at 27° | GM 5.68 m (fluid), max GZ 2.27 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[25].message` | GM 13.80 m (fluid), max GZ 3.67 m at 27° | GM 13.44 m (fluid), max GZ 3.64 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[26].message` | GM 13.88 m (fluid), max GZ 3.67 m at 27° | GM 13.51 m (fluid), max GZ 3.64 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[3].message` | freeboard 2.63 m >= required 0.3 m | freeboard 2.60 m >= required 0.3 m | changed |
| sweep default depth gas 90x14 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.97 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.96 m of 6.00 m | changed |
| sweep default depth gas 90x14 | `checks[22].message` | freeboard 4.89 m at the carried draught 2.81 m >= required 0.3 m | freeboard 4.88 m at the carried draught 2.82 m >= required 0.3 m | changed |
| sweep default depth gas 90x14 | `checks[23].message` | GM 3.05 m (fluid), max GZ 1.90 m at 40° | GM 3.02 m (fluid), max GZ 1.89 m at 40° | changed |
| sweep default depth gas 90x14 | `checks[24].message` | GM 3.04 m (fluid), max GZ 1.89 m at 40° | GM 3.02 m (fluid), max GZ 1.88 m at 40° | changed |
| sweep default depth gas 90x14 | `checks[25].message` | GM 7.06 m (fluid), max GZ 2.13 m at 28° | GM 6.97 m (fluid), max GZ 2.12 m at 28° | changed |
| sweep default depth gas 90x14 | `checks[26].message` | GM 7.09 m (fluid), max GZ 2.13 m at 27° | GM 7.00 m (fluid), max GZ 2.11 m at 27° | changed |
| sweep default depth gas 90x14 | `checks[3].message` | freeboard 4.89 m >= required 0.3 m | freeboard 4.88 m >= required 0.3 m | changed |
| sweep gas IGC_2G 60x10 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.48 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.47 m of 6.00 m | changed |
| sweep gas IGC_2G 60x10 | `checks[22].message` | freeboard 2.70 m at the carried draught 2.80 m >= required 0.3 m | freeboard 2.67 m at the carried draught 2.83 m >= required 0.3 m | changed |
| sweep gas IGC_2G 60x10 | `checks[23].message` | GM 0.61 m (fluid), max GZ 0.62 m at 35° | GM 0.58 m (fluid), max GZ 0.59 m at 35° | changed |
| sweep gas IGC_2G 60x10 | `checks[24].message` | GM 0.59 m (fluid), max GZ 0.61 m at 35° | GM 0.56 m (fluid), max GZ 0.58 m at 35° | changed |
| sweep gas IGC_2G 60x10 | `checks[25].message` | GM 1.85 m (fluid), max GZ 0.89 m at 33° | GM 1.75 m (fluid), max GZ 0.87 m at 33° | changed |
| sweep gas IGC_2G 60x10 | `checks[26].message` | GM 1.84 m (fluid), max GZ 0.88 m at 32° | GM 1.74 m (fluid), max GZ 0.85 m at 32° | changed |
| sweep gas IGC_2G 60x10 | `checks[3].message` | freeboard 2.70 m >= required 0.3 m | freeboard 2.67 m >= required 0.3 m | changed |
| sweep gas IGC_2G 90x14 | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.47 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 5.46 m of 6.00 m | changed |
| sweep gas IGC_2G 90x14 | `checks[22].message` | freeboard 3.04 m at the carried draught 2.46 m >= required 0.3 m | freeboard 3.02 m at the carried draught 2.48 m >= required 0.3 m | changed |
| sweep gas IGC_2G 90x14 | `checks[23].message` | GM 3.97 m (fluid), max GZ 1.89 m at 30° | GM 3.91 m (fluid), max GZ 1.87 m at 30° | changed |
| sweep gas IGC_2G 90x14 | `checks[24].message` | GM 3.98 m (fluid), max GZ 1.89 m at 30° | GM 3.92 m (fluid), max GZ 1.87 m at 30° | changed |
| ... | 71785 more changed quantities | | | |

### ticket/449-bilge-sheer-camber (2026-10-22)

Between `main d2f66d5` and `this branch ced6ffd`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep optional bilge_radius_m | `checks[14].message` | intact GM 4.12 m >= 0.15 m at the reported cargo 2424 t, draught 3.30 m (first-order; cargo KG of the full hold; KG_light @0.5D) | intact GM 4.15 m >= 0.15 m at the reported cargo 2424 t, draught 3.33 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| sweep optional bilge_radius_m | `checks[16].message` | GM 4.12 m (fluid), max GZ 0.88 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | GM 4.16 m (fluid), max GZ 0.86 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| sweep optional bilge_radius_m | `checks[17].message` | GM 4.13 m (fluid), max GZ 0.87 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | GM 4.16 m (fluid), max GZ 0.86 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | changed |
| sweep optional bilge_radius_m | `checks[18].message` | GM 13.57 m (fluid), max GZ 3.63 m at 29° | GM 13.69 m (fluid), max GZ 3.60 m at 29° | changed |
| sweep optional bilge_radius_m | `checks[19].message` | GM 13.73 m (fluid), max GZ 3.64 m at 29° | GM 13.84 m (fluid), max GZ 3.60 m at 29° | changed |
| sweep optional bilge_radius_m | `checks[3].message` | freeboard 1.22 m >= required 0.3 m | freeboard 1.19 m >= required 0.3 m | changed |
| sweep optional camber_m | `checks[16].message` | GM 4.12 m (fluid), max GZ 0.88 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | GM 4.12 m (fluid), max GZ 1.01 m at 24° — fails: Angle of max GZ 24.000 < 25.0 | changed |
| sweep optional camber_m | `checks[17].message` | GM 4.13 m (fluid), max GZ 0.87 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | GM 4.13 m (fluid), max GZ 1.01 m at 24° — fails: Angle of max GZ 24.000 < 25.0 | changed |
| sweep optional camber_m | `checks[18].message` | GM 13.57 m (fluid), max GZ 3.63 m at 29° | GM 13.57 m (fluid), max GZ 3.64 m at 29° | changed |
| sweep optional sheer_aft_m | `checks[12].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.62 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.63 m of 6.00 m | changed |
| sweep optional sheer_aft_m | `checks[16].message` | GM 4.12 m (fluid), max GZ 0.88 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | GM 4.12 m (fluid), max GZ 0.90 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep optional sheer_aft_m | `checks[17].message` | GM 4.13 m (fluid), max GZ 0.87 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | GM 4.13 m (fluid), max GZ 0.89 m at 22° — fails: Angle of max GZ 22.000 < 25.0 | changed |
| sweep optional sheer_aft_m | `checks[18].message` | GM 13.57 m (fluid), max GZ 3.63 m at 29° | GM 13.57 m (fluid), max GZ 3.65 m at 30° | changed |
| sweep optional sheer_aft_m | `checks[19].message` | GM 13.73 m (fluid), max GZ 3.64 m at 29° | GM 13.73 m (fluid), max GZ 3.65 m at 30° | changed |
| sweep optional sheer_fwd_m | `checks[16].message` | GM 4.12 m (fluid), max GZ 0.88 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | GM 4.12 m (fluid), max GZ 1.11 m at 24° — fails: Angle of max GZ 24.000 < 25.0 | changed |
| sweep optional sheer_fwd_m | `checks[17].message` | GM 4.13 m (fluid), max GZ 0.87 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | GM 4.13 m (fluid), max GZ 1.11 m at 24° — fails: Angle of max GZ 24.000 < 25.0 | changed |
| sweep optional sheer_fwd_m | `loading_conditions.conditions[1].gz[58][1]` | -0.00361669726603 | 0.26166381687 | +7.33e+03 % |
| sweep optional sheer_fwd_m | `stability.conditions[1].gz[58][1]` | -0.00361669726603 | 0.26166381687 | +7.33e+03 % |
| sweep optional camber_m | `loading_conditions.conditions[1].gz[58][1]` | -0.00361669726603 | 0.191628007954 | +5.4e+03 % |
| sweep optional camber_m | `stability.conditions[1].gz[58][1]` | -0.00361669726603 | 0.191628007954 | +5.4e+03 % |
| sweep optional sheer_fwd_m | `loading_conditions.conditions[0].gz[58][1]` | 0.00817710125754 | 0.270127782223 | +3.2e+03 % |
| sweep optional sheer_fwd_m | `stability.conditions[0].gz[58][1]` | 0.00817710125754 | 0.270127782223 | +3.2e+03 % |
| sweep optional camber_m | `loading_conditions.conditions[0].gz[58][1]` | 0.00817710125754 | 0.203707666159 | +2.39e+03 % |
| sweep optional camber_m | `stability.conditions[0].gz[58][1]` | 0.00817710125754 | 0.203707666159 | +2.39e+03 % |
| sweep optional sheer_aft_m | `loading_conditions.conditions[1].gz[58][1]` | -0.00361669726603 | 0.0356911701201 | +1.09e+03 % |
| sweep optional sheer_aft_m | `stability.conditions[1].gz[58][1]` | -0.00361669726603 | 0.0356911701201 | +1.09e+03 % |
| sweep optional sheer_fwd_m | `loading_conditions.conditions[0].gz[59][1]` | -0.0249817853209 | 0.234049378852 | +1.04e+03 % |
| sweep optional sheer_fwd_m | `stability.conditions[0].gz[59][1]` | -0.0249817853209 | 0.234049378852 | +1.04e+03 % |
| sweep optional sheer_fwd_m | `loading_conditions.conditions[1].gz[57][1]` | 0.0295428017617 | 0.297644281481 | +908 % |
| sweep optional sheer_fwd_m | `stability.conditions[1].gz[57][1]` | 0.0295428017617 | 0.297644281481 | +908 % |
| sweep optional camber_m | `loading_conditions.conditions[0].gz[59][1]` | -0.0249817853209 | 0.169284148287 | +778 % |
| sweep optional camber_m | `stability.conditions[0].gz[59][1]` | -0.0249817853209 | 0.169284148287 | +778 % |
| sweep optional sheer_fwd_m | `loading_conditions.conditions[1].gz[59][1]` | -0.0368831177163 | 0.225447835058 | +711 % |
| sweep optional sheer_fwd_m | `stability.conditions[1].gz[59][1]` | -0.0368831177163 | 0.225447835058 | +711 % |
| sweep optional camber_m | `loading_conditions.conditions[1].gz[57][1]` | 0.0295428017617 | 0.225928244712 | +665 % |
| sweep optional camber_m | `stability.conditions[1].gz[57][1]` | 0.0295428017617 | 0.225928244712 | +665 % |
| sweep optional sheer_fwd_m | `loading_conditions.conditions[0].gz[57][1]` | 0.041224614325 | 0.305968873642 | +642 % |
| sweep optional sheer_fwd_m | `stability.conditions[0].gz[57][1]` | 0.041224614325 | 0.305968873642 | +642 % |
| sweep optional camber_m | `loading_conditions.conditions[1].gz[59][1]` | -0.0368831177163 | 0.157116828396 | +526 % |
| sweep optional camber_m | `stability.conditions[1].gz[59][1]` | -0.0368831177163 | 0.157116828396 | +526 % |
| ... | 2538 more changed quantities | | | |

### ticket/498-light-warning (2026-10-22)

Between `main aed56a4` and `this branch aa02557`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep gas cargo LNG pushed | `arrangement.feasible` | False | True | changed |
| sweep gas cargo LNG pushed | `checks[10].message` | channel must float some cargo (T_max 5.70 m vs lightship draft) | design depth must be >= UKC (pass depth + UKC, never a pre-reduced T_max) | changed |
| sweep gas cargo LNG pushed | `checks[10].name` | floats | ukc consistent | changed |
| sweep gas cargo LNG pushed | `checks[11].message` | design depth must be >= UKC (pass depth + UKC, never a pre-reduced T_max) | volume utilisation 100% >= floor 50% | changed |
| sweep gas cargo LNG pushed | `checks[11].name` | ukc consistent | utilisation reasonable | changed |
| sweep gas cargo LNG pushed | `checks[11].severity` | error | warning | changed |
| sweep gas cargo LNG pushed | `checks[12].message` | volume utilisation 100% >= floor 50% | tank length 36.45 m / inner diameter 11.11 m = 3.28 <= 7.0 | changed |
| sweep gas cargo LNG pushed | `checks[12].name` | utilisation reasonable | tank length over diameter | changed |
| sweep gas cargo LNG pushed | `checks[12].severity` | warning | error | changed |
| sweep gas cargo LNG pushed | `checks[13].message` | tank length 36.45 m / inner diameter 11.11 m = 3.28 <= 7.0 | freeboard 2.52 m at the carried draught 3.48 m >= required 0.3 m | changed |
| sweep gas cargo LNG pushed | `checks[13].name` | tank length over diameter | freeboard at payload | changed |
| sweep gas cargo LNG pushed | `checks[14].message` | freeboard 2.52 m at the carried draught 3.48 m >= required 0.3 m | GM 1.58 m (fluid), max GZ 0.84 m at 28° | changed |
| sweep gas cargo LNG pushed | `checks[14].name` | freeboard at payload | Stability — full load, departure | changed |
| sweep gas cargo LNG pushed | `checks[15].name` | Stability — full load, departure | Stability — full load, arrival | changed |
| sweep gas cargo LNG pushed | `checks[16].message` | GM 1.58 m (fluid), max GZ 0.84 m at 28° | GM 5.83 m (fluid), max GZ 1.91 m at 25° | changed |
| sweep gas cargo LNG pushed | `checks[16].name` | Stability — full load, arrival | Stability — ballast, departure | changed |
| sweep gas cargo LNG pushed | `checks[17].name` | Stability — ballast, departure | Stability — ballast, arrival | changed |
| sweep gas cargo LNG pushed | `checks[18].message` | GM 5.83 m (fluid), max GZ 1.91 m at 25° | GM 9.78 m (fluid), max GZ 2.38 m at 21° — warning, not a failure: angle of max GZ 21 < 25 (IS Code 2.2.3) with no ballast; every other criterion holds. To sail light, take 541 t of ballast (the Ballast, departure condition meets every criterion) | changed |
| sweep gas cargo LNG pushed | `checks[18].name` | Stability — ballast, arrival | Stability — lightship, no ballast | changed |
| sweep gas cargo LNG pushed | `checks[18].ok` | True | False | changed |
| sweep gas cargo LNG pushed | `checks[18].severity` | error | warning | changed |
| sweep gas cargo LNG pushed | `checks[19].message` | GM 9.78 m (fluid), max GZ 2.38 m at 21° — fails: Angle of max GZ 21.000 < 25.0 | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | changed |
| sweep gas cargo LNG pushed | `checks[19].name` | Stability — lightship, no ballast | coefficients are first order | changed |
| sweep gas cargo LNG pushed | `checks[19].ok` | False | True | changed |
| sweep gas cargo LNG pushed | `checks[19].severity` | error | warning | changed |
| sweep gas cargo LNG pushed | `checks[1].message` | No arrangement passes every check on this hull. The closest one is shown. It fails: Stability — lightship, no ballast. | cargo volume must be positive (tank/hold fits) | changed |
| sweep gas cargo LNG pushed | `checks[1].name` | Feasible arrangement | feasible geometry | changed |
| sweep gas cargo LNG pushed | `checks[1].ok` | False | True | changed |
| sweep gas cargo LNG pushed | `checks[20].message` | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | absent | changed |
| sweep gas cargo LNG pushed | `checks[20].name` | coefficients are first order | absent | changed |
| sweep gas cargo LNG pushed | `checks[20].ok` | True | absent | changed |
| sweep gas cargo LNG pushed | `checks[20].severity` | warning | absent | changed |
| sweep gas cargo LNG pushed | `checks[2].message` | cargo volume must be positive (tank/hold fits) | volume-bound load must float within the moulded depth | changed |
| sweep gas cargo LNG pushed | `checks[2].name` | feasible geometry | not overloaded | changed |
| sweep gas cargo LNG pushed | `checks[2].severity` | error | warning | changed |
| sweep gas cargo LNG pushed | `checks[3].message` | volume-bound load must float within the moulded depth | freeboard 2.52 m >= required 0.3 m | changed |
| sweep gas cargo LNG pushed | `checks[3].name` | not overloaded | freeboard ok | changed |
| sweep gas cargo LNG pushed | `checks[4].message` | freeboard 2.52 m >= required 0.3 m | cargo zone 74.90 m = LOA 90.0 - bow void 10.10 m - stern void 5.00 m | changed |
| sweep gas cargo LNG pushed | `checks[4].name` | freeboard ok | cargo zone positive | changed |
| sweep gas cargo LNG pushed | `checks[4].severity` | warning | error | changed |
| ... | 192 more changed quantities | | | |

### ticket/448-sections-hydrostatics (2026-10-22)

Between `main e706115` and `this branch 52d6517`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `checks[10].message` | GM 6.02 m (fluid), max GZ 1.76 m at 25° | GM 6.49 m (fluid), max GZ 1.84 m at 25° | changed |
| calibration amaggi-box-2000 | `checks[11].message` | GM 15.42 m (fluid), max GZ 2.76 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | GM 15.82 m (fluid), max GZ 2.80 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[5].message` | intact GM 1.38 m >= 0.15 m at the reported cargo 1665 t, draught 3.56 m (first-order box; cargo KG of the full hold; KG_light @0.5D) | intact GM 1.53 m >= 0.15 m at the reported cargo 1861 t, draught 3.56 m (first-order; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration amaggi-box-2000 | `checks[7].message` | GM 1.38 m (fluid), max GZ 0.23 m at 13° — fails: Area 0–40° 0.074 < 0.09, Area 30–40° -0.006 < 0.03, GZ at ≥ 30° 0.047 < 0.2, Angle of max GZ 13.000 < 25.0 | GM 1.53 m (fluid), max GZ 0.26 m at 13° — fails: Area 30–40° 0.002 < 0.03, GZ at ≥ 30° 0.091 < 0.2, Angle of max GZ 13.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[8].message` | GM 1.38 m (fluid), max GZ 0.23 m at 13° — fails: Area 0–40° 0.074 < 0.09, Area 30–40° -0.006 < 0.03, GZ at ≥ 30° 0.047 < 0.2, Angle of max GZ 13.000 < 25.0 | GM 1.53 m (fluid), max GZ 0.26 m at 13° — fails: Area 30–40° 0.002 < 0.03, GZ at ≥ 30° 0.091 < 0.2, Angle of max GZ 13.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[9].message` | GM 6.02 m (fluid), max GZ 1.76 m at 25° | GM 6.49 m (fluid), max GZ 1.84 m at 25° | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].b_wl_m` | absent | 10.67 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].bm_l_m` | absent | 589.989963648 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].bm_t_m` | absent | 22.3580973134 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].cb` | absent | 0.993767697113 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].cm` | absent | 1 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].cp` | absent | 0.993767697113 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].cwp` | absent | 1 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].displacement_t` | absent | 248.168399864 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].draught_m` | absent | 0.427 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].kb_m` | absent | 0.213946313785 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].km_l_m` | absent | 590.203909962 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].km_t_m` | absent | 22.5720436272 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].l_wl_m` | absent | 54.8112 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].lcb_m` | absent | 27.235157051 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].lcf_m` | absent | 27.4056 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].mct_1cm_tm` | absent | 26.7129464807 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].midship_area_m2` | absent | 4.55609 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].tpc_t` | absent | 5.84835504 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].volume_m3` | absent | 248.168399864 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].waterplane_area_m2` | absent | 584.835504 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[0].wetted_surface_m2` | absent | 637.215301819 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].b_wl_m` | absent | 10.67 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].bm_l_m` | absent | 304.255931468 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].bm_t_m` | absent | 11.2478514497 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].cb` | absent | 0.987688847884 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].cm` | absent | 1 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].cp` | absent | 0.987688847884 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].cwp` | absent | 1 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].displacement_t` | absent | 499.449520416 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].draught_m` | absent | 0.854 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].kb_m` | absent | 0.428774128888 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].km_l_m` | absent | 304.684705597 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].km_t_m` | absent | 11.6766255786 | changed |
| calibration amaggi-box-2000 | `hydrostatic_table[1].l_wl_m` | absent | 55.4944 | changed |
| ... | 229868 more changed quantities | | | |

### ticket/332-liquid-conditions (2026-10-22)

Between `main 251daf5` and `this branch a927401`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep crude carries nothing (draught limit) | `checks[10].message` | absent | GM 22.73 m (fluid), max GZ 3.84 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| sweep crude carries nothing (draught limit) | `checks[10].name` | absent | Stability — lightship, no ballast | changed |
| sweep crude carries nothing (draught limit) | `checks[10].ok` | absent | False | changed |
| sweep crude carries nothing (draught limit) | `checks[10].severity` | absent | warning | changed |
| sweep crude carries nothing (draught limit) | `checks[11].message` | absent | GM 3.32 m (fluid), max GZ 0.74 m at 20° — fails: Angle of max GZ 20.000 < 25.0 | changed |
| sweep crude carries nothing (draught limit) | `checks[11].name` | absent | Stability — slack cargo tanks, worst case | changed |
| sweep crude carries nothing (draught limit) | `checks[11].ok` | absent | False | changed |
| sweep crude carries nothing (draught limit) | `checks[11].severity` | absent | warning | changed |
| sweep crude carries nothing (draught limit) | `checks[6].message` | absent | GM 22.73 m (fluid), max GZ 3.84 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| sweep crude carries nothing (draught limit) | `checks[6].name` | absent | Stability — full load, departure | changed |
| sweep crude carries nothing (draught limit) | `checks[6].ok` | absent | False | changed |
| sweep crude carries nothing (draught limit) | `checks[6].severity` | absent | warning | changed |
| sweep crude carries nothing (draught limit) | `checks[7].message` | absent | GM 22.73 m (fluid), max GZ 3.84 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| sweep crude carries nothing (draught limit) | `checks[7].name` | absent | Stability — full load, arrival | changed |
| sweep crude carries nothing (draught limit) | `checks[7].ok` | absent | False | changed |
| sweep crude carries nothing (draught limit) | `checks[7].severity` | absent | warning | changed |
| sweep crude carries nothing (draught limit) | `checks[8].message` | absent | GM 11.21 m (fluid), max GZ 3.85 m at 34° | changed |
| sweep crude carries nothing (draught limit) | `checks[8].name` | absent | Stability — ballast, departure | changed |
| sweep crude carries nothing (draught limit) | `checks[8].ok` | absent | True | changed |
| sweep crude carries nothing (draught limit) | `checks[8].severity` | absent | warning | changed |
| sweep crude carries nothing (draught limit) | `checks[9].message` | absent | GM 11.21 m (fluid), max GZ 3.85 m at 34° | changed |
| sweep crude carries nothing (draught limit) | `checks[9].name` | absent | Stability — ballast, arrival | changed |
| sweep crude carries nothing (draught limit) | `checks[9].ok` | absent | True | changed |
| sweep crude carries nothing (draught limit) | `checks[9].severity` | absent | warning | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_capacity_m3` | absent | 1783.44 | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_capacity_t` | absent | 1783.44 | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tank_count` | absent | 6 | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[0].capacity_m3` | absent | 385.14 | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[0].capacity_t` | absent | 385.14 | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[0].kind` | absent | double_bottom_ballast | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[0].lcg_m` | absent | 42.9 | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[0].name` | absent | DB1P | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[0].side` | absent | port | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[0].tcg_m` | absent | -3.5 | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[0].vcg_m` | absent | 0.35 | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[1].capacity_m3` | absent | 385.14 | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[1].capacity_t` | absent | 385.14 | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[1].kind` | absent | double_bottom_ballast | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[1].lcg_m` | absent | 42.9 | changed |
| sweep crude carries nothing (draught limit) | `loading_conditions.ballast_tanks[1].name` | absent | DB1S | changed |
| ... | 40834 more changed quantities | | | |

### ticket/280-aft-end-space (2026-10-22)

Between `main 251daf5` and `this branch 052469e`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep default depth gas 90x14 | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep default depth gas 90x14 | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas IGC_2G 60x10 | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas IGC_2G 60x10 | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas IGC_2G 90x14 | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas IGC_2G 90x14 | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas IGC_2G_EXACT 60x10 | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas IGC_2G_EXACT 60x10 | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas cargo LNG | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LNG | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas cargo LNG pushed | `checks[6].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LNG pushed | `checks[6].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas cargo LNG_ethane | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LNG_ethane | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas cargo LNG_ethane pushed | `checks[6].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LNG_ethane pushed | `checks[6].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas cargo LPG_butane | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LPG_butane | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas cargo LPG_butane pushed | `checks[5].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LPG_butane pushed | `checks[5].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas cargo LPG_mix | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LPG_mix | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas cargo LPG_mix pushed | `checks[5].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LPG_mix pushed | `checks[5].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas cargo LPG_propane | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LPG_propane | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas cargo LPG_propane pushed | `checks[5].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LPG_propane pushed | `checks[5].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas carriage LPG_butane fully_pressurised | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carriage LPG_butane fully_pressurised | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[14].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft end-bulkhead space 0.60 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[14].name` | cofferdam min width | aft end bulkhead space | changed |
| ... | 158 more changed quantities | | | |

### ticket/331-integral-tanks (2026-10-22)

Between `main 6d46b83` and `this branch 820f768`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep crude carries nothing (draught limit) | `result` | fill: warning: Option 'sweep crude carries nothing (draught limit)': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep crude carries nothing (draught limit)': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep crude channel 90x14 | `result` | fill: warning: Option 'sweep crude channel 90x14': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep crude channel 90x14': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep crude coastal service 90x14 | `result` | fill: warning: Option 'sweep crude coastal service 90x14': `currency` was not stored in the file; wrote in the Defaults Profile value USD, marked default \| warning: Option 'sweep crude coastal service 90x14': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| ovcd fill: 6 error(s); nothing written | computed | changed |
| sweep crude pushed 60x10 | `result` | fill: warning: Option 'sweep crude pushed 60x10': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep crude pushed 60x10': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep crude pushed 90x14 | `result` | fill: warning: Option 'sweep crude pushed 90x14': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep crude pushed 90x14': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep crude self-propelled 60x10 | `result` | fill: warning: Option 'sweep crude self-propelled 60x10': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep crude self-propelled 60x10': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 6 error(s); nothing written | computed | changed |
| sweep crude self-propelled 90x14 | `result` | fill: warning: Option 'sweep crude self-propelled 90x14': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep crude self-propelled 90x14': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 6 error(s); nothing written | computed | changed |
| sweep default depth liquid 90x14 | `result` | fill: warning: Option 'sweep default depth liquid 90x14': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep default depth liquid 90x14': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 6 error(s); nothing written | computed | changed |
| sweep optional centreline_bulkhead | `result` | fill: warning: Option 'sweep optional centreline_bulkhead': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep optional centreline_bulkhead': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep optional cofferdam_m | `result` | fill: warning: Option 'sweep optional cofferdam_m': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep optional cofferdam_m': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep optional double_bottom_m | `result` | fill: warning: Option 'sweep optional double_bottom_m': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep optional double_bottom_m': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep optional double_side_m | `result` | fill: warning: Option 'sweep optional double_side_m': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep optional double_side_m': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep optional heating_kw_per_m3 | `result` | fill: warning: Option 'sweep optional heating_kw_per_m3': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep optional heating_kw_per_m3': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep optional liquid_fill_ratio | `result` | fill: warning: Option 'sweep optional liquid_fill_ratio': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep optional liquid_fill_ratio': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep optional liquid_tanks_in_line | `result` | fill: warning: Option 'sweep optional liquid_tanks_in_line': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep optional liquid_tanks_in_line': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep optional pump_arrangement | `result` | fill: warning: Option 'sweep optional pump_arrangement': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep optional pump_arrangement': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep optional pump_room_length_m | `result` | fill: warning: Option 'sweep optional pump_room_length_m': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep optional pump_room_length_m': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep optional slop_share | `result` | fill: warning: Option 'sweep optional slop_share': `price_base_date` was not stored in the file; wrote in the Defaults Profile value none, marked default \| warning: Option 'sweep optional slop_share': `service_area` was not stored in the file; wrote in the Defaults Profile value river-only, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |

### ticket/420-run-validity-checks-2 (2026-10-21)

Between `main 5eb6189` and `this branch a109891`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `checks[10].message` | GM 15.42 m (fluid), max GZ 2.76 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | GM 6.02 m (fluid), max GZ 1.76 m at 25° | changed |
| calibration amaggi-box-2000 | `checks[10].name` | Stability — lightship, no ballast | Stability — ballast, arrival | changed |
| calibration amaggi-box-2000 | `checks[10].ok` | False | True | changed |
| calibration amaggi-box-2000 | `checks[11].message` | absent | GM 15.42 m (fluid), max GZ 2.76 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[11].name` | absent | Stability — lightship, no ballast | changed |
| calibration amaggi-box-2000 | `checks[11].ok` | absent | False | changed |
| calibration amaggi-box-2000 | `checks[11].severity` | absent | warning | changed |
| calibration amaggi-box-2000 | `checks[6].message` | GM 1.38 m (fluid), max GZ 0.23 m at 13° — fails: Area 0–40° 0.074 < 0.09, Area 30–40° -0.006 < 0.03, GZ at ≥ 30° 0.047 < 0.2, Angle of max GZ 13.000 < 25.0 | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | changed |
| calibration amaggi-box-2000 | `checks[6].name` | Stability — full load, departure | coefficients are first order | changed |
| calibration amaggi-box-2000 | `checks[6].ok` | False | True | changed |
| calibration amaggi-box-2000 | `checks[7].name` | Stability — full load, arrival | Stability — full load, departure | changed |
| calibration amaggi-box-2000 | `checks[8].message` | GM 6.02 m (fluid), max GZ 1.76 m at 25° | GM 1.38 m (fluid), max GZ 0.23 m at 13° — fails: Area 0–40° 0.074 < 0.09, Area 30–40° -0.006 < 0.03, GZ at ≥ 30° 0.047 < 0.2, Angle of max GZ 13.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[8].name` | Stability — ballast, departure | Stability — full load, arrival | changed |
| calibration amaggi-box-2000 | `checks[8].ok` | True | False | changed |
| calibration amaggi-box-2000 | `checks[9].name` | Stability — ballast, arrival | Stability — ballast, departure | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[10].message` | GM 8.69 m (fluid), max GZ 1.76 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | GM 3.71 m (fluid), max GZ 1.14 m at 25° | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[10].name` | Stability — lightship, no ballast | Stability — ballast, arrival | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[10].ok` | False | True | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[11].message` | absent | GM 8.69 m (fluid), max GZ 1.76 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[11].name` | absent | Stability — lightship, no ballast | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[11].ok` | absent | False | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[11].severity` | absent | warning | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[6].message` | GM 0.40 m (fluid), max GZ 0.12 m at 17° — fails: Area 0–30° 0.038 < 0.055, Area 0–40° 0.031 < 0.09, Area 30–40° -0.007 < 0.03, GZ at ≥ 30° 0.024 < 0.2, Angle of max GZ 17.000 < 25.0 | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[6].name` | Stability — full load, departure | coefficients are first order | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[6].ok` | False | True | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[7].name` | Stability — full load, arrival | Stability — full load, departure | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[8].message` | GM 3.71 m (fluid), max GZ 1.14 m at 25° | GM 0.40 m (fluid), max GZ 0.12 m at 17° — fails: Area 0–30° 0.038 < 0.055, Area 0–40° 0.031 < 0.09, Area 30–40° -0.007 < 0.03, GZ at ≥ 30° 0.024 < 0.2, Angle of max GZ 17.000 < 25.0 | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[8].name` | Stability — ballast, departure | Stability — full load, arrival | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[8].ok` | True | False | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[9].name` | Stability — ballast, arrival | Stability — ballast, departure | changed |
| calibration canal-box-200x35x12-cby222 | `checks[10].message` | GM 18.57 m (fluid), max GZ 2.97 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | GM 6.28 m (fluid), max GZ 1.84 m at 26° | changed |
| calibration canal-box-200x35x12-cby222 | `checks[10].name` | Stability — lightship, no ballast | Stability — ballast, arrival | changed |
| calibration canal-box-200x35x12-cby222 | `checks[10].ok` | False | True | changed |
| calibration canal-box-200x35x12-cby222 | `checks[11].message` | absent | GM 18.57 m (fluid), max GZ 2.97 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| calibration canal-box-200x35x12-cby222 | `checks[11].name` | absent | Stability — lightship, no ballast | changed |
| calibration canal-box-200x35x12-cby222 | `checks[11].ok` | absent | False | changed |
| calibration canal-box-200x35x12-cby222 | `checks[11].severity` | absent | warning | changed |
| calibration canal-box-200x35x12-cby222 | `checks[6].message` | GM 2.09 m (fluid), max GZ 0.49 m at 19° — fails: Angle of max GZ 19.000 < 25.0 | Residuary Cr/Cf fit, Lackenby shallow-water, blockage and 1.02 form factor are uncalibrated first-order estimates (RS1) — ITTC-1957 friction is standard. | changed |
| calibration canal-box-200x35x12-cby222 | `checks[6].name` | Stability — full load, departure | coefficients are first order | changed |
| calibration canal-box-200x35x12-cby222 | `checks[6].ok` | False | True | changed |
| ... | 2190 more changed quantities | | | |

### ticket/419-severity-everywhere (2026-10-21)

Between `main 66589b9` and `this branch 353bef4`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `checks[0].severity` | absent | error | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[0].severity` | absent | error | changed |
| calibration canal-box-200x35x12-cby222 | `checks[0].severity` | absent | error | changed |
| calibration canal-box-200x35x12-imt201 | `checks[0].severity` | absent | error | changed |
| calibration canal-box-200x35x12-imt205 | `checks[0].severity` | absent | error | changed |
| calibration canal-box-200x35x12-pb2012 | `checks[0].severity` | absent | error | changed |
| calibration canal-box-200x35x12-rci250 | `checks[0].severity` | absent | error | changed |
| calibration canal-box-200x35x13-cby252 | `checks[0].severity` | absent | error | changed |
| calibration canal-box-200x35x13-cby400 | `checks[0].severity` | absent | error | changed |
| calibration canal-box-200x35x13-cby433 | `checks[0].severity` | absent | error | changed |
| calibration canal-box-200x35x13-pb2352 | `checks[0].severity` | absent | error | changed |
| calibration cargill-amazon-jumbo | `checks[0].severity` | absent | error | changed |
| calibration danube-barge-77 | `checks[0].severity` | absent | error | changed |
| calibration dsb-holdbarge-1997-76.5 | `checks[0].severity` | absent | error | changed |
| calibration europa-iib-1635ou | `checks[0].severity` | absent | error | changed |
| calibration europa-iib-rdb06 | `checks[0].severity` | absent | error | changed |
| calibration hidrovia-lhg-3200 | `checks[0].severity` | absent | error | changed |
| calibration jeffboat-am2100 | `checks[0].severity` | absent | error | changed |
| calibration mcdonough-195x35x12 | `checks[0].severity` | absent | error | changed |
| calibration meb-dcb23-ptich | `checks[0].severity` | absent | error | changed |
| calibration meb-dcb24-pola | `checks[0].severity` | absent | error | changed |
| calibration meb-rdb12-samarskaya | `checks[0].severity` | absent | error | changed |
| calibration meb-rdb20-belmax9 | `checks[0].severity` | absent | error | changed |
| calibration para-mississippi-2200 | `checks[0].severity` | absent | error | changed |
| calibration stretch-hopper-light | `checks[0].severity` | absent | error | changed |
| calibration taf-danube-2008 | `checks[0].severity` | absent | error | changed |
| calibration taf-mississippi-2011 | `checks[0].severity` | absent | error | changed |
| calibration taf-parana-2013 | `checks[0].severity` | absent | error | changed |
| calibration taf-rhin-1980-covered | `checks[0].severity` | absent | error | changed |
| calibration taf-rhin-2000 | `checks[0].severity` | absent | error | changed |
| calibration taf-rhin-2001 | `checks[0].severity` | absent | error | changed |
| calibration taf-rhin-2008-covered | `checks[0].severity` | absent | error | changed |
| calibration taf-rhin-2019-covered | `checks[0].severity` | absent | error | changed |
| calibration taf-seine-1973 | `checks[0].severity` | absent | error | changed |
| calibration taf-seine-1981 | `checks[0].severity` | absent | error | changed |
| calibration taf-seine-1993 | `checks[0].severity` | absent | error | changed |
| calibration taf-seine-1996 | `checks[0].severity` | absent | error | changed |
| calibration taf-seine-1997 | `checks[0].severity` | absent | error | changed |
| calibration taf-seine-2000 | `checks[0].severity` | absent | error | changed |
| calibration taf-seine-2008 | `checks[0].severity` | absent | error | changed |
| ... | 162 more changed quantities | | | |

### ticket/411-head-insulation (2026-10-21)

Between `main e8e5589` and `this branch a4a089f`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep gas carriage LPG_butane fully_refrigerated | `checks[21].message` | tank length 37.25 m / inner diameter 7.63 m = 4.89 <= 7.0 | tank length 37.25 m / inner diameter 7.63 m = 4.88 <= 7.0 | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[22].message` | freeboard 3.20 m at the carried draught 2.80 m >= required 0.3 m | freeboard 3.21 m at the carried draught 2.79 m >= required 0.3 m | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[23].message` | GM 1.43 m (fluid), max GZ 1.08 m at 36° | GM 1.44 m (fluid), max GZ 1.08 m at 36° | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[24].message` | GM 1.42 m (fluid), max GZ 1.08 m at 36° | GM 1.43 m (fluid), max GZ 1.08 m at 36° | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[26].message` | GM 5.73 m (fluid), max GZ 1.81 m at 27° | GM 5.74 m (fluid), max GZ 1.81 m at 27° | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[3].message` | freeboard 3.20 m >= required 0.3 m | freeboard 3.21 m >= required 0.3 m | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.93 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.94 m of 6.00 m | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[22].message` | freeboard 3.00 m at the carried draught 3.00 m >= required 0.3 m | freeboard 3.01 m at the carried draught 2.99 m >= required 0.3 m | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[23].message` | GM 1.22 m (fluid), max GZ 0.95 m at 36° | GM 1.23 m (fluid), max GZ 0.96 m at 36° | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[24].message` | GM 1.21 m (fluid), max GZ 0.95 m at 36° | GM 1.22 m (fluid), max GZ 0.95 m at 36° | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[25].message` | GM 4.77 m (fluid), max GZ 1.57 m at 26° | GM 4.78 m (fluid), max GZ 1.57 m at 26° | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[26].message` | GM 4.81 m (fluid), max GZ 1.57 m at 26° | GM 4.82 m (fluid), max GZ 1.57 m at 26° | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[3].message` | freeboard 3.00 m >= required 0.3 m | freeboard 3.01 m >= required 0.3 m | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[21].message` | tank length 37.25 m / inner diameter 7.63 m = 4.89 <= 7.0 | tank length 37.25 m / inner diameter 7.63 m = 4.88 <= 7.0 | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[22].message` | freeboard 3.21 m at the carried draught 2.79 m >= required 0.3 m | freeboard 3.22 m at the carried draught 2.78 m >= required 0.3 m | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[23].message` | GM 1.44 m (fluid), max GZ 1.09 m at 36° | GM 1.45 m (fluid), max GZ 1.09 m at 36° | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[24].message` | GM 1.44 m (fluid), max GZ 1.08 m at 36° | GM 1.45 m (fluid), max GZ 1.09 m at 36° | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[26].message` | GM 5.73 m (fluid), max GZ 1.81 m at 27° | GM 5.74 m (fluid), max GZ 1.81 m at 27° | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[3].message` | freeboard 3.21 m >= required 0.3 m | freeboard 3.22 m >= required 0.3 m | changed |
| sweep gas carriage LPG_mix semi_pressurised | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.93 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.94 m of 6.00 m | changed |
| sweep gas carriage LPG_mix semi_pressurised | `checks[22].message` | freeboard 3.12 m at the carried draught 2.88 m >= required 0.3 m | freeboard 3.13 m at the carried draught 2.87 m >= required 0.3 m | changed |
| sweep gas carriage LPG_mix semi_pressurised | `checks[23].message` | GM 1.30 m (fluid), max GZ 1.01 m at 36° | GM 1.31 m (fluid), max GZ 1.01 m at 36° | changed |
| sweep gas carriage LPG_mix semi_pressurised | `checks[24].message` | GM 1.30 m (fluid), max GZ 1.00 m at 36° | GM 1.31 m (fluid), max GZ 1.01 m at 36° | changed |
| sweep gas carriage LPG_mix semi_pressurised | `checks[25].message` | GM 4.77 m (fluid), max GZ 1.57 m at 26° | GM 4.78 m (fluid), max GZ 1.57 m at 26° | changed |
| sweep gas carriage LPG_mix semi_pressurised | `checks[26].message` | GM 4.81 m (fluid), max GZ 1.57 m at 26° | GM 4.82 m (fluid), max GZ 1.57 m at 26° | changed |
| sweep gas carriage LPG_mix semi_pressurised | `checks[3].message` | freeboard 3.12 m >= required 0.3 m | freeboard 3.13 m >= required 0.3 m | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[21].message` | tank length 37.25 m / inner diameter 7.63 m = 4.89 <= 7.0 | tank length 37.25 m / inner diameter 7.63 m = 4.88 <= 7.0 | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[23].message` | GM 1.48 m (fluid), max GZ 1.10 m at 36° | GM 1.49 m (fluid), max GZ 1.11 m at 36° | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[26].message` | GM 5.73 m (fluid), max GZ 1.81 m at 27° | GM 5.74 m (fluid), max GZ 1.81 m at 27° | changed |
| sweep gas carriage LPG_propane semi_pressurised | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.93 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.94 m of 6.00 m | changed |
| sweep gas carriage LPG_propane semi_pressurised | `checks[22].message` | freeboard 3.19 m at the carried draught 2.81 m >= required 0.3 m | freeboard 3.20 m at the carried draught 2.80 m >= required 0.3 m | changed |
| sweep gas carriage LPG_propane semi_pressurised | `checks[23].message` | GM 1.36 m (fluid), max GZ 1.04 m at 36° | GM 1.37 m (fluid), max GZ 1.04 m at 36° | changed |
| sweep gas carriage LPG_propane semi_pressurised | `checks[25].message` | GM 4.77 m (fluid), max GZ 1.57 m at 26° | GM 4.78 m (fluid), max GZ 1.57 m at 26° | changed |
| sweep gas carriage LPG_propane semi_pressurised | `checks[26].message` | GM 4.81 m (fluid), max GZ 1.57 m at 26° | GM 4.82 m (fluid), max GZ 1.57 m at 26° | changed |
| sweep gas carriage LPG_propane semi_pressurised | `checks[3].message` | freeboard 3.19 m >= required 0.3 m | freeboard 3.20 m >= required 0.3 m | changed |
| sweep optional lpg_carriage_condition | `checks[13].message` | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.93 m of 6.00 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 4.94 m of 6.00 m | changed |
| sweep optional lpg_carriage_condition | `checks[22].message` | freeboard 3.19 m at the carried draught 2.81 m >= required 0.3 m | freeboard 3.20 m at the carried draught 2.80 m >= required 0.3 m | changed |
| sweep optional lpg_carriage_condition | `checks[23].message` | GM 1.36 m (fluid), max GZ 1.04 m at 36° | GM 1.37 m (fluid), max GZ 1.04 m at 36° | changed |
| sweep optional lpg_carriage_condition | `checks[24].message` | GM 1.35 m (fluid), max GZ 1.03 m at 36° | GM 1.36 m (fluid), max GZ 1.04 m at 36° | changed |
| sweep optional lpg_carriage_condition | `checks[25].message` | GM 4.75 m (fluid), max GZ 1.57 m at 26° | GM 4.76 m (fluid), max GZ 1.57 m at 26° | changed |
| ... | 6454 more changed quantities | | | |

### ticket/410-covering-lightship (2026-10-21)

Between `main c4c4d03` and `this branch cdf92bd`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration canal-box-200x25x12-pb2230 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration canal-box-200x35x12-cby222 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration canal-box-200x35x12-imt201 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration canal-box-200x35x12-imt205 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration canal-box-200x35x12-pb2012 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration canal-box-200x35x12-rci250 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration canal-box-200x35x13-cby252 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration canal-box-200x35x13-cby400 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration canal-box-200x35x13-cby433 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration canal-box-200x35x13-pb2352 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration cargill-amazon-jumbo | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration danube-barge-77 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration dsb-holdbarge-1997-76.5 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration europa-iib-1635ou | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration europa-iib-rdb06 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration hidrovia-lhg-3200 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration jeffboat-am2100 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration mcdonough-195x35x12 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration meb-dcb23-ptich | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration meb-dcb24-pola | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration meb-rdb12-samarskaya | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration meb-rdb20-belmax9 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration para-mississippi-2200 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration stretch-hopper-light | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-danube-2008 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-mississippi-2011 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-parana-2013 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-rhin-1980-covered | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-rhin-2000 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-rhin-2001 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-rhin-2008-covered | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-rhin-2019-covered | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-seine-1973 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-seine-1981 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-seine-1993 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-seine-1996 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-seine-1997 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-seine-2000 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| calibration taf-seine-2008 | `stability.limitations[1]` | No wind heel and no damage stability (ADN 9.3.1.15 / IGC 2.7 need both before approval). | No wind heel and no damage stability. Both are needed before approval: damage stability by ADN 9.3.1.15 and IGC 2.7, wind heel by the IS Code 2008 weather criterion (Part A 2.3). | changed |
| ... | 61617 more changed quantities | | | |

### ticket/421-one-air-draft-check (2026-10-21)

Between `main aa5fe5a` and `this branch ff3cea1`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep optional air_draft_limit_m | `checks[10].name` | Stability — ballast, departure | Stability — ballast, arrival | changed |
| sweep optional air_draft_limit_m | `checks[11].message` | GM 8.30 m (fluid), max GZ 2.41 m at 26° | GM 26.27 m (fluid), max GZ 4.01 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| sweep optional air_draft_limit_m | `checks[11].name` | Stability — ballast, arrival | Stability — lightship, no ballast | changed |
| sweep optional air_draft_limit_m | `checks[11].ok` | True | False | changed |
| sweep optional air_draft_limit_m | `checks[12].message` | GM 26.27 m (fluid), max GZ 4.01 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | absent | changed |
| sweep optional air_draft_limit_m | `checks[12].name` | Stability — lightship, no ballast | absent | changed |
| sweep optional air_draft_limit_m | `checks[12].ok` | False | absent | changed |
| sweep optional air_draft_limit_m | `checks[12].severity` | warning | absent | changed |
| sweep optional air_draft_limit_m | `checks[7].message` | 4.92 m vs limit 6.00 m | GM 2.79 m (fluid), max GZ 0.17 m at 6° — fails: Area 0–30° 0.021 < 0.055, Area 0–40° -0.024 < 0.09, Area 30–40° -0.046 < 0.03, GZ at ≥ 30° -0.174 < 0.2, Angle of max GZ 6.000 < 25.0 | changed |
| sweep optional air_draft_limit_m | `checks[7].name` | Air draft (empty, governing) | Stability — full load, departure | changed |
| sweep optional air_draft_limit_m | `checks[7].ok` | True | False | changed |
| sweep optional air_draft_limit_m | `checks[7].severity` | absent | warning | changed |
| sweep optional air_draft_limit_m | `checks[8].name` | Stability — full load, departure | Stability — full load, arrival | changed |
| sweep optional air_draft_limit_m | `checks[9].message` | GM 2.79 m (fluid), max GZ 0.17 m at 6° — fails: Area 0–30° 0.021 < 0.055, Area 0–40° -0.024 < 0.09, Area 30–40° -0.046 < 0.03, GZ at ≥ 30° -0.174 < 0.2, Angle of max GZ 6.000 < 25.0 | GM 8.30 m (fluid), max GZ 2.41 m at 26° | changed |
| sweep optional air_draft_limit_m | `checks[9].name` | Stability — full load, arrival | Stability — ballast, departure | changed |
| sweep optional air_draft_limit_m | `checks[9].ok` | False | True | changed |
| sweep optional vessel_class | `checks[15].message` | 7.23 m vs limit 5.25 m | GM 1.81 m (fluid), max GZ 0.79 m at 30° | changed |
| sweep optional vessel_class | `checks[15].name` | Air draft (empty, governing) | Stability — full load, departure | changed |
| sweep optional vessel_class | `checks[15].ok` | False | True | changed |
| sweep optional vessel_class | `checks[15].severity` | absent | warning | changed |
| sweep optional vessel_class | `checks[16].message` | GM 1.81 m (fluid), max GZ 0.79 m at 30° | GM 1.81 m (fluid), max GZ 0.80 m at 30° | changed |
| sweep optional vessel_class | `checks[16].name` | Stability — full load, departure | Stability — full load, arrival | changed |
| sweep optional vessel_class | `checks[17].message` | GM 1.81 m (fluid), max GZ 0.80 m at 30° | GM 3.70 m (fluid), max GZ 1.95 m at 37° | changed |
| sweep optional vessel_class | `checks[17].name` | Stability — full load, arrival | Stability — ballast, departure | changed |
| sweep optional vessel_class | `checks[18].message` | GM 3.70 m (fluid), max GZ 1.95 m at 37° | Ballast, departure: no ballast plan meets every criterion, even with every ballast tank full. | changed |
| sweep optional vessel_class | `checks[18].name` | Stability — ballast, departure | Ballast plan | changed |
| sweep optional vessel_class | `checks[18].ok` | True | False | changed |
| sweep optional vessel_class | `checks[19].message` | Ballast, departure: no ballast plan meets every criterion, even with every ballast tank full. | Ballast, departure: air draft 5.59 m is above the limit. | changed |
| sweep optional vessel_class | `checks[19].name` | Ballast plan | Air draft | changed |
| sweep optional vessel_class | `checks[20].message` | Ballast, departure: air draft 5.59 m is above the limit. | GM 3.71 m (fluid), max GZ 1.95 m at 36° | changed |
| sweep optional vessel_class | `checks[20].name` | Air draft | Stability — ballast, arrival | changed |
| sweep optional vessel_class | `checks[20].ok` | False | True | changed |
| sweep optional vessel_class | `checks[21].message` | GM 3.71 m (fluid), max GZ 1.95 m at 36° | Ballast, arrival: no ballast plan meets every criterion, even with every ballast tank full. | changed |
| sweep optional vessel_class | `checks[21].name` | Stability — ballast, arrival | Ballast plan | changed |
| sweep optional vessel_class | `checks[21].ok` | True | False | changed |
| sweep optional vessel_class | `checks[22].message` | Ballast, arrival: no ballast plan meets every criterion, even with every ballast tank full. | Ballast, arrival: air draft 5.61 m is above the limit. | changed |
| sweep optional vessel_class | `checks[22].name` | Ballast plan | Air draft | changed |
| sweep optional vessel_class | `checks[23].message` | Ballast, arrival: air draft 5.61 m is above the limit. | absent | changed |
| sweep optional vessel_class | `checks[23].name` | Air draft | absent | changed |
| sweep optional vessel_class | `checks[23].ok` | False | absent | changed |
| ... | 26 more changed quantities | | | |

### ticket/415-dry-bulk-gm (2026-10-21)

Between `main b1e9324` and `this branch dfc9420`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `checks[10].message` | absent | GM 15.42 m (fluid), max GZ 2.76 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[10].name` | absent | Stability — lightship, no ballast | changed |
| calibration amaggi-box-2000 | `checks[10].ok` | absent | False | changed |
| calibration amaggi-box-2000 | `checks[10].severity` | absent | warning | changed |
| calibration amaggi-box-2000 | `checks[5].message` | GM 1.38 m (fluid), max GZ 0.23 m at 13° — fails: Area 0–40° 0.074 < 0.09, Area 30–40° -0.006 < 0.03, GZ at ≥ 30° 0.047 < 0.2, Angle of max GZ 13.000 < 25.0 | intact GM 1.38 m >= 0.15 m at the reported cargo 1665 t, draught 3.56 m (first-order box; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration amaggi-box-2000 | `checks[5].name` | Stability — full load, departure | intact gm at reported cargo | changed |
| calibration amaggi-box-2000 | `checks[5].ok` | False | True | changed |
| calibration amaggi-box-2000 | `checks[6].name` | Stability — full load, arrival | Stability — full load, departure | changed |
| calibration amaggi-box-2000 | `checks[7].message` | GM 6.02 m (fluid), max GZ 1.76 m at 25° | GM 1.38 m (fluid), max GZ 0.23 m at 13° — fails: Area 0–40° 0.074 < 0.09, Area 30–40° -0.006 < 0.03, GZ at ≥ 30° 0.047 < 0.2, Angle of max GZ 13.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[7].name` | Stability — ballast, departure | Stability — full load, arrival | changed |
| calibration amaggi-box-2000 | `checks[7].ok` | True | False | changed |
| calibration amaggi-box-2000 | `checks[8].name` | Stability — ballast, arrival | Stability — ballast, departure | changed |
| calibration amaggi-box-2000 | `checks[9].message` | GM 15.42 m (fluid), max GZ 2.76 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | GM 6.02 m (fluid), max GZ 1.76 m at 25° | changed |
| calibration amaggi-box-2000 | `checks[9].name` | Stability — lightship, no ballast | Stability — ballast, arrival | changed |
| calibration amaggi-box-2000 | `checks[9].ok` | False | True | changed |
| calibration amaggi-box-2000 | `warnings[1]` | absent | Bulk GM is first-order (assumed lightship KG); cargo-shift/angle-of-repose not modelled — confirm with a full intact-stability booklet. | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[10].message` | absent | GM 8.69 m (fluid), max GZ 1.76 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[10].name` | absent | Stability — lightship, no ballast | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[10].ok` | absent | False | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[10].severity` | absent | warning | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[5].message` | GM 0.40 m (fluid), max GZ 0.12 m at 17° — fails: Area 0–30° 0.038 < 0.055, Area 0–40° 0.031 < 0.09, Area 30–40° -0.007 < 0.03, GZ at ≥ 30° 0.024 < 0.2, Angle of max GZ 17.000 < 25.0 | intact GM 0.40 m >= 0.15 m at the reported cargo 897 t, draught 2.74 m (first-order box; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[5].name` | Stability — full load, departure | intact gm at reported cargo | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[5].ok` | False | True | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[6].name` | Stability — full load, arrival | Stability — full load, departure | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[7].message` | GM 3.71 m (fluid), max GZ 1.14 m at 25° | GM 0.40 m (fluid), max GZ 0.12 m at 17° — fails: Area 0–30° 0.038 < 0.055, Area 0–40° 0.031 < 0.09, Area 30–40° -0.007 < 0.03, GZ at ≥ 30° 0.024 < 0.2, Angle of max GZ 17.000 < 25.0 | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[7].name` | Stability — ballast, departure | Stability — full load, arrival | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[7].ok` | True | False | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[8].name` | Stability — ballast, arrival | Stability — ballast, departure | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[9].message` | GM 8.69 m (fluid), max GZ 1.76 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | GM 3.71 m (fluid), max GZ 1.14 m at 25° | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[9].name` | Stability — lightship, no ballast | Stability — ballast, arrival | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[9].ok` | False | True | changed |
| calibration canal-box-200x25x12-pb2230 | `warnings[1]` | absent | Bulk GM is first-order (assumed lightship KG); cargo-shift/angle-of-repose not modelled — confirm with a full intact-stability booklet. | changed |
| calibration canal-box-200x35x12-cby222 | `checks[10].message` | absent | GM 18.57 m (fluid), max GZ 2.97 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| calibration canal-box-200x35x12-cby222 | `checks[10].name` | absent | Stability — lightship, no ballast | changed |
| calibration canal-box-200x35x12-cby222 | `checks[10].ok` | absent | False | changed |
| calibration canal-box-200x35x12-cby222 | `checks[10].severity` | absent | warning | changed |
| calibration canal-box-200x35x12-cby222 | `checks[5].message` | GM 2.09 m (fluid), max GZ 0.49 m at 19° — fails: Angle of max GZ 19.000 < 25.0 | intact GM 2.09 m >= 0.15 m at the reported cargo 1256 t, draught 2.74 m (first-order box; cargo KG of the full hold; KG_light @0.5D) | changed |
| calibration canal-box-200x35x12-cby222 | `checks[5].name` | Stability — full load, departure | intact gm at reported cargo | changed |
| calibration canal-box-200x35x12-cby222 | `checks[5].ok` | False | True | changed |
| calibration canal-box-200x35x12-cby222 | `checks[6].name` | Stability — full load, arrival | Stability — full load, departure | changed |
| ... | 1102 more changed quantities | | | |

### ticket/426-part3-default-conditions (2026-10-21)

Between `main 01f2a10` and `this branch 7b56c5f`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `checks[5].message` | absent | GM 1.38 m (fluid), max GZ 0.23 m at 13° — fails: Area 0–40° 0.074 < 0.09, Area 30–40° -0.006 < 0.03, GZ at ≥ 30° 0.047 < 0.2, Angle of max GZ 13.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[5].name` | absent | Stability — full load, departure | changed |
| calibration amaggi-box-2000 | `checks[5].ok` | absent | False | changed |
| calibration amaggi-box-2000 | `checks[5].severity` | absent | warning | changed |
| calibration amaggi-box-2000 | `checks[6].message` | absent | GM 1.38 m (fluid), max GZ 0.23 m at 13° — fails: Area 0–40° 0.074 < 0.09, Area 30–40° -0.006 < 0.03, GZ at ≥ 30° 0.047 < 0.2, Angle of max GZ 13.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[6].name` | absent | Stability — full load, arrival | changed |
| calibration amaggi-box-2000 | `checks[6].ok` | absent | False | changed |
| calibration amaggi-box-2000 | `checks[6].severity` | absent | warning | changed |
| calibration amaggi-box-2000 | `checks[7].message` | absent | GM 6.02 m (fluid), max GZ 1.76 m at 25° | changed |
| calibration amaggi-box-2000 | `checks[7].name` | absent | Stability — ballast, departure | changed |
| calibration amaggi-box-2000 | `checks[7].ok` | absent | True | changed |
| calibration amaggi-box-2000 | `checks[7].severity` | absent | warning | changed |
| calibration amaggi-box-2000 | `checks[8].message` | absent | GM 6.02 m (fluid), max GZ 1.76 m at 25° | changed |
| calibration amaggi-box-2000 | `checks[8].name` | absent | Stability — ballast, arrival | changed |
| calibration amaggi-box-2000 | `checks[8].ok` | absent | True | changed |
| calibration amaggi-box-2000 | `checks[8].severity` | absent | warning | changed |
| calibration amaggi-box-2000 | `checks[9].message` | absent | GM 15.42 m (fluid), max GZ 2.76 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| calibration amaggi-box-2000 | `checks[9].name` | absent | Stability — lightship, no ballast | changed |
| calibration amaggi-box-2000 | `checks[9].ok` | absent | False | changed |
| calibration amaggi-box-2000 | `checks[9].severity` | absent | warning | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_capacity_m3` | absent | 1287.5044664 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_capacity_t` | absent | 1287.5044664 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tank_count` | absent | 6 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[0].capacity_m3` | absent | 320.919456 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[0].capacity_t` | absent | 320.919456 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[0].kind` | absent | double_bottom_ballast | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[0].lcg_m` | absent | 28.564 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[0].name` | absent | DB1P | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[0].side` | absent | port | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[0].tcg_m` | absent | -2.6675 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[0].vcg_m` | absent | 0.6 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[1].capacity_m3` | absent | 320.919456 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[1].capacity_t` | absent | 320.919456 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[1].kind` | absent | double_bottom_ballast | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[1].lcg_m` | absent | 28.564 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[1].name` | absent | DB1S | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[1].side` | absent | starboard | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[1].tcg_m` | absent | 2.6675 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[1].vcg_m` | absent | 0.6 | changed |
| calibration amaggi-box-2000 | `loading_conditions.ballast_tanks[2].capacity_m3` | absent | 153.89296 | changed |
| ... | 287251 more changed quantities | | | |

### ticket/416-ld-inner-diameter (2026-10-21)

Between `main 97f7d80` and `this branch f465131`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[21].message` | tank length 28.44 m / outer diameter 6.85 m = 4.15 <= 7.0 | tank length 28.44 m / inner diameter 6.80 m = 4.18 <= 7.0 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[22].message` | tank length 49.44 m / outer diameter 10.12 m = 4.89 <= 7.0 | tank length 49.44 m / inner diameter 10.04 m = 4.92 <= 7.0 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[21].message` | tank length 49.44 m / outer diameter 7.25 m = 6.82 <= 7.0 | tank length 49.44 m / inner diameter 7.20 m = 6.87 <= 7.0 | changed |
| sweep default depth gas 90x14 | `checks[21].message` | tank length 25.89 m / outer diameter 9.91 m = 2.61 <= 7.0 | tank length 25.89 m / inner diameter 9.23 m = 2.81 <= 7.0 | changed |
| sweep gas IGC_2G 60x10 | `checks[21].message` | tank length 12.65 m / outer diameter 8.40 m = 1.51 <= 7.0 | tank length 12.65 m / inner diameter 8.34 m = 1.52 <= 7.0 | changed |
| sweep gas IGC_2G 90x14 | `checks[21].message` | tank length 27.65 m / outer diameter 8.20 m = 3.37 <= 7.0 | tank length 27.65 m / inner diameter 8.14 m = 3.40 <= 7.0 | changed |
| sweep gas IGC_2G_EXACT 60x10 | `checks[21].message` | tank length 12.65 m / outer diameter 8.40 m = 1.51 <= 7.0 | tank length 12.65 m / inner diameter 8.34 m = 1.52 <= 7.0 | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[21].message` | tank length 27.65 m / outer diameter 8.20 m = 3.37 <= 7.0 | tank length 27.65 m / inner diameter 8.14 m = 3.40 <= 7.0 | changed |
| sweep gas cargo LNG | `checks[21].message` | tank length 27.65 m / outer diameter 8.89 m = 3.11 <= 7.0 | tank length 27.65 m / inner diameter 8.21 m = 3.37 <= 7.0 | changed |
| sweep gas cargo LNG pushed | `checks[12].message` | tank length 36.45 m / outer diameter 11.79 m = 3.09 <= 7.0 | tank length 36.45 m / inner diameter 11.11 m = 3.28 <= 7.0 | changed |
| sweep gas cargo LNG_ethane | `checks[21].message` | tank length 27.65 m / outer diameter 8.89 m = 3.11 <= 7.0 | tank length 27.65 m / inner diameter 8.21 m = 3.37 <= 7.0 | changed |
| sweep gas cargo LNG_ethane pushed | `checks[12].message` | tank length 36.45 m / outer diameter 10.79 m = 3.38 <= 7.0 | tank length 36.45 m / inner diameter 10.11 m = 3.60 <= 7.0 | changed |
| sweep gas cargo LPG_butane | `checks[21].message` | tank length 27.65 m / outer diameter 8.20 m = 3.37 <= 7.0 | tank length 27.65 m / inner diameter 8.14 m = 3.40 <= 7.0 | changed |
| sweep gas cargo LPG_butane pushed | `checks[12].message` | tank length 36.45 m / outer diameter 9.11 m = 4.00 <= 7.0 | tank length 36.45 m / inner diameter 9.04 m = 4.03 <= 7.0 | changed |
| sweep gas cargo LPG_mix | `checks[21].message` | tank length 27.65 m / outer diameter 8.20 m = 3.37 <= 7.0 | tank length 27.65 m / inner diameter 8.14 m = 3.40 <= 7.0 | changed |
| sweep gas cargo LPG_mix pushed | `checks[12].message` | tank length 36.45 m / outer diameter 9.11 m = 4.00 <= 7.0 | tank length 36.45 m / inner diameter 9.04 m = 4.03 <= 7.0 | changed |
| sweep gas cargo LPG_propane | `checks[21].message` | tank length 27.65 m / outer diameter 8.20 m = 3.37 <= 7.0 | tank length 27.65 m / inner diameter 8.14 m = 3.40 <= 7.0 | changed |
| sweep gas cargo LPG_propane pushed | `checks[12].message` | tank length 36.45 m / outer diameter 9.11 m = 4.00 <= 7.0 | tank length 36.45 m / inner diameter 9.04 m = 4.03 <= 7.0 | changed |
| sweep gas carriage LPG_butane fully_pressurised | `checks[21].message` | tank length 37.25 m / outer diameter 7.64 m = 4.87 <= 7.0 | tank length 37.25 m / inner diameter 7.59 m = 4.91 <= 7.0 | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[21].message` | tank length 37.25 m / outer diameter 8.04 m = 4.63 <= 7.0 | tank length 37.25 m / inner diameter 7.63 m = 4.89 <= 7.0 | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[21].message` | tank length 37.25 m / outer diameter 8.04 m = 4.63 <= 7.0 | tank length 37.25 m / inner diameter 7.61 m = 4.90 <= 7.0 | changed |
| sweep gas carriage LPG_mix fully_pressurised | `checks[21].message` | tank length 37.25 m / outer diameter 7.64 m = 4.87 <= 7.0 | tank length 37.25 m / inner diameter 7.59 m = 4.91 <= 7.0 | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[21].message` | tank length 37.25 m / outer diameter 8.04 m = 4.63 <= 7.0 | tank length 37.25 m / inner diameter 7.63 m = 4.89 <= 7.0 | changed |
| sweep gas carriage LPG_mix semi_pressurised | `checks[21].message` | tank length 37.25 m / outer diameter 8.04 m = 4.63 <= 7.0 | tank length 37.25 m / inner diameter 7.61 m = 4.90 <= 7.0 | changed |
| sweep gas carriage LPG_propane fully_pressurised | `checks[21].message` | tank length 37.25 m / outer diameter 7.64 m = 4.87 <= 7.0 | tank length 37.25 m / inner diameter 7.59 m = 4.91 <= 7.0 | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[21].message` | tank length 37.25 m / outer diameter 8.04 m = 4.63 <= 7.0 | tank length 37.25 m / inner diameter 7.63 m = 4.89 <= 7.0 | changed |
| sweep gas carriage LPG_propane semi_pressurised | `checks[21].message` | tank length 37.25 m / outer diameter 8.04 m = 4.63 <= 7.0 | tank length 37.25 m / inner diameter 7.61 m = 4.90 <= 7.0 | changed |
| sweep gas carries nothing (draught limit) | `checks[22].message` | tank length 27.65 m / outer diameter 8.20 m = 3.37 <= 7.0 | tank length 27.65 m / inner diameter 8.14 m = 3.40 <= 7.0 | changed |
| sweep gas channel 60x10 | `checks[12].message` | tank length 23.05 m / outer diameter 8.05 m = 2.86 <= 7.0 | tank length 23.05 m / inner diameter 7.38 m = 3.13 <= 7.0 | changed |
| sweep gas channel 90x14 | `checks[12].message` | tank length 36.85 m / outer diameter 10.79 m = 3.42 <= 7.0 | tank length 36.85 m / inner diameter 10.11 m = 3.65 <= 7.0 | changed |
| sweep gas passes all checks IGC_2G 110x11.4 | `checks[21].message` | tank length 37.25 m / outer diameter 7.64 m = 4.87 <= 7.0 | tank length 37.25 m / inner diameter 7.59 m = 4.91 <= 7.0 | changed |
| sweep gas passes all checks IGC_2G_EXACT 80x14 | `checks[21].message` | tank length 23.45 m / outer diameter 5.70 m = 4.11 <= 7.0 | tank length 23.45 m / inner diameter 5.66 m = 4.15 <= 7.0 | changed |
| sweep gas tank longer than 7 diameters IGC_2G 200x12 | `checks[22].message` | tank length 82.65 m / outer diameter 9.58 m = 8.63 <= 7.0 | tank length 82.65 m / inner diameter 8.90 m = 9.29 <= 7.0 | changed |
| sweep gas wide hull IGC_2G 110x24 | `checks[22].message` | tank length 38.80 m / outer diameter 9.94 m = 3.91 <= 7.0 | tank length 38.80 m / inner diameter 9.26 m = 4.19 <= 7.0 | changed |
| sweep gas wide hull IGC_2G_EXACT 110x24 | `checks[22].message` | tank length 38.80 m / outer diameter 9.94 m = 3.91 <= 7.0 | tank length 38.80 m / inner diameter 9.26 m = 4.19 <= 7.0 | changed |
| sweep optional accommodation_unit_count | `checks[21].message` | tank length 37.25 m / outer diameter 7.64 m = 4.87 <= 7.0 | tank length 37.25 m / inner diameter 7.59 m = 4.91 <= 7.0 | changed |
| sweep optional battery_rate_per_kwh | `checks[21].message` | tank length 37.25 m / outer diameter 7.64 m = 4.87 <= 7.0 | tank length 37.25 m / inner diameter 7.59 m = 4.91 <= 7.0 | changed |
| sweep optional battery_unit_count | `checks[21].message` | tank length 37.25 m / outer diameter 7.64 m = 4.87 <= 7.0 | tank length 37.25 m / inner diameter 7.59 m = 4.91 <= 7.0 | changed |
| sweep optional cargo_system_lump | `checks[21].message` | tank length 37.25 m / outer diameter 7.64 m = 4.87 <= 7.0 | tank length 37.25 m / inner diameter 7.59 m = 4.91 <= 7.0 | changed |
| sweep optional delivery_lump | `checks[21].message` | tank length 37.25 m / outer diameter 7.64 m = 4.87 <= 7.0 | tank length 37.25 m / inner diameter 7.59 m = 4.91 <= 7.0 | changed |
| ... | 49 more changed quantities | | | |

### ticket/399-400-resistance-labels (2026-10-21)

Between `main 9980d3c` and `this branch 83ea31a`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep box self-propelled 60x10 | `checks[10].message` | 2 x 1.31 m engines abreast need 5.62 m across a 10.00 m beam | 2 x 1.32 m engines abreast need 5.65 m across a 10.00 m beam | changed |
| sweep box self-propelled 60x10 | `checks[11].message` | engine 1.23 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 4.50 m | engine 1.24 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 4.50 m | changed |
| sweep box self-propelled 60x10 | `checks[3].message` | freeboard 2.14 m >= required 0.3 m | freeboard 2.13 m >= required 0.3 m | changed |
| sweep hopper 60x10 | `checks[10].message` | 2 x 1.31 m engines abreast need 5.62 m across a 10.00 m beam | 2 x 1.32 m engines abreast need 5.65 m across a 10.00 m beam | changed |
| sweep hopper 60x10 | `checks[11].message` | engine 1.23 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 4.50 m | engine 1.24 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 4.50 m | changed |
| sweep box self-propelled 60x10 | `stern_block_mass.items[10].mass_t` | 0.508848855467 | 0.523200836184 | +2.82 % |
| sweep box self-propelled 60x10 | `stern_block_mass.items[8].mass_t` | 1.01769771093 | 1.04640167237 | +2.82 % |
| sweep hopper 60x10 | `stern_block_mass.items[10].mass_t` | 0.508848855467 | 0.523200836184 | +2.82 % |
| sweep hopper 60x10 | `stern_block_mass.items[8].mass_t` | 1.01769771093 | 1.04640167237 | +2.82 % |
| sweep box self-propelled 60x10 | `powering.installed_power_kw` | 508.848855467 | 523.200836184 | +2.82 % |
| sweep hopper 60x10 | `powering.installed_power_kw` | 508.848855467 | 523.200836184 | +2.82 % |
| sweep box self-propelled 60x10 | `stern_block_mass.items[7].mass_t` | 2.49335939179 | 2.5636840973 | +2.82 % |
| sweep hopper 60x10 | `stern_block_mass.items[7].mass_t` | 2.49335939179 | 2.5636840973 | +2.82 % |
| sweep box self-propelled 60x10 | `powering.environments[0].fuel_kg_per_h` | 71.5188254959 | 73.5086501428 | +2.78 % |
| sweep box self-propelled 60x10 | `powering.environments[0].power_at_service_kw` | 366.763207671 | 376.96743663 | +2.78 % |
| sweep hopper 60x10 | `powering.environments[0].power_at_service_kw` | 340.766331966 | 350.206876415 | +2.77 % |
| sweep hopper 60x10 | `powering.environments[0].fuel_kg_per_h` | 66.4494347334 | 68.2903409009 | +2.77 % |
| sweep gas IGC_2G 60x10 | `stern_block_mass.items[8].mass_t` | 1.97774040955 | 2.03008023023 | +2.65 % |
| sweep gas IGC_2G_EXACT 60x10 | `stern_block_mass.items[8].mass_t` | 1.97774040955 | 2.03008023023 | +2.65 % |
| sweep gas IGC_2G 60x10 | `stern_block_mass.items[6].mass_t` | 0.41202925199 | 0.422933381298 | +2.65 % |
| sweep gas IGC_2G_EXACT 60x10 | `stern_block_mass.items[6].mass_t` | 0.41202925199 | 0.422933381298 | +2.65 % |
| sweep gas IGC_2G 60x10 | `stern_block_mass.items[10].mass_t` | 0.329623401592 | 0.338346705038 | +2.65 % |
| sweep gas IGC_2G_EXACT 60x10 | `stern_block_mass.items[10].mass_t` | 0.329623401592 | 0.338346705038 | +2.65 % |
| sweep gas IGC_2G 60x10 | `powering.installed_power_kw` | 329.623401592 | 338.346705038 | +2.65 % |
| sweep gas IGC_2G_EXACT 60x10 | `powering.installed_power_kw` | 329.623401592 | 338.346705038 | +2.65 % |
| sweep gas IGC_2G 60x10 | `powering.environments[0].power_at_service_kw` | 218.405808977 | 224.127182331 | +2.62 % |
| sweep gas IGC_2G_EXACT 60x10 | `powering.environments[0].power_at_service_kw` | 218.405808977 | 224.127182331 | +2.62 % |
| sweep hopper 60x10 | `curves[0].points[17].kw` | 246.341894586 | 252.576008101 | +2.53 % |
| sweep hopper 60x10 | `curves[0].points[17].fuel_lph` | 56.8481295199 | 58.2867711003 | +2.53 % |
| sweep box self-propelled 60x10 | `curves[0].points[17].fuel_lph` | 60.7923600013 | 62.3306586724 | +2.53 % |
| sweep box self-propelled 60x10 | `curves[0].points[17].kw` | 263.433560006 | 270.099520914 | +2.53 % |
| sweep gas IGC_2G 60x10 | `curves[0].points[17].fuel_lph` | 58.8875771528 | 60.3772602403 | +2.53 % |
| sweep gas IGC_2G_EXACT 60x10 | `curves[0].points[17].fuel_lph` | 58.8875771528 | 60.3772602403 | +2.53 % |
| sweep gas IGC_2G 60x10 | `curves[0].points[17].kw` | 255.179500995 | 261.634794374 | +2.53 % |
| sweep gas IGC_2G_EXACT 60x10 | `curves[0].points[17].kw` | 255.179500995 | 261.634794374 | +2.53 % |
| sweep hopper 60x10 | `curves[0].points[18].kw` | 285.617550949 | 292.838451244 | +2.53 % |
| sweep hopper 60x10 | `curves[0].points[18].fuel_lph` | 65.9117425268 | 67.5781041333 | +2.53 % |
| sweep box self-propelled 60x10 | `curves[0].points[18].kw` | 305.434235509 | 313.155338786 | +2.53 % |
| sweep box self-propelled 60x10 | `curves[0].points[18].fuel_lph` | 70.4848235789 | 72.266616643 | +2.53 % |
| sweep gas IGC_2G 60x10 | `curves[0].points[18].kw` | 295.86418603 | 303.341273592 | +2.53 % |
| ... | 799 more changed quantities | | | |

### ticket/396-397-confined-water (2026-10-21)

Between `main 2a763b5` and `this branch ff452b9`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep box channel 60x10 | `curves[0].points[14].fuel_lph` | 58.2057232944 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[14].kn` | 8 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[14].kw` | 252.224800942 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[14].squat_limited` | False | absent | changed |
| sweep box channel 60x10 | `curves[0].points[14].squat_m` | 0.609701277408 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[15].fuel_lph` | 72.7498621271 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[15].kn` | 8.5 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[15].kw` | 315.249402551 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[15].squat_limited` | True | absent | changed |
| sweep box channel 60x10 | `curves[0].points[15].squat_m` | 0.712973679425 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[16].fuel_lph` | 90.2406511809 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[16].kn` | 9 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[16].kw` | 391.042821784 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[16].squat_limited` | True | absent | changed |
| sweep box channel 60x10 | `curves[0].points[16].squat_m` | 0.832181363152 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[17].fuel_lph` | 108.287106709 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[17].kn` | 9.5 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[17].kw` | 469.24412907 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[17].squat_limited` | True | absent | changed |
| sweep box channel 60x10 | `curves[0].points[17].squat_m` | 0.971295867379 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[18].fuel_lph` | 131.291188892 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[18].kn` | 10 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[18].kw` | 568.928485197 | absent | changed |
| sweep box channel 60x10 | `curves[0].points[18].squat_limited` | True | absent | changed |
| sweep box channel 60x10 | `curves[0].points[18].squat_m` | 1.13608981891 | absent | changed |
| sweep box channel 90x14 | `curves[0].points[12].fuel_lph` | 62.5910933648 | absent | changed |
| sweep box channel 90x14 | `curves[0].points[12].kn` | 7 | absent | changed |
| sweep box channel 90x14 | `curves[0].points[12].kw` | 271.228071247 | absent | changed |
| sweep box channel 90x14 | `curves[0].points[12].squat_limited` | False | absent | changed |
| sweep box channel 90x14 | `curves[0].points[12].squat_m` | 0.542529253467 | absent | changed |
| sweep box channel 90x14 | `curves[0].points[13].fuel_lph` | 79.5695628641 | absent | changed |
| sweep box channel 90x14 | `curves[0].points[13].kn` | 7.5 | absent | changed |
| sweep box channel 90x14 | `curves[0].points[13].kw` | 344.801439078 | absent | changed |
| sweep box channel 90x14 | `curves[0].points[13].squat_limited` | False | absent | changed |
| sweep box channel 90x14 | `curves[0].points[13].squat_m` | 0.626248451721 | absent | changed |
| sweep box channel 90x14 | `curves[0].points[14].fuel_lph` | 100.155490398 | absent | changed |
| sweep box channel 90x14 | `curves[0].points[14].kn` | 8 | absent | changed |
| sweep box channel 90x14 | `curves[0].points[14].kw` | 434.007125058 | absent | changed |
| sweep box channel 90x14 | `curves[0].points[14].squat_limited` | True | absent | changed |
| sweep box channel 90x14 | `curves[0].points[14].squat_m` | 0.716219943939 | absent | changed |
| ... | 649 more changed quantities | | | |

### ticket/354-blind-distance (2026-10-21)

Between `main c9584a2` and `this branch 34e1488`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 1 (88x16.3) | `checks[10].message` | raised eye 7.45 m >= obstruction 6.80 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | 2 x 1.58 m engines abreast need 6.16 m across a 16.30 m beam | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[10].name` | wheelhouse sees over cargo | machinery fits beam | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[11].message` | 2 x 1.58 m engines abreast need 6.16 m across a 16.30 m beam | engine 1.48 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 5.80 m | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[11].name` | machinery fits beam | machinery fits under deck | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[11].severity` | error | warning | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[12].message` | engine 1.48 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 5.80 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 1.53 m of 6.00 m | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[12].name` | machinery fits under deck | wheelhouse sees over cargo | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[12].severity` | warning | error | changed |
| sweep CN-derived bulk 1 (88x16.3) | `sightline.blind_distance_laden_m` | absent | 35.5885251121 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `sightline.blind_distance_light_m` | absent | 250 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `sightline.eye_raised_m` | absent | 8.97752652034 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `sightline.floor_raised_m` | absent | 7.32752652034 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `sightline.lift_enough` | absent | True | changed |
| sweep CN-derived bulk 1 (88x16.3) | `sightline.lift_needed_m` | absent | 1.52752652034 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `sightline.lift_used_m` | absent | 1.52752652034 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `sightline.limit_m` | absent | 250 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `sightline.method` | absent | blind_distance | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[10].message` | raised eye 7.45 m >= obstruction 6.80 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | 2 x 1.76 m engines abreast need 6.52 m across a 16.30 m beam | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[10].name` | wheelhouse sees over cargo | machinery fits beam | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[11].message` | 2 x 1.76 m engines abreast need 6.52 m across a 16.30 m beam | engine 1.65 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 5.80 m | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[11].name` | machinery fits beam | machinery fits under deck | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[11].severity` | error | warning | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[12].message` | engine 1.65 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 5.80 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 2.36 m of 6.00 m | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[12].name` | machinery fits under deck | wheelhouse sees over cargo | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[12].severity` | warning | error | changed |
| sweep CN-derived bulk 2 (130x16.3) | `sightline.blind_distance_laden_m` | absent | 32.4072853299 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `sightline.blind_distance_light_m` | absent | 250 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `sightline.eye_raised_m` | absent | 9.80606971828 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `sightline.floor_raised_m` | absent | 8.15606971828 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `sightline.lift_enough` | absent | True | changed |
| sweep CN-derived bulk 2 (130x16.3) | `sightline.lift_needed_m` | absent | 2.35606971828 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `sightline.lift_used_m` | absent | 2.35606971828 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `sightline.limit_m` | absent | 250 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `sightline.method` | absent | blind_distance | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[10].message` | raised eye 7.45 m >= obstruction 6.80 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | 2 x 1.78 m engines abreast need 6.57 m across a 17.20 m beam | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[10].name` | wheelhouse sees over cargo | machinery fits beam | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[11].message` | 2 x 1.78 m engines abreast need 6.57 m across a 17.20 m beam | engine 1.67 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 5.80 m | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[11].name` | machinery fits beam | machinery fits under deck | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[11].severity` | error | warning | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[12].message` | engine 1.67 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 5.80 m | blind distance ahead of the bow 250.0 m <= 250 m, light (ES-TRIN 7.02(2)); lift used 2.32 m of 6.00 m | changed |
| ... | 23499 more changed quantities | | | |

### ticket/426-conditions (2026-10-21)

Between `main b0c1e32` and `this branch 2ef061a`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep optional ballast_plan | `checks[5].message` | absent | GM 2.79 m (fluid), max GZ 0.17 m at 6° — fails: Area 0–30° 0.021 < 0.055, Area 0–40° -0.024 < 0.09, Area 30–40° -0.046 < 0.03, GZ at ≥ 30° -0.174 < 0.2, Angle of max GZ 6.000 < 25.0 | changed |
| sweep optional ballast_plan | `checks[5].name` | absent | Stability — full load, departure | changed |
| sweep optional ballast_plan | `checks[5].ok` | absent | False | changed |
| sweep optional ballast_plan | `checks[5].severity` | absent | warning | changed |
| sweep optional ballast_plan | `checks[6].message` | absent | GM 2.79 m (fluid), max GZ 0.17 m at 6° — fails: Area 0–30° 0.021 < 0.055, Area 0–40° -0.024 < 0.09, Area 30–40° -0.046 < 0.03, GZ at ≥ 30° -0.174 < 0.2, Angle of max GZ 6.000 < 25.0 | changed |
| sweep optional ballast_plan | `checks[6].name` | absent | Stability — full load, arrival | changed |
| sweep optional ballast_plan | `checks[6].ok` | absent | False | changed |
| sweep optional ballast_plan | `checks[6].severity` | absent | warning | changed |
| sweep optional ballast_plan | `checks[7].message` | absent | GM 6.68 m (fluid), max GZ 2.27 m at 26° | changed |
| sweep optional ballast_plan | `checks[7].name` | absent | Stability — ballast, departure | changed |
| sweep optional ballast_plan | `checks[7].ok` | absent | True | changed |
| sweep optional ballast_plan | `checks[7].severity` | absent | warning | changed |
| sweep optional ballast_plan | `checks[8].message` | absent | GM 6.80 m (fluid), max GZ 2.87 m at 34° | changed |
| sweep optional ballast_plan | `checks[8].name` | absent | Stability — ballast, arrival | changed |
| sweep optional ballast_plan | `checks[8].ok` | absent | True | changed |
| sweep optional ballast_plan | `checks[8].severity` | absent | warning | changed |
| sweep optional ballast_plan | `checks[9].message` | absent | GM 26.27 m (fluid), max GZ 4.01 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | changed |
| sweep optional ballast_plan | `checks[9].name` | absent | Stability — lightship, no ballast | changed |
| sweep optional ballast_plan | `checks[9].ok` | absent | False | changed |
| sweep optional ballast_plan | `checks[9].severity` | absent | warning | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_capacity_m3` | absent | 2322.72 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_capacity_t` | absent | 2322.72 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tank_count` | absent | 6 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[0].capacity_m3` | absent | 661.92 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[0].capacity_t` | absent | 661.92 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[0].kind` | absent | double_bottom_ballast | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[0].lcg_m` | absent | 42.9 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[0].name` | absent | DB1P | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[0].side` | absent | port | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[0].tcg_m` | absent | -3.5 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[0].vcg_m` | absent | 0.6 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[1].capacity_m3` | absent | 661.92 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[1].capacity_t` | absent | 661.92 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[1].kind` | absent | double_bottom_ballast | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[1].lcg_m` | absent | 42.9 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[1].name` | absent | DB1S | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[1].side` | absent | starboard | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[1].tcg_m` | absent | 3.5 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[1].vcg_m` | absent | 0.6 | changed |
| sweep optional ballast_plan | `loading_conditions.ballast_tanks[2].capacity_m3` | absent | 260.04 | changed |
| ... | 7704 more changed quantities | | | |

### 418 (2026-10-21)

Between `main dc0ef3a` and `this branch fcaade0`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| calibration amaggi-box-2000 | `checks[2].message` | cargo zone 50.13 m = LOA 61.0 - bow void 7.33 m - stern void 3.50 m | volume-bound load must float within the moulded depth | changed |
| calibration amaggi-box-2000 | `checks[2].name` | cargo zone positive | not overloaded | changed |
| calibration amaggi-box-2000 | `checks[2].ok` | True | False | changed |
| calibration amaggi-box-2000 | `checks[2].severity` | error | warning | changed |
| calibration amaggi-box-2000 | `checks[3].message` | absent | freeboard 0.00 m >= required 0.3 m | changed |
| calibration amaggi-box-2000 | `checks[3].name` | absent | freeboard ok | changed |
| calibration amaggi-box-2000 | `checks[3].ok` | absent | False | changed |
| calibration amaggi-box-2000 | `checks[3].severity` | absent | warning | changed |
| calibration amaggi-box-2000 | `checks[4].message` | absent | cargo zone 50.13 m = LOA 61.0 - bow void 7.33 m - stern void 3.50 m | changed |
| calibration amaggi-box-2000 | `checks[4].name` | absent | cargo zone positive | changed |
| calibration amaggi-box-2000 | `checks[4].ok` | absent | True | changed |
| calibration amaggi-box-2000 | `checks[4].severity` | absent | error | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[2].message` | cargo zone 51.11 m = LOA 61.0 - bow void 6.35 m - stern void 3.50 m | volume-bound load must float within the moulded depth | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[2].name` | cargo zone positive | not overloaded | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[2].ok` | True | False | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[2].severity` | error | warning | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[3].message` | absent | freeboard 0.00 m >= required 0.3 m | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[3].name` | absent | freeboard ok | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[3].ok` | absent | False | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[3].severity` | absent | warning | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[4].message` | absent | cargo zone 51.11 m = LOA 61.0 - bow void 6.35 m - stern void 3.50 m | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[4].name` | absent | cargo zone positive | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[4].ok` | absent | True | changed |
| calibration canal-box-200x25x12-pb2230 | `checks[4].severity` | absent | error | changed |
| calibration canal-box-200x35x12-cby222 | `checks[2].message` | cargo zone 51.11 m = LOA 61.0 - bow void 6.35 m - stern void 3.50 m | volume-bound load must float within the moulded depth | changed |
| calibration canal-box-200x35x12-cby222 | `checks[2].name` | cargo zone positive | not overloaded | changed |
| calibration canal-box-200x35x12-cby222 | `checks[2].ok` | True | False | changed |
| calibration canal-box-200x35x12-cby222 | `checks[2].severity` | error | warning | changed |
| calibration canal-box-200x35x12-cby222 | `checks[3].message` | absent | freeboard 0.00 m >= required 0.3 m | changed |
| calibration canal-box-200x35x12-cby222 | `checks[3].name` | absent | freeboard ok | changed |
| calibration canal-box-200x35x12-cby222 | `checks[3].ok` | absent | False | changed |
| calibration canal-box-200x35x12-cby222 | `checks[3].severity` | absent | warning | changed |
| calibration canal-box-200x35x12-cby222 | `checks[4].message` | absent | cargo zone 51.11 m = LOA 61.0 - bow void 6.35 m - stern void 3.50 m | changed |
| calibration canal-box-200x35x12-cby222 | `checks[4].name` | absent | cargo zone positive | changed |
| calibration canal-box-200x35x12-cby222 | `checks[4].ok` | absent | True | changed |
| calibration canal-box-200x35x12-cby222 | `checks[4].severity` | absent | error | changed |
| calibration canal-box-200x35x12-imt201 | `checks[2].message` | cargo zone 51.11 m = LOA 61.0 - bow void 6.35 m - stern void 3.50 m | volume-bound load must float within the moulded depth | changed |
| calibration canal-box-200x35x12-imt201 | `checks[2].name` | cargo zone positive | not overloaded | changed |
| calibration canal-box-200x35x12-imt201 | `checks[2].ok` | True | False | changed |
| calibration canal-box-200x35x12-imt201 | `checks[2].severity` | error | warning | changed |
| ... | 7628 more changed quantities | | | |

### ticket/353-powering (2026-10-21)

Between `main ead175a` and `this branch 416db8a`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 1 (88x16.3) | `checks[10].message` | absent | engine 1.48 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 5.80 m | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[10].name` | absent | machinery fits under deck | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[10].ok` | absent | True | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[10].severity` | absent | warning | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[11].message` | absent | hopper intact GM 3.67 m >= 0.15 m (first-order; KG_light @0.5D) | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[11].name` | absent | gm positive | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[11].ok` | absent | True | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[11].severity` | absent | warning | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[9].message` | hopper intact GM 3.67 m >= 0.15 m (first-order; KG_light @0.5D) | 2 x 1.58 m engines abreast need 6.16 m across a 16.30 m beam | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[9].name` | gm positive | machinery fits beam | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[9].severity` | warning | error | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.battery_energy_kwh` | absent | none | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.bollard_pull_t` | absent | 29.1057616709 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.design_speed_kn` | absent | 9.7 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.environments[0].energy_per_trip_kwh` | absent | none | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.environments[0].fuel_kg_per_h` | absent | 137.431542742 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.environments[0].name` | absent | Deep water | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.environments[0].power_at_service_kw` | absent | 704.777142267 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.environments[0].service_speed_kn` | absent | 9.5 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.installed_power_kw` | absent | 888.507056199 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.installed_power_sized` | absent | True | changed |
| sweep CN-derived bulk 1 (88x16.3) | `powering.margin` | absent | 1.2 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[10].kcg_m` | absent | 1.2 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[10].label` | absent | small items | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[10].lcg_m` | absent | 6.69341118947 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[10].mass_t` | absent | 0.888507056199 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[11].kcg_m` | absent | 1.2 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[11].label` | absent | piping and cabling | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[11].lcg_m` | absent | 6.69341118947 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[11].mass_t` | absent | 5.2212676405 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[7].label` | bow thruster | engines | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[8].label` | piping and cabling | gearboxes | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[9].kcg_m` | absent | 1 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[9].label` | absent | bow thruster | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[9].lcg_m` | absent | 78.72 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[9].mass_t` | absent | 3.66374448 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `warnings[0]` | The installed power is not sized yet, so the engines and their room are not in the stern block; type an installed power to place them. | Bulk GM is first-order (assumed lightship KG); cargo-shift/angle-of-repose not modelled — confirm with a full intact-stability booklet. | changed |
| sweep CN-derived bulk 1 (88x16.3) | `warnings[1]` | Bulk GM is first-order (assumed lightship KG); cargo-shift/angle-of-repose not modelled — confirm with a full intact-stability booklet. | absent | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[10].message` | absent | engine 1.65 m + 1.00 m double bottom and deck structure (ESTIMATE) <= moulded depth 5.80 m | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[10].name` | absent | machinery fits under deck | changed |
| ... | 26045 more changed quantities | | | |

### ticket/352-machinery (2026-10-21)

Between `main 5e36bd6` and `this branch 2042246`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 1 (88x16.3) | `checks[2].message` | cargo zone 57.83 m = LOA 88.0 - bow void 9.78 m - stern void 20.39 m | cargo zone 43.08 m = LOA 88.0 - bow void 9.78 m - stern void 35.14 m | changed |
| sweep CN-derived bulk 1 (88x16.3) | `checks[9].message` | hopper intact GM 2.86 m >= 0.15 m (first-order; KG_light @0.5D) | hopper intact GM 3.67 m >= 0.15 m (first-order; KG_light @0.5D) | changed |
| sweep CN-derived bulk 1 (88x16.3) | `results.governs` | draught — Draught limit | hold volume | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[0].label` | thrusters | battery unit | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[2].label` | battery unit | accommodation unit | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[3].label` | accommodation unit | wheelhouse | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[4].label` | wheelhouse | lift column | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[5].label` | lift column | shaft lines | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[6].label` | small items | rudders and steering gear | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[7].label` | piping and cabling | bow thruster | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[8].kcg_m` | absent | 1.2 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[8].label` | absent | piping and cabling | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[8].lcg_m` | absent | 4.19 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[8].mass_t` | absent | 3 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `warnings[0]` | Bulk GM is first-order (assumed lightship KG); cargo-shift/angle-of-repose not modelled — confirm with a full intact-stability booklet. | The installed power is not sized yet, so the engines and their room are not in the stern block; type an installed power to place them. | changed |
| sweep CN-derived bulk 1 (88x16.3) | `warnings[1]` | absent | Bulk GM is first-order (assumed lightship KG); cargo-shift/angle-of-repose not modelled — confirm with a full intact-stability booklet. | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[2].message` | cargo zone 99.83 m = LOA 130.0 - bow void 9.78 m - stern void 20.39 m | cargo zone 85.08 m = LOA 130.0 - bow void 9.78 m - stern void 35.14 m | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[9].message` | hopper intact GM 2.73 m >= 0.15 m (first-order; KG_light @0.5D) | hopper intact GM 3.09 m >= 0.15 m (first-order; KG_light @0.5D) | changed |
| sweep CN-derived bulk 2 (130x16.3) | `results.governs` | draught — Draught limit | hold volume | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[0].label` | thrusters | battery unit | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[2].label` | battery unit | accommodation unit | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[3].label` | accommodation unit | wheelhouse | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[4].label` | wheelhouse | lift column | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[5].label` | lift column | shaft lines | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[6].label` | small items | rudders and steering gear | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[7].label` | piping and cabling | bow thruster | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[8].kcg_m` | absent | 1.2 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[8].label` | absent | piping and cabling | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[8].lcg_m` | absent | 4.19 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[8].mass_t` | absent | 3 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `warnings[0]` | Bulk GM is first-order (assumed lightship KG); cargo-shift/angle-of-repose not modelled — confirm with a full intact-stability booklet. | The installed power is not sized yet, so the engines and their room are not in the stern block; type an installed power to place them. | changed |
| sweep CN-derived bulk 2 (130x16.3) | `warnings[1]` | absent | Bulk GM is first-order (assumed lightship KG); cargo-shift/angle-of-repose not modelled — confirm with a full intact-stability booklet. | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[2].message` | cargo zone 99.83 m = LOA 130.0 - bow void 9.78 m - stern void 20.39 m | cargo zone 83.77 m = LOA 130.0 - bow void 9.78 m - stern void 36.45 m | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[9].message` | hopper intact GM 3.20 m >= 0.15 m (first-order; KG_light @0.5D) | hopper intact GM 3.65 m >= 0.15 m (first-order; KG_light @0.5D) | changed |
| sweep CN-derived bulk 3 (130x17.2) | `stern_block_mass.items[0].label` | thrusters | battery unit | changed |
| sweep CN-derived bulk 3 (130x17.2) | `stern_block_mass.items[2].label` | battery unit | accommodation unit | changed |
| sweep CN-derived bulk 3 (130x17.2) | `stern_block_mass.items[3].label` | accommodation unit | wheelhouse | changed |
| sweep CN-derived bulk 3 (130x17.2) | `stern_block_mass.items[4].label` | wheelhouse | lift column | changed |
| sweep CN-derived bulk 3 (130x17.2) | `stern_block_mass.items[5].label` | lift column | shaft lines | changed |
| sweep CN-derived bulk 3 (130x17.2) | `stern_block_mass.items[6].label` | small items | rudders and steering gear | changed |
| ... | 32380 more changed quantities | | | |

### 277 (2026-10-21)

Between `main b781747` and `this branch 365fa94`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 1 (88x16.3) | `checks[8].severity` | warning | error | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[8].severity` | warning | error | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[8].severity` | warning | error | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].message` | GM 3.08 m (fluid), max GZ 1.15 m at 25° | GM 6.33 m (fluid), max GZ 2.68 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | GM 4.65 m (fluid), max GZ 1.96 m at 26° | GM 8.87 m (fluid), max GZ 3.10 m at 30° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].message` | GM 8.87 m (fluid), max GZ 2.89 m at 29° | GM 14.89 m (fluid), max GZ 3.61 m at 26° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[8].message` | raised eye 13.35 m >= obstruction 14.43 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 9.64 m >= obstruction 9.14 m + 0.50 m margin (lift used 2.29 m of 6.00 m) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[8].ok` | False | True | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[8].severity` | warning | error | changed |
| sweep CN-derived liquid 1 (88x16.3) | `warnings[0]` | Sightline needs 7.58 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Separation clauses are cited from the classification rules for inland-waterways ships (Pt 4 Ch 4 Sec 3, Jul 2022). Confirm against the ADN text before release. | changed |
| sweep CN-derived liquid 1 (88x16.3) | `warnings[1]` | Separation clauses are cited from the classification rules for inland-waterways ships (Pt 4 Ch 4 Sec 3, Jul 2022). Confirm against the ADN text before release. | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `arrangement.feasible` | True | False | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[10].message` | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[10].name` | opening setback | cofferdam min width | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[11].name` | fwd end bulkhead space | opening setback | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].message` | GM 3.87 m (fluid), max GZ 1.62 m at 26° | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].name` | Stability — laden | fwd end bulkhead space | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].severity` | absent | error | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].message` | GM 5.77 m (fluid), max GZ 2.32 m at 27° | GM 3.87 m (fluid), max GZ 1.62 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].name` | Stability — half laden | Stability — laden | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | GM 10.93 m (fluid), max GZ 3.15 m at 27° | GM 5.77 m (fluid), max GZ 2.32 m at 27° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].name` | Stability — light | Stability — half laden | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].message` | absent | GM 10.93 m (fluid), max GZ 3.15 m at 27° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].name` | absent | Stability — light | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].ok` | absent | True | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[1].message` | cargo volume must be positive (tank/hold fits) | No arrangement passes every check on this hull. The closest one is shown. It fails: wheelhouse_sees_over_cargo. | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[1].name` | feasible geometry | Feasible arrangement | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[1].ok` | True | False | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[1].severity` | error | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[2].message` | cargo zone 98.49 m = LOA 130.0 - bow void 9.62 m - stern void 21.89 m | cargo volume must be positive (tank/hold fits) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[2].name` | cargo zone positive | feasible geometry | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[3].message` | 3 x 2.60 m thrusters need 10.20 m across a 16.30 m beam | cargo zone 98.49 m = LOA 130.0 - bow void 9.62 m - stern void 21.89 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[3].name` | thrusters fit beam | cargo zone positive | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 16.30 m beam | 3 x 2.60 m thrusters need 10.20 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].name` | requested thruster count fits | thrusters fit beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].severity` | warning | error | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].message` | 3 x 40 ft units abreast need 10.91 m across a 16.30 m beam | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].name` | containers fit beam | requested thruster count fits | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].severity` | error | warning | changed |
| ... | 4086 more changed quantities | | | |

### ticket/350-stern-form (2026-10-21)

Between `main b2e943f` and `this branch 3a9a9aa`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 1 (88x16.3) | `checks[9].message` | hopper intact GM 2.97 m >= 0.15 m (first-order; KG_light @0.5D) | hopper intact GM 2.86 m >= 0.15 m (first-order; KG_light @0.5D) | changed |
| sweep CN-derived bulk 1 (88x16.3) | `geometry.propeller_d_max_m` | absent | 3.44 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `geometry.propeller_diameter_m` | absent | 3.44 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `geometry.stern_form` | absent | tunnel | changed |
| sweep CN-derived bulk 1 (88x16.3) | `geometry.stern_run_length_m` | absent | 34.643 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `geometry.stern_transom_height_m` | absent | 0 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[9].message` | hopper intact GM 2.67 m >= 0.15 m (first-order; KG_light @0.5D) | hopper intact GM 2.73 m >= 0.15 m (first-order; KG_light @0.5D) | changed |
| sweep CN-derived bulk 2 (130x16.3) | `geometry.propeller_d_max_m` | absent | 3.44 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `geometry.propeller_diameter_m` | absent | 3.44 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `geometry.stern_form` | absent | tunnel | changed |
| sweep CN-derived bulk 2 (130x16.3) | `geometry.stern_run_length_m` | absent | 34.643 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `geometry.stern_transom_height_m` | absent | 0 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[9].message` | hopper intact GM 3.13 m >= 0.15 m (first-order; KG_light @0.5D) | hopper intact GM 3.20 m >= 0.15 m (first-order; KG_light @0.5D) | changed |
| sweep CN-derived bulk 3 (130x17.2) | `geometry.propeller_d_max_m` | absent | 3.44 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `geometry.propeller_diameter_m` | absent | 3.44 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `geometry.stern_form` | absent | tunnel | changed |
| sweep CN-derived bulk 3 (130x17.2) | `geometry.stern_run_length_m` | absent | 35.948 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `geometry.stern_transom_height_m` | absent | 0 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].message` | GM 3.84 m (fluid), max GZ 1.59 m at 26° | GM 3.08 m (fluid), max GZ 1.15 m at 25° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | GM 5.55 m (fluid), max GZ 2.27 m at 27° | GM 4.65 m (fluid), max GZ 1.96 m at 26° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].message` | GM 9.80 m (fluid), max GZ 3.06 m at 29° | GM 8.87 m (fluid), max GZ 2.89 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[8].message` | raised eye 13.35 m >= obstruction 13.26 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.35 m >= obstruction 14.43 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `geometry.propeller_d_max_m` | absent | 2.73 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `geometry.propeller_diameter_m` | absent | 2.73 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `geometry.stern_form` | absent | transom | changed |
| sweep CN-derived liquid 1 (88x16.3) | `geometry.stern_rake_length_m` | absent | 5.7 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `geometry.stern_run_length_m` | absent | 5.7 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `geometry.stern_transom_height_m` | absent | 4.2 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `warnings[0]` | Sightline needs 6.41 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 7.58 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].message` | GM 3.40 m (fluid), max GZ 1.29 m at 26° | GM 3.87 m (fluid), max GZ 1.62 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].message` | GM 5.04 m (fluid), max GZ 2.12 m at 27° | GM 5.77 m (fluid), max GZ 2.32 m at 27° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | GM 9.71 m (fluid), max GZ 3.05 m at 29° | GM 10.93 m (fluid), max GZ 3.15 m at 27° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `geometry.propeller_d_max_m` | absent | 2.73 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `geometry.propeller_diameter_m` | absent | 2.73 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `geometry.stern_form` | absent | transom | changed |
| sweep CN-derived liquid 2 (130x16.3) | `geometry.stern_rake_length_m` | absent | 5.7 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `geometry.stern_run_length_m` | absent | 5.7 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `geometry.stern_transom_height_m` | absent | 4.2 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].message` | GM 5.38 m (fluid), max GZ 2.15 m at 27° | GM 6.00 m (fluid), max GZ 2.46 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].message` | GM 7.71 m (fluid), max GZ 2.96 m at 28° | GM 8.67 m (fluid), max GZ 3.14 m at 28° | changed |
| ... | 25172 more changed quantities | | | |

### ticket/349-trim (2026-10-21)

Between `main f9475c8` and `this branch ba007ac`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 1 (88x16.3) | `trim[0].draught_aft_m` | absent | 3.53178909759 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `trim[0].draught_fwd_m` | absent | 5.42863608856 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `trim[0].draught_m` | absent | 4.48021259308 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `trim[0].name` | absent | Laden | changed |
| sweep CN-derived bulk 1 (88x16.3) | `trim[0].trim_m` | absent | 1.89684699097 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `trim[1].draught_aft_m` | absent | 1.43019756501 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `trim[1].draught_fwd_m` | absent | 0.944527013849 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `trim[1].draught_m` | absent | 1.18736228943 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `trim[1].name` | absent | Light | changed |
| sweep CN-derived bulk 1 (88x16.3) | `trim[1].trim_m` | absent | -0.48567055116 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `trim[0].draught_aft_m` | absent | 4.28707776911 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `trim[0].draught_fwd_m` | absent | 5.81703447454 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `trim[0].draught_m` | absent | 5.05205612183 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `trim[0].name` | absent | Laden | changed |
| sweep CN-derived bulk 2 (130x16.3) | `trim[0].trim_m` | absent | 1.52995670542 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `trim[1].draught_aft_m` | absent | 1.38150000601 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `trim[1].draught_fwd_m` | absent | 1.02681069345 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `trim[1].draught_m` | absent | 1.20415534973 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `trim[1].name` | absent | Light | changed |
| sweep CN-derived bulk 2 (130x16.3) | `trim[1].trim_m` | absent | -0.354689312554 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `trim[0].draught_aft_m` | absent | 4.3951874033 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `trim[0].draught_fwd_m` | absent | 6.02985150661 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `trim[0].draught_m` | absent | 5.21251945496 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `trim[0].name` | absent | Laden | changed |
| sweep CN-derived bulk 3 (130x17.2) | `trim[0].trim_m` | absent | 1.63466410331 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `trim[1].draught_aft_m` | absent | 1.35678742518 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `trim[1].draught_fwd_m` | absent | 1.02065855871 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `trim[1].draught_m` | absent | 1.18872299194 | changed |
| sweep CN-derived bulk 3 (130x17.2) | `trim[1].name` | absent | Light | changed |
| sweep CN-derived bulk 3 (130x17.2) | `trim[1].trim_m` | absent | -0.336128866468 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[0].draught_aft_m` | absent | 2.65848498747 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[0].draught_fwd_m` | absent | 3.71594955805 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[0].trim_m` | absent | 1.05746457057 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[1].draught_aft_m` | absent | 2.21921463387 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[1].draught_fwd_m` | absent | 2.64475605118 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[1].trim_m` | absent | 0.425541417313 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[2].draught_aft_m` | absent | 1.77994428027 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[2].draught_fwd_m` | absent | 1.57356254432 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[2].trim_m` | absent | -0.206381735949 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `stability.conditions[0].draught_aft_m` | absent | 3.07426959839 | changed |
| ... | 920 more changed quantities | | | |

### ticket/348-stern-block-mass (2026-10-21)

Between `main c5361a0` and `this branch 4a10aa4`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 1 (88x16.3) | `checks[9].message` | hopper intact GM 3.07 m >= 0.15 m (first-order; KG_light @0.5D) | hopper intact GM 2.97 m >= 0.15 m (first-order; KG_light @0.5D) | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[0].kcg_m` | absent | 1.92592592593 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[0].label` | absent | thrusters | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[0].lcg_m` | absent | 1.75 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[0].mass_t` | absent | 32.1463191587 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[1].kcg_m` | absent | 7.548 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[1].label` | absent | battery unit | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[1].lcg_m` | absent | 9.896 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[1].mass_t` | absent | 30 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[2].kcg_m` | absent | 7.548 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[2].label` | absent | battery unit | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[2].lcg_m` | absent | 9.896 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[2].mass_t` | absent | 30 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[3].kcg_m` | absent | 7.548 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[3].label` | absent | accommodation unit | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[3].lcg_m` | absent | 9.896 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[3].mass_t` | absent | 14.6337669427 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[4].kcg_m` | absent | 7.5 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[4].label` | absent | wheelhouse | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[4].lcg_m` | absent | 18.092 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[4].mass_t` | absent | 8 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[5].kcg_m` | absent | 5.8 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[5].label` | absent | lift column | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[5].lcg_m` | absent | 18.092 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[5].mass_t` | absent | 5 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[6].kcg_m` | absent | 1.2 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[6].label` | absent | small items | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[6].lcg_m` | absent | 9.946 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[6].mass_t` | absent | 0 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[7].kcg_m` | absent | 1.2 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[7].label` | absent | piping and cabling | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[7].lcg_m` | absent | 9.946 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.items[7].mass_t` | absent | 3 | changed |
| sweep CN-derived bulk 1 (88x16.3) | `stern_block_mass.total_t` | absent | 122.780086101 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[9].message` | hopper intact GM 2.72 m >= 0.15 m (first-order; KG_light @0.5D) | hopper intact GM 2.67 m >= 0.15 m (first-order; KG_light @0.5D) | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[0].kcg_m` | absent | 1.92592592593 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[0].label` | absent | thrusters | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[0].lcg_m` | absent | 1.75 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[0].mass_t` | absent | 32.1463191587 | changed |
| sweep CN-derived bulk 2 (130x16.3) | `stern_block_mass.items[1].kcg_m` | absent | 7.548 | changed |
| ... | 26252 more changed quantities | | | |

### ticket/347-stern-inputs (2026-10-21)

Between `main 6bdb1d8` and `this branch c5a0143`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived bulk 1 (88x16.3) | `checks[8].message` | raised eye 7.30 m >= obstruction 6.80 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | raised eye 7.45 m >= obstruction 6.80 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | changed |
| sweep CN-derived bulk 2 (130x16.3) | `checks[8].message` | raised eye 7.30 m >= obstruction 6.80 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | raised eye 7.45 m >= obstruction 6.80 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | changed |
| sweep CN-derived bulk 3 (130x17.2) | `checks[8].message` | raised eye 7.30 m >= obstruction 6.80 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | raised eye 7.45 m >= obstruction 6.80 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 13.26 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.35 m >= obstruction 13.26 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `warnings[0]` | Sightline needs 6.56 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.41 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 12.94 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.35 m >= obstruction 12.94 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[0]` | Sightline needs 6.24 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.09 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[8].message` | raised eye 10.13 m >= obstruction 9.63 m + 0.50 m margin (lift used 2.93 m of 6.00 m) | raised eye 10.13 m >= obstruction 9.63 m + 0.50 m margin (lift used 2.78 m of 6.00 m) | changed |
| sweep box self-propelled 60x10 | `checks[8].message` | raised eye 6.00 m >= obstruction 5.50 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | raised eye 6.15 m >= obstruction 5.50 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | changed |
| sweep box self-propelled 90x14 | `checks[8].message` | raised eye 6.00 m >= obstruction 5.50 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | raised eye 6.15 m >= obstruction 5.50 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | changed |
| sweep default depth dry bulk 90x14 | `checks[8].message` | raised eye 6.12 m >= obstruction 5.62 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | raised eye 6.27 m >= obstruction 5.62 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | changed |
| sweep default depth gas 90x14 | `checks[8].message` | raised eye 15.20 m >= obstruction 15.59 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 15.35 m >= obstruction 15.59 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep default depth gas 90x14 | `warnings[0]` | Sightline needs 6.89 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.74 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas IGC_2G 60x10 | `checks[8].message` | raised eye 11.13 m >= obstruction 10.63 m + 0.50 m margin (lift used 4.13 m of 6.00 m) | raised eye 11.13 m >= obstruction 10.63 m + 0.50 m margin (lift used 3.98 m of 6.00 m) | changed |
| sweep gas IGC_2G 90x14 | `checks[8].message` | raised eye 13.00 m >= obstruction 12.86 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.15 m >= obstruction 12.86 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas IGC_2G 90x14 | `warnings[0]` | Sightline needs 6.36 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.21 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas IGC_2G_EXACT 60x10 | `checks[8].message` | raised eye 11.13 m >= obstruction 10.63 m + 0.50 m margin (lift used 4.13 m of 6.00 m) | raised eye 11.13 m >= obstruction 10.63 m + 0.50 m margin (lift used 3.98 m of 6.00 m) | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[8].message` | raised eye 13.00 m >= obstruction 12.86 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.15 m >= obstruction 12.86 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas IGC_2G_EXACT 90x14 | `warnings[0]` | Sightline needs 6.36 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.21 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas cargo LNG | `checks[8].message` | raised eye 13.00 m >= obstruction 14.39 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.15 m >= obstruction 14.39 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas cargo LNG | `warnings[0]` | Sightline needs 7.89 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 7.74 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas cargo LNG_ethane | `checks[8].message` | raised eye 13.00 m >= obstruction 14.39 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.15 m >= obstruction 14.39 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas cargo LNG_ethane | `warnings[0]` | Sightline needs 7.89 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 7.74 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas cargo LPG_butane | `checks[8].message` | raised eye 13.00 m >= obstruction 12.86 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.15 m >= obstruction 12.86 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas cargo LPG_butane | `warnings[0]` | Sightline needs 6.36 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.21 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas cargo LPG_mix | `checks[8].message` | raised eye 13.00 m >= obstruction 12.86 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.15 m >= obstruction 12.86 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas cargo LPG_mix | `warnings[0]` | Sightline needs 6.36 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.21 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas cargo LPG_propane | `checks[8].message` | raised eye 13.00 m >= obstruction 12.86 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.15 m >= obstruction 12.86 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas cargo LPG_propane | `warnings[0]` | Sightline needs 6.36 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.21 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas carriage LPG_butane fully_pressurised | `checks[8].message` | raised eye 11.46 m >= obstruction 10.96 m + 0.50 m margin (lift used 3.96 m of 6.00 m) | raised eye 11.46 m >= obstruction 10.96 m + 0.50 m margin (lift used 3.81 m of 6.00 m) | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[9].message` | raised eye 12.86 m >= obstruction 12.36 m + 0.50 m margin (lift used 5.36 m of 6.00 m) | raised eye 12.86 m >= obstruction 12.36 m + 0.50 m margin (lift used 5.21 m of 6.00 m) | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[8].message` | raised eye 11.66 m >= obstruction 11.16 m + 0.50 m margin (lift used 4.16 m of 6.00 m) | raised eye 11.66 m >= obstruction 11.16 m + 0.50 m margin (lift used 4.01 m of 6.00 m) | changed |
| sweep gas carriage LPG_mix fully_pressurised | `checks[8].message` | raised eye 11.46 m >= obstruction 10.96 m + 0.50 m margin (lift used 3.96 m of 6.00 m) | raised eye 11.46 m >= obstruction 10.96 m + 0.50 m margin (lift used 3.81 m of 6.00 m) | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[9].message` | raised eye 12.86 m >= obstruction 12.36 m + 0.50 m margin (lift used 5.36 m of 6.00 m) | raised eye 12.86 m >= obstruction 12.36 m + 0.50 m margin (lift used 5.21 m of 6.00 m) | changed |
| sweep gas carriage LPG_mix semi_pressurised | `checks[8].message` | raised eye 11.66 m >= obstruction 11.16 m + 0.50 m margin (lift used 4.16 m of 6.00 m) | raised eye 11.66 m >= obstruction 11.16 m + 0.50 m margin (lift used 4.01 m of 6.00 m) | changed |
| sweep gas carriage LPG_propane fully_pressurised | `checks[8].message` | raised eye 11.46 m >= obstruction 10.96 m + 0.50 m margin (lift used 3.96 m of 6.00 m) | raised eye 11.46 m >= obstruction 10.96 m + 0.50 m margin (lift used 3.81 m of 6.00 m) | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[9].message` | raised eye 12.86 m >= obstruction 12.36 m + 0.50 m margin (lift used 5.36 m of 6.00 m) | raised eye 12.86 m >= obstruction 12.36 m + 0.50 m margin (lift used 5.21 m of 6.00 m) | changed |
| sweep gas carriage LPG_propane semi_pressurised | `checks[8].message` | raised eye 11.66 m >= obstruction 11.16 m + 0.50 m margin (lift used 4.16 m of 6.00 m) | raised eye 11.66 m >= obstruction 11.16 m + 0.50 m margin (lift used 4.01 m of 6.00 m) | changed |
| sweep gas carries nothing (draught limit) | `checks[9].message` | raised eye 13.00 m >= obstruction 15.20 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.15 m >= obstruction 15.20 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas carries nothing (draught limit) | `warnings[0]` | Sightline needs 8.70 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 8.55 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| ... | 109 more changed quantities | | | |

### 281 (2026-10-21)

Between `main 0edcb52` and `this branch 920c302`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep default depth gas 90x14 | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas IGC_2G 60x10 | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas IGC_2G 90x14 | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas IGC_2G_EXACT 60x10 | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LNG | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LNG pushed | `checks[5].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LNG_ethane | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LNG_ethane pushed | `checks[5].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LPG_butane | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LPG_butane pushed | `checks[5].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LPG_mix | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LPG_mix pushed | `checks[5].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LPG_propane | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas cargo LPG_propane pushed | `checks[5].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carriage LPG_butane fully_pressurised | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[12].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carriage LPG_mix fully_pressurised | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[12].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carriage LPG_mix semi_pressurised | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carriage LPG_propane fully_pressurised | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[12].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carriage LPG_propane semi_pressurised | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carries nothing (draught limit) | `checks[12].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas carries nothing (hull too short) | `checks[12].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas channel 60x10 | `checks[5].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas channel 90x14 | `checks[5].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas passes all checks IGC_2G 110x11.4 | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas passes all checks IGC_2G_EXACT 80x14 | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas tank longer than 7 diameters IGC_2G 200x12 | `checks[12].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas wide hull IGC_2G 110x24 | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep gas wide hull IGC_2G_EXACT 110x24 | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep optional accommodation_unit_count | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep optional battery_rate_per_kwh | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep optional battery_unit_count | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| sweep optional cargo_system_lump | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | forward end-bulkhead space 0.50 m >= 0.20 m (domed tank ends, cl. 3.5.3) | changed |
| ... | 49 more changed quantities | | | |

### ticket/375-head-type (2026-10-21)

Between `main db9e179` and `this branch ff8158d`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].message` | GM 3.58 m (fluid), max GZ 1.44 m at 26° | GM 4.01 m (fluid), max GZ 1.69 m at 26° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | GM 5.47 m (fluid), max GZ 2.25 m at 27° | GM 5.87 m (fluid), max GZ 2.36 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].message` | GM 10.33 m (fluid), max GZ 3.13 m at 29° | GM 10.56 m (fluid), max GZ 3.15 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 14.47 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 13.26 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `warnings[0]` | Sightline needs 7.77 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.56 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].message` | GM 3.79 m (fluid), max GZ 1.55 m at 26° | GM 3.49 m (fluid), max GZ 1.36 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].message` | GM 5.71 m (fluid), max GZ 2.33 m at 27° | GM 5.23 m (fluid), max GZ 2.18 m at 27° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | GM 11.02 m (fluid), max GZ 3.21 m at 28° | GM 10.21 m (fluid), max GZ 3.11 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 12.97 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 12.94 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[0]` | Sightline needs 6.27 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.24 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].message` | GM 3.77 m (fluid), max GZ 1.28 m at 25° | GM 5.52 m (fluid), max GZ 2.22 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].message` | GM 5.72 m (fluid), max GZ 2.28 m at 26° | GM 7.99 m (fluid), max GZ 3.02 m at 28° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[14].message` | GM 11.24 m (fluid), max GZ 3.38 m at 29° | GM 14.91 m (fluid), max GZ 3.82 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[8].message` | raised eye 13.20 m >= obstruction 14.01 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 10.13 m >= obstruction 9.63 m + 0.50 m margin (lift used 2.93 m of 6.00 m) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[8].ok` | False | True | changed |
| sweep CN-derived liquid 3 (130x17.2) | `warnings[0]` | Sightline needs 7.31 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Separation clauses are cited from the classification rules for inland-waterways ships (Pt 4 Ch 4 Sec 3, Jul 2022). Confirm against the ADN text before release. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `warnings[1]` | Separation clauses are cited from the classification rules for inland-waterways ships (Pt 4 Ch 4 Sec 3, Jul 2022). Confirm against the ADN text before release. | absent | changed |
| sweep gas IGC_2G 60x10 | `arrangement.feasible` | False | True | changed |
| sweep gas IGC_2G 60x10 | `checks[10].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | changed |
| sweep gas IGC_2G 60x10 | `checks[10].name` | cofferdam min width | opening setback | changed |
| sweep gas IGC_2G 60x10 | `checks[11].message` | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | changed |
| sweep gas IGC_2G 60x10 | `checks[11].name` | opening setback | fwd end bulkhead space | changed |
| sweep gas IGC_2G 60x10 | `checks[12].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | GM 2.55 m (fluid), max GZ 1.15 m at 32° | changed |
| sweep gas IGC_2G 60x10 | `checks[12].name` | fwd end bulkhead space | Stability — laden | changed |
| sweep gas IGC_2G 60x10 | `checks[12].severity` | error | absent | changed |
| sweep gas IGC_2G 60x10 | `checks[13].message` | GM 6.41 m (fluid), max GZ 1.86 m at 27° | GM 3.44 m (fluid), max GZ 1.27 m at 28° | changed |
| sweep gas IGC_2G 60x10 | `checks[13].name` | Stability — laden | Stability — half laden | changed |
| sweep gas IGC_2G 60x10 | `checks[14].message` | GM 7.29 m (fluid), max GZ 1.91 m at 25° | GM 4.92 m (fluid), max GZ 1.49 m at 25° | changed |
| sweep gas IGC_2G 60x10 | `checks[14].name` | Stability — half laden | Stability — light | changed |
| sweep gas IGC_2G 60x10 | `checks[15].message` | GM 8.46 m (fluid), max GZ 1.97 m at 23° — fails: Angle of max GZ 23.000 < 25.0 | absent | changed |
| sweep gas IGC_2G 60x10 | `checks[15].name` | Stability — light | absent | changed |
| sweep gas IGC_2G 60x10 | `checks[15].ok` | False | absent | changed |
| sweep gas IGC_2G 60x10 | `checks[1].message` | No arrangement passes every check on this hull. The closest one is shown. It fails: Stability — light. | cargo volume must be positive (tank/hold fits) | changed |
| sweep gas IGC_2G 60x10 | `checks[1].name` | Feasible arrangement | feasible geometry | changed |
| sweep gas IGC_2G 60x10 | `checks[1].ok` | False | True | changed |
| sweep gas IGC_2G 60x10 | `checks[1].severity` | absent | error | changed |
| sweep gas IGC_2G 60x10 | `checks[2].message` | cargo volume must be positive (tank/hold fits) | cargo zone 15.82 m = LOA 60.0 - bow void 9.30 m - stern void 34.88 m | changed |
| sweep gas IGC_2G 60x10 | `checks[2].name` | feasible geometry | cargo zone positive | changed |
| sweep gas IGC_2G 60x10 | `checks[3].message` | cargo zone 15.82 m = LOA 60.0 - bow void 9.30 m - stern void 34.88 m | 2 x 2.60 m thrusters need 7.00 m across a 10.00 m beam | changed |
| sweep gas IGC_2G 60x10 | `checks[3].name` | cargo zone positive | thrusters fit beam | changed |
| ... | 21856 more changed quantities | | | |

### ticket/374-liquid-pressure (2026-10-21)

Between `main abf1300` and `this branch 73ad0f6`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].message` | GM 3.62 m (fluid), max GZ 1.46 m at 26° | GM 3.58 m (fluid), max GZ 1.44 m at 26° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | GM 5.53 m (fluid), max GZ 2.27 m at 27° | GM 5.47 m (fluid), max GZ 2.25 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].message` | GM 10.49 m (fluid), max GZ 3.15 m at 28° | GM 10.33 m (fluid), max GZ 3.13 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].message` | GM 3.82 m (fluid), max GZ 1.56 m at 26° | GM 3.79 m (fluid), max GZ 1.55 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].message` | GM 5.77 m (fluid), max GZ 2.34 m at 27° | GM 5.71 m (fluid), max GZ 2.33 m at 27° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | GM 11.17 m (fluid), max GZ 3.23 m at 28° | GM 11.02 m (fluid), max GZ 3.21 m at 28° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].message` | GM 3.81 m (fluid), max GZ 1.31 m at 25° | GM 3.77 m (fluid), max GZ 1.28 m at 25° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].message` | GM 5.79 m (fluid), max GZ 2.31 m at 26° | GM 5.72 m (fluid), max GZ 2.28 m at 26° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[14].message` | GM 11.44 m (fluid), max GZ 3.40 m at 29° | GM 11.24 m (fluid), max GZ 3.38 m at 29° | changed |
| sweep default depth gas 90x14 | `arrangement.feasible` | False | True | changed |
| sweep default depth gas 90x14 | `checks[10].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | changed |
| sweep default depth gas 90x14 | `checks[10].name` | cofferdam min width | opening setback | changed |
| sweep default depth gas 90x14 | `checks[11].message` | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | changed |
| sweep default depth gas 90x14 | `checks[11].name` | opening setback | fwd end bulkhead space | changed |
| sweep default depth gas 90x14 | `checks[12].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | GM 1.39 m (fluid), max GZ 1.17 m at 37° | changed |
| sweep default depth gas 90x14 | `checks[12].name` | fwd end bulkhead space | Stability — laden | changed |
| sweep default depth gas 90x14 | `checks[12].severity` | error | absent | changed |
| sweep default depth gas 90x14 | `checks[13].message` | GM 1.42 m (fluid), max GZ 1.19 m at 37° | GM 2.63 m (fluid), max GZ 1.36 m at 33° | changed |
| sweep default depth gas 90x14 | `checks[13].name` | Stability — laden | Stability — half laden | changed |
| sweep default depth gas 90x14 | `checks[14].message` | GM 2.70 m (fluid), max GZ 1.37 m at 33° | GM 7.72 m (fluid), max GZ 2.23 m at 25° | changed |
| sweep default depth gas 90x14 | `checks[14].name` | Stability — half laden | Stability — light | changed |
| sweep default depth gas 90x14 | `checks[15].message` | GM 7.92 m (fluid), max GZ 2.26 m at 24° — fails: Angle of max GZ 24.000 < 25.0 | absent | changed |
| sweep default depth gas 90x14 | `checks[15].name` | Stability — light | absent | changed |
| sweep default depth gas 90x14 | `checks[15].ok` | False | absent | changed |
| sweep default depth gas 90x14 | `checks[1].message` | No arrangement passes every check on this hull. The closest one is shown. It fails: Stability — light. | cargo volume must be positive (tank/hold fits) | changed |
| sweep default depth gas 90x14 | `checks[1].name` | Feasible arrangement | feasible geometry | changed |
| sweep default depth gas 90x14 | `checks[1].ok` | False | True | changed |
| sweep default depth gas 90x14 | `checks[1].severity` | absent | error | changed |
| sweep default depth gas 90x14 | `checks[2].message` | cargo volume must be positive (tank/hold fits) | cargo zone 55.29 m = LOA 90.0 - bow void 12.82 m - stern void 21.89 m | changed |
| sweep default depth gas 90x14 | `checks[2].name` | feasible geometry | cargo zone positive | changed |
| sweep default depth gas 90x14 | `checks[3].message` | cargo zone 55.29 m = LOA 90.0 - bow void 12.82 m - stern void 21.89 m | 3 x 2.60 m thrusters need 10.20 m across a 14.00 m beam | changed |
| sweep default depth gas 90x14 | `checks[3].name` | cargo zone positive | thrusters fit beam | changed |
| sweep default depth gas 90x14 | `checks[4].message` | 3 x 2.60 m thrusters need 10.20 m across a 14.00 m beam | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 14.00 m beam | changed |
| sweep default depth gas 90x14 | `checks[4].name` | thrusters fit beam | requested thruster count fits | changed |
| sweep default depth gas 90x14 | `checks[4].severity` | error | warning | changed |
| sweep default depth gas 90x14 | `checks[5].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 14.00 m beam | 3 x 40 ft units abreast need 10.91 m across a 14.00 m beam | changed |
| sweep default depth gas 90x14 | `checks[5].name` | requested thruster count fits | containers fit beam | changed |
| sweep default depth gas 90x14 | `checks[5].severity` | warning | error | changed |
| sweep default depth gas 90x14 | `checks[6].message` | 3 x 40 ft units abreast need 10.91 m across a 14.00 m beam | 3 units in 1 row(s) of 3; a second row adds 12.99 m to the stern block and comes straight off the cargo zone | changed |
| sweep default depth gas 90x14 | `checks[6].name` | containers fit beam | units fit in one row | changed |
| ... | 23947 more changed quantities | | | |

### ticket/316-dome-rule (2026-10-20)

Between `main 2800268` and `this branch 56ae7a8`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 14.52 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 14.47 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `warnings[0]` | Sightline needs 7.82 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 7.77 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 13.25 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 12.97 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[0]` | Sightline needs 6.55 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.27 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[8].message` | raised eye 13.20 m >= obstruction 14.14 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 14.01 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `warnings[0]` | Sightline needs 7.44 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 7.31 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep default depth gas 90x14 | `checks[9].message` | raised eye 15.20 m >= obstruction 15.51 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 15.20 m >= obstruction 15.59 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep default depth gas 90x14 | `warnings[0]` | Sightline needs 6.81 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.89 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas IGC_2G 60x10 | `checks[9].message` | raised eye 7.00 m >= obstruction 6.50 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | raised eye 7.00 m >= obstruction 5.70 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | changed |
| sweep gas IGC_2G 90x14 | `checks[8].message` | raised eye 13.00 m >= obstruction 13.15 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.00 m >= obstruction 12.89 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas IGC_2G 90x14 | `warnings[0]` | Sightline needs 6.65 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.39 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas IGC_2G_EXACT 60x10 | `checks[9].message` | raised eye 7.00 m >= obstruction 6.50 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | raised eye 7.00 m >= obstruction 5.70 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[8].message` | raised eye 13.00 m >= obstruction 13.15 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.00 m >= obstruction 12.89 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas IGC_2G_EXACT 90x14 | `warnings[0]` | Sightline needs 6.65 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.39 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas cargo LNG | `checks[8].message` | raised eye 13.00 m >= obstruction 14.49 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.00 m >= obstruction 14.39 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas cargo LNG | `warnings[0]` | Sightline needs 7.99 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 7.89 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas cargo LNG_ethane | `checks[8].message` | raised eye 13.00 m >= obstruction 14.49 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.00 m >= obstruction 14.39 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas cargo LNG_ethane | `warnings[0]` | Sightline needs 7.99 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 7.89 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas cargo LPG_butane | `checks[8].message` | raised eye 13.00 m >= obstruction 13.15 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.00 m >= obstruction 12.89 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas cargo LPG_butane | `warnings[0]` | Sightline needs 6.65 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.39 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas cargo LPG_mix | `checks[8].message` | raised eye 13.00 m >= obstruction 13.15 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.00 m >= obstruction 12.89 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas cargo LPG_mix | `warnings[0]` | Sightline needs 6.65 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.39 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas cargo LPG_propane | `checks[8].message` | raised eye 13.00 m >= obstruction 13.15 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.00 m >= obstruction 12.89 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas cargo LPG_propane | `warnings[0]` | Sightline needs 6.65 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.39 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas carriage LPG_butane fully_pressurised | `checks[8].message` | raised eye 13.02 m >= obstruction 12.52 m + 0.50 m margin (lift used 5.52 m of 6.00 m) | raised eye 12.66 m >= obstruction 12.16 m + 0.50 m margin (lift used 5.16 m of 6.00 m) | changed |
| sweep gas carriage LPG_butane fully_refrigerated | `checks[8].message` | raised eye 13.22 m >= obstruction 12.72 m + 0.50 m margin (lift used 5.72 m of 6.00 m) | raised eye 12.86 m >= obstruction 12.36 m + 0.50 m margin (lift used 5.36 m of 6.00 m) | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[14].message` | GM 5.51 m (fluid), max GZ 1.71 m at 25° | GM 5.50 m (fluid), max GZ 1.71 m at 25° | changed |
| sweep gas carriage LPG_butane semi_pressurised | `checks[8].message` | raised eye 12.20 m >= obstruction 11.70 m + 0.50 m margin (lift used 4.70 m of 6.00 m) | raised eye 11.67 m >= obstruction 11.17 m + 0.50 m margin (lift used 4.17 m of 6.00 m) | changed |
| sweep gas carriage LPG_mix fully_pressurised | `checks[8].message` | raised eye 13.02 m >= obstruction 12.52 m + 0.50 m margin (lift used 5.52 m of 6.00 m) | raised eye 12.66 m >= obstruction 12.16 m + 0.50 m margin (lift used 5.16 m of 6.00 m) | changed |
| sweep gas carriage LPG_mix fully_refrigerated | `checks[8].message` | raised eye 13.22 m >= obstruction 12.72 m + 0.50 m margin (lift used 5.72 m of 6.00 m) | raised eye 12.86 m >= obstruction 12.36 m + 0.50 m margin (lift used 5.36 m of 6.00 m) | changed |
| sweep gas carriage LPG_mix semi_pressurised | `checks[14].message` | GM 5.51 m (fluid), max GZ 1.71 m at 25° | GM 5.50 m (fluid), max GZ 1.71 m at 25° | changed |
| sweep gas carriage LPG_mix semi_pressurised | `checks[8].message` | raised eye 12.20 m >= obstruction 11.70 m + 0.50 m margin (lift used 4.70 m of 6.00 m) | raised eye 11.67 m >= obstruction 11.17 m + 0.50 m margin (lift used 4.17 m of 6.00 m) | changed |
| sweep gas carriage LPG_propane fully_pressurised | `checks[8].message` | raised eye 13.02 m >= obstruction 12.52 m + 0.50 m margin (lift used 5.52 m of 6.00 m) | raised eye 12.66 m >= obstruction 12.16 m + 0.50 m margin (lift used 5.16 m of 6.00 m) | changed |
| sweep gas carriage LPG_propane fully_refrigerated | `checks[8].message` | raised eye 13.22 m >= obstruction 12.72 m + 0.50 m margin (lift used 5.72 m of 6.00 m) | raised eye 12.86 m >= obstruction 12.36 m + 0.50 m margin (lift used 5.36 m of 6.00 m) | changed |
| sweep gas carriage LPG_propane semi_pressurised | `checks[8].message` | raised eye 13.23 m >= obstruction 12.73 m + 0.50 m margin (lift used 5.73 m of 6.00 m) | raised eye 12.87 m >= obstruction 12.37 m + 0.50 m margin (lift used 5.37 m of 6.00 m) | changed |
| sweep gas carries nothing (draught limit) | `checks[9].message` | raised eye 13.00 m >= obstruction 15.15 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.00 m >= obstruction 15.23 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas carries nothing (draught limit) | `warnings[0]` | Sightline needs 8.65 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 8.73 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas passes all checks IGC_2G 110x11.4 | `checks[8].message` | raised eye 13.02 m >= obstruction 12.52 m + 0.50 m margin (lift used 5.52 m of 6.00 m) | raised eye 12.66 m >= obstruction 12.16 m + 0.50 m margin (lift used 5.16 m of 6.00 m) | changed |
| sweep gas passes all checks IGC_2G_EXACT 80x14 | `checks[8].message` | raised eye 12.00 m >= obstruction 12.20 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 12.00 m >= obstruction 11.77 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas passes all checks IGC_2G_EXACT 80x14 | `warnings[0]` | Sightline needs 6.70 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.27 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| ... | 22853 more changed quantities | | | |

### ticket/315-lpg-density-loading-limit (2026-10-20)

Between `main 32f0184` and `this branch e585a6b`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].message` | GM 3.85 m (fluid), max GZ 1.55 m at 26° | GM 3.62 m (fluid), max GZ 1.46 m at 26° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | GM 5.88 m (fluid), max GZ 2.39 m at 27° | GM 5.53 m (fluid), max GZ 2.27 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].message` | GM 12.13 m (fluid), max GZ 3.35 m at 27° | GM 10.49 m (fluid), max GZ 3.15 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 13.52 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 14.52 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `warnings[0]` | Sightline needs 6.82 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 7.82 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 2 (130x16.3) | `arrangement.feasible` | False | True | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[10].message` | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[10].name` | cofferdam min width | opening setback | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[11].message` | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[11].name` | opening setback | fwd end bulkhead space | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | GM 3.82 m (fluid), max GZ 1.56 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].name` | fwd end bulkhead space | Stability — laden | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].severity` | error | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].message` | GM 2.40 m (fluid), max GZ 0.56 m at 16° — fails: Area 30–40° 0.028 < 0.03, Angle of max GZ 16.000 < 25.0 | GM 5.77 m (fluid), max GZ 2.34 m at 27° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].name` | Stability — laden | Stability — half laden | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].ok` | False | True | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | GM 3.83 m (fluid), max GZ 1.63 m at 25° | GM 11.17 m (fluid), max GZ 3.23 m at 28° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].name` | Stability — half laden | Stability — light | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].message` | GM 9.45 m (fluid), max GZ 3.00 m at 29° | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].name` | Stability — light | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].ok` | True | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[1].message` | No arrangement passes every check on this hull. The closest one is shown. It fails: Stability — laden. | cargo volume must be positive (tank/hold fits) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[1].name` | Feasible arrangement | feasible geometry | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[1].ok` | False | True | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[1].severity` | absent | error | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[2].message` | cargo volume must be positive (tank/hold fits) | cargo zone 98.49 m = LOA 130.0 - bow void 9.62 m - stern void 21.89 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[2].name` | feasible geometry | cargo zone positive | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[3].message` | cargo zone 98.49 m = LOA 130.0 - bow void 9.62 m - stern void 21.89 m | 3 x 2.60 m thrusters need 10.20 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[3].name` | cargo zone positive | thrusters fit beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | 3 x 2.60 m thrusters need 10.20 m across a 16.30 m beam | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].name` | thrusters fit beam | requested thruster count fits | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].severity` | error | warning | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 16.30 m beam | 3 x 40 ft units abreast need 10.91 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].name` | requested thruster count fits | containers fit beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].severity` | warning | error | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[6].message` | 3 x 40 ft units abreast need 10.91 m across a 16.30 m beam | 3 units in 1 row(s) of 3; a second row adds 12.99 m to the stern block and comes straight off the cargo zone | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[6].name` | containers fit beam | units fit in one row | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[6].severity` | error | warning | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[7].message` | 3 units in 1 row(s) of 3; a second row adds 12.99 m to the stern block and comes straight off the cargo zone | wheelhouse 6.40 m wide on a 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[7].name` | units fit in one row | wheelhouse fits beam | changed |
| ... | 20729 more changed quantities | | | |

### ticket/313-s690-allowable-stress (2026-10-20)

Between `main f6d446c` and `this branch 1e49b1a`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].message` | GM 3.93 m (fluid), max GZ 1.60 m at 26° | GM 3.85 m (fluid), max GZ 1.55 m at 26° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | GM 6.04 m (fluid), max GZ 2.43 m at 27° | GM 5.88 m (fluid), max GZ 2.39 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].message` | GM 12.62 m (fluid), max GZ 3.41 m at 27° | GM 12.13 m (fluid), max GZ 3.35 m at 27° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `arrangement.feasible` | True | False | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[10].message` | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[10].name` | opening setback | cofferdam min width | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[11].name` | fwd end bulkhead space | opening setback | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].message` | GM 3.20 m (fluid), max GZ 1.05 m at 25° | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].name` | Stability — laden | fwd end bulkhead space | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].severity` | absent | error | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].message` | GM 4.97 m (fluid), max GZ 2.10 m at 27° | GM 2.40 m (fluid), max GZ 0.56 m at 16° — fails: Area 30–40° 0.028 < 0.03, Angle of max GZ 16.000 < 25.0 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].name` | Stability — half laden | Stability — laden | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].ok` | True | False | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | GM 11.70 m (fluid), max GZ 3.30 m at 28° | GM 3.83 m (fluid), max GZ 1.63 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].name` | Stability — light | Stability — half laden | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].message` | absent | GM 9.45 m (fluid), max GZ 3.00 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].name` | absent | Stability — light | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].ok` | absent | True | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[1].message` | cargo volume must be positive (tank/hold fits) | No arrangement passes every check on this hull. The closest one is shown. It fails: Stability — laden. | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[1].name` | feasible geometry | Feasible arrangement | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[1].ok` | True | False | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[1].severity` | error | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[2].message` | cargo zone 98.49 m = LOA 130.0 - bow void 9.62 m - stern void 21.89 m | cargo volume must be positive (tank/hold fits) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[2].name` | cargo zone positive | feasible geometry | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[3].message` | 3 x 2.60 m thrusters need 10.20 m across a 16.30 m beam | cargo zone 98.49 m = LOA 130.0 - bow void 9.62 m - stern void 21.89 m | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[3].name` | thrusters fit beam | cargo zone positive | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 16.30 m beam | 3 x 2.60 m thrusters need 10.20 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].name` | requested thruster count fits | thrusters fit beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[4].severity` | warning | error | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].message` | 3 x 40 ft units abreast need 10.91 m across a 16.30 m beam | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].name` | containers fit beam | requested thruster count fits | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[5].severity` | error | warning | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[6].message` | 3 units in 1 row(s) of 3; a second row adds 12.99 m to the stern block and comes straight off the cargo zone | 3 x 40 ft units abreast need 10.91 m across a 16.30 m beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[6].name` | units fit in one row | containers fit beam | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[6].severity` | warning | error | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[7].message` | wheelhouse 6.40 m wide on a 16.30 m beam | 3 units in 1 row(s) of 3; a second row adds 12.99 m to the stern block and comes straight off the cargo zone | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[7].name` | wheelhouse fits beam | units fit in one row | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[7].severity` | error | warning | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 13.24 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | wheelhouse 6.40 m wide on a 16.30 m beam | changed |
| ... | 17531 more changed quantities | | | |

### ticket/292-typec-defaults (2026-10-16)

Between `main 5b0fa58` and `this branch 9d42348`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | GM 5.96 m (fluid), max GZ 2.41 m at 27° | GM 6.04 m (fluid), max GZ 2.43 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].message` | GM 12.07 m (fluid), max GZ 3.35 m at 28° | GM 12.62 m (fluid), max GZ 3.41 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 13.88 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 13.52 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `warnings[0]` | Sightline needs 7.18 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.82 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].message` | GM 3.21 m (fluid), max GZ 1.06 m at 25° | GM 3.20 m (fluid), max GZ 1.05 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].message` | GM 4.96 m (fluid), max GZ 2.09 m at 27° | GM 4.97 m (fluid), max GZ 2.10 m at 27° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | GM 11.48 m (fluid), max GZ 3.28 m at 28° | GM 11.70 m (fluid), max GZ 3.30 m at 28° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 13.60 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 13.24 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[0]` | Sightline needs 6.90 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.54 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].message` | GM 5.18 m (fluid), max GZ 1.99 m at 28° | GM 4.95 m (fluid), max GZ 1.85 m at 27° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].message` | GM 7.48 m (fluid), max GZ 2.93 m at 28° | GM 7.46 m (fluid), max GZ 2.91 m at 28° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[14].message` | GM 14.77 m (fluid), max GZ 3.83 m at 28° | GM 16.70 m (fluid), max GZ 3.96 m at 26° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[8].message` | raised eye 10.91 m >= obstruction 10.41 m + 0.50 m margin (lift used 3.71 m of 6.00 m) | raised eye 10.90 m >= obstruction 10.40 m + 0.50 m margin (lift used 3.70 m of 6.00 m) | changed |
| sweep default depth gas 90x14 | `arrangement.feasible` | True | False | changed |
| sweep default depth gas 90x14 | `checks[10].message` | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | changed |
| sweep default depth gas 90x14 | `checks[10].name` | opening setback | cofferdam min width | changed |
| sweep default depth gas 90x14 | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | changed |
| sweep default depth gas 90x14 | `checks[11].name` | fwd end bulkhead space | opening setback | changed |
| sweep default depth gas 90x14 | `checks[12].message` | GM 1.02 m (fluid), max GZ 0.96 m at 36° | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | changed |
| sweep default depth gas 90x14 | `checks[12].name` | Stability — laden | fwd end bulkhead space | changed |
| sweep default depth gas 90x14 | `checks[12].severity` | absent | error | changed |
| sweep default depth gas 90x14 | `checks[13].message` | GM 1.88 m (fluid), max GZ 1.16 m at 36° | GM 1.42 m (fluid), max GZ 1.19 m at 37° | changed |
| sweep default depth gas 90x14 | `checks[13].name` | Stability — half laden | Stability — laden | changed |
| sweep default depth gas 90x14 | `checks[14].message` | GM 5.40 m (fluid), max GZ 1.83 m at 26° | GM 2.70 m (fluid), max GZ 1.37 m at 33° | changed |
| sweep default depth gas 90x14 | `checks[14].name` | Stability — light | Stability — half laden | changed |
| sweep default depth gas 90x14 | `checks[15].message` | absent | GM 7.92 m (fluid), max GZ 2.26 m at 24° — fails: Angle of max GZ 24.000 < 25.0 | changed |
| sweep default depth gas 90x14 | `checks[15].name` | absent | Stability — light | changed |
| sweep default depth gas 90x14 | `checks[15].ok` | absent | False | changed |
| sweep default depth gas 90x14 | `checks[1].message` | cargo volume must be positive (tank/hold fits) | No arrangement passes every check on this hull. The closest one is shown. It fails: Stability — light. | changed |
| sweep default depth gas 90x14 | `checks[1].name` | feasible geometry | Feasible arrangement | changed |
| sweep default depth gas 90x14 | `checks[1].ok` | True | False | changed |
| sweep default depth gas 90x14 | `checks[1].severity` | error | absent | changed |
| sweep default depth gas 90x14 | `checks[2].message` | cargo zone 55.29 m = LOA 90.0 - bow void 12.82 m - stern void 21.89 m | cargo volume must be positive (tank/hold fits) | changed |
| sweep default depth gas 90x14 | `checks[2].name` | cargo zone positive | feasible geometry | changed |
| sweep default depth gas 90x14 | `checks[3].message` | 3 x 2.60 m thrusters need 10.20 m across a 14.00 m beam | cargo zone 55.29 m = LOA 90.0 - bow void 12.82 m - stern void 21.89 m | changed |
| sweep default depth gas 90x14 | `checks[3].name` | thrusters fit beam | cargo zone positive | changed |
| sweep default depth gas 90x14 | `checks[4].message` | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 14.00 m beam | 3 x 2.60 m thrusters need 10.20 m across a 14.00 m beam | changed |
| sweep default depth gas 90x14 | `checks[4].name` | requested thruster count fits | thrusters fit beam | changed |
| sweep default depth gas 90x14 | `checks[4].severity` | warning | error | changed |
| sweep default depth gas 90x14 | `checks[5].message` | 3 x 40 ft units abreast need 10.91 m across a 14.00 m beam | 3 of 3 requested thrusters fit; 3 would need 10.20 m of 14.00 m beam | changed |
| ... | 23567 more changed quantities | | | |

### ticket/264-feasible-fit (2026-10-16)

Between `main 06d10da` and `this branch 5a78519`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].message` | GM 2.36 m (fluid), max GZ 0.55 m at 16° — fails: Area 30–40° 0.024 < 0.03, Angle of max GZ 16.000 < 25.0 | GM 3.93 m (fluid), max GZ 1.60 m at 26° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].ok` | False | True | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | GM 3.86 m (fluid), max GZ 1.65 m at 25° | GM 5.96 m (fluid), max GZ 2.41 m at 27° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].message` | GM 9.66 m (fluid), max GZ 3.05 m at 29° | GM 12.07 m (fluid), max GZ 3.35 m at 28° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 15.88 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 13.88 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.governs` | draught — Draught limit | tank volume | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[0].criteria[2].ok` | False | True | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[0].criteria[4].ok` | False | True | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.ok` | False | True | changed |
| sweep CN-derived liquid 1 (88x16.3) | `warnings[0]` | Sightline needs 9.18 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 7.18 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].message` | GM 2.47 m (fluid), max GZ 0.58 m at 17° — fails: Angle of max GZ 17.000 < 25.0 | GM 3.21 m (fluid), max GZ 1.06 m at 25° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].ok` | False | True | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].message` | GM 3.95 m (fluid), max GZ 1.69 m at 26° | GM 4.96 m (fluid), max GZ 2.09 m at 27° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | GM 10.18 m (fluid), max GZ 3.11 m at 29° | GM 11.48 m (fluid), max GZ 3.28 m at 28° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 14.60 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 13.60 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `results.governs` | draught — Draught limit | tank volume | changed |
| sweep CN-derived liquid 2 (130x16.3) | `stability.conditions[0].criteria[4].ok` | False | True | changed |
| sweep CN-derived liquid 2 (130x16.3) | `stability.ok` | False | True | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[0]` | Sightline needs 7.90 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 6.90 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].message` | GM 2.75 m (fluid), max GZ 0.61 m at 16° — fails: Area 30–40° 0.023 < 0.03, Angle of max GZ 16.000 < 25.0 | GM 5.18 m (fluid), max GZ 1.99 m at 28° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].ok` | False | True | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].message` | GM 4.54 m (fluid), max GZ 1.82 m at 25° | GM 7.48 m (fluid), max GZ 2.93 m at 28° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[14].message` | GM 10.89 m (fluid), max GZ 3.35 m at 29° | GM 14.77 m (fluid), max GZ 3.83 m at 28° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[8].message` | raised eye 13.20 m >= obstruction 15.50 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 10.91 m >= obstruction 10.41 m + 0.50 m margin (lift used 3.71 m of 6.00 m) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[8].ok` | False | True | changed |
| sweep CN-derived liquid 3 (130x17.2) | `results.governs` | draught — Draught limit | tank volume | changed |
| sweep CN-derived liquid 3 (130x17.2) | `stability.conditions[0].criteria[2].ok` | False | True | changed |
| sweep CN-derived liquid 3 (130x17.2) | `stability.conditions[0].criteria[4].ok` | False | True | changed |
| sweep CN-derived liquid 3 (130x17.2) | `stability.ok` | False | True | changed |
| sweep CN-derived liquid 3 (130x17.2) | `warnings[0]` | Sightline needs 8.80 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Separation clauses are cited from the classification rules for inland-waterways ships (Pt 4 Ch 4 Sec 3, Jul 2022). Confirm against the ADN text before release. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `warnings[1]` | Separation clauses are cited from the classification rules for inland-waterways ships (Pt 4 Ch 4 Sec 3, Jul 2022). Confirm against the ADN text before release. | absent | changed |
| sweep gas IGC_2G 60x10 | `arrangement.feasible` | True | False | changed |
| sweep gas IGC_2G 60x10 | `checks[10].message` | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | cofferdam 0.60 m >= 0.60 m (cl. 3.6.13) | changed |
| sweep gas IGC_2G 60x10 | `checks[10].name` | opening setback | cofferdam min width | changed |
| sweep gas IGC_2G 60x10 | `checks[11].message` | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | aft separation 2.00 m >= 2.00 m from the cargo area to any entrance or openable window (cl. 3.3.7 / 3.3.11) | changed |
| sweep gas IGC_2G 60x10 | `checks[11].name` | fwd end bulkhead space | opening setback | changed |
| sweep gas IGC_2G 60x10 | `checks[12].message` | GM 5.81 m (fluid), max GZ 1.82 m at 29° | forward end-bulkhead space 0.50 m >= 0.20 m (pressure tank, cl. 3.5.3 / 3.6.3) | changed |
| sweep gas IGC_2G 60x10 | `checks[12].name` | Stability — laden | fwd end bulkhead space | changed |
| sweep gas IGC_2G 60x10 | `checks[12].severity` | absent | error | changed |
| sweep gas IGC_2G 60x10 | `checks[13].message` | GM 6.48 m (fluid), max GZ 1.85 m at 26° | GM 5.81 m (fluid), max GZ 1.82 m at 29° | changed |
| ... | 12817 more changed quantities | | | |

### Per-tank gas tank clearance, dome in Vc (#237) (2026-10-16)

Between `main d7dbbbe` and `this branch e7477e5`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep CN-derived liquid 2 (130x16.3) | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].message` | GM 2.46 m (fluid), max GZ 0.58 m at 17° — fails: Angle of max GZ 17.000 < 25.0 | GM 2.47 m (fluid), max GZ 0.58 m at 17° — fails: Angle of max GZ 17.000 < 25.0 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep default depth gas 90x14 | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas IGC_2G 60x10 | `checks[12].message` | GM 6.12 m (fluid), max GZ 1.82 m at 27° | GM 5.81 m (fluid), max GZ 1.82 m at 29° | changed |
| sweep gas IGC_2G 60x10 | `checks[13].message` | GM 6.74 m (fluid), max GZ 1.85 m at 26° | GM 6.48 m (fluid), max GZ 1.85 m at 26° | changed |
| sweep gas IGC_2G 60x10 | `checks[14].message` | GM 7.53 m (fluid), max GZ 1.90 m at 24° — fails: Angle of max GZ 24.000 < 25.0 | GM 7.37 m (fluid), max GZ 1.90 m at 24° — fails: Angle of max GZ 24.000 < 25.0 | changed |
| sweep gas IGC_2G 60x10 | `checks[8].message` | raised eye 7.00 m >= obstruction 6.50 m + 0.50 m margin (lift used 0.00 m of 6.00 m) | raised eye 7.05 m >= obstruction 6.55 m + 0.50 m margin (lift used 0.05 m of 6.00 m) | changed |
| sweep gas IGC_2G 90x14 | `checks[12].message` | GM 1.04 m (fluid), max GZ 0.23 m at 14° — fails: Area 0–40° 0.007 < 0.09, Area 30–40° -0.050 < 0.03, GZ at ≥ 30° -0.120 < 0.2, Angle of max GZ 14.000 < 25.0 | GM 0.91 m (fluid), max GZ 0.12 m at 8° — fails: Area 0–30° -0.035 < 0.055, Area 0–40° -0.148 < 0.09, Area 30–40° -0.113 < 0.03, GZ at ≥ 30° -0.466 < 0.2, Angle of max GZ 8.000 < 25.0 | changed |
| sweep gas IGC_2G 90x14 | `checks[13].message` | GM 1.96 m (fluid), max GZ 0.98 m at 26° | GM 1.59 m (fluid), max GZ 0.73 m at 26° | changed |
| sweep gas IGC_2G 90x14 | `checks[14].message` | GM 6.41 m (fluid), max GZ 2.23 m at 29° | GM 5.99 m (fluid), max GZ 2.17 m at 30° | changed |
| sweep gas IGC_2G 90x14 | `checks[8].message` | raised eye 13.00 m >= obstruction 15.00 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.00 m >= obstruction 15.51 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas IGC_2G 90x14 | `stability.conditions[0].criteria[0].ok` | True | False | changed |
| sweep gas IGC_2G 90x14 | `warnings[0]` | Sightline needs 8.50 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 9.01 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas IGC_2G_EXACT 60x10 | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas IGC_2G_EXACT 90x14 | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[12].message` | GM 0.91 m (fluid), max GZ 0.12 m at 8° — fails: Area 0–30° -0.036 < 0.055, Area 0–40° -0.148 < 0.09, Area 30–40° -0.113 < 0.03, GZ at ≥ 30° -0.467 < 0.2, Angle of max GZ 8.000 < 25.0 | GM 0.91 m (fluid), max GZ 0.12 m at 8° — fails: Area 0–30° -0.035 < 0.055, Area 0–40° -0.148 < 0.09, Area 30–40° -0.113 < 0.03, GZ at ≥ 30° -0.466 < 0.2, Angle of max GZ 8.000 < 25.0 | changed |
| sweep gas cargo LNG | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas cargo LNG | `checks[12].message` | GM 1.22 m (fluid), max GZ 0.32 m at 16° — fails: Area 30–40° -0.011 < 0.03, GZ at ≥ 30° 0.083 < 0.2, Angle of max GZ 16.000 < 25.0 | GM 1.22 m (fluid), max GZ 0.32 m at 16° — fails: Area 30–40° -0.011 < 0.03, GZ at ≥ 30° 0.084 < 0.2, Angle of max GZ 16.000 < 25.0 | changed |
| sweep gas cargo LNG pushed | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas cargo LNG_ethane | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas cargo LNG_ethane | `checks[12].message` | GM 1.08 m (fluid), max GZ 0.23 m at 13° — fails: Area 0–30° 0.054 < 0.055, Area 0–40° 0.002 < 0.09, Area 30–40° -0.052 < 0.03, GZ at ≥ 30° -0.136 < 0.2, Angle of max GZ 13.000 < 25.0 | GM 1.08 m (fluid), max GZ 0.23 m at 13° — fails: Area 0–30° 0.054 < 0.055, Area 0–40° 0.002 < 0.09, Area 30–40° -0.052 < 0.03, GZ at ≥ 30° -0.135 < 0.2, Angle of max GZ 13.000 < 25.0 | changed |
| sweep gas cargo LNG_ethane pushed | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas cargo LNG_ethane pushed | `checks[6].message` | GM 0.61 m (fluid), max GZ 0.07 m at 7° — fails: Area 0–30° -0.072 < 0.055, Area 0–40° -0.202 < 0.09, Area 30–40° -0.130 < 0.03, GZ at ≥ 30° -0.565 < 0.2, Angle of max GZ 7.000 < 25.0 | GM 0.61 m (fluid), max GZ 0.07 m at 7° — fails: Area 0–30° -0.072 < 0.055, Area 0–40° -0.201 < 0.09, Area 30–40° -0.130 < 0.03, GZ at ≥ 30° -0.564 < 0.2, Angle of max GZ 7.000 < 25.0 | changed |
| sweep gas cargo LPG_butane | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas cargo LPG_butane | `checks[12].message` | GM 0.88 m (fluid), max GZ 0.10 m at 7° — fails: Area 0–30° -0.058 < 0.055, Area 0–40° -0.185 < 0.09, Area 30–40° -0.126 < 0.03, GZ at ≥ 30° -0.542 < 0.2, Angle of max GZ 7.000 < 25.0 | GM 0.88 m (fluid), max GZ 0.10 m at 7° — fails: Area 0–30° -0.058 < 0.055, Area 0–40° -0.184 < 0.09, Area 30–40° -0.126 < 0.03, GZ at ≥ 30° -0.541 < 0.2, Angle of max GZ 7.000 < 25.0 | changed |
| sweep gas cargo LPG_butane pushed | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas cargo LPG_mix | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas cargo LPG_mix pushed | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas cargo LPG_propane | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas cargo LPG_propane | `checks[12].message` | GM 0.91 m (fluid), max GZ 0.12 m at 8° — fails: Area 0–30° -0.036 < 0.055, Area 0–40° -0.148 < 0.09, Area 30–40° -0.113 < 0.03, GZ at ≥ 30° -0.467 < 0.2, Angle of max GZ 8.000 < 25.0 | GM 0.91 m (fluid), max GZ 0.12 m at 8° — fails: Area 0–30° -0.035 < 0.055, Area 0–40° -0.148 < 0.09, Area 30–40° -0.113 < 0.03, GZ at ≥ 30° -0.466 < 0.2, Angle of max GZ 8.000 < 25.0 | changed |
| sweep gas cargo LPG_propane pushed | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas carries nothing (draught limit) | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas carries nothing (hull too short) | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas channel 60x10 | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas channel 90x14 | `arrangement.ruleset` | IGC_2G_EXACT | IGC_2G | changed |
| sweep gas passes all checks IGC_2G 110x11.4 | `checks[12].message` | GM 0.36 m (fluid), max GZ 0.31 m at 31° | GM 0.30 m (fluid), max GZ 0.15 m at 21° — fails: Area 0–30° 0.045 < 0.055, Area 0–40° 0.048 < 0.09, Area 30–40° 0.002 < 0.03, GZ at ≥ 30° 0.088 < 0.2, Angle of max GZ 21.000 < 25.0 | changed |
| sweep gas passes all checks IGC_2G 110x11.4 | `checks[12].ok` | True | False | changed |
| sweep gas passes all checks IGC_2G 110x11.4 | `checks[13].message` | GM 0.86 m (fluid), max GZ 0.71 m at 34° | GM 0.51 m (fluid), max GZ 0.56 m at 33° | changed |
| ... | 12711 more changed quantities | | | |

### Remove the inland type-G checks (#215) (2026-10-16)

Between `main 84deae4` and `this branch fd101cd`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].message` | side clearance 1.58 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | GM 2.36 m (fluid), max GZ 0.55 m at 16° — fails: Area 30–40° 0.024 < 0.03, Angle of max GZ 16.000 < 25.0 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].name` | side clearance type g floor | Stability — laden | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].ok` | True | False | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].severity` | error | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].message` | double bottom 0.74 m >= 0.60 m inland type-G floor (cl. 3.5.2) | GM 3.86 m (fluid), max GZ 1.65 m at 25° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].name` | double bottom type g floor | Stability — half laden | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[13].severity` | error | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].message` | GM 2.36 m (fluid), max GZ 0.55 m at 16° — fails: Area 30–40° 0.024 < 0.03, Angle of max GZ 16.000 < 25.0 | GM 9.66 m (fluid), max GZ 3.05 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].name` | Stability — laden | Stability — light | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].ok` | False | True | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[15].message` | GM 3.86 m (fluid), max GZ 1.65 m at 25° | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[15].name` | Stability — half laden | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[15].ok` | True | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[16].message` | GM 9.66 m (fluid), max GZ 3.05 m at 29° | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[16].name` | Stability — light | absent | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[16].ok` | True | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].message` | side clearance 2.22 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | GM 2.46 m (fluid), max GZ 0.58 m at 17° — fails: Angle of max GZ 17.000 < 25.0 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].name` | side clearance type g floor | Stability — laden | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].ok` | True | False | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].severity` | error | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].message` | double bottom 0.74 m >= 0.60 m inland type-G floor (cl. 3.5.2) | GM 3.95 m (fluid), max GZ 1.69 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].name` | double bottom type g floor | Stability — half laden | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[13].severity` | error | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | GM 2.46 m (fluid), max GZ 0.58 m at 17° — fails: Angle of max GZ 17.000 < 25.0 | GM 10.18 m (fluid), max GZ 3.11 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].name` | Stability — laden | Stability — light | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].ok` | False | True | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].message` | GM 3.95 m (fluid), max GZ 1.69 m at 26° | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].name` | Stability — half laden | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].ok` | True | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[16].message` | GM 10.18 m (fluid), max GZ 3.11 m at 29° | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[16].name` | Stability — light | absent | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[16].ok` | True | absent | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].message` | side clearance 2.25 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | GM 2.75 m (fluid), max GZ 0.61 m at 16° — fails: Area 30–40° 0.023 < 0.03, Angle of max GZ 16.000 < 25.0 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].name` | side clearance type g floor | Stability — laden | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].ok` | True | False | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].severity` | error | absent | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].message` | double bottom 0.80 m >= 0.60 m inland type-G floor (cl. 3.5.2) | GM 4.54 m (fluid), max GZ 1.82 m at 25° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].name` | double bottom type g floor | Stability — half laden | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[13].severity` | error | absent | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[14].message` | GM 2.75 m (fluid), max GZ 0.61 m at 16° — fails: Area 30–40° 0.023 < 0.03, Angle of max GZ 16.000 < 25.0 | GM 10.89 m (fluid), max GZ 3.35 m at 29° | changed |
| ... | 2649 more changed quantities | | | |

### Default moulded depth (#120) (2026-10-15)

Between `main 222d307` and `this branch d5ca0f9`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep default depth dry bulk 90x14 | `result` | fill: warning: Option 'sweep default depth dry bulk 90x14': `channel_bank_slope` was not stored in the file; wrote in the Defaults Profile value 3, marked default \| warning: Option 'sweep default depth dry bulk 90x14': `channel_current_kn` was not stored in the file; wrote in the Defaults Profile value 0, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep default depth gas 90x14 | `result` | fill: warning: Option 'sweep default depth gas 90x14': `channel_bank_slope` was not stored in the file; wrote in the Defaults Profile value 3, marked default \| warning: Option 'sweep default depth gas 90x14': `channel_current_kn` was not stored in the file; wrote in the Defaults Profile value 0, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |

### Vessel Class (#94) (2026-10-15)

Between `main 882b30b` and `this branch c78f2d5`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep optional vessel_class | `result` | fill: warning: Option 'sweep optional vessel_class': `channel_bank_slope` was not stored in the file; wrote in the Defaults Profile value 3, marked default \| warning: Option 'sweep optional vessel_class': `channel_current_kn` was not stored in the file; wrote in the Defaults Profile value 0, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |
| sweep optional vessel_scheme | `result` | fill: warning: Option 'sweep optional vessel_scheme': `channel_bank_slope` was not stored in the file; wrote in the Defaults Profile value 3, marked default \| warning: Option 'sweep optional vessel_scheme': `channel_current_kn` was not stored in the file; wrote in the Defaults Profile value 0, marked default \| ovcd fill: 1 error(s); nothing written | computed | changed |

### Gas tanks: IGC rules only (#175) (2026-10-15)

Between `main e9854b5` and `this branch 405fc8a`.

| Case | Quantity | Before | After | Change |
|---|---|---|---|---|
| sweep CN-derived liquid 1 (88x16.3) | `checks[12].message` | side clearance 2.15 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | side clearance 1.58 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].message` | GM 3.17 m (fluid), max GZ 1.08 m at 25° | GM 2.36 m (fluid), max GZ 0.55 m at 16° — fails: Area 30–40° 0.024 < 0.03, Angle of max GZ 16.000 < 25.0 | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[14].ok` | True | False | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[15].message` | GM 4.96 m (fluid), max GZ 2.09 m at 27° | GM 3.86 m (fluid), max GZ 1.65 m at 25° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[16].message` | GM 10.96 m (fluid), max GZ 3.22 m at 28° | GM 9.66 m (fluid), max GZ 3.05 m at 29° | changed |
| sweep CN-derived liquid 1 (88x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 14.74 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 15.88 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 1 (88x16.3) | `results.governs` | tank volume | draught — Draught limit | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[0].criteria[2].ok` | True | False | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.conditions[0].criteria[4].ok` | True | False | changed |
| sweep CN-derived liquid 1 (88x16.3) | `stability.ok` | True | False | changed |
| sweep CN-derived liquid 1 (88x16.3) | `warnings[0]` | Sightline needs 8.04 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 9.18 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[12].message` | side clearance 2.15 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | side clearance 2.22 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[14].message` | GM 2.41 m (fluid), max GZ 0.56 m at 16° — fails: Area 30–40° 0.029 < 0.03, Angle of max GZ 16.000 < 25.0 | GM 2.46 m (fluid), max GZ 0.58 m at 17° — fails: Angle of max GZ 17.000 < 25.0 | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[15].message` | GM 3.91 m (fluid), max GZ 1.67 m at 25° | GM 3.95 m (fluid), max GZ 1.69 m at 26° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[16].message` | GM 10.02 m (fluid), max GZ 3.09 m at 29° | GM 10.18 m (fluid), max GZ 3.11 m at 29° | changed |
| sweep CN-derived liquid 2 (130x16.3) | `checks[8].message` | raised eye 13.20 m >= obstruction 14.74 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 14.60 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 2 (130x16.3) | `stability.conditions[0].criteria[2].ok` | False | True | changed |
| sweep CN-derived liquid 2 (130x16.3) | `warnings[0]` | Sightline needs 8.04 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 7.90 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[12].message` | side clearance 2.60 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | side clearance 2.25 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[14].message` | GM 3.02 m (fluid), max GZ 0.68 m at 17° — fails: Angle of max GZ 17.000 < 25.0 | GM 2.75 m (fluid), max GZ 0.61 m at 16° — fails: Area 30–40° 0.023 < 0.03, Angle of max GZ 16.000 < 25.0 | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[15].message` | GM 4.76 m (fluid), max GZ 1.91 m at 25° | GM 4.54 m (fluid), max GZ 1.82 m at 25° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[16].message` | GM 11.76 m (fluid), max GZ 3.46 m at 29° | GM 10.89 m (fluid), max GZ 3.35 m at 29° | changed |
| sweep CN-derived liquid 3 (130x17.2) | `checks[8].message` | raised eye 13.20 m >= obstruction 14.80 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.20 m >= obstruction 15.50 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep CN-derived liquid 3 (130x17.2) | `stability.conditions[0].criteria[2].ok` | True | False | changed |
| sweep CN-derived liquid 3 (130x17.2) | `warnings[0]` | Sightline needs 8.10 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 8.80 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[13].message` | side clearance 1.00 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | side clearance 0.54 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[13].ok` | True | False | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[15].message` | GM 1.34 m (fluid), max GZ 0.32 m at 15° — fails: Area 30–40° -0.014 < 0.03, GZ at ≥ 30° 0.062 < 0.2, Angle of max GZ 15.000 < 25.0 | GM 0.91 m (fluid), max GZ 0.12 m at 8° — fails: Area 0–30° -0.036 < 0.055, Area 0–40° -0.148 < 0.09, Area 30–40° -0.113 < 0.03, GZ at ≥ 30° -0.467 < 0.2, Angle of max GZ 8.000 < 25.0 | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[16].message` | GM 2.25 m (fluid), max GZ 1.12 m at 27° | GM 1.59 m (fluid), max GZ 0.73 m at 26° | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[17].message` | GM 6.79 m (fluid), max GZ 2.31 m at 29° | GM 5.99 m (fluid), max GZ 2.17 m at 30° | changed |
| sweep gas IGC_2G_EXACT 90x14 | `checks[9].message` | raised eye 13.00 m >= obstruction 14.58 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.00 m >= obstruction 15.51 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| sweep gas IGC_2G_EXACT 90x14 | `stability.conditions[0].criteria[0].ok` | True | False | changed |
| sweep gas IGC_2G_EXACT 90x14 | `stability.conditions[0].criteria[1].ok` | True | False | changed |
| sweep gas IGC_2G_EXACT 90x14 | `warnings[0]` | Sightline needs 8.08 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | Sightline needs 9.01 m of lift; the column gives 6.00 m. Raise the column or lower the cargo top. | changed |
| sweep gas cargo LNG | `checks[13].message` | side clearance 1.00 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | side clearance 0.54 m >= 0.80 m inland type-G floor (cl. 3.5.2); IGC d(Vc) may require more | changed |
| sweep gas cargo LNG | `checks[13].ok` | True | False | changed |
| sweep gas cargo LNG | `checks[15].message` | GM 1.74 m (fluid), max GZ 0.64 m at 24° — fails: Angle of max GZ 24.000 < 25.0 | GM 1.22 m (fluid), max GZ 0.32 m at 16° — fails: Area 30–40° -0.011 < 0.03, GZ at ≥ 30° 0.083 < 0.2, Angle of max GZ 16.000 < 25.0 | changed |
| sweep gas cargo LNG | `checks[16].message` | GM 2.84 m (fluid), max GZ 1.39 m at 28° | GM 2.13 m (fluid), max GZ 1.06 m at 27° | changed |
| sweep gas cargo LNG | `checks[17].message` | GM 6.79 m (fluid), max GZ 2.31 m at 29° | GM 5.99 m (fluid), max GZ 2.17 m at 30° | changed |
| sweep gas cargo LNG | `checks[9].message` | raised eye 13.00 m >= obstruction 14.58 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | raised eye 13.00 m >= obstruction 15.51 m + 0.50 m margin (lift used 6.00 m of 6.00 m) | changed |
| ... | 5275 more changed quantities | | | |
