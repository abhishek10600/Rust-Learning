pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn add_1(num: u64) -> u64 {
    num + 1
}

#[derive(Debug)]
struct Rectangle {
    length: u32,
    breadth: u32,
}

impl Rectangle {
    fn can_hold(&self, other: Rectangle) -> bool {
        self.length > other.length && self.breadth > other.breadth
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exploration() {
        let result = add(2, 6);
        assert_eq!(result, 8);
    }

    // #[test]
    // fn another() {
    //     panic!("This will panic");
    // }

    #[test]
    fn check_hold() {
        let larger_rectangle = Rectangle {
            length: 14,
            breadth: 20,
        };

        let smaller_rectangle = Rectangle {
            length: 2,
            breadth: 3,
        };

        assert!(larger_rectangle.can_hold(smaller_rectangle));
    }

    #[test]
    fn check_one() {
        let num1 = 2;

        let result = add_1(num1);

        assert_eq!(result, 3);
    }
}
