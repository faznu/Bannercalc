use serde::{Deserialize, Serialize};

// Cermin src/types/material.ts — ubah keduanya bersamaan.

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Material {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Data yang boleh diisi operator saat menambah/mengedit material.
#[derive(Debug, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MaterialInput {
    pub name: String,
    #[serde(default)]
    pub description: String,
}
