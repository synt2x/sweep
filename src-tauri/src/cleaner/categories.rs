use crate::cleaner::model::{CategoryDef, RiskLevel};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum ActionKind {
    /// For each path: if it's a directory, delete its contents; if it's a file, delete the file.
    Paths(Vec<PathBuf>),
    /// Delete files in a dir matching name prefixes (thumbcache_, iconcache_)
    DirFilesWithPrefixes {
        dir: PathBuf,
        prefixes: Vec<String>,
    },
    RecycleBin,
    DnsFlush,
}

#[derive(Debug, Clone)]
pub struct ResolvedCategory {
    pub def: CategoryDef,
    pub action: ActionKind,
}

fn env(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

fn sys_root() -> PathBuf {
    env("SystemRoot").unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
}

fn local() -> Option<PathBuf> {
    env("LOCALAPPDATA")
}

fn roaming() -> Option<PathBuf> {
    env("APPDATA")
}

fn program_data() -> Option<PathBuf> {
    env("ProgramData")
}

fn temp_dir() -> Option<PathBuf> {
    env("TEMP").or_else(|| env("TMP"))
}

#[cfg(target_os = "windows")]
fn windows_categories() -> Vec<ResolvedCategory> {
    let sr = sys_root();
    let mut out: Vec<ResolvedCategory> = Vec::new();

    let mut push = |id: &str,
                    name: &str,
                    description: &str,
                    risk: RiskLevel,
                    admin: bool,
                    default_on: bool,
                    action: ActionKind| {
        out.push(ResolvedCategory {
            def: CategoryDef {
                id: id.to_string(),
                name: name.to_string(),
                description: description.to_string(),
                risk,
                admin,
                default_on,
            },
            action,
        });
    };

    if let Some(t) = temp_dir() {
        push(
            "usertemp",
            "User temp",
            "%TEMP% — temporary files created by apps",
            RiskLevel::Safe,
            false,
            true,
            ActionKind::Paths(vec![t]),
        );
    }

    push(
        "wintemp",
        "Windows temp",
        "C:\\Windows\\Temp — system temporary files",
        RiskLevel::Safe,
        true,
        true,
        ActionKind::Paths(vec![sr.join("Temp")]),
    );

    if let Some(l) = local() {
        push(
            "crashdumps",
            "Crash dumps",
            "User-mode application crash dumps",
            RiskLevel::Safe,
            false,
            true,
            ActionKind::Paths(vec![l.join("CrashDumps")]),
        );
    }

    push(
        "minidump",
        "System minidumps",
        "Windows minidump files (BSOD memory dumps)",
        RiskLevel::Moderate,
        true,
        true,
        ActionKind::Paths(vec![sr.join("Minidump")]),
    );

    push(
        "recycle",
        "Recycle Bin",
        "Empty the Recycle Bin for all drives",
        RiskLevel::Safe,
        false,
        true,
        ActionKind::RecycleBin,
    );

    push(
        "prefetch",
        "Prefetch",
        "Windows Prefetch files (will be rebuilt automatically)",
        RiskLevel::Moderate,
        true,
        true,
        ActionKind::Paths(vec![sr.join("Prefetch")]),
    );

    push(
        "windowsupdate",
        "Windows Update cache",
        "Downloaded Windows Update installation files",
        RiskLevel::Advanced,
        true,
        false,
        ActionKind::Paths(vec![sr.join("SoftwareDistribution").join("Download")]),
    );

    if let Some(r) = roaming() {
        push(
            "recent",
            "Recent files list",
            "Shortcuts to recently opened documents",
            RiskLevel::Safe,
            false,
            false,
            ActionKind::Paths(vec![r.join("Microsoft").join("Windows").join("Recent")]),
        );
    }

    if let Some(l) = local() {
        push(
            "thumbs",
            "Thumbnail cache",
            "Explorer thumbnail and icon caches (explorer.exe is not restarted)",
            RiskLevel::Safe,
            false,
            false,
            ActionKind::DirFilesWithPrefixes {
                dir: l.join("Microsoft").join("Windows").join("Explorer"),
                prefixes: vec!["thumbcache".to_string(), "iconcache".to_string()],
            },
        );
    }

    // Browsers
    let mut browser_paths: Vec<PathBuf> = Vec::new();
    if let Some(l) = local() {
        browser_paths.push(l.join("Google/Chrome/User Data/Default/Cache"));
        browser_paths.push(l.join("Google/Chrome/User Data/Default/Code Cache"));
        browser_paths.push(l.join("Google/Chrome/User Data/Default/GPUCache"));
        browser_paths.push(l.join("Microsoft/Edge/User Data/Default/Cache"));
        browser_paths.push(l.join("Microsoft/Edge/User Data/Default/Code Cache"));
        browser_paths.push(l.join("Microsoft/Edge/User Data/Default/GPUCache"));
        browser_paths.push(l.join("BraveSoftware/Brave-Browser/User Data/Default/Cache"));
        browser_paths.push(l.join("BraveSoftware/Brave-Browser/User Data/Default/Code Cache"));
        browser_paths.push(l.join("Vivaldi/User Data/Default/Cache"));
        browser_paths.push(l.join("Vivaldi/User Data/Default/Code Cache"));
        browser_paths.push(l.join("Arc/User Data/Default/Cache"));
        browser_paths.push(l.join("Arc/User Data/Default/Code Cache"));
    }
    if let Some(r) = roaming() {
        browser_paths.push(r.join("Opera Software/Opera Stable/Cache"));
        browser_paths.push(r.join("Opera Software/Opera Stable/Code Cache"));
        browser_paths.push(r.join("Opera Software/Opera GX Stable/Cache"));
        browser_paths.push(r.join("Opera Software/Opera GX Stable/Code Cache"));
    }
    browser_paths.extend(firefox_cache_dirs());
    push(
        "browsers",
        "Browser cache",
        "Cache from Chrome, Edge, Brave, Vivaldi, Arc, Opera, and Firefox",
        RiskLevel::Safe,
        false,
        true,
        ActionKind::Paths(browser_paths),
    );

    if let Some(l) = local() {
        let pd = program_data().unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        push(
            "wer",
            "Windows error reports",
            "Windows Error Reporting (WER) archives and queues",
            RiskLevel::Safe,
            false,
            true,
            ActionKind::Paths(vec![
                l.join("Microsoft/Windows/WER/ReportArchive"),
                l.join("Microsoft/Windows/WER/ReportQueue"),
                pd.join("Microsoft/Windows/WER/ReportArchive"),
                pd.join("Microsoft/Windows/WER/ReportQueue"),
            ]),
        );
    } else {
        let pd = program_data().unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        push(
            "wer",
            "Windows error reports",
            "Windows Error Reporting (WER) archives and queues",
            RiskLevel::Safe,
            false,
            true,
            ActionKind::Paths(vec![
                pd.join("Microsoft/Windows/WER/ReportArchive"),
                pd.join("Microsoft/Windows/WER/ReportQueue"),
            ]),
        );
    }

    push(
        "spooler",
        "Printer spooler",
        "Stuck print spooler files",
        RiskLevel::Moderate,
        true,
        false,
        ActionKind::Paths(vec![sr.join("System32/spool/PRINTERS")]),
    );

    push(
        "syslogs",
        "System logs",
        "Windows log files in C:\\Windows\\Logs",
        RiskLevel::Moderate,
        true,
        false,
        ActionKind::Paths(vec![sr.join("Logs"), sr.join("Logs/CBS")]),
    );

    push(
        "dns",
        "DNS cache",
        "Flush the DNS resolver cache (ipconfig /flushdns)",
        RiskLevel::Safe,
        false,
        true,
        ActionKind::DnsFlush,
    );

    push(
        "delivery",
        "Delivery Optimization cache",
        "Windows Update delivery optimization files",
        RiskLevel::Advanced,
        true,
        false,
        ActionKind::Paths(vec![sr.join(
            "ServiceProfiles/NetworkService/AppData/Local/Microsoft/Windows/DeliveryOptimization",
        )]),
    );

    push(
        "downloaded",
        "Downloaded Program Files",
        "Legacy ActiveX/Downloaded Program Files",
        RiskLevel::Safe,
        true,
        false,
        ActionKind::Paths(vec![sr.join("Downloaded Program Files")]),
    );

    push(
        "fontcache",
        "Font cache",
        "Windows font cache (will be rebuilt)",
        RiskLevel::Moderate,
        true,
        false,
        ActionKind::Paths(vec![
            sr.join("ServiceProfiles/LocalService/AppData/Local/FontCache"),
            sr.join("ServiceProfiles/LocalService/AppData/Local/FontCache.dat"),
        ]),
    );

    push(
        "panther",
        "Windows setup leftovers",
        "Windows installation/unpack logs (Panther)",
        RiskLevel::Moderate,
        true,
        false,
        ActionKind::Paths(vec![sr.join("Panther")]),
    );

    out
}

pub fn firefox_cache_dirs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(l) = local() {
        let profiles = l.join("Mozilla/Firefox/Profiles");
        if let Ok(rd) = std::fs::read_dir(&profiles) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    out.push(p.join("cache2"));
                }
            }
        }
    }
    out
}


