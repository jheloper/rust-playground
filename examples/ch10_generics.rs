fn main() {
    let numbers1 = vec![34, 50, 25, 100, 65];

    let result1 = largest(&numbers1);
    println!("The largest number is {}", result1);

    let numbers2 = vec![102, 34, 6000, 89, 54, 2, 43, 8];

    let result2 = largest(&numbers2);
    println!("The largest number is {}", result2);

    let result3 = largest_i32(&numbers2);
    println!("The largest number is {}", result3);

    let chars = vec!['y', 'm', 'a', 'q'];
    let result4 = largest_char(&chars);
    println!("The largest char is {}", result4);

    // 제네릭 largest 하나로 i32와 char 모두 처리
    println!("The largest char is {}", largest(&chars));

    let integer = Point { x: 5, y: 10 };
    let float = Point { x: 1.5, y: 4.0 };
    println!("integer point is {:?}", integer);
    println!("float point is {:?}", float);

    // 아래 구조체는 하나의 제네릭 타입을 사용하기 때문에 동일한 타입이어야 함
    // 따라서 아래 구조체는 오류 발생
    // let wont_work = Point { x: 5, y: 4.0 };

    let both_integer = Point2 { x: 5, y: 10 };
    let both_float = Point2 { x: 1.0, y: 4.0 };
    let integer_and_float = Point2 { x: 5, y: 4.0 };
    println!("both integer point is {:?}", both_integer);
    println!("both float point is {:?}", both_float);
    println!("integer and float point is {:?}", integer_and_float);

    println!("integer point x is {}", integer.x());
    println!("float point x is {}", float.x());

    let p1 = Point2 { x: 5, y: 10.4 };
    let p2 = Point2 { x: "Hello", y: 'c' };
    let p3 = p1.mixup(p2);
    println!("p3.x = {}, p3.y = {}", p3.x, p3.y);
}

// largest_i32와 largest_char는 타입만 다르고 본문이 같다(중복).
// 10.2절 트레잇 바운드를 이용해 하나의 제네릭 함수로 합친 버전.
// - PartialOrd: `>` 로 비교할 수 있어야 함
// - Copy: `list[0]` 을 꺼내 변수에 복사할 수 있어야 함 (이동 불가한 타입이면 컴파일 오류)
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];

    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn largest_i32(list: &[i32]) -> i32 {
    let mut largest = list[0];

    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn largest_char(list: &[char]) -> char {
    let mut largest = list[0];

    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }

    largest
}

#[derive(Debug)]
#[allow(dead_code)] // 학습용 예제: 필드를 {:?} 출력으로만 사용
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

#[derive(Debug)]
struct Point2<T, U> {
    x: T,
    y: U,
}

impl<T, U> Point2<T, U> {
    fn mixup<V, W>(self, other: Point2<V, W>) -> Point2<T, W> {
        Point2 {
            x: self.x,
            y: other.y,
        }
    }
}

// 11장 미리보기: `cargo test --examples` 로 실행
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_largest_works_for_i32_and_char() {
        assert_eq!(largest(&[34, 50, 25, 100, 65]), 100);
        assert_eq!(largest(&['y', 'm', 'a', 'q']), 'y');
    }

    #[test]
    fn generic_largest_matches_specialized_versions() {
        let numbers = [102, 34, 6000, 89, 54, 2, 43, 8];
        assert_eq!(largest(&numbers), largest_i32(&numbers));
        let chars = ['b', 'z', 'c'];
        assert_eq!(largest(&chars), largest_char(&chars));
    }

    #[test]
    fn mixup_takes_x_from_self_and_y_from_other() {
        let p = Point2 { x: 5, y: 10.4 }.mixup(Point2 { x: "Hello", y: 'c' });
        assert_eq!(p.x, 5);
        assert_eq!(p.y, 'c');
    }
}
