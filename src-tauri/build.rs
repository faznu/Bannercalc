fn main() {
    // `sqlx::migrate!` menanam file migrasi saat compile: build ulang bila folder migrasi berubah.
    println!("cargo:rerun-if-changed=migrations");
    tauri_build::build()
}
