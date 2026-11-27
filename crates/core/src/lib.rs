/// Pure, Lean-verifiable microservice domain logic.
///
/// Put business rules, state transitions, and validation math here—never I/O
/// (`tokio`, HTTP, gRPC, or database calls). Run `just extract` and
/// `just verify` to check proofs in `crates/core/proofs/lean/`.

/// Clamps `val` to `[min, max]`, delegating to the shared verified primitive.
#[hax_lib::requires(min <= max)]
#[hax_lib::ensures(|result| result >= min && result <= max)]
pub fn clamp_value(val: u32, min: u32, max: u32) -> u32 {
    rust_hax_lean_template::clamp_u32(val, min, max)
}

/// Adds two unsigned values without overflowing.
#[hax_lib::ensures(|result| result >= a && result >= b)]
pub fn add_saturating(a: u32, b: u32) -> u32 {
    rust_hax_lean_template::saturating_add_u32(a, b)
}

/// Example microservice rule: add `bonus` to `requested` without overflow,
/// then clamp the result to `[min, max]`.
#[hax_lib::requires(min <= max)]
#[hax_lib::ensures(|result| result >= min && result <= max)]
pub fn apply_bounded_bonus(requested: u32, bonus: u32, min: u32, max: u32) -> u32 {
    let total = add_saturating(requested, bonus);
    clamp_value(total, min, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clamp_value() {
        assert_eq!(clamp_value(42, 1, 10), 10);
    }

    #[test]
    fn test_add_saturating() {
        assert_eq!(add_saturating(u32::MAX, 5), u32::MAX);
    }

    #[test]
    fn test_apply_bounded_bonus() {
        assert_eq!(apply_bounded_bonus(8, 5, 1, 10), 10);
        assert_eq!(apply_bounded_bonus(2, 3, 1, 10), 5);
    }
}
