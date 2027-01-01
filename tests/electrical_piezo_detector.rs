//! Tests for AC electrical, piezoelectric, acoustic, spectral/detector, and
//! reference-anchored logarithmic level capabilities (#323, #324).

use core::f64::consts::TAU;

use aequitas::Quantity;
use aequitas::dimension::SemanticTag;
use aequitas::systems::si::levels::{
    AbsoluteLevel, Dbm, DbmLevel, DbuvLevel, DbvLevel, DbwLevel, Decibel, LevelReference,
    NoiseFigure, PowerLevel,
};
use aequitas::systems::si::quantities::{
    AcousticImpedance, AngularFrequency, ApparentPower, Area, Capacitance, Dimensionless,
    ElasticCompliance, ElasticModulus, ElectricConductance, ElectricCurrent, ElectricPotential,
    ElectricalConductivity, ElectricalImpedance, ElectricalResistivity, Frequency, Inductance,
    Permittivity, PhotonFlux, PhotonFluxDensity, PiezoelectricChargeConstant,
    PiezoelectricStiffnessConstant, PiezoelectricStressConstant, PiezoelectricVoltageConstant,
    Power, PowerNoisePsd, PowerSpectralDensity, ReactivePower, Responsivity, Stress,
};
use aequitas::systems::si::spectral::{
    NoiseEquivalentPower, PowerAmplitudeSpectralDensity, SpecificDetectivity, SpectralRoot,
};
use aequitas::systems::si::units::{
    Ampere, AmperePerWatt, CoulombPerNewton, CoulombPerSquareMeter, Farad, FaradPerMeter, Henry,
    Hertz, Megarayl, MeterPerVolt, MillivoltMeterPerNewton, Milliwatt, NewtonPerCoulomb, Ohm,
    OhmMeter, Pascal, PerPascal, PhotonPerSecond, PhotonPerSquareCentimeterSecond,
    PhotonPerSquareMeterSecond, PicocoulombPerNewton, Rayl, Siemens, SiemensPerMeter,
    SquareCentimeter, Var, Volt, VoltAmpere, VoltMeterPerNewton, VoltPerMeter, Watt, WattPerHertz,
};
use aequitas::unit::Prefixed;
use aequitas::unit::prefixes::Mega;
use eunomia::Complex64;

fn assert_close(actual: f64, expected: f64, rel_tol: f64) {
    let scale = expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= rel_tol * scale,
        "actual={actual}, expected={expected}, diff={}",
        (actual - expected).abs()
    );
}

#[test]
fn resistivity_and_conductivity_are_reciprocals() {
    let rho = ElectricalResistivity::from_unit::<OhmMeter>(1.68e-8_f64);
    assert_close(rho.in_unit::<OhmMeter>(), 1.68e-8, 1e-15);
    let sigma: ElectricalConductivity<f64> = rho.reciprocal();
    assert_close(sigma.in_unit::<SiemensPerMeter>(), 1.0 / 1.68e-8, 1e-12);
    let round_trip: ElectricalResistivity<f64> = sigma.reciprocal();
    assert_close(round_trip.into_base(), 1.68e-8, 1e-12);
    let product: Dimensionless<f64> = rho * sigma;
    assert_close(product.into_base(), 1.0, 1e-12);
}

#[test]
fn power_spectral_density_and_bandwidth_integration() {
    // Thermal noise k_B T at 300 K ≈ 4.14e-21 W/Hz
    let psd = PowerSpectralDensity::from_unit::<WattPerHertz>(4.14e-21_f64);
    assert_close(psd.in_unit::<WattPerHertz>(), 4.14e-21, 1e-15);
    let bw = Frequency::from_unit::<Hertz>(1.0e6);
    let power: Power<f64> = psd.power_in_bandwidth(bw);
    assert_close(power.in_unit::<Watt>(), 4.14e-15, 1e-12);
    let recovered: PowerSpectralDensity<f64> = power.spectral_density(bw);
    assert_close(recovered.in_unit::<WattPerHertz>(), 4.14e-21, 1e-12);
    assert_eq!(
        SemanticTag::from_name("power_spectral_density"),
        Some(SemanticTag::PowerSpectralDensity)
    );
}

#[test]
fn apparent_and_reactive_power_units_and_angular_frequency_bridge() {
    let s = ApparentPower::from_unit::<VoltAmpere>(250.0_f64);
    assert_close(s.in_unit::<VoltAmpere>(), 250.0, 1e-15);
    let q = ReactivePower::from_unit::<Var>(120.0_f64);
    assert_close(q.in_unit::<Var>(), 120.0, 1e-15);

    let f = Frequency::from_unit::<Hertz>(5.0e6_f64);
    let omega = AngularFrequency::from_frequency(f);
    assert_close(omega.into_base(), TAU * 5.0e6, 1e-12);
    assert_close(omega.frequency().in_unit::<Hertz>(), 5.0e6, 1e-12);
}

