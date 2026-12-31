use eframe::egui;

struct CrimeForge {
    page: String,
}

impl Default for CrimeForge {
    fn default() -> Self {
        Self { page: "Dashboard".into() }
    }
}

impl eframe::App for CrimeForge {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let orange = egui::Color32::from_rgb(255, 125, 35);
        let dark = egui::Color32::from_rgb(12, 15, 23);

        ctx.set_visuals(egui::Visuals::dark());

        egui::SidePanel::left("sidebar")
            .exact_width(190.0)
            .frame(egui::Frame::default().fill(dark).inner_margin(16.0))
            .show(ctx, |ui| {
                ui.heading(egui::RichText::new("CRIMEFORGE 6").color(orange).strong());
                ui.add_space(25.0);

                for name in [
                    "Dashboard",
                    "Criminal Profile",
                    "Money Editor",
                    "Player Stats",
                    "Inventory",
                    "Vehicles",
                    "Progress",
                    "Save Manager",
                    "Settings",
                ] {
                    let selected = self.page == name;
                    if ui.selectable_label(selected, name).clicked() {
                        self.page = name.to_string();
                    }
                    ui.add_space(5.0);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label(egui::RichText::new("VERSION 1.0.0").weak());
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(dark).inner_margin(25.0))
            .show(ctx, |ui| {
                ui.heading(
                    egui::RichText::new(&self.page)
                        .size(27.0)
                        .color(orange)
                        .strong(),
                );

                ui.add_space(12.0);
                ui.label("GTA 6 SAVE MANAGEMENT");
                ui.add_space(25.0);

                if self.page == "Dashboard" {
                    ui.heading("Welcome to CrimeForge 6");
                    ui.label("Your next-generation save management workspace.");
                    ui.add_space(20.0);

                    ui.horizontal_wrapped(|ui| {
                        for (title, value) in [
                            ("Save Status", "Not loaded"),
                            ("Player Profile", "Not loaded"),
                            ("Platform", "PS5"),
                        ] {
                            egui::Frame::group(ui.style())
                                .show(ui, |ui| {
                                    ui.set_min_size(egui::vec2(145.0, 75.0));
                                    ui.label(egui::RichText::new(title).color(orange));
                                    ui.heading(value);
                                });
                        }
                    });
                } else {
                    ui.label(format!("{} workspace", self.page));
                    ui.add_space(12.0);
                    ui.label("Load a compatible save to begin.");
                }
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "CrimeForge 6",
        options,
        Box::new(|_cc| Ok(Box::new(CrimeForge::default()))),
    )
}
