# RustyZen

An embedded Rust project for Xbox controller modding using an ESP32-C3 microcontroller. This project interfaces with Xbox Series X/S (1914) controller PCBs to provide automated button triggering, specifically optimized for NBA 2K perfect shot timing.

## Overview

RustyZen is a no_std embedded application inspired by CronusZen that:
- Interfaces with Xbox Series X/S controller test points via GPIO
- Monitors D-pad Up button press
- Automatically triggers X button for 510ms (optimized for NBA 2K perfect shot timing)
- Displays status on an SSD1306 OLED display (128x64)
- Originally written in C++, now rewritten in Rust

This project is an open-source, DIY alternative to commercial controller modding devices, built with Rust for reliability and performance.

## Hardware Requirements

- **Microcontroller**: ESP32-C3
- **Xbox Controller**: Series X/S (1914 PCB version)
- **Display**: SSD1306 OLED (128x64) via I2C (optional, for status display)
- **Wiring**: ESP32-C3 connected to Xbox controller test points

### ESP32-C3 GPIO Connections

- **GPIO5**: D-pad Up button input (monitors controller D-pad Up press)
- **GPIO7**: X button output (triggers controller X button)
- **GPIO8**: I2C SDA (for OLED display)
- **GPIO9**: I2C SCL (for OLED display)

### Xbox Controller Test Points

Test point information for the 1914 controller PCB can be found at:
- [AcidMods Forum - XBX/XBS Controller PCB Scans, Traces and Info - 1914](https://acidmods.com/forum/index.php?topic=44711.0)

Key test points used:
- **TP22**: X button (Button/Power Board)
- **TP43**: Guide button (Button/Power Board) - for D-pad Up monitoring
- Additional test points may be required depending on your wiring configuration

## Prerequisites

- Rust toolchain (stable, with `rust-src` component)
- `riscv32imc-unknown-none-elf` target
- `espflash` or `cargo-espflash` for flashing
- `probe-rs` (optional, for debugging)

## Setup

1. **Install Rust toolchain**:
   ```bash
   rustup toolchain install stable
   rustup component add rust-src
   ```

2. **Add the RISC-V target**:
   ```bash
   rustup target add riscv32imc-unknown-none-elf
   ```

3. **Install espflash** (for flashing):
   ```bash
   cargo install espflash
   ```

## Building

Build the project:
```bash
cargo build
```

Build for release (optimized):
```bash
cargo build --release
```

## Flashing

Flash to your ESP32-C3 device:
```bash
espflash flash --chip esp32c3 target/riscv32imc-unknown-none-elf/debug/rustyZen
```

Or for release builds:
```bash
espflash flash --chip esp32c3 target/riscv32imc-unknown-none-elf/release/rustyZen
```

## Project Structure

```
rustyZen/
├── src/
│   ├── lib.rs          # Library module exports
│   ├── display.rs      # SSD1306 display driver wrapper
│   └── bin/
│       └── main.rs     # Main application entry point
├── Cargo.toml          # Project dependencies and configuration
├── rust-toolchain.toml # Rust toolchain configuration
└── README.md           # This file
```

## Features

- **Xbox Controller Integration**: Direct GPIO interface with controller test points
- **Automated Button Triggering**: Press D-pad Up to automatically trigger X button for 510ms
- **NBA 2K Optimization**: Timing specifically tuned for perfect shot mechanics
- **Display Module**: SSD1306 OLED display shows "RUSTY ZEN!" and timing information
- **Button Handling**: GPIO input detection for D-pad Up monitoring
- **Text Rendering**: Uses embedded-graphics for monospace font rendering
- **Optimized Builds**: Configured for embedded targets with size optimizations

## How It Works

1. The ESP32-C3 monitors GPIO5 (connected to D-pad Up test point)
2. When D-pad Up is pressed, the device:
   - Displays "GREEN" status on the OLED
   - Triggers GPIO7 (connected to X button test point) LOW for 510ms
   - Returns GPIO7 to HIGH
   - Resets display to default state
3. The 510ms timing is optimized for NBA 2K's perfect shot window

## Dependencies

- `esp-hal`: ESP32 hardware abstraction layer
- `ssd1306`: SSD1306 OLED display driver
- `embedded-graphics`: Graphics primitives and text rendering
- `defmt`: Efficient logging framework for embedded systems
- `esp-backtrace`: Backtrace support for debugging
- `esp-println`: Print macros for ESP32

## Configuration

The project is configured for:
- **CPU Clock**: Maximum speed
- **Optimization**: Size-optimized builds (`opt-level = "s"`)
- **Debug**: Debug symbols enabled in release builds
- **LTO**: Full LTO enabled in release builds
- **Timing**: 510ms X button press duration (configurable in `main.rs`)

## Notes

- This project was originally written in C++ and has been rewritten in Rust
- The timing (510ms) is specifically tuned for NBA 2K perfect shot mechanics
- Ensure proper wiring and test point connections to avoid damaging your controller
- Use at your own risk - modifying controllers may void warranties
- Inspired by CronusZen

## References

- [AcidMods Forum - XBX/XBS Controller PCB Scans, Traces and Info - 1914](https://acidmods.com/forum/index.php?topic=44711.0) - Test point documentation and schematics
- CronusZen - Commercial controller modding device that inspired this project