//! Integers that binary64 represents exactly.

use eunomia::FloatElement;

/// `value` when it is an integer in `[-2^53, 2^53]`, where every integer is a
/// binary64 number.
pub(crate) fn binary64_integer(value: i128) -> Option<f64> {
    const LIMIT: i128 = 1_i128 << 53;
    if !(-LIMIT..=LIMIT).contains(&value) {
        return None;
    }
    i64::try_from(value).ok().map(f64::from_integer)
}

#[cfg(test)]
mod tests {
    use super::binary64_integer;
    use tracing::info_span;
    use tracing_subscriber::fmt::format::FmtSpan;

    #[test]
    fn signed_integer_conversion_keeps_exact_contract_boundary() {
        const LIMIT: i128 = 1_i128 << 53;
        let _trace = tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_span_events(FmtSpan::FULL)
                .with_test_writer()
                .finish(),
        );
        let arrange = info_span!("arrange").entered();
        let accepted = [
            (-LIMIT, -9_007_199_254_740_992.0_f64),
            (-LIMIT + 1, -9_007_199_254_740_991.0),
            (0, 0.0),
            (LIMIT - 1, 9_007_199_254_740_991.0),
            (LIMIT, 9_007_199_254_740_992.0),
        ];
        let rejected = [i128::MIN, -LIMIT - 1, LIMIT + 1, i128::MAX];
        drop(arrange);
        let act = info_span!("act").entered();
        let whole = accepted.map(|(value, _)| binary64_integer(value).map(f64::to_bits));
        let others = rejected.map(binary64_integer);
        drop(act);
        let _assert = info_span!("assert").entered();
        assert_eq!(
            whole,
            accepted.map(|(_, expected)| Some(expected.to_bits()))
        );
        assert_eq!(others, [None; 4]);
    }
}
