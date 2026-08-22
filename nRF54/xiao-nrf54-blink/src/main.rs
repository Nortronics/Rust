#![no_std]
#![no_main]

mod board; // use the GPIO definitions in the board.rs

use defmt::info;
use embassy_executor::Spawner;
use embassy_nrf::gpio::{Level, Output, OutputDrive};
use embassy_time::Timer;

use {defmt_rtt as _, panic_probe as _};

use board::Board; // brings the Board type from your board.rs module into scope in main.rs.

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    info!("Program started");

    let p = embassy_nrf::init(Default::default());

    info!("Embassy initialised");

    let mut led = Output::new(
         board.led_green, // use the LED named in board.rs
         // p.P1_22, // Alternative using GPIO name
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