//! Unfallatlas: Road Accidents in Germany. accidents.rs reads the archives, parser.rs their files, and columns.rs
//! has the columns.

mod accidents;
mod columns;
mod http;
mod parser;
mod value;

dbdcx::export! {
    table "unfallatlas_accidents" => accidents::ReadAccidents,
}