#[test]
fn ac_reactance_susceptance_and_ohm_laws() {
    let omega = AngularFrequency::from_frequency(Frequency::from_unit::<Hertz>(1.0e6_f64));
    let ind = Inductance::from_unit::<Henry>(10.0e-6);
    let cap = Capacitance::from_unit::<Farad>(100.0e-12);

    let xl: ElectricalImpedance<f64> = omega.inductive_reactance(ind);
    let xc: ElectricalImpedance<f64> = omega.capacitive_reactance(cap);
    let bc: ElectricConductance<f64> = omega.capacitive_susceptance(cap);
    let bl: ElectricConductance<f64> = omega.inductive_susceptance(ind);

    assert_close(xl.in_unit::<Ohm>(), TAU * 10.0, 1e-12);
    assert_close(xc.in_unit::<Ohm>(), -1.0 / (TAU * 1.0e-4), 1e-12);
    assert_close(bc.in_unit::<Siemens>(), TAU * 1.0e-4, 1e-12);
    assert_close(bl.in_unit::<Siemens>(), -1.0 / (TAU * 10.0), 1e-12);
    assert_close(
        ind.reactance(omega).in_unit::<Ohm>(),
        xl.in_unit::<Ohm>(),
        1e-15,
    );
    assert_close(
        ind.susceptance(omega).in_unit::<Siemens>(),
        bl.in_unit::<Siemens>(),
        1e-15,
    );
    assert_close(
        cap.reactance(omega).in_unit::<Ohm>(),
        xc.in_unit::<Ohm>(),
        1e-15,
    );
    assert_close(
        cap.susceptance(omega).in_unit::<Siemens>(),
        bc.in_unit::<Siemens>(),
        1e-15,
    );

    // Real Ohm's law & power laws
    let cur = ElectricCurrent::from_unit::<Ampere>(2.0_f64);
    let res = ElectricalImpedance::from_unit::<Ohm>(50.0_f64);
    let volt: ElectricPotential<f64> = cur.ohm_voltage(res);
    assert_close(volt.in_unit::<Volt>(), 100.0, 1e-15);
    assert_close(volt.ohm_resistance(cur).in_unit::<Ohm>(), 50.0, 1e-15);
    assert_close(volt.electrical_power(cur).in_unit::<Watt>(), 200.0, 1e-15);
    assert_close(cur.joule_power(res).in_unit::<Watt>(), 200.0, 1e-15);
    assert_close(volt.dissipated_power(res).in_unit::<Watt>(), 200.0, 1e-15);

    // Complex phasor Ohm's law
    let i_phasor = ElectricCurrent::from_base(Complex64::new(2.0, -1.0));
    let z_phasor = ElectricalImpedance::from_base(Complex64::new(50.0, 10.0));
    let v_phasor: ElectricPotential<Complex64> = i_phasor.ohm_voltage(z_phasor);
    assert_eq!(v_phasor.into_base(), Complex64::new(110.0, -30.0));
    let z_back = v_phasor.ohm_resistance(i_phasor);
    assert_close(z_back.into_base().re, 50.0, 1e-12);
    assert_close(z_back.into_base().im, 10.0, 1e-12);
}

