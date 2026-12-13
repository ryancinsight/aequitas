//! A turnover counts catalytic events per active site. Its SI exponent
//! agrees with frequency, but the two quantities must not unify.
use aequitas::{
    dimension::SemanticTag,
    systems::si::{
        quantities::{Frequency, TurnoverRate},
        units::{TurnoversPerMinute, TurnoversPerSecond},
    },
};
use eunomia::{FloatElement, UnitScalar};
use tracing::info_span;
use tracing_subscriber::fmt::format::FmtSpan;

fn check<T: FloatElement + UnitScalar>(minute: T, second: T) {
    let _case = info_span!("turnover", scalar = std::any::type_name::<T>()).entered();
    let rate =
        info_span!("arrange").in_scope(|| TurnoverRate::from_unit::<TurnoversPerMinute>(minute));
    let observed = info_span!("act").in_scope(|| rate.in_unit::<TurnoversPerSecond>());
    info_span!("assert").in_scope(|| {
        assert_eq!(observed, second);
        assert_eq!(size_of::<TurnoverRate<T>>(), size_of::<T>());
        assert_ne!(
            std::any::TypeId::of::<TurnoverRate<T>>(),
            std::any::TypeId::of::<Frequency<T>>()
        );
        let tag = SemanticTag::from_name("turnover_rate").expect("registered turnover tag");
        assert_eq!(tag, SemanticTag::TurnoverRate);
        assert_eq!(tag.discriminant(), 34);
    });
}

#[test]
fn turnover_is_a_distinct_reciprocal_time() {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(FmtSpan::FULL)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        // 60 s per minute, with exact dyadic expected rates.
        check::<f32>(120., 2.);
        check::<f64>(15., 0.25);
    });
}
