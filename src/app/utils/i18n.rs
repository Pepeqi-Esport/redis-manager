#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Indonesian,
}

impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::Indonesian];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Indonesian => "id",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "en" | "english" => Some(Self::English),
            "id" | "in" | "indonesia" | "indonesian" | "bahasa" => Some(Self::Indonesian),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Indonesian => "Indonesia",
        }
    }

    pub fn t(self) -> Texts {
        match self {
            Self::English => Texts::english(),
            Self::Indonesian => Texts::indonesian(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Texts {
    pub app_subtitle: &'static str,
    pub running: &'static str,
    pub stopped: &'static str,
    pub incomplete: &'static str,
    pub ready: &'static str,
    pub synced: &'static str,
    pub error_prefix: &'static str,

    pub service: &'static str,
    pub redis: &'static str,
    pub port: &'static str,
    pub pid: &'static str,
    pub on: &'static str,
    pub off: &'static str,
    pub runtime_missing_title: &'static str,
    pub runtime_missing_body: &'static str,

    pub live_status: &'static str,
    pub redis_status: &'static str,
    pub status_running: &'static str,
    pub status_stopped: &'static str,
    pub status_missing: &'static str,
    pub redis_port: &'static str,
    pub redis_idle: &'static str,
    pub runtime_not_found: &'static str,
    pub working: &'static str,

    pub overview: &'static str,
    pub host: &'static str,
    pub runtime: &'static str,
    pub not_found: &'static str,

    pub settings: &'static str,
    pub redis_service: &'static str,
    pub launch_on_startup: &'static str,
    pub theme_system: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub startup_hint: &'static str,
    pub check_for_updates: &'static str,
    pub checking_for_updates: &'static str,

    pub update_available: &'static str,
    pub update_ready_body: &'static str,
    pub update: &'static str,
    pub updating: &'static str,

    pub starting_redis: &'static str,
    pub stopping_redis: &'static str,
    pub enabling_autostart: &'static str,
    pub disabling_autostart: &'static str,
    pub checking_updates: &'static str,
    pub downloading_update: &'static str,
    pub redis_started: &'static str,
    pub redis_stopped: &'static str,
    pub runtime_not_found_install: &'static str,
    pub runtime_not_found_short: &'static str,
    pub autostart_enabled: &'static str,
    pub autostart_enabled_recreated: &'static str,
    pub autostart_disabled: &'static str,
    pub autostart_already_off: &'static str,
    pub up_to_date: &'static str,
    pub update_is_available: &'static str,
    pub updating_will_restart: &'static str,
    pub updating_via_installer: &'static str,
    pub extract_failed: &'static str,
    pub save_theme_failed: &'static str,
    pub save_language_failed: &'static str,
}

impl Texts {
    fn english() -> Self {
        Self {
            app_subtitle: "Local Redis control",
            running: "Running",
            stopped: "Stopped",
            incomplete: "Incomplete",
            ready: "Ready",
            synced: "Synced",
            error_prefix: "Error",

            service: "Service",
            redis: "Redis",
            port: "Port",
            pid: "PID",
            on: "On",
            off: "Off",
            runtime_missing_title: "Service",
            runtime_missing_body: "Redis runtime not found.\nEmbedded runtime failed to extract.",

            live_status: "Live status",
            redis_status: "Redis status",
            status_running: "RUNNING",
            status_stopped: "STOPPED",
            status_missing: "MISSING",
            redis_port: "Redis · Port",
            redis_idle: "Redis · Idle",
            runtime_not_found: "Runtime not found",
            working: "Working…",

            overview: "Overview",
            host: "Host",
            runtime: "Runtime",
            not_found: "Not found",

            settings: "Settings",
            redis_service: "Redis service",
            launch_on_startup: "Launch on startup",
            theme_system: "System",
            theme_light: "Light",
            theme_dark: "Dark",
            startup_hint: "Start Redis automatically after Windows startup.",
            check_for_updates: "Check for updates",
            checking_for_updates: "Checking for updates…",

            update_available: "Update {version} available",
            update_ready_body: "A newer Redis Manager build is ready to install.",
            update: "Update",
            updating: "Updating…",

            starting_redis: "Starting Redis…",
            stopping_redis: "Stopping Redis…",
            enabling_autostart: "Enabling start at login…",
            disabling_autostart: "Disabling start at login…",
            checking_updates: "Checking for updates…",
            downloading_update: "Downloading update…",
            redis_started: "Redis started successfully.",
            redis_stopped: "Redis stopped successfully.",
            runtime_not_found_install: "Redis runtime not found (runtime/redis).",
            runtime_not_found_short: "Redis runtime not found.",
            autostart_enabled: "Start at login enabled. Redis will start after Windows login.",
            autostart_enabled_recreated: "Existing entry removed and recreated. Start at login is on.",
            autostart_disabled: "Start at login disabled. Startup entry removed.",
            autostart_already_off: "Start at login already off (entry not found).",
            up_to_date: "You're up to date ({version}).",
            update_is_available: "Update {version} is available.",
            updating_will_restart: "Updating to {version}… Redis Manager will restart.",
            updating_via_installer: "Opening setup {version}… Approve UAC if prompted, then finish the installer.",
            extract_failed: "Error: failed to extract Redis runtime: {error}",
            save_theme_failed: "Error: failed to save theme: {error}",
            save_language_failed: "Error: failed to save language: {error}",
        }
    }

    fn indonesian() -> Self {
        Self {
            app_subtitle: "Kontrol Redis lokal",
            running: "Berjalan",
            stopped: "Berhenti",
            incomplete: "Tidak lengkap",
            ready: "Siap",
            synced: "Tersinkron",
            error_prefix: "Kesalahan",

            service: "Layanan",
            redis: "Redis",
            port: "Port",
            pid: "PID",
            on: "Aktif",
            off: "Nonaktif",
            runtime_missing_title: "Layanan",
            runtime_missing_body: "Runtime Redis tidak ditemukan.\nEkstraksi runtime tertanam gagal.",

            live_status: "Status langsung",
            redis_status: "Status Redis",
            status_running: "BERJALAN",
            status_stopped: "BERHENTI",
            status_missing: "HILANG",
            redis_port: "Redis · Port",
            redis_idle: "Redis · Siaga",
            runtime_not_found: "Runtime tidak ditemukan",
            working: "Memproses…",

            overview: "Ringkasan",
            host: "Host",
            runtime: "Runtime",
            not_found: "Tidak ditemukan",

            settings: "Pengaturan",
            redis_service: "Layanan Redis",
            launch_on_startup: "Jalankan saat startup",
            theme_system: "Sistem",
            theme_light: "Terang",
            theme_dark: "Gelap",
            startup_hint: "Jalankan Redis otomatis setelah Windows dimulai.",
            check_for_updates: "Periksa pembaruan",
            checking_for_updates: "Memeriksa pembaruan…",

            update_available: "Pembaruan {version} tersedia",
            update_ready_body: "Versi Redis Manager yang lebih baru siap dipasang.",
            update: "Perbarui",
            updating: "Memperbarui…",

            starting_redis: "Menjalankan Redis…",
            stopping_redis: "Menghentikan Redis…",
            enabling_autostart: "Mengaktifkan mulai saat login…",
            disabling_autostart: "Menonaktifkan mulai saat login…",
            checking_updates: "Memeriksa pembaruan…",
            downloading_update: "Mengunduh pembaruan…",
            redis_started: "Redis berhasil dijalankan.",
            redis_stopped: "Redis berhasil dihentikan.",
            runtime_not_found_install: "Runtime Redis tidak ditemukan (runtime/redis).",
            runtime_not_found_short: "Runtime Redis tidak ditemukan.",
            autostart_enabled: "Mulai saat login diaktifkan. Redis akan jalan setelah login Windows.",
            autostart_enabled_recreated: "Entri lama dihapus dan dibuat ulang. Mulai saat login aktif.",
            autostart_disabled: "Mulai saat login dinonaktifkan. Entri startup dihapus.",
            autostart_already_off: "Mulai saat login sudah nonaktif (entri tidak ditemukan).",
            up_to_date: "Anda sudah memakai versi terbaru ({version}).",
            update_is_available: "Pembaruan {version} tersedia.",
            updating_will_restart: "Memperbarui ke {version}… Redis Manager akan dimulai ulang.",
            updating_via_installer: "Membuka setup {version}… Setujui UAC jika diminta, lalu selesaikan installer.",
            extract_failed: "Kesalahan: gagal mengekstrak runtime Redis: {error}",
            save_theme_failed: "Kesalahan: gagal menyimpan tema: {error}",
            save_language_failed: "Kesalahan: gagal menyimpan bahasa: {error}",
        }
    }

    pub fn with_version(template: &str, version: &str) -> String {
        template.replace("{version}", version)
    }

    pub fn with_error(template: &str, error: &str) -> String {
        template.replace("{error}", error)
    }

    pub fn error(&self, detail: &str) -> String {
        format!("{}: {detail}", self.error_prefix)
    }
}
