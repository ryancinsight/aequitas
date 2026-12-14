//! Verify and independently decode persisted SI and non-SI coordinates.

use aequitas::{
    systems::{
        ct::{HuDifference, StandardHu},
        si::{dimensions, units},
    },
    unit::{CoordinateDescriptor, CoordinateKind},
};

fn main() {
    let point =
        CoordinateDescriptor::affine::<dimensions::ThermodynamicTemperature, units::Celsius>();
    let interval =
        CoordinateDescriptor::linear::<dimensions::TemperatureDifference, units::Celsius>();
    let inch = CoordinateDescriptor::linear::<dimensions::Length, units::Inch>();
    let mut storage = [0; 64];
    for descriptor in [
        point,
        interval,
        inch,
        StandardHu::DESCRIPTOR,
        HuDifference::DESCRIPTOR,
    ] {
        let record = &mut storage[..descriptor.wire_len()];
        descriptor.encode(record).expect("write coordinate");
        assert_eq!(CoordinateDescriptor::decode(record), Ok(descriptor));
        descriptor.verify_wire(record).expect("typed verification");
    }

    assert_eq!(point.kind(), CoordinateKind::Point);
    assert_eq!(interval.kind(), CoordinateKind::Linear);
    assert_eq!(point.offset().map(f64::to_bits), Some(273.15_f64.to_bits()));
    assert_eq!(interval.offset(), None);
    assert_eq!(inch.scale().to_bits(), 0.0254_f64.to_bits());
    assert_eq!(StandardHu::DESCRIPTOR.kind(), CoordinateKind::Point);
    assert_eq!(HuDifference::DESCRIPTOR.kind(), CoordinateKind::Linear);

    let record = &mut storage[..point.wire_len()];
    point.encode(record).expect("write point");
    assert!(interval.verify_wire(record).is_err());

    // Independent framing oracle: 33-byte fixed prefix + 22 ASCII bytes.
    let mut boundary = [0_u8; 56];
    assert_eq!(interval.wire_len(), 55);
    interval
        .encode(&mut boundary[..55])
        .expect("write interval");
    assert_eq!(&boundary[33..55], b"temperature_difference");
    assert_eq!(CoordinateDescriptor::decode(&boundary[..55]), Ok(interval));
    // A trailing byte makes the name unknown, so the record is rejected.
    assert!(CoordinateDescriptor::decode(&boundary).is_err());
}
