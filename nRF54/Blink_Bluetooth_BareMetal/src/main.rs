#![no_std]
#![no_main]

use defmt::{info, unwrap, warn};
use embassy_executor::Spawner;
use embassy_futures::join::join;
use embassy_nrf::gpio::{Level, Output, OutputDrive};
use embassy_nrf::{bind_interrupts, config, cracen, mode::Blocking};
use nrf_sdc::mpsl::MultiprotocolServiceLayer;
use nrf_sdc::{self as sdc, mpsl};
use static_cell::StaticCell;
use trouble_host::prelude::*;

use {defmt_rtt as _, panic_probe as _};

const CONNECTIONS_MAX: usize = 1;
const L2CAP_CHANNELS_MAX: usize = 2;
const L2CAP_TX_QUEUE: u8 = 3;
const L2CAP_RX_QUEUE: u8 = 3;
const DEVICE_NAME: &str = "XIAO nRF54";

bind_interrupts!(struct Irqs {
    SWI00 => nrf_sdc::mpsl::LowPrioInterruptHandler;
    CLOCK_POWER => nrf_sdc::mpsl::ClockInterruptHandler;
    RADIO_0 => nrf_sdc::mpsl::HighPrioInterruptHandler;
    TIMER10 => nrf_sdc::mpsl::HighPrioInterruptHandler;
    GRTC_3 => nrf_sdc::mpsl::HighPrioInterruptHandler;
});

#[gatt_server]
struct Server {
    led_service: LedService,
}

/// Write 0x00 or 0x01 to control the green LED.
#[gatt_service(uuid = "7e2a0001-8e22-4541-9d4c-21edae82ed19")]
struct LedService {
    #[characteristic(
        uuid = "7e2a0002-8e22-4541-9d4c-21edae82ed19",
        read,
        write,
        value = false
    )]
    enabled: bool,
}

#[embassy_executor::task]
async fn mpsl_task(mpsl: &'static MultiprotocolServiceLayer<'static>) -> ! {
    mpsl.run().await
}

fn build_sdc<'d, const N: usize>(
    peripherals: nrf_sdc::Peripherals<'d>,
    rng: &'d mut cracen::Cracen<'static, Blocking>,
    mpsl: &'d MultiprotocolServiceLayer,
    memory: &'d mut sdc::Mem<N>,
) -> Result<nrf_sdc::SoftdeviceController<'d>, nrf_sdc::Error> {
    sdc::Builder::new()?
        .support_adv()
        .support_peripheral()
        .peripheral_count(1)?
        .buffer_cfg(
            DefaultPacketPool::MTU as u16,
            DefaultPacketPool::MTU as u16,
            L2CAP_TX_QUEUE,
            L2CAP_RX_QUEUE,
        )?
        .build(peripherals, rng, mpsl, memory)
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let mut config = config::Config::default();
    config.clock_speed = config::ClockSpeed::CK128;
    config.hfclk_source = config::HfclkSource::ExternalXtal;
    config.lfclk_source = config::LfclkSource::ExternalXtal;
    let p = embassy_nrf::init(config);

    let mpsl_peripherals = mpsl::Peripherals::new(
        p.GRTC_CH7,
        p.GRTC_CH8,
        p.GRTC_CH9,
        p.GRTC_CH10,
        p.GRTC_CH11,
        p.TIMER10,
        p.TIMER20,
        p.TEMP,
        p.PPI10_CH0,
        p.PPI20_CH1,
        p.PPIB11_CH0,
        p.PPIB21_CH0,
    );
    let lfclk_config = mpsl::raw::mpsl_clock_lfclk_cfg_t {
        source: mpsl::raw::MPSL_CLOCK_LF_SRC_XTAL as u8,
        rc_ctiv: 0,
        rc_temp_ctiv: 0,
        accuracy_ppm: 50,
        skip_wait_lfclk_started: false,
    };

    static MPSL: StaticCell<MultiprotocolServiceLayer> = StaticCell::new();
    let mpsl = MPSL.init(unwrap!(MultiprotocolServiceLayer::new(
        mpsl_peripherals,
        Irqs,
        lfclk_config,
    )));
    let task = mpsl_task(mpsl).unwrap();
    spawner.spawn(task);

    let sdc_peripherals = sdc::Peripherals::new(
        p.PPI00_CH1,
        p.PPI00_CH3,
        p.PPI10_CH1,
        p.PPI10_CH2,
        p.PPI10_CH3,
        p.PPI10_CH4,
        p.PPI10_CH5,
        p.PPI10_CH6,
        p.PPI10_CH7,
        p.PPI10_CH8,
        p.PPI10_CH9,
        p.PPI10_CH10,
        p.PPI10_CH11,
        p.PPIB00_CH1,
        p.PPIB00_CH2,
        p.PPIB00_CH3,
        p.PPIB10_CH1,
        p.PPIB10_CH2,
        p.PPIB10_CH3,
    );

    let mut green_led = Output::new(p.P1_24, Level::High, OutputDrive::Standard);
    let mut blue_led = Output::new(p.P1_23, Level::High, OutputDrive::Standard);
    let mut rng = cracen::Cracen::new_blocking(p.CRACEN);
    let mut sdc_memory = sdc::Mem::<4720>::new();
    let controller = unwrap!(build_sdc(sdc_peripherals, &mut rng, mpsl, &mut sdc_memory));

    info!("Bluetooth initialised");
    run_bluetooth(controller, &mut green_led, &mut blue_led).await;
}

