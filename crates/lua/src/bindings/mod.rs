//! Immediate-mode `Ui*` Lua global functions, bound over a thread-local context
//! pointer to the frame's [`UiContext`].
//!
//! ## Safety invariant
//!
//! - Single-threaded: the Lua VM and the render loop run on the same thread.
//! - The pointers in `UiCtx` are valid **only** for the duration of one
//!   [`enter`]…drop-of-[`CtxGuard`] window, which brackets one synchronous
//!   `draw()` call. Bindings never stash them.
//! - Bindings are pure Rust and never re-enter Lua, so there is no reentrancy
//!   into the `RefCell` borrow held by `with_ctx`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use mlua::prelude::*;
use wgpu_gameui::layout::{LayoutResult, Rect, vstack_fit};
use wgpu_gameui::render::NineSliceId;
use wgpu_gameui::{
    Affine2, Banner, Button, Checkbox, ColorPicker, CursorIcon, CursorState, DragCapture,
    DragHandle, DragId, FocusId, FocusState, FontHandle, FontSystemHandle, Group, HitZone, Hsva,
    InputState, NumberInput, Panel, ProgressBar, RadioGroup, ScrollBegin, ScrollState, ScrollView,
    Separator, Severity, Slider, StyleKey, StyleResolver, Tabs, TextAlign, TextBlock, TextInput,
    TextStyleRange, Theme, Toast, ToastStack, TooltipContent, TooltipLayer, TreeAction, TreeNode,
    TreeState, UiContext, UiRenderer, Underline, Weight, WrapMode, load_font_file,
};
use wgpu_gameui::{ProgressFill, indeterminate_step, spinner as busy_spinner};

use crate::button_tone::button_tone;
use crate::scene::UiScene;

mod extras;
mod images;
mod nav;
mod pointer;
mod prompts;
mod screen;
mod scroll;
mod shapes;
mod state;
mod styling;
mod teardown;
mod text;
mod widgets;
mod window;

/// Cache of `path -> resolved font` (or `None` for the default font), persisted
/// across reloads.
pub type FontCache = HashMap<String, Option<FontHandle>>;

const DEFAULT_FONT_SIZE: f32 = 14.0;
/// Maximum number of image files decoded per frame in [`ImageState::flush`].
pub const IMAGE_LOAD_BUDGET: usize = 16;

/// Clamp nine-slice border insets to at most half the texture's extent.
pub fn clamp_nine_slice_border(bw: u32, bh: u32, tex_w: u32, tex_h: u32) -> [u32; 4] {
    let cbw = if tex_w > 0 { bw.min(tex_w / 2) } else { bw };
    let cbh = if tex_h > 0 { bh.min(tex_h / 2) } else { bh };
    [cbw, cbh, cbw, cbh]
}

#[derive(Default)]
pub struct ImageState {
    /// Pixel dimensions of images loaded so far (path → `(w, h)`). Read by
    /// `UiGetImageSize`/`UiHasImage` and for natural-size `UiImage`. Filled by
    /// [`flush`](Self::flush) after a successful load.
    sizes: HashMap<String, (u32, u32)>,
    /// Disk header dimensions probed synchronously for `UiGetImageSize` before
    /// an image finishes uploading to the GPU atlas (so scripts that cache
    /// `UiGetImageSize` once on frame 1 don't get `(0, 0)` and permanently skip
    /// drawing backgrounds/icons).
    probed_sizes: HashMap<String, Option<(u32, u32)>>,
    /// Registered nine-slice handles keyed by `(resolved_path, border_w, border_h)`.
    /// Keying by border lets the same texture be drawn with different border
    /// widths in different panels (e.g. `18,18` vs `16,16`).
    nine_slices: HashMap<(String, u32, u32), NineSliceId>,
    /// Image paths referenced this frame that may need loading. Cleared each
    /// flush.
    requests: HashSet<String>,
    /// Nine-slice variants `(resolved_path, border_w, border_h)` requested this
    /// frame that need registration once their sprite is loaded. Cleared each
    /// flush.
    nine_slice_requests: HashSet<(String, u32, u32)>,
    /// Image paths to unload this frame.
    unloads: HashSet<String>,
    /// Paths that failed to load — never retried (avoids per-frame I/O spam on a
    /// typo'd path). Cleared for a key when it is explicitly unloaded.
    failed: HashSet<String>,
}

impl ImageState {
    pub fn new() -> Self {
        Self {
            sizes: HashMap::new(),
            probed_sizes: HashMap::new(),
            nine_slices: HashMap::new(),
            requests: HashSet::new(),
            nine_slice_requests: HashSet::new(),
            unloads: HashSet::new(),
            failed: HashSet::new(),
        }
    }

    /// Note that `path` was referenced this frame; enqueue a load unless its size
    /// is already known (i.e. already loaded).
    fn request(&mut self, path: &str) {
        if !self.sizes.contains_key(path) {
            self.requests.insert(path.to_string());
        }
    }

    /// Note that `(path, bw, bh)` was referenced as a nine-slice this frame.
    /// Enqueues the underlying image load as well as nine-slice registration.
    fn request_nine_slice(&mut self, path: &str, bw: u32, bh: u32) {
        self.request(path);
        let key = (path.to_string(), bw, bh);
        if !self.nine_slices.contains_key(&key) {
            self.nine_slice_requests.insert(key);
        }
    }

    /// Known pixel size of `path`, or `None` if not loaded yet.
    fn size_of(&self, path: &str) -> Option<(u32, u32)> {
        self.sizes.get(path).copied()
    }

    /// Return known GPU atlas dimensions if loaded, otherwise probe and cache
    /// the image header dimensions from disk without decoding pixel data.
    fn probe_size(&mut self, path: &str) -> Option<(u32, u32)> {
        if let Some(&sz) = self.sizes.get(path) {
            return Some(sz);
        }
        if let Some(&cached) = self.probed_sizes.get(path) {
            return cached;
        }
        let dims = if !path.is_empty() && std::path::Path::new(path).is_file() {
            image::image_dimensions(path).ok()
        } else {
            None
        };
        self.probed_sizes.insert(path.to_string(), dims);
        dims
    }

    /// Known registered [`NineSliceId`] for `(path, bw, bh)`, or `None` if not
    /// registered yet.
    fn nine_slice_of(&self, path: &str, bw: u32, bh: u32) -> Option<NineSliceId> {
        self.nine_slices.get(&(path.to_string(), bw, bh)).copied()
    }

    /// Decide which requested paths to actually load this frame: those not
    /// already drawable in the atlas and not previously failed, capped at
    /// `budget`, in a deterministic order. Pure — testable without a renderer.
    /// Queued image paths requested this frame.
    pub fn requests(&self) -> &HashSet<String> {
        &self.requests
    }

    /// Mutable access to queued image paths (for tests).
    pub fn requests_mut(&mut self) -> &mut HashSet<String> {
        &mut self.requests
    }

    /// Queued image paths scheduled for unload.
    pub fn unloads(&self) -> &HashSet<String> {
        &self.unloads
    }

    /// Cached `(width, height)` pixel sizes of loaded images.
    pub fn sizes(&self) -> &HashMap<String, (u32, u32)> {
        &self.sizes
    }

    /// Mutable access to the cached image size map (for tests).
    pub fn sizes_mut(&mut self) -> &mut HashMap<String, (u32, u32)> {
        &mut self.sizes
    }

    /// Mutable access to the failed image path set (for tests).
    pub fn failed_mut(&mut self) -> &mut HashSet<String> {
        &mut self.failed
    }

    /// Queued nine-slice registrations `(path, border_w, border_h)`.
    pub fn nine_slice_requests(&self) -> &HashSet<(String, u32, u32)> {
        &self.nine_slice_requests
    }

    /// Mutable access to registered nine-slice handles (for tests).
    pub fn nine_slices_mut(&mut self) -> &mut HashMap<(String, u32, u32), NineSliceId> {
        &mut self.nine_slices
    }

    /// Decide which requested paths to actually load this frame.
    pub fn pending_loads(&self, budget: usize, is_drawable: impl Fn(&str) -> bool) -> Vec<String> {
        let mut out: Vec<String> = self
            .requests
            .iter()
            .filter(|k| !self.failed.contains(k.as_str()) && !is_drawable(k.as_str()))
            .cloned()
            .collect();
        out.sort();
        out.truncate(budget);
        out
    }

    /// Drain this frame's unload + load requests against the persistent renderer.
    /// Unloads first, then up to [`IMAGE_LOAD_BUDGET`] decodes; failures are
    /// recorded so they aren't retried. Called once per frame after `draw()`.
    pub fn flush(&mut self, hud: &mut UiRenderer) {
        let unloads: Vec<String> = self.unloads.drain().collect();
        for k in unloads {
            hud.unload_image(&k);
            self.sizes.remove(&k);
            self.probed_sizes.remove(&k);
            self.nine_slices.retain(|(p, _, _), _| p != &k);
            // Allow a previously-failed path to be retried after an explicit
            // unload (e.g. the file was fixed and the mod re-requests it).
            self.failed.remove(&k);
        }
        for k in &self.requests {
            if !self.sizes.contains_key(k)
                && hud.has_sprite(k)
                && let Some(sz) = hud.image_size(k)
            {
                self.sizes.insert(k.clone(), sz);
            }
        }
        let to_load = self.pending_loads(IMAGE_LOAD_BUDGET, |k| hud.has_sprite(k));
        for k in to_load {
            match hud.load_image_file(&k, wgpu_gameui::Placement::default()) {
                Ok(_) => {
                    let sz = hud.image_size(&k).unwrap_or((0, 0));
                    self.sizes.insert(k, sz);
                }
                Err(e) => {
                    log::warn!("UiImage: failed to load '{k}': {e}");
                    self.failed.insert(k);
                }
            }
        }
        self.requests.clear();

        // Register any requested nine-slice variants whose underlying sprite is
        // now available in the renderer.
        let ns_reqs: Vec<(String, u32, u32)> = self.nine_slice_requests.drain().collect();
        for (path, bw, bh) in ns_reqs {
            let key = (path.clone(), bw, bh);
            if self.nine_slices.contains_key(&key) {
                continue;
            }
            if let Some(sprite) = hud.sprite_id(&path) {
                let (tw, th) = self
                    .sizes
                    .get(&path)
                    .copied()
                    .or_else(|| hud.image_size(&path))
                    .unwrap_or((0, 0));
                let border = clamp_nine_slice_border(bw, bh, tw, th);
                let ns_name = format!("{path}#9s:{bw},{bh}");
                let id = hud.register_nine_slice(&ns_name, sprite, border);
                self.nine_slices.insert(key, id);
            }
        }
    }
}

