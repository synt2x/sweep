export type RiskLevel = "safe" | "moderate" | "advanced";

export interface CategoryDef {
  id: string;
  name: string;
  description: string;
  risk: RiskLevel;
  admin: boolean;
  defaultOn: boolean;
}

export interface CategoryReport {
  id: string;
  name: string;
  bytesFound: number;
  bytesFreed: number;
  filesFound: number;
  filesDeleted: number;
  skipped: number;
  errors: string[];
  note?: string | null;
}

export interface ScanResult {
  categories: CategoryReport[];
  totalBytes: number;
  totalFiles: number;
}

export interface CleanResult {
  categories: CategoryReport[];
  totalFreed: number;
  totalDeleted: number;
  totalSkipped: number;
}

export interface ProgressEvent {
  phase: "scan" | "clean";
  current: number;
  total: number;
  categoryId: string;
  categoryName: string;
  message: string;
}

export interface HotkeySettings {
  enabled: boolean;
  ctrl: boolean;
  alt: boolean;
  shift: boolean;
  key: string;
}

export interface Settings {
  autoStart: boolean;
  autoCleanEnabled: boolean;
  autoCleanMinutes: number;
  hotkey: HotkeySettings;
  minimizeToTray: boolean;
  closeToTray: boolean;
  startMinimized: boolean;
  selectedCategories: string[] | null;
}

export interface AppInfo {
  name: string;
  version: string;
  os: string;
  arch: string;
}
