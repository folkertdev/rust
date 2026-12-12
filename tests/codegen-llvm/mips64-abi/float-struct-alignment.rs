//@ add-minicore
//@ compile-flags: -Copt-level=0 --target mips64-unknown-linux-gnuabi64
//@ needs-llvm-components: mips

#![crate_type = "lib"]
#![feature(no_core)]
#![no_core]

extern crate minicore;
use minicore::*;

#[repr(C)]
pub struct CTuple<T, U> {
    a: T,
    b: U,
}

unsafe extern "C" {
    safe fn read_f32_f32() -> CTuple<f32, f32>;
    safe fn read_f32_f64() -> CTuple<f32, f64>;
    safe fn read_f64_f32() -> CTuple<f64, f32>;
    safe fn read_f64_f64() -> CTuple<f64, f64>;
}

// CHECK-LABEL: @call_f32_f32
#[unsafe(no_mangle)]
pub fn call_f32_f32() -> CTuple<f32, f32> {
    // CHECK: call void @llvm.memcpy.{{.*}}(ptr {{.*}}, ptr {{.*}}, i64 8, i1 false)
    read_f32_f32()
}

// CHECK-LABEL: @call_f32_f64
#[unsafe(no_mangle)]
pub fn call_f32_f64() -> CTuple<f32, f64> {
    // CHECK: call void @llvm.memcpy.{{.*}}(ptr {{.*}}, ptr {{.*}}, i64 16, i1 false)
    read_f32_f64()
}

// CHECK-LABEL: @call_f64_f32
#[unsafe(no_mangle)]
pub fn call_f64_f32() -> CTuple<f64, f32> {
    // CHECK: call void @llvm.memcpy.{{.*}}(ptr {{.*}}, ptr {{.*}}, i64 12, i1 false)
    read_f64_f32()
}

// CHECK-LABEL: @call_f64_f64
#[unsafe(no_mangle)]
pub fn call_f64_f64() -> CTuple<f64, f64> {
    // CHECK: call void @llvm.memcpy.{{.*}}(ptr {{.*}}, ptr {{.*}}, i64 16, i1 false)
    read_f64_f64()
}
