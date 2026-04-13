# icp-10111-for-embassy

An async Rust driver for the TDK/InvenSense ICP-10111 barometric pressure and temperature sensor, designed for Embassy-style embedded projects.

## Design goals

- Keep the core driver lightweight and reusable.
- Build the driver against `embedded-hal-async` traits instead of binding it directly to a specific HAL.
- Keep board- and MCU-specific code out of the root library crate.
- Follow the general structure used by the upstream Embassy repository, where runnable board examples live in dedicated example crates.

## Repository layout

- `src/`: reusable driver library
- `examples/stm32f401re/`: STM32F401RE example crate
- `examples/nrf5340/`: nRF5340 application core example crate
- `docs/`: specification and implementation notes

This repository no longer uses `src/bin` for board examples.

## Installation

You can consume this crate from another project in two common ways.

### 1. Local path dependency

Use this while developing locally side-by-side with your application:

```toml
[dependencies]
icp-10111-for-embassy = { path = "/absolute/path/to/icp-10111-for-embassy" }
```

Example:

```toml
[dependencies]
icp-10111-for-embassy = { path = "../icp-10111-for-embassy" }
```

### 2. Git dependency

Use this when pulling the crate directly from GitHub:

```toml
[dependencies]
icp-10111-for-embassy = { git = "https://github.com/WhaleHippo/icp-10111-for-embassy" }
```

If you want to pin a specific revision:

```toml
[dependencies]
icp-10111-for-embassy = { git = "https://github.com/WhaleHippo/icp-10111-for-embassy", rev = "c281cfd" }
```

## Basic usage

The root crate is a pure driver library. The driver is generic over:

- `embedded_hal_async::i2c::I2c`
- `embedded_hal_async::delay::DelayNs`

Typical flow:

1. Create your board-specific async I2C peripheral.
2. Create a delay provider.
3. Construct `Icp10111`.
4. Call `initialize()`.
5. Read compensated measurements with `read_measurement()`.

## Root crate checks

```bash
cargo test
cargo check
```

## Example crate builds

### STM32F401RE example

```bash
rustup target add thumbv7em-none-eabihf
cargo check   --manifest-path examples/stm32f401re/Cargo.toml   --target thumbv7em-none-eabihf   --bin icp10111
```

### nRF5340 example

```bash
rustup target add thumbv8m.main-none-eabihf
cargo check   --manifest-path examples/nrf5340/Cargo.toml   --target thumbv8m.main-none-eabihf   --bin icp10111
```

## Sensor facts used by the driver

- I2C address: `0x63`
- Soft reset command: `0x805D`
- Read ID command: `0xEFC8`
- OTP setup sequence: `C5 95 00 66 9C`
- OTP read command: `C7 F7`
- CRC-8 polynomial: `0x31`
- CRC-8 init value: `0xFF`

## Documentation

- `docs/specification.md`
- `docs/plans/2026-04-13-implementation-plan.md`

## References

- `~/Desktop/DATASHEET/ICP-10111.pdf`
- `~/Desktop/HAL_Drivers_for_Embassy`
- `~/Desktop/HAL_Drivers_for_freeRTOS/docs/ICP-10111_analysis.md`
