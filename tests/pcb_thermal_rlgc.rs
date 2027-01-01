//! Integration tests for PCB layout, thermal resistance, sheet resistance,
//! copper weight, E-field units, and RLGC per-length quantities (#325).

use aequitas::Quantity;
use aequitas::dimension::SemanticTag;
use aequitas::systems::si::quantities::{
    Capacitance, CapacitancePerLength, ConductancePerLength, Dimensionless, ElectricConductance,
    ElectricFieldStrength, ElectricPotential, ElectricalImpedance, ElectricalResistivity,
    Inductance, InductancePerLength, Length, MassDensity, Power, ResistancePerLength,
    SheetResistance, SurfaceMassDensity, TemperatureDifference, ThermalResistance, Velocity,
};
use aequitas::systems::si::units::{
    Farad, FaradPerMeter, GramPerSquareMeter, Henry, HenryPerMeter, Inch, Kelvin, KelvinPerWatt,
    KilogramPerCubicMeter, KilogramPerSquareMeter, KilovoltPerMillimeter, Meter, MeterPerSecond,
    Mil, Millimeter, NanohenryPerMeter, Ohm, OhmMeter, OhmPerMeter, OhmPerSquare,
    OuncePerSquareFoot, PicofaradPerMeter, Siemens, SiemensPerMeter, Thou, Volt, VoltPerMeter,
    VoltPerMillimeter, Watt,
};

fn assert_close(actual: f64, expected: f64, rel_tol: f64) {
    let scale = expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= rel_tol * scale,
        "actual={actual}, expected={expected}, diff={}",
        (actual - expected).abs()
    );
}

#[test]
fn thermal_resistance_and_temperature_rise() {
    let r_th = ThermalResistance::from_unit::<KelvinPerWatt>(12.5_f64);
    let power = Power::from_unit::<Watt>(4.0_f64);
    let dt: TemperatureDifference<f64> = r_th.temperature_rise(power);
    assert_close(dt.in_unit::<Kelvin>(), 50.0, 1e-15);
    assert_close(
        dt.thermal_resistance(power).in_unit::<KelvinPerWatt>(),
        12.5,
        1e-15,
    );
    assert_close(dt.heat_flow(r_th).in_unit::<Watt>(), 4.0, 1e-15);
}

#[test]
fn sheet_resistance_and_trace_resistance() {
    // 1 oz copper (~35 µm) at ρ = 1.68e-8 Ω·m -> R_s ≈ 0.48 mΩ/sq
    let rho = ElectricalResistivity::from_unit::<OhmMeter>(1.68e-8_f64);
    let thickness = Length::from_unit::<Meter>(35.0e-6_f64);
    let r_sheet: SheetResistance<f64> = rho.sheet_resistance(thickness);
    assert_close(r_sheet.in_unit::<OhmPerSquare>(), 1.68e-8 / 35.0e-6, 1e-15);

    let length = Length::from_unit::<Millimeter>(50.0_f64);
    let width = Length::from_unit::<Millimeter>(0.5_f64);
    let r_trace: ElectricalImpedance<f64> = r_sheet.trace_resistance(length, width);
    assert_close(r_trace.in_unit::<Ohm>(), (1.68e-8 / 35.0e-6) * 100.0, 1e-12);

    let r_sq: ElectricalImpedance<f64> =
        r_sheet.resistance_for_squares(Dimensionless::from_base(100.0_f64));
    assert_close(r_sq.in_unit::<Ohm>(), r_trace.in_unit::<Ohm>(), 1e-15);
    assert_eq!(
        SemanticTag::from_name("sheet_resistance"),
        Some(SemanticTag::SheetResistance)
    );
}

