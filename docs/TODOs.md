# icp-10111-for-embassy 리팩토링 TODOs

리뷰 기준:
- `src/icp10111.rs`
- `src/lib.rs`
- `examples/stm32f401re/src/bin/icp10111.rs`
- `examples/nrf5340/src/bin/icp10111.rs`
- `README.md`, `Cargo.toml`, `.gitignore`

아래 항목은 “바로 효과가 큰 순서” 기준으로 정리했다.

## P0 — API 안정성 / correctness

- [ ] `src/icp10111.rs`: `Option<Calibration>` + `CalibrationNotLoaded` 런타임 상태를 typestate 또는 분리된 초기화 API로 대체하기
  - 현재는 `initialize()` 이전에도 `read_measurement()`를 호출할 수 있고, 실패가 런타임까지 미뤄진다.
  - 예: `UninitializedIcp10111 -> InitializedIcp10111` 형태로 상태를 타입에 반영.

- [ ] `src/icp10111.rs`: `read_raw_measurement()`의 9바이트 응답 파싱 로직을 별도 파서 함수로 추출하기
  - `ReadoutOrder`에 따라 pressure/temperature 조합 방식이 달라 correctness 리스크가 높다.
  - 응답 레이아웃을 주석으로 남기고, 바이트 조립 코드를 이름 있는 helper로 분리하면 리뷰/테스트가 쉬워진다.

- [ ] `src/icp10111.rs`: 보정 계산(`Calibration::compensate`, `calculate_conversion_constants`)에 대한 골든값 테스트 추가하기
  - 현재는 `is_finite()` 수준의 smoke test만 있어 수식 오류를 잡기 어렵다.
  - 데이터시트 예제값 또는 검증된 calibration/raw 샘플로 기대 pressure/temperature를 비교하도록 보강.

- [ ] `src/icp10111.rs`: `ensure_product_code()`를 `self`/`I2C::Error`와 분리된 helper로 정리하기
  - 현재 메서드는 인스턴스 상태를 전혀 사용하지 않는데도 `Icp10111<I2C>`와 결합되어 있다.
  - 순수 검증 로직이므로 free function 또는 별도 validator가 더 자연스럽다.

## P1 — 테스트 보강

- [ ] `tests/` 또는 `src/icp10111.rs` 테스트 모듈: `embedded-hal-mock` 기반 transaction 테스트 추가하기
  - 이미 `Cargo.toml`에 dev-dependency가 있으나 실제 사용되지 않는다.
  - 최소 커버리지:
    - `initialize()` happy path
    - invalid product code rejection
    - ID/calibration/measurement read 시 CRC mismatch
    - `CalibrationNotLoaded`
    - `MeasurementMode` / `ReadoutOrder`별 command byte 검증

- [ ] `src/icp10111.rs`: `read_raw_measurement()`에 대해 `TemperatureFirst`, `PressureFirst` 둘 다 독립 테스트 추가하기
  - 지금 구조상 가장 protocol-sensitive한 부분인데 직접 검증이 없다.

- [ ] `src/icp10111.rs`: CRC 오류가 어떤 단계에서 났는지 식별 가능한 테스트 케이스 만들기
  - 나중에 에러 타입을 확장할 때 회귀 방지용 기반이 된다.

## P1 — public API 정리

- [ ] `src/lib.rs`: `pub mod icp10111;` + `pub use ...` 이중 노출을 정리하기
  - 안정된 public surface를 re-export로만 유지할지, 모듈 자체를 공식 API로 둘지 결정 필요.
  - 지금은 동일 타입이 두 경로로 노출되어 API 진화 시 부담이 생긴다.

- [ ] `src/icp10111.rs`: `Calibration`, `RawMeasurement`, `Measurement`의 public field 노출 재검토하기
  - 지금은 내부 표현이 그대로 외부 계약이 된다.
  - private field + getter/constructor 또는 최소한 명시적 invariant 문서화가 필요.

- [ ] `src/icp10111.rs`: high-level API에서 왜 `read_measurement()`가 항상 `ReadoutOrder::PressureFirst`를 사용하는지 명확히 하기
  - 선택지를 숨길 거면 문서화가 필요하고, 숨기지 않을 거면 `read_measurement_with_order()` 같은 API를 고려.

