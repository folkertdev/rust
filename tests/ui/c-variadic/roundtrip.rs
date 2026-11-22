//@ run-pass
#![feature(
    const_c_variadic,
    c_variadic_va_arg_safe,
    c_variadic_int128,
    const_destruct,
    const_raw_ptr_comparison,
    complex_numbers,
    f128,
    x87_f80
)]
#![allow(unused_features)] // c_variadic_int128 is only used on 64-bit targets, x87_f80 on x86.

use std::ffi::*;
use std::num::Complex;

#[cfg(target_arch = "x86")]
use std::arch::x86::x87_f80;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::x87_f80;

// In rustc we implement `va_arg` for the callee reading from a VaList, but still rely on LLVM
// for exactly how to pass c-variadic arguments and for constructing the VaList. Here we test
// that the rustc implementation works with what LLVM gives us.
//
// FIXME: add a roundtrip test for c_longdouble and the types it aliases (ibm f128).

#[allow(improper_ctypes_definitions)]
const unsafe extern "C" fn variadic<T: VaArgSafe>(mut ap: ...) -> (T, T) {
    let x = ap.next_arg::<T>();
    // Intersperse a small type to test alignment logic. A `u32` (i.e. `c_uint`) is the smallest
    // type that implements `VaArgSafe` (except on some 16-bit targets): smaller types would
    // automatically be promoted.
    assert!(ap.next_arg::<u32>() == 0xAAAA_AAAA);
    let y = ap.next_arg::<T>();

    (x, y)
}

macro_rules! roundtrip {
    ($ty:ty, $a:expr, $b:expr) => {
        const {
            let a: $ty = $a;
            let b: $ty = $b;
            let (x, y) = variadic::<$ty>(a, 0xAAAA_AAAAu32, b);
            assert!(a == x);
            assert!(b == y);
        }

        let a: $ty = $a;
        let b: $ty = $b;
        assert_eq!(variadic::<$ty>(a, 0xAAAA_AAAAu32, b), (a, b))
    };
}

macro_rules! roundtrip_ptr {
    ($ty:ty, $a:expr, $b:expr) => {
        const {
            let a: $ty = $a;
            let b: $ty = $b;
            let (x, y) = variadic::<$ty>(a, 0xAAAA_AAAAu32, b);
            assert!(a.guaranteed_eq(x).unwrap());
            assert!(b.guaranteed_eq(y).unwrap());
        }

        let a: $ty = $a;
        let b: $ty = $b;
        assert_eq!(variadic::<$ty>(a, 0xAAAA_AAAAu32, b), (a, b))
    };
}

// `Complex` does not implement `PartialEq` in const contexts, so compare the components.
macro_rules! roundtrip_complex {
    ($ty:ty, $a:expr, $b:expr) => {
        const {
            let a: Complex<$ty> = $a;
            let b: Complex<$ty> = $b;
            let (x, y) = variadic::<Complex<$ty>>(a, 0xAAAA_AAAAu32, b);
            assert!(a.re == x.re && a.im == x.im);
            assert!(b.re == y.re && b.im == y.im);
        }

        let a: Complex<$ty> = $a;
        let b: Complex<$ty> = $b;
        let (x, y) = variadic::<Complex<$ty>>(a, 0xAAAA_AAAAu32, b);
        assert!(a.re == x.re && a.im == x.im);
        assert!(b.re == y.re && b.im == y.im);
    };
}

