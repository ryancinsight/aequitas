//! Independent coordinate wire and physical-scale regressions.

use aequitas::{
    dimension::{SemanticTag, WireDimension},
    systems::si::{dimensions, units},
    unit::{CoordinateDescriptor, CoordinateWireError, Quotient},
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
    assert_eq!(kelvin.offset(), None);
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
        Err(CoordinateWireError::Length)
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
