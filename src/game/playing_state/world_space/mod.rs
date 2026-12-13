use bevy::{math::DVec3, prelude::*};

use crate::game::playing_state::world_space::resources::{TangibleObject, WorldSpaceEntity};

pub mod plugin;
pub mod resources;

/// WARNING: The inner value is left public, but do not modify it.
#[derive(Resource)]
pub struct CoordRebasingOrigin(pub DVec3);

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
#[allow(unused)]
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
