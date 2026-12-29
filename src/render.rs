use std::sync::mpsc;

use egui::{ColorImage, TextureHandle};

use crate::{
    Command, Settings,
    grid::{self},
};

pub struct Gui {
    reciever: mpsc::Receiver<Vec<u8>>,
    cmd_sender: mpsc::Sender<Command>,
    tickrate_ms: u64,
    step_count: usize,
    snapshot: Vec<u8>,
    grid_size: usize,
    drawing: bool,
    draw_value: u8,

    zoom: f32,
    pan: egui::Vec2,
    panning: bool,
    pan_start: egui::Pos2,

    texture: Option<TextureHandle>,
    settings: Settings,
}

impl Gui {
    pub fn create_gui(
        reciever: mpsc::Receiver<Vec<u8>>,
        cmd_sender: mpsc::Sender<Command>,
        size: usize,
        settings: Settings,
    ) -> Self {
        Self {
            reciever,
            cmd_sender,
            tickrate_ms: settings.default_tickrate_ms,
            step_count: settings.default_step_amount,
            snapshot: grid::create_empty_grid(size),
            grid_size: size,
            drawing: false,
            draw_value: 1,
            zoom: settings.default_zoom,
            pan: egui::vec2(0.0, 0.0),
            panning: false,
            pan_start: egui::pos2(0.0, 0.0),
            texture: Option::None,
            settings,
        }
    }

    fn draw_grid(&mut self, ui: &mut egui::Ui) {
        let rows = self.grid_size;
        let cols = self.grid_size;

        let tex_id = self.ensure_texture(ui, rows, cols);

        let mut pixels = vec![self.settings.background_color; rows * cols];
        for y in 0..self.grid_size {
            for x in 0..self.grid_size {
                let idx = grid::calculate_index_from_pos(x, y, self.grid_size);
                pixels[idx] = if self.snapshot[idx] == 1 {
                    self.settings.alive_cell_color
                } else {
                    self.settings.background_color
                };
            }
        }

        if let Some(tex) = self.texture.as_mut() {
            tex.set(
                ColorImage::new([cols, rows], pixels),
                egui::TextureOptions {
                    magnification: egui::TextureFilter::Nearest,
                    ..Default::default()
                },
            );
        }

        // Base cell size: fit the grid to the available area
        let avail = ui.available_size();
        let base_cell = (avail.x / cols as f32).min(avail.y / rows as f32);

        // Apply zoom
        let cell_size = base_cell * self.zoom;
        let grid_size = egui::vec2(cols as f32, rows as f32) * cell_size;

        // Center the grid, then apply pan
        let center_offset = (avail - grid_size) * 0.5;
        let origin = ui.cursor().min + center_offset + self.pan;

        let rect = egui::Rect::from_min_size(origin, grid_size);
        let response = ui.allocate_rect(rect, egui::Sense::click_and_drag());
        let painter = ui.painter();

        // Background (slightly larger so pan doesn't reveal the panel bg)
        painter.image(
            tex_id,
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );

        // Grid lines
        let grid_color = self.settings.grid_color;
        let stroke = egui::Stroke::new(1.0, grid_color);
        for x in 0..=cols {
            let x = rect.min.x + x as f32 * cell_size;
            painter.line_segment(
                [egui::pos2(x, rect.min.y), egui::pos2(x, rect.max.y)],
                stroke,
            );
        }
        for y in 0..=rows {
            let y = rect.min.y + y as f32 * cell_size;
            painter.line_segment(
                [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
                stroke,
            );
        }

        // --- Zoom (scroll wheel) ---
        let scroll = ui.input(|i| i.smooth_scroll_delta());
        if scroll.y != 0.0 {
            let factor = 1.0 + scroll.y * 0.001;
            self.zoom = (self.zoom * factor).clamp(0.2, 20.0);
        }

        // --- Pan (middle mouse drag) ---
        let middle_down = ui.input(|i| i.pointer.button_down(egui::PointerButton::Middle));
        if middle_down {
            if !self.panning {
                self.panning = true;
                self.pan_start = ui.input(|i| i.pointer.interact_pos()).unwrap_or_default();
            }
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                self.pan += pos - self.pan_start;
                self.pan_start = pos;
            }
        } else {
            self.panning = false;
        }

        // --- Drawing (left/right click) — same as before, just use cell_size ---
        let is_down = response.is_pointer_button_down_on();
        let is_primary =
            is_down && ui.input(|i| i.pointer.button_down(egui::PointerButton::Primary));
        let is_secondary =
            is_down && ui.input(|i| i.pointer.button_down(egui::PointerButton::Secondary));

        if is_primary || is_secondary {
            let paint_value = if is_primary { 1 } else { 0 };
            if !self.drawing {
                self.drawing = true;
                self.draw_value = paint_value;
            }
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                let local = pos - rect.min;
                if local.x >= 0.0 && local.y >= 0.0 {
                    let x = (local.x / cell_size) as usize;
                    let y = (local.y / cell_size) as usize;
                    if x < cols && y < rows {
                        self.cmd_sender
                            .send(Command::SetCell(x, y, self.draw_value.clone()))
                            .ok();
                    }
                }
            }
        } else {
            self.drawing = false;
        }
    }

    fn ensure_texture(&mut self, ui: &mut egui::Ui, rows: usize, cols: usize) -> egui::TextureId {
        if self.texture.is_none() {
            let pixels = vec![self.settings.background_color; rows * cols];
            let image = ColorImage::new([cols, rows], pixels);
            self.texture = Some(ui.ctx().load_texture(
                "grid",
                image,
                egui::TextureOptions {
                    magnification: egui::TextureFilter::Nearest,
                    ..Default::default()
                },
            ))
        }
        self.texture.as_ref().unwrap().id()
    }
}

