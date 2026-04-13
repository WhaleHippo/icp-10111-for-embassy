#![no_std]
#![no_main]

use defmt::{error, info, warn};
use embassy_executor::Spawner;
use embassy_nrf::twim::{Config as TwimConfig, Frequency, Twim};
use embassy_nrf::{bind_interrupts, peripherals};
use embassy_time::{Delay, Duration, Timer};
use icp_10111_for_embassy::{Icp10111, MeasurementMode};
use static_cell::StaticCell;
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    SERIAL0 => embassy_nrf::twim::InterruptHandler<peripherals::SERIAL0>;
});

static TWIM_TX_BUFFER: StaticCell<[u8; 16]> = StaticCell::new();

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_nrf::init(Default::default());

    let mut config = TwimConfig::default();
    config.frequency = Frequency::K400;

    let tx_buffer = TWIM_TX_BUFFER.init([0; 16]);
    let i2c = Twim::new(p.SERIAL0, Irqs, p.P0_26, p.P0_27, config, tx_buffer);
    let mut sensor = Icp10111::new(i2c);
    let mut delay = Delay;

    info!("nRF5340 application core ICP-10111 example start");
    info!("Assumed wiring: SERIAL0/TWIM0 SDA=P0.26, SCL=P0.27, addr=0x63");

    match sensor.initialize(&mut delay).await {
        Ok(device_id) => info!("ICP-10111 initialized, device id=0x{:04x}", device_id),
        Err(_) => {
            error!("ICP-10111 init failed on nRF5340 example wiring");
            loop {
                Timer::after(Duration::from_secs(1)).await;
            }
        }
    }

    loop {
        match sensor.read_measurement(MeasurementMode::Normal, &mut delay).await {
            Ok(measurement) => info!(
                "pressure={}Pa temperature={}C",
                measurement.pressure_pa,
                measurement.temperature_c
            ),
            Err(_) => warn!("measurement failed"),
        }

        Timer::after(Duration::from_secs(1)).await;
    }
}