/// Current text style, pushed/popped in parallel with `UiPush`/`UiPop`.
///
/// Mirrors the Teardown "text context" state set by `UiFont`,
/// `UiTextAlignment`, `UiWordWrap`, `UiTextLineSpacing`, `UiTextOutline` and
/// `UiTextShadow`, applied to the next `UiText`/`UiTextEllipsis`.
#[derive(Clone)]
struct TextStyle {
    font: Option<FontHandle>,
    weight: Weight,
    size: f32,
    /// Horizontal alignment of text within its wrap box (`UiTextAlignment`).
    align: TextAlign,
    /// Word-wrap width (`UiWordWrap`); `None` keeps the single-measured-line
    /// behaviour (no wrap), matching the prior `UiText`.
    wrap_width: Option<f32>,
    /// Override line height / line spacing (`UiTextLineSpacing`).
    line_spacing: Option<f32>,
    /// Outline `(r, g, b, a, thickness_px)` (`UiTextOutline`), channels 0..=255.
    outline: Option<(u8, u8, u8, u8, f32)>,
    /// Drop shadow `(r, g, b, a, distance_px, blur_px)` (`UiTextShadow`).
    shadow: Option<(u8, u8, u8, u8, f32, f32)>,
    /// Toggle fixed line height (`UiTextUniformHeight`).
    uniform_height: bool,
    /// Button hover color multiply (`UiButtonHoverColor`).
    btn_hover_color: Option<[f32; 4]>,
    /// Button press color multiply (`UiButtonPressColor`).
    btn_press_color: Option<[f32; 4]>,
    /// Button press offset (`UiButtonPressDist`).
    btn_press_dist: [f32; 2],
    /// Button text truncation (`UiButtonTextHandling`, type=2).
    btn_text_truncate: bool,
    /// Button nine-slice background (`UiButtonImageBox`).
    btn_image: Option<ButtonImageStyle>,
    /// Slider hover color filter (`UiSliderHoverColorFilter`).
    slider_hover_filter: Option<[f32; 4]>,
    /// Slider thumb size (`UiSliderThumbSize`).
    slider_thumb_size: Option<[f32; 2]>,
    /// Disable `[[...]]` inline icon / rich-text wildcard parsing (`UiTextDisableWildcards`).
    disable_wildcards: bool,
    /// Underline subsequent text (`UiTextUnderline`).
    underline: bool,
}

/// Nine-slice background for buttons (`UiButtonImageBox`).
#[derive(Clone)]
struct ButtonImageStyle {
    path: String,
    border: [f32; 2],
    tint: [f32; 4],
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font: None,
            weight: Weight::NORMAL,
            size: DEFAULT_FONT_SIZE,
            align: TextAlign::Left,
            wrap_width: None,
            line_spacing: None,
            outline: None,
            shadow: None,
            uniform_height: false,
            btn_hover_color: None,
            btn_press_color: None,
            btn_press_dist: [0.0, 0.0],
            btn_text_truncate: false,
            btn_image: None,
            slider_hover_filter: None,
            slider_thumb_size: None,
            disable_wildcards: false,
            underline: false,
        }
    }
}

/// A parsed segment from Teardown's inline `[[...]]` UI text markup
/// (e.g. `[[common/refresh_ico.png;iconsize=24,24]] Refresh` or
/// `[[game://options/;label=loc@UI_...;id=game;color=#FFFF7F;]]`).
enum InlineSegment {
    Text {
        text: String,
        color: Option<[u8; 3]>,
        link_id: Option<String>,
    },
    Icon {
        path: String,
        w: f32,
        h: f32,
    },
}

fn parse_inline_color(raw: &str) -> Option<[u8; 3]> {
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() >= 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            return Some([r, g, b]);
        }
        return None;
    }
    let mut parts = s.split(',').filter_map(|p| p.trim().parse::<u8>().ok());
    Some([parts.next()?, parts.next()?, parts.next()?])
}

fn looks_like_image_path(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    lower.ends_with(".png")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".webp")
        || lower.ends_with(".tga")
        || lower.ends_with(".dds")
}

/// Parse a Teardown UI string into plain-text and inline-icon segments.
/// Returns `None` if there are no valid `[[...]]` tags (fast path for normal text).
fn parse_inline_segments(
    text: &str,
    font_sz: f32,
    disable_wildcards: bool,
) -> Option<Vec<InlineSegment>> {
    if disable_wildcards || !text.contains("[[") {
        return None;
    }
    let mut out = Vec::new();
    let mut rest = text;
    let mut found_tag = false;
    while let Some(open) = rest.find("[[") {
        let after_open = &rest[open + 2..];
        let Some(close) = after_open.find("]]") else {
            break;
        };
        let before = &rest[..open];
        let inner = &after_open[..close];

        let mut parts = inner.split(';');
        let head = parts.next().unwrap_or("").trim();
        let mut icon_w = font_sz;
        let mut icon_h = font_sz;
        let mut color: Option<[u8; 3]> = None;
        let mut label: Option<String> = None;
        let mut link_id: Option<String> = None;
        for param in parts {
            if param.trim().is_empty() {
                continue;
            }
            if let Some((k, raw_v)) = param.split_once('=') {
                let k = k.trim();
                let v = raw_v.trim();
                if k.eq_ignore_ascii_case("iconsize")
                    && let Some((ws, hs)) = v.split_once(',')
                    && let (Ok(w), Ok(h)) = (ws.trim().parse::<f32>(), hs.trim().parse::<f32>())
                    && w > 0.0
                    && h > 0.0
                {
                    icon_w = w;
                    icon_h = h;
                } else if k.eq_ignore_ascii_case("color") {
                    color = parse_inline_color(v);
                } else if k.eq_ignore_ascii_case("label") {
                    // Preserve leading/trailing spaces inside `label=...` (Teardown's
                    // RichTextHelpers emits per-word `[[format;label=word ;color=...]]` chunks).
                    label = Some(if raw_v.starts_with("loc@") {
                        crate::hooks::translate_text(v)
                    } else {
                        raw_v.to_string()
                    });
                } else if k.eq_ignore_ascii_case("id") {
                    link_id = Some(v.to_string());
                }
            }
        }

        let parsed = if looks_like_image_path(head) {
            Some(InlineSegment::Icon {
                path: head.to_string(),
                w: icon_w,
                h: icon_h,
            })
        } else if head.starts_with("game://") || label.is_some() {
            let display = label.unwrap_or_else(|| head.to_string());
            Some(InlineSegment::Text {
                text: display,
                color,
                link_id: link_id.or_else(|| Some(head.to_string())),
            })
        } else if let Some(action) = head
            .strip_prefix("menu:")
            .or_else(|| matches!(head, "lmb" | "rmb" | "mmb").then_some(head))
        {
            match action {
                "lmb" | "rmb" | "mmb" => Some(InlineSegment::Icon {
                    path: format!("common/key_icons/white/{action}.png"),
                    w: icon_w,
                    h: icon_h,
                }),
                "menu_accept" => Some(InlineSegment::Text {
                    text: "[Enter]".to_string(),
                    color,
                    link_id: None,
                }),
                "menu_cancel" | "pause" => Some(InlineSegment::Text {
                    text: "[Esc]".to_string(),
                    color,
                    link_id: None,
                }),
                "interact" => Some(InlineSegment::Text {
                    text: "[E]".to_string(),
                    color,
                    link_id: None,
                }),
                "menu_prev" => Some(InlineSegment::Text {
                    text: "[Q]".to_string(),
                    color,
                    link_id: None,
                }),
                "menu_next" => Some(InlineSegment::Text {
                    text: "[E]".to_string(),
                    color,
                    link_id: None,
                }),
                _ => None,
            }
        } else {
            None
        };

        if let Some(seg) = parsed {
            if !before.is_empty() {
                out.push(InlineSegment::Text {
                    text: before.to_string(),
                    color: None,
                    link_id: None,
                });
            }
            out.push(seg);
            found_tag = true;
            rest = &after_open[close + 2..];
        } else {
            // Not a recognized wildcard — keep literal up through `]]` and advance.
            let literal_end = open + 2 + close + 2;
            out.push(InlineSegment::Text {
                text: rest[..literal_end].to_string(),
                color: None,
                link_id: None,
            });
            rest = &rest[literal_end..];
        }
    }
    if !found_tag {
        return None;
    }
    if !rest.is_empty() {
        out.push(InlineSegment::Text {
            text: rest.to_string(),
            color: None,
            link_id: None,
        });
    }
    Some(out)
}

enum InlineToken<'a> {
    Text {
        text: &'a str,
        color: Option<[u8; 3]>,
        link_id: Option<&'a str>,
        w: f32,
        h: f32,
    },
    Icon {
        path: &'a str,
        w: f32,
        h: f32,
    },
}

struct InlineLine<'a> {
    tokens: Vec<InlineToken<'a>>,
    width: f32,
    height: f32,
}

