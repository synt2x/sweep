export type Lang = "en" | "ru" | "uk" | "de" | "es" | "fr" | "pt" | "pl" | "tr" | "zh" | "ja" | "ko";

export const LANGS: { id: Lang; label: string }[] = [
  { id: "en", label: "English" },
  { id: "ru", label: "Русский" },
  { id: "uk", label: "Українська" },
  { id: "de", label: "Deutsch" },
  { id: "es", label: "Español" },
  { id: "fr", label: "Français" },
  { id: "pt", label: "Português" },
  { id: "pl", label: "Polski" },
  { id: "tr", label: "Türkçe" },
  { id: "zh", label: "中文" },
  { id: "ja", label: "日本語" },
  { id: "ko", label: "한국어" },
];

type Dict = Record<string, string>;
const en: Dict = {
  clean: "Clean", settings: "Settings", admin: "Admin", standard: "Standard", elevate: "Elevate",
  windowsCleanup: "Windows cleanup", heroTitleA: "Your PC could use", heroTitleB: "a sweep.",
  heroSub: "Scan safely, see what's taking space, then clean only what you choose. No surprises.",
  analyze: "Analyze", scanning: "Scanning...", cleanSelected: "Clean selected", recommended: "Recommended",
  found: "Found", freed: "Freed", selected: "Selected", mode: "Mode", ready: "Ready", cleaning: "Cleaning",
  runAnalyze: "Run analyze", nothingCleaned: "Nothing cleaned yet", categoriesToInclude: "categories to include",
  statusReady: "Ready to scan", statusFound: "found",
  categories: "Categories", categoriesSub: "Choose what to include. Everything is off-limits until you confirm.",
  all: "All", none: "None",
  confirmTitle: "Clean {n} categories?", confirmBody: "Files will be permanently removed. Locked files are skipped.",
  cancel: "Cancel", yesClean: "Yes, clean now",
  settingsTitle: "Make it yours.", settingsSub: "A few sensible options. No dark patterns.",
  preferences: "Preferences", general: "General",
  startWithSystem: "Start with system", startWithSystemDesc: "Launch Sweep quietly when you sign in.",
  startMinimized: "Start minimized to tray", startMinimizedDesc: "Keep it out of the way on startup.",
  closeToTray: "Close to tray", closeToTrayDesc: "Closing the window keeps Sweep running in the tray.",
  autoCleanup: "Automatic cleanup", autoCleanupDesc: "Run the recommended cleanup automatically in the background.",
  autoCleanupToggle: "Clean on a schedule",
  interval: "Interval", intervalDesc: "How often to run automatic cleanup.",
  everyMin: "Every {n} min", everyHr: "Every {n} hr",
  hotkey: "Global hotkey", enableHotkey: "Enable hotkey", enableHotkeyDesc: "Bring Sweep to front from anywhere.",
  shortcut: "Shortcut", shortcutDesc: "Modifier keys + a letter.",
  about: "About", aboutDesc: "Sweep is a fast, open-source system cleaner built with Rust and Tauri. It scans known junk locations, shows what it finds, and removes only what you approve.",
  openDataFolder: "Open data folder", github: "GitHub",
  saveSettings: "Save settings", unsaved: "Unsaved changes", allSaved: "All changes saved",
  language: "Language", languageDesc: "Choose interface language.",
  safeByDefault: "Safe by default. Nothing removed without confirmation.",
  adminMode: "Administrator", standardMode: "Standard user",
  foundSummary: "{bytes} in {files} files", freedSummary: "Freed {bytes}. {deleted} items removed, {skipped} skipped.",
  scanFound: "Found {bytes} in {files} files.",
};

