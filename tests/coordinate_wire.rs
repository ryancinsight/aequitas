//! Independent coordinate wire and physical-scale regressions.

use aequitas::{
    dimension::{SemanticTag, WireDimension},
    systems::{
        ct::{HuDifference, ShiftedCtNumber, StandardHu},
        si::{dimensions, units},
    },
    unit::{CoordinateDescriptor, CoordinateKind, CoordinateWireError, Quotient},
};

#[test]
fn provider_coordinates_preserve_point_interval_and_semantic_identity() {
    let celsius =
        CoordinateDescriptor::affine::<dimensions::ThermodynamicTemperature, units::Celsius>();
    let delta = CoordinateDescriptor::linear::<dimensions::TemperatureDifference, units::Celsius>();
    let kelvin =
        CoordinateDescriptor::linear::<dimensions::ThermodynamicTemperature, units::Kelvin>();
    assert_eq!(celsius.exponents(), [0, 0, 0, 0, 1, 0, 0]);
    assert_eq!(celsius.exponents(), delta.exponents());
    assert_eq!(celsius.semantics().name(), "absolute_temperature");
    assert_eq!(delta.semantics().name(), "temperature_difference");
    assert_eq!(
        celsius.offset().map(f64::to_bits),
        Some(273.15_f64.to_bits())
    );
    assert_eq!(delta.offset(), None);
    assert_eq!(celsius.kind(), CoordinateKind::Point);
    assert_eq!(kelvin.kind(), CoordinateKind::Point);
    assert_eq!(delta.kind(), CoordinateKind::Linear);
    assert_eq!(kelvin.offset().map(f64::to_bits), Some(0));
    assert_ne!(kelvin, delta);
    assert_eq!(kelvin.semantics(), SemanticTag::AbsoluteTemperature);
    assert_eq!(delta.scale().to_bits(), 1.0_f64.to_bits());

    let pressure = CoordinateDescriptor::linear::<dimensions::Pressure, units::Pascal>();
    let stress = CoordinateDescriptor::linear::<dimensions::Stress, units::Pascal>();
    assert_eq!(pressure.exponents(), [-1, 1, -2, 0, 0, 0, 0]);
    assert_eq!(pressure.exponents(), stress.exponents());
    assert_ne!(pressure.semantics(), stress.semantics());
    let mut record = vec![0; pressure.wire_len()];
    pressure.encode(&mut record).expect("encode pressure");
    assert!(stress.verify_wire(&record).is_err());
    assert_eq!(
        <dimensions::Stress as WireDimension>::SEMANTICS,
        SemanticTag::Stress
    );
}

#[test]
fn coordinate_wire_rejects_corruption_and_wrong_units() {
    let celsius =
        CoordinateDescriptor::affine::<dimensions::ThermodynamicTemperature, units::Celsius>();
    // Independent byte construction from the stated little-endian contract.
    let expected = [
        0x41, 0x45, 0x51, 0x43, 0x4f, 0x4f, 0x52, 0x44, 0x01, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
        0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0x3f, 0x66, 0x66, 0x66, 0x66, 0x66,
        0x12, 0x71, 0x40, 0x61, 0x62, 0x73, 0x6f, 0x6c, 0x75, 0x74, 0x65, 0x5f, 0x74, 0x65, 0x6d,
        0x70, 0x65, 0x72, 0x61, 0x74, 0x75, 0x72, 0x65,
    ];
    let mut record = vec![0; celsius.wire_len()];
    celsius.encode(&mut record).expect("encode");
    assert_eq!(record, expected);
    assert_eq!(CoordinateDescriptor::decode(&expected), Ok(celsius));
    assert_eq!(celsius.verify_wire(&record), Ok(()));
    for index in 0..record.len() {
        let mut changed = record.clone();
        changed[index] ^= 1;
        assert!(celsius.verify_wire(&changed).is_err(), "byte {index}");
        assert!(celsius.verify_wire(&record[..index]).is_err());
    }
    let mut trailing = record.clone();
    trailing.push(0);
    assert_eq!(
        celsius.verify_wire(&trailing),
        Err(CoordinateWireError::Semantic)
    );
    let mut version = record.clone();
    version[8] = 2;
    assert_eq!(
        celsius.verify_wire(&version),
        Err(CoordinateWireError::Version)
    );
    let mut short = [0xa5; 8];
    assert_eq!(celsius.encode(&mut short), Err(CoordinateWireError::Length));
    assert_eq!(short, [0xa5; 8]);
}

#[test]
fn non_si_and_composed_scales_come_from_provider_laws() {
    let inch = CoordinateDescriptor::linear::<dimensions::Length, units::Inch>();
    let meter = CoordinateDescriptor::linear::<dimensions::Length, units::Meter>();
    assert_eq!(inch.exponents(), meter.exponents());
    assert_eq!(inch.semantics(), meter.semantics());
    assert_eq!(inch.scale().to_bits(), 0.0254_f64.to_bits());
    assert_ne!(inch, meter);

    let psi = CoordinateDescriptor::linear::<dimensions::Pressure, units::PoundPerSquareInch>();
    let expected = 0.453_592_37 * 9.80665 / (0.0254 * 0.0254);
    assert!((psi.scale() - expected).abs() < 1e-9);
    let composed = CoordinateDescriptor::linear::<
        dimensions::Velocity,
        Quotient<units::Meter, units::Second>,
    >();
    let named = CoordinateDescriptor::linear::<dimensions::Velocity, units::MeterPerSecond>();
    assert_eq!(composed.exponents(), [1, 0, -1, 0, 0, 0, 0]);
    assert_eq!(composed.scale().to_bits(), 1.0_f64.to_bits());
    let mut record = vec![0; composed.wire_len()];
    composed.encode(&mut record).expect("encode composed");
    assert_eq!(named.verify_wire(&record), Ok(()));
}