#[test]
fn reference_anchored_levels_and_noise_figure() {
    // 0 dBm = 1 mW, 30 dBm = 1 W
    let zero_dbm = DbmLevel::from_db(0.0_f64);
    assert_close(zero_dbm.to_quantity().in_unit::<Milliwatt>(), 1.0, 1e-12);
    assert_close(zero_dbm.to_quantity().in_unit::<Watt>(), 1.0e-3, 1e-12);
    assert_eq!(Dbm::SYMBOL, "dBm");

    let thirty_dbm = DbmLevel::from_db(30.0_f64);
    assert_close(thirty_dbm.to_quantity().in_unit::<Watt>(), 1.0, 1e-12);
    let from_w = DbmLevel::from_quantity(Power::from_unit::<Watt>(1.0)).expect("positive power");
    assert_close(from_w.in_db(), 30.0, 1e-12);

    // dBW: 0 dBW = 1 W, 10 dBW = 10 W
    let ten_dbw = DbwLevel::from_db(10.0_f64);
    assert_close(ten_dbw.to_quantity().in_unit::<Watt>(), 10.0, 1e-12);
    let from_10w = DbwLevel::from_quantity(Power::from_unit::<Watt>(10.0)).expect("positive");
    assert_close(from_10w.in_db(), 10.0, 1e-12);

    // dBV: 0 dBV = 1 V, 20 dBV = 10 V
    let twenty_dbv = DbvLevel::from_db(20.0_f64);
    assert_close(twenty_dbv.to_quantity().in_unit::<Volt>(), 10.0, 1e-12);
    let from_ten_volts =
        DbvLevel::from_quantity(ElectricPotential::from_unit::<Volt>(10.0)).expect("positive");
    assert_close(from_ten_volts.in_db(), 20.0, 1e-12);

    // dBµV: 120 dBµV = 1 V
    let v1 = DbuvLevel::from_db(120.0_f64);
    assert_close(v1.to_quantity().in_unit::<Volt>(), 1.0, 1e-12);
    let from_one_volt =
        DbuvLevel::from_quantity(ElectricPotential::from_unit::<Volt>(1.0)).expect("positive");
    assert_close(from_one_volt.in_db(), 120.0, 1e-12);

    // Nonpositive inputs return None
    assert!(DbmLevel::from_quantity(Power::from_unit::<Watt>(0.0)).is_none());
    assert!(DbvLevel::from_quantity(ElectricPotential::from_unit::<Volt>(-1.0)).is_none());

    // Affine arithmetic: AbsoluteLevel + PowerLevel -> AbsoluteLevel, AbsoluteLevel - AbsoluteLevel -> PowerLevel
    let gain = PowerLevel::from_unit::<Decibel>(20.0_f64);
    let boosted: AbsoluteLevel<f64, Dbm> = zero_dbm + gain;
    assert_close(boosted.in_db(), 20.0, 1e-12);
    let attenuated = boosted - PowerLevel::from_unit::<Decibel>(3.0_f64);
    assert_close(attenuated.in_db(), 17.0, 1e-12);
    let delta: PowerLevel<f64> = boosted - zero_dbm;
    assert_close(delta.in_unit::<Decibel>(), 20.0, 1e-12);

    // PowerLevel linear ratio & NoiseFigure helpers
    let nf = NoiseFigure::from_noise_factor(Dimensionless::from_base(10.0_f64)).expect("F >= 1");
    assert_close(nf.in_unit::<Decibel>(), 10.0, 1e-12);
    assert_close(nf.noise_factor().into_base(), 10.0, 1e-12);
    assert!(NoiseFigure::from_noise_factor(Dimensionless::from_base(0.5_f64)).is_none());

    let amp_db = PowerLevel::from_linear_amplitude_ratio(Dimensionless::from_base(10.0_f64))
        .expect("positive");
    assert_close(amp_db.in_unit::<Decibel>(), 20.0, 1e-12);
    assert_close(amp_db.linear_amplitude_ratio().into_base(), 10.0, 1e-12);
    assert_close(amp_db.linear_power_ratio().into_base(), 100.0, 1e-12);
}

#[test]
fn rayl_and_megarayl_acoustic_impedance() {
    let water = AcousticImpedance::from_unit::<Megarayl>(1.48_f64);
    assert_close(water.into_base(), 1.48e6, 1e-12);
    assert_close(water.in_unit::<Rayl>(), 1.48e6, 1e-12);
    assert_close(water.in_unit::<Megarayl>(), 1.48, 1e-15);
    let prefixed = AcousticImpedance::from_unit::<Prefixed<Mega, Rayl>>(1.48_f64);
    assert_close(prefixed.into_base(), 1.48e6, 1e-12);
}

