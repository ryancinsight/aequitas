//! Provider-derived coordinate identities for typed persistence boundaries.

use core::fmt;

use crate::{
    dimension::{SemanticTag, WireDimension},
    systems::ct::{HuDifference, ShiftedCtNumber, StandardHu},
};

use super::{AffineUnit, Unit};

const MAGIC: &[u8; 8] = b"AEQCOORD";
const VERSION: u8 = 1;
const HEADER: usize = 33;

/// Points whose unit conversion is a scale, including a zero offset.
///
/// Kelvin, the metre of a length position, and the pascal of an absolute
/// pressure are points. Their intervals (a temperature difference, a length,
/// a pressure difference) stay linear and carry no offset.
const fn is_affine_point(tag: SemanticTag) -> bool {
    matches!(
        tag,
        SemanticTag::AbsoluteTemperature
            | SemanticTag::Position
            | SemanticTag::AbsolutePressure
            | SemanticTag::IndexPosition
    )
}

/// The role of the recorded coordinate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoordinateKind {
    /// A linear quantity or an interval, converted using a scale alone.
    Linear,
    /// A point in an affine space, including points whose offset is zero.
    Point,
}

/// Persistent physical identity of a provider coordinate.
///
/// The identity is the SI exponent vector, stable semantic tag, coordinate
/// kind, and exact binary64 coefficients declared by the provider. Equivalent
/// unit expressions share an identity regardless of their display spelling.
/// CT uses the standard HU frame, identified by the semantic tag, with an
/// all-zero axis vector. The vector alone cannot identify that frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CoordinateDescriptor {
    exponents: [i8; 7],
    semantics: SemanticTag,
    scale_bits: u64,
    offset_bits: Option<u64>,
}

/// A coordinate record could not be written, decoded or verified.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum CoordinateWireError {
    /// The supplied buffer has an incorrect length.
    Length,
    /// The record magic is invalid.
    Magic,
    /// The record version is unsupported.
    Version,
    /// The semantic name is unknown or malformed.
    Semantic,
    /// The coordinate kind is invalid for the record.
    Kind,
    /// The conversion coefficients are invalid or noncanonical.
    Coefficients,
    /// The record differs from the expected provider coordinate.
    Mismatch,
}

impl fmt::Display for CoordinateWireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Length => "incorrect coordinate record length",
            Self::Magic => "invalid coordinate record magic",
            Self::Version => "unsupported coordinate record version",
            Self::Semantic => "unknown or malformed coordinate semantic name",
            Self::Kind => "invalid coordinate kind",
            Self::Coefficients => "invalid coordinate coefficients",
            Self::Mismatch => "coordinate differs from the expected provider descriptor",
        })
    }
}

impl core::error::Error for CoordinateWireError {}

impl CoordinateDescriptor {
    /// Reflect a named or composed linear unit without allocating.
    ///
    /// Absolute thermodynamic units with multiplicative conversion, such
    /// as kelvin, are recorded as points with a zero offset.
    #[must_use]
    pub const fn linear<D: WireDimension, U: Unit<D>>() -> Self {
        Self::new(
            D::EXPONENTS,
            D::SEMANTICS,
            U::SCALE,
            if is_affine_point(D::SEMANTICS) {
                Some(0.0)
            } else {
                None
            },
        )
    }

    /// Reflect an affine point coordinate without allocating.
    #[must_use]
    pub const fn affine<D: WireDimension, U: AffineUnit<D>>() -> Self {
        Self::new(D::EXPONENTS, D::SEMANTICS, U::SCALE, Some(U::OFFSET))
    }

    pub(crate) const fn ct(semantics: SemanticTag, offset: Option<f64>) -> Self {
        Self::new([0; 7], semantics, 1.0, offset)
    }

    const fn new(
        exponents: [i8; 7],
        semantics: SemanticTag,
        scale: f64,
        offset: Option<f64>,
    ) -> Self {
        Self {
            exponents,
            semantics,
            scale_bits: scale.to_bits(),
            offset_bits: match offset {
                Some(value) => Some(value.to_bits()),
                None => None,
            },
        }
    }

    /// SI exponents in length, mass, time, current, temperature, amount and luminosity order.
    #[must_use]
    pub const fn exponents(self) -> [i8; 7] {
        self.exponents
    }

    /// Stable semantic marker.
    #[must_use]
    pub const fn semantics(self) -> SemanticTag {
        self.semantics
    }

    /// Whether the coordinate records a point or a linear quantity.
    #[must_use]
    pub const fn kind(self) -> CoordinateKind {
        if self.offset_bits.is_some() {
            CoordinateKind::Point
        } else {
            CoordinateKind::Linear
        }
    }

    /// Multiplier into the canonical frame, also used for intervals and standard deviations.
    ///
    /// Covariance scales by the product of the two axes' multipliers.
    #[must_use]
    pub const fn scale(self) -> f64 {
        f64::from_bits(self.scale_bits)
    }

    /// Offset for a point conversion. Intervals, standard deviations and
    /// covariances use only the corresponding scales.
    #[must_use]
    pub const fn offset(self) -> Option<f64> {
        match self.offset_bits {
            Some(bits) => Some(f64::from_bits(bits)),
            None => None,
        }
    }

