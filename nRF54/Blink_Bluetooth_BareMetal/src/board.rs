/* maps GPIO to the Seed nRF54LM20A pin names
https://wiki.seeedstudio.com/xiao_nrf54lm20a_getting_started/

*/

use embassy_nrf::peripherals::*;
use embassy_nrf::{Peri, Peripherals};

pub struct Board {
    pub a0: Peri<'static, P1_00>,
    pub a1: Peri<'static, P1_31>,
    pub a2: Peri<'static, P1_30>,
    pub a3: Peri<'static, P1_29>,

    pub sda: Peri<'static, P1_03>,
    pub scl: Peri<'static, P1_07>,

    pub tx: Peri<'static, P1_08>,
    pub rx: Peri<'static, P1_09>,

    pub sck: Peri<'static, P1_04>,
    pub miso: Peri<'static, P1_05>,
    pub mosi: Peri<'static, P1_06>,

    pub led_red: Peri<'static, P1_22>,
    pub led_green: Peri<'static, P1_24>,
    pub led_blue: Peri<'static, P1_23>,

    pub user_button: Peri<'static, P0_09>,
}

impl Board {
    pub fn new(p: Peripherals) -> Self {
        Self {
            a0: p.P1_00,
            a1: p.P1_31,
            a2: p.P1_30,
            a3: p.P1_29,

            sda: p.P1_03,
            scl: p.P1_07,

            tx: p.P1_08,
            rx: p.P1_09,

            sck: p.P1_04,
            miso: p.P1_05,
            mosi: p.P1_06,

            led_red: p.P1_22,
            led_green: p.P1_24,
            led_blue: p.P1_23,

            user_button: p.P0_09,
        }
    }
}
