use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Alarm {
    pub category: Category,
    pub code: String,
    pub address: Address,
    pub coordinates: Coordinates,
    pub time: Time,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub enum Category {
    #[default]
    Fire,
    TechnicalAid,
    FirstAid,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Address {
    pub street: String,
    pub house_number: Option<String>,
    pub postal_code: String,
    pub location: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Coordinates {
    pub north: f64,
    pub east: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Time {
    pub start: NaiveDateTime,
    pub out: Option<NaiveDateTime>,
    pub arrived: Option<NaiveDateTime>,
    pub end: NaiveDateTime,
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

impl Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {}\n{} {}",
            self.street,
            self.house_number.clone().unwrap_or_default(),
            self.postal_code,
            self.location
        )
    }
}

impl Display for Alarm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}<br>{}\n{}", self.time.start, self.code, self.address)
    }
}
