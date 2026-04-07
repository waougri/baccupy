mod baccupy;
pub use baccupy::{Baccupy, BaccupyCli};

use clap::Parser;

use tracing_subscriber::{EnvFilter, fmt, prelude::*};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("trace")))
        .init();
    let cli = BaccupyCli::parse();
    let mut app = Baccupy {
        cli,
        ..Default::default()
    };

    app.run()
}
