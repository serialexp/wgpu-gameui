//! Persistent hot-reloading Lua UI script host (`UiHost`).
//!
//! Manages a compile-gated Lua VM loaded from a manifest or single `.lua` file,
//! together with all persistent UI state that survives frames and hot reloads
//! (fonts, images, scroll offsets, drag capture, focus ring, tree state, text
//! inputs, cursor icon, backdrop blur requests, tooltips, and toasts).
//!
//! Host applications register their own game-specific globals through the
//! `register_extra` callback supplied to [`UiHost::load`] or
//! [`UiHost::from_modules`].

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use mlua::prelude::*;
use wgpu_gameui::layout::Rect;
use wgpu_gameui::{
    CursorIcon, CursorState, DragCapture, DrawContext, FocusId, FocusState, FontSystemHandle,
    InputState, LayerStack, ScrollState, StyleResolver, TextInput, Theme, Toast, ToastStack,
    TooltipLayer, TreeState, UiContext, UiRenderer,
};

use crate::bindings::{self, FontCache, ImageState};
use crate::sandbox::new_sandboxed_lua;
use crate::scene::UiScene;
use crate::script_set::{self, ModuleSource};

/// Default filesystem poll interval for hot-reloading scripts.
pub const DEFAULT_POLL_INTERVAL: Duration = Duration::from_millis(500);

/// Maximum number of per-frame runtime errors logged before suppressing spam.
const MAX_LOGGED_ERRORS: u32 = 3;

/// Frames ([`UiHost::begin_cursor_frame`]) an offscreen screen's hit scene is
/// kept without being drawn on: it may be drawn every few frames only, and one
/// that is gone for good shouldn't be kept.
const SCREEN_SCENE_FRAMES: u64 = 600;

/// Extra-bindings installer invoked whenever a VM is built (initial load and
/// every hot reload).
pub type ExtraRegistrar = Box<dyn Fn(&Lua, &Theme) -> LuaResult<()>>;

/// A loaded Lua UI script set with compile-gated hot reload and persistent
/// widget state.
pub struct UiHost {
    lua: Lua,
    theme: Theme,
    entry: Option<PathBuf>,
    search_dirs: Vec<PathBuf>,
    watched: Vec<(PathBuf, Option<SystemTime>)>,
    last_poll: Instant,
    poll_interval: Duration,
    register_extra: ExtraRegistrar,
    fonts: FontCache,
    font_system: FontSystemHandle,
    scroll_states: HashMap<String, ScrollState>,
    drag_capture: DragCapture,
    image: ImageState,
    focus: FocusState,
    tree_state: TreeState,
    tree_text_inputs: HashMap<FocusId, TextInput>,
    cursor: CursorState,
    blur_request: Option<f32>,
    blur_breaks: Vec<(usize, f32)>,
    /// The hit scene of the screen: [`UiHost::draw_with`] and the virtual
    /// contexts drawn over it.
    scene: UiScene,
    /// Those of the offscreen screens, by handle, with the frame each was last
    /// drawn on.
    screen_scenes: HashMap<u32, (UiScene, u64)>,
    frame: u64,
    defer_focus_end: bool,
    make_interactive: bool,
    tooltip_layer: TooltipLayer,
    toast_stack: ToastStack,
    error_count: u32,
}

impl UiHost {
    /// Load the first existing script entry from `candidates` (a manifest
    /// `*.txt` or lone `*.lua`), searching `search_dirs` for any manifest
    /// module not found beside the manifest.
    pub fn load(
        candidates: &[&Path],
        search_dirs: Vec<PathBuf>,
        theme: Theme,
        font_system: FontSystemHandle,
        register_extra: impl Fn(&Lua, &Theme) -> LuaResult<()> + 'static,
    ) -> Result<Self, String> {
        let entry = candidates
            .iter()
            .find(|p| p.exists())
            .map(|p| p.to_path_buf())
            .ok_or_else(|| "no UI script entry found among candidates".to_string())?;
        let set = script_set::read_set_with_search_dirs(&entry, &search_dirs)?;
        let register_extra: ExtraRegistrar = Box::new(register_extra);
        let lua = Self::build_vm(&set.modules, &theme, register_extra.as_ref())
            .map_err(|e| format!("'{}' failed to load: {e}", entry.display()))?;
        log::info!(
            "UiHost: loaded '{}' ({} modules)",
            entry.display(),
            set.modules.len()
        );
        Ok(Self::new_with_vm(
            lua,
            theme,
            Some(entry),
            search_dirs,
            set.watched,
            font_system,
            register_extra,
        ))
    }