impl eframe::App for Gui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        loop {
            match self.reciever.try_recv() {
                Ok(snapshot) => self.snapshot = snapshot,
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => break,
            }
        }

        egui::Panel::top("toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Pause").clicked() {
                    self.cmd_sender.send(Command::Pause).ok();
                }
                if ui.button("Resume").clicked() {
                    self.cmd_sender.send(Command::Resume).ok();
                }
                if ui.button("Clear").clicked() {
                    self.cmd_sender.send(Command::Clear).ok();
                }
                if ui.button("Randomize").clicked() {
                    self.cmd_sender.send(Command::ClearAndRandomize).ok();
                }

                let response = ui.add(
                    egui::DragValue::new(&mut self.tickrate_ms)
                        .speed(5)
                        .range(10..=200),
                );
                if response.changed() {
                    self.cmd_sender
                        .send(Command::ChangeTickrate(self.tickrate_ms))
                        .ok();
                }

                ui.separator();

                egui::widgets::color_picker::color_edit_button_srgba(
                    ui,
                    &mut self.settings.background_color,
                    egui::color_picker::Alpha::Opaque,
                );

                egui::widgets::color_picker::color_edit_button_srgba(
                    ui,
                    &mut self.settings.grid_color,
                    egui::color_picker::Alpha::Opaque,
                );

                egui::widgets::color_picker::color_edit_button_srgba(
                    ui,
                    &mut self.settings.alive_cell_color,
                    egui::color_picker::Alpha::Opaque,
                );

                ui.separator();
                ui.add(
                    egui::DragValue::new(&mut self.step_count)
                        .speed(1)
                        .range(1..=1000),
                );

                if ui.button("Step").clicked() {
                    self.cmd_sender.send(Command::Step(self.step_count)).ok();
                }

                ui.separator();
                if ui.button("Save").clicked() {
                    self.cmd_sender.send(Command::Save).ok();
                }

                if ui.button("Load").clicked() {
                    self.cmd_sender.send(Command::Load).ok();
                }
            })
        });

        egui::CentralPanel::default().show(ui, |ui| {
            self.draw_grid(ui);
        });

        ui.ctx().request_repaint();
    }
}
