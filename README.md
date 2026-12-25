<div align="center">

# 🥁 Air Drums

**Swing a sensor. Hear a drum.**

A real-time USB MIDI drumstick built with embedded Rust.

[![CI](https://github.com/bensaid25/air-drums/actions/workflows/ci.yml/badge.svg)](https://github.com/bensaid25/air-drums/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-no__std-orange?logo=rust)
![MCU](https://img.shields.io/badge/MCU-STM32F103C8T6-blue)
![License](https://img.shields.io/badge/license-MIT-green)

</div>

> 🚧 **Work in progress:** the project is being set up. Features below are goals until ticked in the roadmap.

## 🎯 The idea

Hold an MPU6050 motion sensor like a drumstick and hit the air. An STM32 "Blue Pill" detects the hit and sends a MIDI note to your computer over USB, so any drum software can play it.

## ⚙️ How it works

```mermaid
flowchart LR
    A[🖐️ Swing] --> B[MPU6050]
    B -->|I²C| C[STM32F103<br/>hit detection]
    C -->|USB MIDI| D[💻 PC]
    D --> E[🔊 Drum sound]
```

## ✨ Planned features

- Single-hit detection without double triggers
- Volume that follows swing speed
- Snare, hi-hat or tom chosen by tilt or twist
- Two drumsticks

## 📏 Engineering challenges

| Constraint | Target |
|---|---|
| RAM | 20 KB |
| Math | No floating-point unit |
| Latency (end of swing to sound) | Under 20 ms, **measured** |
| Testing | Hit detection testable on a PC |

## 🔌 Hardware

- STM32F103C8T6 (Blue Pill)
- MPU6050 accelerometer and gyroscope
- ST-Link programmer

**Planned wiring**

| MPU6050 | Blue Pill |
|---|---|
| VCC | 3V3 |
| GND | GND |
| SCL | PB6 |
| SDA | PB7 |

| ST-Link | Blue Pill |
|---|---|
| SWDIO | PA13 |
| SWCLK | PA14 |
| GND | GND |
| 3V3 | 3V3 (only when USB is unplugged) |

## 🧰 Stack

Rust (`no_std`) · Embassy (`embassy-stm32`, `embassy-usb`) · probe-rs · GitHub Actions

## 🚀 Getting started

```bash
git clone https://github.com/bensaid25/air-drums.git
cd air-drums
cargo test --workspace
```

Firmware flashing instructions will come with v0.1.

## 🗺️ Roadmap

- [ ] **v0.1** Blink, USB MIDI, IMU swing plots
- [ ] **v0.2** Single-hit detection
- [ ] **v0.3** Hit sent as a MIDI note
- [ ] **v0.4** Swing speed mapped to volume
- [ ] **v0.5** Drum selection by tilt or twist
- [ ] **v1.0** Second stick


## ⏱️ Latency

*Not measured yet. Method and results will be published here.*

## 📄 License

[MIT](LICENSE) © 2026 Chadha Ben Said