    /// Build a host directly from in-memory modules (useful for tests or
    /// embedded scripts).
    pub fn from_modules(
        modules: &[ModuleSource],
        theme: Theme,
        font_system: FontSystemHandle,
        register_extra: impl Fn(&Lua, &Theme) -> LuaResult<()> + 'static,
    ) -> LuaResult<Self> {
        let register_extra: ExtraRegistrar = Box::new(register_extra);
        let lua = Self::build_vm(modules, &theme, register_extra.as_ref())?;
        Ok(Self::new_with_vm(
            lua,
            theme,
            None,
            Vec::new(),
            Vec::new(),
            font_system,
            register_extra,
        ))
    }

    fn new_with_vm(
        lua: Lua,
        theme: Theme,
        entry: Option<PathBuf>,
        search_dirs: Vec<PathBuf>,
        watched: Vec<(PathBuf, Option<SystemTime>)>,
        font_system: FontSystemHandle,
        register_extra: ExtraRegistrar,
    ) -> Self {
        Self {
            lua,
            theme,
            entry,
            search_dirs,
            watched,
            last_poll: Instant::now(),
            poll_interval: DEFAULT_POLL_INTERVAL,
            register_extra,
            fonts: FontCache::new(),
            font_system,
            scroll_states: HashMap::new(),
            drag_capture: DragCapture::new(),
            image: ImageState::new(),
            focus: FocusState::new(),
            tree_state: TreeState::new(),
            tree_text_inputs: HashMap::new(),
            cursor: CursorState::new(),
            blur_request: None,
            blur_breaks: Vec::new(),
            scene: UiScene::new(),
            screen_scenes: HashMap::new(),
            frame: 0,
            defer_focus_end: false,
            make_interactive: false,
            tooltip_layer: TooltipLayer::new(),
            toast_stack: ToastStack::new(),
            error_count: 0,
        }
    }

    /// Build a fresh sandboxed VM with all generic `Ui*` bindings, `use()`,
    /// `register_extra`, and `modules`. Requires a callable global `draw`.
    pub fn build_vm(
        modules: &[ModuleSource],
        theme: &Theme,
        register_extra: &dyn Fn(&Lua, &Theme) -> LuaResult<()>,
    ) -> LuaResult<Lua> {
        let lua = new_sandboxed_lua()?;
        bindings::register(&lua, theme.clone())?;
        register_extra(&lua, theme)?;
        script_set::register_use(&lua)?;
        script_set::exec_modules(&lua, modules)?;
        match lua.globals().get::<LuaValue>("draw")? {
            LuaValue::Function(_) => Ok(lua),
            other => Err(LuaError::RuntimeError(format!(
                "UI script must define a global function `draw(hud)` (found {})",
                other.type_name()
            ))),
        }
    }

    /// Borrow the active Lua VM.
    pub fn lua(&self) -> &Lua {
        &self.lua
    }

    /// Borrow the active [`Theme`].
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Borrow the persistent [`FocusState`].
    pub fn focus_mut(&mut self) -> &mut FocusState {
        &mut self.focus
    }

    /// Borrow the per-frame [`CursorState`].
    pub fn cursor_mut(&mut self) -> &mut CursorState {
        &mut self.cursor
    }

    /// Push a transient toast notification from Rust.
    pub fn push_toast(&mut self, toast: Toast) {
        self.toast_stack.push(toast);
    }

    /// Override the filesystem hot-reload poll interval.
    pub fn set_poll_interval(&mut self, interval: Duration) {
        self.poll_interval = interval;
    }

    /// Force the next [`Self::maybe_reload`] call to re-stat and re-read from
    /// disk regardless of elapsed time (primarily for tests).
    pub fn force_reload_poll(&mut self) {
        self.last_poll = Instant::now() - self.poll_interval - Duration::from_millis(1);
        for (_, m) in &mut self.watched {
            *m = None;
        }
    }

