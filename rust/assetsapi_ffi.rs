#![allow(non_camel_case_types)]

/*
  Indonesia: Modul ini hanya berisi deklarasi extern "C" dan helper Rust ringan.
  English  : This module contains only extern "C" declarations and small Rust helpers.
*/

use std::ffi::{CString, NulError};
use std::os::raw::{c_char, c_void};

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetsApiBlockMode {
    Null = 0,
    Empty = 1,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetsApiSource {
    ResourcePack = 0,
    External = 1,
}

extern "C" {
    pub fn assetsapi_add_folder_resource_pack(apk: *const c_char, pack: *const c_char, recursive: bool) -> bool;
    pub fn assetsapi_add_folder_external(apk: *const c_char, pack: *const c_char, recursive: bool) -> bool;

    pub fn assetsapi_set_folder_resource_pack(apk: *const c_char, pack: *const c_char, recursive: bool) -> bool;
    pub fn assetsapi_set_folder_external(apk: *const c_char, pack: *const c_char, recursive: bool) -> bool;

    pub fn assetsapi_add_file_resource_pack(apk: *const c_char, pack: *const c_char) -> bool;
    pub fn assetsapi_add_file_external(apk: *const c_char, pack: *const c_char) -> bool;

    pub fn assetsapi_set_file_resource_pack(apk: *const c_char, pack: *const c_char) -> bool;
    pub fn assetsapi_set_file_external(apk: *const c_char, pack: *const c_char) -> bool;

    pub fn assetsapi_add_memory_asset(apk: *const c_char, data: *const u8, len: usize) -> bool;
    pub fn assetsapi_set_memory_asset(apk: *const c_char, data: *const u8, len: usize) -> bool;

    pub fn assetsapi_add_block_asset(apk: *const c_char, recursive: bool, mode: u32) -> bool;
    pub fn assetsapi_set_block_asset(apk: *const c_char, recursive: bool, mode: u32) -> bool;

    pub fn assetsapi_remove_asset(apk: *const c_char) -> bool;
    pub fn assetsapi_clear_rules();
    pub fn assetsapi_reset_rules();
}

pub fn cstring(s: &str) -> Result<CString, NulError> {
    CString::new(s)
}

pub fn add_memory_asset(apk: &str, data: &[u8]) -> bool {
    let Ok(apk) = CString::new(apk) else {
        return false;
    };

    unsafe { assetsapi_add_memory_asset(apk.as_ptr(), data.as_ptr(), data.len()) }
}

pub fn set_memory_asset(apk: &str, data: &[u8]) -> bool {
    let Ok(apk) = CString::new(apk) else {
        return false;
    };

    unsafe { assetsapi_set_memory_asset(apk.as_ptr(), data.as_ptr(), data.len()) }
}

/*
  Indonesia: Contoh helper kecil untuk memudahkan pemanggilan dari Rust.
  English  : Small convenience helpers for Rust callers.
*/
pub fn add_file_resource_pack(apk: &str, pack: &str) -> bool {
    let Ok(apk) = CString::new(apk) else {
        return false;
    };
    let Ok(pack) = CString::new(pack) else {
        return false;
    };

    unsafe { assetsapi_add_file_resource_pack(apk.as_ptr(), pack.as_ptr()) }
}

pub fn set_block_asset(apk: &str, recursive: bool, mode: AssetsApiBlockMode) -> bool {
    let Ok(apk) = CString::new(apk) else {
        return false;
    };

    unsafe { assetsapi_set_block_asset(apk.as_ptr(), recursive, mode as u32) }
}
