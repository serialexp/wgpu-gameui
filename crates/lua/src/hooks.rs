//! Optional host callbacks for text localization and UI asset path resolution.
//!
//! By default, text passes through unchanged and paths resolve directly on disk
//! (relative to the active mod root, when set). Hosts with localization tables
//! or custom asset-search trees (such as Teardown mod/data resolution) install
//! an implementation of [`UiHostHooks`] for the duration of a draw call via
//! [`enter_hooks`].

use std::borrow::Cow;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

/// Host-supplied hooks consulted by the `Ui*` bindings when present.
pub trait UiHostHooks {
    /// Translate UI text when auto-translation or compatibility mode is active.
    fn translate_text<'a>(&self, text: &'a str) -> Cow<'a, str> {
        Cow::Borrowed(text)
    }

    /// Language index returned by `UiGetLanguage()`.
    fn current_language(&self) -> i64 {
        0
    }

    /// Resolve a script-supplied image or font path against `mod_root`.
    fn resolve_path(&self, mod_root: Option<&Path>, raw: &str) -> String {
        default_resolve_path(mod_root, raw)
    }

    /// Active mod root when a call (`UiHasImage`, `UiGetImageSize`) runs outside
    /// a `UiCtx` frame or without an explicit scope root.
    fn active_mod_root(&self) -> Option<PathBuf> {
        None
    }
}

/// Default path resolution: trim, normalize separators, check `mod_root` when
/// given, otherwise return the trimmed path.
pub fn default_resolve_path(mod_root: Option<&Path>, raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || Path::new(trimmed).is_file() {
        return trimmed.to_string();
    }
    let norm = trimmed.replace('\\', "/");
    let clean = norm.trim_start_matches('/');
    if let Some(root) = mod_root {
        let local = root.join(clean);
        if local.is_file() {
            return local.to_string_lossy().into_owned();
        }
    }
    raw.to_string()
}

thread_local! {
    static HOOKS: RefCell<Option<*const dyn UiHostHooks>> = const { RefCell::new(None) };
}

/// RAII guard that clears the installed [`UiHostHooks`] on drop.
pub struct HooksGuard {
    prev: Option<*const dyn UiHostHooks>,
}

impl Drop for HooksGuard {
    fn drop(&mut self) {
        HOOKS.with(|cell| *cell.borrow_mut() = self.prev);
    }
}

/// Install `hooks` on the current thread until the returned [`HooksGuard`]
/// drops. Nested calls save and restore the outer hooks.
pub fn enter_hooks(hooks: &dyn UiHostHooks) -> HooksGuard {
    // SAFETY: erased lifetime is strictly bounded by the returned `HooksGuard`.
    let ptr: *const (dyn UiHostHooks + '_) = hooks;
    #[allow(clippy::unnecessary_cast)]
    let static_ptr: *const dyn UiHostHooks = unsafe { std::mem::transmute(ptr) };
    let prev = HOOKS.with(|cell| cell.borrow_mut().replace(static_ptr));
    HooksGuard { prev }
}

pub(crate) fn translate_text(text: &str) -> String {
    HOOKS.with(|cell| match *cell.borrow() {
        Some(ptr) => unsafe { (&*ptr).translate_text(text).into_owned() },
        None => text.to_string(),
    })
}

pub(crate) fn current_language() -> i64 {
    HOOKS.with(|cell| match *cell.borrow() {
        Some(ptr) => unsafe { (&*ptr).current_language() },
        None => 0,
    })
}

pub(crate) fn resolve_path(mod_root: Option<&Path>, raw: &str) -> String {
    HOOKS.with(|cell| match *cell.borrow() {
        Some(ptr) => unsafe { (&*ptr).resolve_path(mod_root, raw) },
        None => default_resolve_path(mod_root, raw),
    })
}

pub(crate) fn active_mod_root() -> Option<PathBuf> {
    HOOKS.with(|cell| match *cell.borrow() {
        Some(ptr) => unsafe { (&*ptr).active_mod_root() },
        None => None,
    })
}
