//! Reads the accidents of a year: a ZIP file with one file of delimited values, whose names change with the years.

use std::io::{Cursor, Read};

use dbdcx::Error;
use dbdcx::arrow_buffer::Buffer;
use dbdcx::functions::{Description, Function, HostContext, Metadata, RunContext, TableWork, Unit, Worker};
use dbdcx::runtime::logging::Level;
use serde::Deserialize;
use serde_json::json;
use zip::ZipArchive;

use crate::columns::COLUMNS;
use crate::http::{self, log};
use crate::parser::Parser;
use crate::value::{self, BatchBuilder};

const URL: &str = "https://www.opengeodata.nrw.de/produkte/transport_verkehr/unfallatlas/";
/// The bytes that are parsed before the rows are emitted
const PIECE: usize = 64 * 1024;

pub struct ReadAccidents;

fn year(call: &Metadata) -> Result<i64, Error> {
    let year = call.integer_argument(0)?;
    if !(1000..=9999).contains(&year) {
        return Err(Error::new(format!("year must be a year like 2025, not {year}")));
    }
    Ok(year)
}

impl Function for ReadAccidents {
    /// The columns are known, so planning needs no requests.
    async fn describe_call(call: &Metadata, _: &HostContext) -> Result<Description, Error> {
        year(call)?;
        Ok(Description {
            progress: Unit::Rows,
            ..Description::from_schema(&value::schema(COLUMNS))?
        })
    }

    async fn run(call: &Metadata, cx: &mut RunContext) -> Result<(), Error> {
        cx.yield_work(TableWork::new(read).constant_state(call.bytes()).produces_output())
            .await?;
        Ok(())
    }
}

#[derive(Deserialize)]
struct Index {
    datasets: Vec<Dataset>,
}

#[derive(Deserialize)]
struct Dataset {
    /// `Unfallorte2025`
    name: String,
    files: Vec<File>,
}

#[derive(Deserialize)]
struct File {
    /// `Unfallorte2025_EPSG25832_CSV.zip`, or the same as a Shapefile
    name: String,
}

/// The name of the ZIP file of a year.
fn file(index: &[u8], year: i64) -> Result<String, Error> {
    let error = |_| Error::new(format!("the list of the years is no JSON: {}", http::excerpt(index)));
    let index: Index = serde_json::from_slice(index).map_err(error)?;
    let mut years = Vec::new();
    for dataset in index.datasets {
        let Some(number) = dataset.name.strip_prefix("Unfallorte") else {
            continue;
        };
        let csv = dataset.files.into_iter().find(|file| file.name.ends_with("_CSV.zip"));
        if let Some(csv) = csv {
            if number == year.to_string() {
                return Ok(csv.name);
            }
            years.push(number.to_owned());
        }
    }
    years.sort();
    let years = years.join(", ");
    Err(Error::new(format!("there are no accidents of {year}, only of {years}")))
}

async fn read(call: &Buffer, worker: &mut Worker) -> Result<Vec<u8>, Error> {
    let year = year(&Metadata::parse(call.to_vec())?)?;
    let index = http::get(worker.host(), &format!("{URL}index.json")).await?;
    let name = file(&index, year)?;
    let archive = http::get(worker.host(), &format!("{URL}{name}")).await?;
    let error = |problem: String| Error::new(format!("{name}: {problem}"));
    let mut archive = ZipArchive::new(Cursor::new(archive)).map_err(|e| error(e.to_string()))?;
    // The others are descriptions
    let mut largest = (0, None);
    for index in 0..archive.len() {
        let size = archive.by_index(index).map_err(|e| error(e.to_string()))?.size();
        if size > largest.0 {
            largest = (size, Some(index));
        }
    }
    let index = largest.1.ok_or_else(|| error("the archive is empty".into()))?;
    let mut accidents = archive.by_index(index).map_err(|e| error(e.to_string()))?;

    let mut batch = BatchBuilder::new(COLUMNS);
    let mut parser = Parser::new(b';', COLUMNS);
    let mut piece = vec![0; PIECE];
    loop {
        let read = accidents.read(&mut piece).map_err(|e| error(e.to_string()))?;
        if read == 0 {
            break;
        }
        parser.push(&piece[..read], &mut batch)?;
        if batch.is_full() {
            batch.emit(worker).await?;
        }
    }
    parser.finish(&mut batch)?;
    batch.emit(worker).await?;
    log(Level::Trace, "read", json!({"rows": parser.rows}));
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn years_have_a_file() {
        let index = br#"{"metafiles": [], "datasets": [
            {"name": "Unfallorte2025", "files": [{"name": "b_CSV.zip"}, {"name": "b_Shape.zip"}]},
            {"name": "Unfallorte2016", "files": [{"name": "a_Shape.zip"}, {"name": "a_CSV.zip"}]}]}"#;
        assert_eq!(file(index, 2016).unwrap(), "a_CSV.zip");
        let message = file(index, 2015).unwrap_err().0;
        assert_eq!(message, "there are no accidents of 2015, only of 2016, 2025");
        assert!(file(b"<html>", 2016).unwrap_err().0.contains("<html>"));
    }
}
