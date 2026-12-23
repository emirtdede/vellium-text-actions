#![windows_subsystem = "windows"]

//! Standalone self-extracting Setup bootstrapper for GitHub Releases.
//! Reads a trailing `VTASETUP` payload appended by `scripts/package-setup.ps1`,
//! inflates `Vellium Text Actions.exe`, `locales.pak`, and documentation into a
//! per-PID temporary directory, launches `Vellium Text Actions.exe --setup`,
//! waits for completion, and cleans up the temporary directory.

use std::{
    env, fs,
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    time::{SystemTime, UNIX_EPOCH},
};

const MAGIC: &[u8; 8] = b"VTASETUP";
const FOOTER_LEN: usize = 16; // u64 payload_offset (LE) + 8-byte MAGIC
const MAX_ALIGN_PAD: usize = 7;
const MAX_FILES: usize = 32;
const MAX_PAYLOAD_BYTES: u64 = 64 * 1024 * 1024;
const TARGET_EXE: &str = "Vellium Text Actions.exe";

fn is_safe_flat_filename(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains(':')
        && name != "."
        && name != ".."
        && !name.contains("..")
}

fn parse_and_extract(payload: &[u8], dest_dir: &Path) -> io::Result<()> {
    if payload.len() < 12 || &payload[0..8] != MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid setup payload header.",
        ));
    }
    let count = u32::from_le_bytes(payload[8..12].try_into().unwrap_or([0; 4])) as usize;
    if count == 0 || count > MAX_FILES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid setup payload file count.",
        ));
    }

    let mut cursor = 12_usize;
    for _ in 0..count {
        if cursor + 2 > payload.len() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Truncated filename length.",
            ));
        }
        let name_len = u16::from_le_bytes([payload[cursor], payload[cursor + 1]]) as usize;
        cursor += 2;
        if cursor + name_len + 8 > payload.len() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Truncated entry header.",
            ));
        }
        let name = std::str::from_utf8(&payload[cursor..cursor + name_len])
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid UTF-8 filename."))?;
        if !is_safe_flat_filename(name) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Unsafe filename in setup payload.",
            ));
        }
        cursor += name_len;

        let comp_len =
            u32::from_le_bytes(payload[cursor..cursor + 4].try_into().unwrap_or([0; 4])) as usize;
        let orig_len =
            u32::from_le_bytes(payload[cursor + 4..cursor + 8].try_into().unwrap_or([0; 4]))
                as usize;
        cursor += 8;

        if cursor + comp_len > payload.len() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Truncated compressed entry data.",
            ));
        }
        let compressed = &payload[cursor..cursor + comp_len];
        cursor += comp_len;

        let inflated = miniz_oxide::inflate::decompress_to_vec(compressed).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Failed to decompress setup entry.",
            )
        })?;
        if inflated.len() != orig_len {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Decompressed size mismatch.",
            ));
        }
        fs::write(dest_dir.join(name), inflated)?;
    }

    if !dest_dir.join(TARGET_EXE).is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Setup payload missing main executable.",
        ));
    }
    Ok(())
}

/// Returns the byte offset just before any trailing PE Authenticode certificate table
/// (`IMAGE_DIRECTORY_ENTRY_SECURITY`), or `total_len` when unsigned.
fn pe_content_end(file: &mut fs::File, total_len: u64) -> u64 {
    let mut dos = [0_u8; 64];
    if file.seek(SeekFrom::Start(0)).is_err() || file.read_exact(&mut dos).is_err() {
        return total_len;
    }
    if &dos[0..2] != b"MZ" {
        return total_len;
    }
    let e_lfanew = u64::from(u32::from_le_bytes([
        dos[0x3C], dos[0x3D], dos[0x3E], dos[0x3F],
    ]));
    // Need PE sig (4) + COFF header (20) + PE32+ OptionalHeader up through DataDirectory[4] (152).
    if e_lfanew.saturating_add(176) > total_len {
        return total_len;
    }
    let mut hdr = [0_u8; 176];
    if file.seek(SeekFrom::Start(e_lfanew)).is_err() || file.read_exact(&mut hdr).is_err() {
        return total_len;
    }
    if &hdr[0..4] != b"PE\0\0" {
        return total_len;
    }
    let opt_size = u16::from_le_bytes([hdr[20], hdr[21]]) as usize;
    let magic = u16::from_le_bytes([hdr[24], hdr[25]]);
    let (num_rva_rel, dd_rel) = match magic {
        0x020B => (108_usize, 112_usize), // PE32+ (x64 / ARM64)
        0x010B => (92_usize, 96_usize),   // PE32 (x86)
        _ => return total_len,
    };
    if opt_size < dd_rel + 40 {
        return total_len;
    }
    let num_rva = u32::from_le_bytes([
        hdr[24 + num_rva_rel],
        hdr[24 + num_rva_rel + 1],
        hdr[24 + num_rva_rel + 2],
        hdr[24 + num_rva_rel + 3],
    ]);
    if num_rva <= 4 {
        return total_len;
    }
    let sec_off = 24 + dd_rel + 32; // DataDirectory[4] = IMAGE_DIRECTORY_ENTRY_SECURITY
    let cert_offset = u64::from(u32::from_le_bytes([
        hdr[sec_off],
        hdr[sec_off + 1],
        hdr[sec_off + 2],
        hdr[sec_off + 3],
    ]));
    let cert_size = u64::from(u32::from_le_bytes([
        hdr[sec_off + 4],
        hdr[sec_off + 5],
        hdr[sec_off + 6],
        hdr[sec_off + 7],
    ]));
    if cert_offset >= FOOTER_LEN as u64
        && cert_size > 0
        && cert_offset < total_len
        && cert_offset.saturating_add(cert_size) <= total_len
    {
        cert_offset
    } else {
        total_len
    }
}