#[test]
fn elastic_compliance_and_piezoelectric_constitutive_relations() {
    // ElasticModulus <-> ElasticCompliance reciprocal law
    let c33 = ElasticModulus::from_unit::<Pascal>(1.17e11_f64);
    let s33: ElasticCompliance<f64> = c33.compliance();
    assert_close(s33.in_unit::<PerPascal>(), 1.0 / 1.17e11, 1e-12);
    assert_close(s33.modulus().in_unit::<Pascal>(), 1.17e11, 1e-12);
    let stress = Stress::from_unit::<Pascal>(1.0e6_f64);
    let strain: Dimensionless<f64> = s33.strain_from_stress(stress);
    assert_close(strain.into_base(), 1.0e6 / 1.17e11, 1e-12);

    // Piezo constants: d = ε · g, e = c · d, h = g · c
    let eps = Permittivity::from_unit::<FaradPerMeter>(3.01e-8_f64);
    let g33 = PiezoelectricVoltageConstant::from_unit::<MillivoltMeterPerNewton>(19.7_f64);
    assert_close(g33.in_unit::<VoltMeterPerNewton>(), 19.7e-3, 1e-15);

    let d33: PiezoelectricChargeConstant<f64> = eps * g33;
    assert_close(
        d33.in_unit::<PicocoulombPerNewton>(),
        3.01e-8 * 19.7e-3 * 1e12,
        1e-12,
    );
    assert_close(
        d33.in_unit::<CoulombPerNewton>(),
        d33.in_unit::<MeterPerVolt>(),
        1e-15,
    );

    let e33: PiezoelectricStressConstant<f64> = c33 * d33;
    assert_close(
        e33.in_unit::<CoulombPerSquareMeter>(),
        1.17e11 * d33.into_base(),
        1e-12,
    );

    let h33: PiezoelectricStiffnessConstant<f64> = g33 * c33;
    assert_close(h33.in_unit::<VoltPerMeter>(), 19.7e-3 * 1.17e11, 1e-12);
    assert_close(
        h33.in_unit::<NewtonPerCoulomb>(),
        h33.in_unit::<VoltPerMeter>(),
        1e-15,
    );
}

#[test]
fn detector_responsivity_nep_detectivity_and_photon_flux() {
    // Responsivity * Power -> ElectricCurrent
    let r = Responsivity::from_unit::<AmperePerWatt>(0.55_f64);
    let p_opt = Power::from_unit::<Milliwatt>(2.0_f64);
    let i_photo: ElectricCurrent<f64> = r * p_opt;
    assert_close(i_photo.in_unit::<Ampere>(), 1.1e-3, 1e-15);

    // NoiseEquivalentPower (W/√Hz) <-> PowerNoisePsd (W²/Hz) & rms_over
    let nep: NoiseEquivalentPower<f64> = PowerAmplitudeSpectralDensity::from_base(1.0e-12);
    let psd: PowerNoisePsd<f64> = nep.squared();
    assert_close(psd.into_base(), 1.0e-24, 1e-12);
    let nep_back: NoiseEquivalentPower<f64> = psd.sqrt();
    assert_close(nep_back.into_base(), 1.0e-12, 1e-12);
    let rms_power: Power<f64> = nep.rms_over(Frequency::from_unit::<Hertz>(1.0e4));
    assert_close(rms_power.in_unit::<Watt>(), 1.0e-10, 1e-12);

    // SpecificDetectivity D* = √A / NEP, 1 Jones = 1e-2 m·√Hz/W
    let area = Area::from_unit::<SquareCentimeter>(1.0_f64);
    let d_star = SpecificDetectivity::from_nep(area, nep);
    assert_close(d_star.into_base(), 1.0e10, 1e-12);
    assert_close(d_star.in_jones(), 1.0e12, 1e-12);
    let from_jones = SpecificDetectivity::from_jones(1.0e12_f64);
    assert_close(from_jones.into_base(), 1.0e10, 1e-12);
    assert_close(d_star.nep(area).into_base(), 1.0e-12, 1e-12);

    // PhotonFlux <-> PhotonFluxDensity
    let flux = PhotonFlux::from_unit::<PhotonPerSecond>(1.0e12_f64);
    let density: PhotonFluxDensity<f64> = flux.flux_density(area);
    assert_close(
        density.in_unit::<PhotonPerSquareMeterSecond>(),
        1.0e16,
        1e-12,
    );
    assert_close(
        density.in_unit::<PhotonPerSquareCentimeterSecond>(),
        1.0e12,
        1e-12,
    );
    assert_close(
        density.photon_flux(area).in_unit::<PhotonPerSecond>(),
        1.0e12,
        1e-12,
    );
}

#[test]
fn zero_copy_slice_views_work_on_new_quantities() {
    let raw = [1.0e-8_f64, 2.0e-8_f64];
    let slice: &[ElectricalResistivity<f64>] = Quantity::from_base_slice(&raw);
    assert_eq!(slice.len(), 2);
    assert_close(slice[1].in_unit::<OhmMeter>(), 2.0e-8, 1e-15);

    let psd_raw = [4.0e-21_f64];
    let psd_slice: &[PowerSpectralDensity<f64>] = Quantity::from_base_slice(&psd_raw);
    assert_close(psd_slice[0].in_unit::<WattPerHertz>(), 4.0e-21, 1e-15);

    let comp_raw = [1.5e-11_f64];
    let comp_slice: &[ElasticCompliance<f64>] = Quantity::from_base_slice(&comp_raw);
    assert_close(comp_slice[0].in_unit::<PerPascal>(), 1.5e-11, 1e-15);
}
