//! `gameui-theme-css`: write a wgpu-gameui theme as CSS custom properties
//! for the web Forge package.

use std::process::ExitCode;

use gameui_theme_css::generate::{self, ThemeInput};
use gameui_theme_css::map::TokenMap;
use gameui_theme_css::statics::{self, Statics};
use gameui_theme_css::upstream::{Base, Upstream};
use wgpu_gameui::ThemePreset;

const USAGE: &str = "\
usage: gameui-theme-css forge|overlay
       gameui-theme-css <preset.toml> --name <slug>
       gameui-theme-css --write-builtins

Writes a theme's CSS to stdout: Forge or Overlay, or a theme preset (TOML, as the
theme designer exports it) bound to [data-theme=\"<slug>\"]. --write-builtins
regenerates the package's checked-in themes (forge.css, overlay.css) and static
sheets (styles/tokens.css, styles/base.css).";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("gameui-theme-css: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let upstream = Upstream::load(&Upstream::snapshot_dir()).map_err(|e| e.to_string())?;
    let map_text =
        std::fs::read_to_string(TokenMap::repository_path()).map_err(|e| e.to_string())?;
    let map = TokenMap::parse(&map_text).map_err(|e| format!("forge/token-map.toml: {e}"))?;
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--write-builtins"] => {
            let dir = generate::builtin_dir();
            std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            for base in Base::ALL {
                let css = generate::generate(&map, &upstream, &ThemeInput::Builtin(base))
                    .map_err(|e| e.to_string())?;
                let path = dir.join(format!("{}.css", base.slug()));
                std::fs::write(&path, css).map_err(|e| format!("{}: {e}", path.display()))?;
                eprintln!("wrote {}", path.display());
            }
            let built = statics::statics(&map, &upstream, &Upstream::snapshot_dir())
                .map_err(|e| e.to_string())?;
            for (path, css) in Statics::paths().iter().zip([&built.tokens, &built.base]) {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("{}: {e}", parent.display()))?;
                }
                std::fs::write(path, css).map_err(|e| format!("{}: {e}", path.display()))?;
                eprintln!("wrote {}", path.display());
            }
            Ok(())
        }
        [name] if Base::ALL.iter().any(|b| b.slug() == name) => {
            let base = Base::ALL.into_iter().find(|b| b.slug() == name).unwrap();
            print(&map, &upstream, &ThemeInput::Builtin(base))
        }
        [path, "--name", slug] | ["--name", slug, path] => {
            let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
            let preset = ThemePreset::from_toml(&text).map_err(|e| format!("{path}: {e}"))?;
            print(
                &map,
                &upstream,
                &ThemeInput::Preset {
                    slug: slug.to_owned(),
                    preset: Box::new(preset),
                },
            )
        }
        _ => Err(USAGE.to_owned()),
    }
}

fn print(map: &TokenMap, upstream: &Upstream, input: &ThemeInput) -> Result<(), String> {
    let css = generate::generate(map, upstream, input).map_err(|e| e.to_string())?;
    print!("{css}");
    Ok(())
}
