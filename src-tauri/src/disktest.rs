//! Speed and capacity test for USB drives (in the spirit of H2testw / f3).
//!
//! Test files are written to the drive's *free* space only, read back and
//! compared with the expected pattern, then deleted. Existing files are never
//! touched. A "64 GB" stick that really holds 8 GB fails the full test: data
//! written past the real capacity cannot be read back.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use serde::{Deserialize, Serialize};

pub const TEST_DIR: &str = "UsbLens-test";
/// I/O unit; a multiple of every sector size so unbuffered I/O works.
pub const BLOCK: usize = 4 * 1024 * 1024;
const FILE_SIZE: u64 = 1024 * 1024 * 1024;
const QUICK_SIZE: u64 = 256 * 1024 * 1024;
/// Free space left untouched so the drive never ends up completely full.
const RESERVE: u64 = 16 * 1024 * 1024;
const SECTOR: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    /// 256 MB: write + read speed.
    Quick,
    /// All free space: real capacity check.
    Full,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    /// "write" | "verify"
    pub phase: String,
    pub done: u64,
    pub total: u64,
    /// MB/s (decimal) over the current phase
    pub speed: f64,
}

#[derive(Debug, Clone, Serialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TestResult {
    pub drive: String,
    pub mode: String,
    /// "ok" | "bad" | "error" | "cancelled"
    pub verdict: String,
    pub write_speed: f64,
    pub read_speed: f64,
    /// Bytes written and read back.
    pub tested: u64,
    /// Bytes that came back exactly as written.
    pub ok_bytes: u64,
    /// Bytes that came back wrong or could not be read.
    pub bad_bytes: u64,
    /// Offset (in the test data) of the first wrong sector.
    pub first_bad: Option<u64>,
    pub free_before: u64,
    pub error: Option<String>,
    pub seconds: f64,
}

/// Memory aligned for unbuffered I/O.
struct AlignedBuf {
    ptr: *mut u8,
    layout: std::alloc::Layout,
}

impl AlignedBuf {
    fn new(len: usize) -> Self {
        let layout = std::alloc::Layout::from_size_align(len, SECTOR).expect("layout");
        // SAFETY: non-zero size.
        let ptr = unsafe { std::alloc::alloc_zeroed(layout) };
        assert!(!ptr.is_null(), "out of memory");
        Self { ptr, layout }
    }
    fn as_mut(&mut self) -> &mut [u8] {
        // SAFETY: ptr is valid for layout.size() bytes for our lifetime.
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.layout.size()) }
    }
}

impl Drop for AlignedBuf {
    fn drop(&mut self) {
        // SAFETY: allocated with the same layout.
        unsafe { std::alloc::dealloc(self.ptr, self.layout) }
    }
}

/// Deterministic, fast pseudo-random content for block `block` of file `file`.
/// Every 8 bytes differ, so a drive that wraps around or returns zeros is caught.
pub fn fill(buf: &mut [u8], file: u64, block: u64) {
    let mut x = (file.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ block.wrapping_mul(0xC2B2_AE3D_27D4_EB4F)) | 1;
    for chunk in buf.chunks_exact_mut(8) {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        chunk.copy_from_slice(&x.to_le_bytes());
    }
}

fn open_write(path: &Path) -> std::io::Result<File> {
    let mut o = OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_FLAG_NO_BUFFERING | FILE_FLAG_WRITE_THROUGH: measure the drive, not RAM.
        o.custom_flags(0x2000_0000 | 0x8000_0000);
    }
    o.open(path)
}

fn open_read(path: &Path) -> std::io::Result<File> {
    let mut o = OpenOptions::new();
    o.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.custom_flags(0x2000_0000); // FILE_FLAG_NO_BUFFERING
    }
    o.open(path)
}

fn mbps(bytes: u64, secs: f64) -> f64 {
    if secs <= 0.0 {
        0.0
    } else {
        bytes as f64 / 1e6 / secs
    }
}

fn is_disk_full(e: &std::io::Error) -> bool {
    // ERROR_DISK_FULL (112) / ERROR_HANDLE_DISK_FULL (39) on Windows, ENOSPC elsewhere.
    matches!(e.raw_os_error(), Some(112) | Some(39) | Some(28))
}

