use std::f64::consts::{PI, TAU};

use eframe::egui;
use egui_plot::{Arrows, Line, Plot, PlotPoints};

use crate::complex::Complex;

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 700.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Complex multiplication playground",
        options,
        Box::new(|_cc| Ok(Box::new(Visualizer::default()))),
    )
}

struct Visualizer {
    z_real: f64,
    z_imaginary: f64,
    w_magnitude: f64,
    w_phase: f64,
}

impl Default for Visualizer {
    fn default() -> Self {
        Visualizer {
            z_real: 1.0,
            z_imaginary: 0.5,
            w_magnitude: 1.0,
            w_phase: PI / 4.0,
        }
    }
}

impl eframe::App for Visualizer {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let z = Complex::new(self.z_real, self.z_imaginary);
        let w = Complex::new(
            self.w_magnitude * self.w_phase.cos(),
            self.w_magnitude * self.w_phase.sin(),
        );
        let product = z * w;

        egui::SidePanel::left("controls").min_width(260.0).show(ctx, |ui| {
            ui.heading("z — rectangular");
            ui.add(egui::Slider::new(&mut self.z_real, -2.0..=2.0).text("real"));
            ui.add(egui::Slider::new(&mut self.z_imaginary, -2.0..=2.0).text("imaginary"));

            ui.separator();
            ui.heading("w — polar");
            ui.add(egui::Slider::new(&mut self.w_magnitude, 0.0..=2.0).text("magnitude"));
            ui.add(egui::Slider::new(&mut self.w_phase, -PI..=PI).text("phase"));
            if ui.button("snap w to unit circle").clicked() {
                self.w_magnitude = 1.0;
            }

            ui.separator();
            readout(ui, "z", z);
            readout(ui, "w", w);
            readout(ui, "z · w", product);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            Plot::new("complex_plane")
                .data_aspect(1.0)
                .include_x(-2.2)
                .include_x(2.2)
                .include_y(-2.2)
                .include_y(2.2)
                .show(ui, |plot_ui| {
                    plot_ui.line(
                        unit_circle()
                            .color(egui::Color32::GRAY)
                            .name("unit circle"),
                    );
                    plot_ui.arrows(
                        arrow_from_origin(z)
                            .color(egui::Color32::from_rgb(0x4f, 0x8c, 0xff))
                            .name("z"),
                    );
                    plot_ui.arrows(
                        arrow_from_origin(w)
                            .color(egui::Color32::from_rgb(0xff, 0xa0, 0x2e))
                            .name("w"),
                    );
                    plot_ui.arrows(
                        arrow_from_origin(product)
                            .color(egui::Color32::from_rgb(0x2e, 0xc2, 0x6e))
                            .name("z · w"),
                    );
                });
        });
    }
}

fn readout(ui: &mut egui::Ui, label: &str, value: Complex) {
    ui.label(format!(
        "{label} = {:.3} + {:.3}i   |{label}| = {:.3}   ∠ = {:.3} rad",
        value.real(),
        value.imaginary(),
        value.magnitude_squared().sqrt(),
        value.phase(),
    ));
}

fn arrow_from_origin(value: Complex) -> Arrows<'static> {
    Arrows::new(
        PlotPoints::from(vec![[0.0, 0.0]]),
        PlotPoints::from(vec![[value.real(), value.imaginary()]]),
    )
}

fn unit_circle() -> Line<'static> {
    let points: PlotPoints = (0..=128)
        .map(|i| {
            let angle = TAU * (i as f64) / 128.0;
            [angle.cos(), angle.sin()]
        })
        .collect();
    Line::new(points)
}
