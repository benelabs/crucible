//! Checked arithmetic shared by example contracts and fixtures.
//! These helpers return `None` instead of allowing release-mode wrapping.

macro_rules! checked_ops { ($($ty:ty),+ $(,)?) => { $(
    pub fn add(left: $ty, right: $ty) -> Option<$ty> { left.checked_add(right) }
    pub fn sub(left: $ty, right: $ty) -> Option<$ty> { left.checked_sub(right) }
    pub fn mul(left: $ty, right: $ty) -> Option<$ty> { left.checked_mul(right) }
)+ } }
checked_ops!(u32);

pub fn div(left: u32, right: u32) -> Option<u32> {
    if right == 0 { None } else { Some(left / right) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rejects_overflow_underflow_and_zero_division() {
        assert_eq!(add(u32::MAX, 1), None);
        assert_eq!(sub(0u32, 1), None);
        assert_eq!(mul(u32::MAX, 2), None);
        assert_eq!(div(4u32, 0), None);
    }
}
