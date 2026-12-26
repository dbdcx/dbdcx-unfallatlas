//! The columns, and the names of their fields in the files of the years.

use crate::value::{Column, Type};

pub const COLUMNS: &[Column] = &[
    ("id", "UIDENTSTLAE|UIDENTSTLA", Type::Varchar),
    ("state", "ULAND", Type::Varchar),
    ("region", "UREGBEZ", Type::Varchar),
    ("district", "UKREIS", Type::Varchar),
    ("municipality", "UGEMEINDE", Type::Varchar),
    ("year", "UJAHR", Type::BigInt),
    ("month", "UMONAT", Type::BigInt),
    ("hour", "USTUNDE", Type::BigInt),
    ("weekday", "UWOCHENTAG", Type::BigInt),
    ("category", "UKATEGORIE", Type::BigInt),
    ("kind", "UART", Type::BigInt),
    ("type", "UTYP1", Type::BigInt),
    ("light", "ULICHTVERH|LICHT", Type::BigInt),
    (
        "road_condition",
        "IstStrassenzustand|IstStrasse|STRZUSTAND",
        Type::BigInt,
    ),
    ("with_bicycle", "IstRad", Type::Boolean),
    ("with_car", "IstPKW", Type::Boolean),
    ("with_pedestrian", "IstFuss", Type::Boolean),
    ("with_motorcycle", "IstKrad", Type::Boolean),
    ("with_goods_vehicle", "IstGkfz", Type::Boolean),
    ("with_other", "IstSonstige|IstSonstig", Type::Boolean),
    ("longitude", "XGCSWGS84", Type::Double),
    ("latitude", "YGCSWGS84", Type::Double),
    ("easting", "LINREFX", Type::Double),
    ("northing", "LINREFY", Type::Double),
    ("plausibility", "PLST", Type::BigInt),
];
