// swift_core — Rust static library consumed by the Swift C++ loader.
//
// Scope (current build):
//   * PsyNet MITM proxy
//   * Item spawner (upk/*)
//   * Prepatched UPK sync, hosted on this project's own GitHub Releases
//     (`ThisGameIsDead/swift`).
//
// Everything is exposed to the C++ menu through the C-ABI block at the bottom
// of this file. The compat module provides the framework types the pre-FFI
// code still references (AppHandle, async_runtime, Emitter, …).

#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_return)]
#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// Locate the CookedPCConsole directory that holds `Engine.upk`/`Core.upk`.
/// Exposed at the crate root so integrity/prepatched can call it directly.
pub(crate) fn detect_install_cooked_dir(p: &Path) -> Result<PathBuf, String> {
    if let Ok(cooked) = upk::palette::resolve_cooked_dir(p) {
        return Ok(cooked);
    }
    let base = if p.is_file() { p.parent().unwrap_or(p) } else { p };
    let mut dir = Some(base);
    for _ in 0..5 {
        let Some(d) = dir else { break };
        for cand in [d.to_path_buf(), d.join("CookedPCConsole"), d.join("TAGame").join("CookedPCConsole")] {
            if cand.join("Engine.upk").is_file() || cand.join("Core.upk").is_file() {
                return Ok(cand);
            }
        }
        dir = d.parent();
    }
    Err(format!("no Rocket League install at {}", p.display()))
}

pub mod compat;

pub mod applog;
pub mod avatar;
pub mod bitpatch;
pub mod features;
pub mod game_file_access;
pub mod integrity;
pub mod loadout_wire;
pub mod network_dump;
pub mod prepatched;
pub mod presets;
pub mod proxy;
pub mod psynet;
pub mod savedata;
pub mod udp_proxy;
pub mod upk;
pub mod winprobe;

use std::ffi::{c_char, CStr, CString};
use std::sync::atomic::{AtomicBool, Ordering};

// ---------------------------------------------------------------------------
// FFI helpers
// ---------------------------------------------------------------------------

fn from_cstr<'a>(p: *const c_char) -> Option<&'a str> {
    if p.is_null() { return None; }
    unsafe { CStr::from_ptr(p) }.to_str().ok()
}

fn to_cstring_leak(s: String) -> *mut c_char {
    CString::new(s).map(|c| c.into_raw()).unwrap_or(std::ptr::null_mut())
}

/// Free a string previously returned by `swift_core_*` functions that document
/// `*mut c_char` ownership transfer. Safe to call on a null pointer.
#[no_mangle]
pub extern "C" fn swift_core_free_string(ptr: *mut c_char) {
    if ptr.is_null() { return; }
    unsafe { drop(CString::from_raw(ptr)); }
}

static INIT_DONE: AtomicBool = AtomicBool::new(false);

/// One-time initialiser. The C++ menu calls this before anything else and
/// supplies the directories the ported code expects (AppData root for
/// swaps.json / spoof config, log directory for applog).
///
/// All arguments are UTF-8 C strings. Null is allowed and falls back to the
/// platform default (`%LOCALAPPDATA%/Swift` on Windows).
#[no_mangle]
pub extern "C" fn swift_core_init(
    app_data_dir: *const c_char,
    logs_dir: *const c_char,
) -> i32 {
    if INIT_DONE.swap(true, Ordering::SeqCst) { return 0; }

    if let Some(p) = from_cstr(app_data_dir) {
        compat::set_app_data_dir(PathBuf::from(p));
    }
    if let Some(p) = from_cstr(logs_dir) {
        compat::set_logs_dir(PathBuf::from(p));
    }
    let _ = std::fs::create_dir_all(compat::app_data_dir());
    let _ = std::fs::create_dir_all(compat::logs_dir());
    0
}

// ---------------------------------------------------------------------------
// Proxy control
// ---------------------------------------------------------------------------

/// Start the PsyNet MITM proxy. Non-blocking: the proxy runs on the shared
/// tokio runtime owned by `compat::async_runtime`. Returns 0 on success,
/// non-zero and writes the error message into `*err_out` otherwise (ownership
/// of the string transfers to the caller; free via `swift_core_free_string`).
#[no_mangle]
pub extern "C" fn swift_core_proxy_start(err_out: *mut *mut c_char) -> i32 {
    let res = compat::async_runtime::block_on(proxy::start_native_proxy());
    match res {
        Ok(()) => 0,
        Err(e) => {
            if !err_out.is_null() {
                unsafe { *err_out = to_cstring_leak(e); }
            }
            1
        }
    }
}

