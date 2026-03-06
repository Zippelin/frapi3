use egui::{CentralPanel, Context, SidePanel};

use crate::{
    state::FrapiState,
    ui::page::client::{
        entity_details::EntityDetails,
        entity_list::EntityList,
        entity_log::EntityLog,
        widget::{invisible_spacer, panel_center_frame_surface, panel_frame_surface},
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

    pub fn update(&mut self, ctx: &Context, state: &mut FrapiState) {
        SidePanel::left("entity-list")
            .frame(panel_frame_surface(state.theme()))
            .min_width(200.)
            .default_width(200.)
            .max_width(ctx.available_rect().size().x / 2.)
            .show(ctx, |ui| {
                invisible_spacer(ui);
                self.entity_list.update(ui, state);
            });

        SidePanel::right("entity-log")
            .frame(panel_frame_surface(state.theme()))
            .min_width(200.)
            .max_width(ctx.available_rect().size().x / 2.)
            .default_width(200.)
            .show(ctx, |ui| {
                invisible_spacer(ui);
                self.entity_log.update(ui, state);
            });

        CentralPanel::default()
            .frame(panel_center_frame_surface(state.theme()))
            .show(ctx, |ui| {
                invisible_spacer(ui);
                self.entity_details.update(ui, state);
            });
    }
}
