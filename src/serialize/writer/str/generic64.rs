// SPDX-License-Identifier: MPL-2.0
// Copyright ijl (2024-2025)
// u8x64 wide-block kernel: 1:1 with generic.rs (u8x16), width-only
// parameterization: STRIDE 64, scratch 128, u128 mask. riscv64 only
// (mod.rs gates it out).

use core::simd::cmp::{SimdPartialEq, SimdPartialOrd};
use core::simd::u8x64;

#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
pub(crate) unsafe fn format_escaped_str_impl_generic_64(
    odst: *mut u8,
    value_ptr: *const u8,
    value_len: usize,
) -> usize {
    unsafe {
        const STRIDE: usize = 64;

        let mut dst = odst;
        let mut src = value_ptr;

        core::ptr::write(dst, b'"');
        dst = dst.add(1);

        if value_len < STRIDE {
            impl_format_scalar!(dst, src, value_len);
        } else {
            let blash = u8x64::splat(b'\\');
            let quote = u8x64::splat(b'"');
            let x20 = u8x64::splat(32);

            let last_stride_src = src.add(value_len).sub(STRIDE);
            let mut nb: usize = value_len;

            {
                while nb >= STRIDE {
                    let v = u8x64::from_slice(core::slice::from_raw_parts(src, STRIDE));
                    let mask =
                        (v.simd_eq(blash) | v.simd_eq(quote) | v.simd_lt(x20)).to_bitmask() as u128;
                    v.copy_to_slice(core::slice::from_raw_parts_mut(dst, STRIDE));

                    if mask != 0 {
                        let cn = mask.trailing_zeros() as usize;
                        nb -= cn;
                        dst = dst.add(cn);
                        src = src.add(cn);
                        nb -= 1;
                        write_escape!(*(src), dst);
                        src = src.add(1);
                    } else {
                        nb -= STRIDE;
                        dst = dst.add(STRIDE);
                        src = src.add(STRIDE);
                    }
                }
            }

            let mut scratch: [u8; 128] = [b'a'; 128];
            let mut v = u8x64::from_slice(core::slice::from_raw_parts(last_stride_src, STRIDE));
            v.copy_to_slice(core::slice::from_raw_parts_mut(
                scratch.as_mut_ptr(),
                STRIDE,
            ));

            let mut scratch_ptr = scratch.as_mut_ptr().add(STRIDE - nb);
            v = u8x64::from_slice(core::slice::from_raw_parts(scratch_ptr, STRIDE));
            let mut mask =
                (v.simd_eq(blash) | v.simd_eq(quote) | v.simd_lt(x20)).to_bitmask() as u128;

            loop {
                v.copy_to_slice(core::slice::from_raw_parts_mut(dst, STRIDE));
                if mask != 0 {
                    let cn = mask.trailing_zeros() as usize;
                    nb -= cn;
                    dst = dst.add(cn);
                    scratch_ptr = scratch_ptr.add(cn);
                    nb -= 1;
                    // Split shifts avoid the >>128 overflow when cn=127.
                    mask >>= cn;
                    mask >>= 1;
                    write_escape!(*(scratch_ptr), dst);
                    scratch_ptr = scratch_ptr.add(1);
                    v = u8x64::from_slice(core::slice::from_raw_parts(scratch_ptr, STRIDE));
                } else {
                    dst = dst.add(nb);
                    break;
                }
            }
        }

        core::ptr::write(dst, b'"');
        dst = dst.add(1);

        dst as usize - odst as usize
    }
}
