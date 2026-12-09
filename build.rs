//! Generate the shared TPS25730 register API from its DDSL manifest.

use std::{env, error::Error, fs, io, path::PathBuf};

use device_driver_core::{
    CodegenTarget, CompileOptions, GeneralOptions, Metadata, MirOptions, RustCodegenOptions,
    compile,
};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=registers");

    let source = include_str!("registers/tps25730.ddsl");
    let source_path = "registers/tps25730.ddsl";
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").ok_or("Cargo did not set OUT_DIR")?);
    let (rust, diagnostics) = compile(
        source,
        CompileOptions {
            general_options: GeneralOptions::default(),
            mir_options: MirOptions::default(),
            target: CodegenTarget::Rust(RustCodegenOptions {
                defmt_feature: Some("defmt".into()),
            }),
        },
    )?;
    let has_error = diagnostics.has_error();
    diagnostics.print_to(
        io::stderr().lock(),
        Metadata {
            source,
            source_path,
            term_width: None,
            ansi: false,
            unicode: true,
            anonymized_line_numbers: false,
        },
    )?;
    if has_error {
        return Err("invalid register map for TPS25730".into());
    }
    fs::write(out_dir.join("tps25730.rs"), rust)?;
    Ok(())
}
