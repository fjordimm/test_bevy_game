use bevy_ecs::{component::Component, template::FromTemplate};

/// Don't spawn directly. Use `world_space_transf` or `world_space_transf_nontangible`.
#[derive(Component, FromTemplate)]
pub struct WorldSpaceEntity;

/// Represents objects that are only active when in an active LLC (last-level chunk).
/// This is what you usually want when adding something to the world.
///
/// Don't spawn directly. Should only be spawned with `world_space_transf`.
#[derive(Component, FromTemplate)]
pub struct TangibleObject;
