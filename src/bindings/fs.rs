use wasmtime::{Caller, Linker};
use crate::engine::EngineState;
use tracing::{error, info};

pub fn register(linker: &mut Linker<EngineState>) -> anyhow::Result<()> {
    linker.func_wrap(
        "env",
        "_host_fs_read",
        |mut caller: Caller<'_, EngineState>, path_ptr: i32, path_len: i32, buf_ptr: i32, buf_cap: i32| -> i32 {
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
        },
    )?;

    linker.func_wrap(
        "env",
        "_host_fs_write",
        |mut caller: Caller<'_, EngineState>, path_ptr: i32, path_len: i32, data_ptr: i32, data_len: i32| -> i32 {
        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return -1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);
        let path_bytes = mem_slice.get(path_ptr as usize..(path_ptr as usize).saturating_add(path_len as usize)).unwrap_or(&[]);
        let data_bytes = mem_slice.get(data_ptr as usize..(data_ptr as usize).saturating_add(data_len as usize)).unwrap_or(&[]);
        let path_str = String::from_utf8_lossy(path_bytes).to_string();
        match std::fs::write(&path_str, data_bytes) {
            Ok(_) => {
                info!("[WASM FS] Write {} bytes to: {}", data_bytes.len(), path_str);
                0
            }
            Err(e) => {
                error!("[WASM FS] Write failed for {}: {}", path_str, e);
                -1
            }
        }
        },
    )?;

    linker.func_wrap(
        "env",
        "_host_fs_exists",
        |mut caller: Caller<'_, EngineState>, path_ptr: i32, path_len: i32| -> i32 {
        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return -1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);
        let path_bytes = mem_slice.get(path_ptr as usize..(path_ptr as usize).saturating_add(path_len as usize)).unwrap_or(&[]);
        let path_str = String::from_utf8_lossy(path_bytes).to_string();
        if std::path::Path::new(&path_str).exists() {
            1
        } else {
            0
        }
        },
    )?;

    linker.func_wrap(
        "env",
        "_host_fs_mkdir",
        |mut caller: Caller<'_, EngineState>, path_ptr: i32, path_len: i32| -> i32 {
        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return -1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);
        let path_bytes = mem_slice.get(path_ptr as usize..(path_ptr as usize).saturating_add(path_len as usize)).unwrap_or(&[]);
        let path_str = String::from_utf8_lossy(path_bytes).to_string();
        match std::fs::create_dir_all(&path_str) {
            Ok(_) => 0,
            Err(e) => {
                error!("[WASM FS] Mkdir failed for {}: {}", path_str, e);
                -1
            }
        }
        },
    )?;

    linker.func_wrap(
        "env",
        "_host_fs_readdir",
        |mut caller: Caller<'_, EngineState>, path_ptr: i32, path_len: i32, buf_ptr: i32, buf_cap: i32| -> i32 {
        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return -1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);
        let path_bytes = mem_slice.get(path_ptr as usize..(path_ptr as usize).saturating_add(path_len as usize)).unwrap_or(&[]);
        let path_str = String::from_utf8_lossy(path_bytes).to_string();
        let entries: Vec<String> = match std::fs::read_dir(&path_str) {
            Ok(read_dir) => read_dir
                .filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().to_str().map(String::from))
                .collect(),
            Err(e) => {
                error!("[WASM FS] Readdir failed for {}: {}", path_str, e);
                return -1;
            }
        };
        let out = entries.join("\n");
        let bytes = out.as_bytes();
        let len = bytes.len().min(buf_cap as usize);
        if let Some(dst) = mem_slice.get_mut(buf_ptr as usize..(buf_ptr as usize).saturating_add(len)) {
            dst.copy_from_slice(&bytes[..len]);
        }
        bytes.len() as i32
        },
    )?;

    linker.func_wrap(
        "env",
        "_host_fs_unlink",
        |mut caller: Caller<'_, EngineState>, path_ptr: i32, path_len: i32| -> i32 {
        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return -1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);
        let path_bytes = mem_slice.get(path_ptr as usize..(path_ptr as usize).saturating_add(path_len as usize)).unwrap_or(&[]);
        let path_str = String::from_utf8_lossy(path_bytes).to_string();
        match std::fs::remove_file(&path_str) {
            Ok(_) => 0,
            Err(e) => {
                error!("[WASM FS] Unlink failed for {}: {}", path_str, e);
                -1
            }
        }
        },
    )?;

    linker.func_wrap(
        "env",
        "_host_fs_rmdir",
        |mut caller: Caller<'_, EngineState>, path_ptr: i32, path_len: i32| -> i32 {
        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return -1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);
        let path_bytes = mem_slice.get(path_ptr as usize..(path_ptr as usize).saturating_add(path_len as usize)).unwrap_or(&[]);
        let path_str = String::from_utf8_lossy(path_bytes).to_string();
        match std::fs::remove_dir(&path_str) {
            Ok(_) => 0,
            Err(e) => {
                error!("[WASM FS] Rmdir failed for {}: {}", path_str, e);
                -1
            }
        }
        },
    )?;

    linker.func_wrap(
        "env",
        "_host_fs_canonicalize",
        |mut caller: Caller<'_, EngineState>, path_ptr: i32, path_len: i32, buf_ptr: i32, buf_cap: i32| -> i32 {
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
        },
    )?;

    Ok(())
}
