# Rust Playground

[The Rust Programming Language](https://doc.rust-lang.org/book/)를 따라가며 작성한 학습용 예제 모음입니다.
예제는 장(chapter)별로 `examples/` 에 나뉘어 있고, 하나씩 따로 실행합니다.

## How to Use

```shell
# 예제 목록 보기
cargo run

# 특정 예제 실행
cargo run --example ch04_ownership

# 예제 안의 테스트 실행
cargo test --examples

# 린트 / 포맷 확인
cargo clippy --all-targets
cargo fmt --check
```

## 예제 목록

| 장 | 예제 | 주제 |
| --- | --- | --- |
| 3 | `ch03_variables` | 변수와 가변성, 상수, 섀도잉 |
| 3 | `ch03_data_types` | 스칼라/복합 데이터 타입 |
| 3 | `ch03_functions` | 함수, 표현식 블록, 반환값 |
| 3 | `ch03_control_flow` | if, loop, while, for |
| 4 | `ch04_ownership` | 소유권과 이동(move), clone |
| 4 | `ch04_references` | 참조자와 빌림, 가변 참조자 규칙 |
| 4 | `ch04_slices` | 문자열/배열 슬라이스 (테스트 포함) |
| 5 | `ch05_structs` | 구조체, 갱신 문법, 튜플 구조체 |
| 5 | `ch05_rectangles` | 구조체로 리팩터링하기 |
| 5 | `ch05_methods` | 메서드와 연관 함수 (테스트 포함) |
| 6 | `ch06_enums` | 열거형, Option |
| 6 | `ch06_match` | match, if let (테스트 포함) |
| 7 | `ch07_modules` | 모듈, pub, use, 파일 분리 |
| 8 | `ch08_collections` | Vec, String, HashMap |
| 9 | `ch09_errors` | panic!, Result, ? 연산자 (테스트 포함) |
| 10 | `ch10_generics` | 제네릭 함수/구조체/메서드 (테스트 포함) |
| 10 | `ch10_traits` | 트레잇, 기본 구현, 트레잇 바운드 |

## 컴파일 오류 예제 보는 법

각 예제에는 일부러 컴파일 오류를 내는 코드가 주석으로 남아 있습니다(예: 이동된 값 사용, 가변 참조자 중복).
주석을 풀고 `cargo run --example <이름>` 으로 실행해 컴파일러 메시지를 직접 확인한 뒤 다시 주석 처리하세요.

일부 예제는 책의 흐름(긴 방식 → 짧은 방식)을 보여 주려고 clippy가 경고하는 코드를 그대로 두었습니다.
해당 위치에는 `#[allow(clippy::...)]` 와 이유를 주석으로 적어 두었습니다.
