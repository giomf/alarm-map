use std::fmt::Display;

use alarm_map_types::{Alarm, Category};
use leaflet::{
    CircleMarker, CircleOptions, LatLng, Map, MapOptions, Marker, Popup, PopupOptions, TileLayer,
    Tooltip, TooltipOptions,
};
use reqwest;
use wasm_bindgen::prelude::*;
use web_sys::console;

const ALARMS_URL: &str = "http://localhost:3000/alarms";

// Called when the wasm module is instantiated
#[wasm_bindgen(start)]
pub async fn main() -> Result<(), JsValue> {
    console::log_1(&"Running Leaflet example code in Rust.".into());

    let options = MapOptions::default();
    let map = Map::new("map", &options);
    map.set_view(&LatLng::new(53.551086, 9.993682), 12.0);

    add_tile_layer(&map);
    let alarms = fetch_alarms().await.unwrap();

    for alarm in alarms {
        let marker_options = match alarm.category {
            Category::Fire => {
                let red_circle = CircleOptions::new();
                red_circle.set_color("red".to_string());
                red_circle
            }
            Category::TechnicalAid => {
                let blue_circle = CircleOptions::new();
                blue_circle.set_color("blue".to_string());
                blue_circle
            }
            Category::FirstAid => {
                let green_circle = CircleOptions::new();
                green_circle.set_color("green".to_string());
                green_circle
            }
        };

        let popup = Popup::new(&PopupOptions::default(), None);
        popup.set_content(&alarm.to_string().replace("\n", "<br>").into());

        let tooltip = Tooltip::new(&TooltipOptions::default(), None);
        tooltip.set_content(
            &format!("{}<br>{}", alarm.time.start, alarm.code)
                .to_string()
                .into(),
        );

        CircleMarker::new_with_options(
            &LatLng::new(alarm.coordinates.north, alarm.coordinates.east),
            &marker_options,
        )
        .bind_tooltip(&tooltip)
        .bind_popup(&popup)
        .add_to(&map);
    }
    Ok(())
}

fn add_tile_layer(map: &Map) {
    TileLayer::new("https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png").add_to(map);
}

async fn fetch_alarms() -> Result<Vec<Alarm>, reqwest::Error> {
    let response = reqwest::get(ALARMS_URL).await?;
    let alarms = response.json().await?;
    Ok(alarms)
}
