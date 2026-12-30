//! Teardown's navigation groups.

use super::*;

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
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
    Ok(())
}
