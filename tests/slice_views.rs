//! Zero-copy slice view tests for `Quantity<T, D>` (also run under Miri).

use core::cell::RefCell;

use aequitas::systems::si::quantities::{Force, Length};
use eunomia::{Bf16, F16, F32, F64};

const CONST_RAW: [f64; 3] = [1.0, 2.5, -4.0];
const CONST_VIEW: &[Length<f64>] = Length::from_base_slice(&CONST_RAW);
const CONST_BACK: &[f64] = Length::as_base_slice(CONST_VIEW);

static STATIC_RAW: [f64; 3] = [1.0, 2.5, -4.0];

#[test]
fn const_slice_views_preserve_values_and_pointers() {
    assert_eq!(CONST_VIEW.len(), 3);
    assert_eq!(CONST_VIEW[0].into_base().to_bits(), 1.0_f64.to_bits());
    assert_eq!(CONST_VIEW[1].into_base().to_bits(), 2.5_f64.to_bits());
    assert_eq!(CONST_VIEW[2].into_base().to_bits(), (-4.0_f64).to_bits());
    assert_eq!(CONST_BACK, &CONST_RAW);

    let view: &[Length<f64>] = Length::from_base_slice(&STATIC_RAW);
    let back: &[f64] = Length::as_base_slice(view);
    assert_eq!(view.as_ptr().cast::<f64>(), STATIC_RAW.as_ptr());
    assert_eq!(back.as_ptr(), STATIC_RAW.as_ptr());
}

fn check_scalar_shapes<T: Copy + core::fmt::Debug + PartialEq>(samples: [T; 4]) {
    let empty: &[T] = &[];
    let empty_q: &[Length<T>] = Length::from_base_slice(empty);
    assert!(empty_q.is_empty());
    assert!(Length::as_base_slice(empty_q).is_empty());

    let single = &samples[..1];
    let single_q: &[Length<T>] = Length::from_base_slice(single);
    assert_eq!(single_q.len(), 1);
    assert_eq!(single_q.as_ptr().cast::<T>(), single.as_ptr());
    assert_eq!(single_q[0].into_base(), samples[0]);
    assert_eq!(Length::as_base_slice(single_q), single);

    let full: &[T] = &samples;
    let full_q: &[Length<T>] = Length::from_base_slice(full);
    assert_eq!(full_q.as_ptr().cast::<T>(), full.as_ptr());
    assert_eq!(Length::as_base_slice(full_q), full);

    let sub = &samples[1..3];
    let sub_q: &[Length<T>] = Length::from_base_slice(sub);
    assert_eq!(sub_q.len(), 2);
    assert_eq!(sub_q.as_ptr().cast::<T>(), sub.as_ptr());
    assert_eq!(sub_q[0].into_base(), samples[1]);
    assert_eq!(sub_q[1].into_base(), samples[2]);
    assert_eq!(Length::as_base_slice(sub_q), sub);
}

#[test]
fn primitive_and_eunomia_floats_round_trip_without_copying() {
    check_scalar_shapes([0.0_f32, 1.5, -2.25, 9.0]);
    check_scalar_shapes([0.0_f64, 1.5, -2.25, 9.0]);
    check_scalar_shapes([
        F16::from_f32(0.0),
        F16::from_f32(1.5),
        F16::from_f32(-2.25),
        F16::from_f32(4.0),
    ]);
    check_scalar_shapes([
        Bf16::from_f32(0.0),
        Bf16::from_f32(1.5),
        Bf16::from_f32(-2.25),
        Bf16::from_f32(4.0),
    ]);
    check_scalar_shapes([F32(0.0), F32(1.5), F32(-2.25), F32(4.0)]);
    check_scalar_shapes([F64(0.0), F64(1.5), F64(-2.25), F64(4.0)]);
}

