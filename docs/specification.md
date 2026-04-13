# ICP-10111 for Embassy 개발 명세

작성일: 2026-04-13
프로젝트 경로: `~/Desktop/icp-10111-for-embassy`

## 1. 목표

ICP-10111 센서를 위한 재사용 가능한 Rust 라이브러리를 만든다.
라이브러리 코어는 Embassy 보드 HAL에 직접 묶이지 않도록 설계하고,
STM32/nRF는 feature와 예제 바이너리에서만 분기한다.

## 2. 설계 원칙

1. 센서 프로토콜 코드는 `embedded-hal-async::i2c::I2c` + `embedded-hal-async::delay::DelayNs`만 사용한다.
2. 압력/온도 변환식, CRC, OTP 읽기 절차는 데이터시트와 기존 HAL 구현을 그대로 따른다.
3. 보드/칩 특화 코드는 `src/bin/` 예제로 제한한다.
4. feature 선택은 `stm32`, `nrf` 두 개만 노출한다.
5. `src/bin`의 예제는 라이브러리 사용법을 보여주는 smoke example 역할을 한다.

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

## 5. 플랫폼별 상태

### nRF

- 타깃: nRF5340 application core
- Embassy feature: `nrf5340-app-s`
- 예제 바이너리: `src/bin/nrf_icp10111_example.rs`
- 가정한 배선: `SERIAL0/TWIM0`, `SDA=P0.26`, `SCL=P0.27`

### STM32

사용자가 요청한 `STM32F402`는 현재 로컬에서 확인한 `embassy-stm32 0.6.0` / `stm32-metapac 21.0.0`의
feature 목록에 존재하지 않았다. 따라서 실제 Embassy 예제를 바로 고정할 수 없으며,
정확한 부품명 확인이 필요하다.

확인 결과:

- `embassy-stm32-0.6.0/Cargo.toml`에 `stm32f402*` feature 없음
- `stm32-metapac-21.0.0/Cargo.toml`에도 `stm32f402*` feature 없음

따라서 현재 `src/bin/stm32_icp10111_example.rs`는 명시적 compile error로 보류 상태를 표시한다.

## 6. Cargo 제약 메모

사용자 요청에는 `src/bin` 예제를 두고 `dev-dependencies`로 관리하라는 요구가 있었지만,
Cargo의 일반 `src/bin` 바이너리는 보통 `dependencies`를 사용해야 빌드된다.
그래서 예제 실행에 필요한 HAL/Embassy 크레이트는 optional `dependencies` + feature로 두고,
테스트용 라이브러리만 `dev-dependencies`에 배치했다.

## 7. 검증 계획

- `cargo test`
- `cargo check`
- `cargo check --target thumbv8m.main-none-eabihf --features nrf --bin nrf_icp10111_example`
- STM32는 정확한 칩 확인 후 별도 검증 추가
