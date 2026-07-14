use crate::complex::Complex;

mod complex;
mod quibit;
mod visualize;

fn main() -> eframe::Result<()> {
    visualize::run()
}
