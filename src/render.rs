use std::sync::mpsc;

use crate::{
    Command,
    grid::{self, Cell, CellState},
};

pub struct Gui {
    reciever: mpsc::Receiver<Vec<Cell>>,
    cmd_sender: mpsc::Sender<Command>,
    tickrate_ms: u64,
    snapshot: Vec<Cell>,
    grid_size: usize,
    drawing: bool,
    draw_value: CellState,

    zoom: f32,
    pan: egui::Vec2,
    panning: bool,
    pan_start: egui::Pos2,
}

impl Gui {
    pub fn create_gui(
        reciever: mpsc::Receiver<Vec<Cell>>,
        cmd_sender: mpsc::Sender<Command>,
        size: usize,
        tickrate_ms: u64,
    ) -> Self {
        Self {
            reciever,
            cmd_sender,
            tickrate_ms,
            snapshot: grid::create_empty_grid(size),
            grid_size: size,
            drawing: false,
            draw_value: CellState::Alive,
            zoom: 1.0,
            pan: egui::vec2(0.0, 0.0),
            panning: false,
            pan_start: egui::pos2(0.0, 0.0),
        }
    }

    fn draw_grid(&mut self, ui: &mut egui::Ui) {
        let rows = self.grid_size;
        let cols = self.grid_size;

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
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(20, 20, 20));

        // Grid lines
        let grid_color = egui::Color32::from_hex("#105e5e").unwrap();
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

        // Live cells
        for i in 0..self.snapshot.len() {
            let cell = self.snapshot.get(i).unwrap();
            if cell.is_alive() {
                let cell_rect = egui::Rect::from_min_size(
                    rect.min + egui::vec2(cell.x as f32, cell.y as f32) * cell_size,
                    egui::vec2(cell_size - 1.0, cell_size - 1.0),
                );
                painter.rect_filled(cell_rect, 0.0, egui::Color32::WHITE);
            }
        }

        // --- Zoom (scroll wheel) ---
        let scroll = ui.input(|i| i.smooth_scroll_delta());
        if scroll.y != 0.0 {
            let factor = 1.0 + scroll.y * 0.001;
            self.zoom = (self.zoom * factor).clamp(0.2, 10.0);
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
            let paint_value = if is_primary {
                CellState::Alive
            } else {
                CellState::Dead
            };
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
            })
        });

        egui::CentralPanel::default().show(ui, |ui| {
            self.draw_grid(ui);
        });

        ui.ctx().request_repaint();
    }
}
