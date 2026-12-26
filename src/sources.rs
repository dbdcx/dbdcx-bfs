//! The functions: what they ask the source for, and their columns.

use dbdcx::Error;
use dbdcx::arrow_array::Array;
use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::Date64Type;
use dbdcx::functions::Metadata;

use crate::features::Source;
use crate::http::Url;
use crate::value::{Column, Type};

/// A date as `YYYY-MM-DD`; None if it is NULL.
fn date(call: &Metadata, position: usize) -> Result<Option<String>, Error> {
    let argument = call.constant_argument(position)?;
    if argument.is_null(0) {
        return Ok(None);
    }
    let date = argument.as_primitive::<Date64Type>().value_as_date(0);
    Ok(Some(date.ok_or("the date is out of range")?.to_string()))
}

/// The features of a layer.
fn layer(name: &str) -> Url {
    Url::new("https://www.imis.bfs.de/ogc/opendata/ows")
        .with("service", "WFS")
        .with("version", "2.0.0")
        .with("request", "GetFeature")
        .with("typeNames", format!("opendata:{name}"))
        .with("outputFormat", "application/json")
        .with("srsName", "EPSG:4326")
}

/// Gamma radiation at every probe, the last hour
pub struct Radiation;

impl Source for Radiation {
    const COLUMNS: &'static [Column] = &[
        ("station", "kenn", Type::Varchar),
        ("international_id", "id", Type::Varchar),
        ("name", "name", Type::Varchar),
        ("postal_code", "plz", Type::Varchar),
        ("status", "site_status_text", Type::Varchar),
        ("elevation", "height_above_sea", Type::Double),
        ("start", "start_measure", Type::Timestamp),
        ("end", "end_measure", Type::Timestamp),
        ("value", "value", Type::Double),
        ("value_cosmic", "value_cosmic", Type::Double),
        ("value_terrestrial", "value_terrestrial", Type::Double),
        ("unit", "unit", Type::Varchar),
        ("validated", "validated", Type::Boolean),
        ("geometry", "", Type::Geometry),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(layer("odlinfo_odl_1h_latest"))
    }
}

/// Gamma radiation at a probe: hours of the last week, or days of the last year
pub struct RadiationHistory;

impl Source for RadiationHistory {
    const COLUMNS: &'static [Column] = &[
        ("station", "kenn", Type::Varchar),
        ("name", "name", Type::Varchar),
        ("start", "start_measure", Type::Timestamp),
        ("end", "end_measure", Type::Timestamp),
        ("value", "value", Type::Double),
        ("unit", "unit", Type::Varchar),
        ("validated", "validated", Type::Boolean),
    ];

    fn url(call: &Metadata) -> Result<Url, Error> {
        let station = call.string_argument(0)?;
        // The server splits the parameters of a view at some characters
        if station.len() != 9 || !station.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(Error::new(format!(
                "station must be a number with 9 digits, not '{station}'"
            )));
        }
        let name = match call.optional_string_argument(1)?.as_deref() {
            None | Some("hour") => "odlinfo_timeseries_odl_1h",
            Some("day") => "odlinfo_timeseries_odl_24h",
            Some(other) => return Err(Error::new(format!("resolution must be hour or day, not '{other}'"))),
        };
        Ok(layer(name)
            .with("viewparams", format!("kenn:{station}"))
            .with("sortBy", "end_measure"))
    }
}

/// Highest UV index of each day at the stations, since 1996
pub struct UvIndex;

impl Source for UvIndex {
    const COLUMNS: &'static [Column] = &[
        ("station", "station_id", Type::Varchar),
        ("name", "station_name", Type::Varchar),
        ("operator", "betreiber", Type::Varchar),
        ("date", "date", Type::Date),
        ("uv_index", "uv_index", Type::Double),
        ("geometry", "", Type::Geometry),
    ];

    fn url(call: &Metadata) -> Result<Url, Error> {
        let mut conditions = Vec::new();
        if let Some(station) = call.optional_string_argument(0)? {
            conditions.push(format!("station_id = '{}'", station.replace('\'', "''")));
        }
        for (index, operator) in [(1, ">="), (2, "<=")] {
            if let Some(date) = date(call, index)? {
                conditions.push(format!("date {operator} '{date}'"));
            }
        }
        let url = layer("uv_index");
        Ok(if conditions.is_empty() {
            url
        } else {
            url.with("CQL_FILTER", conditions.join(" AND "))
        })
    }
}

/// Radon in homes by municipality
pub struct RadonHomes;

impl Source for RadonHomes {
    const COLUMNS: &'static [Column] = &[
        ("municipality_key", "AGS", Type::Varchar),
        ("name", "GEN", Type::Varchar),
        ("kind", "BEZ", Type::Varchar),
        ("radon", "AM", Type::Double),
        ("geometry", "", Type::Geometry),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(layer("radon_wohnraeume"))
    }
}