    /// Poll watched files (rate-limited to `poll_interval`) and hot-reload the
    /// whole set when any file changed and still builds cleanly. On failure the
    /// previous live VM is kept untouched.
    pub fn maybe_reload(&mut self) {
        let Some(entry) = self.entry.as_ref() else {
            return;
        };
        if self.last_poll.elapsed() < self.poll_interval {
            return;
        }
        self.last_poll = Instant::now();
        if !script_set::changed_on_disk(&self.watched) {
            return;
        }
        let set = match script_set::read_set_with_search_dirs(entry, &self.search_dirs) {
            Ok(set) => set,
            Err(e) => {
                for (p, m) in &mut self.watched {
                    *m = script_set::mtime_of(p);
                }
                log::warn!("UiHost: reload failed, keeping previous UI: {e}");
                return;
            }
        };
        self.watched = set.watched;
        match Self::build_vm(&set.modules, &self.theme, self.register_extra.as_ref()) {
            Ok(vm) => {
                self.lua = vm;
                self.error_count = 0;
                log::info!("UiHost: reloaded '{}'", entry.display());
            }
            Err(e) => {
                log::warn!(
                    "UiHost: reload of '{}' failed, keeping previous UI: {e}",
                    entry.display()
                );
            }
        }
    }

    /// Execute the script's `draw(arg)` for this frame, handling focus,
    /// tooltips, toasts, and error rate-limiting.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_with<F>(
        &mut self,
        layers: &mut LayerStack,
        screen: (f32, f32),
        dt: f32,
        input: InputState,
        view_proj: [[f32; 4]; 4],
        camera_pos: [f32; 3],
        build_arg: F,
    ) where
        F: FnOnce(&Lua) -> LuaResult<LuaValue>,
    {
        let arg = match build_arg(&self.lua) {
            Ok(v) => v,
            Err(e) => {
                self.log_error("building draw argument", &e);
                return;
            }
        };
        let draw: LuaFunction = match self.lua.globals().get("draw") {
            Ok(f) => f,
            Err(e) => {
                self.log_error("fetching draw()", &e);
                return;
            }
        };

        self.focus.begin_frame(&input);
        self.drag_capture.begin_frame(&input);
        self.tooltip_layer.clear();
        self.toast_stack.tick(dt);
        self.tooltip_layer.tick(dt, &input);
        self.scene.begin_frame(&input);

        let input_for_post = input.clone();
        let base_input = layers.input_for_base(&input);
        let theme = &self.theme;

        let mut ui = UiContext::with_layers(layers);
        let guard = bindings::enter(
            &mut ui,
            theme,
            screen,
            &mut self.fonts,
            self.font_system.clone(),
            base_input,
            &mut self.scroll_states,
            &mut self.drag_capture,
            &mut self.image,
            &mut self.focus,
            &mut self.tree_state,
            &mut self.tree_text_inputs,
            &mut self.cursor,
            &mut self.blur_request,
            &mut self.make_interactive,
            view_proj,
            camera_pos,
            &mut self.tooltip_layer,
            &mut self.toast_stack,
        );
        bindings::set_scene(&mut self.scene);
        let result = draw.call::<()>(arg);
        drop(guard);
        drop(ui);

        {
            let style = StyleResolver::new(theme);
            let list = layers.current_mut();
            self.tooltip_layer
                .draw(&input_for_post, list, &style, screen.0, screen.1);
            let mut toast_ctx = DrawContext::new(
                list,
                &mut self.focus,
                theme,
                &input_for_post,
                screen.0,
                screen.1,
            )
            .with_interactions(&mut self.scene.hits);
            self.toast_stack
                .draw(Rect::new(0.0, 0.0, screen.0, screen.1), &mut toast_ctx);
        }

        if !self.defer_focus_end {
            self.end_focus_frame(layers);
        }
        if let Err(e) = result {
            self.log_error("calling draw()", &e);
        }
    }

    /// Run a custom Lua draw callback inside this host's `UiContext` fitted to
    /// a virtual `virtual_size` canvas (e.g. 1920×1080) inside `target_size`.
    ///
    /// Its widgets and the script's keep clicks from each other by what is
    /// drawn over what when it runs in the same frame as [`Self::draw_with`]:
    /// after it, with [`Self::set_defer_focus_end`] on, and before
    /// [`Self::end_focus_frame`]. An offscreen target (`image_override`) is a
    /// surface of its own, known by its `screen_handle`, which must not be `0`
    /// for that.
    #[allow(clippy::too_many_arguments)]
    pub fn run_in_virtual_context(
        &mut self,
        layers: &mut LayerStack,
        target_size: (f32, f32),
        virtual_size: (f32, f32),
        input: InputState,
        view_proj: [[f32; 4]; 4],
        camera_pos: [f32; 3],
        mod_root: Option<&Path>,
        screen_handle: u32,
        image_override: Option<&mut ImageState>,
        track_blur_breaks: bool,
        f: impl FnOnce(),
    ) -> (bool, Vec<(String, f32)>) {
        let initial_layers = layers.layers().len();
        let vw = virtual_size.0.max(1.0);
        let vh = virtual_size.1.max(1.0);
        let is_offscreen = image_override.is_some();
        let mut ui = UiContext::with_layers(layers);
        let (sx, sy, ox, oy) = if is_offscreen {
            (
                (target_size.0 / vw).max(0.05),
                (target_size.1 / vh).max(0.05),
                0.0,
                0.0,
            )
        } else {
            let scale = (target_size.0 / vw).min(target_size.1 / vh).max(0.05);
            (
                scale,
                scale,
                (target_size.0 - vw * scale) * 0.5,
                (target_size.1 - vh * scale) * 0.5,
            )
        };
        ui.push();
        ui.translate(ox, oy);
        ui.scale(sx, sy);
        let root_transform_inv = ui.list().current_transform().inverse();
        let mut mod_interactive = false;
        let scene_input = input.clone();
        let image_state = image_override.unwrap_or(&mut self.image);
        let guard = bindings::enter(
            &mut ui,
            &self.theme,
            (vw, vh),
            &mut self.fonts,
            self.font_system.clone(),
            input,
            &mut self.scroll_states,
            &mut self.drag_capture,
            image_state,
            &mut self.focus,
            &mut self.tree_state,
            &mut self.tree_text_inputs,
            &mut self.cursor,
            &mut self.blur_request,
            &mut mod_interactive,
            view_proj,
            camera_pos,
            &mut self.tooltip_layer,
            &mut self.toast_stack,
        );
        bindings::set_mod_draw_scope(mod_root, root_transform_inv, target_size);
        if screen_handle != 0 {
            bindings::set_screen_handle(screen_handle);
        }
        let mut screen_scene = None;
        if is_offscreen {
            bindings::set_ignore_modal_arbiter(true);
            if screen_handle != 0 {
                let (scene, drawn) = self.screen_scenes.entry(screen_handle).or_default();
                *drawn = self.frame;
                scene.begin_frame(&scene_input);
                screen_scene = Some(scene);
            }
        }
        if let Some(scene) = screen_scene.as_deref_mut() {
            bindings::set_scene(scene);
        } else if !is_offscreen && self.scene.is_open() {
            bindings::set_scene(&mut self.scene);
        }
        if track_blur_breaks {
            bindings::set_blur_layer_tracker(&mut self.blur_breaks, initial_layers);
        }
        f();
        let sounds = bindings::take_ui_sounds();
        if track_blur_breaks {
            bindings::close_blur_layers();
        }
        drop(guard);
        ui.pop();
        drop(ui);
        if let Some(scene) = screen_scene {
            scene.end_frame(layers.layers());
        }
        if mod_interactive {
            self.make_interactive = true;
        }
        (mod_interactive, sounds)
    }

    /// Drain pending image load/unload requests against `renderer`.
    pub fn flush_image_loads(&mut self, renderer: &mut UiRenderer) {
        self.image.flush(renderer);
    }

    /// Drain this frame's IME caret rectangle request, if any text field has focus.
    pub fn take_ime_request(&mut self) -> Option<Rect> {
        self.focus.take_ime_request()
    }

    /// Drain this frame's resolved cursor icon request, if any widget set one.
    pub fn take_cursor(&mut self) -> Option<CursorIcon> {
        if self.cursor.is_set() {
            Some(self.cursor.take())
        } else {
            None
        }
    }

    /// Drain this frame's full-screen `UiBlur(amount)` request.
    pub fn take_blur_request(&mut self) -> Option<f32> {
        self.blur_request.take()
    }

    /// Drain mid-UI `(layer_index, amount)` blur breaks recorded during virtual draws.
    pub fn take_blur_breaks(&mut self) -> Vec<(usize, f32)> {
        std::mem::take(&mut self.blur_breaks)
    }

    /// Drain whether `UiMakeInteractive()` was called this frame.
    pub fn take_make_interactive(&mut self) -> bool {
        std::mem::take(&mut self.make_interactive)
    }

    /// When true, [`Self::draw_with`] skips `focus.end_frame(None)` so subsequent
    /// draws in the same frame share the focus cycle until [`Self::end_focus_frame`].
    pub fn set_defer_focus_end(&mut self, defer: bool) {
        self.defer_focus_end = defer;
    }

    /// Finish the frame's focus cycle and hit scene when
    /// [`Self::set_defer_focus_end`] was enabled: after everything drawn on
    /// the screen, with its `layers` before they are cleared.
    pub fn end_focus_frame(&mut self, layers: &LayerStack) {
        self.focus.end_frame(None);
        self.scene.end_frame(layers.layers());
    }

    /// Reset per-frame cursor, blur-break, and modal-arbiter frame counter state.
    pub fn begin_cursor_frame(&mut self) {
        self.cursor.begin_frame();
        self.blur_breaks.clear();
        self.frame += 1;
        let frame = self.frame;
        self.screen_scenes
            .retain(|_, (_, drawn)| frame - *drawn <= SCREEN_SCENE_FRAMES);
        bindings::advance_frame_no();
    }

    /// Log a rate-limited runtime error.
    pub fn log_error(&mut self, ctx: &str, err: &LuaError) {
        if self.error_count < MAX_LOGGED_ERRORS {
            self.error_count += 1;
            log::warn!("UiHost: error {ctx}: {err}");
            if self.error_count == MAX_LOGGED_ERRORS {
                log::warn!("UiHost: further UI errors suppressed");
            }
        }
    }
}

