#![cfg_attr(not(test), no_std)]

#[cfg(all(feature = "stm32", feature = "nrf"))]
compile_error!("Select only one platform feature at a time: `stm32` or `nrf`.");

pub mod icp10111;

pub use icp10111::{
    Calibration, Error, Icp10111, Measurement, MeasurementMode, RawMeasurement, ReadoutOrder,
};
