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
use esp_hal::{main};
use esp_hal::time::{Duration, Instant};
use {esp_backtrace as _, esp_println as _};
use esp_hal::i2c::master::{Config as I2cConfig, I2c};
use esp_hal::gpio::{Input, Output, Level, OutputConfig, InputConfig};
use esp_hal::delay::Delay;
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};
use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::*,
};
use embedded_graphics::mono_font::iso_8859_3::FONT_10X20;
use embedded_graphics::mono_font::MonoTextStyleBuilder;
use embedded_graphics::text::{Baseline, Text};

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

    let interface = I2CDisplayInterface::new(i2c);

    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();
    display.init().unwrap();

    let text_style = MonoTextStyleBuilder::new()
        .font(&FONT_10X20)
        .text_color(BinaryColor::On)
        .build();

    Text::with_baseline("RUSTY ZEN!", Point::new(15,20), text_style, Baseline::Top)
        .draw(&mut display)
        .unwrap();

    display.flush().unwrap();




    loop {
        if dpad_up.is_low() {
            info!("Dpadup pressed.");
            display.clear_buffer();
            Text::with_baseline("GREEN", Point::new(0,0), text_style, Baseline::Top)
                .draw(&mut display)
                .unwrap();
            Text::with_baseline("GREEN", Point::new(20,20), text_style, Baseline::Top)
                .draw(&mut display)
                .unwrap();
            Text::with_baseline("GREEN", Point::new(40,40), text_style, Baseline::Top)
                .draw(&mut display)
                .unwrap();
            display.flush().unwrap();
            x_button.set_low();
            delay.delay_millis(510);
            x_button.set_high();
            display.clear_buffer();
            Text::with_baseline("RUSTY ZEN!", Point::new(15,20), text_style, Baseline::Top)
                .draw(&mut display)
                .unwrap();
            display.flush().unwrap();


        }

        // if x_button.is_set_low() {
        //     info!("Button pressed.");
        //     x_button.set_high();
        // }

        let delay_start = Instant::now();

        while delay_start.elapsed() < Duration::from_millis(500) {}
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.0.0/examples
}

