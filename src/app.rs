use eframe::egui;
use std::fs::{File};
use std::io::BufReader;
use std::time::{Duration, Instant};
use egui_plot::{Line, Plot, PlotPoints};

use crate::lifegame::Lifegame;
use crate::cell::Cell;

#[derive(PartialEq)]
enum State {
    Idle,
    Running,
    Customizing,
}

pub struct LifegameApp {
    game: Lifegame,
    state: State,
    brush_id: usize,
    rate_update: u64,
    last_update: Instant,
    cell_size: f32,
}

impl Default for LifegameApp {
    fn default() -> Self {
        let width = 50;
        let height = 50;
        let generation = 0;
        let mut game = Lifegame::new(height, width, generation);
        
        game.initialize();

        Self {
            game,
            state: State::Idle,
            brush_id: 0,
            rate_update: 100,
            last_update: Instant::now(),
            cell_size: 12.0,
        }
    }
}

impl LifegameApp {
    fn reset(&mut self) {
        self.game.reset();
    }

    fn start(&mut self) {
        match self.state {
            State::Idle => {
                self.state = State::Running;
            },
            State::Running => {
                self.state = State::Idle;
            },
            State::Customizing => {
                self.state = State::Running;
            },
        }
    }

    fn customize(&mut self) {
        self.reset();
        match self.state {
            State::Idle => {
                self.state = State::Customizing;
            },
            State::Running => {
                self.state = State::Customizing;
            },
            State::Customizing => {
                self.state = State::Idle;
            },
        }
    }

    fn clear(&mut self) {
        self.game.clear();
    }

    fn initialize(&mut self) {
        self.game.initialize();
    }

    fn load_csv(&mut self) {
        let task = rfd::FileDialog::new()
            .add_filter("CSV FILES", &["csv"])
            .pick_file();

        if let Some(path) = task {
            if let Ok(file) = File::open(path) {
                let fp = Some(BufReader::new(file));
                self.game.load(fp);
            }
        }
    }

    fn save_csv(&mut self) {
        let _ = self.game.save_csv();
    }

    fn save_image(&mut self) {
        let cell_size = self.cell_size as u32;
        let _ = self.game.save_image(cell_size);
    }
}

impl LifegameApp {
    fn show_plot(&self, ui: &mut egui::Ui) {
        Plot::new("history_plot")
            .view_aspect(1.5)
            .legend(egui_plot::Legend::default().follow_insertion_order(true))
            .allow_drag(false)
            .allow_zoom(false) 
            .allow_scroll(false)
            .show(ui, |plot_ui| {
                let grass_points = PlotPoints::from(self.game.history_grass().clone());
                plot_ui.line(Line::new("Grass", grass_points)
                    .name("Grass")
                    .color(Cell::COLOR_GRASS));
                
                let herbivore_points = PlotPoints::from(self.game.history_herbivore().clone());
                plot_ui.line(Line::new("Herbivore", herbivore_points)
                    .name("Herbivore")
                    .color(Cell::COLOR_HERBIVORE));

                let carnivore_points = PlotPoints::from(self.game.history_carnivore().clone());
                plot_ui.line(Line::new("Carnivore", carnivore_points)
                    .name("Carnivore")
                    .color(Cell::COLOR_CARNIVORE));
            });
    }