async fn run_bluetooth<C: Controller>(
    controller: C,
    green_led: &mut Output<'_>,
    blue_led: &mut Output<'_>,
) {
    // Give each deployed board its own address if several will operate nearby.
    let address = Address::random([0xe5, 0x41, 0x54, 0x00, 0x00, 0xc1]);
    let mut resources: HostResources<DefaultPacketPool, CONNECTIONS_MAX, L2CAP_CHANNELS_MAX> =
        HostResources::new();
    let stack = trouble_host::new(controller, &mut resources)
        .set_random_address(address)
        .build();
    let runner = stack.runner();
    let mut peripheral = stack.peripheral();
    let server = unwrap!(Server::new_with_config(GapConfig::Peripheral(
        PeripheralConfig {
            name: DEVICE_NAME,
            appearance: &appearance::power_device::GENERIC_POWER_DEVICE,
        }
    )));

    join(ble_runner(runner), async {
        loop {
            green_led.set_high();
            blue_led.set_high();
            info!("Advertising as {}", DEVICE_NAME);

            match advertise(&mut peripheral, &server).await {
                Ok(connection) => {
                    info!("Bluetooth connected");
                    blue_led.set_low();
                    let _ = handle_gatt(&server, &connection, green_led).await;
                    info!("Bluetooth disconnected");
                }
                Err(error) => warn!("Advertising failed: {:?}", defmt::Debug2Format(&error)),
            }
        }
    })
    .await;
}

async fn ble_runner<C: Controller, P: PacketPool>(mut runner: Runner<'_, C, P>) {
    loop {
        if let Err(error) = runner.run().await {
            panic!("Bluetooth runner failed: {:?}", defmt::Debug2Format(&error));
        }
    }
}

async fn advertise<'values, 'server, C: Controller>(
    peripheral: &mut Peripheral<'values, C, DefaultPacketPool>,
    server: &'server Server<'values>,
) -> Result<GattConnection<'values, 'server, DefaultPacketPool>, BleHostError<C::Error>> {
    let mut data = [0; 31];
    let length = AdStructure::encode_slice(
        &[
            AdStructure::Flags(LE_GENERAL_DISCOVERABLE | BR_EDR_NOT_SUPPORTED),
            AdStructure::CompleteLocalName(DEVICE_NAME.as_bytes()),
        ],
        &mut data,
    )?;
    let advertiser = peripheral
        .advertise(
            &Default::default(),
            Advertisement::ConnectableScannableUndirected {
                adv_data: &data[..length],
                scan_data: &[],
            },
        )
        .await?;
    Ok(advertiser.accept().await?.with_attribute_server(server)?)
}

async fn handle_gatt<P: PacketPool>(
    server: &Server<'_>,
    connection: &GattConnection<'_, '_, P>,
    green_led: &mut Output<'_>,
) -> Result<(), Error> {
    let led_handle = server.led_service.enabled.handle;
    let mut led_enabled = false;

    loop {
        match connection.next().await {
            GattConnectionEvent::Disconnected { .. } => break,
            GattConnectionEvent::Gatt { event } => {
                let reply = match event {
                    GattEvent::Read(event) if event.handle() == led_handle => {
                        event.accept_unprocessed(&led_enabled)
                    }
                    GattEvent::Write(event) if event.handle() == led_handle => {
                        match event.validate(1, 1) {
                            Ok(()) => {
                                event.with_data(|offset, data| {
                                    if offset == 0 && data.len() == 1 {
                                        led_enabled = data[0] != 0;
                                    }
                                });
                                if led_enabled {
                                    green_led.set_low();
                                } else {
                                    green_led.set_high();
                                }
                                info!("Green LED: {}", led_enabled);
                                event.accept_unprocessed()
                            }
                            Err(error) => event.reject(error),
                        }
                    }
                    _ => event.accept(),
                };

                if let Ok(reply) = reply {
                    reply.send().await;
                }
            }
            _ => {}
        }
    }

    green_led.set_high();
    Ok(())
}
