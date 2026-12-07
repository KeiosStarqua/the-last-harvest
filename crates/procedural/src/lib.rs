//! # Harvest Engine
//!
//! Procedural asset generation for *The Last Harvest*. No image files, no
//! network: every tile is computed from a `u64` seed plus the memory state, so
//! the same farm can be rebuilt exactly, and a different corruption level is
//! the same farm remembered wrongly.
//!
//! ```
//! use harvest_engine::{GenerationContext, TextureKind};
//!
//! let ctx = GenerationContext { resolution: 64, ..Default::default() };
//! let intact = TextureKind::Wood.generate(42, &ctx);
//! let rotting = TextureKind::Wood.generate(42, &ctx.with_corruption(0.75));
//! assert_eq!(intact.width, rotting.width);
//! assert_ne!(intact, rotting);
//! ```
//!
//! Design rules:
//! - Generators are pure: seed + context in, pixels out.
//! - Every texture tiles seamlessly (noise wraps at its lattice period).
//! - Aesthetic control lives in [`palette`] ramps, not in generator code.

mod image;
mod noise;
mod palette;
mod texture;

pub use image::{PixelImage, corrupt};
pub use noise::{Rng, fbm, hash64, ridge, value_noise};
pub use palette::{DIRT, GRASS, Palette, RIFT, STONE, WOOD, grade};
pub use texture::{
    AssetGenerator, GenerationContext, RiftGenerator, Terrain, TerrainGenerator, TextureKind,
    WoodGenerator,
};