// `x87_f80` does not implement `PartialEq`, so compare the bytes.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
const fn x87_f80_eq(x: x87_f80, bytes: [u8; 10]) -> bool {
    let x = x.to_ne_bytes();
    let mut i = 0;
    while i < 10 {
        if x[i] != bytes[i] {
            return false;
        }
        i += 1;
    }
    true
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
macro_rules! roundtrip_x87_f80 {
    ($a:expr, $b:expr) => {
        const {
            let (a, b): ([u8; 10], [u8; 10]) = ($a, $b);
            let (fa, fb) = (x87_f80::from_ne_bytes(a), x87_f80::from_ne_bytes(b));
            let (x, y) = variadic::<x87_f80>(fa, 0xAAAA_AAAAu32, fb);
            assert!(x87_f80_eq(x, a) && x87_f80_eq(y, b));

            let (ca, cb) = (Complex::new(fa, fb), Complex::new(fb, fa));
            let (x, y) = variadic::<Complex<x87_f80>>(ca, 0xAAAA_AAAAu32, cb);
            assert!(x87_f80_eq(x.re, a) && x87_f80_eq(x.im, b));
            assert!(x87_f80_eq(y.re, b) && x87_f80_eq(y.im, a));
        }

        let (a, b): ([u8; 10], [u8; 10]) = ($a, $b);
        let (fa, fb) = (x87_f80::from_ne_bytes(a), x87_f80::from_ne_bytes(b));
        let (x, y) = variadic::<x87_f80>(fa, 0xAAAA_AAAAu32, fb);
        assert!(x87_f80_eq(x, a) && x87_f80_eq(y, b));

        let (ca, cb) = (Complex::new(fa, fb), Complex::new(fb, fa));
        let (x, y) = variadic::<Complex<x87_f80>>(ca, 0xAAAA_AAAAu32, cb);
        assert!(x87_f80_eq(x.re, a) && x87_f80_eq(x.im, b));
        assert!(x87_f80_eq(y.re, b) && x87_f80_eq(y.im, a));
    };
}

fn main() {
    unsafe {
        roundtrip!(i32, -1, -2);
        roundtrip!(i64, -1, -2);
        roundtrip!(isize, -1, -2);
        roundtrip!(c_int, -1, -2);
        roundtrip!(c_long, -1, -2);
        roundtrip!(c_longlong, -1, -2);

        roundtrip!(u32, 1, 2);
        roundtrip!(u64, 1, 2);
        roundtrip!(usize, 1, 2);
        roundtrip!(c_uint, 1, 2);
        roundtrip!(c_ulong, 1, 2);
        roundtrip!(c_ulonglong, 1, 2);

        roundtrip!(f64, 3.14, 6.28);
        roundtrip!(c_double, 3.14, 6.28);

        roundtrip_complex!(f32, Complex::new(1.5, -2.5), Complex::new(f32::MIN, f32::MAX));
        roundtrip_complex!(f64, Complex::new(1.5, -2.5), Complex::new(f64::MIN, f64::MAX));

        static mut A: u32 = 1u32;
        static mut B: u32 = 2u32;
        roundtrip_ptr!(*const u32, &raw const A, &raw const B);
        roundtrip_ptr!(*mut u32, &raw mut A, &raw mut B);

        // The 128-bit integers only implement VaArgSafe on some targets, a subset of those that
        // define `__int128`. We test some of those targets here.
        cfg_select! {
            any(
                target_arch = "aarch64",
                target_arch = "amdgpu",
                target_arch = "arm64ec",
                target_arch = "bpf",
                target_arch = "loongarch64",
                target_arch = "mips64",
                target_arch = "mips64r6",
                target_arch = "nvptx64",
                target_arch = "powerpc64",
                target_arch = "riscv64",
                target_arch = "s390x",
                target_arch = "sparc64",
                target_arch = "wasm32",
                target_arch = "wasm64",
                target_arch = "x86_64",
            ) => {
                #[cfg(not(any(
                    target_arch = "wasm32",
                    target_abi = "x32",
                    target_pointer_width = "64",
                )))]
                compile_error!("unexpected target architecture for 128-bit c-variadic");

                roundtrip!(i128, -1, -2);
                roundtrip!(u128, 1, 2);
            }
            _ => { /* unsupported */ }
        }

        cfg_select! {
            any(
                all(
                    any(target_arch = "x86_64", target_arch = "x86"),
                    not(target_vendor = "apple"),
                    not(target_env = "msvc")
                ),
                all(target_arch = "powerpc64", target_feature = "vsx"),
                all(
                    not(windows),
                    not(target_vendor = "apple"),
                    any(
                        target_arch = "aarch64",
                        target_arch = "loongarch32",
                        target_arch = "loongarch64",
                        target_arch = "mips64",
                        target_arch = "mips64r6",
                        target_arch = "riscv64",
                        target_arch = "s390x",
                        target_arch = "sparc",
                        target_arch = "sparc64",
                        target_arch = "wasm32",
                        target_arch = "wasm64",
                    ),
                ),
            ) => {
                roundtrip!(f128, -1.0, f128::MAX);
                roundtrip_complex!(f128, Complex::new(1.5, -2.5), Complex::new(f128::MIN, f128::MAX));
            }
            _ => { /* unsupported */ }
        }

        // 1.5 and -f80::MAX.
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        roundtrip_x87_f80!(
            [0, 0, 0, 0, 0, 0, 0, 0xc0, 0xff, 0x3f],
            [0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe, 0xff]
        );
    }
}
