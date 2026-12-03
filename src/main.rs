//! Rust Book 학습용 예제 모음.
//!
//! 각 예제는 `examples/` 아래에 장(chapter)별로 나뉘어 있으며 개별 실행한다.
//!
//! ```shell
//! cargo run --example ch04_ownership
//! ```

const EXAMPLES: &[(&str, &str)] = &[
    ("ch03_variables", "변수와 가변성, 상수, 섀도잉"),
    ("ch03_data_types", "스칼라/복합 데이터 타입"),
    ("ch03_functions", "함수, 표현식 블록, 반환값"),
    ("ch03_control_flow", "if, loop, while, for"),
    ("ch04_ownership", "소유권과 이동(move), clone"),
    ("ch04_references", "참조자와 빌림, 가변 참조자 규칙"),
    ("ch04_slices", "문자열/배열 슬라이스"),
    ("ch05_structs", "구조체, 갱신 문법, 튜플 구조체"),
    ("ch05_rectangles", "구조체로 리팩터링하기"),
    ("ch05_methods", "메서드와 연관 함수"),
    ("ch06_enums", "열거형, Option"),
    ("ch06_match", "match, if let"),
    ("ch07_modules", "모듈, pub, use, 파일 분리"),
    ("ch08_collections", "Vec, String, HashMap"),
    ("ch09_errors", "panic!, Result, ? 연산자"),
    ("ch10_generics", "제네릭 함수/구조체/메서드"),
    ("ch10_traits", "트레잇, 기본 구현, 트레잇 바운드"),
];

fn main() {
    println!("실행할 예제를 골라 아래처럼 실행하세요.\n");
    for (name, description) in EXAMPLES {
        println!("  cargo run --example {name:<18} # {description}");
    }
}
