use calamine::{Data, DataType, Reader, Xlsx, open_workbook};
use chrono::NaiveDateTime;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize)]
pub struct Alarm {
    pub category: Category,
    pub code: String,
    pub address: Address,
    pub coordinates: Coordinates,
    pub time: Time,
}

#[derive(Debug, Clone, Default, Serialize)]
pub enum Category {
    #[default]
    Fire,
    TechnicalAid,
    FirstAid,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Address {
    street: String,
    house_number: Option<String>,
    postal_code: String,
    location: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Coordinates {
    north: f32,
    east: f32,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Time {
    start: NaiveDateTime,
    out: Option<NaiveDateTime>,
    arrived: Option<NaiveDateTime>,
    end: NaiveDateTime,
}

#[derive(Debug)]
struct ColumnIndices {
    category: usize,
    start: usize,
    out: usize,
    arrived: usize,
    end: usize,
    street: usize,
    house_number: usize,
    postal_code: usize,
    location: usize,
    code: usize,
    coordinates_n: usize,
    coordinates_e: usize,
}

impl From<&str> for Category {
    fn from(value: &str) -> Self {
        match value {
            "Brand Einsatz" => Self::Fire,
            "Technischer Einsatz" => Self::TechnicalAid,
            "Erstversorgung" => Self::FirstAid,
            _ => unreachable!("Failed to convert {value} into enum value"),
        }
    }
}
impl ColumnIndices {
    fn new(headers: &[String]) -> Self {
        let find_index = |header_name: &str| -> usize {
            headers
                .iter()
                .position(|h| h == header_name)
                .expect(&format!("Failed to find {} index", header_name))
        };

        Self {
            category: find_index("Kategorie"),
            start: find_index("Erst-Alarmierung"),
            out: find_index("Ausfahrt"),
            arrived: find_index("Am Einsatzort"),
            end: find_index("Ende"),
            street: find_index("Straße/Objekt"),
            house_number: find_index("Hausnummer"),
            postal_code: find_index("PLZ"),
            location: find_index("Ort"),
            code: find_index("Erst-Alarmstichwort"),
            coordinates_n: find_index("Koordinaten N"),
            coordinates_e: find_index("Koordinaten E"),
        }
    }
}

pub fn read_excel(file: &Path) -> Vec<Alarm> {
    let mut excel: Xlsx<_> = open_workbook(file).expect("Failed to read workbook");
    let sheet = excel
        .worksheet_range_at(0)
        .expect("Failed to find workspace")
        .unwrap();

    let headers = sheet.headers().unwrap();
    let indices = ColumnIndices::new(&headers);

    sheet
        .range((1, 0), sheet.end().unwrap())
        .rows()
        .map(|row| {
            let category = parse_string_from_cell(row, indices.category)
                .expect("Failed to get category cell")
                .as_str()
                .into();

            let time = Time {
                start: parse_datetime_from_cell(row, indices.start, "start")
                    .expect("Failed to get start time"),
                out: parse_datetime_from_cell(row, indices.out, "out"),
                arrived: parse_datetime_from_cell(row, indices.arrived, "arrived"),
                end: parse_datetime_from_cell(row, indices.end, "end")
                    .expect("Failed to get end time"),
            };

            // Extract address components
            let address = Address {
                street: parse_string_from_cell(row, indices.street)
                    .expect("Failed to get street cell"),
                house_number: parse_string_from_cell(row, indices.house_number),
                postal_code: parse_string_from_cell(row, indices.postal_code)
                    .expect("Failed to get postal_code cell"),
                location: parse_string_from_cell(row, indices.location)
                    .expect("Failed to get location cell"),
            };

            let coordinates = Coordinates {
                north: parse_coordinate_from_cell(row, indices.coordinates_n, "north"),
                east: parse_coordinate_from_cell(row, indices.coordinates_e, "east"),
            };

            // Extract alarm code
            let code = parse_string_from_cell(row, indices.code).expect("Failed to get code cell");

            Alarm {
                category,
                code,
                address,
                coordinates,
                time,
            }
        })
        .collect()
}

/// Parse a string value from an Excel cell
fn parse_string_from_cell(row: &[Data], idx: usize) -> Option<String> {
    row.get(idx)
        .and_then(|cell| cell.get_string())
        .map(|s| s.to_string())
}

/// Parse a datetime string from an Excel cell
fn parse_datetime_from_cell(row: &[Data], idx: usize, field_name: &str) -> Option<NaiveDateTime> {
    let datetime_str = parse_string_from_cell(row, idx);

    if datetime_str.is_none() {
        return None;
    }
    Some(
        NaiveDateTime::parse_from_str(&datetime_str.unwrap(), "%d.%m.%Y %H:%M:%S")
            .expect(&format!("Failed to parse {} datetime", field_name)),
    )
}

/// Parse a coordinate value from an Excel cell
fn parse_coordinate_from_cell(row: &[Data], idx: usize, field_name: &str) -> f32 {
    row.get(idx)
        .and_then(|cell| match cell {
            Data::Float(f) => Some(*f as f32),
            Data::String(s) => s.parse::<f32>().ok(),
            _ => None,
        })
        .expect(&format!("Failed to get {} coordinate", field_name))
}
