mod commands;
mod database;
mod engine;
mod error;
mod export;
mod models;
mod validators;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        // Log ke stdout dan ke file di folder log aplikasi (Windows: %LOCALAPPDATA%\com.bannercalc.desktop\logs).
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        // Hanya dipakai dari Rust (export laporan); tidak ada izin dialog untuk webview.
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let path = app.path().app_local_data_dir()?.join("bannercalc.db");
            // Pemulihan yang dikonfirmasi diterapkan sebelum database dibuka. Bila gagal, database
            // lama tetap dipakai dan halaman Backup menampilkan bahwa pemulihan tertunda.
            let restored = database::backup::apply_pending_restore(&path)
                .inspect_err(|e| log::error!("Pemulihan backup gagal diterapkan: {e}"))
                .unwrap_or(false);
            let db = tauri::async_runtime::block_on(database::Database::open(&path))
                .inspect_err(|e| log::error!("Gagal membuka database {}: {e}", path.display()))?;
            log::info!("Database siap: {}", path.display());
            if restored {
                tauri::async_runtime::block_on(database::backup::mark_restored(&db.pool))?;
                log::info!("Database dipulihkan dari backup.");
            }
            let (pool, db_path) = (db.pool.clone(), db.path.clone());
            tauri::async_runtime::spawn(async move {
                match database::backup::auto_backup(&pool, &db_path).await {
                    Ok(Some(p)) => log::info!("Backup otomatis: {}", p.display()),
                    Ok(None) => {}
                    Err(e) => log::error!("Backup otomatis gagal: {e}"),
                }
            });
            app.manage(db);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::get_system_status,
            commands::materials::list_materials,
            commands::materials::create_material,
            commands::materials::update_material,
            commands::materials::set_material_active,
            commands::width_options::list_width_options,
            commands::width_options::create_width_option,
            commands::width_options::update_width_option,
            commands::width_options::set_width_option_active,
            commands::pricing::quote_material,
            commands::finishing_types::list_finishing_types,
            commands::finishing_types::create_finishing_type,
            commands::finishing_types::update_finishing_type,
            commands::finishing_types::set_finishing_type_active,
            commands::pricing::quote_item,
            commands::order_quote::quote_order,
            commands::orders::save_order,
            commands::orders::list_orders,
            commands::orders::get_order,
            commands::orders::cancel_order,
            commands::inventory::inventory_overview,
            commands::inventory::width_inventory,
            commands::inventory::record_roll_purchase,
            commands::reports::profit_report,
            commands::reports::export_profit_report,
            commands::backup::backup_overview,
            commands::backup::backup_database,
            commands::backup::stage_restore,
            commands::backup::cancel_restore,
            commands::backup::commit_restore,
        ])
        .run(tauri::generate_context!())
        .expect("BannerCalc gagal dijalankan");
}
