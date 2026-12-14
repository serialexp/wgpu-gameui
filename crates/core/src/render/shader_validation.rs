//! Every WGSL file the crate ships, parsed and validated by naga on the CPU.
//!
//! Pipelines are only built on a real device, and the GPU tests that build
//! them are `#[ignore]`d, so without this a shader that no longer parses (or
//! no longer type-checks) passes the default `cargo test`.

/// Each shader as the device receives it (`include_str!`, unprocessed).
const SHADERS: [(&str, &str); 4] = [
    ("ui.wgsl", include_str!("ui.wgsl")),
    ("ui_msdf.wgsl", include_str!("ui_msdf.wgsl")),
    ("blur.wgsl", include_str!("blur.wgsl")),
    ("composite.wgsl", include_str!("composite.wgsl")),
];

#[test]
fn every_shader_parses_and_validates() {
    for (name, source) in SHADERS {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name} does not parse:\n{}", e.emit_to_string(source)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::default(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name} does not validate:\n{}", e.emit_to_string(source)));
    }
}

#[test]
fn every_shipped_shader_is_validated() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/render");
    let mut shipped: Vec<String> = std::fs::read_dir(&dir)
        .expect("src/render")
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            name.ends_with(".wgsl").then_some(name)
        })
        .collect();
    shipped.sort();
    let mut checked: Vec<String> = SHADERS.iter().map(|(name, _)| name.to_string()).collect();
    checked.sort();
    assert_eq!(shipped, checked, "add a new shader to SHADERS");
}
