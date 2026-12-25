#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());
    info!("Air Drums starting");

    // Active-low LED: High means off
    let mut led = Output::new(p.PC13, Level::High, Speed::Low);

    loop {
        led.set_low(); // on
        Timer::after_millis(500).await;

        led.set_high(); // off
        Timer::after_millis(500).await;
    }
}
