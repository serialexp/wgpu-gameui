//! `UiArc(radius, thickness, start, sweep, [cap])`: an arc of the circle the
//! cursor is aligned to, as `UiCircleOutline` draws its ring.
//!
//! Angles are degrees from 3 o'clock (+x), turning clockwise on screen; a
//! negative `sweep` turns the other way and a whole turn draws a ring with no
//! ends. `thickness` is centred on the circle, so a butt-capped arc as thick as
//! a band is an annular wedge (a radial menu's sector).

use mlua::prelude::*;
use wgpu_gameui::{Cap, Stroke};

/// The stroke `UiArc` draws with: `thickness` wide, its ends capped by
/// `cap` (`butt`, the default, `round` or `square`). An unknown cap is a
/// script error, not a silent default.
pub fn arc_stroke(thickness: f32, cap: Option<&str>) -> LuaResult<Stroke> {
    let cap = match cap {
        None | Some("butt") => Cap::Butt,
        Some("round") => Cap::Round,
        Some("square") => Cap::Square,
        Some(other) => {
            return Err(LuaError::RuntimeError(format!(
                "UiArc: unknown cap '{other}' (expected butt, round or square)"
            )));
        }
    };
    Ok(Stroke::new(thickness).cap(cap))
}

/// `UiArc`'s start and sweep, from degrees to the radians the draw list takes.
pub fn arc_radians(start_deg: f32, sweep_deg: f32) -> (f32, f32) {
    (start_deg.to_radians(), sweep_deg.to_radians())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_parse_by_name_and_default_to_butt() {
        assert_eq!(arc_stroke(4.0, None).unwrap(), Stroke::new(4.0));
        assert_eq!(arc_stroke(4.0, Some("butt")).unwrap(), Stroke::new(4.0));
        assert_eq!(
            arc_stroke(4.0, Some("round")).unwrap(),
            Stroke::new(4.0).cap(Cap::Round)
        );
        assert_eq!(
            arc_stroke(4.0, Some("square")).unwrap(),
            Stroke::new(4.0).cap(Cap::Square)
        );
        let err = arc_stroke(4.0, Some("pointy")).unwrap_err().to_string();
        assert!(err.contains("unknown cap 'pointy'"), "{err}");
    }

    #[test]
    fn degrees_become_radians() {
        let (start, sweep) = arc_radians(90.0, -180.0);
        assert!((start - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert!((sweep + std::f32::consts::PI).abs() < 1e-6);
    }
}
