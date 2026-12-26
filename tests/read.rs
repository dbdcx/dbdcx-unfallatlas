//! The functions through `dbdcx-driver`, which answers their requests with the files of tests/answers: the first two
//! records of real answers, with short geometries and texts.

use std::cell::RefCell;
use std::sync::LazyLock;

use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::{Float64Type, Int64Type};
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
                DataType::Int64 => column.as_primitive::<Int64Type>().value(row).to_string(),
                DataType::Float64 => column.as_primitive::<Float64Type>().value(row).to_string(),
                DataType::Boolean => column.as_boolean().value(row).to_string(),
                _ => column.as_string::<i32>().value(row).to_owned(),
            }
        };
        (0..batch.num_rows()).map(value).collect::<Vec<_>>()
    };
    output.batches().unwrap().into_iter().flat_map(values).collect()
}

/// The archives have the first accidents of a year in the format of that year.
fn archives(request: &HttpRequest, _: usize) -> HttpResponse {
    let name = request
        .url
        .strip_prefix("https://www.opengeodata.nrw.de/produkte/transport_verkehr/unfallatlas/");
    respond(200, file(name.unwrap()))
}

#[test]
fn reads_the_accidents_of_a_year() {
    let source = Source::new(archives);
    let output = run("unfallatlas_accidents", [Argument::Integer(2025)], &source).unwrap();
    for (name, values) in [
        ("id", ["01250509171013352025", "01250405161013752025"]),
        ("state", ["01", "01"]),
        ("region", ["0", "0"]),
        ("district", ["60", "62"]),
        ("municipality", ["007", "053"]),
        ("year", ["2025", "2025"]),
        ("month", ["5", "4"]),
        ("hour", ["15", "14"]),
        ("weekday", ["6", "7"]),
        ("category", ["3", "3"]),
        ("kind", ["5", "0"]),
        ("type", ["3", "7"]),
        ("light", ["0", "0"]),
        ("road_condition", ["0", "0"]),
        ("with_bicycle", ["false", "true"]),
        ("with_car", ["true", "false"]),
        ("with_pedestrian", ["false", "false"]),
        ("with_motorcycle", ["false", "false"]),
        ("with_goods_vehicle", ["false", "false"]),
        ("with_other", ["false", "false"]),
        ("longitude", ["10.197759334000068", "10.173275287000024"]),
        ("latitude", ["53.92140297100008", "53.54239890100007"]),
        ("easting", ["578658.6458999999", "577747.0358999996"]),
        ("northing", ["5975441.506100001", "5933250.9822"]),
        ("plausibility", ["1", "1"]),
    ] {
        assert_eq!(column(&output, name), values, "{name}");
    }
    assert_eq!(source.requests.borrow().len(), 2);
}

/// The files of 2017 have other names for some fields, and not all of them.
#[test]
fn years_differ_in_their_fields() {
    let source = Source::new(archives);
    let output = run("unfallatlas_accidents", [Argument::Integer(2017)], &source).unwrap();
    for (name, values) in [
        ("id", ["01170113152013852017", "01170113171013912017"]),
        ("state", ["01", "01"]),
        ("region", ["0", "0"]),
        ("district", ["55", "60"]),
        ("municipality", ["012", "053"]),
        ("year", ["2017", "2017"]),
        ("month", ["1", "1"]),
        ("hour", ["5", "6"]),
        ("weekday", ["6", "6"]),
        ("category", ["2", "3"]),
        ("kind", ["9", "6"]),
        ("type", ["1", "2"]),
        ("light", ["2", "2"]),
        ("road_condition", ["2", "1"]),
        ("with_bicycle", ["false", "false"]),
        ("with_car", ["true", "false"]),
        ("with_pedestrian", ["false", "true"]),
        ("with_motorcycle", ["false", "false"]),
        ("with_goods_vehicle", ["NULL", "NULL"]),
        ("with_other", ["false", "true"]),
        ("longitude", ["10.609031240000036", "10.251497589000053"]),
        ("latitude", ["54.153150062000066", "53.86555142200007"]),
        ("easting", ["605079.4229", "582297.2184"]),
        ("northing", ["6001757.5547", "5969288.968"]),
        ("plausibility", ["NULL", "NULL"]),
    ] {
        assert_eq!(column(&output, name), values, "{name}");
    }
}

#[test]
fn other_years_are_an_error() {
    let source = Source::new(archives);
    assert_eq!(
        error("unfallatlas_accidents", [Argument::Integer(2015)], &source),
        "there are no accidents of 2015, only of 2017, 2025"
    );
    assert!(error("unfallatlas_accidents", [Argument::Integer(25)], &source).contains("not 25"));
}

#[test]
fn retries_when_the_server_fails() {
    let source = Source::new(|request, count| {
        if count < 2 {
            respond(503, "busy")
        } else {
            archives(request, count)
        }
    });
    run("unfallatlas_accidents", [Argument::Integer(2025)], &source).unwrap();
    let source = Source::new(|_, _| respond(404, "gone"));
    let message = error("unfallatlas_accidents", [Argument::Integer(2025)], &source);
    assert!(message.contains("HTTP 404"), "{message}");
}
