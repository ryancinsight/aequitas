//! Provider-derived coordinate identities for typed persistence boundaries.

use crate::dimension::{SemanticTag, WireDimension};

use super::{AffineUnit, Unit};

const MAGIC: &[u8; 8] = b"AEQCOORD";
const VERSION: u8 = 1;
const HEADER: usize = 33;

/// Physical identity of a typed coordinate map into canonical SI.
///
/// Equality on the wire concerns the dimension, semantic marker, scale and
/// optional affine offset, not the display symbol or spelling of a unit.
/// Equivalent named and composed units may therefore have the same record.
/// This bounded protocol is separate from exact runtime dimension algebra.
#[derive(Clone, Copy, Debug)]
pub struct CoordinateDescriptor {
    exponents: [i8; 7],
    semantics: SemanticTag,
    scale: f64,
    offset: Option<f64>,
}

/// A coordinate record could not be written or verified.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoordinateWireError {
    /// The supplied buffer has an incorrect length.
    Length,
    /// The record magic is invalid.
    Magic,
    /// The record version is unsupported.
    Version,
    /// The record differs from the expected typed coordinate.
    Mismatch,
}

impl CoordinateDescriptor {
    /// Reflect a named or composed linear unit without allocating.
    #[must_use]
    pub const fn linear<D: WireDimension, U: Unit<D>>() -> Self {
        Self {
            exponents: D::EXPONENTS,
            semantics: D::SEMANTICS,
            scale: U::SCALE,
            offset: None,
        }
    }

    /// Reflect an affine point coordinate without allocating.
    #[must_use]
    pub const fn affine<D: WireDimension, U: AffineUnit<D>>() -> Self {
        Self {
            exponents: D::EXPONENTS,
            semantics: D::SEMANTICS,
            scale: U::SCALE,
            offset: Some(U::OFFSET),
        }
    }

    /// SI exponents in canonical axis order.
    #[must_use]
    pub const fn exponents(self) -> [i8; 7] {
        self.exponents
    }

    /// Stable semantic marker.
    #[must_use]
    pub const fn semantics(self) -> SemanticTag {
        self.semantics
    }

    /// Multiplier to canonical SI, also used for coordinate differences.
    #[must_use]
    pub const fn scale(self) -> f64 {
        self.scale
    }

    /// Point offset, never applied to differences or standard deviations.
    #[must_use]
    pub const fn offset(self) -> Option<f64> {
        self.offset
    }

    /// Exact byte length of this versioned coordinate record.
    #[must_use]
    pub const fn wire_len(self) -> usize {
        HEADER + self.semantics.name().len()
    }

    fn header(self) -> [u8; HEADER] {
        let mut header = [0; HEADER];
        header[..8].copy_from_slice(MAGIC);
        header[8] = VERSION;
        for (slot, exponent) in header[9..16].iter_mut().zip(self.exponents) {
            *slot = exponent.to_le_bytes()[0];
        }
        header[16] = u8::from(self.offset.is_some());
        header[17..25].copy_from_slice(&self.scale.to_le_bytes());
        header[25..33].copy_from_slice(&self.offset.unwrap_or(0.0).to_le_bytes());
        header
    }

    /// Encode the canonical record into caller-owned storage.
    ///
    /// # Errors
    /// Returns a length error without modifying an incorrectly sized buffer.
    pub fn encode(self, destination: &mut [u8]) -> Result<(), CoordinateWireError> {
        if destination.len() != self.wire_len() {
            return Err(CoordinateWireError::Length);
        }
        let (header, name) = destination.split_at_mut(HEADER);
        header.copy_from_slice(&self.header());
        name.copy_from_slice(self.semantics.name().as_bytes());
        Ok(())
    }

    /// Verify a record against this statically derived provider coordinate.
    ///
    /// This is typed verification, not an untrusted metadata-to-unit constructor.
    /// A successful check certifies the exact expected scale, offset, semantic
    /// name and dimensions. Callers must supply the expected coordinate.
    ///
    /// # Errors
    /// Rejects malformed lengths, magic, unsupported versions and any mismatch.
    pub fn verify_wire(self, record: &[u8]) -> Result<(), CoordinateWireError> {
        if record.len() < HEADER {
            return Err(CoordinateWireError::Length);
        }
        if &record[..8] != MAGIC {
            return Err(CoordinateWireError::Magic);
        }
        if record[8] != VERSION {
            return Err(CoordinateWireError::Version);
        }
        if record.len() != self.wire_len() {
            return Err(CoordinateWireError::Length);
        }
        let (header, name) = record.split_at(HEADER);
        if header != self.header() || name != self.semantics.name().as_bytes() {
            return Err(CoordinateWireError::Mismatch);
        }
        Ok(())
    }
}
