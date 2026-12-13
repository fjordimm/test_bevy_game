use std::time::Duration;

use bevy::{
    diagnostic::{DiagnosticsStore, EntityCountDiagnosticsPlugin, FrameTimeDiagnosticsPlugin},
    prelude::*,
    time::common_conditions::on_timer,
};

use crate::game::{
    core::resources::{GlobalGuiRoot, KeyBindings},
    diagnosis::resources::LagSpikeDiag,
    gui::{
        gui_child, gui_children,
        resources::GuiThemeComputed,
        widgets::{
            button::gui_button,
            div::{GuiDivCustomStyle, GuiDivProps, GuiDivStyle, gui_div, gui_div_p},
            floating_panel::{
                GuiFloatingPanelInterface, GuiFloatingPanelProps, gui_floating_panel,
            },
            text::{GuiTextInterface, gui_text_h2, gui_text_m, gui_text_p},
        },
    },
    playing_state::{
        cheats_menu::plugin::CheatsMenuTag, tags::PrimaryCamera,
        world_space::resources::WorldSpaceEntity,
    },
};

pub struct PrimaryDebugMenuPlugin;

impl Plugin for PrimaryDebugMenuPlugin {
    fn build(&self, app: &mut App) {
        #[rustfmt::skip]
        app
            .add_systems(Update,
                spawn_primary_debug_menu
                    .run_if(run_once)
            )
            .add_systems(Update, toggle_debug_menu)
            .add_systems(Update,
                update
                    .run_if(on_timer(Duration::from_millis(100)))
            )
        ;
    }
}

#[derive(Component, FromTemplate)]
struct PrimaryDebugMenuTag;

#[derive(Component, FromTemplate)]
struct CoreSection;

#[derive(Component, FromTemplate)]
struct FpsText;

#[derive(Component, FromTemplate)]
struct LagSpikeText;

#[derive(Component, FromTemplate)]
struct EntityCountText;

#[derive(Component, FromTemplate)]
struct PlayingStateSection;

#[derive(Component, FromTemplate)]
struct TransformCountText;

#[derive(Component, FromTemplate)]
struct WorldSpaceEntityCountText;

#[derive(Component, FromTemplate)]
struct CamPositionText;

fn spawn_primary_debug_menu(
    mut commands: Commands,
    gui_root: Res<GlobalGuiRoot>,
    theme: Res<GuiThemeComputed>,
) {
    let theme_padding_main = theme.0.padding_main;

    let debug_menu = commands
        .spawn(gui_floating_panel(
            "Primary Debug Menu",
            GuiFloatingPanelProps {
                starts_active: false,
                starting_content_height: theme.0.primary_debug_menu_starting_height,
                ..default()
            },
        ))
        .insert(gui_children(move |p| {
            p.spawn(gui_div(GuiDivProps {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::FlexStart,
                div_style: GuiDivStyle::Custom(GuiDivCustomStyle {
                    gap: theme_padding_main,
                    ..default()
                }),
                expands_along_main_axis: true,
                expands_along_cross_axis: true,
                ..default()
            }))
            .insert(gui_children(move |p| {
                p.spawn((
                    CoreSection,
                    gui_div(GuiDivProps {
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::FlexStart,
                        align_items: AlignItems::FlexStart,
                        div_style: GuiDivStyle::RegularStyled,
                        expands_along_cross_axis: true,
                        ..default()
                    }),
                ))
                .insert(gui_children(move |p| {
                    p.spawn(gui_div_p()).insert(gui_children(|p| {
                        p.spawn(gui_text_p("FPS: "));
                        p.spawn((FpsText, gui_text_m("-")));
                    }));

                    p.spawn(gui_div_p()).insert(gui_children(|p| {
                        p.spawn(gui_text_p("Recent Stutter (ms): "));
                        p.spawn((LagSpikeText, gui_text_m("-")));
                    }));

                    p.spawn(gui_div_p()).insert(gui_children(|p| {
                        p.spawn(gui_text_p("Entity Count: "));
                        p.spawn((EntityCountText, gui_text_m("-")));
                    }));
                }));

                p.spawn((
                    PlayingStateSection,
                    gui_div(GuiDivProps {
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::FlexStart,
                        align_items: AlignItems::FlexStart,
                        div_style: GuiDivStyle::RegularStyled,
                        expands_along_cross_axis: true,
                        ..default()
                    }),
                ))
                .insert(gui_children(move |p| {
                    p.spawn(gui_text_h2("Playing State"));

                    p.spawn(gui_button(default()))
                        .insert(gui_child(gui_text_p("Show Cheats Menu")))
                        .observe(
                            |_: On<Pointer<Click>>,
                             mut cheats_menu_q: Query<
                                GuiFloatingPanelInterface,
                                With<CheatsMenuTag>,
                            >| {
                                cheats_menu_q.iter_mut().for_each(|mut cheats_menu| {
                                    cheats_menu.set_is_active(true);
                                });
                            },
                        );

                    p.spawn(gui_div_p()).insert(gui_children(|p| {
                        p.spawn(gui_text_p("Transform Count: "));
                        p.spawn((TransformCountText, gui_text_m("-")));
                    }));

                    p.spawn(gui_div_p()).insert(gui_children(|p| {
                        p.spawn(gui_text_p("WorldSpaceEntity Count: "));
                        p.spawn((WorldSpaceEntityCountText, gui_text_m("-")));
                    }));

                    p.spawn(gui_div_p()).insert(gui_children(|p| {
                        p.spawn(gui_text_p("Cam Position: "));
                        p.spawn((CamPositionText, gui_text_m("-")));
                    }));
                }));
            }));
        }))
        .insert(PrimaryDebugMenuTag)
        .insert(ZIndex(4000))
        .id();

    commands.entity(gui_root.0).add_child(debug_menu);
}

