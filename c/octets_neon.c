// GF(256) kernels for 32-bit ARM NEON.
//
// Rust's 32-bit ARM NEON intrinsics (core::arch::arm) are still unstable, so
// the Rust NEON paths in src/octets.rs run on aarch64 only. These are the same
// kernels written against arm_neon.h, compiled by build.rs for target_arch =
// "arm" and called through FFI, which works on stable Rust.
//
// Multiplication uses the split-table method of src/octets.rs (Plank et al.,
// "Screaming Fast Galois Field Arithmetic Using Intel SIMD Instructions"):
// x * c = LOW[c][x & 0x0F] ^ HI[c][x >> 4]. The 16-entry lookup is vqtbl1q_u8
// on aarch64; ARMv7 has no 128-bit table lookup, so it is two vtbl2_u8, one for
// each 64-bit half of the vector.

#include <arm_neon.h>
#include <stddef.h>
#include <stdint.h>

// RAPTORQ_NEON_BASELINE is defined by build.rs when the Rust target has NEON
// in its baseline features, so no run-time check is needed. Otherwise NEON is
// probed with getauxval, where the C library provides it (older uClibc does
// not; NEON is then left unused).
#if !defined(RAPTORQ_NEON_BASELINE) && defined(__linux__) && defined(__has_include)
#if __has_include(<sys/auxv.h>)
#include <sys/auxv.h>
#define RAPTORQ_HAVE_GETAUXVAL 1
#endif
#endif

// HWCAP_NEON from the kernel's arch/arm/include/uapi/asm/hwcap.h. Not taken
// from <asm/hwcap.h>, which musl does not provide.
#define RAPTORQ_HWCAP_NEON (1UL << 12)

int raptorq_neon_available(void) {
#if defined(RAPTORQ_NEON_BASELINE)
    return 1;
#elif defined(RAPTORQ_HAVE_GETAUXVAL)
    return (getauxval(AT_HWCAP) & RAPTORQ_HWCAP_NEON) != 0;
#else
    return 0;
#endif
}

static inline uint8x16_t gf256_mul_vec(uint8x16_t x, uint8x8x2_t low, uint8x8x2_t hi,
                                       uint8x16_t mask) {
    uint8x16_t lo_idx = vandq_u8(x, mask);
    uint8x16_t hi_idx = vshrq_n_u8(x, 4);
    uint8x16_t lo_res = vcombine_u8(vtbl2_u8(low, vget_low_u8(lo_idx)),
                                    vtbl2_u8(low, vget_high_u8(lo_idx)));
    uint8x16_t hi_res = vcombine_u8(vtbl2_u8(hi, vget_low_u8(hi_idx)),
                                    vtbl2_u8(hi, vget_high_u8(hi_idx)));
    return veorq_u8(lo_res, hi_res);
}

static inline uint8_t gf256_mul_byte(uint8_t x, const uint8_t *low, const uint8_t *hi) {
    return low[x & 0x0F] ^ hi[x >> 4];
}

static inline uint8x8x2_t load_table(const uint8_t *table) {
    uint8x8x2_t t;
    t.val[0] = vld1_u8(table);
    t.val[1] = vld1_u8(table + 8);
    return t;
}

// octets[i] ^= other[i]
void raptorq_neon_add_assign(uint8_t *octets, const uint8_t *other, size_t len) {
    size_t i = 0;
    for (; i + 16 <= len; i += 16) {
        vst1q_u8(octets + i, veorq_u8(vld1q_u8(octets + i), vld1q_u8(other + i)));
    }
    for (; i < len; i++) {
        octets[i] ^= other[i];
    }
}

// octets[i] = octets[i] * c, where low and hi are the first 16 bytes of
// OCTET_MUL_LOW_BITS[c] and OCTET_MUL_HI_BITS[c].
void raptorq_neon_mulassign_scalar(uint8_t *octets, size_t len, const uint8_t *low,
                                   const uint8_t *hi) {
    const uint8x16_t mask = vdupq_n_u8(0x0F);
    const uint8x8x2_t low_t = load_table(low);
    const uint8x8x2_t hi_t = load_table(hi);
    size_t i = 0;
    for (; i + 16 <= len; i += 16) {
        vst1q_u8(octets + i, gf256_mul_vec(vld1q_u8(octets + i), low_t, hi_t, mask));
    }
    for (; i < len; i++) {
        octets[i] = gf256_mul_byte(octets[i], low, hi);
    }
}

// octets[i] ^= other[i] * c, tables as for raptorq_neon_mulassign_scalar.
void raptorq_neon_fused_addassign_mul_scalar(uint8_t *octets, const uint8_t *other,
                                             size_t len, const uint8_t *low,
                                             const uint8_t *hi) {
    const uint8x16_t mask = vdupq_n_u8(0x0F);
    const uint8x8x2_t low_t = load_table(low);
    const uint8x8x2_t hi_t = load_table(hi);
    size_t i = 0;
    for (; i + 16 <= len; i += 16) {
        uint8x16_t product = gf256_mul_vec(vld1q_u8(other + i), low_t, hi_t, mask);
        vst1q_u8(octets + i, veorq_u8(vld1q_u8(octets + i), product));
    }
    for (; i < len; i++) {
        octets[i] ^= gf256_mul_byte(other[i], low, hi);
    }
}
