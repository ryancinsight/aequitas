//! Verify a persisted coordinate against the expected provider type.

use aequitas::{
    systems::si::{dimensions, units},
    unit::CoordinateDescriptor,
};

fn main() {
    let point =
        CoordinateDescriptor::affine::<dimensions::ThermodynamicTemperature, units::Celsius>();
    let interval =
        CoordinateDescriptor::linear::<dimensions::TemperatureDifference, units::Celsius>();
    let mut storage = [0; 64];
    let record = &mut storage[..point.wire_len()];
    point.encode(record).expect("write coordinate");
    point.verify_wire(record).expect("typed verification");
    assert!(interval.verify_wire(record).is_err());
    assert_eq!(point.offset().map(f64::to_bits), Some(273.15_f64.to_bits()));
    assert_eq!(interval.scale().to_bits(), 1.0_f64.to_bits());
}
