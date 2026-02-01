#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use defmt::info;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use {esp_backtrace as _, esp_println as _};
use esp_hal::i2c::master::{Config as I2cConfig, I2c};
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig};
use esp_hal::delay::Delay;
use rustyZen::display::Display;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();



#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    // generator version: 1.2.0

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);


    let mut x_button = Output::new(peripherals.GPIO7, Level::High, OutputConfig::default());
    let dpad_up = Input::new(peripherals.GPIO5, InputConfig::default());

    let delay = Delay::new();

    let i2c = I2c::new(peripherals.I2C0, I2cConfig::default())
        .unwrap()
        .with_sda(peripherals.GPIO8)
        .with_scl(peripherals.GPIO9);

    let mut display = Display::new(i2c);

    display.init();
    display.default();


    loop {
        if dpad_up.is_low() {
            info!("Dpadup pressed.");
            display.green();
            x_button.set_low();
            delay.delay_millis(510);
            x_button.set_high();
            display.default()
        }


    }


}

