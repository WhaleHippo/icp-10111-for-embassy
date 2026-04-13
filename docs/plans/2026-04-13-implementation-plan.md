# ICP-10111 for Embassy Implementation Plan

> **For Hermes:** Use subagent-driven-development skill to implement this plan task-by-task.

**Goal:** ICP-10111용 최소 의존성 async Rust 드라이버와 멀티플랫폼 예제 구조를 만든다.

**Architecture:** 센서 프로토콜은 `embedded-hal-async` 기반 코어 라이브러리로 분리하고, 보드/칩 특화 코드는 feature-gated example binary로 격리한다. 데이터시트/기존 HAL 구현을 교차검증해 명령, CRC, OTP, 보정식을 고정한다.

**Tech Stack:** Rust 2024, embedded-hal-async 1.0, Embassy, defmt, Git

---

### Task 1: 프로젝트 생성

**Objective:** 새 라이브러리 크레이트와 Git 저장소를 준비한다.

**Files:**
- Create: `Cargo.toml`
- Create: `src/lib.rs`
- Create: `README.md`

**Step 1:** `cargo new --lib icp-10111-for-embassy`
**Step 2:** `git init`
**Step 3:** 패키지명/라이브러리명과 feature 뼈대를 정의한다.

### Task 2: 데이터시트 사실 고정

**Objective:** 명령/CRC/보정식/OTP 절차를 문서화한다.

**Files:**
- Create: `docs/specification.md`

**Step 1:** `ICP-10111.pdf`에서 I2C 주소, reset, ID, measurement command, CRC, OTP 시퀀스를 추출한다.
**Step 2:** 기존 HAL 구현과 대조한다.
**Step 3:** 문서에 확정값을 기록한다.

### Task 3: 코어 드라이버 구현

**Objective:** HAL 독립적인 ICP-10111 라이브러리를 작성한다.

**Files:**
- Create: `src/icp10111.rs`
- Modify: `src/lib.rs`

**Step 1:** 타입 정의 (`MeasurementMode`, `Calibration`, `Measurement`, `Error`)를 만든다.
**Step 2:** `initialize`, `soft_reset`, `read_id`, `read_calibration`, `read_raw_measurement`, `read_measurement`를 구현한다.
**Step 3:** CRC와 보정 계산 헬퍼를 추가한다.
**Step 4:** 단위 테스트 2개를 추가한다.

### Task 4: nRF 예제 추가

**Objective:** nRF5340 대상 example binary를 만든다.

**Files:**
- Create: `src/bin/nrf_icp10111_example.rs`

**Step 1:** `SERIAL0/TWIM0` 기반 I2C 초기화를 추가한다.
**Step 2:** `embassy_time::Delay`로 센서 딜레이를 연결한다.
**Step 3:** initialize + periodic measurement 루프를 만든다.

### Task 5: STM32 예제 추가

**Objective:** STM32F401RE 대상 example binary를 만든다.

**Files:**
- Create: `src/bin/stm32_icp10111_example.rs`
- Modify: `Cargo.toml`
- Modify: `docs/specification.md`

**Step 1:** `embassy-stm32/stm32f401re` feature를 추가한다.
**Step 2:** `I2C1 + PB8/PB9 + DMA1_CH6/DMA1_CH0` 초기화를 추가한다.
**Step 3:** initialize + periodic measurement 루프를 만든다.

### Task 6: 검증

**Objective:** 호스트 테스트와 STM32/nRF 빌드를 확인한다.

**Files:**
- Verify only

**Step 1:** `cargo test`
**Step 2:** `cargo check`
**Step 3:** `cargo check --target thumbv7em-none-eabihf --features stm32 --bin stm32_icp10111_example`
**Step 4:** `cargo check --target thumbv8m.main-none-eabihf --features nrf --bin nrf_icp10111_example`

### Task 7: Git 정리

**Objective:** 변경사항을 커밋하고 push한다.

**Files:**
- Verify only

**Step 1:** `git status`
**Step 2:** `git add .`
**Step 3:** `git commit -m "feat: finalize stm32f401re and publish repo"`
**Step 4:** GitHub public 원격 생성 후 push
