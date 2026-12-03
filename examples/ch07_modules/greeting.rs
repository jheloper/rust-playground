// 별도 파일(greeting.rs)로 분리된 모듈.
// main.rs의 `mod greeting;` 선언으로 모듈 트리에 연결된다.

pub fn hello() {
    println!("this is function in external file!");
}
