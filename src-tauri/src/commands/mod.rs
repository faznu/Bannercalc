//! Lapisan IPC: command tipis yang memanggil validators → database/engine. Tidak ada logika bisnis di sini.

pub mod backup;
mod dialog;
pub mod finishing_types;
pub mod inventory;
pub mod materials;
pub mod order_quote;
pub mod orders;
pub mod pricing;
pub mod reports;
pub mod system;
pub mod width_options;
