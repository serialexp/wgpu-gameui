//! Buttons, sliders, tree rows, text and number fields, checkboxes.

use super::*;

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
    // ---- Widgets (Button / Slider, backed by the gameui widgets) ----
    // UiTextButton(text, [w], [h], [tone]) -> pressed. Sizes to the label + theme
    // padding when w/h are omitted, draws a themed button at the current origin
    // (align aware), then advances the cursor below it like UiText. `tone` picks
    // the key's material (see `button_tone`): "accent", "danger", "ghost", or
    // "latched" for a toggle that is on (the active tool, the chosen axis).
    g.set(
        "UiTextButton",
        lua.create_function(
            |lua, (text, w, h, tone): (String, Option<f32>, Option<f32>, Option<String>)| {
                let (tone, held) = button_tone(tone.as_deref())?;
                Ok(with_ctx(false, |ctx| {
                    let text = if ctx.auto_translate || ctx.teardown_compat {
                        crate::hooks::translate_text(&text)
                    } else {
                        text
                    };
                    let theme = theme_of(lua);
                    let ui_ptr = ctx.ui;
                    // SAFETY: valid during draw() (module invariant); not aliased.
                    let ui = unsafe { &mut *ui_ptr };
                    let (bw, bh) = if ctx.teardown_compat && (w.is_none() || h.is_none()) {
                        let style = ctx.text_style.last().cloned().unwrap_or_default();
                        let font_sz = style.size.max(8.0);
                        let (tw, th) = if let Some(segs) =
                            parse_inline_segments(&text, font_sz, style.disable_wildcards)
                        {
                            measure_inline_segments(
                                ui.list(),
                                &segs,
                                font_sz,
                                style.font.as_ref(),
                                None,
                            )
                        } else {
                            ui.list().measure_text_with_font(
                                &text,
                                font_sz,
                                None,
                                style.font.as_ref(),
                            )
                        };
                        (w.unwrap_or(tw.max(1.0)), h.unwrap_or(th.max(1.0)))
                    } else {
                        let (tw, th) = ui.list().measure_text_with_font(
                            &text,
                            theme.font_size,
                            None,
                            theme.font.as_ref(),
                        );
                        (
                            w.unwrap_or(tw + theme.padding * 2.0),
                            h.unwrap_or(th + theme.padding * 2.0),
                        )
                    };
                    if is_scale_collapsed(ctx) {
                        record_item_size(ctx, bw, bh);
                        return false;
                    }
                    // Draw in local space (the list re-applies the transform); see
                    // `localize`. `ui` here is a raw-pointer deref, not a borrow of
                    // `ctx`, so reading `ctx.input` alongside it is sound.
                    let world = ui.place_rect(bw, bh);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, input) = localize(inv, world, &ctx.input);
                    let btn_img = ctx.text_style.last().and_then(|s| s.btn_image.clone());
                    let clicked = if btn_img.is_some() || ctx.teardown_compat {
                        let (mx, my) = (ctx.input.mouse_x, ctx.input.mouse_y);
                        let in_clip = ui_of(ctx).is_in_clip_region(mx, my);
                        let hovered = pointer::reaches(ctx, rect)
                            && in_clip
                            && rect.contains(input.mouse_x, input.mouse_y);
                        let pressed = hovered && input.mouse_down;
                        let style = ctx.text_style.last().cloned().unwrap_or_default();
                        let font_sz = style.size.max(8.0);
                        let filter = if pressed {
                            style.btn_press_color.or(style.btn_hover_color)
                        } else if hovered {
                            style.btn_hover_color
                        } else {
                            None
                        };
                        let [pdx, pdy] = if pressed {
                            style.btn_press_dist
                        } else {
                            [0.0, 0.0]
                        };
                        let needs_scope = filter.is_some() || pdx != 0.0 || pdy != 0.0;
                        if needs_scope {
                            ui_of(ctx).push();
                            if let Some(c) = filter {
                                ui_of(ctx).color_filter(c[0], c[1], c[2], c[3]);
                            }
                            if pdx != 0.0 || pdy != 0.0 {
                                ui_of(ctx).translate(pdx, pdy);
                            }
                        }
                        if let Some(bi) = btn_img {
                            let resolved = resolve_ui_path(ctx, &bi.path);
                            let bw_px = bi.border[0].max(0.0).round() as u32;
                            let bh_px = bi.border[1].max(0.0).round() as u32;
                            if bw_px > 0 || bh_px > 0 {
                                if let Some(ns_id) = nine_slice_of(ctx, &resolved, bw_px, bh_px) {
                                    ui_of(ctx).list().nine_slice_id(
                                        ns_id,
                                        rect.x,
                                        rect.y,
                                        rect.width,
                                        rect.height,
                                        bi.tint,
                                    );
                                } else {
                                    request_nine_slice(ctx, &resolved, bw_px, bh_px);
                                }
                            } else {
                                if image_size_of(ctx, &resolved).is_some() {
                                    ui_of(ctx).list().icon(
                                        &resolved,
                                        rect.x,
                                        rect.y,
                                        rect.width,
                                        rect.height,
                                    );
                                }
                                request_image(ctx, &resolved);
                            }
                        }
                        if let Some(segs) =
                            parse_inline_segments(&text, font_sz, style.disable_wildcards)
                        {
                            let (mtw, mth) = measure_inline_segments(
                                ui_of(ctx).list(),
                                &segs,
                                font_sz,
                                style.font.as_ref(),
                                None,
                            );
                            let tx = rect.x + (rect.width - mtw) * 0.5;
                            let ty = rect.y + (rect.height - mth) * 0.5;
                            let _ = draw_inline_segments_at(
                                ctx, &style, font_sz, &segs, tx, ty, mtw, mth, None, false,
                            );
                        } else {
                            let (mtw, mth) = ui_of(ctx).list().measure_text_with_font(
                                &text,
                                font_sz,
                                None,
                                style.font.as_ref(),
                            );
                            let pad = 8.0_f32;
                            let avail_w = (rect.width - pad).max(1.0);
                            let truncate = style.btn_text_truncate && mtw > avail_w;
                            let (tx, max_w) = if truncate {
                                (rect.x + pad * 0.5, avail_w)
                            } else {
                                (rect.x + (rect.width - mtw) * 0.5, mtw.max(1.0))
                            };
                            let ty = rect.y + (rect.height - mth) * 0.5;
                            let inv = ctx.root_transform_inv;
                            let scaled = is_lua_scaled(ui_of(ctx), inv);
                            let mut blk = apply_text_style(
                                TextBlock::new(text.as_str(), tx, ty)
                                    .with_size(font_sz)
                                    .with_color(255, 255, 255)
                                    .with_max_width(max_w)
                                    .with_wrap(WrapMode::None),
                                &style,
                            )
                            .with_hinting(!scaled);
                            if truncate {
                                blk = blk.with_ellipsis();
                            }
                            ui_of(ctx).list().text(blk);
                        }
                        if needs_scope {
                            ui_of(ctx).pop();
                        }
                        hovered && input.mouse_clicked
                    } else {
                        pointer::draw_widget(ctx, &theme, &input, |cx| {
                            Button::new(&text).tone(tone).held(held).draw(rect, cx)
                        })
                    };
                    record_item_world_rect(ctx, bw, bh, world);
                    if !ctx.teardown_compat {
                        ui_of(ctx).advance_cursor(bh);
                    }
                    clicked
                }))
            },
        )?,
    )?;
    // UiBlankButton(w, h) -> pressed. Invisible hit-area at the current origin
    // (align aware) — draws nothing, just reports a click. Does not advance the
    // cursor (typically overlaid on existing content).
    g.set(
        "UiBlankButton",
        lua.create_function(|_, (w, h): (f32, f32)| {
            Ok(with_ctx(false, |ctx| {
                let (mx, my, clicked_flag) = (
                    ctx.input.mouse_x,
                    ctx.input.mouse_y,
                    ctx.input.mouse_clicked,
                );
                let ui = ui_of(ctx);
                let rect = ui.place_rect(w, h);
                let inv = ui.list().current_transform().inverse();
                record_item_world_rect(ctx, w, h, rect);
                pointer::reaches(ctx, inv.transform_rect_aabb(rect))
                    && clicked_flag
                    && rect.contains(mx, my)
            }))
        })?,
    )?;
    // UiSlider(path, axis, current, min, max) -> (value, done). Draggable handle
    // backed by the gameui Slider widget. `path` is the slider's stable identity
    // (Teardown semantics); the widget draws its built-in scrubber/track icons,
    // so `path` is NOT used as a texture here. Only the horizontal axis is
    // supported; "y" is treated as "x". `done` is true on the release frame.
    g.set(
        "UiSlider",
        lua.create_function(
            |lua, (path, axis, current, min, max): (String, String, f32, f32, f32)| {
                Ok(with_ctx((current, false), |ctx| {
                    if axis != "x" {
                        log::warn!(
                            "UiSlider: only the 'x' axis is supported; treating '{axis}' as horizontal"
                        );
                    }
                    let seq = {
                        let c = ctx.slider_seq.entry(path.clone()).or_insert(0);
                        let cur = *c;
                        *c += 1;
                        cur
                    };
                    let id = if seq == 0 {
                        slider_id(&path)
                    } else {
                        slider_id(&format!("{path}#{seq}"))
                    };
                    let theme = theme_of(lua);
                    let style = ctx.text_style.last().cloned().unwrap_or_default();
                    let disabled = is_input_disabled(ctx);
                    let (mx, my) = (ctx.input.mouse_x, ctx.input.mouse_y);
                    let track_w = (max - min).abs().max(1.0);
                    let track_h = style.slider_thumb_size.map(|s| s[1].max(8.0)).unwrap_or(20.0);
                    let ui_ptr = ctx.ui;
                    let cap_ptr = ctx.drag_capture;
                    // SAFETY: both valid during draw() (module invariant);
                    // single-threaded; the capture lives on UiScript, disjoint
                    // from the UiContext, so the two &mut never alias.
                    let ui = unsafe { &mut *ui_ptr };
                    let cap = unsafe { &mut *cap_ptr };
                    let in_clip = ui.is_in_clip_region(mx, my);
                    // Draw + hit-test in local space (the list re-applies the
                    // transform); see `localize`.
                    let world = ui.place_rect(track_w, track_h);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, mut input) = localize(inv, world, &ctx.input);
                    let hovered = !disabled && in_clip && rect.contains(input.mouse_x, input.mouse_y);
                    if disabled || (!in_clip && ctx.slider_prev_active != Some(id)) {
                        input = input.consumed();
                    }
                    let hover_filter = if hovered || ctx.slider_prev_active == Some(id) {
                        style.slider_hover_filter
                    } else {
                        None
                    };
                    if let Some(c) = hover_filter {
                        ui.push();
                        ui.color_filter(c[0], c[1], c[2], c[3]);
                    }
                    let out = pointer::draw_widget(ctx, &theme, &input, |cx| {
                        Slider::new(min, max).draw(current, id, cap, rect, cx)
                    });
                    if hover_filter.is_some() {
                        ui_of(ctx).pop();
                    }
                    record_item_world_rect(ctx, track_w, track_h, world);
                    // Release edge: owned the drag at frame start, no longer does.
                    let done = ctx.slider_prev_active == Some(id) && !out.dragging;
                    (out.value, done)
                }))
            },
        )?,
    )?;

    // UiTreeRow(id, opts) -> {expanded, toggled, clicked, action?}. One outliner
    // row backed by the gameui `TreeNode` widget, drawn at the current origin and
    // advancing the cursor by `opts.height`. `id` is the node's stable identity
    // (any per-tree-unique int). `opts` is a table:
    //   label            string   (default "")
    //   depth            int      indentation level (default 0)
    //   leaf             bool     no disclosure triangle, never expands (default false)
    //   selected         bool     drives the accent highlight (default false)
    //   default_open     bool     start expanded on first sight (default true)
    //   toggle_on_label  bool     body click also toggles a branch (default false)
    //   width / height   number   row box (defaults 200 / the theme's list row)
    //   label_color      {r,g,b,a} optional per-row label tint
    //   leading/trailing array of { id=int, key=string, tint?={r,g,b,a} } icons
    // The returned `action` is the clicked icon's id (nil when none). Selection
    // is mirrored from `opts.selected` into the VM's TreeState each frame so the
    // panel highlight tracks the game's authoritative selection.
    g.set(
        "UiTreeRow",
        lua.create_function(|lua, (id, opts): (i64, LuaTable)| {
            let label: String = opts.get::<Option<String>>("label")?.unwrap_or_default();
            let depth = opts.get::<Option<i64>>("depth")?.unwrap_or(0).max(0) as usize;
            let leaf = opts.get::<Option<bool>>("leaf")?.unwrap_or(false);
            let selected = opts.get::<Option<bool>>("selected")?.unwrap_or(false);
            let default_open = opts.get::<Option<bool>>("default_open")?.unwrap_or(true);
            let toggle_on_label = opts
                .get::<Option<bool>>("toggle_on_label")?
                .unwrap_or(false);
            let width = opts.get::<Option<f32>>("width")?.unwrap_or(200.0).max(1.0);
            let height = opts
                .get::<Option<f32>>("height")?
                .unwrap_or_else(|| theme_of(lua).list_row_height)
                .max(1.0);
            let label_color = parse_rgba(opts.get::<Option<LuaTable>>("label_color")?)?;
            let (lead_keys, lead_meta) =
                parse_tree_actions(opts.get::<Option<LuaTable>>("leading")?)?;
            let (trail_keys, trail_meta) =
                parse_tree_actions(opts.get::<Option<LuaTable>>("trailing")?)?;

            with_ctx(Ok(LuaValue::Nil), |ctx| {
                let nid = id as u64;
                // Build the borrowed action slices (key refs into the owned vecs).
                let leading: Vec<TreeAction> = lead_meta
                    .iter()
                    .enumerate()
                    .map(|(i, (aid, tint))| {
                        TreeAction::key(*aid, lead_keys[i].as_str()).with_tint(*tint)
                    })
                    .collect();
                let trailing: Vec<TreeAction> = trail_meta
                    .iter()
                    .enumerate()
                    .map(|(i, (aid, tint))| {
                        TreeAction::key(*aid, trail_keys[i].as_str()).with_tint(*tint)
                    })
                    .collect();
                let mut node = TreeNode::new(&label)
                    .with_leaf(leaf)
                    .with_depth(depth)
                    .with_default_open(default_open)
                    .with_toggle_on_label(toggle_on_label)
                    .with_leading(&leading)
                    .with_trailing(&trailing);
                if let Some(c) = label_color {
                    node = node.with_label_color(c);
                }

                let theme = theme_of(lua);
                let ui = unsafe { &mut *ctx.ui };
                let world = ui.place_rect(width, height);
                let inv = ui.list().current_transform().inverse();
                let (rect, input) = localize(inv, world, &ctx.input);
                let ts = unsafe { &mut *ctx.tree_state };
                // Mirror the game's selection into TreeState so the widget's
                // accent highlight matches `opts.selected` (selection lives in the
                // game, not in TreeState). Done before draw so `is_selected` reads
                // the synced value.
                if selected {
                    ts.select(nid);
                } else if ts.is_selected(nid) {
                    ts.clear_selection();
                }
                let out =
                    pointer::draw_widget(ctx, &theme, &input, |cx| node.draw(nid, rect, ts, cx));
                ui_of(ctx).advance_cursor(height);

                let t = lua.create_table()?;
                t.set("expanded", out.expanded)?;
                t.set("toggled", out.toggled)?;
                t.set("clicked", out.clicked)?;
                if let Some(a) = out.action {
                    t.set("action", a)?;
                }
                Ok(LuaValue::Table(t))
            })
        })?,
    )?;
    // UiTreeIsExpanded(id, default) -> bool. Query the VM's TreeState for a
    // branch's collapse state, applying `default` the first time the id is seen
    // (idempotent with the row draw). Lets the Lua flatten decide whether to
    // recurse into a group before emitting its child rows. Returns `default`
    // when called outside a draw.
    g.set(
        "UiTreeIsExpanded",
        lua.create_function(|_, (id, default): (i64, Option<bool>)| {
            let default = default.unwrap_or(true);
            Ok(with_ctx(default, |ctx| {
                let ts = unsafe { &mut *ctx.tree_state };
                ts.resolve_expanded(id as u64, default)
            }))
        })?,
    )?;
    // UiTreeSetExpanded(id, expanded): explicitly set persistent expansion state.
    // Virtualized tree consumers use this to reveal a selected descendant before
    // deciding which rows are visible enough to instantiate.
    g.set(
        "UiTreeSetExpanded",
        lua.create_function(|_, (id, expanded): (i64, bool)| {
            with_ctx((), |ctx| {
                let ts = unsafe { &mut *ctx.tree_state };
                ts.set_expanded(id as u64, expanded);
            });
            Ok(())
        })?,
    )?;
    // UiTextInput(id, current, [w], [h]) -> (text, committed, focused). In-place
    // single-line editor drawn at the current origin, advancing the cursor by its
    // height. The VM owns the `TextInput` keyed by `id`; on first appearance it is
    // seeded from `current` and grabs focus. `committed` is true on the frame
    // Enter is pressed while focused; `focused` reflects post-draw focus. The
    // entry is dropped on commit/blur so re-opening re-seeds from `current`.
    g.set(
        "UiTextInput",
        lua.create_function(|lua, args: mlua::Variadic<mlua::Value>| {
            let arg_f32 = |i: usize| -> Option<f32> {
                match args.get(i) {
                    Some(mlua::Value::Number(n)) => Some(*n as f32),
                    Some(mlua::Value::Integer(n)) => Some(*n as f32),
                    _ => None,
                }
            };
            // Two forms:
            // 1. Legacy HUD/editor: UiTextInput(id: int, current: string, [w], [h]) -> text, committed, focused
            // 2. Teardown 2.2:      UiTextInput(text: string, w: number, h: number, [focus], [hideCursor]) -> text, finished
            match args.first() {
                Some(mlua::Value::Integer(id)) => {
                    let id = *id;
                    let current = match args.get(1) {
                        Some(mlua::Value::String(s)) => s.to_str()?.to_string(),
                        _ => String::new(),
                    };
                    let width = arg_f32(2).unwrap_or(200.0).max(1.0);
                    let height = arg_f32(3)
                        .unwrap_or_else(|| theme_of(lua).input_height)
                        .max(1.0);
                    let (text, committed, focused) =
                        with_ctx((current.clone(), false, false), |ctx| {
                            let fid = id as FocusId;
                            let theme = theme_of(lua);
                            let ui = unsafe { &mut *ctx.ui };
                            let world = ui.place_rect(width, height);
                            let inv = ui.list().current_transform().inverse();
                            let (rect, input) = localize(inv, world, &ctx.input);
                            let focus = unsafe { &mut *ctx.focus };
                            let inputs = unsafe { &mut *ctx.tree_text_inputs };
                            let ti = inputs.entry(fid).or_insert_with(|| {
                                focus.request(fid);
                                TextInput::new(0.0, 0.0, width, height).with_value(current.clone())
                            });
                            ti.x = rect.x;
                            ti.y = rect.y;
                            ti.width = rect.width;
                            ti.height = rect.height;
                            pointer::draw_widget(ctx, &theme, &input, |cx| {
                                ti.draw(fid, cx);
                            });
                            record_item_world_rect(ctx, width, height, world);
                            ui_of(ctx).advance_cursor(height);
                            let focused = unsafe { &*ctx.focus }.is_focused(fid);
                            let committed = focused && input.enter_pressed;
                            let text = ti.value.clone();
                            if committed || !focused {
                                inputs.remove(&fid);
                            }
                            (text, committed, focused)
                        });
                    Ok((text, committed, focused))
                }
                _ => {
                    let current = match args.first() {
                        Some(mlua::Value::String(s)) => s.to_str()?.to_string(),
                        _ => String::new(),
                    };
                    let width = arg_f32(1).unwrap_or(200.0).max(1.0);
                    let height = arg_f32(2).unwrap_or(32.0).max(1.0);
                    let req_focus = args.get(3).and_then(|v| v.as_boolean()).unwrap_or(false);
                    let (text, finished, focused) =
                        with_ctx((current.clone(), false, false), |ctx| {
                            ctx.text_input_seq = ctx.text_input_seq.wrapping_add(1);
                            let fid: FocusId =
                                0x5444_5449_0000_0000_u64 | (ctx.text_input_seq as u64);
                            if is_scale_collapsed(ctx) {
                                record_item_size(ctx, width, height);
                                return (current.clone(), false, false);
                            }
                            let style = ctx.text_style.last().cloned().unwrap_or_default();
                            let mut td_theme = (*theme_of(lua)).clone();
                            td_theme.font_size = style.size.max(8.0);
                            td_theme.well_pad_x = 0.0;
                            td_theme.well_pad_y = 0.0;
                            let (mx, my) = (ctx.input.mouse_x, ctx.input.mouse_y);
                            let ui = unsafe { &mut *ctx.ui };
                            let in_clip = ui.is_in_clip_region(mx, my);
                            let world = ui.place_rect(width, height);
                            let inv = ui.list().current_transform().inverse();
                            let (rect, mut input) = localize(inv, world, &ctx.input);
                            if !in_clip {
                                input.mouse_clicked = false;
                                input.mouse_down = false;
                            }
                            let focus = unsafe { &mut *ctx.focus };
                            let inputs = unsafe { &mut *ctx.tree_text_inputs };
                            let ti = inputs.entry(fid).or_insert_with(|| {
                                TextInput::new(0.0, 0.0, width, height)
                                    .with_well(false)
                                    .with_insets(0.0, 0.0)
                                    .with_font(style.font.clone())
                                    .with_value(current.clone())
                            });
                            ti.font = style.font.clone();
                            if req_focus && !focus.is_focused(fid) {
                                focus.request(fid);
                            }
                            if ti.value != current {
                                ti.set_value(&current);
                            }
                            ti.x = rect.x;
                            ti.y = rect.y;
                            ti.width = rect.width;
                            ti.height = rect.height;
                            if !is_input_disabled(ctx) {
                                pointer::draw_widget(ctx, &td_theme, &input, |cx| {
                                    ti.draw(fid, cx);
                                });
                            }
                            record_item_world_rect(ctx, width, height, world);
                            let focused = unsafe { &*ctx.focus }.is_focused(fid);
                            let finished = focused && input.enter_pressed;
                            let out_text = ti.value.clone();
                            (out_text, finished, focused)
                        });
                    Ok((text, finished, focused))
                }
            }
        })?,
    )?;
    // UiTextArea(id, current, [placeholder], [w], [rows]) -> text. Persistent
    // multiline editor with selection, scrolling, and clipboard support.
    g.set(
        "UiTextArea",
        lua.create_function(
            |lua,
             (id, current, placeholder, w, rows): (
                i64,
                String,
                Option<String>,
                Option<f32>,
                Option<u16>,
            )| {
                let width = w.unwrap_or(400.0).max(1.0);
                let rows = rows.unwrap_or(12).max(1);
                Ok(with_ctx(current.clone(), |ctx| {
                    let fid = id as FocusId;
                    let theme = theme_of(lua);
                    let height = rows as f32 * theme.font_size * 1.25 + theme.padding * 2.0;
                    let ui = unsafe { &mut *ctx.ui };
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, input) = localize(inv, world, &ctx.input);
                    let inputs = unsafe { &mut *ctx.tree_text_inputs };
                    let ti = inputs.entry(fid).or_insert_with(|| {
                        let mut ti = TextInput::new(rect.x, rect.y, rect.width, rect.height)
                            .with_multiline(true);
                        ti.value = current.clone();
                        ti.cursor_pos = ti.value.len();
                        ti
                    });
                    ti.x = rect.x;
                    ti.y = rect.y;
                    ti.width = rect.width;
                    ti.height = rect.height;
                    ti.multiline = true;
                    ti.placeholder = placeholder.unwrap_or_default();
                    pointer::draw_widget(ctx, &theme, &input, |cx| {
                        ti.draw(fid, cx);
                    });
                    ui_of(ctx).advance_cursor(height);
                    ti.value.clone()
                }))
            },
        )?,
    )?;
    // UiNumberInput(id, value, opts?) -> (value, changed). Numeric spin box backed
    // by the gameui `NumberInput`: editable text + +/- step buttons, wheel/arrow
    // stepping while focused. `id` is the field's stable identity (any per-panel
    // unique int). The VM owns the edit-buffer `TextInput` keyed by `id`; the
    // widget re-seeds it from `value` whenever unfocused, so the caller just feeds
    // its persisted value back each frame and stores the result when `changed`.
    // `opts` (all optional): min, max, step, decimals, width (80), height (the
    // theme's field height),
    // step_buttons (true), wheel_step (true), arrow_step (true).
    g.set(
        "UiNumberInput",
        lua.create_function(|lua, (id, value, opts): (i64, f64, Option<LuaTable>)| {
            let min = opts
                .as_ref()
                .and_then(|o| o.get::<Option<f64>>("min").ok().flatten());
            let max = opts
                .as_ref()
                .and_then(|o| o.get::<Option<f64>>("max").ok().flatten());
            let step = opts
                .as_ref()
                .and_then(|o| o.get::<Option<f64>>("step").ok().flatten());
            let decimals = opts
                .as_ref()
                .and_then(|o| o.get::<Option<i64>>("decimals").ok().flatten());
            let width = opts
                .as_ref()
                .and_then(|o| o.get::<Option<f32>>("width").ok().flatten())
                .unwrap_or(80.0)
                .max(1.0);
            let height = opts
                .as_ref()
                .and_then(|o| o.get::<Option<f32>>("height").ok().flatten())
                .unwrap_or_else(|| theme_of(lua).input_height)
                .max(1.0);
            let step_buttons = opts
                .as_ref()
                .and_then(|o| o.get::<Option<bool>>("step_buttons").ok().flatten())
                .unwrap_or(true);
            let wheel_step = opts
                .as_ref()
                .and_then(|o| o.get::<Option<bool>>("wheel_step").ok().flatten())
                .unwrap_or(true);
            let arrow_step = opts
                .as_ref()
                .and_then(|o| o.get::<Option<bool>>("arrow_step").ok().flatten())
                .unwrap_or(true);

            Ok(with_ctx((value, false), |ctx| {
                let fid = id as FocusId;
                let theme = theme_of(lua);
                let ui = unsafe { &mut *ctx.ui };
                let world = ui.place_rect(width, height);
                let inv = ui.list().current_transform().inverse();
                let (rect, input) = localize(inv, world, &ctx.input);
                let inputs = unsafe { &mut *ctx.tree_text_inputs };
                // The edit buffer persists across frames (unlike UiTextInput we
                // never drop it: the widget re-seeds it from `value` when
                // unfocused, so it never goes stale).
                inputs
                    .entry(fid)
                    .or_insert_with(|| TextInput::new(rect.x, rect.y, rect.width, rect.height));
                let ti = inputs.get_mut(&fid).expect("just inserted");
                let mut ni = NumberInput::new()
                    .with_step_buttons(step_buttons)
                    .with_wheel_step(wheel_step)
                    .with_arrow_step(arrow_step);
                if let (Some(lo), Some(hi)) = (min, max) {
                    ni = ni.with_range(lo, hi);
                }
                if let Some(s) = step {
                    ni = ni.with_step(s);
                }
                if let Some(d) = decimals {
                    ni = ni.with_decimals(d.max(0) as usize);
                }
                let out = pointer::draw_widget(ctx, &theme, &input, |cx| {
                    ni.draw(value, fid, ti, rect, cx)
                });
                ui_of(ctx).advance_cursor(height);
                (out.value, out.changed)
            }))
        })?,
    )?;
    // UiCheckbox(label, checked, w?, h?, disabled?) -> clicked. Vector checkbox
    // + optional label drawn at the current origin, advancing the cursor by its
    // height. When `disabled` is true (or `UiDisableInput()` is active), renders
    // dimmed, ignores hover/clicks, and returns false.
    g.set(
        "UiCheckbox",
        lua.create_function(
            |lua,
             (label, checked, w, h, disabled): (
                String,
                bool,
                Option<f32>,
                Option<f32>,
                Option<bool>,
            )| {
                let height = h.unwrap_or_else(|| theme_of(lua).list_row_height).max(1.0);
                let width = w.unwrap_or(200.0).max(1.0);
                Ok(with_ctx(false, |ctx| {
                    let is_disabled =
                        disabled.unwrap_or(false) || ctx.input_disabled_stack.iter().any(|&d| d);
                    let theme = theme_of(lua);
                    let ui = unsafe { &mut *ctx.ui };
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, localized) = localize(inv, world, &ctx.input);
                    let input = if is_disabled {
                        InputState::default()
                    } else {
                        localized
                    };
                    if is_disabled {
                        ui.push();
                        ui.color_filter(0.50, 0.50, 0.50, 0.85);
                    }
                    let clicked = pointer::draw_widget(ctx, &theme, &input, |cx| {
                        Checkbox::new().draw(checked, &label, rect, cx)
                    }) && !is_disabled;
                    if is_disabled {
                        ui_of(ctx).pop();
                    }
                    ui_of(ctx).advance_cursor(height);
                    clicked
                }))
            },
        )?,
    )?;
    Ok(())
}
