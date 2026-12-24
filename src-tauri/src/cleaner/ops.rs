use crate::cleaner::categories::{all_categories, ActionKind, ResolvedCategory};
use crate::cleaner::model::{CategoryReport, CleanResult, ProgressEvent, ScanResult};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn category_defs() -> Vec<crate::cleaner::model::CategoryDef> {
    all_categories().into_iter().map(|c| c.def).collect()
}

pub fn scan<F>(selected: &[String], mut on_progress: F) -> ScanResult
where
    F: FnMut(ProgressEvent),
{
    let cats = selected_categories(selected);
    let total = cats.len();
    let mut reports = Vec::new();
    let mut total_bytes = 0u64;
    let mut total_files = 0u64;

    for (i, cat) in cats.iter().enumerate() {
        on_progress(ProgressEvent {
            phase: "scan".to_string(),
            current: i + 1,
            total,
            category_id: cat.def.id.clone(),
            category_name: cat.def.name.clone(),
            message: format!("Scanning {}...", cat.def.name),
        });
        let report = scan_one(cat);
        total_bytes += report.bytes_found;
        total_files += report.files_found;
        reports.push(report);
    }

    ScanResult {
        categories: reports,
        total_bytes,
        total_files,
    }
}

pub fn clean<F>(selected: &[String], mut on_progress: F) -> CleanResult
where
    F: FnMut(ProgressEvent),
{
    let cats = selected_categories(selected);
    let total = cats.len();
    let mut reports = Vec::new();
    let mut total_freed = 0u64;
    let mut total_deleted = 0u64;
    let mut total_skipped = 0u64;

    for (i, cat) in cats.iter().enumerate() {
        on_progress(ProgressEvent {
            phase: "clean".to_string(),
            current: i + 1,
            total,
            category_id: cat.def.id.clone(),
            category_name: cat.def.name.clone(),
            message: format!("Cleaning {}...", cat.def.name),
        });
        let report = clean_one(cat);
        total_freed += report.bytes_freed;
        total_deleted += report.files_deleted;
        total_skipped += report.skipped;
        reports.push(report);
    }

    CleanResult {
        categories: reports,
        total_freed,
        total_deleted,
        total_skipped,
    }
}

fn selected_categories(selected: &[String]) -> Vec<ResolvedCategory> {
    let all = all_categories();
    if selected.is_empty() {
        return all;
    }
    all.into_iter()
        .filter(|c| selected.iter().any(|s| s == &c.def.id))
        .collect()
}

fn scan_one(cat: &ResolvedCategory) -> CategoryReport {
    let mut report = base_report(cat);
    match &cat.action {
        ActionKind::Paths(paths) => {
            for p in paths {
                collect_path_stats(p, &mut report, false);
            }
        }
        ActionKind::DirFilesWithPrefixes { dir, prefixes } => {
            collect_prefixed_stats(dir, prefixes, &mut report, false);
        }
        ActionKind::RecycleBin => match recycle_bin_size() {
            Ok((bytes, items)) => {
                report.bytes_found = bytes;
                report.files_found = items;
            }
            Err(e) => report.errors.push(e),
        },
        ActionKind::DnsFlush => {
            report.note = Some("Runs ipconfig /flushdns (no file size)".to_string());
        }
    }
    report
}

fn clean_one(cat: &ResolvedCategory) -> CategoryReport {
    let mut report = base_report(cat);
    match &cat.action {
        ActionKind::Paths(paths) => {
            for p in paths {
                clean_path(p, &mut report);
            }
        }
        ActionKind::DirFilesWithPrefixes { dir, prefixes } => {
            clean_prefixed(dir, prefixes, &mut report);
        }
        ActionKind::RecycleBin => match empty_recycle_bin() {
            Ok((bytes, items)) => {
                report.bytes_found = bytes;
                report.bytes_freed = bytes;
                report.files_found = items;
                report.files_deleted = items;
                report.note = Some("Recycle Bin emptied".to_string());
            }
            Err(e) => report.errors.push(e),
        },
        ActionKind::DnsFlush => match flush_dns() {
            Ok(msg) => {
                report.note = Some(msg);
            }
            Err(e) => report.errors.push(e),
        },
    }
    // for paths we compute found as freed+skipped? easier: set bytes_found = bytes_freed + bytes_skipped_approx not tracked.
    // keep bytes_found as bytes_freed for cleaned paths (we measured during deletion/scan pass not stored). We'll do a scan-like measure during clean.
    report
}

