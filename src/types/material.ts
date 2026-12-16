// Cermin dari src-tauri/src/models/material.rs — ubah keduanya bersamaan.

export interface Material {
  id: number;
  name: string;
  description: string;
  isActive: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface MaterialInput {
  name: string;
  description: string;
}
