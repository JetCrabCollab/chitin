use wasmtime::{Linker, Caller};
use crate::engine::EngineState;
use tracing::{info, error};

pub fn register(linker: &mut Linker<EngineState>) -> anyhow::Result<()> {
    linker.func_wrap("env", "_host_fetch", |mut caller: Caller<'_, EngineState>, url_ptr: i32, url_len: i32, _opt_ptr: i32, _opt_len: i32| -> i32 {
        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return -1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);

        let url_bytes = match mem_slice.get(url_ptr as usize..(url_ptr as usize).saturating_add(url_len as usize)) {
            Some(b) => b,
            None => return -1,
        };
        let url = String::from_utf8_lossy(url_bytes).to_string();

        let body = match reqwest::blocking::get(&url) {
            Ok(resp) => match resp.bytes() {
                Ok(b) => b.to_vec(),
                Err(e) => {
                    error!("[WASM NET] Fetch body error {}: {}", url, e);
                    return -1;
                }
            },
            Err(e) => {
                error!("[WASM NET] Fetch failed {}: {}", url, e);
                return -1;
            }
        };

        let id = caller.data().next_fetch_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if let Ok(mut map) = caller.data().fetch_results.lock() {
            map.insert(id, body);
        }
        info!("[WASM NET] Fetch {} -> id {}", url, id);
        id
    })?;

    linker.func_wrap("env", "_host_fetch_result", |mut caller: Caller<'_, EngineState>, id: i32, buf_ptr: i32, buf_cap: i32| -> i32 {
        let body = {
            let map = match caller.data().fetch_results.lock() {
                Ok(guard) => guard,
                Err(_) => return -1,
            };
            map.get(&id).cloned()
        };
        let body = match body {
            Some(b) => b,
            None => return -1,
        };

        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return -1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);
        let cap = buf_cap as usize;
        let len = body.len().min(cap);
        let dst = match mem_slice.get_mut(buf_ptr as usize..(buf_ptr as usize).saturating_add(len)) {
            Some(d) => d,
            None => return -1,
        };
        dst.copy_from_slice(&body[..len]);
        len as i32
    })?;

    Ok(())
}
