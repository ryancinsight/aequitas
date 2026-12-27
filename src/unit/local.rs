//! A unit chosen while the program runs, for dimensions marked [`Local`].

use core::{fmt, marker::PhantomData};

use eunomia::UnitScalar;

use crate::{
    Quantity,
    dimension::{Counted, Local, Localize},
    systems::si::dimensions,
};

use super::{LinearUnit, power::scale_power};

mod sealed {
    /// Which scale of a unit converts a dimension.
    pub enum Power {
        One,
        Two,
        Three,
    }
}
use sealed::Power;

/// Dimensions that a [`LocalUnit<B>`] converts.
///
/// Every unit converts the dimension `B` that it is a unit of. A unit of length
/// also converts a position, a grid spacing, an area and a volume. The trait is
/// sealed.
#[diagnostic::on_unimplemented(
    message = "a local unit of this dimension does not convert that quantity",
    note = "a unit converts its own dimension, and a unit of length also positions, grid spacings, areas and volumes",
    note = "an angle or a ratio has no exponent that could count a unit, so it has no local unit"
)]
pub trait PowerOf<B> {
    /// Selects the scale. Its type cannot be named elsewhere, which seals the trait.
    #[doc(hidden)]
    const POWER: Power;
}

impl<B: Localize<Output: Counted>> PowerOf<B> for B {
    const POWER: Power = Power::One;
}
impl PowerOf<dimensions::Length> for dimensions::Position {
    const POWER: Power = Power::One;
}
impl PowerOf<dimensions::Length> for dimensions::GridSpacing {
    const POWER: Power = Power::One;
}
impl PowerOf<dimensions::Length> for dimensions::Area {
    const POWER: Power = Power::Two;
}
impl PowerOf<dimensions::Length> for dimensions::Volume {
    const POWER: Power = Power::Three;
}

/// A linear unit of dimension `B` as a value: the unit that a count marked
/// [`Local`] is stated in.
///
/// It is made from a named aequitas unit and from nothing else, so scales and
/// symbols keep one owner. A file that names its unit selects one of several:
///
/// ```
/// use aequitas::{
///     Quantity,
///     dimension::Local,
///     systems::si::{
///         dimensions::{self, Length},
///         quantities,
///         units::{Inch, Meter, Millimeter},
///     },
///     unit::LocalUnit,
/// };
///
/// fn unit_of_file(name: &str) -> Option<LocalUnit<Length>> {
///     match name {
///         "millimeter" => Some(LocalUnit::of::<Millimeter>()),
///         "inch" => Some(LocalUnit::of::<Inch>()),
///         _ => None,
///     }
/// }
///
/// let unit = unit_of_file("inch").unwrap();
/// let edge = Quantity::<f64, Local<Length>>::from_base(2.0);
/// assert_eq!(unit.to_si(edge), quantities::Length::from_unit::<Inch>(2.0));
/// assert_eq!(unit.to_si(edge * edge * edge).into_base(), 8.0 * 16.387064e-6);
/// assert_eq!(unit.count(quantities::Length::from_unit::<Meter>(0.0508)), edge);
/// assert_eq!(unit.to_string(), "in");
/// ```
///
/// Two units are equal if they have the same scale, whichever type they were
/// made from. There is no default: an owner that has one says so itself.
///
/// The scales of the square and the cube are those of
/// [`Power<U, P2>`](super::Power) and `Power<U, P3>`. For every unit of length,
/// prefixed metres included, that is the nearest binary64 to the exact value.
/// Multiplying the rounded scale three times misses it for the centimetre, the
/// micrometre and the foot.
///
/// A unit converts the counts of its own owner. The type of a count does not
/// name the owner, so handing a count of one mesh to the unit of another
/// compiles. An area multiplied from local lengths belongs to the unit of
/// length, not to a separate `LocalUnit` of area.
///
/// A unit of length does not convert a pressure:
///
/// ```compile_fail,E0277
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, units::Meter}, unit::LocalUnit};
/// let unit = LocalUnit::<dimensions::Length>::of::<Meter>();
/// let _ = unit.to_si(Quantity::<f64, Local<dimensions::Pressure>>::from_base(1.0));
/// ```
///
/// A length that is in metres already is not converted again:
///
/// ```compile_fail,E0308
/// use aequitas::{systems::si::{dimensions, quantities::Length, units::Meter}, unit::LocalUnit};
/// let unit = LocalUnit::<dimensions::Length>::of::<Meter>();
/// let _ = unit.to_si(Length::from_base(1.0_f64));
/// ```
///
/// The unit has to be one of `B`:
///
/// ```compile_fail,E0277
/// use aequitas::{systems::si::{dimensions, units::Second}, unit::LocalUnit};
/// let _ = LocalUnit::<dimensions::Length>::of::<Second>();
/// ```
///
/// Angles have none. Square degrees have no exponent left to tell them from a
/// plain number, so the marker could not follow them:
///
/// ```compile_fail,E0277
/// use aequitas::{systems::si::{dimensions, units::Degree}, unit::LocalUnit};
/// let _ = LocalUnit::<dimensions::Angle>::of::<Degree>();
/// ```
pub struct LocalUnit<B> {
    scale: f64,
    // Behind a reference, so that a unit held beside coordinates is two words.
    detail: &'static Detail,
    dimension: PhantomData<B>,
}

