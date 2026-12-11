//! Validiert die WGSL-Shader mit naga und zeigt lesbare Fehler.
fn main() {
    for (name, src) in [
        ("ui.wgsl", include_str!("../src/shaders/ui.wgsl")),
        ("fx.wgsl", concat!(include_str!("../src/shaders/ui.wgsl"), "\n", include_str!("../src/shaders/fx.wgsl"))),
        ("blur.wgsl", include_str!("../src/shaders/blur.wgsl")),
    ] {
        match naga::front::wgsl::parse_str(src) {
            Err(e) => {
                eprintln!("{}", e.emit_to_string_with_path(src, name));
                std::process::exit(1);
            }
            Ok(module) => {
                let mut v =
                    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
                match v.validate(&module) {
                    Ok(_) => println!("{name}: OK"),
                    Err(e) => {
                        eprintln!("{name}: {}", e.emit_to_string(src));
                        std::process::exit(1);
                    }
                }
            }
        }
    }
}
