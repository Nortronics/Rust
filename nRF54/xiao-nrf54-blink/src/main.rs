#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_nrf::gpio::{Level, Output, OutputDrive};
use embassy_time::Timer;

use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    info!("Program started");

    let p = embassy_nrf::init(Default::default());

    info!("Embassy initialised");

    let mut led = Output::new(
        p.P1_22,
        Level::High,
        OutputDrive::Standard,
    );

    info!("Red LED configured");

    loop {
        info!("LED ON");
        led.set_low();
        Timer::after_millis(500).await;

        info!("LED OFF");
        led.set_high();
        Timer::after_millis(500).await;
    }
}