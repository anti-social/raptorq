//! GF(256) arithmetic on byte slices, in the field RaptorQ uses (RFC 6330 section 5.7),
//! with the same SIMD kernels the codec runs on.
//!
//! RaptorQ encoding is linear over this field, so a caller that knows the coefficients
//! of a repair symbol (for instance by encoding unit vectors once) can compute it from
//! the source symbols with these alone.

use crate::octet::Octet;
use crate::octets;

/// `dst[i] ^= src[i]`: addition in GF(256).
///
/// Panics if the slices differ in length.
pub fn add_assign(dst: &mut [u8], src: &[u8]) {
    assert_eq!(dst.len(), src.len());
    octets::add_assign(dst, src);
}

/// `dst[i] ^= src[i] * scalar` in GF(256). A scalar of zero leaves `dst` unchanged and one
/// is a plain [`add_assign`].
///
/// Panics if the slices differ in length.
pub fn mul_add_assign(dst: &mut [u8], src: &[u8], scalar: u8) {
    assert_eq!(dst.len(), src.len());
    match scalar {
        0 => {}
        1 => octets::add_assign(dst, src),
        _ => octets::fused_addassign_mul_scalar(dst, src, &Octet::new(scalar)),
    }
}

/// `dst[i] = dst[i] * scalar` in GF(256).
pub fn mul_assign(dst: &mut [u8], scalar: u8) {
    match scalar {
        0 => dst.fill(0),
        1 => {}
        _ => octets::mulassign_scalar(dst, &Octet::new(scalar)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mul(a: u8, b: u8) -> u8 {
        (&Octet::new(a) * &Octet::new(b)).byte()
    }

    #[test]
    fn matches_octet_math() {
        let src: Vec<u8> = (0..100u32).map(|i| (i * 37 + 11) as u8).collect();
        let base: Vec<u8> = (0..100u32).map(|i| (i * 53 + 7) as u8).collect();
        for scalar in 0..=255u8 {
            let mut dst = base.clone();
            mul_add_assign(&mut dst, &src, scalar);
            for i in 0..src.len() {
                assert_eq!(dst[i], base[i] ^ mul(src[i], scalar), "scalar {scalar}, byte {i}");
            }
            let mut dst = base.clone();
            mul_assign(&mut dst, scalar);
            for i in 0..src.len() {
                assert_eq!(dst[i], mul(base[i], scalar), "scalar {scalar}, byte {i}");
            }
        }
        let mut dst = base.clone();
        add_assign(&mut dst, &src);
        for i in 0..src.len() {
            assert_eq!(dst[i], base[i] ^ src[i]);
        }
    }
}