#[test]
fn mutable_slice_views_alias_in_both_directions() {
    let mut raw = [1.0_f64, 2.0, 3.0, 4.0];
    let raw_addr = raw.as_mut_ptr();

    let sub_q: &mut [Length<f64>] = Length::from_base_slice_mut(&mut raw[1..3]);
    assert_eq!(
        sub_q.as_ptr().cast::<f64>(),
        raw_addr.wrapping_add(1).cast_const()
    );
    sub_q[0] = Length::from_base(20.0);
    sub_q[1] = Length::from_base(30.0);
    assert_eq!(
        raw.map(f64::to_bits),
        [1.0_f64, 20.0, 30.0, 4.0].map(f64::to_bits)
    );

    let mut forces = [
        Force::from_base(5.0_f64),
        Force::from_base(6.0),
        Force::from_base(7.0),
    ];
    let forces_addr = forces.as_ptr().cast::<f64>();
    let base_mut: &mut [f64] = Force::as_base_slice_mut(&mut forces);
    assert_eq!(base_mut.as_ptr(), forces_addr);
    base_mut[1] = -60.0;
    assert_eq!(
        Force::as_base_slice(&forces)
            .iter()
            .copied()
            .map(f64::to_bits)
            .collect::<Vec<_>>(),
        [5.0_f64, -60.0, 7.0].map(f64::to_bits)
    );
    assert_eq!(forces[1].into_base().to_bits(), (-60.0_f64).to_bits());

    let mut empty: [f64; 0] = [];
    assert!(Length::from_base_slice_mut(&mut empty).is_empty());
    let mut empty_q: [Force<f64>; 0] = [];
    assert!(Force::as_base_slice_mut(&mut empty_q).is_empty());
}

#[test]
fn zst_elements_preserve_length_and_aliasing() {
    let mut units = [(), (), ()];
    let shared: &[Length<()>] = Length::from_base_slice(&units);
    assert_eq!(shared.len(), 3);
    assert_eq!(Length::as_base_slice(shared).len(), 3);
    assert_eq!(shared.as_ptr().cast::<()>(), units.as_ptr());

    let exclusive: &mut [Length<()>] = Length::from_base_slice_mut(&mut units);
    assert_eq!(exclusive.len(), 3);
    exclusive[1] = Length::from_base(());
    let back: &mut [()] = Length::as_base_slice_mut(exclusive);
    assert_eq!(back.len(), 3);

    let empty: &[()] = &[];
    assert!(Length::from_base_slice(empty).is_empty());
}

struct Tracked<'a> {
    id: usize,
    drops: &'a RefCell<Vec<usize>>,
}

impl Drop for Tracked<'_> {
    fn drop(&mut self) {
        self.drops.borrow_mut().push(self.id);
    }
}

#[test]
fn non_copy_drop_type_drops_once_in_exact_order() {
    let drops = RefCell::new(Vec::new());
    {
        let mut items = [
            Tracked {
                id: 1,
                drops: &drops,
            },
            Tracked {
                id: 2,
                drops: &drops,
            },
            Tracked {
                id: 3,
                drops: &drops,
            },
        ];
        {
            let view: &mut [Length<Tracked<'_>>] = Length::from_base_slice_mut(&mut items);
            assert_eq!(view.len(), 3);
            view[1].as_base_mut().id = 20;
            let raw: &mut [Tracked<'_>] = Length::as_base_slice_mut(view);
            raw[2].id = 30;
            assert!(drops.borrow().is_empty());
        }
        assert!(drops.borrow().is_empty());
        let shared: &[Length<Tracked<'_>>] = Length::from_base_slice(&items);
        let ids: Vec<usize> = Length::as_base_slice(shared).iter().map(|t| t.id).collect();
        assert_eq!(ids, [1, 20, 30]);
        assert!(drops.borrow().is_empty());
    }
    assert_eq!(*drops.borrow(), [1, 20, 30]);

    let q_drops = RefCell::new(Vec::new());
    {
        let mut quantities = [
            Force::from_base(Tracked {
                id: 10,
                drops: &q_drops,
            }),
            Force::from_base(Tracked {
                id: 11,
                drops: &q_drops,
            }),
        ];
        let raw_mut = Force::as_base_slice_mut(&mut quantities);
        raw_mut.swap(0, 1);
        assert!(q_drops.borrow().is_empty());
        let ids: Vec<usize> = Force::as_base_slice(&quantities)
            .iter()
            .map(|t| t.id)
            .collect();
        assert_eq!(ids, [11, 10]);
        assert!(q_drops.borrow().is_empty());
    }
    assert_eq!(*q_drops.borrow(), [11, 10]);
}
