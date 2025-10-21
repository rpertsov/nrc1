pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn max(a: i32, b: i32) -> i32 {
    if a >= b { a } else { b }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(1, 2), 3);
    }

    #[test]
    fn test_max() {
        assert_eq!(max(5, 10), 10);
    }
}