fn base_report(cat: &ResolvedCategory) -> CategoryReport {
    CategoryReport {
        id: cat.def.id.clone(),
        name: cat.def.name.clone(),
        ..CategoryReport::default()
    }
}

fn collect_path_stats(path: &Path, report: &mut CategoryReport, _delete: bool) {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return, // missing is fine
    };

    if meta.file_type().is_symlink() {
        // Don't follow symlinks; count the link itself as small/skip.
        return;
    }

    if meta.is_file() {
        report.bytes_found += meta.len();
        report.files_found += 1;
        return;
    }

    if !meta.is_dir() {
        return;
    }

    // Walk dir contents (not the dir itself)
    for entry in WalkDir::new(path)
        .min_depth(1)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let ft = entry.file_type();
        if ft.is_symlink() {
            continue;
        }
        if ft.is_file() {
            if let Ok(m) = entry.metadata() {
                report.bytes_found += m.len();
                report.files_found += 1;
            }
        } else if ft.is_dir() {
            // count dirs as items too? not necessary; PS1 counted bytes mainly
        }
    }
}

fn clean_path(path: &Path, report: &mut CategoryReport) {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return,
    };

    if meta.file_type().is_symlink() {
        report.skipped += 1;
        return;
    }

    if meta.is_file() {
        let size = meta.len();
        match fs::remove_file(path) {
            Ok(()) => {
                report.bytes_found += size;
                report.bytes_freed += size;
                report.files_found += 1;
                report.files_deleted += 1;
            }
            Err(e) => {
                report.bytes_found += size;
                report.files_found += 1;
                report.skipped += 1;
                push_err(report, path, &e);
            }
        }
        return;
    }

    if !meta.is_dir() {
        return;
    }

    // Delete children, not the root dir itself.
    let children: Vec<PathBuf> = match fs::read_dir(path) {
        Ok(rd) => rd.filter_map(|e| e.ok().map(|e| e.path())).collect(),
        Err(e) => {
            push_err(report, path, &e);
            return;
        }
    };

    for child in children {
        remove_entry_recursive(&child, report);
    }
}

fn remove_entry_recursive(path: &Path, report: &mut CategoryReport) {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return,
    };
    let ft = meta.file_type();

    if ft.is_symlink() {
        // remove the link itself, not target
        let _size = meta.len();
        match fs::remove_file(path).or_else(|_| fs::remove_dir(path)) {
            Ok(()) => {
                report.files_found += 1;
                report.files_deleted += 1;
            }
            Err(e) => {
                report.files_found += 1;
                report.skipped += 1;
                push_err(report, path, &e);
            }
        }
        return;
    }

    if ft.is_file() {
        let size = meta.len();
        match fs::remove_file(path) {
            Ok(()) => {
                report.bytes_found += size;
                report.bytes_freed += size;
                report.files_found += 1;
                report.files_deleted += 1;
            }
            Err(e) => {
                report.bytes_found += size;
                report.files_found += 1;
                report.skipped += 1;
                push_err(report, path, &e);
            }
        }
        return;
    }

    if ft.is_dir() {
        // collect children first
        let children: Vec<PathBuf> = match fs::read_dir(path) {
            Ok(rd) => rd.filter_map(|e| e.ok().map(|e| e.path())).collect(),
            Err(e) => {
                report.skipped += 1;
                push_err(report, path, &e);
                return;
            }
        };
        for child in children {
            remove_entry_recursive(&child, report);
        }
        // then remove the now-empty dir
        match fs::remove_dir(path) {
            Ok(()) => {
                // dir removed, not counted as a "file"
            }
            Err(_e) => {
                // might not be empty because some children were locked; count as skipped
                report.skipped += 1;
                // don't spam errors for non-empty dirs (common when children locked)
            }
        }
    }
}

