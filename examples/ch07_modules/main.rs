// 파일을 만드는 것만으로는 컴파일되지 않는다.
// 아래처럼 `mod` 로 선언해야 greeting.rs 가 모듈 트리에 포함된다.
mod greeting;

// 한 파일 안에서 인라인으로 중첩 모듈을 정의할 수도 있다.
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("added to waitlist");
            // 같은 모듈 안에서는 비공개 함수도 호출할 수 있다.
            seat_at_table();
        }

        // pub이 없으므로 hosting 모듈 밖에서는 호출할 수 없다.
        fn seat_at_table() {
            println!("seated at table");
        }
    }
}

// use 로 경로를 가져오면 매번 전체 경로를 쓰지 않아도 된다.
use front_of_house::hosting;

fn main() {
    greeting::hello();

    // 절대 경로(crate::)와 use로 줄인 경로 모두 사용할 수 있다.
    crate::front_of_house::hosting::add_to_waitlist();
    hosting::add_to_waitlist();

    // 아래 코드는 비공개 함수에 접근하므로 컴파일 오류 발생.
    // hosting::seat_at_table();
}
