use egui::{CentralPanel, Context, SidePanel, vec2};

use crate::{
    state::FrapiState,
    ui::{
        page::client::{
            entity_details::EntityDetails,
            entity_list::EntityList,
            entity_log::EntityLog,
            widget::{
                builder::build_right_panel_toggle_button, invisible_spacer,
                panel_center_frame_surface, panel_frame_surface,
            },
        },
        theme::FrapiTheme,
    },
};

mod entity_details;
mod entity_list;
mod entity_log;
mod widget;

pub struct ClientPage {
    entity_list: EntityList,
    entity_details: EntityDetails,
    entity_log: EntityLog,
}

impl ClientPage {
    pub fn new() -> Self {
        Self {
            entity_list: EntityList::new(),
            entity_details: EntityDetails::new(),
            entity_log: EntityLog::new(),
        }
    }

    pub fn update(&mut self, ctx: &Context, state: &mut FrapiState, theme: &mut FrapiTheme) {
        SidePanel::left("entity-list")
            .frame(panel_frame_surface(theme))
            .min_width(200.)
            .default_width(200.)
            .max_width(ctx.available_rect().size().x / 2.)
            .show(ctx, |ui| {
                invisible_spacer(ui);
                self.entity_list.update(ui, state, theme);
            });

        if state.data().client().right_panel_is_visible() {
            SidePanel::right("entity-log")
                .frame(panel_frame_surface(theme))
                .min_width(250.)
                .default_width(250.)
                .max_width(ctx.available_rect().size().x / 2.)
                .show(ctx, |ui| {
                    invisible_spacer(ui);
                    self.entity_log.update(ui, state, theme);
                });
        } else {
            SidePanel::right("entity-log")
                .frame(panel_frame_surface(theme))
                .min_width(20.)
                .default_width(20.)
                .resizable(false)
                .show(ctx, |ui| {
                    if ui
                        .add_sized(
                            vec2(20., 20.),
                            build_right_panel_toggle_button(
                                state.data().client().right_panel_is_visible(),
                                theme,
                            ),
                        )
                        .clicked()
                    {
                        state.action_toggle_right_panel();
                    }
                });
        }

        CentralPanel::default()
            .frame(panel_center_frame_surface(theme))
            .show(ctx, |ui| {
                invisible_spacer(ui);
                self.entity_details.update(ui, state, theme);
            });
    }
}
