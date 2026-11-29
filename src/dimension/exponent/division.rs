//! Exact division required by dimension roots.

use super::DimensionExponent;
use super::binary::{Bit0, Bit1, Canonical, Carry0, Carry1, LowOne, LowZero, NonZero, Zero};

struct Remainder0;
struct Remainder1;
struct Remainder2;

trait DivideThreeBit<Bit> {
    type Quotient: Canonical;
    type Remainder;
}

macro_rules! divide_three_bit {
    ($remainder:ty, $bit:ty, $quotient_bit:ident, $next_remainder:ty) => {
        impl<Q: Canonical + $quotient_bit> DivideThreeBit<$bit> for (Q, $remainder) {
            type Quotient = <Q as $quotient_bit>::Output;
            type Remainder = $next_remainder;
        }
    };
}

divide_three_bit!(Remainder0, Carry0, LowZero, Remainder0);
divide_three_bit!(Remainder0, Carry1, LowZero, Remainder1);
divide_three_bit!(Remainder1, Carry0, LowZero, Remainder2);
divide_three_bit!(Remainder1, Carry1, LowOne, Remainder0);
divide_three_bit!(Remainder2, Carry0, LowOne, Remainder1);
divide_three_bit!(Remainder2, Carry1, LowOne, Remainder2);

trait DivideThree {
    type Quotient: Canonical;
    type Remainder;
}

type ThirdState<N> = (<N as DivideThree>::Quotient, <N as DivideThree>::Remainder);

impl DivideThree for Zero {
    type Quotient = Zero;
    type Remainder = Remainder0;
}

macro_rules! divide_three {
    ($number:ident, $bit:ty) => {
        impl<N> DivideThree for $number<N>
        where
            N: Canonical + DivideThree,
            ThirdState<N>: DivideThreeBit<$bit>,
        {
            type Quotient = <ThirdState<N> as DivideThreeBit<$bit>>::Quotient;
            type Remainder = <ThirdState<N> as DivideThreeBit<$bit>>::Remainder;
        }
    };
}

divide_three!(Bit0, Carry0);
divide_three!(Bit1, Carry1);

pub(super) trait DivExact<Rhs> {
    type Output: DimensionExponent;
}

impl<N: NonZero> DivExact<Bit0<Bit1<Zero>>> for Bit0<N> {
    type Output = N;
}

impl<N, Quotient> DivExact<Bit1<Bit1<Zero>>> for N
where
    N: NonZero + DivideThree<Quotient = Quotient, Remainder = Remainder0>,
    Quotient: NonZero,
{
    type Output = Quotient;
}
