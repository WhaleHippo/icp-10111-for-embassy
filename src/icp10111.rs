use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::i2c::I2c;

const CRC8_POLYNOMIAL: u8 = 0x31;
const CRC8_INIT: u8 = 0xFF;
const SOFT_RESET_COMMAND: [u8; 2] = [0x80, 0x5D];
const READ_ID_COMMAND: [u8; 2] = [0xEF, 0xC8];
const OTP_SETUP_COMMAND: [u8; 5] = [0xC5, 0x95, 0x00, 0x66, 0x9C];
const OTP_READ_COMMAND: [u8; 2] = [0xC7, 0xF7];
const EXPECTED_PRODUCT_CODE: u16 = 0x08;
const PRODUCT_CODE_MASK: u16 = 0x003F;
const PRESSURE_CAL_POINTS_PA: [f32; 3] = [45_000.0, 80_000.0, 105_000.0];
const LUT_LOWER: f32 = 3.5 * ((1u32 << 20) as f32);
const LUT_UPPER: f32 = 11.5 * ((1u32 << 20) as f32);
const QUADR_FACTOR: f32 = 1.0 / 16_777_216.0;
const OFFSET_FACTOR: f32 = 2048.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MeasurementMode {
    LowPower,
    Normal,
    LowNoise,
    UltraLowNoise,
}

impl MeasurementMode {
    pub const fn command(self, order: ReadoutOrder) -> u16 {
        match (self, order) {
            (Self::LowPower, ReadoutOrder::TemperatureFirst) => 0x609C,
            (Self::Normal, ReadoutOrder::TemperatureFirst) => 0x6825,
            (Self::LowNoise, ReadoutOrder::TemperatureFirst) => 0x70DF,
            (Self::UltraLowNoise, ReadoutOrder::TemperatureFirst) => 0x7866,
            (Self::LowPower, ReadoutOrder::PressureFirst) => 0x401A,
            (Self::Normal, ReadoutOrder::PressureFirst) => 0x48A3,
            (Self::LowNoise, ReadoutOrder::PressureFirst) => 0x5059,
            (Self::UltraLowNoise, ReadoutOrder::PressureFirst) => 0x58E0,
        }
    }

