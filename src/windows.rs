// Copyright (C) 2026 Martin Brozkeff Malec
// Licensed under the EUPL, Version 1.2.

use std::ffi::{c_char, c_void, OsString};
use std::fs::File;
use std::os::windows::{ffi::OsStringExt, io::AsRawHandle};
use std::path::PathBuf;

const CP_ACP: u32 = 0;
const FILE_TYPE_DISK: u32 = 1;
const MAX_PATH_UNITS: usize = 32_767;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetFileType(file: *mut c_void) -> u32;
    fn MultiByteToWideChar(
        code_page: u32,
        flags: u32,
        input: *const c_char,
        input_len: i32,
        output: *mut u16,
        output_len: i32,
    ) -> i32;
}

pub(super) fn is_disk_file(file: &File) -> bool {
    // SAFETY: File owns a live Windows handle for the duration of this call.
    unsafe { GetFileType(file.as_raw_handle()) == FILE_TYPE_DISK }
}

pub(super) fn path_from_ansi(bytes: &[u8]) -> Option<PathBuf> {
    let length = i32::try_from(bytes.len()).ok()?;
    // SAFETY: The input is readable for length bytes. A null output with a
    // zero length requests the UTF-16 size without writing anything.
    let needed = unsafe {
        MultiByteToWideChar(
            CP_ACP,
            0,
            bytes.as_ptr().cast(),
            length,
            std::ptr::null_mut(),
            0,
        )
    };
    if needed <= 0 || needed as usize > MAX_PATH_UNITS {
        return None;
    }
    let mut wide = vec![0; needed as usize];
    // SAFETY: The independent output buffer has exactly needed UTF-16 units.
    let written = unsafe {
        MultiByteToWideChar(
            CP_ACP,
            0,
            bytes.as_ptr().cast(),
            length,
            wide.as_mut_ptr(),
            needed,
        )
    };
    (written == needed).then(|| OsString::from_wide(&wide).into())
}

/// The pointer must be null or refer to a readable NUL-terminated UTF-16 path.
pub(super) unsafe fn path_from_wide(path: *const u16) -> Option<PathBuf> {
    if path.is_null() {
        return None;
    }
    for length in 0..MAX_PATH_UNITS {
        // SAFETY: Each step reads one unit from the caller's string and
        // stops at the terminator before accessing any subsequent unit.
        if unsafe { *path.add(length) } == 0 {
            // SAFETY: The loop has read all units before the terminator.
            let units = unsafe { std::slice::from_raw_parts(path, length) };
            return Some(OsString::from_wide(units).into());
        }
    }
    None
}
