import { invoke } from "@tauri-apps/api/core";
import type { AppInfo, CategoryDef, CleanResult, ScanResult, Settings } from "./types";

export const api = {
  getCategories: () => invoke<CategoryDef[]>("get_categories"),
  scan: (ids: string[]) => invoke<ScanResult>("scan_categories", { ids }),
  clean: (ids: string[]) => invoke<CleanResult>("clean_categories", { ids }),
  getSettings: () => invoke<Settings>("get_settings_cmd"),
  saveSettings: (settings: Settings) =>
    invoke<void>("apply_settings_from_frontend", { settings }),
  isAdmin: () => invoke<boolean>("is_admin"),
  getAppInfo: () => invoke<AppInfo>("get_app_info"),
  openSettingsFolder: () => invoke<void>("open_settings_folder"),
  openUrl: (url: string) => invoke<void>("open_url", { url }),
  restartAsAdmin: () => invoke<void>("restart_as_admin"),
  quit: () => invoke<void>("quit_app"),
  showMainWindow: () => invoke<void>("show_main_window"),
};
