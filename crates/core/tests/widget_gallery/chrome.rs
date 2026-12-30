//! Small parts of an app's frame, and its messages.

use super::*;

pub(super) fn strip_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    input: &InputState,
) {
    let s = StyleResolver::new(theme);
    flow.section(list, Category::Keys, "Keycap", "");
    {
        let r = flow.cell(list, "⇧ · Ctrl · F", 150.0, 22.0);
        let mut kx = r.x;
        for cap in ["⇧", "Ctrl", "F"] {
            kx = keycap(list, &s, Rect::new(kx, r.y, 200.0, 22.0), cap, 18.0).right() + 4.0;
        }
    }

    flow.section(
        list,
        Category::Keys,
        "FilterChip",
        "latching pill · optional count",
    );
    {
        // A filter row: first on, rest off.
        let r = flow.cell(list, "On · off · off", 200.0, FilterChip::height(&s));
        let mut cx = r.x;
        for (j, label) in ["info", "warn", "verbose"].iter().enumerate() {
            let chip = FilterChip::new(label).on(j == 0);
            let w = chip.width(list, &s);
            chip.draw(
                Rect::new(cx, r.y, w, FilterChip::height(&s)),
                &mut ctx(list, focus, theme, input),
            );
            cx += w + 4.0;
        }
        let r = flow.cell(list, "With counts", 200.0, FilterChip::height(&s));
        let mut cx = r.x;
        for (j, (label, n)) in [(".png", 12), (".lvl", 3), (".ogg", 7)].iter().enumerate() {
            let chip = FilterChip::new(label).count(*n).on(j != 1);
            let w = chip.width(list, &s);
            chip.draw(
                Rect::new(cx, r.y, w, FilterChip::height(&s)),
                &mut ctx(list, focus, theme, input),
            );
            cx += w + 4.0;
        }
    }

    flow.section(list, Category::Layout, "Breadcrumb", "");
    {
        let r = flow.cell(list, "Three segments", 300.0, 20.0);
        let segs = ["World", "Region", "Forest"];
        Breadcrumb::new(&segs).draw(r, &mut {
            DrawContext::new(list, focus, theme, input, W as f32, 600.0)
        });
    }

    flow.section(list, Category::Layout, "Pager", "");
    {
        let r = flow.cell(list, "Arrows", 150.0, 20.0);
        Pager::new().draw(2, 12, r, &mut {
            DrawContext::new(list, focus, theme, input, W as f32, 600.0)
        });

        let r = flow.cell(list, "Numeric", 300.0, 18.0);
        Pager::new().numeric().draw(0, 4, r, &mut {
            DrawContext::new(list, focus, theme, input, W as f32, 600.0)
        });
    }

    flow.section(list, Category::Chrome, "StatusBar", "06-status-bar.html");
    {
        let r = flow.cell(
            list,
            "Text cells, highlight, spacer",
            400.0,
            status_bar_height(&s),
        );
        draw_status_bar(
            r,
            &[
                StatusCell::text("Ready"),
                StatusCell::text("118 fps").highlight(),
                StatusCell::text(" tri 18,204"),
                StatusCell::spacer(24.0),
            ],
            &mut DrawContext::new(list, focus, theme, input, W as f32, 600.0),
        );

        // Zoned: dock toggles, clickable zones (one pressed), and a right
        // group of meters, a status dot and plain text.
        let toggles = [
            StatusToggle {
                glyph: "◧",
                on: true,
            },
            StatusToggle {
                glyph: "◨",
                on: false,
            },
        ];
        let row = s.ink(Ink::Row);
        let path = [StatusPart::Text("~/Projects/agent-ui")];
        let last = [StatusPart::Text("last:"), StatusPart::Tinted("send", row)];
        let bg = [
            StatusPart::Dot(Status::Running),
            StatusPart::Tinted("1 bg +2", row),
        ];
        let server = [
            StatusPart::Text("server"),
            StatusPart::Meter(36.0, MeterFill::neutral(0.3, &s)),
            StatusPart::Value("612 MB", row, 44.0),
        ];
        let connected = [
            StatusPart::Dot(Status::Running),
            StatusPart::Text("connected"),
        ];
        let left = [
            StatusZone::new(&path),
            StatusZone::new(&last),
            StatusZone::new(&bg).button(true),
        ];
        let right = [StatusZone::new(&server), StatusZone::new(&connected)];
        let r = flow.cell(
            list,
            "Zoned: toggles, zones, right group",
            760.0,
            status_bar_height(&s),
        );
        ZonedStatusBar::new(&toggles, &left, &right).draw(r, list, &s, input);
    }

    flow.section(list, Category::Layout, "SpanTabs", "equal width");
    {
        let tabs = [
            SpanTab::new("Chat").glyph("›"),
            SpanTab::new("Forum").glyph("◫").count("3"),
            SpanTab::new("Files").glyph("◧").dirty(true),
            SpanTab::new("Terminal").glyph("⌗").disabled(true),
        ];
        let r = flow.cell(
            list,
            "Active · count · dirty · disabled",
            520.0,
            SpanTabs::height(&s),
        );
        SpanTabs::new(&tabs).draw(r, 0, list, &s, input);
        let r = flow.cell(list, "Focused", 200.0, SpanTabs::height(&s));
        let mut focus = FocusState::new();
        focus.focus(1);
        focus.set_focus_visible(true);
        let mut ctx = DrawContext::new(list, &mut focus, theme, input, W as f32, 600.0);
        SpanTabs::new(&tabs[..2]).draw_focusable(r, 0, 1, &mut ctx);
    }

    flow.section(list, Category::Feedback, "Meter", "not in Forge");
    {
        let r = flow.cell(list, "Inline: neutral", 60.0, 5.0);
        inline_meter(list, &s, r, MeterFill::neutral(0.07, &s));
        let r = flow.cell(list, "Inline: coloured, pace tick", 120.0, 6.0);
        inline_meter(
            list,
            &s,
            r,
            MeterFill::colored(0.44, s.color(StyleKey::Warning)).pace(0.3),
        );
        let r = flow.cell(list, "Stacked, auto-compact marker", 300.0, 6.0);
        let segments = [
            BarSegment {
                fraction: 0.015,
                color: [0.45, 0.62, 0.8, 1.0],
            },
            BarSegment {
                fraction: 0.07,
                color: [0.6, 0.6, 0.6, 1.0],
            },
            BarSegment {
                fraction: 0.05,
                color: [0.37, 0.7, 0.58, 1.0],
            },
            BarSegment {
                fraction: 0.6,
                color: [0.55, 0.5, 0.85, 1.0],
            },
        ];
        stacked_bar(
            list,
            &s,
            r,
            &segments,
            Some((0.8, s.color(StyleKey::Warning))),
        );
    }

    flow.section(list, Category::Keys, "WellChip", "not in Forge");
    {
        let meter = [
            WellChipPart::Meter(30.0, MeterFill::neutral(0.07, &s)),
            WellChipPart::Text("7%", None),
            WellChipPart::Text("5h", Some(Ink::Caption)),
        ];
        let context = [
            WellChipPart::Text("opus[1m]", None),
            WellChipPart::Text("79%", Some(Ink::Caption)),
        ];
        let r = flow.cell(list, "Meter and text", 90.0, WELL_CHIP_HEIGHT);
        WellChip::new(&meter).draw(r.x, r.y, list, &s, input);
        let r = flow.cell(list, "Open (accent edge)", 110.0, WELL_CHIP_HEIGHT);
        WellChip::new(&context)
            .open(true)
            .draw(r.x, r.y, list, &s, input);
    }
}

