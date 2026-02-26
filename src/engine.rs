//! # JetCrab Engine (WASM Edition)
//!
//! Wrapper around wasmtime to run a JavaScript engine (QuickJS/Spidermonkey) compiled to WASM.
//! This enables "Plan C": No link.exe required, sandboxed execution, and high compatibility.

use wasmtime::{Engine, Linker, Module, Store, Config};
use std::collections::HashMap;
use tracing::{debug, info, error};
use std::path::PathBuf;

/// JetCrab Engine - Wraps wasmtime runtime
pub struct JetCrabEngine {
    engine: Engine,
    store: Store<EngineState>,
    linker: Linker<EngineState>,
    module: Option<Module>,
    config: EngineConfig,
    prelude_done: bool,
    execution_count: u64,
}

/// State stored within the WASM store
pub(crate) struct EngineState {
    pub wasi_ctx: wasmtime_wasi::WasiCtx,
    pub globals: HashMap<String, String>,
    pub fetch_results: std::sync::Mutex<HashMap<i32, Vec<u8>>>,
    pub next_fetch_id: std::sync::atomic::AtomicI32,
}

const RESULT_OFFSET: u32 = 0x10000;
const RESULT_MAX_LEN: u32 = 32768;

/// Configuration for the JetCrab Engine
#[derive(Debug, Clone)]
pub struct EngineConfig {
    pub strict_mode: bool,
    pub max_execution_time: Option<u64>,
    pub memory_limit: Option<usize>,
    pub enable_console: bool,
    pub enable_math: bool,
    pub enable_json: bool,
    pub enable_fetch: bool,
    pub wasm_binary_path: Option<PathBuf>, // Path to quickjs.wasm
    pub prelude_script: Option<String>, // Polyfills for ES2025
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            strict_mode: false,
            max_execution_time: None,
            memory_limit: None,
            enable_console: true,
            enable_math: true,
            enable_json: true,
            enable_fetch: true,
            wasm_binary_path: None,
            prelude_script: Some(include_str!("prelude.js").to_string()), // Default prelude
        }
    }
}

impl EngineConfig {
    /// Create a new builder for EngineConfig
    pub fn builder() -> EngineConfigBuilder {
        EngineConfigBuilder::default()
    }
}

#[derive(Default)]
pub struct EngineConfigBuilder {
    config: EngineConfig,
}

impl EngineConfigBuilder {
    pub fn strict_mode(mut self, enable: bool) -> Self {
        self.config.strict_mode = enable;
        self
    }

    pub fn max_execution_time(mut self, time: u64) -> Self {
        self.config.max_execution_time = Some(time);
        self
    }

    pub fn memory_limit(mut self, limit: usize) -> Self {
        self.config.memory_limit = Some(limit);
        self
    }

    pub fn wasm_binary(mut self, path: PathBuf) -> Self {
        self.config.wasm_binary_path = Some(path);
        self
    }

    pub fn without_prelude(mut self) -> Self {
        self.config.prelude_script = None;
        self
    }

    pub fn build(self) -> EngineConfig {
        self.config
    }
}

impl JetCrabEngine {
    /// Create a new JetCrab Engine instance
    pub fn new() -> Self {
        Self::with_config(EngineConfig::default())
    }

    /// Create a new JetCrab Engine with custom configuration
    pub fn with_config(config: EngineConfig) -> Self {
        let mut wasm_config = Config::new();
        wasm_config.async_support(true); // Enable async for futures
        
        let engine = Engine::new(&wasm_config).expect("Failed to create wasmtime engine");
        let wasi = wasmtime_wasi::WasiCtxBuilder::new()
            .inherit_stdio()
            .build();
            
        let state = EngineState {
            wasi_ctx: wasi,
            globals: HashMap::new(),
            fetch_results: std::sync::Mutex::new(HashMap::new()),
            next_fetch_id: std::sync::atomic::AtomicI32::new(0),
        };
        
        let mut store = Store::new(&engine, state);
        let mut linker = Linker::new(&engine);
        
        // Link WASI
        wasmtime_wasi::add_to_linker(&mut linker, |s: &mut EngineState| &mut s.wasi_ctx)
            .expect("Failed to link WASI");

        // Link Host Bindings (Clean Code: Modularized)
        // See src/bindings/mod.rs for implementation
        crate::bindings::console::register(&mut linker).expect("Failed to register console bindings");
        crate::bindings::fs::register(&mut linker).expect("Failed to register fs bindings");
        crate::bindings::process::register(&mut linker).expect("Failed to register process bindings");
        crate::bindings::net::register(&mut linker).expect("Failed to register net bindings");

        Self {
            engine,
            store,
            linker,
            module: None,
            config,
            prelude_done: false,
            execution_count: 0,
        }
    }

