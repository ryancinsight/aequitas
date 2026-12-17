//! Integers that binary64 represents exactly.

/// `value` when it is an integer in `[-2^53, 2^53]`, where every integer is a
/// binary64 number.
pub(crate) fn exact_f64_integer(value: i128) -> Option<f64> {
    const LIMIT: i128 = 1_i128 << 53;
    if !(-LIMIT..=LIMIT).contains(&value) {
        return None;
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "the magnitude check guarantees an exact binary64 integer"
    )]
    Some(value as f64)
}
