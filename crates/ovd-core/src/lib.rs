//! Pure calculation core for Open Vessel Designer.
//!
//! `no_std` plus `alloc`: no file, clock, environment or randomness access, so it builds for
//! `wasm32-unknown-unknown`. Modules mirror the Python core files one to one
//! (`src/ovd/core/<name>.py` -> `<name>.rs`). Every transcendental uses `libm`;
//! `clippy.toml` bans the standard-library versions, `powi` and `mul_add`.

#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod aft_arrangement;
pub mod atb;
pub mod barge_capacity;
pub mod barge_cost;
pub mod box_stability;
pub mod cargo;
pub mod checks;
pub mod collision_bulkhead;
pub mod compartments;
pub mod confined_water;
pub mod constants;
pub mod crew;
pub mod damage_cases;
pub mod damage_stability;
pub mod deckhouse_openings;
pub mod design_grid;
pub mod dry_bulk_cost;
pub mod electric_energy;
pub mod formation;
pub mod ga_adapter;
pub mod gas_arrangement;
pub mod gas_damage;
pub mod gas_fuel;
pub mod gas_separation;
pub mod gas_stability;
pub mod holding_profile;
pub mod holding_time;
pub mod holtrop_mennen;
pub mod hull;
pub mod hull_panels;
pub mod hull_plates;
pub mod hull_shell;
pub mod hydrostatics;
pub mod journey_derating;
pub mod liquid_bulk;
pub mod loading_conditions;
pub mod lpg_saturation;
pub mod machinery;
pub mod measured;
pub mod mesh;
pub mod methane_saturation;
pub mod models;
pub mod offsets;
pub mod powering;
pub mod pressure_vessel;
pub mod propulsor;
pub mod protective_location;
pub mod pyfmt;
pub mod pyint;
pub mod pystr;
mod pystr_tables;
pub mod rear_view;
pub mod resistance;
pub mod rooms;
pub mod rule_trace;
pub mod rules;
pub mod scantling_rules;
pub mod sections;
pub mod shipd;
pub mod squat;
pub mod stern_form;
pub mod tanks;
pub mod text;
pub mod tonnage;
pub mod tug_presets;
mod unprintable;
pub mod vent_mast;
pub mod vessel_classes;
pub mod vessel_model;
pub mod vessel_standards;
pub mod waves;
pub mod weights;
pub mod wheelhouse;
