//! BfS: Radiation and UV in Germany. sources.rs has what the functions ask for and their columns, and features.rs
//! their implementation.

mod features;
mod geometry;
mod http;
mod sources;
mod time;
mod value;

use features::Read;

dbdcx::export! {
    table "bfs_radiation" => Read<sources::Radiation>,
    table "bfs_radiation_history" => Read<sources::RadiationHistory>,
    table "bfs_uv_index" => Read<sources::UvIndex>,
    table "bfs_radon_homes" => Read<sources::RadonHomes>,
}