#[test]
fn hu_points_and_intervals_use_the_provider_frame() {
    let standard = StandardHu::DESCRIPTOR;
    let shifted = ShiftedCtNumber::DESCRIPTOR;
    let interval = HuDifference::DESCRIPTOR;
    assert_eq!(standard.kind(), CoordinateKind::Point);
    assert_eq!(shifted.kind(), CoordinateKind::Point);
    assert_eq!(interval.kind(), CoordinateKind::Linear);
    assert_eq!(standard.offset().map(f64::to_bits), Some(0));
    assert_eq!(
        shifted.offset().map(f64::to_bits),
        Some((-1000.0_f64).to_bits())
    );
    assert_eq!(interval.offset(), None);
    for descriptor in [standard, shifted, interval] {
        assert_eq!(descriptor.scale().to_bits(), 1.0_f64.to_bits());
        let mut wire = vec![0; descriptor.wire_len()];
        descriptor.encode(&mut wire).expect("write CT descriptor");
        assert_eq!(CoordinateDescriptor::decode(&wire), Ok(descriptor));
        wire[9] = 1;
        assert_eq!(
            CoordinateDescriptor::decode(&wire),
            Err(CoordinateWireError::Mismatch)
        );
    }
}

#[test]
fn checked_decode_rejects_invalid_kind_names_and_coefficients() {
    let delta = CoordinateDescriptor::linear::<dimensions::TemperatureDifference, units::Celsius>();
    let mut wire = vec![0; delta.wire_len()];
    delta.encode(&mut wire).expect("write interval descriptor");

    let mut altered = wire.clone();
    altered[16] = 2;
    assert_eq!(
        CoordinateDescriptor::decode(&altered),
        Err(CoordinateWireError::Kind)
    );
    altered[16] = 1;
    assert_eq!(
        CoordinateDescriptor::decode(&altered),
        Err(CoordinateWireError::Kind)
    );
    altered[16] = 0;
    altered[32] = 0x80;
    assert_eq!(
        CoordinateDescriptor::decode(&altered),
        Err(CoordinateWireError::Coefficients)
    );

    for invalid in [0.0_f64, -1.0, f64::INFINITY, f64::NAN] {
        let mut altered = wire.clone();
        altered[17..25].copy_from_slice(&invalid.to_le_bytes());
        assert_eq!(
            CoordinateDescriptor::decode(&altered),
            Err(CoordinateWireError::Coefficients)
        );
    }
    wire[33] = 0xff;
    assert_eq!(
        CoordinateDescriptor::decode(&wire),
        Err(CoordinateWireError::Semantic)
    );
}

#[test]
fn wire_dimension_does_not_narrow_signed_range_endpoints() {
    use aequitas::dimension::Dimension;
    use typenum::{N128, P127};

    type Endpoints = Dimension<N128, P127, N128, P127, N128, P127, N128>;
    assert_eq!(
        <Endpoints as WireDimension>::EXPONENTS,
        [-128, 127, -128, 127, -128, 127, -128]
    );
}

#[test]
fn coordinate_wire_preserves_semantic_name_length_boundary() {
    let rate =
        CoordinateDescriptor::linear::<dimensions::FirstOrderRateConstant, units::PerSecond>();
    // This name is 25 bytes. The vocabulary maximum follows the longest tag,
    // which is now longer; a name past that maximum is still a length error.
    assert_eq!("first_order_rate_constant".len(), 25);
    let longest = SemanticTag::ALL
        .iter()
        .map(|tag| tag.name().len())
        .max()
        .expect("vocabulary");
    assert!(longest >= 25);
    let mut wire = [0_u8; 59];
    assert_eq!(rate.wire_len(), 58);
    rate.encode(&mut wire[..58]).expect("encode name");
    assert_eq!(&wire[33..58], b"first_order_rate_constant");
    assert_eq!(CoordinateDescriptor::decode(&wire[..58]), Ok(rate));
    assert_eq!(
        CoordinateDescriptor::decode(&wire[..33]),
        Err(CoordinateWireError::Length)
    );
    assert_eq!(
        CoordinateDescriptor::decode(&wire[..57]),
        Err(CoordinateWireError::Semantic)
    );
    let mut overlong = vec![0_u8; 33 + longest + 1];
    overlong[..33].copy_from_slice(&wire[..33]);
    overlong[33..].fill(b'a');
    assert_eq!(
        CoordinateDescriptor::decode(&overlong),
        Err(CoordinateWireError::Length)
    );

    // A shorter name still round-trips at its own length.
    let delta = CoordinateDescriptor::linear::<dimensions::TemperatureDifference, units::Celsius>();
    assert_eq!(delta.wire_len(), 55);
    delta.encode(&mut wire[..55]).expect("encode shorter name");
    assert_eq!(CoordinateDescriptor::decode(&wire[..55]), Ok(delta));
}

#[test]
fn coordinate_wire_rejects_point_kind_for_all_linear_tags() {
    for descriptor in [
        CoordinateDescriptor::linear::<dimensions::Length, units::Meter>(),
        CoordinateDescriptor::linear::<dimensions::Stress, units::Pascal>(),
        CoordinateDescriptor::linear::<dimensions::Mass, units::Kilogram>(),
    ] {
        let mut wire = vec![0_u8; descriptor.wire_len()];
        descriptor.encode(&mut wire).expect("encode linear");
        wire[16] = 1; // flip Linear -> Point
        wire[25..33].copy_from_slice(&42.0_f64.to_le_bytes());
        assert_eq!(
            CoordinateDescriptor::decode(&wire),
            Err(CoordinateWireError::Kind)
        );
    }
}
