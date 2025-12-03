/// Adds two numbers together.
///
/// # Examples
///
/// ```
/// use test_project::add;
/// assert_eq!(add(2, 2), 4);
/// ```
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

/// Subtracts the second number from the first.
///
/// # Panics
///
/// Panics if the subtraction would result in an underflow (when right > left).
///
/// # Examples
///
/// ```
/// use test_project::subtract;
/// assert_eq!(subtract(10, 5), 5);
/// ```
pub fn subtract(left: u64, right: u64) -> u64 {
    left.checked_sub(right)
        .expect("Subtraction underflow: right must not be greater than left")
}

/// Multiplies two numbers together.
///
/// # Examples
///
/// ```
/// use test_project::multiply;
/// assert_eq!(multiply(3, 4), 12);
/// ```
pub fn multiply(left: u64, right: u64) -> u64 {
    left * right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        let result = add(2, 2);
        assert_eq!(result, 4);
        assert_eq!(add(0, 0), 0);
        assert_eq!(add(100, 50), 150);
    }

    #[test]
    fn test_subtract() {
        assert_eq!(subtract(10, 5), 5);
        assert_eq!(subtract(100, 50), 50);
        assert_eq!(subtract(5, 5), 0);
    }

    #[test]
    fn test_multiply() {
        assert_eq!(multiply(3, 4), 12);
        assert_eq!(multiply(0, 10), 0);
        assert_eq!(multiply(7, 8), 56);
    }
}
