use wasmtime::{Linker, Caller};
use crate::engine::EngineState;
use tracing::{info, error};

pub fn register(linker: &mut Linker<EngineState>) -> anyhow::Result<()> {
    linker.func_wrap("env", "_host_fs_read", |mut caller: Caller<'_, EngineState>, path_ptr: i32, path_len: i32, buf_ptr: i32, buf_cap: i32| -> i32 {
        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return -1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);

        let path_bytes = match mem_slice.get(path_ptr as usize..(path_ptr as usize).saturating_add(path_len as usize)) {
            Some(b) => b,
            None => return -1,
        };
        let path_str = String::from_utf8_lossy(path_bytes).to_string();

        let content = match std::fs::read(&path_str) {
            Ok(c) => c,
            Err(e) => {
                error!("[WASM FS] Read failed for {}: {}", path_str, e);
                return -1;
            }
        };

        let cap = buf_cap as usize;
        let len = content.len().min(cap);
        let dst = match mem_slice.get_mut(buf_ptr as usize..(buf_ptr as usize).saturating_add(len)) {
            Some(d) => d,
            None => return -1,
        };
        dst.copy_from_slice(&content[..len]);
        info!("[WASM FS] Read {} bytes from: {}", len, path_str);
        len as i32
    })?;

    linker.func_wrap("env", "_host_fs_canonicalize", |mut caller: Caller<'_, EngineState>, path_ptr: i32, path_len: i32, buf_ptr: i32, buf_cap: i32| -> i32 {
        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return -1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);

        let path_bytes = match mem_slice.get(path_ptr as usize..(path_ptr as usize).saturating_add(path_len as usize)) {
            Some(b) => b,
            None => return -1,
        };
        let path_str = String::from_utf8_lossy(path_bytes).to_string();

        let canonical = match std::fs::canonicalize(&path_str) {
            Ok(p) => p,
            Err(e) => {
                error!("[WASM FS] Canonicalize failed for {}: {}", path_str, e);
                return -1;
            }
        };
        let path_utf8 = canonical.to_string_lossy().as_bytes();
        let cap = buf_cap as usize;
        let len = path_utf8.len().min(cap);
        let dst = match mem_slice.get_mut(buf_ptr as usize..(buf_ptr as usize).saturating_add(len)) {
            Some(d) => d,
            None => return -1,
        };
        dst.copy_from_slice(&path_utf8[..len]);
        info!("[WASM FS] Canonicalize: {} -> {} bytes", path_str, len);
        len as i32
    })?;

    Ok(())
}