fn layout_inline_segments<'a>(
    list: &mut wgpu_gameui::DrawList,
    segments: &'a [InlineSegment],
    font_sz: f32,
    font: Option<&FontHandle>,
    wrap_width: Option<f32>,
) -> (Vec<InlineLine<'a>>, f32, f32) {
    let min_line_h = list
        .measure_text_with_font("Mg", font_sz, None, font)
        .1
        .max(font_sz);
    let max_w = wrap_width.filter(|w| *w > 0.0);
    let mut lines: Vec<InlineLine<'a>> = vec![InlineLine {
        tokens: Vec::new(),
        width: 0.0,
        height: min_line_h,
    }];

    for seg in segments {
        match seg {
            InlineSegment::Icon { path, w, h } => {
                let cur = lines.last_mut().unwrap();
                if let Some(limit) = max_w
                    && !cur.tokens.is_empty()
                    && cur.width + *w > limit
                {
                    lines.push(InlineLine {
                        tokens: Vec::new(),
                        width: 0.0,
                        height: min_line_h,
                    });
                }
                let cur = lines.last_mut().unwrap();
                cur.tokens.push(InlineToken::Icon {
                    path: path.as_str(),
                    w: *w,
                    h: *h,
                });
                cur.width += *w;
                cur.height = cur.height.max(*h);
            }
            InlineSegment::Text {
                text,
                color,
                link_id,
            } => {
                let mut first_nl = true;
                for raw_line in text.split('\n') {
                    if !first_nl {
                        lines.push(InlineLine {
                            tokens: Vec::new(),
                            width: 0.0,
                            height: min_line_h,
                        });
                    }
                    first_nl = false;
                    if raw_line.is_empty() {
                        continue;
                    }
                    if max_w.is_none() {
                        let (tw, th) = list.measure_text_with_font(raw_line, font_sz, None, font);
                        let cur = lines.last_mut().unwrap();
                        cur.tokens.push(InlineToken::Text {
                            text: raw_line,
                            color: *color,
                            link_id: link_id.as_deref(),
                            w: tw,
                            h: th,
                        });
                        cur.width += tw;
                        cur.height = cur.height.max(th);
                        continue;
                    }
                    let limit = max_w.unwrap();
                    // Split into whitespace-preserving runs (word + trailing spaces) for clean wrapping.
                    let bytes = raw_line.as_bytes();
                    let mut i = 0;
                    while i < bytes.len() {
                        let start = i;
                        let is_ws = bytes[i].is_ascii_whitespace();
                        while i < bytes.len() && bytes[i].is_ascii_whitespace() == is_ws {
                            i += 1;
                        }
                        let piece = &raw_line[start..i];
                        let (tw, th) = list.measure_text_with_font(piece, font_sz, None, font);
                        let cur = lines.last_mut().unwrap();
                        if is_ws && cur.tokens.is_empty() {
                            // Drop leading whitespace right after a soft wrap.
                            continue;
                        }
                        if !is_ws && !cur.tokens.is_empty() && cur.width + tw > limit {
                            // Trim trailing whitespace token on the wrapped line so centered alignment stays tight.
                            if let Some(InlineToken::Text {
                                text: last_t,
                                w: last_w,
                                ..
                            }) = cur.tokens.last()
                                && last_t.chars().all(|c| c.is_whitespace())
                            {
                                cur.width = (cur.width - *last_w).max(0.0);
                                cur.tokens.pop();
                            }
                            lines.push(InlineLine {
                                tokens: Vec::new(),
                                width: 0.0,
                                height: min_line_h,
                            });
                        }
                        let cur = lines.last_mut().unwrap();
                        cur.tokens.push(InlineToken::Text {
                            text: piece,
                            color: *color,
                            link_id: link_id.as_deref(),
                            w: tw,
                            h: th,
                        });
                        cur.width += tw;
                        cur.height = cur.height.max(th);
                    }
                }
            }
        }
    }

    let max_line_w = lines.iter().map(|l| l.width).fold(0.0_f32, f32::max);
    let total_h: f32 = lines.iter().map(|l| l.height).sum();
    (lines, max_line_w, total_h.max(min_line_h))
}

fn measure_inline_segments(
    list: &mut wgpu_gameui::DrawList,
    segments: &[InlineSegment],
    font_sz: f32,
    font: Option<&FontHandle>,
    wrap_width: Option<f32>,
) -> (f32, f32) {
    let (_lines, w, h) = layout_inline_segments(list, segments, font_sz, font, wrap_width);
    (w, h)
}

/// Draw `segments` in a box at (`start_x`, `start_y`), and return the id of the
/// link clicked. Only `links` take the pointer: a key's label leaves it to the
/// key.
#[allow(clippy::too_many_arguments)]
fn draw_inline_segments_at(
    ctx: &mut UiCtx,
    style: &TextStyle,
    font_sz: f32,
    segments: &[InlineSegment],
    start_x: f32,
    start_y: f32,
    box_w: f32,
    box_h: f32,
    wrap_width: Option<f32>,
    links: bool,
) -> Option<String> {
    let ui_ptr = ctx.ui;
    let clicked_flag = ctx.input.mouse_clicked;
    let (mx, my) = (ctx.input.mouse_x, ctx.input.mouse_y);
    let (in_clip, local_mouse) = {
        // SAFETY: valid during draw().
        let ui = unsafe { &mut *ui_ptr };
        let in_clip = ui.is_in_clip_region(mx, my);
        let inv = ui.list().current_transform().inverse();
        (in_clip, inv.transform_point([mx, my]))
    };
    // SAFETY: valid during draw().
    let (lines, _max_w, total_h) = {
        let list = unsafe { (*ui_ptr).list() };
        layout_inline_segments(list, segments, font_sz, style.font.as_ref(), wrap_width)
    };
    let mut clicked_link: Option<String> = None;
    let mut cursor_y = start_y + ((box_h - total_h).max(0.0)) * 0.5;
    for line in &lines {
        let align_dx = match style.align {
            TextAlign::Left | TextAlign::Start => 0.0,
            TextAlign::Center => ((box_w - line.width) * 0.5).max(0.0),
            TextAlign::Right | TextAlign::End => (box_w - line.width).max(0.0),
        };
        let mut cursor_x = start_x + align_dx;
        for tok in &line.tokens {
            match tok {
                InlineToken::Icon { path, w, h } => {
                    let resolved = resolve_ui_path(ctx, path);
                    let iy = cursor_y + (line.height - *h) * 0.5;
                    if image_size_of(ctx, &resolved).is_some() {
                        // SAFETY: valid during draw(); disjoint from ctx.image.
                        unsafe { (*ui_ptr).list().icon(&resolved, cursor_x, iy, *w, *h) };
                    }
                    request_image(ctx, &resolved);
                    cursor_x += *w;
                }
                InlineToken::Text {
                    text,
                    color,
                    link_id,
                    w: stw,
                    h: sth,
                } => {
                    if text.is_empty() {
                        continue;
                    }
                    let ty = cursor_y + (line.height - *sth) * 0.5;
                    let link_rect = Rect::new(cursor_x, ty, *stw, *sth);
                    if links
                        && let Some(lid) = link_id
                        && pointer::reaches(ctx, link_rect)
                        && clicked_flag
                        && in_clip
                        && clicked_link.is_none()
                        && link_rect.contains(local_mouse[0], local_mouse[1])
                    {
                        clicked_link = Some((*lid).to_string());
                    }
                    // SAFETY: valid during draw().
                    let ui = unsafe { &mut *ui_ptr };
                    let scaled = is_lua_scaled(ui, ctx.root_transform_inv);
                    let list = ui.list();
                    let [r, g, b] = color.unwrap_or([255, 255, 255]);
                    let blk = apply_text_style(
                        TextBlock::new(*text, cursor_x, ty)
                            .with_size(font_sz)
                            .with_color(r, g, b)
                            .with_max_width(stw.max(1.0))
                            .with_wrap(WrapMode::None),
                        style,
                    )
                    .with_hinting(!scaled);
                    list.text(blk);
                    cursor_x += *stw;
                }
            }
        }
        cursor_y += line.height;
    }
    clicked_link
}

/// Convert a Teardown 0..=1 float channel to an 0..=255 byte.
fn chan(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Stable [`DragId`] for a `UiSlider` derived from its `path` string. Teardown
/// uses the path as the slider's identity, so two distinct sliders just need
/// distinct paths — this is more robust than draw-order ids (survives
/// conditional/reordered draws).
fn slider_id(path: &str) -> DragId {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut h);
    h.finish()
}

/// Stable [`FocusId`] for a component derived from its string id (used by
/// `UiForceFocus`, `UiIsComponentInFocus`, etc.). Uses the same hash as
/// `slider_id` so a single naming scheme works across focus/drag ids.
fn focus_id_from_str(id: &str) -> FocusId {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    id.hash(&mut h);
    h.finish()
}

/// Parse a Teardown text-alignment string (`UiTextAlignment`) — only the
/// horizontal component is meaningful for text. Last horizontal token wins;
/// unknown/vertical tokens are ignored.
fn parse_text_align(spec: &str) -> TextAlign {
    let mut align = TextAlign::Left;
    for token in spec.split_ascii_whitespace() {
        match token {
            "left" => align = TextAlign::Left,
            "center" => align = TextAlign::Center,
            "right" => align = TextAlign::Right,
            _ => {}
        }
    }
    align
}

