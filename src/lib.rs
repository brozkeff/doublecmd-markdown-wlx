// Copyright (C) 2026 Martin Brozkeff Malec
// Licensed under the EUPL, Version 1.2.

//! Standalone Rust WLX plugin for safe Markdown previews in Double Commander.
//!
//! Rust owns WLX validation, bounded file reading, Markdown rendering, and
//! panic containment. A narrow native shim owns platform view creation and destruction.

mod markdown;
#[cfg(windows)]
mod windows;

#[cfg(test)]
#[path = "../tests/unit/plugin.rs"]
mod tests;

use std::ffi::{c_char, c_void, CStr};
use std::fs::OpenOptions;
use std::io::Read;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

const MAX_PREVIEW_BYTES: usize = 4 * 1024 * 1024;
const DETECT_STRING: &[u8] = b"EXT=\"MD\" | EXT=\"MARKDOWN\" | EXT=\"MDOWN\"";
const LICENSE: &[u8] = b"Copyright (C) 2026 Martin Brozkeff Malec; licensed under the EUPL 1.2\0";
const VERSION: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();

unsafe extern "C" {
    fn markdown_wlx_create(
        parent_handle: *mut c_void,
        document: *const c_char,
        document_length: usize,
    ) -> *mut c_void;
    fn markdown_wlx_destroy(window_handle: *mut c_void);
}

fn guarded<T>(operation: impl FnOnce() -> T) -> Option<T> {
    catch_unwind(AssertUnwindSafe(operation)).ok()
}

fn path_from_c_string(file_to_load: *const c_char) -> Option<PathBuf> {
    if file_to_load.is_null() {
        return None;
    }

    // SAFETY: WLX supplies a valid NUL-terminated path for the duration of ListLoad.
    let bytes = unsafe { CStr::from_ptr(file_to_load) }.to_bytes();
    #[cfg(unix)]
    {
        use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
        Some(PathBuf::from(OsStr::from_bytes(bytes)))
    }
    #[cfg(windows)]
    {
        windows::path_from_ansi(bytes)
    }
}

fn source_from_bytes(mut bytes: Vec<u8>) -> Result<String, ()> {
    if bytes.len() > MAX_PREVIEW_BYTES {
        return Err(());
    }
    if bytes.starts_with(&[0xef, 0xbb, 0xbf]) {
        bytes.drain(..3);
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn read_source(path: &Path) -> Result<String, ()> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Opening a FIFO without O_NONBLOCK could hang the host GUI thread.
        options.custom_flags(libc::O_NONBLOCK);
    }
    let file = options.open(path).map_err(|_| ())?;
    #[cfg(windows)]
    if !windows::is_disk_file(&file) {
        return Err(());
    }
    if !file.metadata().map_err(|_| ())?.is_file() {
        return Err(());
    }
    let mut bytes = Vec::with_capacity(MAX_PREVIEW_BYTES + 1);
    file.take((MAX_PREVIEW_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| ())?;
    source_from_bytes(bytes)
}

fn load_plugin(
    parent: *mut c_void,
    file_path: impl FnOnce() -> Option<PathBuf>,
) -> Option<*mut c_void> {
    if parent.is_null() {
        return None;
    }
    let path = file_path()?;
    let source = read_source(&path).ok()?;
    #[cfg(unix)]
    let document = markdown::render_to_html(&source);
    #[cfg(windows)]
    let document = markdown::rtf::render_to_rtf(&source);
    i32::try_from(document.len()).ok()?;

    // SAFETY: WLX calls ListLoad on the host GUI thread with a live native
    // parent. The shim consumes the document synchronously without retaining
    // the borrowed pointer.
    Some(unsafe { markdown_wlx_create(parent, document.as_ptr().cast(), document.len()) })
}

/// Creates the read-only Markdown preview widget, or returns a null WLX handle.
#[no_mangle]
pub extern "system" fn ListLoad(
    parent: *mut c_void,
    file_to_load: *const c_char,
    _show_flags: i32,
) -> *mut c_void {
    guarded(|| load_plugin(parent, || path_from_c_string(file_to_load)))
        .flatten()
        .unwrap_or(std::ptr::null_mut())
}

/// Windows Unicode entry point for a NUL-terminated UTF-16 filename.
///
/// # Safety
/// The filename must be null or a readable NUL-terminated UTF-16 string, and
/// the parent must be null or a live HWND on the calling GUI thread.
#[cfg(windows)]
#[no_mangle]
pub unsafe extern "system" fn ListLoadW(
    parent: *mut c_void,
    file_to_load: *const u16,
    _show_flags: i32,
) -> *mut c_void {
    guarded(|| {
        // SAFETY: The WLX caller supplies the path for the duration of this call.
        load_plugin(parent, || unsafe { windows::path_from_wide(file_to_load) })
    })
    .flatten()
    .unwrap_or(std::ptr::null_mut())
}

/// Destroys the widget returned by [`ListLoad`].
///
/// # Safety
/// `list_window` must be null or a live widget returned by this plugin, and
/// this function must run on the host GUI thread exactly once for that view.
#[no_mangle]
pub unsafe extern "system" fn ListCloseWindow(list_window: *mut c_void) {
    let _ = guarded(|| {
        if !list_window.is_null() {
            // SAFETY: The WLX host passes the live handle previously returned
            // by ListLoad and closes it on the host GUI thread.
            unsafe { markdown_wlx_destroy(list_window) };
        }
    });
}

fn write_detect_string(buffer: &mut [u8]) {
    if buffer.is_empty() {
        return;
    }
    let length = DETECT_STRING.len().min(buffer.len() - 1);
    buffer[..length].copy_from_slice(&DETECT_STRING[..length]);
    buffer[length] = 0;
}

/// Writes the WLX extension detection string into the host-provided buffer.
#[no_mangle]
pub extern "system" fn ListGetDetectString(buffer: *mut c_char, max_len: i32) {
    let _ = guarded(|| {
        if buffer.is_null() || max_len <= 0 {
            return;
        }
        // SAFETY: WLX provides a writable buffer of max_len bytes.
        let output =
            unsafe { std::slice::from_raw_parts_mut(buffer.cast::<u8>(), max_len as usize) };
        write_detect_string(output);
    });
}

/// Returns the plugin copyright and license notice.
#[no_mangle]
pub extern "C" fn MarkdownWlxLicense() -> *const c_char {
    LICENSE.as_ptr().cast()
}

/// Returns the plugin semantic version.
#[no_mangle]
pub extern "C" fn MarkdownWlxVersion() -> *const c_char {
    VERSION.as_ptr().cast()
}
