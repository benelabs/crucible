#![no_std]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArithmeticError {
    Overflow,
    Underflow,
    DivisionByZero,
}

pub fn checked_add_i128(a: i128, b: i128) -> Result<i128, ArithmeticError> {
    a.checked_add(b).ok_or(ArithmeticError::Overflow)
}

pub fn checked_sub_i128(a: i128, b: i128) -> Result<i128, ArithmeticError> {
    a.checked_sub(b).ok_or(ArithmeticError::Underflow)
}

pub fn checked_mul_i128(a: i128, b: i128) -> Result<i128, ArithmeticError> {
    a.checked_mul(b).ok_or(ArithmeticError::Overflow)
}

pub fn checked_div_i128(a: i128, b: i128) -> Result<i128, ArithmeticError> {
    if b == 0 { return Err(ArithmeticError::DivisionByZero); }
    a.checked_div(b).ok_or(ArithmeticError::Overflow)
}

pub fn checked_add_u128(a: u128, b: u128) -> Result<u128, ArithmeticError> {
    a.checked_add(b).ok_or(ArithmeticError::Overflow)
}

pub fn checked_sub_u128(a: u128, b: u128) -> Result<u128, ArithmeticError> {
    a.checked_sub(b).ok_or(ArithmeticError::Underflow)
}

pub fn checked_mul_u128(a: u128, b: u128) -> Result<u128, ArithmeticError> {
    a.checked_mul(b).ok_or(ArithmeticError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_overflow_underflow_and_zero_division() {
        assert_eq!(checked_add_i128(i128::MAX, 1), Err(ArithmeticError::Overflow));
        assert_eq!(checked_sub_i128(i128::MIN, 1), Err(ArithmeticError::Underflow));
        assert_eq!(checked_div_i128(1, 0), Err(ArithmeticError::DivisionByZero));
    }
}
