use bevy_ecs::{component::Component, template::FromTemplate};

pub mod plugin;
pub mod resources;

#[derive(Component, FromTemplate)]
pub struct PlayerBody;