const ru: Dict = {
  ...en,
  clean: "Очистка", settings: "Настройки", admin: "Админ", standard: "Обычный", elevate: "Права админа",
  windowsCleanup: "Очистка системы", heroTitleA: "Вашему ПК не помешает", heroTitleB: "чистка.",
  heroSub: "Сначала анализ, потом очистка — только того, что выберете. Без сюрпризов.",
  analyze: "Анализ", scanning: "Сканирование...", cleanSelected: "Очистить выбранное", recommended: "Рекомендуемое",
  found: "Найдено", freed: "Освобождено", selected: "Выбрано", mode: "Режим", ready: "Готово", cleaning: "Очистка",
  runAnalyze: "Запустите анализ", nothingCleaned: "Ещё ничего не очищено", categoriesToInclude: "категорий выбрано",
  statusReady: "готово к сканированию", statusFound: "найдено",
  categories: "Категории", categoriesSub: "Выберите, что очищать. Ничего не удаляется без подтверждения.",
  all: "Все", none: "Ничего",
  confirmTitle: "Очистить {n} категорий?", confirmBody: "Файлы будут удалены безвозвратно. Занятые файлы будут пропущены.",
  cancel: "Отмена", yesClean: "Да, очистить",
  settingsTitle: "Настройте под себя.", settingsSub: "Только нужные опции. Без лишнего.",
  preferences: "Параметры", general: "Общие",
  startWithSystem: "Запускать с системой", startWithSystemDesc: "Тихо запускать Sweep при входе в систему.",
  startMinimized: "Запускать в трее", startMinimizedDesc: "Не показывать окно при запуске.",
  closeToTray: "Сворачивать в трей", closeToTrayDesc: "При закрытии окна Sweep остаётся в трее.",
  autoCleanup: "Автоочистка", autoCleanupDesc: "Автоматически запускать рекомендуемую очистку в фоне.",
  autoCleanupToggle: "Очищать по расписанию",
  interval: "Интервал", intervalDesc: "Как часто запускать автоочистку.",
  everyMin: "Каждые {n} мин", everyHr: "Каждые {n} ч",
  hotkey: "Горячая клавиша", enableHotkey: "Включить хоткей", enableHotkeyDesc: "Открывать Sweep из любого места.",
  shortcut: "Сочетание", shortcutDesc: "Клавиши-модификаторы + буква.",
  about: "О программе", aboutDesc: "Открытый очиститель на Rust и Tauri. Работает только с известными мусорными папками и всегда спрашивает перед удалением.",
  openDataFolder: "Папка данных", github: "GitHub",
  saveSettings: "Сохранить", unsaved: "Есть несохранённые изменения", allSaved: "Изменения сохранены",
  language: "Язык", languageDesc: "Выберите язык интерфейса.",
  safeByDefault: "Безопасно по умолчанию. Ничего не удаляется без подтверждения.",
  adminMode: "Администратор", standardMode: "Обычный пользователь",
  foundSummary: "{bytes} в {files} файлах", freedSummary: "Освобождено {bytes}. Удалено {deleted}, пропущено {skipped}.",
  scanFound: "Найдено {bytes} в {files} файлах.",
};

