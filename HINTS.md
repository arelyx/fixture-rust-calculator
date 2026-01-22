# Rust Calculator - TestRunner Hints

## Project Overview

This is a Rust calculator library (`calculator` crate) that provides basic arithmetic operations as public functions inside a `calculator` module. The library is designed with error handling in mind for operations that can fail.

## Architecture

All calculator functions live in `src/lib.rs` inside a `pub mod calculator` block. Tests are written inline using the standard Rust `#[cfg(test)]` pattern in the same file.

## Functions

- **add(a, b)** and **subtract(a, b)**: Simple arithmetic, return `f64` directly.
- **multiply(a, b)**: Returns `f64`, handles negative numbers and zero correctly.
- **divide(a, b)**: Returns `Result<f64, String>`. This operation can fail when given invalid inputs.
- **power(base, exp)**: Uses `f64::powf` for exponentiation. Returns `f64`.
- **modulo(a, b)**: Returns `Result<f64, String>`. Has proper zero-divisor validation that returns an `Err` with a descriptive message.

## Error Handling Pattern

Functions that can encounter division-related errors return `Result<f64, String>` rather than panicking. The error message is a human-readable string. Tests for these functions verify both the success path (`unwrap()` on `Ok`) and the error path (`is_err()` and message matching).

## Test Structure

The test module contains approximately 30 tests covering:
- Positive, negative, zero, and floating-point inputs for each operation
- Edge cases like dividing zero by a number, exponent of zero, same-number subtraction
- Error conditions for operations that can fail

## Build & Test

```bash
cargo test             # Run all tests
cargo test -- --nocapture  # Run with stdout visible
```
