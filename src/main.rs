#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_rp::gpio::{Level, Output};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    // The onboard LED of a regular Pico is on GP25 (not on a Pico W).
    let mut led = Output::new(p.PIN_25, Level::Low);

    loop {
        info!("on");
        led.set_high();
        Timer::after_millis(500).await;

        info!("off");
        led.set_low();
        Timer::after_millis(500).await;
    }
}
