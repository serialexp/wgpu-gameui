//! Button and slider styling.

use super::*;

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
    // ---- Teardown parity: button/slider styling ----
    // These push style overrides scoped to UiPush/UiPop. The existing widget
    // bindings read from the text_style stack, so we extend it with button/slider
    // styling fields. For now these are stored but the widget bindings will
    // apply them when we update Button/Slider to use StyleOverlay.

    // UiButtonHoverColor(r, g, b, [a])
    g.set(
        "UiButtonHoverColor",
        lua.create_function(|_, (r, g, b, a): (f32, f32, f32, Option<f32>)| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.btn_hover_color = Some([r, g, b, a.unwrap_or(1.0)]);
                }
            });
            Ok(())
        })?,
    )?;
    // UiButtonPressColor(r, g, b, [a])
    g.set(
        "UiButtonPressColor",
        lua.create_function(|_, (r, g, b, a): (f32, f32, f32, Option<f32>)| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.btn_press_color = Some([r, g, b, a.unwrap_or(1.0)]);
                }
            });
            Ok(())
        })?,
    )?;
    // UiButtonPressDist(distX, [distY])
    g.set(
        "UiButtonPressDist",
        lua.create_function(|_, (dx, dy): (f32, Option<f32>)| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.btn_press_dist = [dx, dy.unwrap_or(dx)];
                }
            });
            Ok(())
        })?,
    )?;
    // UiButtonTextHandling(type) — 0=AsIs, 2=Truncate, 4=Resize. We map 2 to
    // ellipsis mode; others are ignored (default = resize-to-fit).
    g.set(
        "UiButtonTextHandling",
        lua.create_function(|_, kind: i64| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.btn_text_truncate = kind == 2;
                }
            });
            Ok(())
        })?,
    )?;
    // UiButtonImageBox(path, borderWidth, borderHeight, [r,g,b,a]) — sets a
    // nine-slice background for subsequent buttons. We store the path; the
    // button binding loads it as an image.
    type ButtonImageArgs = (
        String,
        Option<f32>,
        Option<f32>,
        Option<f32>,
        Option<f32>,
        Option<f32>,
        Option<f32>,
    );
    g.set(
        "UiButtonImageBox",
        lua.create_function(|_, (path, bw, bh, r, g, b, a): ButtonImageArgs| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    if path.is_empty() {
                        top.btn_image = None;
                    } else {
                        top.btn_image = Some(ButtonImageStyle {
                            path,
                            border: [bw.unwrap_or(0.0), bh.unwrap_or(0.0)],
                            tint: [
                                r.unwrap_or(1.0),
                                g.unwrap_or(1.0),
                                b.unwrap_or(1.0),
                                a.unwrap_or(1.0),
                            ],
                        });
                    }
                }
            });
            Ok(())
        })?,
    )?;
    // UiSliderHoverColorFilter(r, g, b, a)
    g.set(
        "UiSliderHoverColorFilter",
        lua.create_function(|_, (r, g, b, a): (f32, f32, f32, f32)| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.slider_hover_filter = Some([r, g, b, a]);
                }
            });
            Ok(())
        })?,
    )?;
    // UiSliderThumbSize(width, height)
    g.set(
        "UiSliderThumbSize",
        lua.create_function(|_, (w, h): (f32, f32)| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.slider_thumb_size = Some([w, h]);
                }
            });
            Ok(())
        })?,
    )?;
    Ok(())
}
