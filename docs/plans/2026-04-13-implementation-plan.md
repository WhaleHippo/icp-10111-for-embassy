# ICP-10111 for Embassy Implementation Plan

> **For Hermes:** Use subagent-driven-development skill to implement this plan task-by-task.

**Goal:** ICP-10111용 최소 의존성 async Rust 드라이버와 Embassy 스타일 example crate 구조를 만든다.

**Architecture:** 센서 프로토콜은 루트 라이브러리 crate에 두고, STM32F401RE/nRF5340 예제는 Embassy upstream처럼 `examples/<board>/Cargo.toml` + `src/bin/*.rs` 구조의 별도 crate로 분리한다.

**Tech Stack:** Rust 2024, embedded-hal-async 1.0, Embassy, defmt, Git

---

### Task 1: 루트 crate 최소화

**Objective:** 루트 `Cargo.toml`에서 example 전용 의존성을 제거한다.

**Files:**
- Modify: `Cargo.toml`

**Step 1:** STM32/nRF feature와 optional HAL dependency를 제거한다.
**Step 2:** 루트 crate에는 드라이버 코어와 테스트에 필요한 항목만 남긴다.

### Task 2: example crate 구조 생성

**Objective:** Embassy upstream 스타일의 examples 디렉터리 구조를 만든다.

**Files:**
- Create: `examples/stm32f401re/Cargo.toml`
- Create: `examples/stm32f401re/src/bin/icp10111.rs`
- Create: `examples/nrf5340/Cargo.toml`
- Create: `examples/nrf5340/src/bin/icp10111.rs`

**Step 1:** STM32 example crate를 만든다.
**Step 2:** nRF example crate를 만든다.
**Step 3:** 두 example crate가 루트 라이브러리를 path dependency로 참조하게 한다.

### Task 3: 기존 src/bin 제거

**Objective:** 혼란을 주는 루트 바이너리 구조를 제거한다.

**Files:**
- Remove: `src/bin/`

**Step 1:** 기존 STM32/nRF example 파일을 삭제한다.
**Step 2:** README와 문서에서 새 경로로 교체한다.

### Task 4: 검증

**Objective:** 루트와 각 example crate 빌드를 모두 확인한다.

**Files:**
- Verify only

**Step 1:** `cargo test`
**Step 2:** `cargo check`
**Step 3:** `cargo check --manifest-path examples/stm32f401re/Cargo.toml --target thumbv7em-none-eabihf --bin icp10111`
**Step 4:** `cargo check --manifest-path examples/nrf5340/Cargo.toml --target thumbv8m.main-none-eabihf --bin icp10111`

### Task 5: Git 반영

**Objective:** 변경사항을 커밋하고 원격에 push한다.

**Files:**
- Verify only

**Step 1:** `git status`
**Step 2:** `git add .`
**Step 3:** `git commit -m "refactor: move board examples into example crates"`
**Step 4:** `git push`
