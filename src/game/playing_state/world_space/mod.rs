use bevy::{math::DVec3, prelude::*};

pub mod plugin;

/// WARNING: The inner value is left public, but do not modify it.
#[derive(Resource)]
pub struct CoordRebasingOrigin(pub DVec3);

/// Don't spawn directly. Use `world_space_transf` or `world_space_transf_nontangible`.
#[derive(Component, FromTemplate)]
pub struct WorldSpaceEntity;

/// Represents objects that are only active when in an active LLC (last-level chunk).
/// This is what you usually want when adding something to the world.
///
/// Don't spawn directly. Should only be spawned with `world_space_transf`.
#[derive(Component, FromTemplate)]
pub struct TangibleObject;

/// Input should be in transform space rather than world space.
pub fn world_space_transf(t: Transform) -> impl Scene {
    bsn! {
        WorldSpaceEntity
        TangibleObject
        template_value(t)
    }
}

/// Input should be in transform space rather than world space.
///
/// Does the same thing as `world_space_transf` but without adding the `TangibleObject` tag.
pub fn world_space_transf_nontangible(t: Transform) -> impl Scene {
    bsn! {
        WorldSpaceEntity
        template_value(t)
    }
}

pub fn to_world_space(inp: Vec3, coord_rebasing_origin: &CoordRebasingOrigin) -> DVec3 {
    inp.as_dvec3() + coord_rebasing_origin.0
}

pub fn to_transf_space(inp: DVec3, coord_rebasing_origin: &CoordRebasingOrigin) -> Vec3 {
    (inp - coord_rebasing_origin.0).as_vec3()
}
