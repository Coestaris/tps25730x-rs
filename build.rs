//! Generate a register API for each device from its DDSL manifest.

use std::{env, error::Error, fs, io, path::PathBuf};

use device_driver_core::{
    CodegenTarget, CompileOptions, GeneralOptions, Metadata, MirOptions, RustCodegenOptions,
    compile,
};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=registers");

    let fieldsets = include_str!("registers/manifest.ddsl")
        .trim_end()
        .strip_suffix('}')
        .ok_or("registers/manifest.ddsl must end with the manifest's closing brace")?;
    let common = include_str!("registers/common.ddsl");
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").ok_or("Cargo did not set OUT_DIR")?);

    for (part, device, specific) in [
        (
            "tps25730s",
            "Tps25730S",
            include_str!("registers/tps25730s.ddsl"),
        ),
        (
            "tps25730d",
            "Tps25730D",
            include_str!("registers/tps25730d.ddsl"),
        ),
    ] {
        let source = format!(
            "{fieldsets}    /// Register map for the TI {part}.\n    device {device} {{\n{common}{specific}    }},\n}}\n"
        );
        let source_path = format!("assembled {part} manifest");
        let (rust, diagnostics) = compile(
            &source,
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
                source: &source,
                source_path: &source_path,
                term_width: None,
                ansi: false,
                unicode: true,
                anonymized_line_numbers: false,
            },
        )?;
        if has_error {
            return Err(format!("invalid register map for {part}").into());
        }
        fs::write(out_dir.join(format!("{part}.rs")), rust)?;
    }

    Ok(())
}
