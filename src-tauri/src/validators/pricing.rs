use rust_decimal::Decimal;

use crate::error::AppError;
use crate::models::pricing::MaterialQuoteRequest;
use crate::validators::decimal::{parse_length, parse_quantity};
use crate::validators::width_option::MAX_MATERIAL_WIDTH_M;

/// Panjang banner terbesar yang diterima (meter).
pub const MAX_BANNER_LENGTH_M: i64 = 1_000;

/// Ukuran banner hasil parsing: (panjang, lebar, jumlah PCS).
/// Batas "lebar banner ≤ lebar bahan" dicek engine karena butuh data bahan.
pub fn validate_quote_request(
    req: &MaterialQuoteRequest,
) -> Result<(Decimal, Decimal, u32), AppError> {
    Ok((
        parse_length(
            "Panjang banner",
            &req.banner_length_m,
            Decimal::from(MAX_BANNER_LENGTH_M),
        )?,
        parse_length(
            "Lebar banner",
            &req.banner_width_m,
            Decimal::from(MAX_MATERIAL_WIDTH_M),
        )?,
        parse_quantity("Jumlah PCS", &req.quantity)?,
    ))
}
