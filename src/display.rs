use esp_hal::i2c::master::{I2c};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};
use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::*,
};
use embedded_graphics::mono_font::iso_8859_3::FONT_10X20;
use embedded_graphics::mono_font::MonoTextStyleBuilder;
use embedded_graphics::text::{Baseline, Text};
use esp_hal::Blocking;
use ssd1306::mode::BufferedGraphicsMode;



pub struct Display<'a>{
    driver: Ssd1306<
        I2CInterface<I2c<'a,Blocking>>,
        DisplaySize128x64,
        BufferedGraphicsMode<DisplaySize128x64>,>
}

impl<'a> Display <'a>{
    pub fn new(i2c: I2c<'a,Blocking>) -> Self {
        let interface = I2CDisplayInterface::new(i2c);
        let mut driver = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
            .into_buffered_graphics_mode();

        driver.init().unwrap();

        Self {driver}

    }

    pub fn init(&mut self){
        self.driver.clear_buffer()
    }
    pub fn default (&mut self){
        self.driver.clear_buffer();

        let text_style = MonoTextStyleBuilder::new()
            .font(&FONT_10X20)
            .text_color(BinaryColor::On)
            .build();

        Text::with_baseline("RUSTY ZEN!", Point::new(15,20), text_style, Baseline::Top)
            .draw(&mut self.driver)
            .unwrap();

        self.driver.flush().unwrap();
    }

    pub fn green(&mut self){
        self.driver.clear_buffer();

        let text_style = MonoTextStyleBuilder::new()
            .font(&FONT_10X20)
            .text_color(BinaryColor::On)
            .build();

        Text::with_baseline("GREEN", Point::new(0,0), text_style, Baseline::Top)
            .draw(&mut self.driver)
            .unwrap();
        Text::with_baseline("GREEN", Point::new(20,20), text_style, Baseline::Top)
            .draw(&mut self.driver)
            .unwrap();
        Text::with_baseline("GREEN", Point::new(40,40), text_style, Baseline::Top)
            .draw(&mut self.driver)
            .unwrap();

        self.driver.flush().unwrap();

    }


}