    pub const fn wait_time_us(self) -> u32 {
        match self {
            Self::LowPower => 2_000,
            Self::Normal => 7_000,
            Self::LowNoise => 24_000,
            Self::UltraLowNoise => 95_000,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ReadoutOrder {
    TemperatureFirst,
    PressureFirst,
}

#[derive(Clone, Copy, Debug)]
pub struct Calibration {
    pub coefficients: [i16; 4],
}

impl Calibration {
    pub const fn new(coefficients: [i16; 4]) -> Self {
        Self { coefficients }
    }

    pub fn compensate(&self, raw: RawMeasurement) -> Measurement {
        let temperature_c = -45.0 + (175.0 / 65_536.0) * raw.temperature_raw as f32;
        let t = raw.temperature_raw as f32 - 32_768.0;
        let coeffs = self.coefficients.map(|value| value as f32);

        let s1 = LUT_LOWER + (coeffs[0] * t * t) * QUADR_FACTOR;
        let s2 = OFFSET_FACTOR * coeffs[3] + (coeffs[1] * t * t) * QUADR_FACTOR;
        let s3 = LUT_UPPER + (coeffs[2] * t * t) * QUADR_FACTOR;

        let [a, b, c] = calculate_conversion_constants(PRESSURE_CAL_POINTS_PA, [s1, s2, s3]);
        let pressure_pa = a + b / (c + raw.pressure_raw as f32);

        Measurement {
            pressure_pa,
            temperature_c,
        }
    }
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct RawMeasurement {
    pub pressure_raw: u32,
    pub temperature_raw: u16,
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Measurement {
    pub pressure_pa: f32,
    pub temperature_c: f32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error<E> {
    I2c(E),
    CrcMismatch { expected: u8, actual: u8 },
    InvalidProductCode(u16),
    CalibrationNotLoaded,
}

pub struct Icp10111<I2C> {
    i2c: I2C,
    address: u8,
    calibration: Option<Calibration>,
}

impl<I2C> Icp10111<I2C> {
    pub const DEFAULT_ADDRESS: u8 = 0x63;

    pub const fn new(i2c: I2C) -> Self {
        Self::new_with_address(i2c, Self::DEFAULT_ADDRESS)
    }

    pub const fn new_with_address(i2c: I2C, address: u8) -> Self {
        Self {
            i2c,
            address,
            calibration: None,
        }
    }

    pub fn calibration(&self) -> Option<Calibration> {
        self.calibration
    }

    pub fn release(self) -> I2C {
        self.i2c
    }

    pub fn ensure_product_code(&self, device_id: u16) -> Result<(), Error<I2C::Error>>
    where
        I2C: I2c,
    {
        let product_code = device_id & PRODUCT_CODE_MASK;
        if product_code == EXPECTED_PRODUCT_CODE {
            Ok(())
        } else {
            Err(Error::InvalidProductCode(device_id))
        }
    }
}

impl<I2C> Icp10111<I2C>
where
    I2C: I2c,
{
    pub async fn initialize<D>(&mut self, delay: &mut D) -> Result<u16, Error<I2C::Error>>
    where
        D: DelayNs,
    {
        self.soft_reset(delay).await?;
        let device_id = self.read_id().await?;
        self.ensure_product_code(device_id)?;
        let calibration = self.read_calibration().await?;
        self.calibration = Some(calibration);
        Ok(device_id)
    }

    pub async fn soft_reset<D>(&mut self, delay: &mut D) -> Result<(), Error<I2C::Error>>
    where
        D: DelayNs,
    {
        self.write_bytes(&SOFT_RESET_COMMAND).await?;
        delay.delay_us(170).await;
        Ok(())
    }

    pub async fn read_id(&mut self) -> Result<u16, Error<I2C::Error>> {
        self.write_bytes(&READ_ID_COMMAND).await?;

        let mut response = [0u8; 3];
        self.read_bytes(&mut response).await?;
        verify_crc_word(response[0], response[1], response[2])?;

        Ok(u16::from_be_bytes([response[0], response[1]]))
    }

    pub async fn read_calibration(&mut self) -> Result<Calibration, Error<I2C::Error>> {
        self.write_bytes(&OTP_SETUP_COMMAND).await?;

        let mut coefficients = [0i16; 4];
        for coefficient in &mut coefficients {
            self.write_bytes(&OTP_READ_COMMAND).await?;

            let mut response = [0u8; 3];
            self.read_bytes(&mut response).await?;
            verify_crc_word(response[0], response[1], response[2])?;
            *coefficient = i16::from_be_bytes([response[0], response[1]]);
        }

        Ok(Calibration::new(coefficients))
    }

    pub async fn read_raw_measurement<D>(
        &mut self,
        mode: MeasurementMode,
        order: ReadoutOrder,
        delay: &mut D,
    ) -> Result<RawMeasurement, Error<I2C::Error>>
    where
        D: DelayNs,
    {
        let command = mode.command(order).to_be_bytes();
        self.write_bytes(&command).await?;
        delay.delay_us(mode.wait_time_us()).await;

        let mut response = [0u8; 9];
        self.read_bytes(&mut response).await?;

        verify_crc_word(response[0], response[1], response[2])?;
        verify_crc_word(response[3], response[4], response[5])?;
        verify_crc_word(response[6], response[7], response[8])?;

        let raw = match order {
            ReadoutOrder::TemperatureFirst => RawMeasurement {
                temperature_raw: u16::from_be_bytes([response[0], response[1]]),
                pressure_raw: ((response[3] as u32) << 16)
                    | ((response[4] as u32) << 8)
                    | response[6] as u32,
            },
            ReadoutOrder::PressureFirst => RawMeasurement {
                pressure_raw: ((response[0] as u32) << 16)
                    | ((response[1] as u32) << 8)
                    | response[3] as u32,
                temperature_raw: u16::from_be_bytes([response[6], response[7]]),
            },
        };

        Ok(raw)
    }

    pub async fn read_measurement<D>(
        &mut self,
        mode: MeasurementMode,
        delay: &mut D,
    ) -> Result<Measurement, Error<I2C::Error>>
    where
        D: DelayNs,
    {
        let calibration = self.calibration.ok_or(Error::CalibrationNotLoaded)?;
        let raw = self
            .read_raw_measurement(mode, ReadoutOrder::PressureFirst, delay)
            .await?;
        Ok(calibration.compensate(raw))
    }

    async fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), Error<I2C::Error>> {
        self.i2c.write(self.address, bytes).await.map_err(Error::I2c)
    }

    async fn read_bytes(&mut self, bytes: &mut [u8]) -> Result<(), Error<I2C::Error>> {
        self.i2c.read(self.address, bytes).await.map_err(Error::I2c)
    }
}

fn verify_crc_word<E>(msb: u8, lsb: u8, actual_crc: u8) -> Result<(), Error<E>> {
    let expected_crc = crc8(&[msb, lsb]);
    if expected_crc == actual_crc {
        Ok(())
    } else {
        Err(Error::CrcMismatch {
            expected: expected_crc,
            actual: actual_crc,
        })
    }
}

fn crc8(bytes: &[u8]) -> u8 {
    let mut crc = CRC8_INIT;

    for byte in bytes {
        crc ^= *byte;
        for _ in 0..8 {
            crc = if (crc & 0x80) != 0 {
                (crc << 1) ^ CRC8_POLYNOMIAL
            } else {
                crc << 1
            };
        }
    }

    crc
}

fn calculate_conversion_constants(pressure_pa: [f32; 3], pressure_lut: [f32; 3]) -> [f32; 3] {
    let c = (pressure_lut[0] * pressure_lut[1] * (pressure_pa[0] - pressure_pa[1])
        + pressure_lut[1] * pressure_lut[2] * (pressure_pa[1] - pressure_pa[2])
        + pressure_lut[2] * pressure_lut[0] * (pressure_pa[2] - pressure_pa[0]))
        / (pressure_lut[2] * (pressure_pa[0] - pressure_pa[1])
            + pressure_lut[0] * (pressure_pa[1] - pressure_pa[2])
            + pressure_lut[1] * (pressure_pa[2] - pressure_pa[0]));
    let a = (pressure_pa[0] * pressure_lut[0]
        - pressure_pa[1] * pressure_lut[1]
        - (pressure_pa[1] - pressure_pa[0]) * c)
        / (pressure_lut[0] - pressure_lut[1]);
    let b = (pressure_pa[0] - a) * (pressure_lut[0] + c);

    [a, b, c]
}

#[cfg(test)]
mod tests {
    use super::{Calibration, RawMeasurement, crc8};

    #[test]
    fn crc_matches_datasheet_examples() {
        assert_eq!(crc8(&[0x00]), 0xAC);
        assert_eq!(crc8(&[0xBE, 0xEF]), 0x92);
    }

    #[test]
    fn compensation_returns_finite_values() {
        let calibration = Calibration::new([1000, 2000, 3000, 4000]);
        let measurement = calibration.compensate(RawMeasurement {
            pressure_raw: 8_000_000,
            temperature_raw: 32_000,
        });

        assert!(measurement.pressure_pa.is_finite());
        assert!(measurement.temperature_c.is_finite());
    }
}
