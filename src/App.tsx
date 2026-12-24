import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "./api";
import type {
  CategoryDef,
  CategoryReport,
  CleanResult,
  ProgressEvent,
  ScanResult,
  Settings,
} from "./types";
import { detectLang, LANGS, t, type Lang } from "./i18n";

type View = "clean" | "settings";
type Phase = "idle" | "scanning" | "cleaning";

const DEFAULT_SETTINGS: Settings = {
  autoStart: false,
  autoCleanEnabled: false,
  autoCleanMinutes: 30,
  hotkey: { enabled: false, ctrl: true, alt: false, shift: false, key: "J" },
  minimizeToTray: true,
  closeToTray: true,
  startMinimized: false,
  selectedCategories: null,
};

function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let v = bytes;
  let i = 0;
  while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
  const digits = v >= 100 || i === 0 ? 0 : v >= 10 ? 1 : 2;
  return `${v.toFixed(digits)} ${units[i]}`;
}

function riskLabel(risk: CategoryDef["risk"]) {
  if (risk === "safe") return "Safe";
  if (risk === "moderate") return "Moderate";
  return "Advanced";
}

function iconFor(id: string): string {
  const map: Record<string, string> = {
    usertemp: "⌂", wintemp: "▢", crashdumps: "✕", minidump: "▤",
    recycle: "↻", prefetch: "◈", windowsupdate: "↓", recent: "◔",
    thumbs: "❐", browsers: "◉", wer: "!", spooler: "⎙",
    syslogs: "☰", dns: "⇌", delivery: "⇣", downloaded: "◻",
    fontcache: "A", panther: "⧉",
  };
  return map[id] || "•";
}

