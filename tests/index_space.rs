//! Runtime, dimensional, and wire tests for index-space coordinates and spacing.

use core::any::TypeId;

use aequitas::dimension::{SemanticTag, WireDimension};
use aequitas::systems::si::dimensions;
use aequitas::systems::si::quantities::{
    Dimensionless, GridSpacing, IndexOffset, IndexPosition, Length, PixelSpacing, Position,
    VoxelSpacing,
};
use aequitas::systems::si::units::{Meter, Millimeter, One};
use aequitas::unit::{CoordinateDescriptor, CoordinateKind, CoordinateWireError};

#[test]
fn index_space_wire_kinds_and_round_trips() {
    assert_eq!(
        <dimensions::IndexPosition as WireDimension>::EXPONENTS,
        [0; 7]
    );
    assert_eq!(
        <dimensions::IndexOffset as WireDimension>::EXPONENTS,
        [0; 7]
    );
    assert_eq!(
        <dimensions::GridSpacing as WireDimension>::EXPONENTS,
        [1, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        <dimensions::IndexPosition as WireDimension>::SEMANTICS,
        SemanticTag::IndexPosition
    );
    assert_eq!(
        <dimensions::IndexOffset as WireDimension>::SEMANTICS,
        SemanticTag::IndexOffset
    );
    assert_eq!(
        <dimensions::GridSpacing as WireDimension>::SEMANTICS,
        SemanticTag::GridSpacing
    );

    let pos = CoordinateDescriptor::linear::<dimensions::IndexPosition, One>();
    let off = CoordinateDescriptor::linear::<dimensions::IndexOffset, One>();
    let sp = CoordinateDescriptor::linear::<dimensions::GridSpacing, Millimeter>();
    assert_eq!(pos.kind(), CoordinateKind::Point);
    assert_eq!(pos.offset().map(f64::to_bits), Some(0.0_f64.to_bits()));
    assert_eq!(off.kind(), CoordinateKind::Linear);
    assert_eq!(off.offset(), None);
    assert_eq!(sp.kind(), CoordinateKind::Linear);
    assert_eq!(sp.offset(), None);

    for desc in [pos, off, sp] {
        let mut wire = vec![0_u8; desc.wire_len()];
        desc.encode(&mut wire).expect("encode");
        assert_eq!(CoordinateDescriptor::decode(&wire), Ok(desc));
        let mut flipped = wire;
        flipped[16] = u8::from(desc.kind() == CoordinateKind::Linear);
        assert_eq!(
            CoordinateDescriptor::decode(&flipped),
            Err(CoordinateWireError::Kind)
        );
    }
    assert_eq!(TypeId::of::<PixelSpacing>(), TypeId::of::<GridSpacing>());
    assert_eq!(TypeId::of::<VoxelSpacing>(), TypeId::of::<GridSpacing>());
}

#[test]
fn index_affine_and_dimensional_laws_round_trip() {
    let mut idx = IndexPosition::from_origin(IndexOffset::from_unit::<One>(10.0_f64));
    let step = IndexOffset::from_unit::<One>(2.5_f64);
    let moved: IndexPosition = idx + step;
    assert_eq!(moved, step + idx);
    assert_eq!(
        moved.offset_from_origin().into_base().to_bits(),
        12.5_f64.to_bits()
    );
    idx += step;
    assert_eq!(idx, moved);
    let diff: IndexOffset = moved - IndexPosition::from_origin(IndexOffset::from_base(10.0));
    assert_eq!(diff.value(), Dimensionless::from_base(2.5));
    let back: IndexPosition = moved - diff;
    assert_eq!(
        back.offset_from_origin().into_base().to_bits(),
        10.0_f64.to_bits()
    );

    let scaled_off: IndexOffset = step * 2.0;
    let scaled_sp: GridSpacing = GridSpacing::from_unit::<Millimeter>(0.5) * 2.0;
    let len_a: Length = scaled_off * scaled_sp;
    let len_b: Length = scaled_sp * scaled_off;
    assert_eq!(len_a.in_unit::<Millimeter>().to_bits(), 5.0_f64.to_bits());
    assert_eq!(len_b.in_unit::<Millimeter>().to_bits(), 5.0_f64.to_bits());
    let recovered_off: IndexOffset = len_a / scaled_sp;
    let recovered_sp: GridSpacing = len_a / scaled_off;
    assert_eq!(recovered_off.into_base().to_bits(), 5.0_f64.to_bits());
    assert_eq!(
        recovered_sp.in_unit::<Millimeter>().to_bits(),
        1.0_f64.to_bits()
    );
    assert_eq!(GridSpacing::from_length(len_a).length(), len_a);
}

#[test]
fn position_and_index_convert_with_origin_and_millimeter_spacing() {
    let origin = Position::from_unit::<Millimeter>(-12.5_f64);
    let spacing = GridSpacing::from_unit::<Millimeter>(0.25_f64);
    let idx = IndexPosition::from_base(54.0_f64);
    let pos: Position = idx.to_position(origin, spacing);
    assert!((pos.in_unit::<Meter>() - 1.0e-3).abs() <= 1e-17);
    assert!((pos.in_unit::<Millimeter>() - 1.0).abs() <= 1e-14);
    let round_trip = pos.to_index(origin, spacing);
    assert!((round_trip.offset_from_origin().into_base() - 54.0).abs() <= 1e-12);

    let exact_origin = Position::from_unit::<Meter>(-12.5_f64);
    let exact_spacing = GridSpacing::from_unit::<Meter>(0.25_f64);
    let exact_pos = idx.to_position(exact_origin, exact_spacing);
    assert_eq!(exact_pos.in_unit::<Meter>().to_bits(), 1.0_f64.to_bits());
    assert_eq!(
        exact_pos
            .to_index(exact_origin, exact_spacing)
            .offset_from_origin()
            .into_base()
            .to_bits(),
        54.0_f64.to_bits()
    );
}
