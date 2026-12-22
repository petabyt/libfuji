use std::ffi::{c_char, c_int, c_long, c_uint, CStr};
use libpict_sys::{PtpObjectInfo, PtpRuntime};

#[no_mangle]
pub extern "C" fn app_send_cam_name(_r: *mut PtpRuntime, name: *const c_char) {
    if name.is_null() {
        return;
    }
    let name = unsafe { CStr::from_ptr(name) };
    eprintln!("libfuji: camera name '{}'", name.to_string_lossy());
}

#[no_mangle]
pub extern "C" fn app_update_storage_info(_r: *mut PtpRuntime) {}

#[no_mangle]
pub extern "C" fn app_report_download_speed(
    _r: *mut PtpRuntime,
    _time: c_long,
    _size: usize,
) {
}

#[no_mangle]
pub extern "C" fn app_check_thread_cancel(_r: *mut PtpRuntime) -> c_int {
    0
}

#[no_mangle]
pub extern "C" fn plat_update_object_info(
    _r: *mut PtpRuntime,
    _handle: c_int,
    _oi: *const PtpObjectInfo,
) -> c_int {
    0
}

#[no_mangle]
pub extern "C" fn app_ptp_download_file(
    _r: *mut PtpRuntime,
    _oi: *mut PtpObjectInfo,
    _object_id: c_int,
    _max_chunk_size: c_uint,
    _index: c_int,
) -> c_int {
    0
}

#[no_mangle]
pub extern "C" fn app_queue_file_for_download(
    _r: *mut PtpRuntime,
    _object_id: c_int,
) -> c_int {
    -1
}

#[no_mangle]
pub extern "C" fn fuji_discovery_check_cancel(_r: *mut PtpRuntime) -> c_int {
    0
}
