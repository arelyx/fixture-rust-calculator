pub mod calculator {
    /// Adds two numbers together.
    pub fn add(a: f64, b: f64) -> f64 {
        a + b
    }

    /// Subtracts the second number from the first.
    pub fn subtract(a: f64, b: f64) -> f64 {
        a - b
    }

    /// Multiplies two numbers together.
    pub fn multiply(a: f64, b: f64) -> f64 {
        a * b
    }

    /// Divides the first number by the second.
    /// Returns an error if the divisor is zero.
    pub fn divide(a: f64, b: f64) -> Result<f64, String> {
        if b == 0.0 {
            return Err("cannot divide by zero".to_string());
        }
        Ok(a / b)
    }

    /// Raises the base to the given exponent.
    pub fn power(base: f64, exp: f64) -> f64 {
        base.powf(exp)
    }

    /// Returns the remainder of dividing the first number by the second.
    /// Returns an error if the divisor is zero.
    pub fn modulo(a: f64, b: f64) -> Result<f64, String> {
        if b == 0.0 {
            return Err("cannot divide by zero".to_string());
        }
        Ok(a % b)
    }
}

#[cfg(test)]
mod tests {
    use crate::calculator::*;

    // ── Add tests ──────────────────────────────────────────────

    #[test]
    fn test_add_positive() {
        assert_eq!(add(2.0, 3.0), 5.0);
    }

    #[test]
    fn test_add_negative() {
        assert_eq!(add(-2.0, -3.0), -5.0);
    }

    #[test]
    fn test_add_mixed() {
        assert_eq!(add(-2.0, 5.0), 3.0);
    }

    #[test]
    fn test_add_zero() {
        assert_eq!(add(0.0, 0.0), 0.0);
    }

    #[test]
    fn test_add_floats() {
        let result = add(1.1, 2.2);
        assert!((result - 3.3).abs() < 1e-10);
    }

    // ── Subtract tests ─────────────────────────────────────────

    #[test]
    fn test_subtract_positive() {
        assert_eq!(subtract(5.0, 3.0), 2.0);
    }

    #[test]
    fn test_subtract_negative() {
        assert_eq!(subtract(-5.0, -3.0), -2.0);
    }

    #[test]
    fn test_subtract_mixed() {
        assert_eq!(subtract(-2.0, 3.0), -5.0);
    }

    #[test]
    fn test_subtract_zero() {
        assert_eq!(subtract(5.0, 0.0), 5.0);
    }

    #[test]
    fn test_subtract_same() {
        assert_eq!(subtract(7.0, 7.0), 0.0);
    }

    // ── Multiply tests ─────────────────────────────────────────

    #[test]
    fn test_multiply_positive() {
        assert_eq!(multiply(3.0, 4.0), 12.0);
    }

    #[test]
    fn test_multiply_negative() {
        assert_eq!(multiply(-3.0, -4.0), 12.0);
    }

    #[test]
    fn test_multiply_zero() {
        assert_eq!(multiply(5.0, 0.0), 0.0);
    }

    #[test]
    fn test_multiply_one() {
        assert_eq!(multiply(7.0, 1.0), 7.0);
    }

    #[test]
    fn test_multiply_floats() {
        let result = multiply(2.5, 4.0);
        assert!((result - 10.0).abs() < 1e-10);
    }

    // ── Divide tests ───────────────────────────────────────────

    #[test]
    fn test_divide_positive() {
        assert_eq!(divide(10.0, 2.0).unwrap(), 5.0);
    }

    #[test]
    fn test_divide_negative() {
        assert_eq!(divide(-10.0, 2.0).unwrap(), -5.0);
    }

    #[test]
    fn test_divide_by_one() {
        assert_eq!(divide(7.0, 1.0).unwrap(), 7.0);
    }

    #[test]
    fn test_divide_zero_numerator() {
        assert_eq!(divide(0.0, 5.0).unwrap(), 0.0);
    }

    #[test]
    fn test_divide_floats() {
        let result = divide(7.0, 2.0).unwrap();
        assert!((result - 3.5).abs() < 1e-10);
    }

    #[test]
    fn test_divide_by_zero() {
        let result = divide(10.0, 0.0);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "cannot divide by zero");
    }

    #[test]
    fn test_divide_fractional() {
        let result = divide(1.0, 3.0).unwrap();
        assert!((result - 0.333333333333).abs() < 1e-6);
    }

    // ── Power tests ────────────────────────────────────────────

    #[test]
    fn test_power_positive() {
        assert_eq!(power(2.0, 3.0), 8.0);
    }

    #[test]
    fn test_power_zero_exp() {
        assert_eq!(power(5.0, 0.0), 1.0);
    }

    #[test]
    fn test_power_one_exp() {
        assert_eq!(power(5.0, 1.0), 5.0);
    }

    #[test]
    fn test_power_square() {
        assert_eq!(power(7.0, 2.0), 49.0);
    }

    // ── Modulo tests ───────────────────────────────────────────

    #[test]
    fn test_modulo_basic() {
        assert_eq!(modulo(10.0, 3.0).unwrap(), 1.0);
    }

    #[test]
    fn test_modulo_negative() {
        let result = modulo(-10.0, 3.0).unwrap();
        assert!((result - (-1.0)).abs() < 1e-10);
    }

    #[test]
    fn test_modulo_zero_divisor() {
        let result = modulo(10.0, 0.0);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "cannot divide by zero");
    }
}
