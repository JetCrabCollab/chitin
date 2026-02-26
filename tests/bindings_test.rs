use chitin::{JetCrabEngine, EngineConfig};
use std::path::PathBuf;

#[tokio::test]
async fn test_host_bindings_log() {
    // 1. Setup Config to use our test WAT file
    let wat_path = PathBuf::from("tests/fixtures/log_test.wat");
    let config = EngineConfig::builder()
        .wasm_binary(wat_path)
        .without_prelude() // No polyfills for this raw test
        .build();

    // 2. Initialize Engine
    let mut engine = JetCrabEngine::with_config(config);
    engine.init().expect("Failed to init engine");

    // 3. "Evaluate" (Runs the WASM's `eval` export)
    // The input string doesn't matter for this specific WAT, it just logs fixed string.
    let result = engine.evaluate("console.log('ignored')").await;

    // 4. Verification
    // Since we can't easily capture stdout in this simple test without a custom writer,
    // we primarily check that it DID NOT PANIC and returned Ok.
    assert!(result.is_ok(), "Engine evaluation failed: {:?}", result.err());
    
    // In a real test we might pipe stdout, but for now seeing it pass means 
    // imports were resolved and function was called.
}
