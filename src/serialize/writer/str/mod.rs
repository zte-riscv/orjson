// SPDX-License-Identifier: MPL-2.0
// Copyright ijl (2024-2025)

#[macro_use]
mod escape;
#[macro_use]
mod scalar;

#[cfg(all(feature = "generic_simd", not(target_arch = "x86_64")))]
mod generic;

// Wide-vector kernels + dispatcher, riscv64 only (generic_simd).
// Other non-x86 targets keep u8x16 via generic.
#[cfg(all(feature = "generic_simd", target_arch = "riscv64"))]
mod generic32;
#[cfg(all(feature = "generic_simd", target_arch = "riscv64"))]
mod generic64;
#[cfg(all(feature = "generic_simd", target_arch = "riscv64"))]
mod generic_dispatch;

#[cfg(target_arch = "x86_64")]
mod sse2;

#[cfg(all(target_arch = "x86_64", feature = "avx512"))]
mod avx512;

#[cfg(all(not(target_arch = "x86_64"), not(feature = "generic_simd")))]
pub(crate) use scalar::format_escaped_str_scalar;

#[cfg(all(target_arch = "x86_64", feature = "avx512"))]
pub(crate) use avx512::format_escaped_str_impl_512vl;

#[allow(unused_imports)]
#[cfg(target_arch = "x86_64")]
pub(crate) use sse2::format_escaped_str_impl_sse2_128;

#[cfg(all(feature = "generic_simd", not(target_arch = "x86_64")))]
pub(crate) use generic::format_escaped_str_impl_generic_128;

#[cfg(all(feature = "generic_simd", target_arch = "riscv64"))]
pub(crate) use generic32::format_escaped_str_impl_generic_32;
#[cfg(all(feature = "generic_simd", target_arch = "riscv64"))]
pub(crate) use generic64::format_escaped_str_impl_generic_64;
#[cfg(all(feature = "generic_simd", target_arch = "riscv64"))]
pub(crate) use generic_dispatch::format_escaped_str_dispatch;