/// Returns `true` when the active Lua UI transform has a non-unit scale in
/// virtual-canvas space (e.g. `UiScale(factor)` / `UiScale(1, factor)` during
/// menu fade/zoom animations). While actively scaled, text reuses existing MSDF
/// atlas tiles instead of generating throwaway per-pixel-size hinted entries.
fn is_lua_scaled(ui: &mut UiContext<'_>, inv: wgpu_gameui::Affine2) -> bool {
    let (sx, sy) = ui.current_scale();
    let p0 = inv.transform_point([0.0, 0.0]);
    let px = inv.transform_point([1.0, 0.0]);
    let py = inv.transform_point([0.0, 1.0]);
    let inv_sx = (px[0] - p0[0]).hypot(px[1] - p0[1]).max(1e-6);
    let inv_sy = (py[0] - p0[0]).hypot(py[1] - p0[1]).max(1e-6);
    let vsx = sx * inv_sx;
    let vsy = sy * inv_sy;
    (vsx - 1.0).abs() > 1e-3 || (vsy - 1.0).abs() > 1e-3
}

/// Apply the per-frame text style (font, align, wrap, line spacing, outline,
/// shadow) to a freshly-built `TextBlock`.
fn apply_text_style(mut block: TextBlock, style: &TextStyle) -> TextBlock {
    block = block.with_align(style.align);
    if let Some(ls) = style.line_spacing {
        // Teardown's `UiTextLineSpacing(px)` specifies *extra* pixels between
        // wrapped lines (default 0), whereas `TextBlock::line_height` is the
        // total line-box height in pixels.
        block.line_height = (block.line_height + ls).max(1.0);
    }
    if let Some((r, g, b, a, frac)) = style.outline {
        // Teardown outline thickness is a fraction of font size; the MSDF
        // renderer wants screen pixels.
        block = block.with_outline(r, g, b, a, frac * style.size);
    }
    if let Some((r, g, b, a, dist, blur)) = style.shadow {
        block = block.with_shadow(r, g, b, a, dist, dist, blur);
    }
    if let Some(font) = style.font.clone() {
        block = block.with_font(font);
    }
    if style.weight != Weight::NORMAL {
        block = block.with_weight(style.weight);
    }
    if style.underline && !block.content.is_empty() {
        let len = block.content.len();
        block = block.with_style_ranges(vec![TextStyleRange {
            range: 0..len,
            color: None,
            underline: Underline::Inherit,
        }]);
    }
    block
}

/// Frame-scoped context the `Ui*` bindings read. Pointers are valid only while
/// a [`CtxGuard`] from [`enter`] is alive.
struct UiCtx {
    /// Lifetime-erased pointer to the frame's `UiContext`. Valid only during a
    /// `draw()` call (see module safety invariant).
    ui: *mut UiContext<'static>,
    /// Lifetime-erased pointer to the frame's `FocusState`. Valid only during
    /// `draw()` (see module safety invariant).
    focus: *mut FocusState,
    screen: (f32, f32),
    /// Real logical viewport size in the space `ui.list().current_transform()` maps INTO.
    /// Equal to `screen` for native HUD draws; equal to the actual logical window (or
    /// `<screen>` render target) size for Teardown virtual-canvas draws (`1920×1080`).
    /// Used by `UiWorldToPixel` / `UiPixelToWorld` so 3D NDC projects into real viewport
    /// pixels before `current_transform().inverse()` converts back to local UI space.
    viewport: (f32, f32),
    /// Never empty; the top entry is the current style.
    text_style: Vec<TextStyle>,
    /// Pushed/popped fill image stack set by `UiFillImage(path)` and consumed by
    /// `UiRect`, `UiRoundedRect`, and `UiCircle` (Teardown 2.2.0 semantics).
    fill_image_stack: Vec<Option<String>>,
    /// Pointer to the `UiScript`-owned font cache. Valid only during `draw()`.
    fonts: *mut FontCache,
    font_system: FontSystemHandle,
    /// This frame's pointer input, mutated by scroll bindings (wheel/consume).
    input: InputState,
    /// Pointer to the `UiScript`-owned per-id scroll state. Valid only during
    /// `draw()`.
    scroll_states: *mut HashMap<String, ScrollState>,
    /// Open `UiBeginScroll` regions awaiting their `UiEndScroll` (supports
    /// nesting).
    scroll_stack: Vec<OpenScroll>,
    /// The surface's hit scene ([`set_scene`]); null without one, and widgets
    /// then test the pointer without knowing what covers them.
    scene: *mut UiScene,
    /// Pointer to the `UiScript`-owned slider drag arbiter. Valid only during
    /// `draw()`. Persisted across frames so a drag survives the frame boundary.
    drag_capture: *mut DragCapture,
    /// Which slider owned the drag at the *start* of this frame (snapshot of
    /// `DragCapture::active()`). Used to detect the release edge for `UiSlider`'s
    /// `done` return without a per-id history set (at most one drag is active).
    slider_prev_active: Option<DragId>,
    /// Pointer to the `UiScript`-owned image request/size state. Valid only
    /// during `draw()`. The image bindings push load/unload requests here and
    /// read cached sizes; the game drains it after `draw()` (see
    /// [`ImageState::flush`]).
    image: *mut ImageState,
    /// Pointer to the `UiScript`-owned scene-tree collapse state, persisted
    /// across frames so disclosure-triangle toggles survive. Valid only during
    /// `draw()`. Drives `UiTreeRow` / `UiTreeIsExpanded`.
    tree_state: *mut TreeState,
    /// Pointer to the `UiScript`-owned text editors, keyed by focus id. Valid
    /// only during `draw()`. Entries back in-place renames, numeric edits, and
    /// persistent multiline text areas.
    tree_text_inputs: *mut HashMap<FocusId, TextInput>,
    /// Pointer to the `UiScript`-owned cursor accumulator. Valid only during
    /// `draw()`. Widget bindings request icons through this; the game drains it
    /// after `draw()` via `UiScript::take_cursor`.
    cursor: *mut CursorState,
    /// Camera view-projection matrix (column-major) for `UiWorldToPixel`.
    view_proj: [[f32; 4]; 4],
    /// Camera world position for `UiPixelToWorld` ray direction.
    #[allow(dead_code)]
    camera_pos: [f32; 3],
    /// Stack of input-disabled flags, scoped to `UiPush`/`UiPop`. When any
    /// entry is `true`, `UiReceivesInput()` returns false and widgets skip
    /// interaction.
    input_disabled_stack: Vec<bool>,
    /// Pointer to the `UiScript`-owned blur request. `UiBlur(amount)` writes
    /// here; the game drains it after `draw()`.
    blur_request: *mut Option<f32>,
    /// Pointer to the `UiScript`-owned make-interactive flag. `UiMakeInteractive`
    /// sets it; the game drains it after `draw()`.
    make_interactive: *mut bool,
    /// Last-drawn rect of the focused widget, for `UiFocusedComponentRect`.
    /// Updated by widget bindings that register focus.
    focused_widget_rect: Option<Rect>,
    /// Navigation: ignore all nav components for the rest of this frame
    /// (`UiIgnoreNavigation`).
    nav_ignore: bool,
    /// Navigation: skip the nav update this frame (`UiNavSkipUpdate`).
    nav_skip_update: bool,
    /// Stack of nav groups (`UiNavGroupBegin`/`UiNavGroupEnd`). Each group
    /// tracks its component count hint (`UiNavGroupSize`).
    nav_groups: Vec<NavGroup>,
    /// Pointer to the `UiScript`-owned tooltip layer. `UiTooltip` pushes
    /// regions here; the game renders them after `draw()`.
    tooltip_layer: *mut TooltipLayer,
    /// Pointer to the `UiScript`-owned toast stack. `UiToast` pushes toasts
    /// here; the game ages them and renders after `draw()`.
    toast_stack: *mut ToastStack,
    /// Optional Teardown mod root directory for resolving `MOD/...` asset paths.
    mod_root: Option<PathBuf>,
    /// One-shot UI sounds requested via `UiSound(path [, volume])` this frame.
    ui_sounds: Vec<(String, f32)>,
    /// Per-frame ordinal per `UiSlider` path so multiple sliders sharing the same
    /// thumb texture path get distinct drag IDs.
    slider_seq: HashMap<String, u32>,
    /// Inverse of the outer virtual-canvas transform (identity for native HUD;
    /// 1920x1080 fit transform for Teardown mod `draw()`).
    root_transform_inv: Affine2,
    /// True during Teardown mod `draw()` calls: `UiText`/`UiTextButton` do NOT
    /// implicitly advance the cursor (matching Teardown's explicit `UiTranslate`
    /// model), and `UiTextButton` draws with the active `UiFont` size.
    teardown_compat: bool,
    /// Last drawn UI item dimensions (`UiGetItemSize`).
    last_item_size: (f32, f32),
    /// `UiAutoTranslate(bool)` toggle.
    auto_translate: bool,
    /// Nested layout measurement frames (`UiBeginFrame` / `UiFrameOccupy` / `UiEndFrame`).
    frame_stack: Vec<UiFrameBounds>,
    /// Stack of `UiFrameSkipItem` depth limits (pushed/popped by `UiPush`/`UiPop`).
    /// Top value `k` means: skip recording items into `frame_stack[0..k]`, while
    /// frames pushed at index `>= k` (such as a nested `UiBeginFrame()` inside
    /// `Ui.ScrollableArea`) continue measuring normally.
    frame_skip_limit_stack: Vec<usize>,
    /// Per-frame audio mute attenuation (`UiMute`).
    mute_amount: f32,
    /// Per-frame counter for anonymous Teardown `UiTextInput(text, w, h, ...)` calls.
    text_input_seq: u32,
    /// Teardown separates `UiColor` (draw color, replaced) from `UiColorFilter`
    /// (multiplicative filter, composed). The active DrawList tint is always
    /// `draw_color * color_filter`.
    draw_color_stack: Vec<[f32; 4]>,
    color_filter_stack: Vec<[f32; 4]>,
    /// Nesting depth of `UiModalBegin` / `UiModalEnd` (for error unwinding).
    modal_depth: usize,
    /// Active in-world `<screen>` entity handle for `UiGetScreen()` (`0` for HUD/mods).
    current_screen_handle: u32,
    /// Optional pointer to `UiScript::blur_breaks` recording `(layer_index, amount)`
    /// whenever `UiBlur(amount)` splits the layer stack mid-frame so earlier UI
    /// (such as the top menu bar and dropdowns) gets blurred together with the 3D scene.
    blur_breaks: *mut Vec<(usize, f32)>,
    /// Next index that `LayerStack::push_*` will assign in `layers.layers()`.
    next_layer_index: usize,
    /// Number of popup layers opened by `UiBlur` inside the current scope (closed
    /// before `UiContext` drops via `close_blur_layers`).
    blur_layer_depth: usize,
    /// Per-shape frosted-glass blur factor set by `UiBackgroundBlur(amount)`
    /// (scoped to `UiPush`/`UiPop`; distinct from full-screen `UiBlur`).
    bg_blur_stack: Vec<f32>,
    /// Mirror of transform + tint saved at each `UiPush`, so mid-frame layer splits
    /// (`UiBlur` -> `push_blur_layer`) reproduce the exact ancestor stack instead of
    /// collapsing intermediate `UiPop` levels back to `(0, 0)`.
    saved_transforms: Vec<Affine2>,
    saved_tints: Vec<[f32; 4]>,
    /// Start index into `saved_transforms`/`saved_tints` for the active layer
    /// (pushed by `UiModalBegin`, popped by `UiModalEnd`).
    layer_push_base_stack: Vec<usize>,
    /// Active vertical alignment mirror (`0 = Top`, `1 = Middle`, `2 = Bottom`)
    /// so `teardown_compat` `UiText` can trim cosmic-text's top line-box leading
    /// to match Teardown's cap-top `UiAlign("top")` positioning.
    align_v_stack: Vec<u8>,
    /// Active modal ordinal at each `UiPush` depth (`0` = outside any modal).
    /// Popped automatically on `UiPop` (matching Teardown's `UiModalBegin` docs:
    /// "Modality is part of the current state and will be lost if modal state is
    /// popped") and restored on explicit `UiModalEnd`.
    modal_id_stack: Vec<u32>,
    /// Previous modal IDs displaced by `UiModalBegin`, tagged with `modal_id_stack.len()`
    /// so explicit `UiModalEnd` restores the right enclosing modal even if an inner
    /// `UiPush() .. UiModalBegin() .. UiPop()` never called `UiModalEnd`.
    modal_prev_ids: Vec<(usize, u32)>,
    /// When true (offscreen 3D world `<screen>` texture renders), bypass the
    /// HUD-wide `MODAL_ARBITER` so background monitor ticks do not read or mutate
    /// main-screen modal state.
    ignore_modal_arbiter: bool,
}

