//! WASM initialization benchmark using wasmtime
//!
//! This benchmark measures:
//! 1. Wasmtime module instantiation time (WASM runtime overhead)
//! 2. Full execution time including WASI setup

#![cfg(unix)]

use criterion::{Criterion, criterion_group, criterion_main};
use std::time::Duration;
use wasmtime::{Engine, Instance, Module, Store};

/// Path to the brush WASM binary
const BRUSH_WASM_PATH: &str =
    "/Users/zklapow/dev/src/brush/target/wasm32-wasip1/release/brush.wasm";
const BRUSH_WIZER_PATH: &str = "/Users/zklapow/dev/src/brush/target/wizer/brush-wizer.wasm";

/// Benchmark configuration
const WARMUP_TIME: Duration = Duration::from_secs(3);
const MEASUREMENT_TIME: Duration = Duration::from_secs(10);

/// Load and instantiate a WASM module, measuring the time
fn instantiate_module(engine: &Engine, path: &str) -> (Module, Duration) {
    let start = std::time::Instant::now();
    let module = Module::from_file(engine, path).expect("Failed to load WASM module");
    let elapsed = start.elapsed();
    (module, elapsed)
}

/// Benchmark: Just module instantiation (wasmtime overhead)
fn bench_module_instantiation(c: &mut Criterion) {
    let engine = Engine::default();

    c.bench_function("wasmtime_module_load_regular", |b| {
        b.iter(|| {
            let (_, duration) = instantiate_module(&engine, BRUSH_WASM_PATH);
            duration
        });
    });

    c.bench_function("wasmtime_module_load_wizer", |b| {
        b.iter(|| {
            let (_, duration) = instantiate_module(&engine, BRUSH_WIZER_PATH);
            duration
        });
    });
}

/// Benchmark: Full instantiation + WASI setup + execution
fn bench_full_execution(c: &mut Criterion) {
    let engine = Engine::default();

    // Pre-load modules to separate loading from execution
    let module_regular = Module::from_file(&engine, BRUSH_WASM_PATH).unwrap();
    let module_wizer = Module::from_file(&engine, BRUSH_WIZER_PATH).unwrap();

    c.bench_function("full_execution_regular", |b| {
        b.iter(|| {
            let wasi = wasmtime_wasi::WasiCtxBuilder::new()
                .inherit_stdio()
                .args(&["brush", "-c", "true"])
                .build();
            let mut store = Store::new(&engine, wasi);
            let instance =
                Instance::new(&mut store, &module_regular, &[]).expect("Failed to instantiate");

            // Find and call the main function
            let main = instance
                .get_typed_func::<(), i32>(&mut store, "main")
                .expect("Failed to get main function");
            let _ = main.call(&mut store, ());
        });
    });

    c.bench_function("full_execution_wizer", |b| {
        b.iter(|| {
            let wasi = wasmtime_wasi::WasiCtxBuilder::new()
                .inherit_stdio()
                .args(&["brush", "-c", "true"])
                .build();
            let mut store = Store::new(&engine, wasi);
            let instance =
                Instance::new(&mut store, &module_wizer, &[]).expect("Failed to instantiate");

            let main = instance
                .get_typed_func::<(), i32>(&mut store, "main")
                .expect("Failed to get main function");
            let _ = main.call(&mut store, ());
        });
    });
}

criterion_group! {
    name = wasm_init_benches;
    config = Criterion::default()
        .warm_up_time(WARMUP_TIME)
        .measurement_time(MEASUREMENT_TIME);
    targets = bench_module_instantiation, bench_full_execution
}

criterion_main!(wasm_init_benches);
