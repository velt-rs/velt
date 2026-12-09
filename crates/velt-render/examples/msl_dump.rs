//! Gibt das von naga erzeugte Metal Shading Language (MSL) aus – zum Performance-Debugging.
fn main() {
    let src = include_str!("../src/shaders/ui.wgsl");
    let module = naga::front::wgsl::parse_str(src).expect("parse");
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .expect("valid");
    let options = naga::back::msl::Options { lang_version: (2, 4), ..Default::default() };
    let pipeline = naga::back::msl::PipelineOptions::default();
    let (msl, _) = naga::back::msl::write_string(&module, &info, &options, &pipeline).expect("msl");
    println!("{msl}");
}