#[cfg(target_os = "macos")]
fn mac_categories() -> Vec<ResolvedCategory> {
    let mut out: Vec<ResolvedCategory> = Vec::new();
    let mut push = |id: &str, name: &str, description: &str, risk: RiskLevel, admin: bool, default_on: bool, action: ActionKind| {
        out.push(ResolvedCategory { def: CategoryDef { id:id.to_string(), name:name.to_string(), description:description.to_string(), risk, admin, default_on }, action });
    };
    if let Some(h) = env("HOME").map(PathBuf::from) {
        push("user_cache","User cache","~/Library/Caches ? application caches",RiskLevel::Safe,false,true,ActionKind::Paths(vec![h.join("Library/Caches")]));
        push("user_logs","User logs","~/Library/Logs ? application logs",RiskLevel::Safe,false,true,ActionKind::Paths(vec![h.join("Library/Logs")]));
        push("trash","Trash","~/.Trash",RiskLevel::Safe,false,true,ActionKind::Paths(vec![h.join(".Trash")]));
        push("browser_cache_mac","Browser caches","Safari/Chrome/Edge/Firefox cache folders",RiskLevel::Safe,false,true,ActionKind::Paths(vec![
            h.join("Library/Caches/Google/Chrome"),
            h.join("Library/Caches/Microsoft Edge"),
            h.join("Library/Caches/Firefox"),
            h.join("Library/Caches/com.apple.Safari"),
        ]));
        push("xcode_derived","Xcode DerivedData","~/Library/Developer/Xcode/DerivedData",RiskLevel::Moderate,false,false,ActionKind::Paths(vec![h.join("Library/Developer/Xcode/DerivedData")]));
        push("ios_backups","Old iOS backups","~/Library/Application Support/MobileSync/Backup",RiskLevel::Advanced,false,false,ActionKind::Paths(vec![h.join("Library/Application Support/MobileSync/Backup")]));
    }
    push("tmp","/tmp","Temporary files in /tmp",RiskLevel::Moderate,true,false,ActionKind::Paths(vec![PathBuf::from("/tmp")]));
    out
}