#[test]
fn copper_weight_surface_mass_density_and_mil_thou() {
    let one_oz = SurfaceMassDensity::from_unit::<OuncePerSquareFoot>(1.0_f64);
    // 1 oz/ft² = (0.45359237 / 16) / (0.3048²) kg/m² ≈ 0.3051517272743712 kg/m²
    assert_close(
        one_oz.in_unit::<KilogramPerSquareMeter>(),
        0.305_151_727_273_940_65,
        1e-12,
    );
    assert_close(
        one_oz.in_unit::<GramPerSquareMeter>(),
        305.151_727_273_940_65,
        1e-12,
    );
    assert_close(one_oz.in_unit::<OuncePerSquareFoot>(), 1.0, 1e-15);

    let gsm = SurfaceMassDensity::from_unit::<GramPerSquareMeter>(500.0_f64);
    assert_close(gsm.in_unit::<KilogramPerSquareMeter>(), 0.5, 1e-15);

    // Copper thickness from 1 oz/ft² and bulk copper density 8960 kg/m³
    let rho_cu = MassDensity::from_unit::<KilogramPerCubicMeter>(8960.0_f64);
    let cu_thickness: Length<f64> = one_oz / rho_cu;
    assert_close(cu_thickness.in_unit::<Mil>(), 1.340_831_197_597_109_7, 1e-9);

    // Mil and Thou exact definitions: 1000 mil = 1 in = 25.4 mm
    let ten_mil = Length::from_unit::<Mil>(10.0_f64);
    assert_close(ten_mil.in_unit::<Millimeter>(), 0.254, 1e-15);
    assert_close(ten_mil.in_unit::<Inch>(), 0.01, 1e-15);
    assert_close(ten_mil.in_unit::<Thou>(), 10.0, 1e-15);
    let ten_thou = Length::from_unit::<Thou>(10.0_f64);
    assert_close(ten_thou.in_unit::<Mil>(), 10.0, 1e-15);
}

#[test]
fn electric_field_breakdown_units_and_law() {
    let e_fr4 = ElectricFieldStrength::from_unit::<KilovoltPerMillimeter>(20.0_f64);
    assert_close(e_fr4.in_unit::<VoltPerMillimeter>(), 20_000.0, 1e-15);
    assert_close(e_fr4.in_unit::<VoltPerMeter>(), 20.0e6, 1e-15);

    let gap = Length::from_unit::<Millimeter>(0.5_f64);
    let v_br: ElectricPotential<f64> = e_fr4.breakdown_voltage(gap);
    assert_close(v_br.in_unit::<Volt>(), 10_000.0, 1e-12);
}

#[test]
fn rlgc_per_length_quantities_and_transmission_line_laws() {
    // 50 Ω lossless microstrip: L' = 330 nH/m, C' = 132 pF/m -> Z0 = 50 Ω
    let r_line = ResistancePerLength::from_unit::<OhmPerMeter>(2.5_f64);
    let l_line = InductancePerLength::from_unit::<NanohenryPerMeter>(330.0_f64);
    let c_line = CapacitancePerLength::from_unit::<PicofaradPerMeter>(132.0_f64);
    let g_line = ConductancePerLength::from_unit::<SiemensPerMeter>(1.0e-5_f64);

    assert_close(l_line.in_unit::<HenryPerMeter>(), 330.0e-9, 1e-15);
    assert_close(c_line.in_unit::<FaradPerMeter>(), 132.0e-12, 1e-15);

    let z0: ElectricalImpedance<f64> = l_line.characteristic_impedance(c_line);
    assert_close(z0.in_unit::<Ohm>(), 50.0, 1e-12);
    let v_p: Velocity<f64> = l_line.phase_velocity(c_line);
    assert_close(
        v_p.in_unit::<MeterPerSecond>(),
        1.0 / (330.0e-9 * 132.0e-12_f64).sqrt(),
        1e-12,
    );

    // Integrating over trace length recovers lumped R, L, C, G directly
    let span = Length::from_unit::<Meter>(0.2_f64);
    let r_total: ElectricalImpedance<f64> = r_line * span;
    let l_total: Inductance<f64> = l_line * span;
    let c_total: Capacitance<f64> = c_line * span;
    let g_total: ElectricConductance<f64> = g_line * span;
    assert_close(r_total.in_unit::<Ohm>(), 0.5, 1e-15);
    assert_close(l_total.in_unit::<Henry>(), 66.0e-9, 1e-15);
    assert_close(c_total.in_unit::<Farad>(), 26.4e-12, 1e-15);
    assert_close(g_total.in_unit::<Siemens>(), 2.0e-6, 1e-15);
}

#[test]
fn zero_copy_slice_views_work_on_pcb_and_rlgc_quantities() {
    let r_th_raw = [10.0_f64, 25.0_f64];
    let r_th_slice: &[ThermalResistance<f64>] = Quantity::from_base_slice(&r_th_raw);
    assert_close(r_th_slice[1].in_unit::<KelvinPerWatt>(), 25.0, 1e-15);

    let rs_raw = [0.5e-3_f64];
    let rs_slice: &[SheetResistance<f64>] = Quantity::from_base_slice(&rs_raw);
    assert_close(rs_slice[0].in_unit::<OhmPerSquare>(), 0.5e-3, 1e-15);

    let l_raw = [330.0e-9_f64];
    let l_slice: &[InductancePerLength<f64>] = Quantity::from_base_slice(&l_raw);
    assert_close(l_slice[0].in_unit::<NanohenryPerMeter>(), 330.0, 1e-12);
}
