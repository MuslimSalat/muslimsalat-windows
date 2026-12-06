//! The app's fixed addresses and switches (SPEC §2, §7, §8).

/// This app's own identification key. It ships inside the app; sent as `X-API-Key`.
/// Rotating it means changing `000042_muslimsalat_app_keys.up.sql` as well.
pub const API_KEY: &str = "ms_windows_2d98cb1455a4e18479b70371ec7f8b6d";
pub const API_BASE: &str = "https://muslimsalat.com";
/// The key of this app in `/api/apps.json`.
pub const PLATFORM: &str = "windows";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// One switch for everything about supporting the project (SPEC §8).
pub const SUPPORT_ENABLED: bool = true;
pub const DONATE_URL: &str = "https://docs.globalquran.com/donate/";
pub const PRIVACY_URL: &str = "https://muslimsalat.com/privacy";
pub const SITE_URL: &str = "https://muslimsalat.com/";

/// Later than this after its time, an alert is not sounded: it is only reported (task rule).
pub const LATE_LIMIT_SECONDS: i64 = 120;
/// A missed prayer older than this is not worth a notice.
pub const MISSED_LIMIT_HOURS: i64 = 12;
/// With automatic location, a move beyond this fetches the new place's mosque (SPEC §2).
pub const MOVE_REFETCH_KM: f64 = 5.0;
/// The next month is fetched when this many days or fewer remain in the current one.
pub const NEXT_MONTH_DAYS: u32 = 7;