    /// Exact byte length of the versioned coordinate record.
    #[must_use]
    pub const fn wire_len(self) -> usize {
        HEADER + self.semantics.name().len()
    }

    /// Encode into exact caller-owned storage.
    ///
    /// Version 1 contains eight magic bytes, one version byte, seven signed
    /// axis bytes, one kind byte (0 linear, 1 point), and two little-endian
    /// binary64 values for scale and offset. Linear records use positive
    /// zero in the offset field. The record ends with the ASCII semantic name.
    ///
    /// # Errors
    /// Returns a length error without modifying an incorrectly sized buffer.
    pub fn encode(self, destination: &mut [u8]) -> Result<(), CoordinateWireError> {
        if destination.len() != self.wire_len() {
            return Err(CoordinateWireError::Length);
        }
        let (header, name) = destination.split_at_mut(HEADER);
        header[..8].copy_from_slice(MAGIC);
        header[8] = VERSION;
        for (slot, exponent) in header[9..16].iter_mut().zip(self.exponents) {
            *slot = exponent.to_le_bytes()[0];
        }
        header[16] = u8::from(self.offset_bits.is_some());
        header[17..25].copy_from_slice(&self.scale_bits.to_le_bytes());
        header[25..33].copy_from_slice(&self.offset_bits.unwrap_or(0).to_le_bytes());
        name.copy_from_slice(self.semantics.name().as_bytes());
        Ok(())
    }

    /// Decode an entire record with checked framing and numeric coefficients.
    ///
    /// A decoded record describes its stored mapping, including composed
    /// scales. Use [`Self::verify_wire`] to bind untrusted bytes to a typed
    /// provider coordinate expected by the application.
    ///
    /// # Errors
    /// Rejects malformed records, unknown versions and semantic names, and
    /// invalid kinds or coefficients.
    pub fn decode(record: &[u8]) -> Result<Self, CoordinateWireError> {
        let (header, name) = record
            .split_first_chunk::<HEADER>()
            .ok_or(CoordinateWireError::Length)?;
        if &header[..8] != MAGIC {
            return Err(CoordinateWireError::Magic);
        }
        if header[8] != VERSION {
            return Err(CoordinateWireError::Version);
        }
        if name.is_empty() || name.len() > SemanticTag::MAX_NAME_LEN {
            return Err(CoordinateWireError::Length);
        }
        let semantics = core::str::from_utf8(name)
            .ok()
            .and_then(SemanticTag::from_name)
            .ok_or(CoordinateWireError::Semantic)?;
        let mut exponents = [0; 7];
        for (exponent, byte) in exponents.iter_mut().zip(&header[9..16]) {
            *exponent = i8::from_le_bytes([*byte]);
        }
        let scale_bits = u64::from_le_bytes(
            header[17..25]
                .try_into()
                .map_err(|_| CoordinateWireError::Length)?,
        );
        let offset_bits = u64::from_le_bytes(
            header[25..33]
                .try_into()
                .map_err(|_| CoordinateWireError::Length)?,
        );
        let scale = f64::from_bits(scale_bits);
        if !scale.is_finite() || scale <= 0.0 {
            return Err(CoordinateWireError::Coefficients);
        }
        let offset_bits = match header[16] {
            0 if offset_bits == 0 => None,
            1 if f64::from_bits(offset_bits).is_finite() => Some(offset_bits),
            0 | 1 => return Err(CoordinateWireError::Coefficients),
            _ => return Err(CoordinateWireError::Kind),
        };
        let descriptor = Self {
            exponents,
            semantics,
            scale_bits,
            offset_bits,
        };
        match semantics {
            SemanticTag::AbsoluteTemperature
            | SemanticTag::Position
            | SemanticTag::AbsolutePressure
            | SemanticTag::IndexPosition
                if offset_bits.is_none() =>
            {
                return Err(CoordinateWireError::Kind);
            }
            SemanticTag::TemperatureDifference
            | SemanticTag::PressureDifference
            | SemanticTag::IndexOffset
            | SemanticTag::GridSpacing
                if offset_bits.is_some() =>
            {
                return Err(CoordinateWireError::Kind);
            }
            SemanticTag::StandardHu => descriptor.require(StandardHu::DESCRIPTOR)?,
            SemanticTag::HuDifference => descriptor.require(HuDifference::DESCRIPTOR)?,
            SemanticTag::ShiftedCtNumber => descriptor.require(ShiftedCtNumber::DESCRIPTOR)?,
            _ => {}
        }
        Ok(descriptor)
    }

    fn require(self, expected: Self) -> Result<(), CoordinateWireError> {
        if self == expected {
            Ok(())
        } else {
            Err(CoordinateWireError::Mismatch)
        }
    }

    /// Verify that a record matches the exact expected typed coordinate.
    ///
    /// # Errors
    /// Returns a decoding error or a descriptor mismatch.
    pub fn verify_wire(self, record: &[u8]) -> Result<(), CoordinateWireError> {
        Self::decode(record)?.require(self)
    }
}