/// Stop the proxy. `revert_hosts != 0` restores the HOSTS file entries.
#[no_mangle]
pub extern "C" fn swift_core_proxy_stop(revert_hosts: i32) {
    proxy::stop_native_proxy(revert_hosts != 0);
}

#[no_mangle]
pub extern "C" fn swift_core_proxy_is_running() -> i32 {
    if proxy::is_proxy_running() { 1 } else { 0 }
}

/// Returns the broker port the proxy is currently bound to, or 0 when the
/// proxy is not running.
#[no_mangle]
pub extern "C" fn swift_core_proxy_broker_port() -> u16 {
    proxy::broker_port().unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Spawner
// ---------------------------------------------------------------------------

/// Spawn `product_id` into the active save data, optionally equipping it in
/// `slot_index` over `base_product_id`. `paint_id` is the numeric paint id
/// from items.json; pass 0 when the attribute should be left blank. The save
/// file is located automatically (`locate_latest_save`), backed up next to
/// itself in `Swift Backups/` and rewritten in place.
///
/// On success writes the SpawnRecord as JSON into `*record_json_out`
/// (ownership transfers; free with `swift_core_free_string`) and returns 0.
#[no_mangle]
pub extern "C" fn swift_core_spawn_item(
    product_id: i32,
    paint_id: i32,
    slot_index: i32,
    base_product_id: i32,
    record_json_out: *mut *mut c_char,
    err_out: *mut *mut c_char,
) -> i32 {
    let save_path = match savedata::ensure_or_create_savedata() {
        Ok(p) => p,
        Err(e) => {
            if !err_out.is_null() {
                unsafe { *err_out = to_cstring_leak(e); }
            }
            return 1;
        }
    };
    let slot = if slot_index < 0 { None } else { Some(slot_index as usize) };
    let base = if base_product_id <= 0 { None } else { Some(base_product_id) };

    match savedata::spawn_item_native_ext(&save_path, product_id, paint_id, slot, base) {
        Ok(record) => {
            if !record_json_out.is_null() {
                let json = serde_json::to_string(&record).unwrap_or_else(|_| "{}".into());
                unsafe { *record_json_out = to_cstring_leak(json); }
            }
            0
        }
        Err(e) => {
            if !err_out.is_null() {
                unsafe { *err_out = to_cstring_leak(e); }
            }
            1
        }
    }
}

/// Remove a previously spawned item (undo).
#[no_mangle]
pub extern "C" fn swift_core_remove_spawn(
    product_id: i32,
    err_out: *mut *mut c_char,
) -> i32 {
    let save_path = match savedata::locate_latest_save() {
        Ok(p) => p,
        Err(e) => {
            if !err_out.is_null() {
                unsafe { *err_out = to_cstring_leak(e); }
            }
            return 1;
        }
    };
    match savedata::remove_spawn_native(&save_path, product_id) {
        Ok(_) => 0,
        Err(e) => {
            if !err_out.is_null() {
                unsafe { *err_out = to_cstring_leak(e); }
            }
            1
        }
    }
}

/// Dump the current inventory the proxy has learned, as JSON. The proxy must
/// be running and the player must have logged into PsyNet at least once.
/// Returns null when nothing is known yet.
#[no_mangle]
pub extern "C" fn swift_core_inventory_json() -> *mut c_char {
    let events = proxy::get_network_events();
    let json = serde_json::to_string(&events).unwrap_or_else(|_| "[]".into());
    to_cstring_leak(json)
}

// ---------------------------------------------------------------------------
// Prepatched UPK sync (GitHub Releases)
// ---------------------------------------------------------------------------

/// Sync TAGame.upk / ProjectX.upk from the Swift GitHub Releases. The caller
/// supplies the Rocket League game directory (the one containing
/// `TAGame/CookedPCConsole`). Returns 0 on success.
#[no_mangle]
pub extern "C" fn swift_core_prepatched_sync(
    game_dir: *const c_char,
    force: i32,
    err_out: *mut *mut c_char,
) -> i32 {
    let dir = match from_cstr(game_dir) {
        Some(s) => PathBuf::from(s),
        None => return 2,
    };
    let fut = async move {
        if force != 0 {
            integrity::force_sync_prepatched_upks(None, &dir).await
        } else {
            integrity::sync_prepatched_upks(None, &dir).await
        }
    };
    match compat::async_runtime::block_on(fut) {
        Ok(_) => 0,
        Err(e) => {
            if !err_out.is_null() {
                unsafe { *err_out = to_cstring_leak(e); }
            }
            1
        }
    }
}

// ---------------------------------------------------------------------------
// Logger tail
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn swift_core_log_event(msg: *const c_char) {
    if let Some(s) = from_cstr(msg) {
        applog::event(s);
    }
}
