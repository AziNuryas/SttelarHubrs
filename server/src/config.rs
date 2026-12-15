//! Konfigurasi server dari environment. Tidak ada secret hardcoded.
//! `Debug` disengaja direduksi: hanya boolean "terisi", bukan nilai secret.

use std::fmt;

#[derive(Clone, PartialEq)]
pub struct Config {
    pub port: u16,
    pub database_url: Option<String>,
    pub supabase_url: Option<String>,
    pub supabase_anon_key: Option<String>,
    /// Secret HS256 lama. Proyek Supabase baru memakai RS256+JWKS
    /// (dari `supabase_url`) — isi ini hanya bila proyek masih HS256.
    pub supabase_jwt_secret: Option<String>,
    /// Service-role key (server saja) untuk Supabase Storage upload.
    pub supabase_service_role_key: Option<String>,
    pub nasa_api_key: Option<String>,
    pub deepl_api_key: Option<String>,
    /// Origin yang diizinkan CORS (dari `CORS_ORIGIN`, pisah koma).
    pub cors_origins: Vec<String>,
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("port", &self.port)
            .field("database_url_set", &self.database_url.is_some())
            .field("supabase_url_set", &self.supabase_url.is_some())
            .field("supabase_anon_key_set", &self.supabase_anon_key.is_some())
            .field(
                "supabase_jwt_secret_set",
                &self.supabase_jwt_secret.is_some(),
            )
            .field(
                "supabase_service_role_key_set",
                &self.supabase_service_role_key.is_some(),
            )
            .field("nasa_api_key_set", &self.nasa_api_key.is_some())
            .field("deepl_api_key_set", &self.deepl_api_key.is_some())
            .finish()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: 8080,
            database_url: None,
            supabase_url: None,
            supabase_anon_key: None,
            supabase_jwt_secret: None,
            supabase_service_role_key: None,
            nasa_api_key: None,
            deepl_api_key: None,
            cors_origins: vec![
                "http://localhost:8081".to_string(),
                "http://localhost:8080".to_string(),
                "http://localhost:3000".to_string(),
                "http://127.0.0.1:8081".to_string(),
                "http://127.0.0.1:8080".to_string(),
            ],
        }
    }
}

impl Config {
    pub fn from_env() -> Self {
        Self::from_getter(|key| std::env::var(key).ok())
    }

    /// Getter dipisah agar bisa diuji tanpa menyentuh env proses.
    pub fn from_getter(get: impl Fn(&str) -> Option<String>) -> Self {
        let port = get("PORT")
            .and_then(|v| v.trim().parse::<u16>().ok())
            .unwrap_or(8080);
        let defaults = Self::default();
        Self {
            port,
            database_url: get("DATABASE_URL"),
            supabase_url: get("SUPABASE_URL"),
            supabase_anon_key: get("SUPABASE_ANON_KEY"),
            supabase_jwt_secret: get("SUPABASE_JWT_SECRET"),
            supabase_service_role_key: get("SUPABASE_SERVICE_ROLE_KEY"),
            nasa_api_key: get("NASA_API_KEY"),
            deepl_api_key: get("DEEPL_API_KEY"),
            cors_origins: get("CORS_ORIGIN")
                .map(|v| {
                    v.split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or(defaults.cors_origins),
        }
    }

    #[allow(dead_code)] // Dipakai handler DB mulai Phase 4.
    pub fn has_database(&self) -> bool {
        self.database_url.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn from_getter_reads_port_and_presence() {
        let vars: HashMap<&str, &str> = [
            ("PORT", "18080"),
            ("DATABASE_URL", "postgres://example/db"),
            ("NASA_API_KEY", "secret-should-never-print"),
        ]
        .into_iter()
        .collect();
        let cfg = Config::from_getter(|k| vars.get(k).map(|v| v.to_string()));
        assert_eq!(cfg.port, 18080);
        assert!(cfg.has_database());
        assert!(cfg.supabase_url.is_none());
        let debug = format!("{cfg:?}");
        assert!(!debug.contains("secret-should-never-print"));
        assert!(!debug.contains("postgres://example/db"));
    }

    #[test]
    fn from_getter_defaults_port_8080() {
        let cfg = Config::from_getter(|_| None);
        assert_eq!(cfg.port, 8080);
        assert!(!cfg.has_database());
    }
}
