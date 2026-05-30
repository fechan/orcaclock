// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chrono::prelude::{Local};
use std::error::Error;
use slint::{SharedString};
#[cfg(feature = "framebuffer")]
use slint_backend_linuxfb::LinuxFbPlatformBuilder;

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    #[cfg(feature = "framebuffer")]
    {
        let platform = LinuxFbPlatformBuilder::new()
            .with_framebuffer("/dev/fb0")
            .with_input_autodiscovery(true)
            .build()
            .unwrap();
        slint::platform::set_platform(Box::new(platform)).unwrap();
    }

    let ui = AppWindow::new()?;

    ui.on_request_time({
        let ui_handle = ui.as_weak();
        move || {
            let datetime = Local::now();
            let time = datetime.format("%H:%M").to_string();
            let date = datetime.format("%B %e, %Y").to_string();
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
