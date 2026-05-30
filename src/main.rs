// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chrono::prelude::{Local};
use std::error::Error;
use slint::{SharedString};

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;

    ui.on_request_time({
        let ui_handle = ui.as_weak();
        move || {
            let datetime = Local::now();
            let time = datetime.format("%H:%M:%S").to_string();
            let date = datetime.format("%Y-%m-%d").to_string();
            let day_of_week = datetime.format("%A").to_string();
            let ui = ui_handle.unwrap();
            ui.set_time(SharedString::from(time));
            ui.set_date(SharedString::from(date));
            ui.set_day_of_week(SharedString::from(day_of_week));
        }
    });

    ui.run()?;

    Ok(())
}