pub(super) fn message_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    input: &InputState,
) {
    let s = StyleResolver::new(theme);
    flow.section(list, Category::Data, "MiniMeter", "row-scale, amber at 80%");
    {
        for (label, value) in [("12%", 0.12), ("64%", 0.64), ("86%", 0.86), ("100%", 1.0)] {
            let r = flow.cell(list, label, 80.0, 16.0);
            mini_meter(list, &s, r.x, r.y + r.height * 0.5, value, MINI_METER_WARN);
        }
    }

    flow.section(list, Category::Chrome, "Band", "not in Forge");
    {
        let r = flow.cell(list, "Toolbar band, bottom edge", 300.0, 34.0);
        toolbar_band(list, &s, r, wgpu_gameui::Edge::Bottom);
        let r = flow.cell(list, "Toolbar band, top edge", 300.0, 34.0);
        toolbar_band(list, &s, r, wgpu_gameui::Edge::Top);
    }

    flow.section(list, Category::Forms, "VectorField", "");
    {
        let r_vec = flow.cell(list, "Position · rotation", 280.0, 46.0);
        let mut vctx = DrawContext::new(list, focus, theme, input, W as f32, 600.0);
        let mut scrub: Option<VectorScrub> = None;
        let mut capture = DragCapture::new();
        let rows = [
            ("Position", [8.90f32, 12.90, 9.00]),
            ("Rotation", [0.00, 45.00, 0.00]),
        ];
        let _ = VectorField::new(&rows).draw(r_vec, &mut scrub, &mut capture, 900, &mut vctx);
    }

    flow.section(list, Category::Forms, "TagInput", "");
    {
        // Tags wrapping onto a second line, then one refused.
        let tags: Vec<String> = ["occlusion", "static", "shadow", "baked"]
            .map(String::from)
            .to_vec();
        let styles = StyleResolver::new(theme);
        for (label, invalid) in [("Tags", false), ("Invalid", true)] {
            let field = TagInput::new(&tags)
                .placeholder("Add tag\u{2026}")
                .invalid(invalid);
            let height = field.height(200.0, list, &styles);
            let r_tags = flow.cell(list, label, 200.0, height);
            let mut tctx = DrawContext::new(list, focus, theme, input, W as f32, 600.0);
            let mut typing = TextInput::new(0.0, 0.0, 1.0, 1.0);
            let _ = field.draw(&mut typing, 9100 + invalid as u64, r_tags, &mut tctx);
        }
    }

    flow.section(list, Category::Forms, "ComboBox", "combo trigger");
    {
        let r_combo = flow.cell(list, "Combo", 170.0, 24.0);
        let mut cctx = DrawContext::new(list, focus, theme, input, W as f32, 600.0);
        let _ = draw_combo_trigger(r_combo, "Standard Lit", false, false, &mut cctx);
    }

    flow.section(list, Category::Layout, "DocumentTabs", "");
    {
        let r_docs = flow.cell(list, "Doc tabs", 300.0, 24.0);
        let docs = [
            DocTab {
                label: "Level_01",
                dirty: true,
            },
            DocTab {
                label: "Arena",
                dirty: false,
            },
            DocTab {
                label: "Physics",
                dirty: true,
            },
        ];
        let _ = draw_doc_tabs(r_docs, &docs, 0, &mut {
            DrawContext::new(list, focus, theme, input, W as f32, 600.0)
        });
    }

    flow.section(list, Category::Data, "AssetGrid", "");
    {
        let assets = ["Crate_A", "Barrel", "Lamp_Post", "Bridge_A"];
        let r = flow.cell(list, "First selected", 400.0, 96.0);
        let _ = AssetGrid::new(&assets, "▣").draw(r, 0, &mut {
            DrawContext::new(list, focus, theme, input, W as f32, 600.0)
        });
    }

    flow.section(list, Category::Feedback, "Skeleton", "");
    let r = flow.cell(list, "Shimmer at 0.3", 120.0, 10.0);
    skeleton(list, &s, r, 0.3);

    flow.section(list, Category::Feedback, "Spinner", "");
    let r = flow.cell(list, "Spinner", 24.0, 24.0);
    spinner(list, &s, (r.x + 12.0, r.y + 12.0), 8.0, 0.4, 1.7);

    flow.section(list, Category::Feedback, "BusyDots", "dots");
    let r = flow.cell(list, "Dots", 40.0, 24.0);
    dots(list, &s, (r.x + 12.0, r.y + 12.0), 0.3);

    flow.section(list, Category::Feedback, "EmptyState", "");
    {
        // The design's own example, the agent-ui main area, and an icon
        // glyph.
        let r = flow.cell(
            list,
            "Empty state — hint · action",
            260.0,
            EmptyState::HEIGHT,
        );
        EmptyState::new()
            .title("No entities in selection")
            .hint("Select something in the viewport, or")
            .action("Create Entity")
            .draw(r, &mut ctx(list, focus, theme, input));
        let r = flow.cell(list, "Empty state — glyph", 300.0, EmptyState::HEIGHT);
        EmptyState::new()
            .glyph("◫")
            .title("No session selected")
            .hint("Pick a session, or start a new one with +")
            .draw(r, &mut ctx(list, focus, theme, input));
        #[cfg(feature = "phosphor-icons")]
        {
            let r = flow.cell(list, "Empty state — icon", 200.0, 120.0);
            EmptyState::new()
                .icon(PhosphorIcon::MagnifyingGlass)
                .title("Nothing matches \u{201c}zz\u{201d}")
                .draw(r, &mut ctx(list, focus, theme, input));
        }
    }

    flow.section(list, Category::Editors, "GradientRamp", "");
    {
        // Three stops, the middle one selected.
        let r_ramp = flow.cell(list, "Ramp (handles above)", 240.0, 42.0);
        let mut gctx = DrawContext::new(list, focus, theme, input, W as f32, 600.0);
        let stops = [
            GradientStop::new(0.0, [0.05, 0.1, 0.12, 1.0]),
            GradientStop::new(0.45, [0.24, 0.75, 0.78, 1.0]),
            GradientStop::new(1.0, [0.95, 0.97, 0.98, 1.0]),
        ];
        let mut drag: Option<usize> = None;
        let mut capture = DragCapture::new();
        let _ = draw_gradient_ramp(r_ramp, &stops, 1, &mut drag, &mut capture, 901, &mut gctx);
    }

    flow.section(list, Category::Editors, "CurveEditor", "");
    {
        let r_curve = flow.cell(list, "Curve", 170.0, 110.0);
        let mut dctx = DrawContext::new(list, focus, theme, input, W as f32, 600.0);
        let keys = [[0.0f32, 0.0], [0.35, 0.65], [0.7, 0.8], [1.0, 1.0]];
        let mut cdrag: Option<usize> = None;
        let mut ccapture = DragCapture::new();
        let _ = draw_curve_editor(r_curve, &keys, 1, &mut cdrag, &mut ccapture, 902, &mut dctx);
    }

    flow.section(
        list,
        Category::Layout,
        "Popover",
        "titled sheet above an anchor",
    );
    {
        // Drawn pointing up at an anchor stub. The cell is sized from the
        // measured sheet so the popover never covers the cell label.
        let popover_lines = ["Enter a new name for the selected entity."];
        let popover_width = 212.0;
        let popover_height =
            wgpu_gameui::measure_sheet_height(popover_width, "Rename", &popover_lines, list, &s);
        let anchor_h = 20.0;
        let r_pop = flow.cell(
            list,
            "Popover",
            240.0,
            popover_height + 6.0 + anchor_h + 4.0,
        );
        let anchor = Rect::new(
            r_pop.x + 90.0,
            r_pop.bottom() - anchor_h - 4.0,
            60.0,
            anchor_h,
        );
        list.rounded_rect(anchor, 1.0, [0.16, 0.19, 0.22, 1.0]);
        list.text(
            TextBlock::new("Anchor", anchor.x + 8.0, anchor.y + 4.0)
                .with_size(11.0)
                .with_color(190, 200, 220),
        );
        let placed = place_popover(
            anchor,
            [popover_width, popover_height],
            // The canvas is as tall as its sections: a fixed height here
            // would pull the sheet up into another one.
            Rect::new(0.0, 0.0, W as f32, r_pop.bottom()),
            PopoverSide::Above,
        );
        Popover.draw(placed.body, placed.side, "Rename", &popover_lines, &mut {
            DrawContext::new(list, focus, theme, input, W as f32, 600.0)
        });

        // The bare frame: title bar and close key, the content left to
        // the caller (here a meter row), opening below its anchor.
        let r = flow.cell(list, "Frame (custom content, below)", 240.0, 96.0);
        let frame = draw_popover_frame(
            Rect::new(r.x, r.y + 6.0, 240.0, 90.0),
            PopoverSide::Below,
            "rate limit usage",
            true,
            list,
            &s,
        );
        let c = frame.content;
        list.text(s.mono_block("5h", c.x, c.y, TextSize::Dense, Ink::Title));
        inline_meter(
            list,
            &s,
            Rect::new(c.x, c.y + 18.0, c.width, 6.0),
            MeterFill::neutral(0.07, &s).pace(0.4),
        );
    }

    // --- Banners & toasts ----------------------------------------------
    // Severity banners (info/success/warning/error) and a corner toast stack.
    // The toast stack normally anchors to the screen; here it lays out in
    // a reserved cell so it shows inline.
    flow.section(list, Category::Feedback, "Banner", "severities");
    {
        let style = StyleResolver::new(theme);

        let banners: [(&str, Banner); 5] = [
            ("Info", Banner::info("A new version is available.")),
            (
                "Success, titled",
                Banner::success("Your settings were saved.").with_title("Saved"),
            ),
            ("Warning", Banner::warning("Low disk space (1.2 GB left).")),
            (
                "Warning, code and action",
                Banner::warning("Couldn't refresh: HTTP 502. Showing the last reading.")
                    .code(18..26)
                    .action("Retry"),
            ),
            (
                "Error, titled",
                Banner::error("Connection lost. Retrying…").with_title("Error"),
            ),
        ];
        for (label, banner) in banners {
            // Size the cell to the banner's natural height so titled (two-line)
            // banners aren't clipped.
            let h = banner.measure_height(list, &style, 300.0);
            let r = flow.cell(list, label, 300.0, h);
            let mut focus = FocusState::new();
            let away = InputState {
                mouse_x: -1e4,
                mouse_y: -1e4,
                ..InputState::default()
            };
            let mut ctx = DrawContext::new(list, &mut focus, theme, &away, 1600.0, 1200.0);
            banner.draw(r, &mut ctx);
        }
    }

    flow.section(list, Category::Feedback, "Toast", "corner stack");
    {
        // Inline toast stack: a faint backdrop stands in for the screen,
        // and the cell is the area the stack lays out in.
        let r = flow.cell(list, "Toast stack (top-right)", 320.0, 250.0);
        list.quad(r.x, r.y, r.width, r.height, [0.09, 0.10, 0.13, 1.0]);
        list.rect_outline(r, 1.0, [0.25, 0.28, 0.34, 1.0]);
        let mut stack = ToastStack::new()
            .with_corner(Corner::TopRight)
            .with_width(232.0)
            .with_margin(10.0);
        stack.push(
            Toast::new(Severity::Success, "12 meshes written to /build")
                .with_title("Export finished"),
        );
        stack.push(Toast::new(Severity::Info, "New update available (v1.2)"));
        stack.push(
            Toast::error("missing field `message_count` at line 1 column 187")
                .with_title("Conversations")
                .until_dismissed(),
        );
        let input = InputState::default();
        stack.draw(r, &mut ctx(list, focus, theme, &input));
    }
}
