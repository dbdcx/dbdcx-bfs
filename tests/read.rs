//! The functions through `dbdcx-driver`, which answers their requests with the files of tests/answers: the first two
//! records of real answers, with short geometries and texts.

use std::cell::RefCell;
use std::sync::LazyLock;

use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::{Date32Type, Float64Type, TimestampMicrosecondType};
use dbdcx::arrow_array::{Array, RecordBatch};
use dbdcx::arrow_schema::DataType;
use dbdcx_driver::{Argument, Call, Extension, Host, HttpRequest, HttpResponse, Kind, Output, Result};

static EXTENSION: LazyLock<Extension> = LazyLock::new(|| {
    let path = std::env::var_os("EXTENSION_WASM").expect("EXTENSION_WASM is set by bazel test");
    Extension::load_file(path).unwrap()
});

/// Answers requests with a function that also gets the number of the requests before, and keeps them.
struct Source<F> {
    answer: F,
    requests: RefCell<Vec<HttpRequest>>,
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Source<F> {
    fn new(answer: F) -> Self {
        Self {
            answer,
            requests: RefCell::default(),
        }
    }
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Host for Source<F> {
    fn http(&self, request: HttpRequest) -> Result<HttpResponse> {
        let count = self.requests.borrow().len();
        self.requests.borrow_mut().push(request.clone());
        Ok((self.answer)(&request, count))
    }
}

fn respond(status: u16, body: impl Into<Vec<u8>>) -> HttpResponse {
    HttpResponse {
        status,
        headers: Vec::new(),
        body: body.into(),
    }
}

fn file(name: &str) -> Vec<u8> {
    std::fs::read(format!("tests/answers/{name}")).unwrap()
}

fn text(text: &str) -> Argument {
    Argument::Text(text.into())
}

fn run(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> Result<Output> {
    let mut call = Call::new(Kind::Table, function);
    call.arguments = arguments.into();
    let output = EXTENSION.run(&call, host)?;
    assert_eq!(output.live_http_requests, 0, "every request was dropped");
    Ok(output)
}

fn error(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> String {
    match run(function, arguments, host) {
        Ok(_) => panic!("{function} did not fail"),
        Err(error) => error.0,
    }
}

/// The values of a column as texts, `NULL` for NULL. Dates are days since 1970, and times microseconds.
fn column(output: &Output, name: &str) -> Vec<String> {
    let values = |batch: RecordBatch| {
        let column = batch
            .column_by_name(name)
            .unwrap_or_else(|| panic!("a column {name}"))
            .clone();
        let value = move |row| {
            if column.is_null(row) {
                return "NULL".to_owned();
            }
            match column.data_type() {
                DataType::Float64 => column.as_primitive::<Float64Type>().value(row).to_string(),
                DataType::Boolean => column.as_boolean().value(row).to_string(),
                DataType::Date32 => column.as_primitive::<Date32Type>().value(row).to_string(),
                DataType::Timestamp(_, _) => column.as_primitive::<TimestampMicrosecondType>().value(row).to_string(),
                _ => column.as_string::<i32>().value(row).to_owned(),
            }
        };
        (0..batch.num_rows()).map(value).collect::<Vec<_>>()
    };
    output.batches().unwrap().into_iter().flat_map(values).collect()
}

/// Runs a function whose requests go to the URL and are answered with the file, and compares some columns.
fn reads(function: &str, arguments: impl Into<Vec<Argument>>, url: &str, answer: &str, columns: &[(&str, &[&str])]) {
    let source = Source::new(|_, _| respond(200, file(answer)));
    let output = run(function, arguments, &source).unwrap();
    for request in source.requests.borrow().iter() {
        assert!(
            request.method == "GET" && request.url.starts_with(url),
            "{}",
            request.url
        );
    }
    for (name, values) in columns {
        assert_eq!(column(&output, name), *values, "{name}");
    }
}

#[test]
fn reads_bfs_radiation() {
    reads(
        "bfs_radiation",
        [],
        "https://www.imis.bfs.de/ogc/opendata/ows",
        "bfs_radiation.json",
        &[
            ("station", &["072320641", "084370860"]),
            ("international_id", &["DEZ0994", "DEZ1352"]),
            ("name", &["Karlshausen", "Ostrach"]),
            ("postal_code", &["54673", "88356"]),
            ("status", &["in Betrieb", "in Betrieb"]),
            ("elevation", &["510", "650"]),
            ("start", &["1798275600000000", "1798275600000000"]),
            ("end", &["1798279200000000", "1798279200000000"]),
            ("value", &["0.127", "0.102"]),
            ("value_cosmic", &["0.049", "0.051"]),
            ("value_terrestrial", &["0.077", "0.051"]),
            ("unit", &["µSv/h", "µSv/h"]),
            ("validated", &["true", "true"]),
            ("geometry", &["POINT (6.23 50.02)", "POINT (9.37 47.95)"]),
        ],
    );
}

#[test]
fn reads_bfs_radiation_history() {
    reads(
        "bfs_radiation_history",
        [text("072351521")],
        "https://www.imis.bfs.de/ogc/opendata/ows",
        "bfs_radiation_history.json",
        &[
            ("station", &["072351521", "072351521"]),
            ("name", &["Zerf", "Zerf"]),
            ("start", &["1797678000000000", "1797681600000000"]),
            ("end", &["1797681600000000", "1797685200000000"]),
            ("value", &["0.169", "0.148"]),
            ("unit", &["µSv/h", "µSv/h"]),
            ("validated", &["true", "true"]),
        ],
    );
}

#[test]
fn reads_bfs_uv_index() {
    reads(
        "bfs_uv_index",
        [text("HP"), text("2026-07-02"), text("2026-07-03")],
        "https://www.imis.bfs.de/ogc/opendata/ows",
        "bfs_uv_index.json",
        &[
            ("station", &["HP", "HP"]),
            ("name", &["Hohenpeißenberg", "Hohenpeißenberg"]),
            ("operator", &["Deutscher Wetterdienst", "Deutscher Wetterdienst"]),
            ("date", &["20636", "20637"]),
            ("uv_index", &["9", "9"]),
            ("geometry", &["POINT (11.011 47.801)", "POINT (11.011 47.801)"]),
        ],
    );
}

#[test]
fn reads_bfs_radon_homes() {
    reads(
        "bfs_radon_homes",
        [],
        "https://www.imis.bfs.de/ogc/opendata/ows",
        "bfs_radon_homes.json",
        &[
            ("municipality_key", &["01001000", "01002000"]),
            ("name", &["Flensburg", "Kiel"]),
            ("kind", &["Stadt", "Stadt"]),
            ("radon", &["49", "42"]),
        ],
    );
}

#[test]
fn retries_when_the_server_fails() {
    let source = Source::new(|_, count| match count {
        0 | 1 => respond(503, "busy"),
        _ => respond(200, file("bfs_radiation.json")),
    });
    run("bfs_radiation", [], &source).unwrap();
    let source = Source::new(|_, _| respond(503, "busy"));
    let message = error("bfs_radiation", [], &source);
    assert!(message.contains("HTTP 503") && message.contains("busy"), "{message}");
    assert_eq!(source.requests.borrow().len(), 3);
    let source = Source::new(|_, _| respond(404, "gone"));
    assert!(error("bfs_radiation", [], &source).contains("HTTP 404"));
    assert_eq!(source.requests.borrow().len(), 1);
}

#[test]
fn a_station_has_9_digits() {
    let source = Source::new(|_, _| respond(200, file("bfs_radiation_history.json")));
    for station in ["", "1", "07235152;", "0723515210"] {
        assert!(error("bfs_radiation_history", [text(station)], &source).contains("9 digits"));
    }
    assert!(source.requests.borrow().is_empty());
    run("bfs_radiation_history", [text("072351521"), text("day")], &source).unwrap();
    let url = &source.requests.borrow()[0].url;
    assert!(
        url.contains("odl_24h&") && url.contains("viewparams=kenn%3A072351521"),
        "{url}"
    );
}

#[test]
fn the_uv_index_has_conditions() {
    let source = Source::new(|_, _| respond(200, file("bfs_uv_index.json")));
    run("bfs_uv_index", [], &source).unwrap();
    assert!(!source.requests.borrow()[0].url.contains("CQL_FILTER"));
    run(
        "bfs_uv_index",
        [text("O'X"), Argument::Null, text("2026-07-03")],
        &source,
    )
    .unwrap();
    let url = &source.requests.borrow()[1].url;
    let filter = "&CQL_FILTER=station_id%20%3D%20%27O%27%27X%27%20AND%20date%20%3C%3D%20%272026-07-03%27";
    assert!(url.ends_with(filter), "{url}");
    let message = error("bfs_uv_index", [Argument::Null, text("July")], &source);
    assert_eq!(message, "start must be a date like 2026-07-01, not 'July'");
}