fn read_trailing_payload(exe_path: &Path) -> io::Result<Vec<u8>> {
    let mut file = fs::File::open(exe_path)?;
    let total_len = file.metadata()?.len();
    let effective_end = pe_content_end(&mut file, total_len);
    if effective_end < FOOTER_LEN as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Executable too small to contain setup payload.",
        ));
    }
    // Authenticode signing may insert 0..7 zero padding bytes before the certificate table
    // when the unsigned executable was not already 8-byte aligned.
    let window_len = (FOOTER_LEN + MAX_ALIGN_PAD).min(effective_end as usize);
    file.seek(SeekFrom::Start(effective_end - window_len as u64))?;
    let mut window = vec![0_u8; window_len];
    file.read_exact(&mut window)?;

    let mut found: Option<(u64, u64)> = None;
    for pad in 0..=MAX_ALIGN_PAD {
        if window.len() < FOOTER_LEN + pad {
            break;
        }
        let footer_end = window.len() - pad;
        if !window[footer_end..].iter().all(|&b| b == 0) {
            break;
        }
        let footer_start = footer_end - FOOTER_LEN;
        if &window[footer_start + 8..footer_end] == MAGIC {
            let payload_offset = u64::from_le_bytes(
                window[footer_start..footer_start + 8]
                    .try_into()
                    .unwrap_or([0; 8]),
            );
            let payload_end = effective_end - (FOOTER_LEN + pad) as u64;
            found = Some((payload_offset, payload_end));
            break;
        }
    }
    let Some((payload_offset, payload_end)) = found else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Missing VTASETUP payload footer.",
        ));
    };
    if payload_offset >= payload_end {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid payload offset.",
        ));
    }
    let payload_len = payload_end - payload_offset;
    if payload_len > MAX_PAYLOAD_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Setup payload exceeds safety limit.",
        ));
    }
    file.seek(SeekFrom::Start(payload_offset))?;
    let mut payload = vec![0_u8; payload_len as usize];
    file.read_exact(&mut payload)?;
    Ok(payload)
}

fn make_temp_dir() -> io::Result<PathBuf> {
    let pid = std::process::id();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let dir = env::temp_dir().join(format!("VelliumTextActions-Setup-{pid}-{stamp}"));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        for attempt in 0..5 {
            if fs::remove_dir_all(&self.0).is_ok() || !self.0.exists() {
                break;
            }
            if attempt < 4 {
                std::thread::sleep(std::time::Duration::from_millis(60));
            }
        }
    }
}

fn show_error_dialog(detail: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(
            hwnd: *mut core::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            utype: u32,
        ) -> i32;
    }
    const MB_OK_ICONERROR: u32 = 0x0000_0010;
    let title: Vec<u16> = "Vellium Text Actions Setup\0".encode_utf16().collect();
    let body: Vec<u16> = format!("Setup could not start.\n\n{detail}\0")
        .encode_utf16()
        .collect();
    // SAFETY: Null-terminated UTF-16 strings with null owner HWND for a standard Win32 error box.
    unsafe {
        MessageBoxW(
            core::ptr::null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            MB_OK_ICONERROR,
        );
    }
}