/// A `UiBeginScroll` region awaiting its `UiEndScroll`.
struct OpenScroll {
    id: String,
    /// The viewport in **local** (pre-transform) space, with the begin-time
    /// `transform`, so `UiEndScroll` can rebuild the matching `ScrollView` for
    /// its bars and localize the mouse into the same space — see
    /// `UiBeginScroll` for why this avoids the double-transform.
    viewport: Rect,
    transform: Affine2,
    begun: ScrollBegin,
    area: pointer::OpenArea,
    /// `mouse_consumed` as it was outside the region.
    outer_consumed: bool,
    /// The layer it was opened on.
    layer: Option<usize>,
}

/// Canvas-space bounding box accumulated inside `UiBeginFrame()` .. `UiEndFrame()`.
#[derive(Clone, Copy, Debug, Default)]
struct UiFrameBounds {
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
    has_item: bool,
}

impl UiFrameBounds {
    fn include(&mut self, r: Rect) {
        if !self.has_item {
            self.min_x = r.x;
            self.min_y = r.y;
            self.max_x = r.x + r.width;
            self.max_y = r.y + r.height;
            self.has_item = true;
        } else {
            self.min_x = self.min_x.min(r.x);
            self.min_y = self.min_y.min(r.y);
            self.max_x = self.max_x.max(r.x + r.width);
            self.max_y = self.max_y.max(r.y + r.height);
        }
    }

    fn size(&self) -> (f32, f32) {
        if self.has_item {
            (
                (self.max_x - self.min_x).max(0.0),
                (self.max_y - self.min_y).max(0.0),
            )
        } else {
            (0.0, 0.0)
        }
    }
}

/// A navigation group scope, tracking the component count hint.
#[derive(Clone, Debug)]
struct NavGroup {
    /// Hint for how many components this group will contain.
    size_hint: usize,
    /// Count of components added to this group so far.
    count: usize,
}

/// Cross-frame immediate-mode modal input arbiter (`UiModalBegin(force)`).
///
/// In Teardown's immediate-mode UI, lower windows (e.g. `ModManager.Window`)
/// draw *before* higher `onTop` dialogs (e.g. `PlayOptionsDialogPlayMode`) or
/// `UiDrawLater` dropdown popups. Tracking the winning modal ordinal across
/// frames lets every earlier window know whether a higher-priority modal is
/// active above it so clicks on a modal's buttons cannot click through to list
/// rows or windows underneath.
#[derive(Default)]
struct ModalArbiter {
    /// Winning modal ordinal from the previous completed frame (`0` = none).
    prev_winner: u32,
    /// Monotonic ordinal assigned to each `UiModalBegin` in the current frame.
    next_id: u32,
    /// Winning modal ordinal seen so far in the current frame (`0` = none).
    cur_winner: u32,
}

impl ModalArbiter {
    fn advance_frame(&mut self) {
        self.prev_winner = self.cur_winner;
        self.next_id = 0;
        self.cur_winner = 0;
    }

    fn begin_modal(&mut self, force: bool) -> u32 {
        self.next_id = self.next_id.saturating_add(1);
        let id = self.next_id;
        if force || self.cur_winner == 0 {
            self.cur_winner = id;
        }
        id
    }
}

thread_local! {
    static UI: RefCell<Option<UiCtx>> = const { RefCell::new(None) };
    static MODAL_ARBITER: RefCell<ModalArbiter> = RefCell::new(ModalArbiter::default());
}

/// Monotonic per-rendered-frame counter exposed to Lua via `UiGetFrameNo()`.
/// Starts at 1 and is incremented once per rendered frame in
/// `UiScript::begin_cursor_frame()`, so the first frame reports `2` (ensuring
/// Teardown's `ui_object.lua` `_frame = 0` check `frame ~= self._frame + 1`
/// fires `onAppear` even on frame 1) while every call within the same frame
/// observes the exact same frame number.
static UI_FRAME_NO: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub fn advance_frame_no() {
    UI_FRAME_NO.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    MODAL_ARBITER.with(|m| m.borrow_mut().advance_frame());
}

/// Clear the modal-arbiter frame state (for isolated unit tests).
pub fn reset_modal_arbiter_for_test() {
    MODAL_ARBITER.with(|m| *m.borrow_mut() = ModalArbiter::default());
}

fn current_frame_no() -> u64 {
    UI_FRAME_NO.load(std::sync::atomic::Ordering::Relaxed)
}

/// RAII guard that clears the thread-local context on drop — including on a Lua
/// error or panic unwind, so a stale pointer never survives the call.
pub struct CtxGuard;

impl Drop for CtxGuard {
    fn drop(&mut self) {
        UI.with(|c| *c.borrow_mut() = None);
    }
}

/// Install the frame context and return a guard that clears it on drop.
///
/// The `&mut` borrows are converted to raw pointers; the caller must keep the
/// referenced values (`ui`, `fonts`) alive and untouched until the guard drops.
#[allow(clippy::too_many_arguments)]
pub fn enter<'a>(
    ui: &mut UiContext<'a>,
    theme: &Theme,
    screen: (f32, f32),
    fonts: &mut FontCache,
    font_system: FontSystemHandle,
    input: InputState,
    scroll_states: &mut HashMap<String, ScrollState>,
    drag_capture: &mut DragCapture,
    image: &mut ImageState,
    focus: &mut FocusState,
    tree_state: &mut TreeState,
    tree_text_inputs: &mut HashMap<FocusId, TextInput>,
    cursor: &mut CursorState,
    blur_request: &mut Option<f32>,
    make_interactive: &mut bool,
    view_proj: [[f32; 4]; 4],
    camera_pos: [f32; 3],
    tooltip_layer: &mut TooltipLayer,
    toast_stack: &mut ToastStack,
) -> CtxGuard {
    // Erase the borrow lifetimes into raw pointers. Sound because the guard's
    // lifetime is strictly shorter than the borrows at the call site, and the
    // context is single-threaded and non-reentrant. The `'a`→`'static` cast is
    // necessary to launder the lifetime for storage; clippy can't see lifetimes
    // in the cast types, so it mistakes it for a no-op.
    #[allow(clippy::unnecessary_cast)]
    let ui_ptr = ui as *mut UiContext<'a> as *mut UiContext<'static>;
    let fonts_ptr = fonts as *mut FontCache;
    let scroll_ptr = scroll_states as *mut HashMap<String, ScrollState>;
    // Snapshot the active drag *before* erasing the borrow so `UiSlider` can see
    // last frame's owner (this frame's slider draws may release it).
    let slider_prev_active = drag_capture.active();
    let drag_ptr = drag_capture as *mut DragCapture;
    let image_ptr = image as *mut ImageState;
    let focus_ptr = focus as *mut FocusState;
    let tree_state_ptr = tree_state as *mut TreeState;
    let tree_text_inputs_ptr = tree_text_inputs as *mut HashMap<FocusId, TextInput>;
    let cursor_ptr = cursor as *mut CursorState;
    let blur_ptr = blur_request as *mut Option<f32>;
    let make_interactive_ptr = make_interactive as *mut bool;
    let tooltip_layer_ptr = tooltip_layer as *mut TooltipLayer;
    let toast_stack_ptr = toast_stack as *mut ToastStack;
    UI.with(|c| {
        *c.borrow_mut() = Some(UiCtx {
            ui: ui_ptr,
            focus: focus_ptr,
            screen,
            viewport: screen,
            // Text starts in the theme's body face and size; `UiFont` changes
            // it from there.
            text_style: vec![TextStyle {
                font: theme.font.clone(),
                size: theme.font_size,
                ..TextStyle::default()
            }],
            fonts: fonts_ptr,
            font_system,
            input,
            scroll_states: scroll_ptr,
            scroll_stack: Vec::new(),
            scene: std::ptr::null_mut(),
            drag_capture: drag_ptr,
            slider_prev_active,
            image: image_ptr,
            tree_state: tree_state_ptr,
            tree_text_inputs: tree_text_inputs_ptr,
            cursor: cursor_ptr,
            view_proj,
            camera_pos,
            fill_image_stack: vec![None],
            input_disabled_stack: vec![false],
            blur_request: blur_ptr,
            make_interactive: make_interactive_ptr,
            focused_widget_rect: None,
            nav_ignore: false,
            nav_skip_update: false,
            nav_groups: Vec::new(),
            tooltip_layer: tooltip_layer_ptr,
            toast_stack: toast_stack_ptr,
            mod_root: None,
            ui_sounds: Vec::new(),
            slider_seq: HashMap::new(),
            root_transform_inv: Affine2::IDENTITY,
            teardown_compat: false,
            last_item_size: (0.0, 0.0),
            auto_translate: false,
            frame_stack: Vec::new(),
            frame_skip_limit_stack: vec![0],
            mute_amount: 0.0,
            text_input_seq: 0,
            draw_color_stack: vec![[1.0, 1.0, 1.0, 1.0]],
            color_filter_stack: vec![[1.0, 1.0, 1.0, 1.0]],
            modal_depth: 0,
            current_screen_handle: 0,
            blur_breaks: std::ptr::null_mut(),
            next_layer_index: 0,
            blur_layer_depth: 0,
            bg_blur_stack: vec![0.0],
            saved_transforms: Vec::new(),
            saved_tints: Vec::new(),
            layer_push_base_stack: vec![0],
            align_v_stack: vec![0],
            modal_id_stack: vec![0],
            modal_prev_ids: Vec::new(),
            ignore_modal_arbiter: false,
        });
    });
    CtxGuard
}

