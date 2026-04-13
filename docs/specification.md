# ICP-10111 for Embassy 개발 명세

작성일: 2026-04-13
프로젝트 경로: `~/Desktop/icp-10111-for-embassy`

## 1. 목표

ICP-10111 센서를 위한 재사용 가능한 Rust 라이브러리를 만든다.
라이브러리 코어는 Embassy 보드 HAL에 직접 묶이지 않도록 설계하고,
STM32/nRF는 루트 crate feature가 아니라 `examples/` 아래의 별도 example crate에서 다룬다.

## 2. 설계 원칙

1. 센서 프로토콜 코드는 `embedded-hal-async::i2c::I2c` + `embedded-hal-async::delay::DelayNs`만 사용한다.
2. 압력/온도 변환식, CRC, OTP 읽기 절차는 데이터시트와 기존 HAL 구현을 그대로 따른다.
3. 보드/칩 특화 코드는 루트 crate 밖 `examples/<board>/src/bin/*.rs`로 제한한다.
4. 루트 `Cargo.toml`은 드라이버 자체에 필요한 최소 의존성만 유지한다.
5. example 구조는 Embassy upstream의 `examples/stm32f4`, `examples/nrf5340` 레이아웃을 참조한다.

## 3. 데이터시트에서 고정한 사실

- I2C 주소: `0x63`
- Soft reset: `0x805D`
- Read ID: `0xEFC8`
- OTP setup: `C5 95 00 66 9C`
- OTP read: `C7 F7`
- product code mask: `0x003F`
- expected product code: `0x08`
- CRC: poly `0x31`, init `0xFF`, no reflect, xorout `0x00`
- 측정 명령
  - LP: T-first `0x609C`, P-first `0x401A`
  - Normal: T-first `0x6825`, P-first `0x48A3`
  - LN: T-first `0x70DF`, P-first `0x5059`
  - ULN: T-first `0x7866`, P-first `0x58E0`
- 안전 대기시간
  - LP 2 ms
  - Normal 7 ms
  - LN 24 ms
  - ULN 95 ms

## 4. 참고 구현

- Embassy 참조: `~/Desktop/HAL_Drivers_for_Embassy/src/icp10111.rs`
- FreeRTOS 참조: `~/Desktop/HAL_Drivers_for_freeRTOS/src/icp10111.cpp`
- 분석 메모: `~/Desktop/HAL_Drivers_for_freeRTOS/docs/ICP-10111_analysis.md`
- 구조 참조:
  - `https://github.com/embassy-rs/embassy/tree/main/examples/stm32f4`
  - `https://github.com/embassy-rs/embassy/tree/main/examples/nrf5340`

## 5. 플랫폼별 예제 구조

### STM32

- example crate: `examples/stm32f401re`
- 타깃: STM32F401RE
- Embassy feature: `embassy-stm32/stm32f401re`
- 엔트리: `examples/stm32f401re/src/bin/icp10111.rs`
- 가정한 배선: `I2C1`, `SCL=PB8`, `SDA=PB9`, `DMA TX=DMA1_CH6`, `DMA RX=DMA1_CH0`, 상태 LED=`PA5`

### nRF

- example crate: `examples/nrf5340`
- 타깃: nRF5340 application core
- Embassy feature: `nrf5340-app-s`
- 엔트리: `examples/nrf5340/src/bin/icp10111.rs`
- 가정한 배선: `SERIAL0/TWIM0`, `SDA=P0.26`, `SCL=P0.27`

## 6. Cargo 정리 원칙

기존 `src/bin` 구조는 루트 crate에 optional dependency와 feature를 계속 누적시켜
드라이버 crate 자체의 `Cargo.toml`를 무겁게 만들었다.

리팩터링 후에는:

- 루트 crate는 드라이버 코어 + 테스트 의존성만 유지
- Embassy/HAL/cortex-m/defmt-rtt/panic-probe 등은 각 example crate로 이동
- example은 `cargo check --manifest-path ...` 방식으로 개별 빌드

## 7. 검증 계획 및 결과

실행/확인 완료:

- `cargo test`
- `cargo check`
- `cargo check --manifest-path examples/stm32f401re/Cargo.toml --target thumbv7em-none-eabihf --bin icp10111`
- `cargo check --manifest-path examples/nrf5340/Cargo.toml --target thumbv8m.main-none-eabihf --bin icp10111`
