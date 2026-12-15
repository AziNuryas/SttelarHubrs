//! Akses database opsional (fondasi Phase 2).
//! Tanpa `DATABASE_URL`, server tetap hidup (hanya `/health` & guard auth) —
//! sama seperti perilaku route lama tanpa service-role key. Dengan URL,
//! pool dibuat dan migration di `../migrations` diterapkan sekali.

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tracing::{info, warn};

use crate::config::Config;

pub async fn connect_optional(config: &Config) -> Option<PgPool> {
    let url = config.database_url.as_deref()?;
    let pool = match PgPoolOptions::new()
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(url)
        .await
    {
        Ok(pool) => pool,
        Err(e) => {
            warn!(error = %e, "koneksi DATABASE_URL gagal; jalan tanpa DB");
            return None;
        }
    };

    match sqlx::migrate!("../migrations").run(&pool).await {
        Ok(()) => info!("database terhubung, migration diterapkan"),
        Err(e) => {
            warn!(error = %e, "migration gagal; lanjut tanpa menerapkan");
            return None;
        }
    }
    Some(pool)
}