fn toggle_debug_menu(
    keys: Res<ButtonInput<KeyCode>>,
    key_bindings: Res<KeyBindings>,
    mut debug_menu_q: Query<GuiFloatingPanelInterface, With<PrimaryDebugMenuTag>>,
) {
    if keys.just_pressed(key_bindings.toggle_debug_menu) {
        debug_menu_q.iter_mut().for_each(|mut debug_menu| {
            debug_menu.set_is_active(!debug_menu.is_active());
        });
    }
}

fn update(
    diagnostics: Res<DiagnosticsStore>,
    mut fps_text: Query<
        GuiTextInterface,
        (
            With<FpsText>,
            Without<LagSpikeText>,
            Without<EntityCountText>,
            Without<TransformCountText>,
            Without<WorldSpaceEntityCountText>,
            Without<CamPositionText>,
        ),
    >,
    mut lag_spike_text: Query<
        GuiTextInterface,
        (
            With<LagSpikeText>,
            Without<FpsText>,
            Without<EntityCountText>,
            Without<TransformCountText>,
            Without<WorldSpaceEntityCountText>,
            Without<CamPositionText>,
        ),
    >,
    lag_spike_diag: Res<LagSpikeDiag>,
    mut entity_count_text: Query<
        GuiTextInterface,
        (
            With<EntityCountText>,
            Without<FpsText>,
            Without<LagSpikeText>,
            Without<TransformCountText>,
            Without<WorldSpaceEntityCountText>,
            Without<CamPositionText>,
        ),
    >,
    mut transform_count_text: Query<
        GuiTextInterface,
        (
            With<TransformCountText>,
            Without<FpsText>,
            Without<LagSpikeText>,
            Without<EntityCountText>,
            Without<WorldSpaceEntityCountText>,
            Without<CamPositionText>,
        ),
    >,
    transform_q: Query<(), With<Transform>>,
    mut world_space_entity_count_text: Query<
        GuiTextInterface,
        (
            With<WorldSpaceEntityCountText>,
            Without<FpsText>,
            Without<LagSpikeText>,
            Without<EntityCountText>,
            Without<TransformCountText>,
            Without<CamPositionText>,
        ),
    >,
    world_space_entity_q: Query<(), With<WorldSpaceEntity>>,
    mut cam_position_text: Query<
        GuiTextInterface,
        (
            With<CamPositionText>,
            Without<FpsText>,
            Without<LagSpikeText>,
            Without<EntityCountText>,
            Without<TransformCountText>,
            Without<WorldSpaceEntityCountText>,
        ),
    >,
    camera_q: Option<Single<&Transform, With<PrimaryCamera>>>,
) {
    fps_text.iter_mut().for_each(|mut text| {
        text.set_content(
            match diagnostics.get_measurement(&FrameTimeDiagnosticsPlugin::FPS) {
                None => String::from("-"),
                Some(measurement) => (measurement.value as i32).to_string(),
            },
        );
    });

    lag_spike_text.iter_mut().for_each(|mut text| {
        text.set_content(format!("{}", lag_spike_diag.0));
    });

    entity_count_text.iter_mut().for_each(|mut text| {
        text.set_content(
            match diagnostics.get_measurement(&EntityCountDiagnosticsPlugin::ENTITY_COUNT) {
                None => String::from("-"),
                Some(measurement) => (measurement.value as i32).to_string(),
            },
        );
    });

    transform_count_text.iter_mut().for_each(|mut text| {
        text.set_content(transform_q.iter().count().to_string());
    });

    world_space_entity_count_text
        .iter_mut()
        .for_each(|mut text| {
            text.set_content(world_space_entity_q.iter().count().to_string());
        });

    if let Some(camera_transf) = camera_q {
        cam_position_text.iter_mut().for_each(|mut text| {
            let t = camera_transf.translation;
            text.set_content(format!("{:.2}, {:.2}, {:.2}", t.x, t.y, t.z));
        });
    } else {
        cam_position_text.iter_mut().for_each(|mut text| {
            text.set_content(String::from("-"));
        });
    }
}