/// What lengths alone do not need.
struct Detail {
    square: f64,
    cube: f64,
    symbol: &'static str,
}

impl<B> LocalUnit<B> {
    /// The aequitas unit `U`.
    #[must_use]
    pub const fn of<U: LinearUnit<B>>() -> Self
    where
        B: PowerOf<B>,
    {
        Self {
            scale: U::SCALE,
            detail: const {
                &Detail {
                    square: scale_power(U::SCALE, 2),
                    cube: scale_power(U::SCALE, 3),
                    symbol: U::SYMBOL,
                }
            },
            dimension: PhantomData,
        }
    }

    /// The abbreviation of the unit, such as `mm`.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        self.detail.symbol
    }

    /// The SI quantity that `count` states in this unit, or in its square or
    /// cube, whichever the dimension asks for.
    ///
    /// The count is multiplied by one scale and rounded once into `T`, as
    /// [`Quantity::from_unit`] does.
    #[inline]
    #[must_use]
    pub fn to_si<T: UnitScalar, D: PowerOf<B>>(
        self,
        count: Quantity<T, Local<D>>,
    ) -> Quantity<T, D> {
        Quantity::from_base(count.into_base().scale_by_factor(self.scale_of::<D>()))
    }

    /// The count of this unit, or of its square or cube, that states `quantity`.
    ///
    /// The quantity is divided by one scale and rounded once into `T`, as
    /// [`Quantity::in_unit`] does. Going to SI and back therefore rounds twice
    /// and can change the last bit.
    #[inline]
    #[must_use]
    pub fn count<T: UnitScalar, D: PowerOf<B>>(
        self,
        quantity: Quantity<T, D>,
    ) -> Quantity<T, Local<D>> {
        Quantity::from_base(quantity.into_base().divide_by_factor(self.scale_of::<D>()))
    }

    #[inline]
    const fn scale_of<D: PowerOf<B>>(self) -> f64 {
        match D::POWER {
            Power::One => self.scale,
            Power::Two => self.detail.square,
            Power::Three => self.detail.cube,
        }
    }
}

// Manual implementations put no bound on the marker `B`.
impl<B> Copy for LocalUnit<B> {}

impl<B> Clone for LocalUnit<B> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<B> PartialEq for LocalUnit<B> {
    /// The other scales follow from the first one, so it alone decides.
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.scale.to_bits() == other.scale.to_bits()
    }
}

impl<B> Eq for LocalUnit<B> {}

impl<B> fmt::Debug for LocalUnit<B> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("LocalUnit")
            .field(&self.symbol())
            .finish()
    }
}

/// The symbol of the unit.
impl<B> fmt::Display for LocalUnit<B> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(self.symbol())
    }
}