fn run() -> io::Result<i32> {
    let exe_path = env::current_exe()?;
    let payload = read_trailing_payload(&exe_path)?;
    let temp_dir = TempDirGuard(make_temp_dir()?);
    parse_and_extract(&payload, &temp_dir.0)?;

    let mut cmd = Command::new(temp_dir.0.join(TARGET_EXE));
    cmd.arg("--setup");
    for arg in env::args_os().skip(1) {
        cmd.arg(arg);
    }
    let status = cmd.status()?;
    Ok(status.code().unwrap_or(1))
}

fn exit_code_from_status(code: i32) -> ExitCode {
    if code == 0 {
        ExitCode::SUCCESS
    } else {
        let low = (code & 0xFF) as u8;
        ExitCode::from(if low == 0 { 1 } else { low })
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => exit_code_from_status(code),
        Err(err) => {
            show_error_dialog(&err.to_string());
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_synthetic_pe32_plus(
        payload: &[u8],
        pre_cert_pad: usize,
        cert_blob: Option<&[u8]>,
    ) -> Vec<u8> {
        let e_lfanew = 0x80_usize;
        let opt_size = 240_usize;
        let stub_len = e_lfanew + 24 + opt_size;
        let mut buf = vec![0_u8; stub_len];
        buf[0..2].copy_from_slice(b"MZ");
        buf[0x3C..0x40].copy_from_slice(&(e_lfanew as u32).to_le_bytes());
        buf[e_lfanew..e_lfanew + 4].copy_from_slice(b"PE\0\0");
        buf[e_lfanew + 20..e_lfanew + 22].copy_from_slice(&(opt_size as u16).to_le_bytes());
        let opt = e_lfanew + 24;
        buf[opt..opt + 2].copy_from_slice(&0x020B_u16.to_le_bytes());
        buf[opt + 108..opt + 112].copy_from_slice(&16_u32.to_le_bytes());

        let payload_offset = buf.len() as u64;
        buf.extend_from_slice(payload);
        buf.extend_from_slice(&payload_offset.to_le_bytes());
        buf.extend_from_slice(MAGIC);
        if let Some(cert) = cert_blob {
            buf.extend(std::iter::repeat_n(0_u8, pre_cert_pad));
            let cert_offset = buf.len() as u32;
            let cert_size = cert.len() as u32;
            let sec_dd = opt + 112 + 32;
            buf[sec_dd..sec_dd + 4].copy_from_slice(&cert_offset.to_le_bytes());
            buf[sec_dd + 4..sec_dd + 8].copy_from_slice(&cert_size.to_le_bytes());
            buf.extend_from_slice(cert);
        }
        buf
    }

    #[test]
    fn flat_filename_validator_blocks_traversal() {
        assert!(is_safe_flat_filename("Vellium Text Actions.exe"));
        assert!(is_safe_flat_filename("locales.pak"));
        assert!(!is_safe_flat_filename(""));
        assert!(!is_safe_flat_filename(".."));
        assert!(!is_safe_flat_filename("../evil.exe"));
        assert!(!is_safe_flat_filename(r"sub\file.txt"));
        assert!(!is_safe_flat_filename("C:evil.exe"));
    }

    #[test]
    fn payload_rejects_bad_magic() {
        let dir = env::temp_dir();
        assert!(parse_and_extract(b"BADMAGIC1234", &dir).is_err());
    }

    #[test]
    fn read_trailing_payload_supports_unsigned_and_authenticode_signed_pe() {
        let sample = b"VTASETUP\x01\x00\x00\x00dummy-payload-bytes";
        let cert = vec![0x30_u8; 64];
        let tmp = make_temp_dir().expect("temp dir");
        let _guard = TempDirGuard(tmp.clone());

        for (name, pad, signed) in [
            ("unsigned.exe", 0, None),
            ("signed_aligned.exe", 0, Some(cert.as_slice())),
            ("signed_padded.exe", 5, Some(cert.as_slice())),
        ] {
            let p = tmp.join(name);
            fs::write(&p, build_synthetic_pe32_plus(sample, pad, signed)).expect("write");
            let extracted = read_trailing_payload(&p).expect(name);
            assert_eq!(extracted, sample, "mismatch for {name}");
        }
    }

    #[test]
    fn non_zero_exit_codes_never_truncate_to_success() {
        assert_eq!(exit_code_from_status(0), ExitCode::SUCCESS);
        assert_eq!(exit_code_from_status(1), ExitCode::from(1));
        assert_eq!(exit_code_from_status(42), ExitCode::from(42));
        // Multiples of 256 (e.g. Win32 HRESULTs / NTSTATUS values) must not become 0.
        assert_eq!(exit_code_from_status(256), ExitCode::from(1));
        assert_eq!(exit_code_from_status(-256), ExitCode::from(1));
    }
}
