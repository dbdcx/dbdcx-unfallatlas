//! Parses delimited values in pieces. The first record has the names of the fields.

use std::borrow::Cow;

use csv_core::{ReadRecordResult, Reader, ReaderBuilder};
use dbdcx::Error;

use crate::value::{BatchBuilder, Cell, Column, Type};

pub struct Parser {
    reader: Reader,
    columns: &'static [Column],
    /// The field of each column; None before the first record
    fields: Option<Vec<Option<usize>>>,
    /// The values of the current record, the bytes written, the ends of its fields and how many there are
    output: Vec<u8>,
    written: usize,
    ends: Vec<usize>,
    ended: usize,
    pub rows: u64,
}

impl Parser {
    pub fn new(delimiter: u8, columns: &'static [Column]) -> Self {
        Self {
            reader: ReaderBuilder::new().delimiter(delimiter).build(),
            columns,
            fields: None,
            output: vec![0; 4096],
            written: 0,
            ends: vec![0; 64],
            ended: 0,
            rows: 0,
        }
    }

    /// Adds the records that end in the next piece of the file.
    pub fn push(&mut self, piece: &[u8], batch: &mut BatchBuilder) -> Result<(), Error> {
        if piece.is_empty() {
            return Ok(());
        }
        self.parse(piece, batch)
    }

    /// Adds the last record if no line break ends it.
    pub fn finish(&mut self, batch: &mut BatchBuilder) -> Result<(), Error> {
        self.parse(&[], batch)
    }

    /// An empty input is the end of the file.
    fn parse(&mut self, mut input: &[u8], batch: &mut BatchBuilder) -> Result<(), Error> {
        let end = input.is_empty();
        loop {
            let (output, ends) = (&mut self.output[self.written..], &mut self.ends[self.ended..]);
            let (result, read, written, ended) = self.reader.read_record(input, output, ends);
            input = &input[read..];
            self.written += written;
            self.ended += ended;
            match result {
                ReadRecordResult::InputEmpty if !end => return Ok(()),
                ReadRecordResult::InputEmpty => {}
                ReadRecordResult::OutputFull => self.output.resize(self.output.len() * 2, 0),
                ReadRecordResult::OutputEndsFull => self.ends.resize(self.ends.len() * 2, 0),
                ReadRecordResult::Record => {
                    self.record(batch)?;
                    (self.written, self.ended) = (0, 0);
                    // Else the next read would take the end of the input for the end of the file
                    if input.is_empty() && !end {
                        return Ok(());
                    }
                }
                ReadRecordResult::End => return Ok(()),
            }
        }
    }

    fn record(&mut self, batch: &mut BatchBuilder) -> Result<(), Error> {
        let field = |index: usize| {
            let start = if index == 0 { 0 } else { self.ends[index - 1] };
            String::from_utf8_lossy(&self.output[start..self.ends[index]])
        };
        let Some(fields) = &self.fields else {
            let names: Vec<_> = (0..self.ended).map(field).collect();
            self.fields = Some(find(self.columns, &names)?);
            return Ok(());
        };
        let cells = fields.iter().zip(self.columns).map(|(index, column)| {
            let value = index.filter(|index| *index < self.ended).map(field)?;
            cell(value, column)
        });
        batch.add(cells);
        self.rows += 1;
        Ok(())
    }
}

/// The field of each column. A column has the names of its field in the files, separated by `|`: they change with the
/// years. A file does not have to have all.
fn find(columns: &[Column], names: &[Cow<str>]) -> Result<Vec<Option<usize>>, Error> {
    let names: Vec<_> = names.iter().map(|name| name.trim_start_matches('\u{feff}')).collect();
    let field = |(_, known, _): &Column| {
        known
            .split('|')
            .find_map(|known| names.iter().position(|name| *name == known))
    };
    let fields: Vec<_> = columns.iter().map(field).collect();
    if fields.iter().all(Option::is_none) {
        return Err(Error::new(format!("the file has other fields: {}", names.join(", "))));
    }
    Ok(fields)
}

/// Numbers have a decimal comma.
fn cell<'a>(value: Cow<'a, str>, (_, _, kind): &Column) -> Cell<'a> {
    match kind {
        _ if value.is_empty() => None,
        Type::Double => Some(value.replace(',', ".").into()),
        _ => Some(value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COLUMNS: &[Column] = &[("b", "B", Type::Varchar), ("a", "A", Type::Varchar)];

    /// Parses a text in pieces of a size and returns how many rows it has.
    fn rows(text: &str, size: usize) -> Result<u64, Error> {
        let mut batch = BatchBuilder::new(COLUMNS);
        let mut parser = Parser::new(b';', COLUMNS);
        for piece in text.as_bytes().chunks(size) {
            parser.push(piece, &mut batch)?;
        }
        parser.finish(&mut batch)?;
        Ok(parser.rows)
    }

    #[test]
    fn records_can_end_anywhere() {
        let long = "x".repeat(10_000);
        for text in [
            "\u{feff}A;B\r\n1;2\r\n\r\n3;\"4\n;\"\r\n".to_owned(),
            "A;B\n1;2\n3;4".to_owned(),
            format!("A;B\n1;{long}\n3;{long}\n"),
        ] {
            for size in [1, 2, 3, 7, 100_000] {
                assert_eq!(rows(&text, size).unwrap(), 2, "{size}");
            }
        }
        assert_eq!(rows("A;B\n", 1).unwrap(), 0);
    }

    #[test]
    fn a_file_with_other_fields_is_an_error() {
        assert!(rows("<html>\n", 100).unwrap_err().0.contains("<html>"));
    }

    #[test]
    fn numbers_have_a_decimal_comma() {
        let value = |text: &'static str, kind| cell(text.into(), &("", "", kind));
        assert_eq!(value("10,5", Type::Double).as_deref(), Some("10.5"));
        assert_eq!(value("10,5", Type::Varchar).as_deref(), Some("10,5"));
        assert_eq!(value("", Type::Varchar), None);
    }

    #[test]
    fn fields_can_have_other_names() {
        let columns: &[Column] = &[("a", "A|OLD_A", Type::Varchar), ("b", "B", Type::Varchar)];
        assert_eq!(find(columns, &["OLD_A".into()]).unwrap(), [Some(0), None]);
    }
}