    /// Initialize the engine (load WASM module)
    pub fn init(&mut self) -> Result<(), String> {
        let wasm_path = self.config.wasm_binary_path.clone()
            .unwrap_or_else(|| PathBuf::from("quickjs.wasm"));

        info!("Initializing JetCrab Engine (WASM Mode)...");
        info!("Loading WASM binary from: {:?}", wasm_path);

        if !wasm_path.exists() {
             // For Plan C mock/prototype: If file doesn't exist, we warn but don't fail hard yet 
             // so we can test the structure.
             error!("WASM binary not found! Execution will fail.");
             return Ok(());
        }

        let module = Module::from_file(&self.engine, wasm_path)
            .map_err(|e| format!("Failed to load WASM module: {}", e))?;
            
        self.module = Some(module);
        
        // Execute Prelude (Polyfills)
        if let Some(prelude) = &self.config.prelude_script {
             debug!("Prelude script is configured. It will be run on first evaluate.");
             info!("[JetCrab] Prelude configured (ES2025 Polyfills).");
        }

        Ok(())
    }

    /// Evaluate JavaScript code
    /// 
    /// In WASM mode, this involves writing the code to the WASM memory or passing it to a function
    /// exported by the QuickJS WASM module (e.g. `eval(str)`).
    pub async fn evaluate(&mut self, source: &str) -> Result<String, String> {
        debug!("Evaluating JavaScript code via WASM: {}", source);

        if let Some(ref prelude) = self.config.prelude_script {
            if !self.prelude_done {
                let p = prelude.clone();
                self.prelude_done = true;
                let _ = self.evaluate(&p).await;
            }
        }

        if self.module.is_none() {
            // Fallback / Placeholder behavior
            info!("Value from Placeholder Engine: Code received '{}'", source);
            self.execution_count = self.execution_count.saturating_add(1);
            return Ok(format!("(WASM Engine Placeholder) Evaluated: {}", source.chars().take(20).collect::<String>()));
        }

        let module = self.module.as_ref().unwrap();
        let mut instance = self.linker.instantiate_async(&mut self.store, module)
            .await
            .map_err(|e| format!("Failed to instantiate WASM: {}", e))?;

        let memory = instance.get_memory(&mut self.store, "memory")
            .ok_or_else(|| "WASM module has no 'memory' export".to_string())?;

        let source_bytes = source.as_bytes();
        if source_bytes.len() > RESULT_OFFSET as usize {
            return Err("Source code too long".to_string());
        }
        memory.write(&mut self.store, 0, source_bytes)
            .map_err(|e| format!("Failed to write source to WASM memory: {}", e))?;

        let eval_func = instance.get_typed_func::<(i32, i32), i32>(&mut self.store, "eval");
        match eval_func {
            Ok(func) => {
                let _ = func.call_async(&mut self.store, (0, source_bytes.len() as i32)).await
                    .map_err(|e| format!("Failed to call eval: {}", e))?;
            }
            Err(_) => {
                info!("No 'eval' export with (i32,i32)->i32. Module instantiated only.");
                self.execution_count = self.execution_count.saturating_add(1);
                return Ok("Executed in WASM".to_string());
            }
        }

        let mut result = String::from("Executed in WASM");
        if let Ok(get_result_func) = instance.get_typed_func::<(i32, i32), i32>(&mut self.store, "get_result") {
            let len = get_result_func.call_async(&mut self.store, (RESULT_OFFSET as i32, RESULT_MAX_LEN as i32)).await
                .map_err(|e| format!("Failed to call get_result: {}", e))?;
            if len > 0 && (len as u32) <= RESULT_MAX_LEN {
                let mut buf = vec![0u8; len as usize];
                memory.read(&mut self.store, RESULT_OFFSET as u64, &mut buf)
                    .map_err(|e| format!("Failed to read result from WASM memory: {}", e))?;
                if let Ok(s) = String::from_utf8(buf) {
                    result = s;
                }
            }
        }

        self.execution_count = self.execution_count.saturating_add(1);
        Ok(result)
    }

    /// Set a global variable (placeholder)
    pub fn set_global(&mut self, name: &str, value: &str) -> Result<(), String> {
        self.store.data_mut().globals.insert(name.to_string(), value.to_string());
        Ok(())
    }

    /// Get a global variable
    pub fn get_global(&mut self, name: &str) -> Option<String> {
        self.store.data().globals.get(name).cloned()
    }

    /// Engine statistics
    pub fn get_stats(&self) -> EngineStats {
        EngineStats {
            globals_count: self.store.data().globals.len(),
            memory_usage: 0,
            execution_count: self.execution_count,
        }
    }

    /// Evaluate and return result as string (alias for evaluate, for sync callers that block)
    pub async fn evaluate_to_string(&mut self, source: &str) -> Result<String, String> {
        self.evaluate(source).await
    }
}


/// Engine statistics (Stub for WASM)
#[derive(Debug, Clone)]
pub struct EngineStats {
    pub globals_count: usize,
    pub memory_usage: usize,
    pub execution_count: usize,
}