function useCountUp(target: number, duration = 600) {
  const [value, setValue] = useState(0);
  const prev = useRef(0);
  useEffect(() => {
    const from = prev.current;
    const to = target;
    if (from === to) return;
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (reduce) { setValue(to); prev.current = to; return; }
    let raf = 0;
    const start = performance.now();
    const tick = (now: number) => {
      const t = Math.min(1, (now - start) / duration);
      const eased = 1 - Math.pow(1 - t, 3);
      const next = Math.round(from + (to - from) * eased);
      setValue(next);
      if (t < 1) raf = requestAnimationFrame(tick);
      else prev.current = to;
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [target, duration]);
  return value;
}

export default function App() {
  const [lang, setLang] = useState<Lang>(detectLang());
  const tr = (key: string, vars?: Record<string, string | number>) => t(lang, key, vars);
  const changeLang = (l: Lang) => { setLang(l); localStorage.setItem("sweep_lang", l); };
  const [view, setView] = useState<View>("clean");
  const [categories, setCategories] = useState<CategoryDef[]>([]);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [settings, setSettings] = useState<Settings>(DEFAULT_SETTINGS);
  const [isAdmin, setIsAdmin] = useState(false);
  const [appVersion, setAppVersion] = useState("0.1.0");
  const [phase, setPhase] = useState<Phase>("idle");
  const [progress, setProgress] = useState<ProgressEvent | null>(null);
  const [scanResult, setScanResult] = useState<ScanResult | null>(null);
  const [cleanResult, setCleanResult] = useState<CleanResult | null>(null);
  const [reportsById, setReportsById] = useState<Record<string, CategoryReport>>({});
  const [lastAction, setLastAction] = useState<"scan" | "clean" | null>(null);
  const [confirmClean, setConfirmClean] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [settingsDirty, setSettingsDirty] = useState(false);
  const [busyLabel, setBusyLabel] = useState("");

  const selectedIds = useMemo(() => Array.from(selected), [selected]);
  const selectedCount = selected.size;
  const totalFound = useCountUp(scanResult?.totalBytes ?? 0);
  const totalFreed = useCountUp(cleanResult?.totalFreed ?? 0);

  const refreshAdmin = useCallback(async () => {
    try { setIsAdmin(await api.isAdmin()); } catch { setIsAdmin(false); }
  }, []);

  const cleanRef = useRef<(ids?: string[]) => Promise<void>>(async () => {});
  const phaseRef = useRef<Phase>("idle");
  useEffect(() => { phaseRef.current = phase; }, [phase]);

  useEffect(() => {
    (async () => {
      try {
        const [cats, s, admin, info] = await Promise.all([
          api.getCategories(), api.getSettings(), api.isAdmin(), api.getAppInfo(),
        ]);
        setCategories(cats);
        setSettings(s);
        setIsAdmin(admin);
        setAppVersion(info.version);
        const initial = s.selectedCategories
          ? new Set(s.selectedCategories.filter((id) => cats.some((c) => c.id === id)))
          : new Set(cats.filter((c) => c.defaultOn).map((c) => c.id));
        setSelected(initial);
      } catch (e) { setError(String(e)); }
    })();
  }, []);

  useEffect(() => {
    if (!settings.autoCleanEnabled) return;
    const ms = Math.max(1, settings.autoCleanMinutes) * 60_000;
    const id = window.setInterval(() => {
      const defaults = categories.filter((c) => c.defaultOn).map((c) => c.id);
      if (defaults.length > 0) void cleanRef.current(defaults);
    }, ms);
    return () => window.clearInterval(id);
  }, [settings.autoCleanEnabled, settings.autoCleanMinutes, categories]);

  useEffect(() => {
    let unlistenProgress: (() => void) | undefined;
    let unlistenTrayClean: (() => void) | undefined;
    let unlistenTraySettings: (() => void) | undefined;
    (async () => {
      unlistenProgress = await listen<ProgressEvent>("operation-progress", (e) => {
        setProgress(e.payload);
        setBusyLabel(e.payload.message);
      });
      unlistenTrayClean = await listen("tray-clean-now", async () => {
        const defaults = categories.filter((c) => c.defaultOn).map((c) => c.id);
        if (defaults.length === 0) return;
        setSelected(new Set(defaults));
        setView("clean");
        setTimeout(() => { void cleanRef.current(defaults); }, 120);
      });
      unlistenTraySettings = await listen("tray-open-settings", () => setView("settings"));
    })();
    return () => { unlistenProgress?.(); unlistenTrayClean?.(); unlistenTraySettings?.(); };
  }, [categories]);

  const toggleCategory = (id: string) => {
    setSelected((prev) => { const next = new Set(prev); next.has(id) ? next.delete(id) : next.add(id); return next; });
  };
  const selectRecommended = () => setSelected(new Set(categories.filter((c) => c.defaultOn).map((c) => c.id)));
  const selectAll = () => setSelected(new Set(categories.map((c) => c.id)));
  const selectNone = () => setSelected(new Set());

  const persistSelection = async (ids: string[]) => {
    const next = { ...settings, selectedCategories: ids };
    setSettings(next);
    try { await api.saveSettings(next); } catch { /* non-fatal */ }
  };

  const handleScan = async () => {
    if (phaseRef.current !== "idle" || selected.size === 0) return;
    setError(null); setNotice(null); setConfirmClean(false);
    setPhase("scanning"); setBusyLabel("Scanning..."); setProgress(null);
    try {
      await persistSelection(selectedIds);
      const result = await api.scan(selectedIds);
      setScanResult(result); setLastAction("scan");
      const map: Record<string, CategoryReport> = {};
      for (const r of result.categories) map[r.id] = r;
      setReportsById(map);
      setNotice(`Found ${formatBytes(result.totalBytes)} in ${result.totalFiles} files.`);
    } catch (e) { setError(String(e)); }
    finally { setPhase("idle"); setBusyLabel(""); setProgress(null); }
  };

  const handleClean = async (idsOverride?: string[]) => {
    const ids = idsOverride ?? selectedIds;
    if (phaseRef.current !== "idle" || ids.length === 0) return;
    setError(null); setNotice(null); setConfirmClean(false);
    setPhase("cleaning"); setBusyLabel("Cleaning..."); setProgress(null);
    try {
      await persistSelection(ids);
      const result = await api.clean(ids);
      setCleanResult(result); setLastAction("clean");
      const map: Record<string, CategoryReport> = {};
      for (const r of result.categories) map[r.id] = r;
      setReportsById(map);
      setNotice(`Freed ${formatBytes(result.totalFreed)}. ${result.totalDeleted} items removed, ${result.totalSkipped} skipped.`);
      setScanResult(null);
      await refreshAdmin();
    } catch (e) { setError(String(e)); }
    finally { setPhase("idle"); setBusyLabel(""); setProgress(null); }
  };
  cleanRef.current = handleClean;

  const handleSaveSettings = async () => {
    try {
      await api.saveSettings(settings);
      setSettingsDirty(false);
      setNotice("Settings saved.");
      setTimeout(() => setNotice((n) => (n === "Settings saved." ? null : n)), 1800);
    } catch (e) { setError(String(e)); }
  };

  const progressPct = progress && progress.total > 0 ? Math.round((progress.current / progress.total) * 100) : 0;
  const canRun = phase === "idle" && selectedCount > 0;
  const foundCount = scanResult ? scanResult.categories.filter((c) => c.bytesFound > 0).length : 0;

  return (
    <div className="app">
      <div className="bg-glow bg-glow-a" />
      <div className="bg-glow bg-glow-b" />

      <header className="topbar">
        <div className="brand">
          <div className="brand-mark"><img src="/logo.png" alt="" className="brand-logo" /></div>
          <span className="brand-name">Sweep</span>
        </div>
        <nav className="nav">
          <button className={`nav-pill ${view === "clean" ? "active" : ""}`} onClick={() => setView("clean")}>{tr("clean")}</button>
          <button className={`nav-pill ${view === "settings" ? "active" : ""}`} onClick={() => setView("settings")}>{tr("settings")}</button>
        </nav>
        <div className="topbar-right">
          <span className={`status-dot ${isAdmin ? "admin" : ""}`} />
          <span className="status-text">{isAdmin ? tr("admin") : tr("standard")}</span>
          {!isAdmin && <button className="link-btn" onClick={() => void api.restartAsAdmin()}>{tr("elevate")}</button>}
        </div>
      </header>

      <main className="main">
        {error && <div className="banner error"><span>{error}</span><button className="banner-x" onClick={() => setError(null)}>×</button></div>}
        {notice && !error && <div className="banner notice"><span>{notice}</span></div>}

        {view === "clean" ? (
          <>
            <section className="hero">
              <div className="hero-copy">
                <p className="eyebrow">{tr("windowsCleanup")}</p>
                <h1 className="hero-title">{tr("heroTitleA")}<br /><span className="accent-word">{tr("heroTitleB")}</span></h1>
                <p className="hero-sub">Scan safely, see what’s taking space, then clean only what you choose. No surprises.</p>
                <div className="hero-actions">
                  <button className="btn primary big" onClick={() => void handleScan()} disabled={!canRun}>
                    {phase === "scanning" ? tr("scanning") : tr("analyze")}
                  </button>
                  <button className="btn secondary big" onClick={() => setConfirmClean(true)} disabled={!canRun}>
                    {tr("cleanSelected")}
                  </button>
                  <button className="btn ghost" onClick={selectRecommended} disabled={phase !== "idle"}>{tr("recommended")}</button>
                </div>
              </div>
              <div className="hero-visual">
                <div className="meter">
                  <svg viewBox="0 0 200 200" className="meter-svg">
                    <defs>
                      <linearGradient id="mg" x1="0%" y1="0%" x2="100%" y2="100%">
                        <stop offset="0%" stopColor="#7dd3fc" />
                        <stop offset="100%" stopColor="#6ee7b7" />
                      </linearGradient>
                    </defs>
                    <circle cx="100" cy="100" r="86" className="meter-track" />
                    <circle cx="100" cy="100" r="86" className="meter-fill"
                      strokeDasharray={2 * Math.PI * 86}
                      strokeDashoffset={(2 * Math.PI * 86) * (1 - (categories.length ? selectedCount / categories.length : 0))} />
                    <circle cx="100" cy="100" r="68" className="meter-inner" />
                  </svg>
                  <div className="meter-center">
                    <div className="meter-value">{formatBytes(totalFound)}</div>
                    <div className="meter-label">{scanResult ? "found" : tr("statusReady")}</div>
                  </div>
                </div>
              </div>
            </section>

            <section className="stats">
              <div className="stat">
                <span className="stat-label">{tr("found")}</span>
                <span className="stat-value accent">{formatBytes(totalFound)}</span>
                <span className="stat-sub">{scanResult ? `${scanResult.totalFiles} files · ${foundCount} categories` : tr("runAnalyze")}</span>
              </div>
              <div className="stat">
                <span className="stat-label">{tr("freed")}</span>
                <span className="stat-value good">{formatBytes(totalFreed)}</span>
                <span className="stat-sub">{cleanResult ? `${cleanResult.totalDeleted} items removed` : tr("nothingCleaned")}</span>
              </div>
              <div className="stat">
                <span className="stat-label">{tr("selected")}</span>
                <span className="stat-value">{selectedCount}<span className="stat-dim"> / {categories.length}</span></span>
                <span className="stat-sub">{tr("categoriesToInclude")}</span>
              </div>
              <div className="stat">
                <span className="stat-label">{tr("mode")}</span>
                <span className="stat-value small">{phase === "idle" ? tr("ready") : phase === "scanning" ? tr("scanning") : tr("cleaning")}</span>
                <span className="stat-sub">{isAdmin ? tr("adminMode") : tr("standardMode")}</span>
              </div>
            </section>

            {phase !== "idle" && (
              <section className="progress-wrap">
                <div className="progress-head">
                  <span>{busyLabel || "Working..."}</span>
                  <span className="progress-pct">{progressPct}%</span>
                </div>
                <div className="progress-track"><div className="progress-fill" style={{ width: `${progressPct}%` }} /></div>
              </section>
            )}

            {confirmClean && (
              <section className="confirm-bar">
                <div className="confirm-text">
                  <strong>{tr("confirmTitle", { n: selectedCount })}</strong> <span>{tr("confirmBody")}</span>
                </div>
                <div className="confirm-actions">
                  <button className="btn ghost" onClick={() => setConfirmClean(false)}>{tr("cancel")}</button>
                  <button className="btn danger" onClick={() => void handleClean()} disabled={!canRun}>{tr("yesClean")}</button>
                </div>
              </section>
            )}

            <section className="cats">
              <div className="cats-head">
                <div>
                  <h2 className="section-title">{tr("categories")}</h2>
                  <p className="section-sub">{tr("categoriesSub")}</p>
                </div>
                <div className="cats-actions">
                  <button className="chip" onClick={selectAll} disabled={phase !== "idle"}>{tr("all")}</button>
                  <button className="chip" onClick={selectNone} disabled={phase !== "idle"}>{tr("none")}</button>
                  <button className="chip" onClick={selectRecommended} disabled={phase !== "idle"}>{tr("recommended")}</button>
                </div>
              </div>
              <div className="cat-grid">
                {categories.map((cat, i) => {
                  const rep = reportsById[cat.id];
                  const checked = selected.has(cat.id);
                  const sizeHint = lastAction && rep
                    ? (lastAction === "clean" ? (rep.bytesFreed > 0 ? `−${formatBytes(rep.bytesFreed)}` : rep.errors.length ? "error" : "clean")
                      : (rep.bytesFound > 0 ? formatBytes(rep.bytesFound) : "empty"))
                    : null;
                  return (
                    <button
                      key={cat.id}
                      type="button"
                      className={`cat-card ${checked ? "checked" : ""}`}
                      onClick={() => toggleCategory(cat.id)}
                      disabled={phase !== "idle"}
                      style={{ animationDelay: `${Math.min(i * 20, 280)}ms` }}
                    >
                      <div className="cat-top">
                        <span className="cat-icon">{iconFor(cat.id)}</span>
                        <span className={`cat-toggle ${checked ? "on" : ""}`} aria-hidden="true"><span className="cat-toggle-knob" /></span>
                      </div>
                      <div className="cat-name">{cat.name}</div>
                      <div className="cat-desc">{cat.description}</div>
                      <div className="cat-foot">
                        <div className="cat-badges">
                          {cat.admin && <span className="badge admin">admin</span>}
                          <span className={`badge risk-${cat.risk}`}>{riskLabel(cat.risk)}</span>
                        </div>
                        {sizeHint && <span className={`cat-size ${lastAction === "clean" && rep && rep.bytesFreed > 0 ? "freed" : ""}`}>{sizeHint}</span>}
                      </div>
                    </button>
                  );
                })}
              </div>
            </section>
          </>
        ) : (
          <section className="settings">
            <div className="settings-hero">
              <p className="eyebrow">{tr("preferences")}</p>
              <h1 className="settings-title">{tr("settingsTitle")}</h1>
              <p className="hero-sub">{tr("settingsSub")}</p>
            </div>

            <div className="settings-grid">
              <div className="set-card">
                <h3 className="set-title">{tr("general")}</h3>
                <SettingRow name={tr("language")} desc={tr("languageDesc")}>
                  <select className="select" value={lang} onChange={(e) => changeLang(e.target.value as Lang)}>
                    {LANGS.map((l) => <option key={l.id} value={l.id}>{l.label}</option>)}
                  </select>
                </SettingRow>
                <SettingRow name={tr("startWithSystem")} desc={tr("startWithSystemDesc")}>
                  <Toggle checked={settings.autoStart} onChange={(v) => { setSettings({ ...settings, autoStart: v }); setSettingsDirty(true); }} />
                </SettingRow>
                <SettingRow name={tr("startMinimized")} desc={tr("startMinimizedDesc")}>
                  <Toggle checked={settings.startMinimized} onChange={(v) => { setSettings({ ...settings, startMinimized: v }); setSettingsDirty(true); }} />
                </SettingRow>
                <SettingRow name={tr("closeToTray")} desc={tr("closeToTrayDesc")}>
                  <Toggle checked={settings.closeToTray} onChange={(v) => { setSettings({ ...settings, closeToTray: v }); setSettingsDirty(true); }} />
                </SettingRow>
              </div>

              <div className="set-card">
                <h3 className="set-title">{tr("autoCleanup")}</h3>
                <SettingRow name={tr("autoCleanupToggle")} desc={tr("autoCleanupDesc")}>
                  <Toggle checked={settings.autoCleanEnabled} onChange={(v) => { setSettings({ ...settings, autoCleanEnabled: v }); setSettingsDirty(true); }} />
                </SettingRow>
                <SettingRow name={tr("interval")} desc={tr("intervalDesc")}>
                  <select className="select" value={settings.autoCleanMinutes} onChange={(e) => { setSettings({ ...settings, autoCleanMinutes: Number(e.target.value) }); setSettingsDirty(true); }}>
                    {[5,10,15,30,60,180,360].map((m) => <option key={m} value={m}>{m < 60 ? `Every ${m} min` : `Every ${m/60} hr`}</option>)}
                  </select>
                </SettingRow>
              </div>

              <div className="set-card">
                <h3 className="set-title">{tr("hotkey")}</h3>
                <SettingRow name={tr("enableHotkey")} desc={tr("enableHotkeyDesc")}>
                  <Toggle checked={settings.hotkey.enabled} onChange={(v) => { setSettings({ ...settings, hotkey: { ...settings.hotkey, enabled: v } }); setSettingsDirty(true); }} />
                </SettingRow>
                <SettingRow name={tr("shortcut")} desc={tr("shortcutDesc")}>
                  <div className="hotkey-row">
                    <label className="mini-check"><input type="checkbox" checked={settings.hotkey.ctrl} onChange={(e) => { setSettings({ ...settings, hotkey: { ...settings.hotkey, ctrl: e.target.checked } }); setSettingsDirty(true); }} /> Ctrl</label>
                    <label className="mini-check"><input type="checkbox" checked={settings.hotkey.alt} onChange={(e) => { setSettings({ ...settings, hotkey: { ...settings.hotkey, alt: e.target.checked } }); setSettingsDirty(true); }} /> Alt</label>
                    <label className="mini-check"><input type="checkbox" checked={settings.hotkey.shift} onChange={(e) => { setSettings({ ...settings, hotkey: { ...settings.hotkey, shift: e.target.checked } }); setSettingsDirty(true); }} /> Shift</label>
                    <input className="key-input" value={settings.hotkey.key} maxLength={2}
                      onChange={(e) => { setSettings({ ...settings, hotkey: { ...settings.hotkey, key: e.target.value.toUpperCase().replace(/[^A-Z0-9]/g, "").slice(0,2) } }); setSettingsDirty(true); }} />
                  </div>
                </SettingRow>
              </div>

              <div className="set-card">
                <h3 className="set-title">{tr("about")}</h3>
                <div className="about">
                  <div className="about-name">Sweep</div>
                  <div className="about-ver">Version {appVersion} · Windows</div>
                  <p className="about-desc">Open-source Windows cleaner built with Rust and Tauri. It only touches known junk locations, and it always asks first.</p>
                  <div className="about-actions">
                    <button className="btn secondary" onClick={() => void api.openSettingsFolder()}>{tr("openDataFolder")}</button>
                    <button className="btn ghost" onClick={() => void api.openUrl("https://github.com/")}>{tr("github")}</button>
                  </div>
                </div>
              </div>
            </div>

            <div className="settings-save">
              <span className="muted">{settingsDirty ? tr("unsaved") : tr("allSaved")}</span>
              <button className="btn primary" onClick={() => void handleSaveSettings()} disabled={!settingsDirty}>{tr("saveSettings")}</button>
            </div>
          </section>
        )}
      </main>

      <footer className="footer">
        <span>Sweep v{appVersion}</span>
        <span className="footer-sep">·</span>
        <span className="muted">{tr("safeByDefault")}</span>
      </footer>
    </div>
  );
}

function SettingRow({ name, desc, children }: { name: string; desc: string; children: React.ReactNode }) {
  return (
    <div className="setting-row">
      <div className="setting-text">
        <div className="setting-name">{name}</div>
        <div className="setting-desc">{desc}</div>
      </div>
      {children}
    </div>
  );
}

function Toggle({ checked, onChange }: { checked: boolean; onChange: (v: boolean) => void }) {
  return (
    <button type="button" className={`toggle ${checked ? "on" : ""}`} role="switch" aria-checked={checked} onClick={() => onChange(!checked)}>
      <span className="toggle-thumb" />
    </button>
  );
}
