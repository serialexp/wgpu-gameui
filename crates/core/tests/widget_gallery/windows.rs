//! Docks and windows.

use super::*;

pub(super) fn dock_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    input: &InputState,
) {
    let s = StyleResolver::new(theme);
    // --- Dock panel -----------------------------------------------------
    flow.section(
        list,
        Category::Chrome,
        "DockPanel",
        "04-dock-panel.html tabs",
    );
    {
        use wgpu_gameui::{DockPanel, DockPanelState, DockSide, DockTab as DPanelTab};

        // These are the handoff's sidebar-tab states, not generic Tabs or
        // editor DocTabs. A synthetic pointer keeps Hover visible in the
        // static gallery alongside Active and Idle.
        let tabs = vec![
            DPanelTab::new("Active"),
            DPanelTab::new("Hover"),
            DPanelTab::new("Idle"),
        ];
        let mut state = DockPanelState::new(240.0);
        state.active_tab = 0;
        let r = flow.cell(list, "Active / Hover / Idle (closable)", 240.0, 130.0);
        let dock_input = InputState {
            // On the second tab in both themes; Forge's are narrower.
            mouse_x: r.x + 80.0,
            mouse_y: r.y + theme.dock_tab_height * 0.5,
            ..InputState::default()
        };
        let mut dctx = DrawContext::new(list, focus, theme, &dock_input, W as f32, 600.0);
        let out = DockPanel::new(DockSide::Left, &tabs)
            .closable()
            .draw(r, &mut state, &mut dctx);

        // Draw placeholder content in the body rect.
        let body = out.body;
        let bd = dctx.styles().color(StyleKey::TextDim);
        dctx.draw_list.text(
            TextBlock::new("(body area)", body.x + 8.0, body.y + 8.0)
                .with_size(10.0)
                .with_color_f32(bd),
        );
    }

    #[cfg(feature = "phosphor-icons")]
    {
        flow.section(
            list,
            Category::Keys,
            "IconKey",
            "sizes 17 / 18 / 24 · tones · states",
        );
        use wgpu_gameui::{IconKey, Tone};

        // Each key gets its own synthetic pointer, so hover and pressed
        // show next to idle, held and disabled in the static gallery.
        let tones = [
            ("default", Tone::Default),
            ("ghost", Tone::Ghost),
            ("accent", Tone::Accent),
            ("sunken", Tone::Sunken),
        ];
        let states = ["idle", "hover", "pressed", "held", "disabled"];
        for size in [
            IconKey::header_size(&s),
            IconKey::status_size(&s),
            IconKey::TOOLBAR,
        ] {
            for (tone_name, tone) in tones {
                let cell_w = states.len() as f32 * (size + 6.0);
                let label = format!("{tone_name} {size}");
                let r = flow.cell(list, &label, cell_w, size + 2.0);
                for (i, state) in states.iter().enumerate() {
                    let key_rect = Rect::new(r.x + i as f32 * (size + 6.0), r.y, size, size + 2.0);
                    let mut key_input = InputState::default();
                    if matches!(*state, "hover" | "pressed") {
                        key_input.mouse_x = key_rect.x + size * 0.5;
                        key_input.mouse_y = key_rect.y + size * 0.5;
                        key_input.mouse_down = *state == "pressed";
                    }
                    let mut kctx =
                        DrawContext::new(list, focus, theme, &key_input, W as f32, 600.0);
                    IconKey::new(PhosphorIcon::ArrowsClockwise, size)
                        .tone(tone)
                        .held(*state == "held")
                        .enabled(*state != "disabled")
                        .draw(key_rect, &mut kctx);
                }
            }
        }

        // Text-glyph keys (Forge `IconKey glyph="■"`): the 15px inline
        // ghost keys of dock cards, travel 1.
        let glyphs = ["■", "›", "⋯", "+"];
        let r = flow.cell(
            list,
            "glyph keys, ghost 15",
            glyphs.len() as f32 * 21.0,
            16.0,
        );
        for (i, glyph) in glyphs.into_iter().enumerate() {
            let key_rect = Rect::new(r.x + i as f32 * 21.0, r.y, 15.0, 16.0);
            let mut kctx = DrawContext::new(list, focus, theme, input, W as f32, 600.0);
            IconKey::glyph(glyph, 15.0)
                .tone(Tone::Ghost)
                .travel(1.0)
                .draw(key_rect, &mut kctx);
        }
        let r = flow.cell(list, "glyph keys, default 24", 2.0 * 30.0, 26.0);
        for (i, glyph) in ["■", "›"].into_iter().enumerate() {
            let key_rect = Rect::new(r.x + i as f32 * 30.0, r.y, 24.0, 26.0);
            let mut kctx = DrawContext::new(list, focus, theme, input, W as f32, 600.0);
            IconKey::glyph(glyph, 24.0).draw(key_rect, &mut kctx);
        }
    }

    #[cfg(feature = "phosphor-icons")]
    {
        flow.section(
            list,
            Category::Forms,
            "SearchField",
            "empty · typed · focused · clear key hovered",
        );
        use wgpu_gameui::SearchField;

        const SEARCH_ID: u64 = 0x5EA2;
        let cases = [
            ("empty", "", false, false),
            ("typed", "agent", false, false),
            ("focused", "agent", true, false),
            ("clear key hovered", "agent-ui", false, true),
        ];
        for (label, text, focused, hover_clear) in cases {
            let r = flow.cell(list, label, 220.0, SearchField::HEIGHT);
            let mut field = TextInput::default()
                .with_placeholder("Filter projects")
                .with_value(text);
            let mut field_focus = FocusState::new();
            if focused {
                field_focus.request(SEARCH_ID);
            }
            let mut field_input = InputState::default();
            if hover_clear {
                // The clear key's centre: 4 px + border from the right edge.
                field_input.mouse_x = r.x + r.width - 13.0;
                field_input.mouse_y = r.y + r.height * 0.5;
            }
            let mut sctx =
                DrawContext::new(list, &mut field_focus, theme, &field_input, W as f32, 600.0);
            SearchField::new().draw(&mut field, SEARCH_ID, r, &mut sctx);
        }
    }

    // ---- DockStack (the design's sidebar sections) ------------------
    #[cfg(feature = "phosphor-icons")]
    {
        flow.section(
            list,
            Category::Sidebar,
            "DockStack",
            "sections with toolbar · collapsed · hovered header · fixed · splitter hovered",
        );
        use wgpu_gameui::{
            DockAction, DockSection, DockStack, DockStackState, ListRow, ListView, SearchField,
        };

        let projects = [
            "LuaJIT",
            "agent-ui",
            "citybuilder",
            "claude-code-ui",
            "codex-adventure",
            "cool-rust-terminal",
            "cross-notifier",
        ];
        let sessions = [
            ("Fix websocket reconnect loop", "01a01043 · 38 msgs", "2h"),
            ("Session list virtualisation", "01a01043 · 12 msgs", "5h"),
            ("Add dark scrollbar to composer", "01a0106b · 21 msgs", "1d"),
            ("Tauri build fails on Fedora", "3b504918 · 64 msgs", "2d"),
        ];
        let rescan = [DockAction::new(PhosphorIcon::ArrowsClockwise, "Rescan")];
        let plus = [DockAction::new(PhosphorIcon::Plus, "New Session").shortcut("Ctrl+N")];
        let sidebar = [
            DockSection::new("Projects")
                .count(projects.len())
                .toolbar(SearchField::HEIGHT)
                .actions(&rescan),
            DockSection::new("Sessions")
                .count(sessions.len())
                .weight(1.3)
                .actions(&plus),
        ];
        let sidebar_collapsed = [sidebar[0], sidebar[1].collapsed(true)];
        let with_details = [
            DockSection::new("Outliner").count(12),
            DockSection::new("Layers").count(3),
            DockSection::new("Details").fixed(36.0),
        ];

        const STACK_ID: u64 = 0xD0C5;
        const SEARCH_ID: u64 = 0x5EA3;
        // (label, sections, pointer)
        type Pointer = fn(Rect) -> (f32, f32);
        let cases: [(&str, &[DockSection], Pointer); 3] = [
            ("Projects + Sessions", &sidebar, |_| (-1.0, -1.0)),
            ("Collapsed · header hovered", &sidebar_collapsed, |r| {
                (r.x + 60.0, r.y + 11.0)
            }),
            ("Fixed Details · splitter hovered", &with_details, |_| {
                (-1.0, -1.0)
            }),
        ];
        for (i, (label, sections, pointer)) in cases.into_iter().enumerate() {
            let r = flow.cell(list, label, 244.0, 300.0);
            list.paint_background_opaque(r, theme.chrome.dock.body.background);
            let mut state = DockStackState::new(sections);
            let mut capture = DragCapture::new();
            let mut stack_focus = FocusState::new();
            let mut stack_input = InputState {
                mouse_x: -1.0,
                mouse_y: -1.0,
                ..InputState::default()
            };
            (stack_input.mouse_x, stack_input.mouse_y) = pointer(r);
            if i == 2 {
                // Point at the grip of the splitter between the first two.
                let at = DockStack::new(sections).layout(r, &state, &StyleResolver::new(theme));
                let bar = at[1].splitter_above.expect("a splitter");
                stack_input.mouse_x = bar.x + bar.width * 0.5;
                stack_input.mouse_y = bar.y + bar.height * 0.5;
            }
            let out = {
                let mut sctx =
                    DrawContext::new(list, &mut stack_focus, theme, &stack_input, W as f32, 600.0);
                DockStack::new(sections).draw(STACK_ID, r, &mut state, &mut capture, &mut sctx)
            };

            if i < 2 {
                if let Some(bar) = out.sections[0].toolbar {
                    let mut field = TextInput::default().with_placeholder("Search projects…");
                    let mut sctx = DrawContext::new(
                        list,
                        &mut stack_focus,
                        theme,
                        &stack_input,
                        W as f32,
                        600.0,
                    );
                    SearchField::new().draw(&mut field, SEARCH_ID, bar, &mut sctx);
                }
                let mut idle = InputState {
                    mouse_x: -1.0,
                    mouse_y: -1.0,
                    ..InputState::default()
                };
                let resolver = StyleResolver::new(theme);
                if let Some(body) = out.sections[0].body {
                    ListView::new().draw(
                        body,
                        projects.len(),
                        Some(3),
                        &mut ListState::new(),
                        list,
                        &resolver,
                        &mut idle,
                        |k| ListRow::new(projects[k]).glyph(PhosphorIcon::Folder),
                    );
                }
                if let Some(body) = out.sections[1].body {
                    ListView::new().two_line(true).focused(true).draw(
                        body,
                        sessions.len(),
                        Some(0),
                        &mut ListState::new(),
                        list,
                        &resolver,
                        &mut idle,
                        |k| {
                            let (title, sub, meta) = sessions[k];
                            ListRow::new(title).subtitle(sub).meta(meta)
                        },
                    );
                }
            }
        }
    }

    // ---- DockSection: one section on its own, per header state -------
    #[cfg(feature = "phosphor-icons")]
    {
        flow.section(
            list,
            Category::Sidebar,
            "DockSection",
            "22 px raised header · count · ghost keys · toolbar strip",
        );
        use wgpu_gameui::{DockAction, DockSection, DockStack, DockStackState, SearchField};

        let plus = [DockAction::new(PhosphorIcon::Plus, "New Session")];
        let rescan = [
            DockAction::new(PhosphorIcon::ArrowsClockwise, "Rescan"),
            DockAction::new(PhosphorIcon::Plus, "Add Project"),
        ];
        const SECTION_ID: u64 = 0xD5EC;
        const SECTION_SEARCH_ID: u64 = 0xD5EA;
        // (label, section, cell height, pointer on the header)
        let cases = [
            (
                "Count · one action",
                DockSection::new("Sessions").count(12).actions(&plus),
                96.0,
                false,
            ),
            (
                "Toolbar strip · two actions",
                DockSection::new("Projects")
                    .count(24)
                    .toolbar(SearchField::HEIGHT)
                    .actions(&rescan),
                130.0,
                false,
            ),
            (
                "Collapsed",
                DockSection::new("Layers").count(3).collapsed(true),
                s.scalar(StyleKey::ListRowHeight),
                false,
            ),
            (
                "Header hovered",
                DockSection::new("Outliner").count(128),
                96.0,
                true,
            ),
        ];
        for (label, section, h, hovered) in cases {
            let r = flow.cell(list, label, 244.0, h);
            list.paint_background_opaque(r, theme.chrome.dock.body.background);
            let sections = [section];
            let mut state = DockStackState::new(&sections);
            let mut capture = DragCapture::new();
            let mut section_focus = FocusState::new();
            let section_input = InputState {
                mouse_x: if hovered { r.x + 80.0 } else { -1.0 },
                mouse_y: if hovered { r.y + 11.0 } else { -1.0 },
                ..InputState::default()
            };
            let mut sctx = DrawContext::new(
                list,
                &mut section_focus,
                theme,
                &section_input,
                W as f32,
                600.0,
            );
            let out =
                DockStack::new(&sections).draw(SECTION_ID, r, &mut state, &mut capture, &mut sctx);
            if let Some(bar) = out.sections[0].toolbar {
                let mut field = TextInput::default().with_placeholder("Search projects…");
                SearchField::new().draw(&mut field, SECTION_SEARCH_ID, bar, &mut sctx);
            }
            if let Some(body) = out.sections[0].body {
                Placeholder::text(4).draw(body.inset(8.0), sctx.draw_list, &s);
            }
        }
    }
}