/// How many bytes the test will write for `free` bytes of free space.
pub fn planned_bytes(mode: Mode, free: u64) -> u64 {
    let usable = free.saturating_sub(RESERVE);
    let size = match mode {
        Mode::Quick => usable.min(QUICK_SIZE),
        Mode::Full => usable,
    };
    size / BLOCK as u64 * BLOCK as u64
}

/// Runs the test in `root` (e.g. `E:\`). Blocks until done or cancelled.
pub fn run(
    root: &Path,
    drive: &str,
    mode: Mode,
    free: u64,
    cancel: &AtomicBool,
    mut progress: impl FnMut(&Progress),
) -> TestResult {
    let started = Instant::now();
    let mut res = TestResult {
        drive: drive.into(),
        mode: match mode {
            Mode::Quick => "quick",
            Mode::Full => "full",
        }
        .into(),
        free_before: free,
        ..Default::default()
    };
    let total = planned_bytes(mode, free);
    if total == 0 {
        res.verdict = "error".into();
        res.error = Some("NO_SPACE".into());
        return res;
    }
    let dir = root.join(TEST_DIR);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        res.verdict = "error".into();
        res.error = Some(e.to_string());
        return res;
    }

    let outcome = write_and_verify(&dir, total, cancel, &mut progress, &mut res);
    let _ = std::fs::remove_dir_all(&dir);
    res.seconds = started.elapsed().as_secs_f64();
    res.verdict = match outcome {
        Err(e) if e == "CANCELLED" => "cancelled".into(),
        Err(e) => {
            res.error = Some(e);
            if res.bad_bytes > 0 { "bad" } else { "error" }.into()
        }
        Ok(()) if res.bad_bytes > 0 => "bad".into(),
        Ok(()) => "ok".into(),
    };
    res
}

fn file_path(dir: &Path, i: u64) -> PathBuf {
    dir.join(format!("{:04}.bin", i + 1))
}

/// Counts good and bad sectors of one block read back from the drive.
fn compare_block(got: &[u8], want: &[u8], block_offset: u64, res: &mut TestResult) {
    for (s, (g, w)) in got.chunks(SECTOR).zip(want.chunks(SECTOR)).enumerate() {
        if g == w {
            res.ok_bytes += SECTOR as u64;
        } else {
            res.bad_bytes += SECTOR as u64;
            res.first_bad.get_or_insert(block_offset + (s * SECTOR) as u64);
        }
    }
}

