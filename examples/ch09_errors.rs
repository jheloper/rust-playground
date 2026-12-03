use std::fs::File;
use std::io;
use std::io::ErrorKind;
use std::io::Read;

fn main() {
    // panic! 매크로 사용
    // panic!("crash and burn!");

    // RUST_BACKTRACE=1 환경변수 설정으로 백트레이스를 볼 수 있음
    // let v = vec![1, 2, 3];
    // v[99];

    // File::open 함수는 Result 열거형 반환
    let f = File::open("hello.txt");
    let _f = match f {
        Ok(file) => file,
        Err(ref error) if error.kind() == ErrorKind::NotFound => match File::create("hello.txt") {
            Ok(fc) => fc,
            Err(e) => panic!("Tried to create file but there was a problem: {:?}", e),
        },
        Err(error) => panic!("There was a problem opening the file: {:?}", error),
    };

    // unwrap 메서드를 사용하여 위의 match 구문과 비슷한 처리를 할 수 있음
    // let f2 = File::open("hello2.txt").unwrap();

    // expect 메서드를 사용하여 panic! 에러 메시지를 선택할 수 있음
    // let f2 = File::open("hello2.txt").expect("Failed to open file");

    let result = read_username_from_file();
    println!("result: {:?}", result);

    let result2 = read_username_from_file2();
    println!("result2: {:?}", result2);

    // ?연산자는 Result를 반환하는 함수 내에서만 사용 가능하므로 아래 코드는 에러 발생
    // let f3 = File::open("hello.txt")?;

    // 값의 유효성을 검증하여 유효하지 않은 경우 panic! 발생
    let guess2 = Guess::new(90);
    println!("guess2 is {}", guess2.value());

    // 아래 코드는 범위를 벗어난 값이므로 panic 발생. 주석을 풀어 확인.
    // let guess1 = Guess::new(101);
    // println!("guess1 is {}", guess1.value());
}

#[allow(clippy::question_mark)] // ? 연산자 이전의 match 방식. 아래 read_username_from_file2 와 비교
fn read_username_from_file() -> Result<String, io::Error> {
    let f = File::open("hello.txt");

    let mut f = match f {
        Ok(file) => file,
        Err(e) => return Err(e),
    };

    let mut s = String::new();
    match f.read_to_string(&mut s) {
        Ok(_) => Ok(s),
        Err(e) => Err(e),
    }
}

fn read_username_from_file2() -> Result<String, io::Error> {
    // ?연산자를 통해 에러를 전파하는 위의 match 표현식을 대체할 수 있음
    let mut f = File::open("hello.txt")?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    Ok(s)

    // 아래와 같이 메서드 체이닝을 이용해 코드를 더 줄일 수 있음
    // let mut s = String::new();
    // File::open("hello.txt")?.read_to_string(&mut s)?;
    // Ok(s)
}

pub struct Guess {
    value: u32,
}

impl Guess {
    pub fn new(value: u32) -> Guess {
        if !(1..=100).contains(&value) {
            panic!("Guess value must be between 1 and 100, got {}.", value);
        }

        Guess { value }
    }

    pub fn value(&self) -> u32 {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guess_accepts_value_in_range() {
        assert_eq!(Guess::new(90).value(), 90);
    }

    // panic이 나야 통과하는 테스트
    #[test]
    #[should_panic(expected = "between 1 and 100")]
    fn guess_rejects_out_of_range() {
        Guess::new(101);
    }
}