#[cfg(test)]
#[path = "host_scene_tests.rs"]
mod scene_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use std::borrow::Cow;
    use std::sync::atomic::{AtomicU32, Ordering};
    use wgpu_gameui::shared_font_system;

    use crate::hooks::{UiHostHooks, enter_hooks};

    fn identity_vp() -> [[f32; 4]; 4] {
        [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }

    fn one_module(src: &str) -> Vec<ModuleSource> {
        vec![ModuleSource {
            name: "main".into(),
            path: PathBuf::from("main.lua"),
            src: src.into(),
        }]
    }

    #[test]
    fn host_draws_panel_text_icon_keycap_and_blur() {
        let mut host = UiHost::from_modules(
            &one_module(
                r#"
                function draw(hud)
                    UiBlur(0.35)
                    UiPanel(300, 120)
                    UiTranslate(16, 16)
                    UiText(hud.label)
                    UiIcon("gear-six", 16, 16)
                    KW, KH = UiKeycap("Esc")
                    W = UiMovableWindow(7, "Perf", 100, 80, 200, 120)
                    RAY = UiPixelToWorld(400, 300)
                end
                "#,
            ),
            Theme::overlay(),
            shared_font_system(),
            |_, _| Ok(()),
        )
        .unwrap();

        let mut layers = LayerStack::with_font_system(shared_font_system());
        host.draw_with(
            &mut layers,
            (800.0, 600.0),
            1.0 / 60.0,
            InputState::default(),
            identity_vp(),
            [0.0, 0.0, 0.0],
            |lua| {
                let t = lua.create_table()?;
                t.set("label", "Hello")?;
                Ok(LuaValue::Table(t))
            },
        );
        assert_eq!(host.take_blur_request(), Some(0.35));
        let base = layers.base();
        assert!(base.texts.iter().any(|t| t.content == "Hello"));
        assert!(base.texts.iter().any(|t| t.content == "Perf"));
        assert!(!base.icons_msdf.is_empty(), "UiIcon emitted an MSDF icon");
        let kw: f32 = host.lua().globals().get("KW").unwrap();
        let kh: f32 = host.lua().globals().get("KH").unwrap();
        assert!(kw > 0.0 && kh > 0.0);
        let ray: LuaTable = host.lua().globals().get("RAY").unwrap();
        let dz: f32 = ray.get(3).unwrap();
        assert!(dz.abs() > 0.99, "centre ray along z: dz={dz}");
    }

    #[test]
    fn host_hooks_translate_text_when_auto_translate_enabled() {
        struct ShoutHooks;
        impl UiHostHooks for ShoutHooks {
            fn translate_text<'a>(&self, text: &'a str) -> Cow<'a, str> {
                Cow::Owned(text.to_uppercase())
            }
            fn current_language(&self) -> i64 {
                7
            }
        }

        let mut host = UiHost::from_modules(
            &one_module(
                r#"
                function draw()
                    LANG = UiGetLanguage()
                    UiAutoTranslate(true)
                    UiText("hello world")
                end
                "#,
            ),
            Theme::overlay(),
            shared_font_system(),
            |_, _| Ok(()),
        )
        .unwrap();

        let hooks = ShoutHooks;
        let _guard = enter_hooks(&hooks);
        let mut layers = LayerStack::with_font_system(shared_font_system());
        host.draw_with(
            &mut layers,
            (800.0, 600.0),
            1.0 / 60.0,
            InputState::default(),
            identity_vp(),
            [0.0, 0.0, 0.0],
            |_| Ok(LuaValue::Nil),
        );
        assert_eq!(host.lua().globals().get::<i64>("LANG").unwrap(), 7);
        assert!(
            layers
                .base()
                .texts
                .iter()
                .any(|t| t.content == "HELLO WORLD")
        );
    }

    #[test]
    fn manifest_resolves_shared_search_dirs_and_hot_reloads() {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("wgpu_gameui_lua_test_{}_{}", std::process::id(), n));
        let shared = root.join("shared");
        let app = root.join("app");
        std::fs::create_dir_all(&shared).unwrap();
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(shared.join("widgets.lua"), "return { tag = 'v1' }").unwrap();
        std::fs::write(app.join("manifest.txt"), "widgets\nmain\n").unwrap();
        std::fs::write(
            app.join("main.lua"),
            "local w = use('widgets')\nfunction draw() TAG = w.tag end",
        )
        .unwrap();

        let entry = app.join("manifest.txt");
        let mut host = UiHost::load(
            &[entry.as_path()],
            vec![shared.clone()],
            Theme::overlay(),
            shared_font_system(),
            |_, _| Ok(()),
        )
        .unwrap();
        let mut layers = LayerStack::with_font_system(shared_font_system());
        host.draw_with(
            &mut layers,
            (800.0, 600.0),
            1.0 / 60.0,
            InputState::default(),
            identity_vp(),
            [0.0, 0.0, 0.0],
            |_| Ok(LuaValue::Nil),
        );
        assert_eq!(host.lua().globals().get::<String>("TAG").unwrap(), "v1");

        // Edit the shared module and trigger a reload; it should pick up v2.
        std::fs::write(shared.join("widgets.lua"), "return { tag = 'v2' }").unwrap();
        host.force_reload_poll();
        host.maybe_reload();
        host.draw_with(
            &mut layers,
            (800.0, 600.0),
            1.0 / 60.0,
            InputState::default(),
            identity_vp(),
            [0.0, 0.0, 0.0],
            |_| Ok(LuaValue::Nil),
        );
        assert_eq!(host.lua().globals().get::<String>("TAG").unwrap(), "v2");

        // Broken edit keeps the previous good VM alive.
        std::fs::write(shared.join("widgets.lua"), "this is not valid lua").unwrap();
        host.force_reload_poll();
        host.maybe_reload();
        host.draw_with(
            &mut layers,
            (800.0, 600.0),
            1.0 / 60.0,
            InputState::default(),
            identity_vp(),
            [0.0, 0.0, 0.0],
            |_| Ok(LuaValue::Nil),
        );
        assert_eq!(host.lua().globals().get::<String>("TAG").unwrap(), "v2");

        let _ = std::fs::remove_dir_all(&root);
    }
}
