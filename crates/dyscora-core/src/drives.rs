use serde::Serialize;
use std::ffi::OsStr;
use std::iter::once;
use std::os::windows::ffi::OsStrExt;
use windows_sys::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives};

const DRIVE_REMOVABLE: u32 = 2;
const DRIVE_FIXED: u32 = 3;
const DRIVE_REMOTE: u32 = 4;
const DRIVE_CDROM: u32 = 5;
const DRIVE_RAMDISK: u32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DriveKind {
    Fixed,
    Removable,
    Network,
    Optical,
    Ram,
    Unknown,
}

#[derive(Debug, Clone, Serialize)]
pub struct DriveInfo {
    pub letter: String,
    pub root: String,
    pub kind: DriveKind,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub used_bytes: u64,
}

fn kind_from_raw(raw: u32) -> DriveKind {
    match raw {
        DRIVE_FIXED => DriveKind::Fixed,
        DRIVE_REMOVABLE => DriveKind::Removable,
        DRIVE_REMOTE => DriveKind::Network,
        DRIVE_CDROM => DriveKind::Optical,
        DRIVE_RAMDISK => DriveKind::Ram,
        _ => DriveKind::Unknown,
    }
}

pub fn list_drives() -> Vec<DriveInfo> {
    let mask = unsafe { GetLogicalDrives() };
    (0..26u32)
        .filter(|index| mask & (1 << index) != 0)
        .filter_map(|index| {
            let letter = char::from(b'A' + index as u8);
            let root = format!("{letter}:\\");
            let wide: Vec<u16> = OsStr::new(&root).encode_wide().chain(once(0)).collect();
            let kind = kind_from_raw(unsafe { GetDriveTypeW(wide.as_ptr()) });

            let mut available: u64 = 0;
            let mut total: u64 = 0;
            let mut free: u64 = 0;
            let ok = unsafe {
                GetDiskFreeSpaceExW(
                    wide.as_ptr(),
                    &mut available,
                    &mut total,
                    &mut free,
                )
            };
            if ok == 0 {
                return None;
            }

            Some(DriveInfo {
                letter: letter.to_string(),
                root,
                kind,
                total_bytes: total,
                free_bytes: available,
                used_bytes: total.saturating_sub(available),
            })
        })
        .collect()
}
