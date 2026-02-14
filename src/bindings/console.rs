use wasmtime::{Linker, Caller};
use crate::engine::EngineState;
use tracing::{info, error};

pub fn register(linker: &mut Linker<EngineState>) -> anyhow::Result<()> {
    // _host_log(ptr, len) -> void
    linker.func_wrap("env", "_host_log", |mut caller: Caller<'_, EngineState>, ptr: i32, len: i32| {
        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => {
                error!("_host_log: Failed to find memory export");
                return;
            }
        };

        let data = match mem.data(&caller).get(ptr as usize..(ptr + len) as usize) {
            Some(data) => data,
            None => {
                error!("_host_log: Invalid memory access");
                return;
            }
        };

        let msg = String::from_utf8_lossy(data);
        println!("[WASM LOG] {}", msg);
    })?;
    
    Ok(())
}