    fn show_palette(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.columns(11, |columns| {
                let mut button_brush = |ui: &mut egui::Ui, id:usize, color: egui::Color32| {
                    let is_selected = self.brush_id == id;

                    let (stroke, size) = if is_selected {
                        (egui::Stroke::new(3.0, egui::Color32::from_rgb(139, 69, 19)), egui::vec2(50.0, 50.0))
                    } else {
                        (egui::Stroke::NONE, egui::vec2(40.0, 40.0))
                    };

                    let button = egui::Button::new("")
                        .fill(color)
                        .stroke(stroke)
                        .corner_radius(25.0)
                        .min_size(size);

                    if ui.add(button).clicked() {
                        self.brush_id = id;
                    }
                };

                columns[1].vertical_centered(|ui| {
                    button_brush(ui, Cell::ID_SOIL, Cell::COLOR_SOIL);
                });

                columns[3].vertical_centered(|ui| {
                    button_brush(ui, Cell::ID_GRASS, Cell::COLOR_GRASS);
                });

                columns[5].vertical_centered(|ui| {
                    button_brush(ui, Cell::ID_HERBIVORE, Cell::COLOR_HERBIVORE);
                });

                columns[7].vertical_centered(|ui| {
                    button_brush(ui, Cell::ID_CARNIVORE, Cell::COLOR_CARNIVORE);
                });

                columns[9].vertical_centered(|ui| {
                    button_brush(ui, Cell::ID_WATER, Cell::COLOR_WATER);
                })
            });
        });
    }

    fn show_cells(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            let cell_size = self.cell_size;
            let width = self.game.width();
            let height = self.game.height();
            let (rect, response) = ui.allocate_exact_size(
                egui::vec2(width as f32 * cell_size, height as f32 * cell_size),
                egui::Sense::click_and_drag()
            );

            if self.state == State::Customizing {
                if response.clicked() || response.dragged() {
                    if let Some(mouse_pos) = response.hover_pos() {
                        let relative = mouse_pos - rect.min;
                        let x = (relative.x / cell_size) as usize;
                        let y = (relative.y / cell_size) as usize;

                        if x < width && y < height {
                            self.game.set_cell(x, y, self.brush_id);
                        }
                    }
                }
            }

            let painter = ui.painter();
            let cells = self.game.cells();
            let back_color = Cell::COLOR_GRASS;

            for y in 0..height {
                for x in 0..width {
                    let cell = cells[y][x];
                    let color = cell.color();
                    let cell_rect = egui::Rect::from_min_size(
                        rect.min + egui::vec2(x as f32 * cell_size, y as f32 * cell_size),
                        egui::vec2(cell_size, cell_size),
                    );
                    match cell {
                        Cell::Herbivore(_) | Cell::Carnivore(_) => {
                            painter.rect_filled(cell_rect, 1.0, back_color);

                            let center = cell_rect.center();
                            let radius = cell_size / 2.0 * 0.8;
                            painter.circle_filled(center, radius, color);
                        },

                        _ => {
                            painter.rect_filled(cell_rect, 1.0, color);
                        }
                    }
                }
            }
        });
    }

    fn show_legend(&self, ui: &mut egui::Ui) {
        let cell_size = self.cell_size;

        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(cell_size, cell_size),
                egui::Sense::hover()
            );
            ui.painter().rect_filled(rect, 1.0, Cell::COLOR_SOIL);
            ui.label("Soil");
        });

        ui.horizontal(|ui| {    
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(cell_size, cell_size),
                egui::Sense::hover()
            );
            ui.painter().rect_filled(rect, 1.0, Cell::COLOR_GRASS);
            ui.label("Grass");
        });

        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(cell_size, cell_size),
                egui::Sense::hover()
            );
            ui.painter().rect_filled(rect, 1.0, Cell::COLOR_GRASS);
            let center = rect.center();
            let radius = cell_size / 2.0 * 0.8;
            ui.painter().circle_filled(center, radius, Cell::COLOR_HERBIVORE);
            ui.label("Herbivore");
        });

        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(cell_size, cell_size),
                egui::Sense::hover()
            );
            ui.painter().rect_filled(rect, 1.0, Cell::COLOR_GRASS);
            let center = rect.center();
            let radius = cell_size / 2.0 * 0.8;
            ui.painter().circle_filled(center, radius, Cell::COLOR_CARNIVORE);
            ui.label("Carnivore");
        });

        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(self.cell_size, self.cell_size),
                egui::Sense::hover()
            );
            ui.painter().rect_filled(rect, 1.0, Cell::COLOR_WATER);
            ui.label("Water");
        });
    }
}