/// Set the active Teardown mod root directory, outer virtual-canvas inverse transform,
/// and real logical viewport size on the current `UiCtx` (used while running a Teardown
/// mod or `<screen>` `draw()`).
pub fn set_mod_draw_scope(
    mod_root: Option<&Path>,
    root_transform_inv: Affine2,
    viewport: (f32, f32),
) {
    UI.with(|c| {
        if let Some(ctx) = c.borrow_mut().as_mut() {
            ctx.mod_root = mod_root.map(Path::to_path_buf);
            ctx.root_transform_inv = root_transform_inv;
            ctx.viewport = viewport;
            ctx.teardown_compat = true;
            ctx.slider_seq.clear();
            ctx.text_input_seq = 0;
        }
    });
}

/// Resolve the active `UiCtx`'s widgets through `scene`, so a click on
/// something drawn over a widget doesn't reach the widget too. Call it after
/// [`enter`], with the scene of the surface being drawn on, its frame begun.
/// `scene` must stay alive and untouched until the guard drops.
pub fn set_scene(scene: &mut UiScene) {
    let scene = scene as *mut UiScene;
    UI.with(|c| {
        if let Some(ctx) = c.borrow_mut().as_mut() {
            ctx.scene = scene;
        }
    });
}

/// The modal the arbiter gives the input to, of those opened this frame.
pub(crate) fn winning_modal() -> u32 {
    MODAL_ARBITER.with(|m| m.borrow().cur_winner)
}

/// Set the active in-world `<screen>` entity handle returned by `UiGetScreen()`.
pub fn set_screen_handle(handle: u32) {
    UI.with(|c| {
        if let Some(ctx) = c.borrow_mut().as_mut() {
            ctx.current_screen_handle = handle;
        }
    });
}

/// Opt an offscreen `<screen>` render out of the HUD-wide `MODAL_ARBITER`.
pub fn set_ignore_modal_arbiter(ignore: bool) {
    UI.with(|c| {
        if let Some(ctx) = c.borrow_mut().as_mut() {
            ctx.ignore_modal_arbiter = ignore;
        }
    });
}

/// Enable mid-UI `UiBlur(amount)` layer splitting for the active `UiCtx`.
/// `initial_layer_count` must be `layers.layers().len()` before entering the scope.
pub fn set_blur_layer_tracker(blur_breaks: &mut Vec<(usize, f32)>, initial_layer_count: usize) {
    let ptr = blur_breaks as *mut Vec<(usize, f32)>;
    UI.with(|c| {
        if let Some(ctx) = c.borrow_mut().as_mut() {
            ctx.blur_breaks = ptr;
            ctx.next_layer_index = initial_layer_count;
            ctx.blur_layer_depth = 0;
        }
    });
}

/// Close any `Popup` layers opened by `UiBlur(amount)` in the active `UiCtx`
/// before `UiContext` drops (satisfies `UiContext::Drop` balance checks).
pub fn close_blur_layers() {
    UI.with(|c| {
        if let Some(ctx) = c.borrow_mut().as_mut() {
            let depth = std::mem::take(&mut ctx.blur_layer_depth);
            ctx.blur_breaks = std::ptr::null_mut();
            let ui = ui_of(ctx);
            for _ in 0..depth {
                ui.popup_end();
            }
        }
    });
}

/// True when the active transform has collapsed either axis to zero (e.g.
/// Teardown's `UiScale(1, 0)` while an accordion/panel like `modDetailsView`
/// is hidden). Under a singular scale, text glyphs and un-localized widgets
/// would otherwise render at full size at the collapsed origin.
fn is_scale_collapsed(ctx: &mut UiCtx) -> bool {
    let (sx, sy) = ui_of(ctx).current_scale();
    sx.abs() < 1e-4 || sy.abs() < 1e-4
}

/// Apply an `Affine2`'s translation and per-axis scale onto `ui` (used when
/// transferring the active transform onto a freshly pushed modal/blur layer).
fn apply_affine_to_ui(ui: &mut UiContext<'_>, tx: Affine2) {
    let p0 = tx.transform_point([0.0, 0.0]);
    let px = tx.transform_point([1.0, 0.0]);
    let py = tx.transform_point([0.0, 1.0]);
    let sx = (px[0] - p0[0]).hypot(px[1] - p0[1]);
    let sy = (py[0] - p0[0]).hypot(py[1] - p0[1]);
    if p0[0] != 0.0 || p0[1] != 0.0 {
        ui.translate(p0[0], p0[1]);
    }
    if (sx - 1.0).abs() > 1e-6 || (sy - 1.0).abs() > 1e-6 {
        ui.scale(sx, sy);
    }
}

/// Push a fresh mid-UI layer for `UiBlur(amount)` so everything drawn before
/// this call (the 3D scene AND prior UI such as the top menu bar and dropdowns)
/// is blurred before anything drawn after it.
fn push_blur_layer(ctx: &mut UiCtx, amount: f32) {
    if amount <= 0.001 || ctx.blur_breaks.is_null() {
        return;
    }
    let base = *ctx.layer_push_base_stack.last().unwrap_or(&0);
    let saved_tx: Vec<Affine2> =
        ctx.saved_transforms[base.min(ctx.saved_transforms.len())..].to_vec();
    let saved_tints: Vec<[f32; 4]> = ctx.saved_tints[base.min(ctx.saved_tints.len())..].to_vec();
    let layer_idx = ctx.next_layer_index;
    ctx.next_layer_index += 1;
    ctx.blur_layer_depth += 1;
    let blur_breaks_ptr = ctx.blur_breaks;
    // SAFETY: `blur_breaks` lives in `UiScript` for the entire `enter()` scope.
    unsafe { (*blur_breaks_ptr).push((layer_idx, amount)) };

    let ui = ui_of(ctx);
    let prev_tx = ui.list().current_transform();
    let prev_tint = ui.list().current_tint();
    ui.popup_begin(Rect::new(0.0, 0.0, 0.0, 0.0));

    // Replay every saved `UiPush` level's exact transform & tint into the new
    // layer so subsequent `UiPop` calls unwind cleanly to the true ancestor
    // transforms (never collapsing back to `(0, 0)`).
    let mut cur_tx = Affine2::IDENTITY;
    for (&tx, &tint) in saved_tx.iter().zip(saved_tints.iter()) {
        let delta = cur_tx.inverse().compose(&tx);
        apply_affine_to_ui(ui, delta);
        cur_tx = tx;
        ui.list().set_tint(tint);
        ui.list().push_transform();
        ui.list().push_tint();
    }
    let final_delta = cur_tx.inverse().compose(&prev_tx);
    apply_affine_to_ui(ui, final_delta);
    ui.list().set_tint(prev_tint);
}

/// Saved UI stack depth so a failing callback (e.g. `UiAddDrawObject` or
/// `UiDrawLater`) cannot leak `UiPush`/`UiTranslate`/`UiModalBegin` state into
/// subsequent UI draws.
#[derive(Clone, Copy, Debug)]
pub struct UiStackCheckpoint {
    push_depth: usize,
    modal_depth: usize,
    frame_depth: usize,
    modal_prev_len: usize,
    scroll_depth: usize,
}