pub(super) fn window_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
) {
    flow.section(
        list,
        Category::Windows,
        "FloatingWindow",
        "movable, closable, optional resize grip",
    );
    {
        use wgpu_gameui::{DragCapture, Window, WindowState};

        // Each window sits inset in its cell so its elevation shadow reads.
        // A synthetic pointer on the first window's close key shows the
        // key's hover state; the second is fixed-size without a close key.
        let label = |dctx: &mut DrawContext, body: Rect, text: &str| {
            let bd = dctx.styles().color(StyleKey::TextDim);
            dctx.draw_list.text(
                TextBlock::new(text, body.x + 8.0, body.y + 8.0)
                    .with_size(10.0)
                    .with_color_f32(bd),
            );
        };
        let r = flow.cell(list, "Resizable · close key hovered", 260.0, 170.0);
        let mut state = WindowState::new(Rect::new(r.x + 16.0, r.y + 8.0, 228.0, 140.0));
        let key = Window::close_rect(
            state.rect,
            theme.window_title_height,
            theme.chrome.window.surface.border_widths.top,
        );
        let window_input = InputState {
            mouse_x: key.x + key.width * 0.5,
            mouse_y: key.y + key.height * 0.5,
            ..InputState::default()
        };
        let mut dctx = DrawContext::new(list, focus, theme, &window_input, W as f32, 600.0);
        let out = Window::new(9_100, "Generate recolor mask")
            .resizable(true)
            .draw(&mut state, &mut DragCapture::new(), &mut dctx);
        label(&mut dctx, out.body, "(body area)");

        let r = flow.cell(list, "Fixed size · not closable", 260.0, 170.0);
        let mut state = WindowState::new(Rect::new(r.x + 16.0, r.y + 8.0, 228.0, 140.0));
        let idle = InputState::default();
        let mut dctx = DrawContext::new(list, focus, theme, &idle, W as f32, 600.0);
        let out = Window::new(9_102, "Project").closable(false).draw(
            &mut state,
            &mut DragCapture::new(),
            &mut dctx,
        );
        label(&mut dctx, out.body, "(body area)");
    }

    flow.section(
        list,
        Category::Windows,
        "TitleStrip",
        "an OS window's own title bar: keys, focus line, traffic-light inset",
    );
    {
        use wgpu_gameui::{CaptionKeys, FrameState, TITLE_BAR_HEIGHT, TitleStrip, WindowControl};

        let s = StyleResolver::new(theme);
        let focused = FrameState {
            maximised: false,
            focused: true,
        };
        let long = "Settings — Notification servers, rules, calendar feeds and everything else";
        let all = CaptionKeys::All;
        let cases: [(&str, TitleStrip, CaptionKeys, Option<WindowControl>); 6] = [
            (
                "Own frame · focused",
                TitleStrip::new("Cross Notifier")
                    .own_frame(true)
                    .state(focused),
                all,
                None,
            ),
            (
                "Own frame · not focused",
                TitleStrip::new("Cross Notifier").own_frame(true),
                all,
                None,
            ),
            (
                "Maximised · restore key hovered",
                TitleStrip::new("Cross Notifier")
                    .own_frame(true)
                    .state(FrameState {
                        maximised: true,
                        focused: true,
                    }),
                all,
                Some(WindowControl::ToggleMaximise),
            ),
            (
                "Close only · close key hovered",
                TitleStrip::new("Settings").own_frame(true).state(focused),
                CaptionKeys::Close,
                Some(WindowControl::Close),
            ),
            (
                "macOS · after the traffic lights",
                TitleStrip::new("Settings").own_frame(false).inset(68.0),
                all,
                None,
            ),
            (
                "A long title",
                TitleStrip::new(long).own_frame(true).state(focused),
                all,
                None,
            ),
        ];
        for (label, strip, keys, hover) in cases {
            let r = flow.cell(list, label, 420.0, TITLE_BAR_HEIGHT + 32.0);
            list.quad(r.x, r.y, r.width, r.height, s.color(StyleKey::Background));
            let bar = Rect::new(r.x, r.y, r.width, TITLE_BAR_HEIGHT);
            let input = match hover.and_then(|control| keys.rect(control, bar, &s)) {
                Some(key) => InputState {
                    mouse_x: key.x + key.width * 0.5,
                    mouse_y: key.y + key.height * 0.5,
                    ..InputState::default()
                },
                None => InputState::default(),
            };
            let mut dctx = DrawContext::new(list, focus, theme, &input, W as f32, 600.0);
            strip.keys(keys).draw(bar, &mut dctx);
        }
    }
}