fn write_and_verify(
    dir: &Path,
    total: u64,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(&Progress),
    res: &mut TestResult,
) -> Result<(), String> {
    let mut buf = AlignedBuf::new(BLOCK);
    let files = total.div_ceil(FILE_SIZE);

    // ---- write
    let t = Instant::now();
    let mut written = 0u64;
    let mut last_report = Instant::now();
    'files: for i in 0..files {
        let size = (total - i * FILE_SIZE).min(FILE_SIZE);
        let mut f = match open_write(&file_path(dir, i)) {
            Ok(f) => f,
            Err(e) if is_disk_full(&e) => break,
            Err(e) => return Err(format!("WRITE:{e}")),
        };
        for b in 0..size / BLOCK as u64 {
            if cancel.load(Ordering::Relaxed) {
                return Err("CANCELLED".into());
            }
            fill(buf.as_mut(), i, b);
            match f.write_all(buf.as_mut()) {
                Ok(()) => written += BLOCK as u64,
                // Free space shrank meanwhile (or the drive lied about it): test what we have.
                Err(e) if is_disk_full(&e) => break 'files,
                Err(e) => {
                    // A fake drive often fails exactly here; verify what was written so far.
                    res.write_speed = mbps(written, t.elapsed().as_secs_f64());
                    res.error = Some(format!("WRITE:{e}"));
                    break 'files;
                }
            }
            if last_report.elapsed().as_millis() >= 250 {
                last_report = Instant::now();
                progress(&Progress { phase: "write".into(), done: written, total, speed: mbps(written, t.elapsed().as_secs_f64()) });
            }
        }
        let _ = f.sync_all();
    }
    if res.error.is_none() {
        res.write_speed = mbps(written, t.elapsed().as_secs_f64());
    }
    let write_error = res.error.take();

    // ---- read back and compare
    let mut expected = vec![0u8; BLOCK];
    let t = Instant::now();
    let mut read = 0u64;
    let mut last_report = Instant::now();
    let mut offset = 0u64;
    for i in 0..files {
        if offset >= written {
            break;
        }
        let size = (written - offset).min(FILE_SIZE);
        let mut f = open_read(&file_path(dir, i)).ok();
        for b in 0..size / BLOCK as u64 {
            if cancel.load(Ordering::Relaxed) {
                return Err("CANCELLED".into());
            }
            fill(&mut expected, i, b);
            let ok = match f.as_mut() {
                Some(f) => f.read_exact(buf.as_mut()).is_ok(),
                None => false,
            };
            let block_offset = offset + b * BLOCK as u64;
            if !ok {
                res.bad_bytes += BLOCK as u64;
                res.first_bad.get_or_insert(block_offset);
                f = None; // stop reading a broken file
            } else {
                compare_block(buf.as_mut(), &expected, block_offset, res);
            }
            read += BLOCK as u64;
            if last_report.elapsed().as_millis() >= 250 {
                last_report = Instant::now();
                progress(&Progress { phase: "verify".into(), done: read, total: written, speed: mbps(read, t.elapsed().as_secs_f64()) });
            }
        }
        offset += size;
    }
    res.read_speed = mbps(read, t.elapsed().as_secs_f64());
    res.tested = written;
    match write_error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_is_deterministic_and_position_dependent() {
        let mut a = vec![0u8; 4096];
        let mut b = vec![0u8; 4096];
        fill(&mut a, 0, 0);
        fill(&mut b, 0, 0);
        assert_eq!(a, b);
        fill(&mut b, 0, 1);
        assert_ne!(a, b);
        fill(&mut b, 1, 0);
        assert_ne!(a, b);
        assert!(a.iter().any(|&x| x != 0));
    }

    #[test]
    fn planned_sizes() {
        assert_eq!(planned_bytes(Mode::Quick, 64_000_000_000), QUICK_SIZE);
        assert_eq!(planned_bytes(Mode::Quick, 10 * 1024 * 1024), 0);
        let full = planned_bytes(Mode::Full, 1_000_000_000);
        assert!(full <= 1_000_000_000 - RESERVE && full % BLOCK as u64 == 0);
    }

    #[test]
    fn good_drive_passes_and_cleans_up() {
        let root = std::env::temp_dir().join(format!("usblens-dt-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let cancel = AtomicBool::new(false);
        let free = RESERVE + 3 * BLOCK as u64;
        let mut phases = Vec::new();
        let r = run(&root, "T:", Mode::Full, free, &cancel, |p| phases.push(p.phase.clone()));
        assert_eq!(r.verdict, "ok", "{r:?}");
        assert_eq!(r.tested, 3 * BLOCK as u64);
        assert_eq!(r.ok_bytes, r.tested);
        assert!(!root.join(TEST_DIR).exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn cancel_stops_and_cleans_up() {
        let root = std::env::temp_dir().join(format!("usblens-dtc-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let cancel = AtomicBool::new(true);
        let r = run(&root, "T:", Mode::Quick, 1 << 30, &cancel, |_| {});
        assert_eq!(r.verdict, "cancelled");
        assert!(!root.join(TEST_DIR).exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn corrupted_sector_is_counted() {
        let mut want = vec![0u8; BLOCK];
        fill(&mut want, 0, 1);
        let mut got = want.clone();
        got[SECTOR * 3 + 10] ^= 0xFF;
        let mut res = TestResult::default();
        compare_block(&got, &want, BLOCK as u64, &mut res);
        assert_eq!(res.bad_bytes, SECTOR as u64);
        assert_eq!(res.ok_bytes, (BLOCK - SECTOR) as u64);
        assert_eq!(res.first_bad, Some(BLOCK as u64 + 3 * SECTOR as u64));
    }
}
