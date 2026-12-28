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

mod pointer;
mod prompts;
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

    // ---- Layout (gameui `layout::vstack_fit`) ----
    // UiVStack(width, spacing, padding, heights) -> { w, h, children = {{x,y,w,h},…} }
    // Lays `heights` out as a fit-sized vertical stack and returns the container
    // size + each row's rect, so a script sizes a panel background and places its
    // rows from one source of truth (no hand-tracked panel height). Pure layout —
    // draws nothing.
    g.set(
        "UiVStack",
        lua.create_function(
            |lua, (width, spacing, padding, heights): (f32, f32, f32, Vec<f32>)| {
                let result = vstack_fit(width, spacing, padding, &heights);
                vstack_result_to_table(lua, &result)
            },
        )?,
    )?;

    // ---- State stack ----
    g.set(
        "UiPush",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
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
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiPop",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                ui_of(ctx).pop();
                if ctx.text_style.len() > 1 {
                    ctx.text_style.pop();
                }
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
                    let popped_depth = ctx.modal_id_stack.len();
                    ctx.modal_id_stack.pop();
                    while ctx
                        .modal_prev_ids
                        .last()
                        .is_some_and(|&(d, _)| d >= popped_depth)
                    {
                        ctx.modal_prev_ids.pop();
                    }
                }
                ctx.saved_transforms.pop();
                ctx.saved_tints.pop();
            });
            Ok(())
        })?,
    )?;

    // UiAutoAdvance(enabled): toggle Teardown-style vertical auto-advance for
    // the rest of this frame. On (the default) every auto-advancing verb
    // (UiText/UiTextButton/UiNumberInput/UiCheckbox/…) drops the cursor below
    // itself after drawing. Off lets a script lay widgets out explicitly with
    // UiTranslate (e.g. horizontal rows) without wrapping each in UiPush/UiPop.
    // Resets to on next frame, so loaded Teardown scripts are unaffected.
    g.set(
        "UiAutoAdvance",
        lua.create_function(|_, enabled: bool| {
            with_ctx((), |ctx| ui_of(ctx).set_auto_advance(enabled));
            Ok(())
        })?,
    )?;

    // ---- Transform ----
    g.set(
        "UiTranslate",
        lua.create_function(|_, (x, y): (Option<f32>, Option<f32>)| {
            let dx = x.unwrap_or(0.0);
            let dy = y.unwrap_or(0.0);
            if dx != 0.0 || dy != 0.0 {
                with_ctx((), |ctx| ui_of(ctx).translate(dx, dy));
            }
            Ok(())
        })?,
    )?;
    g.set(
        "UiRotate",
        lua.create_function(|_, degrees: f32| {
            with_ctx((), |ctx| ui_of(ctx).rotate(degrees.to_radians()));
            Ok(())
        })?,
    )?;
    g.set(
        "UiScale",
        lua.create_function(|_, (sx, sy): (f32, Option<f32>)| {
            with_ctx((), |ctx| ui_of(ctx).scale(sx, sy.unwrap_or(sx)));
            Ok(())
        })?,
    )?;
    // UiGetScale() -> (sx, sy): the active transform's per-axis scale factors
    // in virtual-canvas space (dividing out any mod root scale installed by
    // `run_in_mod_ui_context`, matching `UiGetCursorPos` and `UiCanvasSize`).
    g.set(
        "UiGetScale",
        lua.create_function(|_, ()| {
            Ok(with_ctx((1.0, 1.0), |ctx| {
                let (sx, sy) = ui_of(ctx).current_scale();
                let inv = ctx.root_transform_inv;
                let p0 = inv.transform_point([0.0, 0.0]);
                let px = inv.transform_point([1.0, 0.0]);
                let py = inv.transform_point([0.0, 1.0]);
                let inv_sx = ((px[0] - p0[0]).hypot(px[1] - p0[1])).max(1e-6);
                let inv_sy = ((py[0] - p0[0]).hypot(py[1] - p0[1])).max(1e-6);
                (sx * inv_sx, sy * inv_sy)
            }))
        })?,
    )?;

    // ---- Color (sets tint; geometry/text drawn white is colorized) ----
    g.set(
        "UiColor",
        lua.create_function(|_, (r, g, b, a): (f32, f32, f32, Option<f32>)| {
            let rgba = [r, g, b, a.unwrap_or(1.0)];
            with_ctx((), |ctx| {
                if let Some(top) = ctx.draw_color_stack.last_mut() {
                    *top = rgba;
                }
                let cf = *ctx
                    .color_filter_stack
                    .last()
                    .unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
                ui_of(ctx).color(
                    rgba[0] * cf[0],
                    rgba[1] * cf[1],
                    rgba[2] * cf[2],
                    rgba[3] * cf[3],
                );
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiColorFilter",
        lua.create_function(|_, (r, g, b, a): (f32, f32, f32, Option<f32>)| {
            let mult = [r, g, b, a.unwrap_or(1.0)];
            with_ctx((), |ctx| {
                if let Some(top) = ctx.color_filter_stack.last_mut() {
                    top[0] *= mult[0];
                    top[1] *= mult[1];
                    top[2] *= mult[2];
                    top[3] *= mult[3];
                }
                let dc = *ctx.draw_color_stack.last().unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
                let cf = *ctx
                    .color_filter_stack
                    .last()
                    .unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
                ui_of(ctx).color(dc[0] * cf[0], dc[1] * cf[1], dc[2] * cf[2], dc[3] * cf[3]);
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiResetColor",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.draw_color_stack.last_mut() {
                    *top = [1.0, 1.0, 1.0, 1.0];
                }
                let cf = *ctx
                    .color_filter_stack
                    .last()
                    .unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
                ui_of(ctx).color(cf[0], cf[1], cf[2], cf[3]);
                // Teardown's UiResetColor also clears outline + shadow.
                if let Some(top) = ctx.text_style.last_mut() {
                    top.outline = None;
                    top.shadow = None;
                }
            });
            Ok(())
        })?,
    )?;

    // ---- Alignment ----
    g.set(
        "UiAlign",
        lua.create_function(|_, spec: String| {
            with_ctx((), |ctx| {
                ui_of(ctx).align(&spec);
                if let Some(av) = ctx.align_v_stack.last_mut() {
                    for tok in spec.split_ascii_whitespace() {
                        match tok {
                            "top" => *av = 0,
                            "middle" | "center_v" => *av = 1,
                            "bottom" => *av = 2,
                            _ => {}
                        }
                    }
                }
            });
            Ok(())
        })?,
    )?;

    // ---- Font / size ----
    g.set(
        "UiFont",
        lua.create_function(|_, (path, size): (String, Option<f32>)| {
            with_ctx((), |ctx| {
                let handle = resolve_font(ctx, &path);
                let lower = path.to_ascii_lowercase();
                // Teardown's bold.ttf is Lato Black (900), medium.ttf is Lato Medium (500),
                // and regular.ttf is Lato Regular (400) — all share the "Lato" family so
                // cosmic-text needs the matching Weight to pick the right face.
                let weight = if lower.contains("bold") {
                    Weight::BLACK
                } else if lower.contains("medium") {
                    Weight::MEDIUM
                } else {
                    Weight::NORMAL
                };
                // Teardown's UiFont takes stbtt pixel height (ascent - descent ≈ 1.22× em);
                // wgpu-gameui / cosmic-text takes em-size, so convert in teardown_compat mode.
                let td_scale = if ctx.teardown_compat { 0.82 } else { 1.0 };
                if let Some(top) = ctx.text_style.last_mut() {
                    top.font = handle;
                    top.weight = weight;
                    if let Some(s) = size {
                        top.size = (s * td_scale).max(4.0);
                    }
                }
            });
            Ok(())
        })?,
    )?;

    // ---- Text style (apply to the next UiText/UiTextEllipsis) ----
    g.set(
        "UiTextAlignment",
        lua.create_function(|_, spec: String| {
            with_ctx((), |ctx| {
                let a = parse_text_align(&spec);
                if let Some(top) = ctx.text_style.last_mut() {
                    top.align = a;
                }
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiWordWrap",
        lua.create_function(|_, width: f32| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.wrap_width = if width > 0.0 { Some(width) } else { None };
                }
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiTextLineSpacing",
        lua.create_function(|_, value: f32| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.line_spacing = Some(value);
                }
            });
            Ok(())
        })?,
    )?;
    // UiTextOutline(r,g,b,a,[thickness=0.1]) — thickness is a fraction of font
    // size (Teardown semantics), resolved to pixels at draw time.
    g.set(
        "UiTextOutline",
        lua.create_function(
            |_, (r, g, b, a, thickness): (f32, f32, f32, f32, Option<f32>)| {
                with_ctx((), |ctx| {
                    if let Some(top) = ctx.text_style.last_mut() {
                        top.outline =
                            Some((chan(r), chan(g), chan(b), chan(a), thickness.unwrap_or(0.1)));
                    }
                });
                Ok(())
            },
        )?,
    )?;
    // UiTextShadow(r,g,b,a,[distance=1.0],[blur=0.5]) — distance is the px offset
    // (applied on both axes), blur is the px softness.
    g.set(
        "UiTextShadow",
        lua.create_function(
            |_, (r, g, b, a, distance, blur): (f32, f32, f32, f32, Option<f32>, Option<f32>)| {
                with_ctx((), |ctx| {
                    if let Some(top) = ctx.text_style.last_mut() {
                        top.shadow = Some((
                            chan(r),
                            chan(g),
                            chan(b),
                            chan(a),
                            distance.unwrap_or(1.0),
                            blur.unwrap_or(0.5),
                        ));
                    }
                });
                Ok(())
            },
        )?,
    )?;

    g.set(
        "UiTextUnderline",
        lua.create_function(|_, underline: Option<bool>| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.underline = underline.unwrap_or(false);
                }
            });
            Ok(())
        })?,
    )?;

    // ---- Text ----
    g.set(
        "UiGetTextSize",
        lua.create_function(|lua, text: String| {
            let (w, h) = with_ctx((0.0, 0.0), |ctx| {
                let text = if ctx.auto_translate || ctx.teardown_compat {
                    crate::hooks::translate_text(&text)
                } else {
                    text
                };
                let style = ctx.text_style.last().cloned();
                let size = style
                    .as_ref()
                    .map(|s| s.size)
                    .unwrap_or_else(|| theme_of(lua).font_size);
                let disable_wc = style.as_ref().is_some_and(|s| s.disable_wildcards);
                let wrap = style.as_ref().and_then(|s| s.wrap_width);
                let font = style.as_ref().and_then(|s| s.font.clone());
                if let Some(segs) = parse_inline_segments(&text, size, disable_wc) {
                    measure_inline_segments(ui_of(ctx).list(), &segs, size, font.as_ref(), wrap)
                } else if let Some(ref st) = style {
                    let mut block = TextBlock::new(text.as_str(), 0.0, 0.0).with_size(size);
                    if let Some(w) = wrap {
                        block = block.with_max_width(w);
                    }
                    let block = apply_text_style(block, st);
                    ui_of(ctx).list().measure_block(&block)
                } else {
                    ui_of(ctx)
                        .list()
                        .measure_text_with_font(&text, size, wrap, font.as_ref())
                }
            });
            Ok((w, h))
        })?,
    )?;
    // UiMeasureText(space, text) -> (w, h): measure at the current font/size.
    // `space` (Teardown's wrap width arg) is honored when > 0.
    g.set(
        "UiMeasureText",
        lua.create_function(|lua, (space, text): (f32, String)| {
            let (w, h) = with_ctx((0.0, 0.0), |ctx| {
                let text = if ctx.auto_translate || ctx.teardown_compat {
                    crate::hooks::translate_text(&text)
                } else {
                    text
                };
                let style = ctx.text_style.last().cloned();
                let size = style
                    .as_ref()
                    .map(|s| s.size)
                    .unwrap_or_else(|| theme_of(lua).font_size);
                let disable_wc = style.as_ref().is_some_and(|s| s.disable_wildcards);
                let font = style.as_ref().and_then(|s| s.font.clone());
                let wrap = if space > 0.0 { Some(space) } else { None };
                if let Some(segs) = parse_inline_segments(&text, size, disable_wc) {
                    measure_inline_segments(ui_of(ctx).list(), &segs, size, font.as_ref(), wrap)
                } else if let Some(ref st) = style {
                    let mut block = TextBlock::new(text.as_str(), 0.0, 0.0).with_size(size);
                    if let Some(w) = wrap {
                        block = block.with_max_width(w);
                    }
                    let block = apply_text_style(block, st);
                    ui_of(ctx).list().measure_block(&block)
                } else {
                    ui_of(ctx)
                        .list()
                        .measure_text_with_font(&text, size, wrap, font.as_ref())
                }
            });
            Ok((w, h))
        })?,
    )?;
    // UiFontHeight() -> number: line height at the current font size.
    g.set(
        "UiFontHeight",
        lua.create_function(|lua, ()| {
            Ok(with_ctx(0.0, |ctx| {
                let size = ctx
                    .text_style
                    .last()
                    .map(|s| s.size)
                    .unwrap_or_else(|| theme_of(lua).font_size);
                // Measure a representative ascender/descender sample.
                let font = ctx.text_style.last().and_then(|s| s.font.clone());
                ui_of(ctx)
                    .list()
                    .measure_text_with_font("Ag", size, None, font.as_ref())
                    .1
            }))
        })?,
    )?;
    g.set(
        "UiText",
        lua.create_function(|_, text: Option<String>| {
            let text = text.unwrap_or_default();
            let (w, h, link_id) = with_ctx((0.0, 0.0, None), |ctx| {
                let text = if ctx.auto_translate || ctx.teardown_compat {
                    crate::hooks::translate_text(&text)
                } else {
                    text
                };
                let style = ctx.text_style.last().cloned().unwrap_or_default();
                let td_compat = ctx.teardown_compat;
                let align_v = *ctx.align_v_stack.last().unwrap_or(&0);
                if is_scale_collapsed(ctx) {
                    let (tw, th) = ui_of(ctx).list().measure_text_with_font(
                        &text,
                        style.size,
                        style.wrap_width,
                        style.font.as_ref(),
                    );
                    if !td_compat {
                        ui_of(ctx).advance_cursor(th);
                    }
                    return (tw, th, None);
                }
                if let Some(segs) =
                    parse_inline_segments(&text, style.size, style.disable_wildcards)
                {
                    let (tw, th, world, local) = {
                        let ui = ui_of(ctx);
                        let (tw, th) = measure_inline_segments(
                            ui.list(),
                            &segs,
                            style.size,
                            style.font.as_ref(),
                            style.wrap_width,
                        );
                        let box_w = style.wrap_width.map(|w| w.max(tw)).unwrap_or(tw);
                        let world = ui.place_rect(box_w, th);
                        let inv = ui.list().current_transform().inverse();
                        let local = inv.transform_rect_aabb(world);
                        (tw, th, world, local)
                    };
                    let y_trim = if td_compat {
                        match align_v {
                            0 => -0.24 * style.size,
                            1 => -0.055 * style.size,
                            _ => 0.0,
                        }
                    } else {
                        0.0
                    };
                    let link_id = draw_inline_segments_at(
                        ctx,
                        &style,
                        style.size,
                        &segs,
                        local.x,
                        local.y + y_trim,
                        local.width,
                        local.height,
                        style.wrap_width,
                        true,
                    );
                    // Advance only after drawing: `local` is relative to the
                    // pre-advance transform, exactly as the plain-text path below.
                    if !td_compat {
                        ui_of(ctx).advance_cursor(th);
                    }
                    record_item_world_rect(ctx, tw, th, world);
                    (tw, th, link_id)
                } else {
                    let inv = ctx.root_transform_inv;
                    let ui = ui_of(ctx);
                    // The layout box width is the explicit UiWordWrap width if set,
                    // else the measured single-line width (so without UiWordWrap the
                    // text stays on one line and UiAlign offsets the actual glyphs).
                    let (mw, (tw, th)) = match style.wrap_width {
                        Some(wrap) => (
                            wrap.max(1.0),
                            ui.list().measure_text_with_font(
                                &text,
                                style.size,
                                Some(wrap),
                                style.font.as_ref(),
                            ),
                        ),
                        None => {
                            let m = ui.list().measure_text_with_font(
                                &text,
                                style.size,
                                None,
                                style.font.as_ref(),
                            );
                            (m.0.max(1.0), m)
                        }
                    };
                    let y_trim = if td_compat {
                        match align_v {
                            0 => -0.24 * style.size,
                            1 => -0.055 * style.size,
                            _ => 0.0,
                        }
                    } else {
                        0.0
                    };
                    let world = ui.place_rect(tw, th);
                    let mut block = TextBlock::new(text, 0.0, y_trim)
                        .with_size(style.size)
                        .with_color(255, 255, 255)
                        .with_max_width(mw);
                    if style.wrap_width.is_none() {
                        block = block.with_wrap(WrapMode::None);
                    }
                    let scaled = is_lua_scaled(ui, inv);
                    let block = apply_text_style(block, &style).with_hinting(!scaled);
                    ui.text_block(block);
                    if !td_compat {
                        ui.advance_cursor(th);
                    }
                    record_item_world_rect(ctx, tw, th, world);
                    (tw, th, None)
                }
            });
            Ok((w, h, 0.0_f32, 0.0_f32, link_id))
        })?,
    )?;
    // UiTextEllipsis(text, max_width) -> (max_width, line_height). Single-line
    // label truncated with '…' to fit `max_width` (gameui ellipsis mode). Use for
    // labels that must stay inside a fixed-width box.
    g.set(
        "UiTextEllipsis",
        lua.create_function(|_, (text, max_width): (String, f32)| {
            let (w, h) = with_ctx((0.0, 0.0), |ctx| {
                let style = ctx.text_style.last().cloned().unwrap_or_default();
                let max_w = max_width.max(1.0);
                let inv = ctx.root_transform_inv;
                let ui = ui_of(ctx);
                let (_tw, th) =
                    ui.list()
                        .measure_text_with_font(&text, style.size, None, style.font.as_ref());
                let scaled = is_lua_scaled(ui, inv);
                let block = apply_text_style(
                    TextBlock::new(text, 0.0, 0.0)
                        .with_size(style.size)
                        .with_color(255, 255, 255)
                        .with_max_width(max_w),
                    &style,
                )
                .with_ellipsis()
                .with_hinting(!scaled);
                ui.text_block(block);
                ui.advance_cursor(th);
                (max_w, th)
            });
            Ok((w, h))
        })?,
    )?;

    // ---- Shapes (white; current tint colorizes) ----
    g.set(
        "UiRect",
        lua.create_function(|_, (w, h): (f32, f32)| {
            with_ctx((), |ctx| {
                record_item_size(ctx, w, h);
                if is_scale_collapsed(ctx) {
                    return;
                }
                if let Some(img) = ctx.fill_image_stack.last().cloned().flatten() {
                    if w > 0.0 && h > 0.0 && image_size_of(ctx, &img).is_some() {
                        ui_of(ctx).icon(&img, w, h);
                    } else {
                        request_image(ctx, &img);
                    }
                } else {
                    let bg_blur = *ctx.bg_blur_stack.last().unwrap_or(&0.0);
                    let base = if bg_blur > 0.001 {
                        [0.24, 0.24, 0.24, 0.92]
                    } else {
                        [1.0, 1.0, 1.0, 1.0]
                    };
                    ui_of(ctx).quad(w, h, base);
                }
            });
            Ok(())
        })?,
    )?;
    // UiHorizontalGradient(w, h, lr, lg, lb, la, rr, rg, rb, ra) — a w×h quad
    // whose colour runs from the left rgba at its left edge to the right rgba
    // at its right edge (the current tint multiplies both, as for UiRect).
    g.set(
        "UiHorizontalGradient",
        lua.create_function(
            |_,
             (w, h, lr, lg, lb, la, rr, rg, rb, ra): (
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
            )| {
                with_ctx((), |ctx| {
                    record_item_size(ctx, w, h);
                    if is_scale_collapsed(ctx) {
                        return;
                    }
                    ui_of(ctx).horizontal_gradient(w, h, [lr, lg, lb, la], [rr, rg, rb, ra]);
                });
                Ok(())
            },
        )?,
    )?;
    g.set(
        "UiRoundedRect",
        lua.create_function(
            |_, (w, h, radius, _square_format): (f32, f32, f32, Option<bool>)| {
                with_ctx((), |ctx| {
                    record_item_size(ctx, w, h);
                    if is_scale_collapsed(ctx) {
                        return;
                    }
                    if let Some(img) = ctx.fill_image_stack.last().cloned().flatten() {
                        if w > 0.0 && h > 0.0 && image_size_of(ctx, &img).is_some() {
                            ui_of(ctx).icon(&img, w, h);
                        } else {
                            request_image(ctx, &img);
                        }
                    } else {
                        let bg_blur = *ctx.bg_blur_stack.last().unwrap_or(&0.0);
                        let base = if bg_blur > 0.001 {
                            [0.24, 0.24, 0.24, 0.92]
                        } else {
                            [1.0, 1.0, 1.0, 1.0]
                        };
                        ui_of(ctx).rounded_rect(w, h, radius, base);
                    }
                });
                Ok(())
            },
        )?,
    )?;
    g.set(
        "UiRectOutline",
        lua.create_function(|_, (w, h, thickness): (f32, f32, f32)| {
            with_ctx((), |ctx| {
                record_item_size(ctx, w, h);
                ui_of(ctx).rect_outline(w, h, thickness, [1.0, 1.0, 1.0, 1.0]);
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiRoundedRectOutline",
        lua.create_function(|_, (w, h, radius, thickness): (f32, f32, f32, f32)| {
            with_ctx((), |ctx| {
                record_item_size(ctx, w, h);
                ui_of(ctx).rounded_rect_outline(w, h, radius, thickness, [1.0, 1.0, 1.0, 1.0]);
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiCircle",
        lua.create_function(|_, radius: f32| {
            with_ctx((), |ctx| {
                let d = radius * 2.0;
                record_item_size(ctx, d, d);
                if let Some(img) = ctx.fill_image_stack.last().cloned().flatten() {
                    if d > 0.0 && image_size_of(ctx, &img).is_some() {
                        ui_of(ctx).icon(&img, d, d);
                    } else {
                        request_image(ctx, &img);
                    }
                } else {
                    ui_of(ctx).circle(radius, [1.0, 1.0, 1.0, 1.0]);
                }
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiCircleOutline",
        lua.create_function(|_, (radius, thickness): (f32, f32)| {
            with_ctx((), |ctx| {
                record_item_size(ctx, radius * 2.0, radius * 2.0);
                ui_of(ctx).circle_outline(radius, thickness, [1.0, 1.0, 1.0, 1.0]);
            });
            Ok(())
        })?,
    )?;
    // `UiArc(radius, thickness, start, sweep, [cap])`: see `voxel_ui_script::arc`.
    g.set(
        "UiArc",
        lua.create_function(
            |_, (radius, thickness, start, sweep, cap): (f32, f32, f32, f32, Option<String>)| {
                let stroke = crate::arc::arc_stroke(thickness, cap.as_deref())?;
                let (start, sweep) = crate::arc::arc_radians(start, sweep);
                with_ctx((), |ctx| {
                    record_item_size(ctx, radius * 2.0, radius * 2.0);
                    ui_of(ctx).arc(radius, start, sweep, &stroke, [1.0, 1.0, 1.0, 1.0]);
                });
                Ok(())
            },
        )?,
    )?;

    // ---- Screen / window ----
    // UiWidth/UiHeight are window-aware (Teardown): inside a UiWindow they report
    // the window size, else the full screen.
    g.set(
        "UiWidth",
        lua.create_function(|_, ()| {
            Ok(with_ctx(0.0, |ctx| {
                let inv = ctx.root_transform_inv;
                let screen_w = ctx.screen.0;
                ui_of(ctx)
                    .current_window_rect()
                    .map(|r| inv.transform_rect_aabb(r).width)
                    .unwrap_or(screen_w)
            }))
        })?,
    )?;
    g.set(
        "UiHeight",
        lua.create_function(|_, ()| {
            Ok(with_ctx(0.0, |ctx| {
                let inv = ctx.root_transform_inv;
                let screen_h = ctx.screen.1;
                ui_of(ctx)
                    .current_window_rect()
                    .map(|r| inv.transform_rect_aabb(r).height)
                    .unwrap_or(screen_h)
            }))
        })?,
    )?;
    // UiCenter/UiMiddle return HALF the current window/screen width/height
    // (Teardown: the center/middle coordinate, NOT alignment setters).
    g.set(
        "UiCenter",
        lua.create_function(|_, ()| {
            Ok(with_ctx(0.0, |ctx| {
                let inv = ctx.root_transform_inv;
                let screen_w = ctx.screen.0;
                let w = ui_of(ctx)
                    .current_window_rect()
                    .map(|r| inv.transform_rect_aabb(r).width)
                    .unwrap_or(screen_w);
                w * 0.5
            }))
        })?,
    )?;
    g.set(
        "UiMiddle",
        lua.create_function(|_, ()| {
            Ok(with_ctx(0.0, |ctx| {
                let inv = ctx.root_transform_inv;
                let screen_h = ctx.screen.1;
                let h = ui_of(ctx)
                    .current_window_rect()
                    .map(|r| inv.transform_rect_aabb(r).height)
                    .unwrap_or(screen_h);
                h * 0.5
            }))
        })?,
    )?;
    // UiGetScreen returns the active in-world <screen> EntityRegistry handle
    // (or 0 outside an in-world screen draw).
    g.set(
        "UiGetScreen",
        lua.create_function(|_, ()| Ok(with_ctx(0u32, |ctx| ctx.current_screen_handle)))?,
    )?;
    // UiGetScreenSize / UiCanvasSize always report the real screen.
    g.set(
        "UiGetScreenSize",
        lua.create_function(|_, ()| Ok(with_ctx((0.0, 0.0), |ctx| ctx.screen)))?,
    )?;
    // Teardown 2.2.0: `UiCanvasSize()` returns a table `{ w = width, h = height }`.
    g.set(
        "UiCanvasSize",
        lua.create_function(|lua, ()| {
            let (w, h) = with_ctx((0.0f32, 0.0f32), |ctx| ctx.screen);
            let tbl = lua.create_table()?;
            tbl.set("w", w)?;
            tbl.set("h", h)?;
            Ok(tbl)
        })?,
    )?;
    // UiSafeMargins: a fixed 1920×1080 area centered in the screen (Teardown).
    g.set(
        "UiSafeMargins",
        lua.create_function(|_, ()| {
            Ok(with_ctx((0.0f32, 0.0f32, 0.0f32, 0.0f32), |ctx| {
                let (sw, sh) = ctx.screen;
                let w = 1920.0_f32.min(sw);
                let h = 1080.0_f32.min(sh);
                let x0 = (sw - w) * 0.5;
                let y0 = (sh - h) * 0.5;
                (x0, y0, x0 + w, y0 + h)
            }))
        })?,
    )?;

    // ---- Clip / window (Teardown) ----
    g.set(
        "UiClipRect",
        lua.create_function(|_, (w, h, inherit): (f32, f32, Option<bool>)| {
            with_ctx((), |ctx| {
                ui_of(ctx).clip_rect(w, h, inherit.unwrap_or(false))
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiWindow",
        lua.create_function(
            |_, (w, h, clip, inherit): (f32, f32, Option<bool>, Option<bool>)| {
                with_ctx((), |ctx| {
                    let ui = ui_of(ctx);
                    // Honor active UiAlign (e.g. `UiAlign("center middle"); UiWindow(w, h)`),
                    // shifting the window origin to its aligned top-left and resetting inner
                    // alignment to `"top left"` (matching Teardown's UiWindow behavior).
                    let world = ui.place_rect(w, h);
                    let inv = ui.list().current_transform().inverse();
                    let local = inv.transform_rect_aabb(world);
                    if local.x != 0.0 || local.y != 0.0 {
                        ui.translate(local.x, local.y);
                    }
                    ui.align("top left");
                    ui.window_begin(w, h, clip.unwrap_or(false), inherit.unwrap_or(false));
                });
                Ok(())
            },
        )?,
    )?;
    // UiGetCurrentWindow() -> tl_x, tl_y, br_x, br_y (in virtual canvas coords,
    // matching UiGetCursorPos / UiGetScale / UiCanvasSize).
    g.set(
        "UiGetCurrentWindow",
        lua.create_function(|_, ()| {
            Ok(with_ctx(
                (0.0f32, 0.0f32, 0.0f32, 0.0f32),
                |ctx| match ui_of(ctx).current_window_rect() {
                    Some(r) => {
                        let vr = ctx.root_transform_inv.transform_rect_aabb(r);
                        (vr.x, vr.y, vr.x + vr.width, vr.y + vr.height)
                    }
                    None => (0.0, 0.0, ctx.screen.0, ctx.screen.1),
                },
            ))
        })?,
    )?;
    g.set(
        "UiIsInClipRegion",
        lua.create_function(|_, (x, y): (f32, f32)| {
            Ok(with_ctx(true, |ctx| {
                let Some(c) = ui_of(ctx).list().current_clip() else {
                    return true;
                };
                if c.width <= 0.0 || c.height <= 0.0 {
                    return false;
                }
                let vc = ctx.root_transform_inv.transform_rect_aabb(c);
                x >= vc.x && x <= vc.x + vc.width && y >= vc.y && y <= vc.y + vc.height
            }))
        })?,
    )?;
    g.set(
        "UiIsRectFullyClipped",
        lua.create_function(|_, (w, h): (f32, f32)| {
            Ok(with_ctx(false, |ctx| {
                ui_of(ctx).is_rect_fully_clipped(w, h)
            }))
        })?,
    )?;

    // ---- Mouse / input ----
    // UiGetMousePos() -> (x, y): mouse position relative to the current cursor
    // origin (after active transforms), matching Teardown's UiGetMousePos.
    g.set(
        "UiGetMousePos",
        lua.create_function(|_, ()| {
            Ok(with_ctx((0.0f32, 0.0f32), |ctx| {
                let (mx, my) = (ctx.input.mouse_x, ctx.input.mouse_y);
                let inv = ui_of(ctx).list().current_transform().inverse();
                let [lx, ly] = inv.transform_point([mx, my]);
                (lx, ly)
            }))
        })?,
    )?;
    // UiGetCanvasMousePos() -> (x, y): mouse position in virtual canvas space.
    g.set(
        "UiGetCanvasMousePos",
        lua.create_function(|_, ()| {
            Ok(with_ctx((0.0f32, 0.0f32), |ctx| {
                let [vx, vy] = ctx
                    .root_transform_inv
                    .transform_point([ctx.input.mouse_x, ctx.input.mouse_y]);
                (vx, vy)
            }))
        })?,
    )?;
    // UiIsMouseInRect(w, h) -> bool: align-aware hit test of a w×h rect at the
    // current origin against the mouse (Teardown semantics). It takes the mouse
    // from nothing, so a row can ask before drawing its own keys; what is drawn
    // over the rect and reaches outside it hides it.
    g.set(
        "UiIsMouseInRect",
        lua.create_function(|_, (w, h): (f32, f32)| {
            Ok(with_ctx(false, |ctx| {
                let (mx, my) = (ctx.input.mouse_x, ctx.input.mouse_y);
                let teardown_compat = ctx.teardown_compat;
                let ui = ui_of(ctx);
                let shown = !teardown_compat || ui.is_in_clip_region(mx, my);
                let world = ui.place_rect(w, h);
                let inv = ui.list().current_transform().inverse();
                // Asked wherever the mouse is: the scene answers from what was
                // drawn over the rect the frame before.
                pointer::is_over(ctx, inv.transform_rect_aabb(world))
                    && shown
                    && world.contains(mx, my)
            }))
        })?,
    )?;

    // ---- Scroll area (non-Teardown extension, backed by ScrollView) ----
    // UiBeginScroll(id, vw, vh, content_w, content_h) -> ox, oy, inner_w, inner_h.
    // Opens a clipped, scrollable viewport at the current origin. The caller then
    // draws content in **content-local coords** (0..content_h), and content
    // outside the viewport is clipped/scrolled. Must be matched by UiEndScroll.
    g.set(
        "UiBeginScroll",
        lua.create_function(|_, (id, vw, vh, cw, ch): (String, f32, f32, f32, f32)| {
            Ok(with_ctx((0.0f32, 0.0f32, 0.0f32, 0.0f32), |ctx| {
                // Pull the raw pointers out first so the field borrows of
                // `ctx.input` / `ctx.scroll_stack` below don't alias them.
                let ui_ptr = ctx.ui;
                let scroll_ptr = ctx.scroll_states;
                // SAFETY: both valid for the active draw() window (module
                // invariant); single-threaded; not otherwise aliased here.
                let ui = unsafe { &mut *ui_ptr };
                let states = unsafe { &mut *scroll_ptr };

                // `place_rect` yields a WORLD rect (alignment offset +
                // active transform applied). If we hand that to ScrollView,
                // its internal `push_clip` transforms it a SECOND time,
                // landing the clip at 2× the intended position (the "tree
                // invisible / wonky positions" bug). Instead recover the
                // LOCAL rect (alignment offset preserved, transform peeled
                // off) via the inverse, so `push_clip` transforms it exactly
                // once. The scrollbar hit-tests and content drawing all run
                // in this same local space — so localize the mouse to match.
                let world = ui.place_rect(vw, vh);
                let m = ui.list().current_transform();
                let inv = m.inverse();
                let (viewport_local, mut local_input) = localize(inv, world, &ctx.input);
                let outer_consumed = ctx.input.mouse_consumed;
                let area = pointer::open_area(ctx, viewport_local);
                // SAFETY: as above; borrowed again after the call used it.
                let ui = unsafe { &mut *ui_ptr };
                local_input.mouse_consumed |= area.covered;
                let state = states.entry(id.clone()).or_default();
                state.content_size = [cw, ch];
                let view = ScrollView::new(viewport_local);
                let begun = view.begin(state, ui.list(), &mut local_input);
                // Propagate wheel consumption back to the real input so outer
                // scrollables / widgets don't also react to the same wheel.
                ctx.input.scroll_consumed = local_input.scroll_consumed;
                ctx.input.scroll_delta = local_input.scroll_delta;
                // The content doesn't see the mouse where the region doesn't,
                // or where a floating scrollbar thumb lies over it.
                ctx.input.mouse_consumed = local_input.mouse_consumed;
                let result = (
                    state.offset[0],
                    state.offset[1],
                    begun.inner.width,
                    begun.inner.height,
                );
                let layer = ui.active_layer();
                ctx.scroll_stack.push(OpenScroll {
                    id,
                    viewport: viewport_local,
                    transform: m,
                    begun,
                    area,
                    outer_consumed,
                    layer,
                });
                result
            }))
        })?,
    )?;
    // UiScrollRevealY(id, top, bottom, viewport_h, content_h): minimally adjust
    // a named scroll area's persistent Y offset so the content range is visible.
    // This is intentionally called before UiBeginScroll, which makes it usable
    // for virtualized lists whose target row is not currently being drawn.
    g.set(
        "UiScrollRevealY",
        lua.create_function(
            |_, (id, top, bottom, viewport_h, content_h): (String, f32, f32, f32, f32)| {
                with_ctx((), |ctx| {
                    let states = unsafe { &mut *ctx.scroll_states };
                    let state = states.entry(id).or_default();
                    state.content_size[1] = content_h;
                    state.scroll_range_into_view(1, top, bottom, viewport_h);
                });
                Ok(())
            },
        )?,
    )?;
    g.set(
        "UiEndScroll",
        lua.create_function(|lua, ()| {
            with_ctx((), |ctx| {
                let Some(open) = ctx.scroll_stack.pop() else {
                    log::warn!("UiEndScroll called without a matching UiBeginScroll — ignored");
                    return;
                };
                if open.area.in_scene {
                    pointer::close_area(ctx);
                }
                ctx.input.mouse_consumed = open.outer_consumed;
                let ui_ptr = ctx.ui;
                let scroll_ptr = ctx.scroll_states;
                // SAFETY: see UiBeginScroll.
                let ui = unsafe { &mut *ui_ptr };
                let states = unsafe { &mut *scroll_ptr };
                if let Some(state) = states.get_mut(&open.id) {
                    // The viewport is in local space (see UiBeginScroll); the
                    // bar hit-tests run against it, so localize the mouse into
                    // the same space using the begin-time transform.
                    let (_, mut local_input) =
                        localize(open.transform.inverse(), open.viewport, &ctx.input);
                    local_input.mouse_consumed |= open.area.covered;
                    ScrollView::new(open.viewport).end(
                        state,
                        ui.list(),
                        &wgpu_gameui::StyleResolver::new(&theme_of(lua)),
                        &local_input,
                        open.begun,
                    );
                }
            });
            Ok(())
        })?,
    )?;

    // ---- Images (by file path, deferred-loaded) ----
    // UiImage(path, [w], [h]). Draws an image at the current origin (align
    // aware). `path` doubles as the atlas key: a pre-registered key (e.g. the
    // object browser's `objprev:*` thumbnails) draws immediately; any other path
    // is loaded from disk after this frame (see ImageState::flush) and appears
    // next frame. When w/h are omitted the image's natural pixel size is used
    // (0×0 → nothing drawn until the size is known — Teardown-faithful). No
    // implicit cursor advance: position is set via UiTranslate (Teardown layout).
    g.set(
        "UiImage",
        lua.create_function(
            |_,
             (key, a, b, x1, y1): (
                String,
                Option<f32>,
                Option<f32>,
                Option<f32>,
                Option<f32>,
            )| {
                with_ctx((), |ctx| {
                    let resolved = resolve_ui_path(ctx, &key);
                    let (nw, nh) = image_size_of(ctx, &resolved).unwrap_or((0, 0));
                    let crop = match (a, b, x1, y1) {
                        // Teardown 5-arg crop form: UiImage(path, x0, y0, x1, y1)
                        (Some(x0), Some(y0), Some(rx1), Some(ry1)) => {
                            Some((x0, y0, (rx1 - x0).max(0.0), (ry1 - y0).max(0.0)))
                        }
                        _ => None,
                    };
                    let (dw, dh) = match crop {
                        Some((_, _, cw, ch)) => (cw, ch),
                        None => (a.unwrap_or(nw as f32), b.unwrap_or(nh as f32)),
                    };
                    if dw > 0.0 && dh > 0.0 {
                        record_item_size(ctx, dw, dh);
                        if is_scale_collapsed(ctx) {
                            return;
                        }
                        if let Some((x0, y0, cw, ch)) = crop {
                            if nw > 0 && nh > 0 {
                                let ui = ui_of(ctx);
                                let world = ui.place_rect(cw, ch);
                                let inv = ui.list().current_transform().inverse();
                                let local = inv.transform_rect_aabb(world);
                                ui.push();
                                ui.align("top left");
                                ui.translate(local.x, local.y);
                                ui.clip_rect(cw, ch, true);
                                ui.translate(-x0, -y0);
                                ui.icon(&resolved, nw as f32, nh as f32);
                                ui.pop();
                            }
                        } else {
                            ui_of(ctx).icon(&resolved, dw, dh);
                        }
                    }
                    request_image(ctx, &resolved);
                });
                Ok(())
            },
        )?,
    )?;
    // UiImageBox(path, w, h, [borderW], [borderH]).
    // Draws a 9-slice panel when either border > 0, preserving crisp unstretched
    // corners/edges via gameui's instanced nine-slice pipeline; falls back to a
    // plain stretched image when both borders are 0/omitted.
    g.set(
        "UiImageBox",
        lua.create_function(
            |_, (key, w, h, bw, bh): (String, f32, f32, Option<f32>, Option<f32>)| {
                with_ctx((), |ctx| {
                    let resolved = resolve_ui_path(ctx, &key);
                    let raw_bw = bw.unwrap_or(0.0);
                    let raw_bh = bh.unwrap_or(0.0);
                    // Teardown negative borders outset the 9-slice panel beyond (w, h)
                    // (used by drop shadows like `UiImageBox("box-shadow.png", w, h, -50, -50)`).
                    let outset_x = (-raw_bw).max(0.0);
                    let outset_y = (-raw_bh).max(0.0);
                    let bw_px = raw_bw.abs().round() as u32;
                    let bh_px = raw_bh.abs().round() as u32;
                    if w > 0.0 && h > 0.0 {
                        record_item_size(ctx, w, h);
                        if is_scale_collapsed(ctx) {
                            return;
                        }
                        if bw_px > 0 || bh_px > 0 {
                            if let Some(ns_id) = nine_slice_of(ctx, &resolved, bw_px, bh_px) {
                                let ui = ui_of(ctx);
                                let world = ui.place_rect(w, h);
                                let inv = ui.list().current_transform().inverse();
                                let local = inv.transform_rect_aabb(world);
                                ui.list().nine_slice_id(
                                    ns_id,
                                    local.x - outset_x,
                                    local.y - outset_y,
                                    local.width + 2.0 * outset_x,
                                    local.height + 2.0 * outset_y,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                            } else {
                                request_nine_slice(ctx, &resolved, bw_px, bh_px);
                            }
                        } else {
                            if image_size_of(ctx, &resolved).is_some() {
                                ui_of(ctx).icon(&resolved, w, h);
                            }
                            request_image(ctx, &resolved);
                        }
                    } else if bw_px > 0 || bh_px > 0 {
                        request_nine_slice(ctx, &resolved, bw_px, bh_px);
                    } else {
                        request_image(ctx, &resolved);
                    }
                });
                Ok(())
            },
        )?,
    )?;
    // UiFillImage(path): Teardown 2.2.0 state setter (pushed/popped by UiPush/UiPop)
    // that fills subsequent `UiRect`, `UiRoundedRect`, and `UiCircle` calls with `path`.
    g.set(
        "UiFillImage",
        lua.create_function(|_, key: Option<String>| {
            with_ctx((), |ctx| {
                let resolved = key
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .map(|k| resolve_ui_path(ctx, k));
                if let Some(ref path) = resolved {
                    request_image(ctx, path);
                }
                if let Some(top) = ctx.fill_image_stack.last_mut() {
                    *top = resolved;
                }
            });
            Ok(())
        })?,
    )?;
    // UiHasImage(path) -> bool (checks both loaded GPU atlas and resolved file on disk;
    // also works when called from `init()` / `tick()` outside `draw()`).
    g.set(
        "UiHasImage",
        lua.create_function(|_, key: String| {
            let in_draw = UI.with(|c| {
                c.borrow_mut().as_mut().map(|ctx| {
                    let resolved = resolve_ui_path(ctx, &key);
                    image_size_of(ctx, &resolved).is_some()
                        || (!resolved.is_empty() && std::path::Path::new(&resolved).is_file())
                })
            });
            if let Some(found) = in_draw {
                return Ok(found);
            }
            let mod_root = crate::hooks::active_mod_root();
            let resolved = resolve_ui_path_with_root(mod_root.as_deref(), &key);
            Ok(!resolved.is_empty() && std::path::Path::new(&resolved).is_file())
        })?,
    )?;
    // UiGetImageSize(path) -> (w, h) (works both inside `draw()` and from `init()`/`tick()`).
    g.set(
        "UiGetImageSize",
        lua.create_function(|_, key: String| {
            let in_draw = UI.with(|c| {
                c.borrow_mut().as_mut().map(|ctx| {
                    let resolved = resolve_ui_path(ctx, &key);
                    request_image(ctx, &resolved);
                    let (w, h) = probe_image_size_of(ctx, &resolved).unwrap_or((0, 0));
                    (w as f32, h as f32)
                })
            });
            if let Some(dims) = in_draw {
                return Ok(dims);
            }
            let mod_root = crate::hooks::active_mod_root();
            let resolved = resolve_ui_path_with_root(mod_root.as_deref(), &key);
            let (w, h) = if !resolved.is_empty() && std::path::Path::new(&resolved).is_file() {
                image::image_dimensions(&resolved).unwrap_or((0, 0))
            } else {
                (0, 0)
            };
            Ok((w as f32, h as f32))
        })?,
    )?;
    // UiUnloadImage(path). Drops the cached image (next reference re-loads). The
    // atlas slot is not reclaimed (the atlas has no reclamation) — see
    // image_cache.rs. Takes effect on the next flush; the size cache is cleared
    // immediately so a same-frame UiHasImage reflects it.
    g.set(
        "UiUnloadImage",
        lua.create_function(|_, key: String| {
            with_ctx((), |ctx| {
                let resolved = resolve_ui_path(ctx, &key);
                // SAFETY: see module safety invariant; pointer valid during draw().
                let img = unsafe { &mut *ctx.image };
                img.unloads.insert(resolved.clone());
                img.sizes.remove(&resolved);
                img.nine_slices.retain(|(p, _, _), _| p != &resolved);
            });
            Ok(())
        })?,
    )?;
    // UiImageButton(path, [w], [h]) -> pressed. Draws the image at the current
    // origin (align aware) and reports a click anywhere inside its rect. Natural
    // size when w/h omitted (no hit area until the size is known).
    g.set(
        "UiImageButton",
        lua.create_function(|_, (key, w, h): (String, Option<f32>, Option<f32>)| {
            Ok(with_ctx(false, |ctx| {
                let resolved = resolve_ui_path(ctx, &key);
                let (nw, nh) = image_size_of(ctx, &resolved).unwrap_or((0, 0));
                let dw = w.unwrap_or(nw as f32);
                let dh = h.unwrap_or(nh as f32);
                let (mx, my, clicked_flag) = (
                    ctx.input.mouse_x,
                    ctx.input.mouse_y,
                    ctx.input.mouse_clicked,
                );
                let down_flag = ctx.input.mouse_down;
                let style = ctx.text_style.last().cloned().unwrap_or_default();
                let hit = if dw > 0.0 && dh > 0.0 {
                    let ui = ui_of(ctx);
                    let rect = ui.place_rect(dw, dh);
                    let inv = ui.list().current_transform().inverse();
                    let in_clip = ui.is_in_clip_region(mx, my);
                    let hovered = pointer::reaches(ctx, inv.transform_rect_aabb(rect))
                        && in_clip
                        && rect.contains(mx, my);
                    let ui = ui_of(ctx);
                    let pressed = hovered && down_flag;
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
                        ui.push();
                        if let Some(c) = filter {
                            ui.color_filter(c[0], c[1], c[2], c[3]);
                        }
                        if pdx != 0.0 || pdy != 0.0 {
                            ui.translate(pdx, pdy);
                        }
                    }
                    // Drawn even before the image has loaded: an explicit size
                    // gives a hit area now, and the renderer skips a sprite key
                    // that isn't registered yet, exactly as `UiImage` relies on.
                    ui.icon(&resolved, dw, dh);
                    if needs_scope {
                        ui.pop();
                    }
                    record_item_world_rect(ctx, dw, dh, rect);
                    hovered && clicked_flag
                } else {
                    false
                };
                request_image(ctx, &resolved);
                hit
            }))
        })?,
    )?;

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

    // ---- Teardown parity: modals, input gating, cursor, focus, world-space ----

    // UiModalBegin([force [, noNavReset]]) — begin a modal scope. Disables input
    // for everything outside the winning modal until UiModalEnd (or UiPop).
    // Passing `force = true` overrides earlier modals drawn in the same frame so
    // topmost dialogs / dropdown popups exclusively receive input.
    g.set(
        "UiModalBegin",
        lua.create_function(|_, (force, _no_nav_reset): (Option<bool>, Option<bool>)| {
            let force = force.unwrap_or(false);
            with_ctx((), |ctx| {
                if ctx.teardown_compat && !ctx.ignore_modal_arbiter {
                    let depth = ctx.modal_id_stack.len();
                    let prev_id = ctx.modal_id_stack.last().copied().unwrap_or(0);
                    let id = if !force && prev_id != 0 {
                        // Nested non-forced `UiModalBegin()` inside an already-active modal
                        // (e.g. `menu.lua` wrapping `drawOptions`/`drawExpansions`) stays
                        // inside the enclosing modal scope rather than shadowing it with a
                        // non-winning ID.
                        prev_id
                    } else {
                        MODAL_ARBITER.with(|m| m.borrow_mut().begin_modal(force))
                    };
                    ctx.modal_prev_ids.push((depth, prev_id));
                    if let Some(top) = ctx.modal_id_stack.last_mut() {
                        *top = id;
                    }
                }
                ctx.next_layer_index += 1;
                ctx.modal_depth += 1;
                ctx.layer_push_base_stack.push(ctx.saved_transforms.len());
                let ui = ui_of(ctx);
                let prev_tx = ui.list().current_transform();
                let prev_tint = ui.list().current_tint();
                let r = ui.place_rect(1.0, 1.0); // modal covers current placement area
                ui.modal_begin(r);
                let layer = ui.active_layer();
                // Preserve the active transform & tint (e.g. mod 1920x1080 virtual-canvas
                // scale and window animator fade) on the freshly pushed modal layer.
                apply_affine_to_ui(ui, prev_tx);
                ui.list().set_tint(prev_tint);
                if ctx.teardown_compat
                    && !ctx.ignore_modal_arbiter
                    && let Some(layer) = layer
                    // SAFETY: null, or valid during draw().
                    && let Some(scene) = unsafe { ctx.scene.as_mut() }
                {
                    let id = ctx.modal_id_stack.last().copied().unwrap_or(0);
                    scene.ranked_modals.push((layer, id));
                }
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiModalEnd",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                let depth = ctx.modal_id_stack.len();
                if ctx.modal_prev_ids.last().is_some_and(|&(d, _)| d == depth) {
                    let (_, prev_id) = ctx.modal_prev_ids.pop().unwrap();
                    if let Some(top) = ctx.modal_id_stack.last_mut() {
                        *top = prev_id;
                    }
                }
                if ctx.modal_depth > 0 {
                    ctx.modal_depth -= 1;
                }
                if ctx.layer_push_base_stack.len() > 1 {
                    ctx.layer_push_base_stack.pop();
                }
                ui_of(ctx).modal_end();
            });
            Ok(())
        })?,
    )?;

    // UiDisableInput() / UiEnableInput() — toggle a flag scoped to UiPush/UiPop.
    g.set(
        "UiDisableInput",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.input_disabled_stack.last_mut() {
                    *top = true;
                }
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiEnableInput",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.input_disabled_stack.last_mut() {
                    *top = false;
                }
            });
            Ok(())
        })?,
    )?;
    // UiReceivesInput() -> bool
    g.set(
        "UiReceivesInput",
        lua.create_function(|_, ()| {
            Ok(with_ctx(true, |ctx| {
                !is_input_disabled(ctx) && !ctx.input.mouse_consumed
            }))
        })?,
    )?;

    // UiMakeInteractive() — signal the game to enable UI interaction without
    // pausing. Must be called continuously every frame.
    g.set(
        "UiMakeInteractive",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                // SAFETY: valid during draw(); single-threaded.
                unsafe { *ctx.make_interactive = true };
            });
            Ok(())
        })?,
    )?;

    // UiSetCursorState(state) — 0=show, 1=hide, 2=hide+lock. We map 0 to
    // requesting the Default cursor; 1/2 to hiding (the game handles the
    // windowing side).
    g.set(
        "UiSetCursorState",
        lua.create_function(|_, state: i64| {
            with_ctx((), |ctx| {
                // SAFETY: valid during draw(); single-threaded.
                let cursor = unsafe { &mut *ctx.cursor };
                if state == 0 {
                    cursor.request(CursorIcon::Default);
                }
                // state 1/2: the game hides the cursor; we don't model it
                // here (the game checks the value it received).
            });
            Ok(())
        })?,
    )?;

    // UiBlur(amount) — request a backdrop blur. The game drains this after
    // draw() and applies `UiRenderer::blur_backdrop`. Teardown's `UiBlur` is a
    // Gaussian screen blur (not a focus blur).
    g.set(
        "UiBlur",
        lua.create_function(|_, amount: f32| {
            let amt = amount.clamp(0.0, 1.0);
            with_ctx((), |ctx| {
                // SAFETY: valid during draw(); single-threaded.
                unsafe { *ctx.blur_request = Some(amt) };
                push_blur_layer(ctx, amt);
            });
            Ok(())
        })?,
    )?;

    // UiGetCursorPos() -> x, y — returns the current UI drawing cursor origin
    // in root/virtual-canvas coordinates (Teardown semantics).
    g.set(
        "UiGetCursorPos",
        lua.create_function(|_, ()| {
            Ok(with_ctx((0.0f32, 0.0f32), |ctx| {
                let c = ui_of(ctx).cursor();
                let [vx, vy] = ctx.root_transform_inv.transform_point(c);
                (vx, vy)
            }))
        })?,
    )?;
    // UiSound(path [, volume, pitch, pan]) — queue a UI sound effect.
    g.set(
        "UiSound",
        lua.create_function(
            |_, (path, volume, _pitch, _pan): (String, Option<f32>, Option<f32>, Option<f32>)| {
                with_ctx((), |ctx| {
                    let resolved = resolve_ui_path(ctx, &path);
                    ctx.ui_sounds
                        .push((resolved, volume.unwrap_or(1.0).clamp(0.0, 2.0)));
                });
                Ok(())
            },
        )?,
    )?;
    // Teardown cursor-state constants.
    g.set("UI_CURSOR_SHOW", 0i64)?;
    g.set("UI_CURSOR_HIDE", 1i64)?;
    g.set("UI_CURSOR_HIDE_AND_LOCK", 2i64)?;

    // UiBackgroundBlur(amount) — per-shape frosted backdrop blur state (scoped
    // to UiPush/UiPop, consumed by UiRect/UiRoundedRect). Distinct from
    // full-screen `UiBlur(amount)` so dropdown cards never blur the Options
    // modal behind them or split the layer stack mid-UiPush.
    g.set(
        "UiBackgroundBlur",
        lua.create_function(|_, amount: Option<f32>| {
            let amt = amount.unwrap_or(0.0).clamp(0.0, 1.0);
            with_ctx((), |ctx| {
                if let Some(top) = ctx.bg_blur_stack.last_mut() {
                    *top = amt;
                }
            });
            Ok(())
        })?,
    )?;
    // UiSoundLoop(path [, volume, pitch]) — per-frame UI looping sound keepalive.
    // Do NOT push into one-shot `ui_sounds` (calling it every frame at 240 Hz
    // would stack hundreds of overlapping copies).
    g.set(
        "UiSoundLoop",
        lua.create_function(
            |_, (_path, _volume, _pitch): (String, Option<f32>, Option<f32>)| Ok(()),
        )?,
    )?;
    // UiMute(amount [, music]) — mute game audio and optionally music for the next frame.
    g.set(
        "UiMute",
        lua.create_function(|_, (amount, _music): (Option<f32>, Option<bool>)| {
            let amt = amount.unwrap_or(0.0).clamp(0.0, 1.0);
            with_ctx((), |ctx| {
                ctx.mute_amount = amt;
            });
            Ok(())
        })?,
    )?;
    // UiGetItemSize() -> w, h
    g.set(
        "UiGetItemSize",
        lua.create_function(|_, ()| Ok(with_ctx((0.0f32, 0.0f32), |ctx| ctx.last_item_size)))?,
    )?;
    // UiAutoTranslate(value)
    g.set(
        "UiAutoTranslate",
        lua.create_function(|_, value: Option<bool>| {
            with_ctx((), |ctx| {
                ctx.auto_translate = value.unwrap_or(false);
            });
            Ok(())
        })?,
    )?;
    // UiBeginFrame() / UiResetFrame() / UiFrameOccupy(w, h) / UiEndFrame() / UiFrameSkipItem(skip)
    g.set(
        "UiBeginFrame",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                ctx.frame_stack.push(UiFrameBounds::default());
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiResetFrame",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.frame_stack.last_mut() {
                    *top = UiFrameBounds::default();
                }
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiFrameOccupy",
        lua.create_function(|_, (w, h): (f32, f32)| {
            with_ctx((), |ctx| {
                record_item_size(ctx, w.max(0.0), h.max(0.0));
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiEndFrame",
        lua.create_function(|_, ()| {
            Ok(with_ctx((0.0f32, 0.0f32), |ctx| {
                let (w, h) = ctx
                    .frame_stack
                    .pop()
                    .map(|f| f.size())
                    .unwrap_or((0.0, 0.0));
                let new_len = ctx.frame_stack.len();
                for lim in &mut ctx.frame_skip_limit_stack {
                    *lim = (*lim).min(new_len);
                }
                ctx.last_item_size = (w, h);
                (w, h)
            }))
        })?,
    )?;
    g.set(
        "UiFrameSkipItem",
        lua.create_function(|_, skip: Option<bool>| {
            with_ctx((), |ctx| {
                let depth = ctx.frame_stack.len();
                if let Some(top) = ctx.frame_skip_limit_stack.last_mut() {
                    if skip.unwrap_or(false) {
                        *top = depth;
                    } else {
                        *top = (*top).min(depth.saturating_sub(1));
                    }
                }
            });
            Ok(())
        })?,
    )?;
    // UiGetFrameNo() -> frameNo (constant within a single rendered frame;
    // incremented once per frame by `advance_frame_no()`).
    g.set(
        "UiGetFrameNo",
        lua.create_function(|_, ()| Ok(current_frame_no()))?,
    )?;
    // UiGetLanguage() -> index (0 = English, synced with options.game.language)
    g.set(
        "UiGetLanguage",
        lua.create_function(|_, ()| Ok(crate::hooks::current_language()))?,
    )?;

    // UiGetRelativePos() -> (x, y): cursor position relative to the current
    // UiWindow origin (or canvas origin when no UiWindow is active), in virtual
    // canvas coordinates.
    g.set(
        "UiGetRelativePos",
        lua.create_function(|_, ()| {
            Ok(with_ctx((0.0_f32, 0.0_f32), |ctx| {
                let inv = ctx.root_transform_inv;
                let ui = ui_of(ctx);
                let c = ui.cursor();
                let [vx, vy] = inv.transform_point(c);
                match ui.current_window_rect() {
                    Some(w) => {
                        let vw = inv.transform_rect_aabb(w);
                        (vx - vw.x, vy - vw.y)
                    }
                    None => (vx, vy),
                }
            }))
        })?,
    )?;

    // UiIsInCurrentWindow(x, y) -> bool (canvas coords)
    g.set(
        "UiIsInCurrentWindow",
        lua.create_function(|_, (x, y): (f32, f32)| {
            Ok(with_ctx(true, |ctx| {
                match ui_of(ctx).current_window_rect() {
                    Some(r) => ctx.root_transform_inv.transform_rect_aabb(r).contains(x, y),
                    None => true, // no window active: everything is "in" it
                }
            }))
        })?,
    )?;

    // UiIsFullyClipped(w, h) -> bool — true when the rect at the current
    // cursor position is fully outside the clip region.
    g.set(
        "UiIsFullyClipped",
        lua.create_function(|_, (w, h): (f32, f32)| {
            Ok(with_ctx(false, |ctx| {
                ui_of(ctx).is_rect_fully_clipped(w, h)
            }))
        })?,
    )?;

    // UiForceFocus(id) — force focus onto a component by string id.
    //
    // In Teardown (`teardown_compat`), `UiForceFocus` / `UiIsComponentInFocus`
    // belong to the gamepad/keyboard navigation system (never `UiTextInput`,
    // which takes an explicit `focus` arg). Routing `UiForceFocus("ITEM_...")`
    // into `wgpu-gameui`'s widget `FocusState` leaves a sticky phantom nav
    // focus across frames while using a mouse (`LastInputDevice() == 1`),
    // causing `UiList` to overwrite the mouse-hovered `focusedComponentIdx`
    // with the stale focused row (breaking dropdown selection). Keep Teardown
    // nav focus inactive in mouse mode and isolated from `UiTextInput`'s
    // `FocusState`.
    g.set(
        "UiForceFocus",
        lua.create_function(|_, id: Option<String>| {
            with_ctx((), |ctx| {
                if ctx.teardown_compat {
                    return;
                }
                if let Some(id) = id.filter(|s| !s.is_empty()) {
                    let fid = focus_id_from_str(&id);
                    // SAFETY: valid during draw(); single-threaded.
                    unsafe { (*ctx.focus).request(fid) };
                }
            });
            Ok(())
        })?,
    )?;
    // UiFocusedComponentId() -> string|nil
    g.set(
        "UiFocusedComponentId",
        lua.create_function(|_, ()| {
            Ok(with_ctx(None, |ctx| {
                if ctx.teardown_compat {
                    return None;
                }
                // SAFETY: valid during draw(); single-threaded.
                let focused = unsafe { (*ctx.focus).focused() };
                focused.map(|fid| fid.to_string())
            }))
        })?,
    )?;
    // UiIsComponentInFocus(id) -> bool
    g.set(
        "UiIsComponentInFocus",
        lua.create_function(|_, id: Option<String>| {
            let Some(id) = id.filter(|s| !s.is_empty()) else {
                return Ok(false);
            };
            Ok(with_ctx(false, |ctx| {
                if ctx.teardown_compat {
                    return false;
                }
                let fid = focus_id_from_str(&id);
                // SAFETY: valid during draw(); single-threaded.
                unsafe { (*ctx.focus).focused() == Some(fid) }
            }))
        })?,
    )?;
    // UiFocusedComponentRect([n]) -> w, h, x, y — last-drawn focused widget
    // rect. The `n` (parent group) arg is accepted but ignored (we don't
    // model nav groups).
    g.set(
        "UiFocusedComponentRect",
        lua.create_function(|_, _n: Option<i64>| {
            Ok(with_ctx(
                (0.0f32, 0.0f32, 0.0f32, 0.0f32),
                |ctx| match ctx.focused_widget_rect {
                    Some(r) => (r.width, r.height, r.x, r.y),
                    None => (0.0, 0.0, 0.0, 0.0),
                },
            ))
        })?,
    )?;

    // UiWorldToPixel(point) -> x, y, distance — project a 3D world point to UI
    // pixel coords. `point` is a table {x=, y=, z=} or {1=, 2=, 3=}.
    g.set(
        "UiWorldToPixel",
        lua.create_function(|_, point: LuaTable| {
            Ok(with_ctx((0.0f32, 0.0f32, 0.0f32), |ctx| {
                let px = point
                    .get::<f32>("x")
                    .or_else(|_| point.get(1))
                    .unwrap_or(0.0);
                let py = point
                    .get::<f32>("y")
                    .or_else(|_| point.get(2))
                    .unwrap_or(0.0);
                let pz = point
                    .get::<f32>("z")
                    .or_else(|_| point.get(3))
                    .unwrap_or(0.0);
                // Project into real logical viewport pixels (matching `view_proj`'s
                // render viewport), then invert `current_transform()` into the caller's
                // local UI space (handling virtual 1920×1080 scaling, letterboxing, and
                // any active `UiTranslate`/`UiScale`/`UiWindow` in one step).
                match wgpu_gameui::world_to_screen(
                    [px, py, pz],
                    &ctx.view_proj,
                    ctx.viewport.0,
                    ctx.viewport.1,
                ) {
                    Some((sx, sy, w)) => {
                        let inv = ui_of(ctx).list().current_transform().inverse();
                        let [lx, ly] = inv.transform_point([sx, sy]);
                        (lx, ly, w)
                    }
                    None => (0.0, 0.0, -1.0), // behind camera
                }
            }))
        })?,
    )?;

    // UiPixelToWorld(x, y) -> Vec(dx, dy, dz) — unproject a UI pixel (in the
    // caller's current local UI coordinate space) to a unit world-space ray
    // direction from the camera.
    g.set(
        "UiPixelToWorld",
        lua.create_function(|lua, (x, y): (f32, f32)| {
            let dir = with_ctx([0.0f32, 0.0, -1.0], |ctx| {
                // Convert local UI `(x, y)` into real logical viewport pixels first so
                // virtual-canvas scaling, letterboxing, and nested `UiTranslate`/`UiScale`
                // are exact inverses of `UiWorldToPixel`.
                let [sx, sy] = ui_of(ctx)
                    .list()
                    .current_transform()
                    .transform_point([x, y]);
                let ndc_x = 2.0 * sx / ctx.viewport.0.max(1.0) - 1.0;
                let ndc_y = 1.0 - 2.0 * sy / ctx.viewport.1.max(1.0);
                unproject_ray_dir(&ctx.view_proj, ndc_x, ndc_y)
            });
            let t = lua.create_table_with_capacity(3, 0)?;
            t.raw_set(1, dir[0])?;
            t.raw_set(2, dir[1])?;
            t.raw_set(3, dir[2])?;
            Ok(t)
        })?,
    )?;

    // ---- Teardown parity: text helpers ----

    // UiTextDisableWildcards(disable) — no-op stub. We don't support [[icon]]
    // wildcard markup, so this is always a no-op.
    g.set(
        "UiTextDisableWildcards",
        lua.create_function(|_, disable: bool| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.disable_wildcards = disable;
                }
            });
            Ok(())
        })?,
    )?;

    // UiTextUniformHeight(uniform) — toggle fixed line height.
    g.set(
        "UiTextUniformHeight",
        lua.create_function(|_, uniform: bool| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.uniform_height = uniform;
                }
            });
            Ok(())
        })?,
    )?;

    // UiGetSymbolsCount(text) -> int — UTF-8 grapheme cluster count.
    g.set(
        "UiGetSymbolsCount",
        lua.create_function(|_, text: String| {
            use unicode_segmentation::UnicodeSegmentation;
            Ok(text.graphemes(true).count() as i64)
        })?,
    )?;

    // UiTextSymbolsSub(text, from, to) -> string — grapheme-aware substring.
    // Teardown uses 1-based indices.
    g.set(
        "UiTextSymbolsSub",
        lua.create_function(|_, (text, from, to): (String, i64, i64)| {
            use unicode_segmentation::UnicodeSegmentation;
            let graphemes: Vec<&str> = text.graphemes(true).collect();
            let from = (from.max(1) as usize).min(graphemes.len() + 1);
            let to = (to.max(0) as usize).min(graphemes.len());
            if from > to {
                return Ok(String::new());
            }
            Ok(graphemes[from - 1..to].concat())
        })?,
    )?;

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

    // ---- Navigation system (Teardown parity) ----
    // These functions implement Teardown's nav-group model as thin shims over
    // our FocusState. Full Teardown neighbor-search is out of scope, but Tab
    // navigation and focus queries work. The shims exist so Teardown mods that
    // call these functions don't error — they track state in UiCtx but the
    // actual focus routing is handled by the existing FocusState integration.

    // UiNavComponent(id) — register a string-named component for navigation.
    // We hash the string to a FocusId and track it in the current nav group.
    g.set(
        "UiNavComponent",
        lua.create_function(|_, id: String| {
            with_ctx((), |ctx| {
                if ctx.nav_ignore {
                    return;
                }
                let _fid = focus_id_from_str(&id);
                if let Some(group) = ctx.nav_groups.last_mut() {
                    group.count += 1;
                }
                // Record the focused widget rect for UiFocusedComponentRect.
                // The actual focus registration happens via the existing
                // FocusState integration in each widget binding.
                let ui = unsafe { &mut *ctx.ui };
                let world = ui.place_rect(1.0, 1.0);
                let inv = ui.list().current_transform().inverse();
                ctx.focused_widget_rect = Some(inv.transform_rect_aabb(world));
            });
            Ok(())
        })?,
    )?;

    // UiNavGroupBegin() — begin a navigation group scope.
    g.set(
        "UiNavGroupBegin",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                ctx.nav_groups.push(NavGroup {
                    size_hint: 0,
                    count: 0,
                });
            });
            Ok(())
        })?,
    )?;

    // UiNavGroupEnd() — end the current navigation group scope.
    g.set(
        "UiNavGroupEnd",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                ctx.nav_groups.pop();
            });
            Ok(())
        })?,
    )?;

    // UiNavGroupSize(hint) — set the expected component count for the current
    // nav group. Accepted for Teardown compat; our focus system doesn't need it.
    g.set(
        "UiNavGroupSize",
        lua.create_function(|_, hint: i64| {
            with_ctx((), |ctx| {
                if let Some(group) = ctx.nav_groups.last_mut() {
                    group.size_hint = hint.max(0) as usize;
                }
            });
            Ok(())
        })?,
    )?;

    // UiIgnoreNavigation(ignore) — exclude subsequent components from nav.
    g.set(
        "UiIgnoreNavigation",
        lua.create_function(|_, ignore: bool| {
            with_ctx((), |ctx| {
                ctx.nav_ignore = ignore;
            });
            Ok(())
        })?,
    )?;

    // UiResetNavigation() — reset all nav state for this frame.
    g.set(
        "UiResetNavigation",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                ctx.nav_ignore = false;
                ctx.nav_skip_update = false;
                ctx.nav_groups.clear();
            });
            Ok(())
        })?,
    )?;

    // UiNavSkipUpdate(skip) — skip the navigation update this frame.
    g.set(
        "UiNavSkipUpdate",
        lua.create_function(|_, skip: bool| {
            with_ctx((), |ctx| {
                ctx.nav_skip_update = skip;
            });
            Ok(())
        })?,
    )?;

    // ---- Beyond-Teardown: non-interactive widgets ----
    // These widgets draw through a StyleResolver and don't need input/focus.

    // UiSeparator([orientation]) — draw a horizontal (0) or vertical (1) rule.
    // Defaults to horizontal. Advances the cursor by the separator thickness.
    g.set(
        "UiSeparator",
        lua.create_function(|lua, orientation: Option<i64>| {
            with_ctx((), |ctx| {
                let theme = theme_of(lua);
                let style = StyleResolver::new(&theme);
                let ui = unsafe { &mut *ctx.ui };
                let thickness = style.scalar(StyleKey::BorderWidth).max(1.0);
                let w = ctx.screen.0; // full width by default
                let (width, height) = match orientation.unwrap_or(0) {
                    1 => (thickness, theme.list_row_height), // vertical: one row tall
                    _ => (w, thickness),                     // horizontal: full width, thin
                };
                let world = ui.place_rect(width, height);
                let inv = ui.list().current_transform().inverse();
                let local = inv.transform_rect_aabb(world);
                let list = ui.list();
                let sep = match orientation.unwrap_or(0) {
                    1 => Separator::vertical(),
                    _ => Separator::horizontal(),
                };
                sep.draw(local, list, &style);
                ui_of(ctx).advance_cursor(height);
            });
            Ok(())
        })?,
    )?;

    // UiProgressBar(value, [w], [h], [show_text], [mode]) — draw a progress bar.
    // `value` is 0.0..=1.0 (or elapsed seconds when `mode == "indeterminate"`).
    // `mode` may be `"accent"` / `"solid"` (Forge accent fill across the full
    // range, for neutral/loading progress) or `"indeterminate"` (sweeping accent
    // shimmer). Defaults to stat-banded fill. Advances the cursor by height.
    g.set(
        "UiProgressBar",
        lua.create_function(
            |lua,
             (value, w, h, show_text, mode): (
                f32,
                Option<f32>,
                Option<f32>,
                Option<bool>,
                Option<String>,
            )| {
                with_ctx((), |ctx| {
                    let theme = theme_of(lua);
                    let style = StyleResolver::new(&theme);
                    let ui = unsafe { &mut *ctx.ui };
                    let width = w.unwrap_or(200.0).max(1.0);
                    let height = h.unwrap_or(22.0).max(1.0);
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let local = inv.transform_rect_aabb(world);
                    let list = ui.list();
                    let bar = match mode.as_deref() {
                        Some("indeterminate") => {
                            let elapsed = std::time::Duration::from_secs_f32(value.max(0.0));
                            ProgressBar::indeterminate(indeterminate_step(elapsed))
                        }
                        Some("accent" | "solid") => ProgressBar::new(value.clamp(0.0, 1.0))
                            .with_fill(ProgressFill::Solid(StyleKey::Accent))
                            .with_text(show_text.unwrap_or(false)),
                        _ => ProgressBar::new(value.clamp(0.0, 1.0))
                            .with_text(show_text.unwrap_or(false)),
                    };
                    bar.draw(local, list, &style);
                    ui_of(ctx).advance_cursor(height);
                });
                Ok(())
            },
        )?,
    )?;

    // UiSpinner(radius, phase, [sweep]) — draw gameui's Forge busy spinner
    // (subtle track ring + rotating accent arc) centered at the aligned box of
    // size `2*radius × 2*radius`. Does not advance the cursor.
    g.set(
        "UiSpinner",
        lua.create_function(|lua, (radius, phase, sweep): (f32, f32, Option<f32>)| {
            with_ctx((), |ctx| {
                let theme = theme_of(lua);
                let style = StyleResolver::new(&theme);
                let r = radius.max(2.0);
                let d = r * 2.0;
                let ui = unsafe { &mut *ctx.ui };
                let world = ui.place_rect(d, d);
                let inv = ui.list().current_transform().inverse();
                let local = inv.transform_rect_aabb(world);
                let center = (local.x + local.width * 0.5, local.y + local.height * 0.5);
                busy_spinner(ui.list(), &style, center, r, phase, sweep.unwrap_or(1.8));
            });
            Ok(())
        })?,
    )?;

    // UiBanner(severity, message, [title], [w], [action]) -> pressed — draw a
    // severity banner, with an optional action key at its trailing edge.
    // severity: 0=info, 1=success, 2=warning, 3=error. Advances cursor by its
    // measured height; returns whether the action was pressed.
    g.set(
        "UiBanner",
        lua.create_function(
            |lua,
             (severity, message, title, w, action): (
                i64,
                String,
                Option<String>,
                Option<f32>,
                Option<String>,
            )| {
                Ok(with_ctx(false, |ctx| {
                    let theme = theme_of(lua);
                    let style = StyleResolver::new(&theme);
                    // SAFETY: valid during draw() (module invariant); not aliased.
                    let ui = unsafe { &mut *ctx.ui };
                    let width = w.unwrap_or(300.0).max(1.0);
                    let sev = match severity {
                        1 => Severity::Success,
                        2 => Severity::Warning,
                        3 => Severity::Error,
                        _ => Severity::Info,
                    };
                    let mut banner = Banner::new(sev, &message);
                    if let Some(t) = &title {
                        banner = banner.with_title(t);
                    }
                    if let Some(a) = &action {
                        banner = banner.action(a);
                    }
                    let height = banner.measure_height(ui.list(), &style, width);
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, input) = localize(inv, world, &ctx.input);
                    let pressed =
                        pointer::draw_widget(ctx, &theme, &input, |cx| banner.draw(rect, cx))
                            && !is_input_disabled(ctx);
                    ui_of(ctx).advance_cursor(height);
                    pressed
                }))
            },
        )?,
    )?;

    // UiGroupBegin(title, [w], [h]) -> content_rect {x, y, w, h}
    // Begins a titled group container. Caller draws children inside the
    // returned content rect, then calls UiGroupEnd(). The group auto-advances
    // by the full outer height.
    g.set(
        "UiGroupBegin",
        lua.create_function(|lua, (title, w, h): (String, Option<f32>, Option<f32>)| {
            with_ctx(Ok(LuaValue::Nil), |ctx| {
                let theme = theme_of(lua);
                let style = StyleResolver::new(&theme);
                let ui = unsafe { &mut *ctx.ui };
                let width = w.unwrap_or(300.0).max(1.0);
                let height = h.unwrap_or(120.0).max(1.0);
                let world = ui.place_rect(width, height);
                let inv = ui.list().current_transform().inverse();
                let local = inv.transform_rect_aabb(world);
                let list = ui.list();
                let content = Group::new(&title).draw(local, list, &style);
                // Store the group info for UiGroupEnd to advance cursor.
                // We push onto a group stack stored in... we don't have one.
                // For now, advance by height and return content rect.
                ui_of(ctx).advance_cursor(height);
                let t = lua.create_table()?;
                t.set("x", content.x)?;
                t.set("y", content.y)?;
                t.set("w", content.width)?;
                t.set("h", content.height)?;
                Ok(LuaValue::Table(t))
            })
        })?,
    )?;

    // UiGroupEnd() — end a group scope. In Teardown, UiGroupBegin pushes
    // layout state. We simplify: the group is self-contained so this is a
    // no-op (cursor was already advanced by UiGroupBegin).
    g.set("UiGroupEnd", lua.create_function(|_, ()| Ok(()))?)?;

    // UiPanel([w], [h]) — draw a plain panel at the current cursor position.
    // Advances cursor by height.
    g.set(
        "UiPanel",
        lua.create_function(|lua, (w, h): (Option<f32>, Option<f32>)| {
            with_ctx((), |ctx| {
                let theme = theme_of(lua);
                let style = StyleResolver::new(&theme);
                let ui = unsafe { &mut *ctx.ui };
                let width = w.unwrap_or(200.0).max(1.0);
                let height = h.unwrap_or(60.0).max(1.0);
                let world = ui.place_rect(width, height);
                let inv = ui.list().current_transform().inverse();
                let local = inv.transform_rect_aabb(world);
                let list = ui.list();
                // `draw` returns the content rect; `UiPanel` is a bare frame the
                // script fills itself via the cursor, so it has no use for it.
                Panel::new().draw(local, list, &style);
                ui_of(ctx).advance_cursor(height);
            });
            Ok(())
        })?,
    )?;

    // ---- Beyond-Teardown: interactive widgets ----

    // UiTabs(labels, active, [w], [h]) -> {clicked, rect{x,y,w,h}}
    // `labels` is an array-table of strings. `active` is the 1-based index of
    // the active tab (matching the 1-based `clicked` return). Returns which tab
    // was clicked (nil if none) and the tab bar rect. Advances cursor by tab
    // height.
    g.set(
        "UiTabs",
        lua.create_function(
            |lua, (labels, active, w, h): (LuaTable, usize, Option<f32>, Option<f32>)| {
                with_ctx(Ok(LuaValue::Nil), |ctx| {
                    let theme = theme_of(lua);
                    let ui = unsafe { &mut *ctx.ui };
                    let width = w.unwrap_or(300.0).max(1.0);
                    let height = h.unwrap_or(theme.dock_tab_height).max(1.0);
                    // Collect label strings
                    let mut label_vec: Vec<String> = Vec::new();
                    for entry in labels.sequence_values::<String>() {
                        label_vec.push(entry.unwrap_or_default());
                    }
                    let label_refs: Vec<&str> = label_vec.iter().map(|s| s.as_str()).collect();
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, input) = localize(inv, world, &ctx.input);
                    let input = pointer::input_in(ctx, rect, input);
                    let list = ui_of(ctx).list();
                    let style = StyleResolver::new(&theme);
                    // Lua passes a 1-based active index (symmetric with the
                    // 1-based `clicked` return); the widget wants 0-based.
                    let active0 = active.saturating_sub(1);
                    let out =
                        Tabs::new(&label_refs).draw(rect, active0, list, &style, &input, None);
                    ui_of(ctx).advance_cursor(height);
                    let t = lua.create_table()?;
                    t.set("clicked", out.clicked.map(|c| c as i64 + 1))?; // 1-based for Lua
                    let rt = lua.create_table()?;
                    rt.set("x", out.rect.x)?;
                    rt.set("y", out.rect.y)?;
                    rt.set("w", out.rect.width)?;
                    rt.set("h", out.rect.height)?;
                    t.set("rect", rt)?;
                    Ok(LuaValue::Table(t))
                })
            },
        )?,
    )?;

    // UiColorPicker(hsva, id, [w], [h]) -> {hsva, rgba, changed, dragging}
    // `hsva` is an array-table {h, s, v, a}. `id` is a unique integer for
    // drag arbitration. Returns the (possibly updated) color. Advances cursor
    // by height.
    g.set(
        "UiColorPicker",
        lua.create_function(
            |lua, (hsva, id, w, h): (LuaTable, i64, Option<f32>, Option<f32>)| {
                with_ctx(Ok(LuaValue::Nil), |ctx| {
                    let theme = theme_of(lua);
                    let ui = unsafe { &mut *ctx.ui };
                    let width = w.unwrap_or(200.0).max(1.0);
                    let height = h.unwrap_or(180.0).max(1.0);
                    let h_val = hsva.get::<f32>(1).unwrap_or(0.0);
                    let s_val = hsva.get::<f32>(2).unwrap_or(1.0);
                    let v_val = hsva.get::<f32>(3).unwrap_or(1.0);
                    let a_val = hsva.get::<f32>(4).unwrap_or(1.0);
                    let color = Hsva {
                        h: h_val.clamp(0.0, 360.0),
                        s: s_val.clamp(0.0, 1.0),
                        v: v_val.clamp(0.0, 1.0),
                        a: a_val.clamp(0.0, 1.0),
                    };
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, input) = localize(inv, world, &ctx.input);
                    let drag = unsafe { &mut *ctx.drag_capture };
                    let out = pointer::draw_widget(ctx, &theme, &input, |cx| {
                        ColorPicker::new().with_alpha(true).draw(
                            color,
                            id as DragId,
                            drag,
                            rect,
                            cx,
                        )
                    });
                    ui_of(ctx).advance_cursor(height);
                    let t = lua.create_table()?;
                    let hsva_t = lua.create_table()?;
                    hsva_t.set(1, out.hsva.h)?;
                    hsva_t.set(2, out.hsva.s)?;
                    hsva_t.set(3, out.hsva.v)?;
                    hsva_t.set(4, out.hsva.a)?;
                    t.set("hsva", hsva_t)?;
                    let rgba_t = lua.create_table()?;
                    rgba_t.set(1, out.rgba[0])?;
                    rgba_t.set(2, out.rgba[1])?;
                    rgba_t.set(3, out.rgba[2])?;
                    rgba_t.set(4, out.rgba[3])?;
                    t.set("rgba", rgba_t)?;
                    t.set("changed", out.changed)?;
                    t.set("dragging", out.dragging)?;
                    Ok(LuaValue::Table(t))
                })
            },
        )?,
    )?;

    // UiDragHandle(id, [w], [h], [label]) -> {dragging, started, released, delta_x, delta_y}
    // A draggable grab-zone. `id` is a unique integer for drag arbitration.
    // Advances cursor by height.
    g.set(
        "UiDragHandle",
        lua.create_function(
            |lua, (id, w, h, label): (i64, Option<f32>, Option<f32>, Option<String>)| {
                with_ctx(Ok(LuaValue::Nil), |ctx| {
                    let theme = theme_of(lua);
                    let ui = unsafe { &mut *ctx.ui };
                    let width = w.unwrap_or(200.0).max(1.0);
                    let height = h.unwrap_or(24.0).max(1.0);
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, input) = localize(inv, world, &ctx.input);
                    let drag = unsafe { &mut *ctx.drag_capture };
                    let mut handle = DragHandle::new();
                    if let Some(lbl) = &label {
                        handle = handle.with_label(lbl);
                    }
                    let out = pointer::draw_widget(ctx, &theme, &input, |cx| {
                        handle.draw(id as DragId, drag, rect, cx)
                    });
                    ui_of(ctx).advance_cursor(height);
                    let t = lua.create_table()?;
                    t.set("dragging", out.dragging)?;
                    t.set("started", out.started)?;
                    t.set("released", out.released)?;
                    t.set("delta_x", out.delta[0])?;
                    t.set("delta_y", out.delta[1])?;
                    Ok(LuaValue::Table(t))
                })
            },
        )?,
    )?;

    // UiRadioGroup(options, selected, [w], [h], [focus_id]) -> new_selected or nil
    // `options` is an array-table of strings. `selected` is the 0-based index
    // of the currently-selected option. Returns the new index if it changed
    // this frame, or nil. Advances cursor by total group height.
    g.set(
        "UiRadioGroup",
        lua.create_function(
            |lua,
             (options, selected, w, h, focus_id): (
                LuaTable,
                usize,
                Option<f32>,
                Option<f32>,
                Option<i64>,
            )| {
                with_ctx(Ok(None), |ctx| {
                    let theme = theme_of(lua);
                    let ui = unsafe { &mut *ctx.ui };
                    let width = w.unwrap_or(200.0).max(1.0);
                    let style = StyleResolver::new(&theme);
                    let font_size = style.scalar(StyleKey::FontSize);
                    let spacing = style.scalar(StyleKey::Spacing);
                    // Collect option strings
                    let mut opt_vec: Vec<String> = Vec::new();
                    for entry in options.sequence_values::<String>() {
                        opt_vec.push(entry.unwrap_or_default());
                    }
                    let option_count = opt_vec.len();
                    let opt_refs: Vec<&str> = opt_vec.iter().map(|s| s.as_str()).collect();
                    let row_h = font_size + 8.0;
                    let total_h =
                        option_count as f32 * row_h + (option_count.max(1) - 1) as f32 * spacing;
                    let height = h.unwrap_or(total_h).max(1.0);
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, input) = localize(inv, world, &ctx.input);
                    let mut rg = RadioGroup::new(&opt_refs);
                    if let Some(fid) = focus_id {
                        rg = rg.focusable(fid as FocusId);
                    }
                    let new_sel =
                        pointer::draw_widget(ctx, &theme, &input, |cx| rg.draw(selected, rect, cx));
                    ui_of(ctx).advance_cursor(height);
                    Ok(new_sel)
                })
            },
        )?,
    )?;

    // UiHitZone([w], [h]) -> {hovered, pressed, clicked, released, right_clicked,
    //   middle_clicked, double_clicked, held, scroll_delta, local_x, local_y}
    // A zero-draw sensor region. Advances cursor by height.
    g.set(
        "UiHitZone",
        lua.create_function(|lua, (w, h): (Option<f32>, Option<f32>)| {
            with_ctx(Ok(LuaValue::Nil), |ctx| {
                let ui = unsafe { &mut *ctx.ui };
                let width = w.unwrap_or(100.0).max(1.0);
                let height = h.unwrap_or(100.0).max(1.0);
                let world = ui.place_rect(width, height);
                let inv = ui.list().current_transform().inverse();
                let (local, input) = localize(inv, world, &ctx.input);
                let input = pointer::input_in(ctx, local, input);
                let out = HitZone::new().test(local, &input);
                ui_of(ctx).advance_cursor(height);
                let t = lua.create_table()?;
                t.set("hovered", out.hovered)?;
                t.set("pressed", out.pressed)?;
                t.set("clicked", out.clicked)?;
                t.set("released", out.released)?;
                t.set("right_clicked", out.right_clicked)?;
                t.set("middle_clicked", out.middle_clicked)?;
                t.set("double_clicked", out.double_clicked)?;
                t.set("held", out.held)?;
                t.set("scroll_delta", out.scroll_delta)?;
                if let Some(pos) = out.local_pos {
                    t.set("local_x", pos[0])?;
                    t.set("local_y", pos[1])?;
                }
                Ok(LuaValue::Table(t))
            })
        })?,
    )?;

    // ---- Beyond-Teardown: tooltip and toast ----

    // UiTooltip(text, [title]) — register a tooltip at the current cursor
    // position. The tooltip appears when the cursor hovers over the registered
    // rect for the configured delay. Call each frame to keep the region active.
    g.set(
        "UiTooltip",
        lua.create_function(|_, (text, title): (String, Option<String>)| {
            with_ctx((), |ctx| {
                let ui = unsafe { &mut *ctx.ui };
                // Register a tooltip region at the current cursor position.
                // We use a small rect at the cursor to serve as the hover zone.
                let world = ui.place_rect(1.0, 1.0);
                let inv = ui.list().current_transform().inverse();
                let local = inv.transform_rect_aabb(world);
                // The tooltip layer needs a Region that covers the widget
                // area. We use the last placed rect as the hover zone.
                // Actually, we need to know the widget size. For simplicity,
                // we use the current cursor position and a default size.
                let content = if let Some(t) = title {
                    TooltipContent::text_with_title(t, text)
                } else {
                    TooltipContent::text(text)
                };
                // SAFETY: pointer valid during draw()
                unsafe { (*ctx.tooltip_layer).register(local, content) };
            });
            Ok(())
        })?,
    )?;

    // UiToast(severity, message, [title], [ttl]) — push a toast notification.
    // severity: 0=info, 1=success, 2=warning, 3=error. ttl defaults to 4.0s.
    g.set(
        "UiToast",
        lua.create_function(
            |_, (severity, message, title, ttl): (i64, String, Option<String>, Option<f32>)| {
                with_ctx((), |ctx| {
                    let sev = match severity {
                        1 => Severity::Success,
                        2 => Severity::Warning,
                        3 => Severity::Error,
                        _ => Severity::Info,
                    };
                    let mut toast = Toast::new(sev, message);
                    if let Some(t) = title {
                        toast = toast.with_title(t);
                    }
                    if let Some(ttl_val) = ttl {
                        toast = toast.with_ttl(ttl_val);
                    }
                    // SAFETY: pointer valid during draw()
                    unsafe { (*ctx.toast_stack).push(toast) };
                });
                Ok(())
            },
        )?,
    )?;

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