#[cfg(target_os = "linux")]
fn linux_categories() -> Vec<ResolvedCategory> {
    let mut out: Vec<ResolvedCategory> = Vec::new();
    let mut push = |id: &str, name: &str, description: &str, risk: RiskLevel, admin: bool, default_on: bool, action: ActionKind| {
        out.push(ResolvedCategory { def: CategoryDef { id:id.to_string(), name:name.to_string(), description:description.to_string(), risk, admin, default_on }, action });
    };
    if let Some(h) = env("HOME").map(PathBuf::from) {
        push("user_cache","User cache","~/.cache ? application caches",RiskLevel::Safe,false,true,ActionKind::Paths(vec![h.join(".cache")]));
        push("trash","Trash","~/.local/share/Trash",RiskLevel::Safe,false,true,ActionKind::Paths(vec![h.join(".local/share/Trash/files"), h.join(".local/share/Trash/info")]));
        push("browser_cache_linux","Browser caches","Chrome/Chromium/Firefox/Brave caches",RiskLevel::Safe,false,true,ActionKind::Paths(vec![
            h.join(".cache/google-chrome"),
            h.join(".cache/chromium"),
            h.join(".cache/mozilla/firefox"),
            h.join(".cache/BraveSoftware/Brave-Browser"),
            h.join(".cache/microsoft-edge"),
        ]));
        push("thumbnails","Thumbnails","~/.cache/thumbnails",RiskLevel::Safe,false,true,ActionKind::Paths(vec![h.join(".cache/thumbnails")]));
        push("journal_logs","User journal logs","~/.local/share/systemd/coredump (if present)",RiskLevel::Moderate,false,false,ActionKind::Paths(vec![h.join(".local/share/systemd/coredump")]));
    }
    push("tmp","/tmp","Temporary files in /tmp",RiskLevel::Moderate,true,false,ActionKind::Paths(vec![PathBuf::from("/tmp")]));
    push("var_tmp","/var/tmp","Temporary files in /var/tmp",RiskLevel::Moderate,true,false,ActionKind::Paths(vec![PathBuf::from("/var/tmp")]));
    out
}

pub fn all_categories() -> Vec<ResolvedCategory> {
    #[cfg(target_os = "windows")]
    { return windows_categories(); }
    #[cfg(target_os = "macos")]
    { return mac_categories(); }
    #[cfg(target_os = "linux")]
    { return linux_categories(); }
    #[allow(unreachable_code)]
    Vec::new()
}
