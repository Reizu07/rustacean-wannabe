/// Safe addition: return `None` on overflow, instead of wrapping.
pub fn checked_add(a: u64, b: u64) -> Option<u64> {
    todo!("fill in with the built-in checked_add, no unwrap")
}

/// Safe multiplication: return `None` on overflow.
pub fn checked_mul(a: u64, b: u64) -> Option<u64> {
    todo!("fill in with the built-in checked_mul, no unwrap")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_normal() {
        assert_eq!(checked_add(2, 3), Some(5));
    }

    #[test]
    fn add_overflow() {
        assert_eq!(checked_add(u64::MAX, 1), None);
    }

    #[test]
    fn mul_overflow() {
        assert_eq!(checked_mul(u64::MAX, 2), None);
    }
}