- [ ] `src/icp10111.rs`: `Error<E>`를 단계 정보가 포함된 형태로 확장하기
  - 예: 어떤 command/read phase에서 CRC mismatch가 났는지 식별 가능하도록 개선.
  - 필드 디버깅과 로그 해석이 쉬워진다.

## P2 — 문서화 / 사용성

- [ ] `src/lib.rs`, `src/icp10111.rs`: rustdoc 추가하기
  - 핵심 대상: `Icp10111`, `MeasurementMode`, `ReadoutOrder`, `Calibration`, `Measurement`, `RawMeasurement`, `Error`, `initialize()`, `read_raw_measurement()`, `read_measurement()`.
  - README만으로는 downstream 사용자 경험이 부족하다.

- [ ] `src/lib.rs` 또는 `src/icp10111.rs`: doctest 또는 host-side example snippet 추가하기
  - 현재 `cargo test` 기준 doc-test가 0개다.
  - 보드 의존성이 없는 간단한 사용 예제가 있으면 문서와 API 드리프트를 줄일 수 있다.

- [ ] `README.md`: 초기화 순서, `initialize()` 선행 필요성, `CalibrationNotLoaded` 의미, `MeasurementMode` 선택 가이드 보강하기
  - 현재는 빌드 커맨드 중심 설명이라 실제 사용 시 판단 근거가 부족하다.

- [ ] `README.md` 및 상수 정의 주변(`src/icp10111.rs`): magic number에 데이터시트 출처 주석 추가하기
  - reset/OTP/대기시간/보정 상수는 유지보수 시 근거 추적이 중요하다.

## P2 — example 정리

- [ ] `examples/stm32f401re/src/bin/icp10111.rs` 와 `examples/nrf5340/src/bin/icp10111.rs`의 공통 흐름을 helper로 추출하기
  - HAL 초기화 이후의 센서 초기화/측정 루프/로그 패턴이 거의 동일하다.
  - 보드별 파일은 pin/peripheral wiring만 남기고 공통 로직을 분리하면 중복이 줄어든다.

- [ ] 두 example의 오류 처리 전략을 통일하거나 차이를 문서화하기
  - STM32 예제는 LED blink, nRF 예제는 무한 대기라 동작 해석이 일관되지 않다.

- [ ] `examples/stm32f401re/`, `examples/nrf5340/` 각각에 실행용 README 추가하기
  - wiring, flashing, logging, probe 툴, 기대 출력, 보드 가정이 예제 디렉터리 근처에 있어야 재사용성이 높다.

## P3 — repository hygiene / CI

- [ ] 루트 `Cargo.toml` 기준 workspace 도입 검토하기
  - 현재 라이브러리와 예제들이 분리된 Cargo 프로젝트라 공통 check/CI 구성이 번거롭다.
  - workspace가 있으면 test/check/target-dir/CI를 일관되게 관리하기 쉽다.

- [ ] `.github/workflows/`에 최소 CI 추가하기
  - 권장 항목:
    - 루트 crate `cargo test`
    - 루트 crate `cargo clippy --all-targets --all-features -- -D warnings`
    - STM32 example `cargo check --target thumbv7em-none-eabihf`
    - nRF example `cargo check --target thumbv8m.main-none-eabihf`

- [ ] `.gitignore` / lockfile 정책 명문화하기
  - 현재 `Cargo.lock`이 전역 ignore지만, 라이브러리/예제 crate 혼합 구조에서는 정책을 문서로 남기는 편이 낫다.

- [ ] example 하위 `target/` 사용 정책 정리하기
  - 예제별 로컬 `target` 디렉터리가 생기면 리뷰 노이즈가 커진다.
  - shared target dir 또는 `CARGO_TARGET_DIR` 사용 가이드를 문서화하는 편이 좋다.

## 추천 실행 순서

1. 테스트 보강 (`embedded-hal-mock`, raw frame parsing, compensation golden tests)
2. `read_raw_measurement()` 파싱 로직 분리
3. 초기화 상태 API(typestate 또는 분리 API) 개선
4. public API surface 정리 (`lib.rs`, public fields, error shape)
5. rustdoc/README/example README 보강
6. workspace/CI/hygiene 정리
