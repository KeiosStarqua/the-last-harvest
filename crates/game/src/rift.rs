//! Custom material for the rift shader.

use bevy::{
    prelude::*, reflect::TypePath, render::render_resource::AsBindGroup, shader::ShaderRef,
};

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct RiftMaterial {
    /// x: seed, y: corruption, z: intensity, w: unused
    #[uniform(0)]
    pub params: Vec4,
}

impl Material for RiftMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/rift.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}