impl LifegameApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(50, 50, 50);
        cc.egui_ctx.set_visuals(visuals);
        Default::default()
    }

    fn set_visuals(&mut self, ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_gray(50);
        visuals.window_fill = egui::Color32::from_gray(50);
        visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::WHITE;
        visuals.widgets.inactive.fg_stroke.color = egui::Color32::WHITE;
        ctx.set_visuals(visuals);
    }

    fn update_game(&mut self, ctx: &egui::Context) {
        if self.state != State::Running {
            return;
        }
        if self.last_update.elapsed() >= Duration::from_millis(self.rate_update) {
            self.game.update();
            self.last_update = Instant::now();
        }
        ctx.request_repaint();
    }

    fn ui(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("left_side_panel")
            .exact_width(300.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.heading("System");
                ui.separator();

                egui::CollapsingHeader::new("Operations")
                    .default_open(true)
                    .show(ui, |ui| {
                        egui::CollapsingHeader::new("Control")
                            .default_open(true)
                            .show(ui, |ui| {
                                ui.add_space(10.0);

                                ui.add_enabled_ui(self.state != State::Customizing, |ui| {
                                    ui.vertical_centered(|ui| {
                                        let (label, color) = if self.state == State::Running {
                                            ("Stop", egui::Color32::DARK_RED)
                                        } else {
                                            ("Start", egui::Color32::DARK_GREEN)
                                        };
                                        let button = egui::Button::new(
                                            egui::RichText::new(label)
                                            .size(20.0)
                                            .color(egui::Color32::WHITE)
                                        ).fill(color);
                                        if ui.add_sized([ui.available_width(), 40.0], button).clicked() {
                                            self.start();
                                        }
                                    });
                                });

                                ui.add_space(10.0);
                                ui.separator();
                                ui.add_space(10.0);

                                ui.add_enabled_ui(self.state == State::Idle || self.state == State::Customizing, |ui| {
                                    ui.vertical_centered(|ui| {
                                        let (label, color) = if self.state == State::Customizing { 
                                            ("Quit", egui::Color32::DARK_RED)
                                        } else {
                                            ("Customize", egui::Color32::DARK_GREEN)
                                        };
                                        let button = egui::Button::new(
                                        egui::RichText::new(label)
                                            .size(20.0)
                                            .color(egui::Color32::WHITE)
                                        ).fill(color);
                                        if ui.add_sized([ui.available_width(), 40.0], button).clicked() {
                                            self.customize();
                                        }
                                    });
                                });

                                ui.add_space(10.0);
                                ui.separator();
                                ui.add_space(10.0);

                                ui.add_enabled_ui(self.state == State::Idle || self.state == State::Customizing, |ui| {
                                    ui.vertical_centered(|ui| {
                                        let button_clear = egui::Button::new(
                                            egui::RichText::new("Clear")
                                            .size(15.0)
                                        );
                                        if ui.add_sized([ui.available_width(), 30.0], button_clear).clicked() {
                                            self.clear();
                                        }

                                        ui.add_space(5.0);

                                        let button_initialize = egui::Button::new(
                                            egui::RichText::new("Initialize")
                                            .size(15.0)
                                        );
                                        if ui.add_sized([ui.available_width(), 30.0], button_initialize).clicked() {
                                            self.initialize();
                                        }

                                        ui.add_space(5.0);

                                        let button_load = egui::Button::new(
                                            egui::RichText::new("Load CSV")
                                            .size(15.0)
                                        );
                                        if ui.add_sized([ui.available_width(), 30.0], button_load).clicked() {
                                            self.load_csv()
                                        }
                                    });
                                });

                                ui.add_space(10.0);
                            });

                            egui::CollapsingHeader::new("Save")
                                .default_open(true)
                                .show(ui, |ui| {
                                    ui.add_space(10.0);

                                    ui.add_enabled_ui(self.state == State::Idle, |ui| {
                                        ui.vertical_centered(|ui| {
                                            let button_save = egui::Button::new(
                                                egui::RichText::new("Save CSV")
                                                .size(15.0)
                                            );
                                            if ui.add_sized([ui.available_width(), 30.0], button_save).clicked() {
                                                self.save_csv();
                                            }

                                            ui.add_space(5.0);

                                            let button_save = egui::Button::new(
                                                egui::RichText::new("Save Image")
                                                .size(15.0)
                                            );
                                            if ui.add_sized([ui.available_width(), 30.0], button_save).clicked() {
                                                self.save_image();
                                            }
                                        });
                                    });

                                    ui.add_space(10.0);
                                });
                    });

                ui.separator();

                egui::CollapsingHeader::new("Settings")
                    .default_open(true)
                    .show(ui, |ui| {
                        egui::CollapsingHeader::new("Weights")
                            .default_open(true)
                            .show(ui, |ui| {
                                ui.add_space(10.0);
                                
                                egui::Grid::new("weights_grid")
                                    .num_columns(2)
                                    .spacing([10.0, 8.0])
                                    .striped(false)
                                    .show(ui, |ui| {
                                        let config = self.game.config_mut();

                                        ui.label(egui::RichText::new("Soil").color(Cell::COLOR_SOIL));
                                        ui.add(egui::Slider::new(config.weight_soil_mut(), 0..=100));
                                        ui.end_row();

                                        ui.label(egui::RichText::new("Grass").color(Cell::COLOR_GRASS));
                                        ui.add(egui::Slider::new(config.weight_grass_mut(), 0..=100));
                                        ui.end_row();

                                        ui.label(egui::RichText::new("Herbivore").color(Cell::COLOR_HERBIVORE));
                                        ui.add(egui::Slider::new(config.weight_herbivore_mut(), 0..=100));
                                        ui.end_row();

                                        ui.label(egui::RichText::new("Carnivore").color(Cell::COLOR_CARNIVORE));
                                        ui.add(egui::Slider::new(config.weight_carnivore_mut(), 0..=100));
                                        ui.end_row();

                                        ui.label(egui::RichText::new("Water").color(Cell::COLOR_WATER));
                                        ui.add(egui::Slider::new(config.weight_water_mut(), 0..=100));
                                        ui.end_row();
                                    });
                                
                                ui.add_space(10.0);
                            });

                        egui::CollapsingHeader::new("Time required for one update (ms)")
                            .default_open(true)
                            .show(ui, |ui| {
                                ui.add_space(10.0);
                                
                                ui.add(egui::Slider::new(&mut self.rate_update, 10..=1000));

                                ui.add_space(10.0);
                            });
                    });
            });


        egui::SidePanel::right("right_side_panel")
            .exact_width(300.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.heading("Information");
                ui.separator();

                egui::CollapsingHeader::new("Legend")
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.add_space(10.0);

                        self.show_legend(ui);

                        ui.add_space(10.0);
                    });

                ui.separator();
                
                egui::CollapsingHeader::new("Generation")
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.add_space(10.0);

                        ui.label(format!("Generation: {}", self.game.generation()));

                        ui.add_space(10.0);
                    });

                ui.separator();

                egui::CollapsingHeader::new("History")
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.add_space(10.0);

                        self.show_plot(ui);

                        ui.add_space(10.0);
                    });
            });
        

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.state == State::Customizing {
                egui::TopBottomPanel::bottom("bottom_panel")
                    .resizable(false)
                    .exact_height(100.0)
                    .frame(egui::Frame::group(ui.style())
                        .fill(egui::Color32::from_rgb(210, 180, 140))
                        .stroke(egui::Stroke::new(3.0, egui::Color32::from_rgb(139, 69, 19)))
                        .corner_radius(10.0)
                        .inner_margin(10.0)
                        .outer_margin(5.0)
                    )
                    .show_inside(ui, |ui| {
                        self.show_palette(ui);

                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("Palette")
                                .size(20.0)
                                .color(egui::Color32::from_rgb(139, 69, 19)));
                        });
                    });
            }

            ui.add_space(20.0);
            
            self.show_cells(ui);
        });
    }
}

impl eframe::App for LifegameApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.set_visuals(ctx);
        self.update_game(ctx);
        self.ui(ctx);
    }
}