pub fn push_ui_checkpoint() -> Option<UiStackCheckpoint> {
    UI.with(|c| {
        let mut guard = c.borrow_mut();
        let ctx = guard.as_mut()?;
        let cp = UiStackCheckpoint {
            push_depth: ctx.text_style.len(),
            modal_depth: ctx.modal_depth,
            frame_depth: ctx.frame_stack.len(),
            modal_prev_len: ctx.modal_prev_ids.len(),
            scroll_depth: ctx.scroll_stack.len(),
        };
        let (cur_tx, cur_tint) = {
            let l = ui_of(ctx).list();
            (l.current_transform(), l.current_tint())
        };
        ctx.saved_transforms.push(cur_tx);
        ctx.saved_tints.push(cur_tint);
        ui_of(ctx).push();
        let top = ctx.text_style.last().cloned().unwrap_or_default();
        ctx.text_style.push(top);
        let fill = ctx.fill_image_stack.last().cloned().flatten();
        ctx.fill_image_stack.push(fill);
        let disabled = *ctx.input_disabled_stack.last().unwrap_or(&false);
        ctx.input_disabled_stack.push(disabled);
        let skip_limit = *ctx.frame_skip_limit_stack.last().unwrap_or(&0);
        ctx.frame_skip_limit_stack.push(skip_limit);
        let dc = *ctx.draw_color_stack.last().unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
        ctx.draw_color_stack.push(dc);
        let cf = *ctx
            .color_filter_stack
            .last()
            .unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
        ctx.color_filter_stack.push(cf);
        let bgb = *ctx.bg_blur_stack.last().unwrap_or(&0.0);
        ctx.bg_blur_stack.push(bgb);
        let av = *ctx.align_v_stack.last().unwrap_or(&0);
        ctx.align_v_stack.push(av);
        let mid = *ctx.modal_id_stack.last().unwrap_or(&0);
        ctx.modal_id_stack.push(mid);
        Some(cp)
    })
}

pub fn restore_ui_checkpoint(cp: Option<UiStackCheckpoint>) {
    let Some(cp) = cp else {
        return;
    };
    UI.with(|c| {
        let mut guard = c.borrow_mut();
        let Some(ctx) = guard.as_mut() else {
            return;
        };
        while ctx.modal_depth > cp.modal_depth {
            ui_of(ctx).modal_end();
            ctx.modal_depth -= 1;
            if ctx.layer_push_base_stack.len() > 1 {
                ctx.layer_push_base_stack.pop();
            }
        }
        ctx.modal_prev_ids.truncate(cp.modal_prev_len);
        while ctx.scroll_stack.len() > cp.scroll_depth {
            let Some(open) = ctx.scroll_stack.pop() else {
                break;
            };
            if open.area.in_scene {
                pointer::close_area(ctx);
            }
            ctx.input.mouse_consumed = open.outer_consumed;
            // Its clip goes with the checkpoint's own `pop` below; its
            // transform is one more than that pops, unless the layer it was
            // on is closed already.
            let ui = ui_of(ctx);
            if ui.active_layer() == open.layer {
                ui.list().pop_transform();
            }
        }
        ctx.frame_stack.truncate(cp.frame_depth);
        for lim in &mut ctx.frame_skip_limit_stack {
            *lim = (*lim).min(cp.frame_depth);
        }
        while ctx.text_style.len() > cp.push_depth {
            ui_of(ctx).pop();
            ctx.text_style.pop();
            if ctx.fill_image_stack.len() > 1 {
                ctx.fill_image_stack.pop();
            }
            if ctx.input_disabled_stack.len() > 1 {
                ctx.input_disabled_stack.pop();
            }
            if ctx.frame_skip_limit_stack.len() > 1 {
                ctx.frame_skip_limit_stack.pop();
            }
            if ctx.draw_color_stack.len() > 1 {
                ctx.draw_color_stack.pop();
            }
            if ctx.color_filter_stack.len() > 1 {
                ctx.color_filter_stack.pop();
            }
            if ctx.bg_blur_stack.len() > 1 {
                ctx.bg_blur_stack.pop();
            }
            if ctx.align_v_stack.len() > 1 {
                ctx.align_v_stack.pop();
            }
            if ctx.modal_id_stack.len() > 1 {
                ctx.modal_id_stack.pop();
            }
            ctx.saved_transforms.pop();
            ctx.saved_tints.pop();
        }
    });
}

/// Record a drawn item's world-space rect into `last_item_size` and any active
/// `UiBeginFrame` .. `UiEndFrame` measurement frames (in virtual canvas coords,
/// preserving local `UiScale`/`UiTranslate` as Teardown's `UiEndFrame()` does).
fn record_item_world_rect(ctx: &mut UiCtx, local_w: f32, local_h: f32, world_rect: Rect) {
    ctx.last_item_size = (local_w.max(0.0), local_h.max(0.0));
    let skip_limit = *ctx.frame_skip_limit_stack.last().unwrap_or(&0);
    if skip_limit < ctx.frame_stack.len() {
        let canvas_rect = ctx.root_transform_inv.transform_rect_aabb(world_rect);
        for frame in &mut ctx.frame_stack[skip_limit..] {
            frame.include(canvas_rect);
        }
    }
}

fn record_item_size(ctx: &mut UiCtx, w: f32, h: f32) {
    let world = ui_of(ctx).place_rect(w.max(0.0), h.max(0.0));
    record_item_world_rect(ctx, w, h, world);
}

#[inline]
fn is_modal_blocked(ctx: &UiCtx) -> bool {
    if !ctx.teardown_compat || ctx.ignore_modal_arbiter {
        return false;
    }
    let prev_winner = MODAL_ARBITER.with(|m| m.borrow().prev_winner);
    if prev_winner == 0 {
        return false;
    }
    let cur_id = ctx.modal_id_stack.last().copied().unwrap_or(0);
    cur_id != prev_winner
}

#[inline]
fn is_input_disabled(ctx: &UiCtx) -> bool {
    ctx.input_disabled_stack.last().copied().unwrap_or(false) || is_modal_blocked(ctx)
}

/// True while inside an active UI `draw()` scope whose input is gated off by
/// `UiDisableInput()` or by a higher-priority `UiModalBegin`. Returns `false`
/// outside `draw()` (so `tick()` / `update()` gameplay input is unaffected).
pub fn is_draw_input_blocked() -> bool {
    UI.with(|c| c.borrow().as_ref().is_some_and(is_input_disabled))
}

/// Run `f` against the active frame's [`TreeState`], or return `default` when
/// called outside a `draw()` window.
pub fn with_tree_state<R>(default: R, f: impl FnOnce(&mut TreeState) -> R) -> R {
    with_ctx(default, |ctx| {
        // SAFETY: `ctx.tree_state` is valid for the duration of the active
        // `CtxGuard` and disjoint from every other field.
        let ts = unsafe { &mut *ctx.tree_state };
        f(ts)
    })
}

/// Drain any `UiSound(...)` requests queued during this `draw()` call.
pub fn take_ui_sounds() -> Vec<(String, f32)> {
    UI.with(|c| {
        c.borrow_mut()
            .as_mut()
            .map(|ctx| std::mem::take(&mut ctx.ui_sounds))
            .unwrap_or_default()
    })
}

/// Run `f` with the active context, or return `default` (and warn once per
/// process) if called outside a `draw()` window.
fn with_ctx<R>(default: R, f: impl FnOnce(&mut UiCtx) -> R) -> R {
    UI.with(|c| match c.borrow_mut().as_mut() {
        Some(ctx) => f(ctx),
        None => {
            static WARNED_OUTSIDE_DRAW: std::sync::atomic::AtomicBool =
                std::sync::atomic::AtomicBool::new(false);
            if !WARNED_OUTSIDE_DRAW.swap(true, std::sync::atomic::Ordering::Relaxed) {
                log::warn!(
                    "Ui* binding called outside of a HUD draw() call — ignored (further occurrences suppressed)"
                );
            }
            default
        }
    })
}

/// Recover the frame's `UiContext` from a context. Unsafe deref is sound under
/// the module safety invariant. Takes `&mut UiCtx` so the returned borrow is
/// lifetime-bound to the context (and to satisfy clippy's `mut_from_ref`).
fn ui_of(ctx: &mut UiCtx) -> &mut UiContext<'static> {
    // SAFETY: valid for the lifetime of the active CtxGuard; single-threaded;
    // not aliased by any other live reference (the only other access is to
    // disjoint `ctx` fields).
    unsafe { &mut *ctx.ui }
}

/// The theme every `Ui*` widget draws with: the one [`register`] installed.
fn theme_of(lua: &Lua) -> mlua::AppDataRef<'_, Theme> {
    lua.app_data_ref::<Theme>()
        .expect("bindings::register installs the HUD theme")
}

fn resolve_ui_path_with_root(mod_root: Option<&Path>, raw: &str) -> String {
    crate::hooks::resolve_path(mod_root, raw)
}

fn resolve_ui_path(ctx: &UiCtx, raw: &str) -> String {
    crate::hooks::resolve_path(ctx.mod_root.as_deref(), raw)
}

/// Resolve a font path to a cached handle. Loads real Teardown fonts from
/// `data/ui/font/` (e.g. `regular.ttf`, `medium.ttf`, `bold.ttf`) when present,
/// falling back cleanly to the theme/system font (`None`) when unavailable.
fn resolve_font(ctx: &mut UiCtx, path: &str) -> Option<FontHandle> {
    if path.is_empty() || path == "default" {
        return None;
    }
    let mut resolved = resolve_ui_path(ctx, path);
    if !std::path::Path::new(&resolved).is_file() {
        let stripped = path.trim_start_matches('/');
        let font_rel = if stripped.starts_with("font/") {
            stripped.to_string()
        } else {
            format!("font/{stripped}")
        };
        let alt = resolve_ui_path(ctx, &font_rel);
        if std::path::Path::new(&alt).is_file() {
            resolved = alt;
        }
    }
    // SAFETY: see module safety invariant; pointer valid during draw().
    let fonts = unsafe { &mut *ctx.fonts };
    if let Some(cached) = fonts.get(&resolved) {
        return cached.clone();
    }
    let handle = if std::path::Path::new(&resolved).is_file() {
        match load_font_file(&ctx.font_system, &resolved) {
            Ok(h) => Some(h),
            Err(e) => {
                log::warn!("UiFont: failed to load '{resolved}': {e}");
                None
            }
        }
    } else {
        None
    };
    fonts.insert(resolved, handle.clone());
    handle
}