fn collect_prefixed_stats(
    dir: &Path,
    prefixes: &[String],
    report: &mut CategoryReport,
    _delete: bool,
) {
    let rd = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return,
    };
    for entry in rd.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy().to_lowercase();
        if !prefixes.iter().any(|p| name.starts_with(&p.to_lowercase())) {
            continue;
        }
        let path = entry.path();
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.is_file() {
            report.bytes_found += meta.len();
            report.files_found += 1;
        } else if meta.is_dir() {
            for e in WalkDir::new(&path)
                .follow_links(false)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                if e.file_type().is_file() {
                    if let Ok(m) = e.metadata() {
                        report.bytes_found += m.len();
                        report.files_found += 1;
                    }
                }
            }
        }
    }
}

fn clean_prefixed(dir: &Path, prefixes: &[String], report: &mut CategoryReport) {
    let rd = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return,
    };
    for entry in rd.flatten() {
        let name_os = entry.file_name();
        let name = name_os.to_string_lossy().to_lowercase();
        if !prefixes.iter().any(|p| name.starts_with(&p.to_lowercase())) {
            continue;
        }
        let path = entry.path();
        remove_entry_recursive(&path, report);
    }
}

fn is_ignorable_error(e: &std::io::Error) -> bool {
    use std::io::ErrorKind;
    matches!(e.kind(), ErrorKind::PermissionDenied | ErrorKind::NotFound)
        || matches!(e.raw_os_error(), Some(32) | Some(5) | Some(33))
}

fn push_err(report: &mut CategoryReport, path: &Path, e: &std::io::Error) {
    if is_ignorable_error(e) {
        return; // counted as skipped by caller; no need to spam
    }
    if report.errors.len() < 20 {
        report.errors.push(format!("{}: {}", path.display(), e));
    } else if report.errors.len() == 20 {
        report.errors.push("?more errors omitted".to_string());
    }
}

#[cfg(windows)]
fn recycle_bin_size() -> Result<(u64, u64), String> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};

    unsafe {
        let mut info = SHQUERYRBINFO {
            cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
            i64Size: 0,
            i64NumItems: 0,
        };
        let hr = SHQueryRecycleBinW(PCWSTR::null(), &mut info);
        if hr.is_err() {
            return Err(format!("SHQueryRecycleBinW failed: {:?}", hr));
        }
        Ok((info.i64Size as u64, info.i64NumItems as u64))
    }
}

#[cfg(not(windows))]
fn recycle_bin_size() -> Result<(u64, u64), String> {
    Err("Recycle Bin is only supported on Windows".to_string())
}

#[cfg(windows)]
fn empty_recycle_bin() -> Result<(u64, u64), String> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{
        SHEmptyRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND,
    };

    let (bytes, items) = recycle_bin_size().unwrap_or((0, 0));
    unsafe {
        let flags = SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND;
        // SHEmptyRecycleBinW returns S_OK or E_UNEXPECTED when already empty.
        let hr = SHEmptyRecycleBinW(None, PCWSTR::null(), flags);
        if hr.is_err() {
            // If it was already empty, treat as success.
            let (b2, i2) = recycle_bin_size().unwrap_or((0, 0));
            if b2 == 0 && i2 == 0 {
                return Ok((bytes, items));
            }
            return Err(format!("SHEmptyRecycleBinW failed: {:?}", hr));
        }
    }
    Ok((bytes, items))
}

#[cfg(not(windows))]
fn empty_recycle_bin() -> Result<(u64, u64), String> {
    Err("Recycle Bin is only supported on Windows".to_string())
}

fn flush_dns() -> Result<String, String> {
    let mut cmd = std::process::Command::new("ipconfig");
    cmd.arg("/flushdns");
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let output = cmd
        .output()
        .map_err(|e| format!("Failed to run ipconfig: {e}"))?;
    if output.status.success() {
        Ok("DNS resolver cache flushed".to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let msg = if !stderr.trim().is_empty() {
            stderr.trim().to_string()
        } else {
            stdout.trim().to_string()
        };
        Err(format!("ipconfig /flushdns failed: {msg}"))
    }
}

pub fn is_elevated() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        use windows::Win32::Security::{
            GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
        };
        use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

        unsafe {
            let mut token: HANDLE = HANDLE::default();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
                return false;
            }
            let mut elevation = TOKEN_ELEVATION::default();
            let mut ret_len: u32 = 0;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                Some(&mut elevation as *mut _ as *mut _),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            );
            let _ = CloseHandle(token);
            if ok.is_err() {
                return false;
            }
            elevation.TokenIsElevated != 0
        }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[allow(dead_code)]
pub fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}
