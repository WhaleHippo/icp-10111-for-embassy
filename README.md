# icp-10111-for-embassy

ICP-10111 기압/온도 센서를 위한 Embassy 스타일 비동기 Rust 드라이버입니다.

핵심 목표는 다음과 같습니다.

- 라이브러리 코어는 `embedded-hal-async` 기반의 최소 의존성 유지
- 보드/HAL 의존성은 루트 crate가 아니라 `examples/` 아래의 별도 example crate로 분리
- Embassy upstream 저장소의 `examples/<board>/Cargo.toml`, `examples/<board>/src/bin/*.rs` 구조를 참조
- 기존 `~/Desktop/HAL_Drivers_for_Embassy` 및 `~/Desktop/HAL_Drivers_for_freeRTOS` 구현을 참조
- 문서 중심으로 개발 명세와 제약사항을 함께 관리

## 현재 구조

- 루트 crate: 순수 드라이버 라이브러리
- `examples/stm32f401re`: STM32F401RE용 example crate
- `examples/nrf5340`: nRF5340 application core용 example crate

즉, 더 이상 `src/bin`은 사용하지 않습니다.

## 루트 빌드

```bash
cargo test
cargo check
```

## Example 빌드

STM32F401RE example:

```bash
rustup target add thumbv7em-none-eabihf
cargo check   --manifest-path examples/stm32f401re/Cargo.toml   --target thumbv7em-none-eabihf   --bin icp10111
```

nRF5340 example:

```bash
rustup target add thumbv8m.main-none-eabihf
cargo check   --manifest-path examples/nrf5340/Cargo.toml   --target thumbv8m.main-none-eabihf   --bin icp10111
```

## 문서

- `docs/specification.md`
- `docs/plans/2026-04-13-implementation-plan.md`

## 참고한 자료

- `~/Desktop/DATASHEET/ICP-10111.pdf`
- `~/Desktop/HAL_Drivers_for_Embassy`
- `~/Desktop/HAL_Drivers_for_freeRTOS/docs/ICP-10111_analysis.md`
