// SPDX-License-Identifier: MPL-2.0
// Copyright ijl (2024-2025)
// Width dispatcher: routes escaping to the u8x32/u8x64 wide kernels
// (generic32/generic64) by string length alone. Length is used as a
// cheap proxy for hit density. No density probe and no machine gate:
// a runtime VLEN probe would not predict the wide-kernel payoff.

use crate::serialize::writer::str::{
    format_escaped_str_impl_generic_128 as simd16,
    format_escaped_str_impl_generic_32 as simd32,
    format_escaped_str_impl_generic_64 as simd64,
};

/// Long-string threshold: >= this length goes to x64.
const WIDE64_MIN_LEN: usize = 4096;
/// Mid-string threshold: >= 48B (3 x16 blocks) goes to x32; shorter
/// strings go straight to x16.
const WIDE32_MIN_LEN: usize = 48;

#[inline(always)]
pub(crate) unsafe fn format_escaped_str_dispatch(
    odst: *mut u8,
    value_ptr: *const u8,
    value_len: usize,
) -> usize {
    unsafe {
        if value_len >= WIDE64_MIN_LEN {
            simd64(odst, value_ptr, value_len)
        } else if value_len >= WIDE32_MIN_LEN {
            simd32(odst, value_ptr, value_len)
        } else {
            simd16(odst, value_ptr, value_len)
        }
    }
}