/// Note that `path` was referenced this frame so the game loads it after
/// `draw()`. No-op for an already-loaded path.
fn request_image(ctx: &mut UiCtx, path: &str) {
    // SAFETY: see module safety invariant; pointer valid during draw().
    unsafe { (*ctx.image).request(path) };
}

/// Cached pixel size of an image `path` (from a prior frame's load), or `None`.
fn image_size_of(ctx: &UiCtx, path: &str) -> Option<(u32, u32)> {
    // SAFETY: see module safety invariant; pointer valid during draw().
    unsafe { (*ctx.image).size_of(path) }
}

/// Known or header-probed pixel size of `path` (for `UiGetImageSize`).
fn probe_image_size_of(ctx: &UiCtx, path: &str) -> Option<(u32, u32)> {
    // SAFETY: see module safety invariant; pointer valid during draw().
    unsafe { (*ctx.image).probe_size(path) }
}

/// Note that `(path, bw, bh)` was referenced as a nine-slice this frame.
fn request_nine_slice(ctx: &mut UiCtx, path: &str, bw: u32, bh: u32) {
    // SAFETY: see module safety invariant; pointer valid during draw().
    unsafe { (*ctx.image).request_nine_slice(path, bw, bh) };
}

/// Cached [`NineSliceId`] for `(path, bw, bh)`, or `None` if not registered yet.
fn nine_slice_of(ctx: &UiCtx, path: &str, bw: u32, bh: u32) -> Option<NineSliceId> {
    // SAFETY: see module safety invariant; pointer valid during draw().
    unsafe { (*ctx.image).nine_slice_of(path, bw, bh) }
}

/// Map a world-space placement rect + frame input into the DrawList's *local*
/// space, for widgets (`Button`/`Slider`) that take a single rect used both for
/// drawing and hit-testing.
///
/// [`UiContext::place_rect`] returns a **world**-space rect (transform already
/// applied) — correct for hit-testing against the world-space mouse, but the
/// DrawList re-applies the active transform to everything it draws. Feeding the
/// world rect straight into a widget's `draw` therefore double-applies the
/// transform (the widget renders offset by the active translate). We invert the
/// active transform to recover the local rect for drawing and convert the mouse
/// into the same local space so hit-testing still matches the cursor.
fn localize(inv: Affine2, world: Rect, input: &InputState) -> (Rect, InputState) {
    let local = inv.transform_rect_aabb(world);
    let mut i = input.clone();
    let [mx, my] = inv.transform_point([i.mouse_x, i.mouse_y]);
    i.mouse_x = mx;
    i.mouse_y = my;
    (local, i)
}

/// Parse an optional `{r, g, b, a}` array-table into a linear RGBA quad.
/// Missing components default to `1.0`; `None`/absent table → `None`.
fn parse_rgba(t: Option<LuaTable>) -> LuaResult<Option<[f32; 4]>> {
    match t {
        None => Ok(None),
        Some(tbl) => Ok(Some([
            tbl.get::<Option<f32>>(1)?.unwrap_or(1.0),
            tbl.get::<Option<f32>>(2)?.unwrap_or(1.0),
            tbl.get::<Option<f32>>(3)?.unwrap_or(1.0),
            tbl.get::<Option<f32>>(4)?.unwrap_or(1.0),
        ])),
    }
}

/// Parse a `UiTreeRow` leading/trailing action array. Each entry is a table
/// `{ id = int, key = string, tint? = {r,g,b,a} }`. Returns the keys and the
/// `(id, tint)` metadata as parallel vectors so the caller can build the
/// borrowed `TreeAction` slice (whose `key` references the owned strings).
type ParsedTreeActions = (Vec<String>, Vec<(u32, [f32; 4])>);

fn parse_tree_actions(t: Option<LuaTable>) -> LuaResult<ParsedTreeActions> {
    let mut keys = Vec::new();
    let mut meta = Vec::new();
    if let Some(arr) = t {
        for entry in arr.sequence_values::<LuaTable>() {
            let e = entry?;
            let id = e.get::<Option<i64>>("id")?.unwrap_or(0).max(0) as u32;
            let key = e.get::<Option<String>>("key")?.unwrap_or_default();
            let tint =
                parse_rgba(e.get::<Option<LuaTable>>("tint")?)?.unwrap_or([1.0, 1.0, 1.0, 1.0]);
            keys.push(key);
            meta.push((id, tint));
        }
    }
    Ok((keys, meta))
}

/// Marshal a [`LayoutResult`] from [`vstack_fit`] into the Lua table the HUD
/// reads: `{ x, y, w, h, children = { {x,y,w,h}, … } }` (container fields at the
/// top level, one sub-table per row). Kept byte-identical to the ship-sim
/// binding so both HUDs consume the shared layout primitive the same way.
fn vstack_result_to_table(lua: &Lua, r: &LayoutResult) -> LuaResult<LuaTable> {
    let c = r.container();
    let t = lua.create_table()?;
    t.set("x", c.x)?;
    t.set("y", c.y)?;
    t.set("w", c.width)?;
    t.set("h", c.height)?;
    let kids = lua.create_table()?;
    for (i, rect) in r.children().enumerate() {
        let e = lua.create_table()?;
        e.set("x", rect.x)?;
        e.set("y", rect.y)?;
        e.set("w", rect.width)?;
        e.set("h", rect.height)?;
        kids.set(i + 1, e)?;
    }
    t.set("children", kids)?;
    Ok(t)
}

/// Register every HUD binding on `lua`. The theme is stored in the VM's app
/// data, so every widget binding and the `UiTheme*` token lookups read the one
/// theme the game chose, including at script load time (a script may resolve
/// its tokens once, at the top).
pub fn register(lua: &Lua, theme: Theme) -> LuaResult<()> {
    crate::theme_tokens::register_theme_tokens(lua, &theme)?;
    lua.set_app_data(theme);
    let g = lua.globals();
    prompts::register(lua, &g)?;
    window::register(lua, &g)?;
    state::register(lua, &g)?;
    text::register(lua, &g)?;
    shapes::register(lua, &g)?;
    screen::register(lua, &g)?;
    scroll::register(lua, &g)?;
    images::register(lua, &g)?;
    widgets::register(lua, &g)?;
    teardown::register(lua, &g)?;
    styling::register(lua, &g)?;
    nav::register(lua, &g)?;
    extras::register(lua, &g)?;

    // UiLog(message) — write a message from Lua to the Rust log at `info` level.
    // Shows up in the console when `RUST_LOG=info` (or broader). Useful for
    // debugging HUD layout without needing a Rust rebuild.
    g.set(
        "UiLog",
        lua.create_function(|_, msg: String| {
            log::info!("[hud.lua] {msg}");
            Ok(())
        })?,
    )?;

    Ok(())
}

/// Invert a column-major 4×4 matrix and unproject `(ndc_x, ndc_y)` to a unit
/// world-space ray direction (falling back to `[0, 0, -1]` if singular).
fn unproject_ray_dir(vp: &[[f32; 4]; 4], ndc_x: f32, ndc_y: f32) -> [f32; 3] {
    let Some(inv) = invert_mat4(vp) else {
        return [0.0, 0.0, -1.0];
    };
    let near = mul_mat4_vec4(&inv, [ndc_x, ndc_y, -1.0, 1.0]);
    let far = mul_mat4_vec4(&inv, [ndc_x, ndc_y, 1.0, 1.0]);
    if near[3].abs() > 1e-9 && far[3].abs() > 1e-9 {
        let dx = far[0] / far[3] - near[0] / near[3];
        let dy = far[1] / far[3] - near[1] / near[3];
        let dz = far[2] / far[3] - near[2] / near[3];
        let len_sq = dx * dx + dy * dy + dz * dz;
        if len_sq > 1e-12 {
            let inv_len = len_sq.sqrt().recip();
            return [dx * inv_len, dy * inv_len, dz * inv_len];
        }
    }
    [0.0, 0.0, -1.0]
}

fn mul_mat4_vec4(m: &[[f32; 4]; 4], v: [f32; 4]) -> [f32; 4] {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2] + m[3][0] * v[3],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2] + m[3][1] * v[3],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2] + m[3][2] * v[3],
        m[0][3] * v[0] + m[1][3] * v[1] + m[2][3] * v[2] + m[3][3] * v[3],
    ]
}

/// Invert a column-major 4×4 matrix via Gauss-Jordan elimination in f64.
fn invert_mat4(m: &[[f32; 4]; 4]) -> Option<[[f32; 4]; 4]> {
    let mut a = [[0.0f64; 8]; 4];
    for r in 0..4 {
        for c in 0..4 {
            a[r][c] = f64::from(m[c][r]);
        }
        a[r][4 + r] = 1.0;
    }
    for col in 0..4 {
        let mut pivot = col;
        let mut max_abs = a[col][col].abs();
        for (r, row) in a.iter().enumerate().skip(col + 1) {
            if row[col].abs() > max_abs {
                max_abs = row[col].abs();
                pivot = r;
            }
        }
        if max_abs < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let div = a[col][col];
        for cell in &mut a[col] {
            *cell /= div;
        }
        let pivot_row = a[col];
        for (r, row) in a.iter_mut().enumerate() {
            if r != col {
                let factor = row[col];
                for (dst, src) in row.iter_mut().zip(pivot_row) {
                    *dst -= factor * src;
                }
            }
        }
    }
    let mut out = [[0.0f32; 4]; 4];
    for c in 0..4 {
        for r in 0..4 {
            out[c][r] = a[r][4 + c] as f32;
        }
    }
    Some(out)
}
