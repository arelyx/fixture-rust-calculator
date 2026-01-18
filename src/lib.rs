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
}
