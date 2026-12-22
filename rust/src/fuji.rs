use std::ffi::{c_char, c_int, c_uint, c_void};
use libpict_sys::{PtpArray, PtpObjectInfo, PtpRuntime};

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct FujiInitPacket {
    pub length: u32,
    pub r#type: u32,
    pub version: u32,
    pub guid1: u32,
    pub guid2: u32,
    pub guid3: u32,
    pub guid4: u32,
    pub device_name: [c_char; 54],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtpFujiInitResp {
    pub length: u32,
    pub r#type: u32,
    pub unk: u32,
    pub x1: u32,
    pub x2: u32,
    pub x3: u32,
    pub x4: u32,
    pub cam_name: [c_char; 54],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PtpFujiEventsEntry {
    pub code: u16,
    pub value: u32,
}

#[repr(C, packed)]
pub struct PtpFujiEvents {
    pub length: u16,
    pub events: [PtpFujiEventsEntry; 0],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PtpFujiObjectInfo {
    pub storage_id: u32,
    pub obj_format: u16,
    pub protection: u16,
    pub fuji_max_partial_size: u32,
    pub fuji_unknown2: u8,
    pub compressed_size: u32,
    pub fuji_unknown3: u16,
    pub fuji_unknown4: u16,
    pub fuji_unknown5: u8,
    pub img_width: u32,
    pub img_height: u32,
    pub img_bit_depth: u32,
    pub parent_obj: u32,
    pub assoc_type: u16,
    pub assoc_desc: u32,
    pub sequence_num: u32,
    pub filename: [c_char; 64],
    pub date_created: [c_char; 32],
    pub settings: [c_char; 32],
    pub meta: [c_char; 32],
}

#[repr(C, packed)]
pub struct FujiD228 {
    pub length: u8,
    pub data: [u16; 0],
}


#[repr(C)]
pub struct PropDescValue {
    pub val_name: *const c_char,
    pub raw_val: u32,
}

#[repr(C)]
pub struct FujiPropDesc {
    pub code: c_int,
    pub n_items: c_uint,
    pub items: [PropDescValue; 0],
}

#[repr(C)]
pub struct FujiPropDescList {
    pub length: c_uint,
    pub items: *mut *mut FujiPropDesc,
}

#[repr(C)]
pub struct FujiCard {
    pub id: c_int,
    pub name: [c_char; 64],
    pub n_available_objects: c_uint,
    pub object_handle_list: *mut u32,
    pub sort_by_oldest_first: bool,
}

#[repr(C)]
pub struct DiscoverInfo {
    pub transport: c_int,
    pub camera_ip: [c_char; 64],
    pub camera_name: [c_char; 64],
    pub camera_model: [c_char; 64],
    pub client_name: [c_char; 64],
    pub camera_port: c_int,
    pub vendor_id: c_int,
    pub product_id: c_int,
}

#[repr(C)]
pub struct PtpUserPriv {
    pub r#mod: *mut c_void,
    pub ip_address: [c_char; 64],
    pub transport: c_int,

    pub camera_state: c_int,
    pub selected_imgs_mode: c_int,
    pub get_object_version: c_int,
    pub remote_image_view_version: c_int,
    pub remote_image_view_ex_version: c_int,
    pub image_get_version: c_int,
    pub remote_version: c_int,
    pub iso: u32,
    pub fnumber: u32,
    pub shutterspeed: u32,
    pub filmsilm: u32,
    pub prop_desc_list: FujiPropDescList,
    pub card_id: c_int,
    pub cards: [FujiCard; 2],

    pub opened_liveview_sockets: bool,
    pub num_objects: c_int,
    pub open_capture_trans_id: c_int,
    pub allow_autosave_thumbnails: bool,
    pub compress_images_for_smartphone: bool,
    pub current_downloading_oi: PtpObjectInfo,
    pub n_items_downloaded: c_int,
}

//pub type FujiprivT = PtpUserPriv;

pub type GetAdditionalBytesFn = unsafe extern "C" fn(arg: *mut c_void, buffer: *mut u8, old_len: c_uint, last_len: c_uint) -> *mut u8;

#[repr(C)]
pub struct ExifParser {
    pub buf: *mut u8,
    pub length: c_uint,
    pub exif_start: c_uint,
    pub arg: *mut c_void,
    pub get_more: Option<GetAdditionalBytesFn>,
    pub subifd: c_int,
    pub thumb_of: c_uint,
    pub thumb_size: c_uint,
}

pub type FujiDownloadCallback = Option<unsafe extern "C" fn(arg: *mut c_void, buf: *mut c_void, len: c_uint, offset: c_uint, total_size: c_uint) -> c_int>;
pub type FujiDownloadInfoCallback = Option<unsafe extern "C" fn(arg: *mut c_void, oi: *mut PtpObjectInfo) -> c_int>;

extern "C" {
    pub fn fuji_get_card(r: *mut PtpRuntime) -> *mut FujiCard;
    pub fn fuji_to_oh(r: *mut PtpRuntime, index_in_view: c_int) -> c_int;
    pub fn fuji_from_oh(r: *mut PtpRuntime, oh: c_int) -> c_int;
    pub fn fuji_get(r: *mut PtpRuntime) -> *mut PtpUserPriv;
    pub fn fuji_get_thumb(r: *mut PtpRuntime, handle: c_int, offset: *mut c_uint, length: *mut c_uint) -> c_int;
    pub fn ptp_report_error(r: *mut PtpRuntime, reason: *const c_char, code: c_int);
    pub fn fuji_discover_thread(r: *mut PtpRuntime, info: *mut DiscoverInfo, client_name: *const c_char) -> c_int;
    pub fn fuji_discovery_check_cancel(r: *mut PtpRuntime) -> c_int;
    pub fn fuji_ptp_new(options: c_int) -> *mut PtpRuntime;
    pub fn fuji_reset_ptp(r: *mut PtpRuntime) -> c_int;
    pub fn fuji_setup(r: *mut PtpRuntime, client_name: *const c_char) -> c_int;
    pub fn ptpip_fuji_connect_handshake(r: *mut PtpRuntime, device_name: *const c_char, resp: *mut PtpFujiInitResp) -> c_int;
    pub fn fuji_config_liveview(r: *mut PtpRuntime) -> c_int;
    pub fn fuji_end_liveview(r: *mut PtpRuntime) -> c_int;
    pub fn fuji_config_image_gallery(r: *mut PtpRuntime) -> c_int;
    pub fn fuji_get_events(r: *mut PtpRuntime) -> c_int;
    pub fn ptpip_connect_video(r: *mut PtpRuntime, addr: *const c_char, port: c_int) -> c_int;
    pub fn ptp_fuji_read_liveview_frame(r: *mut PtpRuntime, size: *mut c_uint) -> c_int;
    pub fn fujiusb_try_connect(r: *mut PtpRuntime, num: c_int) -> c_int;
    pub fn fujiusb_setup(r: *mut PtpRuntime) -> c_int;
    pub fn fujitether_setup(r: *mut PtpRuntime, client_name: *const c_char) -> c_int;
    pub fn fuji_register_device_info(r: *mut PtpRuntime, list: *mut FujiPropDescList) -> c_int;
    pub fn ptp_fuji_parse_init_struct(r: *mut PtpRuntime, resp: *mut PtpFujiInitResp) -> c_int;
    pub fn fuji_download_file(r: *mut PtpRuntime, handle: c_int, handle_add: FujiDownloadCallback, arg: *mut c_void) -> c_int;
    pub fn fuji_download_file_ex(r: *mut PtpRuntime, handle: c_int, info: FujiDownloadInfoCallback, handle_add: FujiDownloadCallback, arg: *mut c_void) -> c_int;
    pub fn ptp_fuji_get_object_handles(r: *mut PtpRuntime, a: *mut *mut PtpArray) -> c_int;
    pub fn fuji_send_object_info_ex(r: *mut PtpRuntime, storage_id: c_int, handle: c_int, oi: *mut PtpObjectInfo) -> c_int;
    pub fn fuji_send_object_ex(r: *mut PtpRuntime, data: *const c_void, length: usize) -> c_int;
    pub fn fuji_switch_card(r: *mut PtpRuntime, id: c_int) -> c_int;
    pub fn fuji_process_raf(r: *mut PtpRuntime, input_raf_path: *const c_char, output_path: *const c_char, profile_xml_path: *const c_char) -> c_int;
    pub fn fuji_test_suite(r: *mut PtpRuntime) -> c_int;
    pub fn fuji_test_setup(r: *mut PtpRuntime) -> c_int;
    pub fn fuji_test_filesystem(r: *mut PtpRuntime) -> c_int;
    pub fn exif_start_raw(c: *mut ExifParser, buf: *mut u8, length: c_uint, get_more: Option<GetAdditionalBytesFn>, arg: *mut c_void) -> c_int;
}

#[allow(dead_code)]
unsafe extern "C" {
    pub fn app_print(r: *mut PtpRuntime, fmt: *mut c_char, ...);
    pub fn plat_dbg(fmt: *mut c_char, ...);
}

const _: () = assert!(std::mem::size_of::<FujiInitPacket>() == 82);
const _: () = assert!(std::mem::size_of::<PtpFujiInitResp>() == 84);
const _: () = assert!(std::mem::size_of::<PtpFujiEventsEntry>() == 6);
const _: () = assert!(std::mem::size_of::<PtpFujiObjectInfo>() == 208);
const _: () = assert!(std::mem::offset_of!(PtpFujiObjectInfo, compressed_size) == 13);
const _: () = assert!(std::mem::offset_of!(PtpFujiObjectInfo, filename) == 48);
const _: () = assert!(std::mem::size_of::<FujiD228>() == 1);
const _: () = assert!(std::mem::size_of::<FujiPropDesc>() == 8);
const _: () = assert!(std::mem::size_of::<FujiPropDescList>() == 16);
const _: () = assert!(std::mem::size_of::<PropDescValue>() == 16);
const _: () = assert!(std::mem::size_of::<DiscoverInfo>() == 272);
const _: () = assert!(std::mem::size_of::<ExifParser>() == 48);
const _: () = assert!(std::mem::size_of::<PtpObjectInfo>() == 248);

#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<FujiCard>() == 88);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::offset_of!(FujiCard, object_handle_list) == 72);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<PtpUserPriv>() == 592);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::offset_of!(PtpUserPriv, cards) == 144);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::offset_of!(PtpUserPriv, current_downloading_oi) == 336);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::offset_of!(PtpUserPriv, n_items_downloaded) == 584);
