# icp-10111-for-embassy

ICP-10111 기압/온도 센서를 위한 Embassy 스타일 비동기 Rust 드라이버입니다.

핵심 목표는 다음과 같습니다.

- 라이브러리 코어는 `embedded-hal-async` 기반의 최소 의존성 유지
- 보드/HAL 의존성은 feature 선택과 예제 바이너리 쪽으로 격리
- 기존 `~/Desktop/HAL_Drivers_for_Embassy` 및 `~/Desktop/HAL_Drivers_for_freeRTOS` 구현을 참조
- 문서 중심으로 개발 명세와 제약사항을 함께 관리

## 현재 상태

- 공용 라이브러리 드라이버 구현 완료
- nRF5340(app core) 예제 바이너리 추가
- STM32F401RE 예제 바이너리 추가

## Feature

- `stm32`: STM32F401RE 예제 활성화
- `nrf`: nRF5340 app core 예제 활성화

## 빌드 예시

기본 라이브러리/호스트 테스트:

```bash
cargo test
cargo check
```

STM32F401RE example:

```bash
rustup target add thumbv7em-none-eabihf
cargo check --target thumbv7em-none-eabihf --features stm32 --bin stm32_icp10111_example
```

nRF5340 example:

```bash
rustup target add thumbv8m.main-none-eabihf
cargo check --target thumbv8m.main-none-eabihf --features nrf --bin nrf_icp10111_example
```

## 문서

- `docs/specification.md`
- `docs/plans/2026-04-13-implementation-plan.md`

## 참고한 자료

- `~/Desktop/DATASHEET/ICP-10111.pdf`
- `~/Desktop/HAL_Drivers_for_Embassy`
- `~/Desktop/HAL_Drivers_for_freeRTOS/docs/ICP-10111_analysis.md`
