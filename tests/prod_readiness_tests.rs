//! Production Readiness Tests - Chitin
//!
//! Validates that the Chitin engine meets production readiness criteria.
//! Run with: cargo test --test prod_readiness_tests

use chitin::{JetCrabEngine, EngineConfig};
use std::path::PathBuf;

#[tokio::test]
async fn prod_engine_creates_with_default_config() {
    let _engine = JetCrabEngine::new();
}

#[tokio::test]
async fn prod_engine_config_builder_works() {
    let config = EngineConfig::builder()
        .strict_mode(true)
        .max_execution_time(5000)
        .build();
    let _engine = JetCrabEngine::with_config(config);
}

#[tokio::test]
async fn prod_engine_init_succeeds_with_stub() {
    let wat_path = PathBuf::from("tests/fixtures/log_test.wat");
    let config = EngineConfig::builder()
        .wasm_binary(wat_path)
        .without_prelude()
        .build();
    let mut engine = JetCrabEngine::with_config(config);
    let init_result = engine.init();
    assert!(init_result.is_ok(), "Engine init must succeed: {:?}", init_result.err());
}

#[tokio::test]
async fn prod_engine_evaluate_returns_ok_with_stub() {
    let wat_path = PathBuf::from("tests/fixtures/log_test.wat");
    let config = EngineConfig::builder()
        .wasm_binary(wat_path)
        .without_prelude()
        .build();
    let mut engine = JetCrabEngine::with_config(config);
    engine.init().expect("init");
    let result = engine.evaluate("1 + 1").await;
    assert!(result.is_ok(), "Evaluate must not panic: {:?}", result.err());
}

#[tokio::test]
async fn prod_engine_supports_quickjs_stub() {
    let wat_path = PathBuf::from("tests/fixtures/quickjs_stub.wat");
    if !wat_path.exists() {
        return;
    }
    let config = EngineConfig::builder()
        .wasm_binary(wat_path)
        .without_prelude()
        .build();
    let mut engine = JetCrabEngine::with_config(config);
    let init = engine.init();
    assert!(init.is_ok(), "QuickJS stub init: {:?}", init.err());
    if init.is_ok() {
        let eval = engine.evaluate("42").await;
        assert!(eval.is_ok(), "QuickJS stub eval: {:?}", eval.err());
    }
}

#[tokio::test]
async fn prod_engine_handles_multiple_evaluations() {
    let wat_path = PathBuf::from("tests/fixtures/log_test.wat");
    let config = EngineConfig::builder()
        .wasm_binary(wat_path)
        .without_prelude()
        .build();
    let mut engine = JetCrabEngine::with_config(config);
    engine.init().expect("init");
    for i in 0..10 {
        let result = engine.evaluate(&format!("{}", i)).await;
        assert!(result.is_ok(), "Eval {} must not panic", i);
    }
}

#[test]
fn prod_engine_config_default_values() {
    let config = EngineConfig::default();
    assert!(config.enable_console);
    assert!(config.enable_json);
}
