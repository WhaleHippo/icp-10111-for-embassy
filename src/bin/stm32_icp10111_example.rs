#![no_std]
#![no_main]

use defmt::{error, info, warn};
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::i2c::{self, Config as I2cConfig, I2c, Master as I2cMaster};
use embassy_stm32::mode::Async;
use embassy_stm32::time::Hertz;
use embassy_stm32::{bind_interrupts, peripherals};
use embassy_time::{Delay, Duration, Timer};
use icp_10111_for_embassy::{Icp10111, MeasurementMode};
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    I2C1_EV => i2c::EventInterruptHandler<peripherals::I2C1>;
    I2C1_ER => i2c::ErrorInterruptHandler<peripherals::I2C1>;
    DMA1_STREAM0 => embassy_stm32::dma::InterruptHandler<peripherals::DMA1_CH0>;
    DMA1_STREAM6 => embassy_stm32::dma::InterruptHandler<peripherals::DMA1_CH6>;
});

type SensorI2c = I2c<'static, Async, I2cMaster>;
type Led = Output<'static>;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());

    let mut i2c_config = I2cConfig::default();
    i2c_config.frequency = Hertz::khz(400);

    let i2c: SensorI2c = I2c::new(
        p.I2C1,
        p.PB8,
        p.PB9,
        p.DMA1_CH6,
        p.DMA1_CH0,
        Irqs,
        i2c_config,
    );

    let mut led: Led = Output::new(p.PA5, Level::High, Speed::Low);
    let mut sensor = Icp10111::new(i2c);
    let mut delay = Delay;

    info!("STM32F401RE ICP-10111 example start");
    info!("Assumed wiring: I2C1 SCL=PB8, SDA=PB9, DMA TX=DMA1_CH6, DMA RX=DMA1_CH0, addr=0x63");

    match sensor.initialize(&mut delay).await {
        Ok(device_id) => info!("ICP-10111 initialized, device id=0x{:04x}", device_id),
        Err(_) => {
            error!("ICP-10111 init failed on STM32F401RE example wiring");
            blink_error(&mut led).await;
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

        led.toggle();
        Timer::after(Duration::from_secs(1)).await;
    }
}

async fn blink_error(led: &mut Led) -> ! {
    loop {
        led.set_low();
        Timer::after_millis(100).await;
        led.set_high();
        Timer::after_millis(100).await;
    }
}