const uk: Dict = { ...en, clean: "Очищення", settings: "Налаштування", analyze: "Аналіз", scanning: "Сканування...", cleanSelected: "Очистити вибране", recommended: "Рекомендоване", found: "Знайдено", freed: "Звільнено", selected: "Вибрано", mode: "Режим", ready: "Готово", cleaning: "Очищення", categories: "Категорії", all: "Усі", none: "Нічого", cancel: "Скасувати", yesClean: "Так, очистити", saveSettings: "Зберегти", language: "Мова", languageDesc: "Оберіть мову інтерфейсу.", preferences: "Параметри", general: "Загальні", about: "Про програму", heroTitleA: "Вашому ПК стане легше", heroTitleB: "після очищення.", heroSub: "Спочатку аналіз, потім очищення — лише того, що ви оберете.", safeByDefault: "Безпечно за замовчуванням. Нічого не видаляється без підтвердження." };
const de: Dict = { ...en, clean: "Bereinigen", settings: "Einstellungen", analyze: "Analysieren", scanning: "Wird gescannt...", cleanSelected: "Ausgewählte bereinigen", recommended: "Empfohlen", found: "Gefunden", freed: "Freigegeben", selected: "Ausgewählt", mode: "Modus", ready: "Bereit", cleaning: "Bereinigung", categories: "Kategorien", all: "Alle", none: "Keine", cancel: "Abbrechen", yesClean: "Ja, bereinigen", saveSettings: "Speichern", language: "Sprache", languageDesc: "Sprache der Oberfläche wählen.", preferences: "Einstellungen", general: "Allgemein", about: "Über", heroTitleA: "Ihr PC braucht", heroTitleB: "eine Reinigung.", heroSub: "Erst analysieren, dann nur das bereinigen, was Sie auswählen.", safeByDefault: "Standardmäßig sicher. Nichts wird ohne Bestätigung gelöscht." };
const es: Dict = { ...en, clean: "Limpiar", settings: "Ajustes", analyze: "Analizar", scanning: "Analizando...", cleanSelected: "Limpiar selección", recommended: "Recomendado", found: "Encontrado", freed: "Liberado", selected: "Seleccionado", mode: "Modo", ready: "Listo", cleaning: "Limpiando", categories: "Categorías", all: "Todo", none: "Nada", cancel: "Cancelar", yesClean: "Sí, limpiar", saveSettings: "Guardar", language: "Idioma", languageDesc: "Elige el idioma de la interfaz.", preferences: "Preferencias", general: "General", about: "Acerca de", heroTitleA: "Tu PC necesita", heroTitleB: "una limpieza.", heroSub: "Analiza primero y limpia solo lo que elijas.", safeByDefault: "Seguro por defecto. Nada se elimina sin confirmación." };
const fr: Dict = { ...en, clean: "Nettoyer", settings: "Paramètres", analyze: "Analyser", scanning: "Analyse...", cleanSelected: "Nettoyer la sélection", recommended: "Recommandé", found: "Trouvé", freed: "Libéré", selected: "Sélectionné", mode: "Mode", ready: "Prêt", cleaning: "Nettoyage", categories: "Catégories", all: "Tout", none: "Aucun", cancel: "Annuler", yesClean: "Oui, nettoyer", saveSettings: "Enregistrer", language: "Langue", languageDesc: "Choisissez la langue de l'interface.", preferences: "Préférences", general: "Général", about: "À propos", heroTitleA: "Votre PC a besoin", heroTitleB: "d'un nettoyage.", heroSub: "Analysez d'abord, puis nettoyez uniquement ce que vous choisissez.", safeByDefault: "Sûr par défaut. Rien n'est supprimé sans confirmation." };
const pt: Dict = { ...en, clean: "Limpar", settings: "Configurações", analyze: "Analisar", scanning: "Analisando...", cleanSelected: "Limpar selecionados", recommended: "Recomendado", found: "Encontrado", freed: "Liberado", selected: "Selecionado", mode: "Modo", ready: "Pronto", cleaning: "Limpando", categories: "Categorias", all: "Tudo", none: "Nada", cancel: "Cancelar", yesClean: "Sim, limpar", saveSettings: "Salvar", language: "Idioma", languageDesc: "Escolha o idioma da interface.", preferences: "Preferências", general: "Geral", about: "Sobre", heroTitleA: "Seu PC precisa de", heroTitleB: "uma limpeza.", heroSub: "Analise primeiro e limpe apenas o que escolher.", safeByDefault: "Seguro por padrão. Nada é removido sem confirmação." };
const pl: Dict = { ...en, clean: "Czyszczenie", settings: "Ustawienia", analyze: "Analizuj", scanning: "Skanowanie...", cleanSelected: "Wyczyść zaznaczone", recommended: "Zalecane", found: "Znaleziono", freed: "Zwolniono", selected: "Wybrane", mode: "Tryb", ready: "Gotowy", cleaning: "Czyszczenie", categories: "Kategorie", all: "Wszystko", none: "Nic", cancel: "Anuluj", yesClean: "Tak, wyczyść", saveSettings: "Zapisz", language: "Język", languageDesc: "Wybierz język interfejsu.", preferences: "Preferencje", general: "Ogólne", about: "O programie", heroTitleA: "Twój PC potrzebuje", heroTitleB: "czyszczenia.", heroSub: "Najpierw analizuj, potem wyczyść tylko to, co wybierzesz.", safeByDefault: "Bezpiecznie domyślnie. Nic nie jest usuwane bez potwierdzenia." };
const tr: Dict = { ...en, clean: "Temizle", settings: "Ayarlar", analyze: "Analiz et", scanning: "Taranıyor...", cleanSelected: "Seçilenleri temizle", recommended: "Önerilen", found: "Bulunan", freed: "Boşaltılan", selected: "Seçili", mode: "Mod", ready: "Hazır", cleaning: "Temizleniyor", categories: "Kategoriler", all: "Tümü", none: "Hiçbiri", cancel: "İptal", yesClean: "Evet, temizle", saveSettings: "Kaydet", language: "Dil", languageDesc: "Arayüz dilini seçin.", preferences: "Tercihler", general: "Genel", about: "Hakkında", heroTitleA: "Bilgisayarın", heroTitleB: "temizliğe ihtiyaç duyuyor.", heroSub: "Önce analiz edin, sonra yalnızca seçtiklerinizi temizleyin.", safeByDefault: "Varsayılan olarak güvenli. Onay olmadan hiçbir şey silinmez." };
const zh: Dict = { ...en, clean: "清理", settings: "设置", analyze: "分析", scanning: "扫描中...", cleanSelected: "清理所选", recommended: "推荐", found: "发现", freed: "已释放", selected: "已选择", mode: "模式", ready: "就绪", cleaning: "清理中", categories: "类别", all: "全选", none: "全不选", cancel: "取消", yesClean: "确认清理", saveSettings: "保存设置", language: "语言", languageDesc: "选择界面语言。", preferences: "偏好设置", general: "通用", about: "关于", heroTitleA: "你的电脑需要", heroTitleB: "清理一下。", heroSub: "先分析，再只清理你选择的内容。不会有意外。", safeByDefault: "默认安全。未经确认不会删除任何内容。" };
const ja: Dict = { ...en, clean: "クリーン", settings: "設定", analyze: "分析", scanning: "スキャン中...", cleanSelected: "選択項目を削除", recommended: "おすすめ", found: "検出", freed: "解放済み", selected: "選択済み", mode: "モード", ready: "準備完了", cleaning: "削除中", categories: "カテゴリ", all: "すべて", none: "なし", cancel: "キャンセル", yesClean: "削除する", saveSettings: "保存", language: "言語", languageDesc: "表示言語を選択します。", preferences: "設定", general: "一般", about: "情報", heroTitleA: "PCを", heroTitleB: "きれいにしましょう。", heroSub: "まず分析し、選んだものだけを安全に削除します。", safeByDefault: "安全第一。確認なしに削除はしません。" };
const ko: Dict = { ...en, clean: "정리", settings: "설정", analyze: "분석", scanning: "스캔 중...", cleanSelected: "선택 항목 정리", recommended: "권장", found: "발견", freed: "확보됨", selected: "선택됨", mode: "모드", ready: "준비됨", cleaning: "정리 중", categories: "카테고리", all: "전체", none: "없음", cancel: "취소", yesClean: "정리하기", saveSettings: "저장", language: "언어", languageDesc: "인터페이스 언어를 선택하세요.", preferences: "환경설정", general: "일반", about: "정보", heroTitleA: "PC를", heroTitleB: "깨끗하게.", heroSub: "먼저 분석하고, 선택한 항목만 안전하게 정리합니다.", safeByDefault: "기본적으로 안전합니다. 확인 없이 삭제하지 않습니다." };

const dicts: Record<Lang, Dict> = { en, ru, uk, de, es, fr, pt, pl, tr, zh, ja, ko };

export function t(lang: Lang, key: string, vars?: Record<string, string | number>): string {
  const d = dicts[lang] || en;
  let s = d[key] ?? en[key] ?? key;
  if (vars) {
    for (const [k, v] of Object.entries(vars)) s = s.replace(`{${k}}`, String(v));
  }
  return s;
}

export function detectLang(): Lang {
  const saved = localStorage.getItem("sweep_lang");
  if (saved && dicts[saved as Lang]) return saved as Lang;
  const n = navigator.language.toLowerCase();
  if (n.startsWith("ru")) return "ru";
  if (n.startsWith("uk")) return "uk";
  if (n.startsWith("de")) return "de";
  if (n.startsWith("es")) return "es";
  if (n.startsWith("fr")) return "fr";
  if (n.startsWith("pt")) return "pt";
  if (n.startsWith("pl")) return "pl";
  if (n.startsWith("tr")) return "tr";
  if (n.startsWith("zh")) return "zh";
  if (n.startsWith("ja")) return "ja";
  if (n.startsWith("ko")) return "ko";
  return "en";
}
