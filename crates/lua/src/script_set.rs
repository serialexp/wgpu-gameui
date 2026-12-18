//! Multi-module Lua script sets: a manifest naming modules in load order, or a
//! single `.lua` file standing alone as a one-module set.
//!
//! A manifest (`manifest.txt`) lists one module name per line (`#` starts a
//! comment). Module `name` is looked up as `<name>.lua` beside the manifest
//! first, then in each configured fallback search directory in order (so games
//! can share common shell modules from a shared directory while overriding or
//! adding game-specific modules locally). Every module runs in the same VM, in
//! manifest order, as a chunk named after its file. A module returns a table of
//! exports (or nothing), and a later module reaches it with `use("name")`.
//!
//! Hot reload watches the manifest and every resolved module file and rebuilds
//! the **whole** set when any of them changes, so a change to one module never
//! runs against a stale copy of another.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use mlua::prelude::*;

/// One module of a set, read from disk.
#[derive(Debug, Clone)]
pub struct ModuleSource {
    /// The name `use(name)` looks it up by (the file stem).
    pub name: String,
    /// Path the module was read from (used as the Lua chunk name in errors).
    pub path: PathBuf,
    /// Full Lua source text.
    pub src: String,
}

/// A set read from disk: its modules in load order, plus every file whose
/// change should rebuild it (the manifest, when there is one, and each module).
#[derive(Debug)]
pub struct LoadedSet {
    pub modules: Vec<ModuleSource>,
    pub watched: Vec<(PathBuf, Option<SystemTime>)>,
}

/// Whether any watched file's mtime differs from the one recorded when its set
/// was read (a deleted or newly unreadable file counts as a change).
pub fn changed_on_disk(watched: &[(PathBuf, Option<SystemTime>)]) -> bool {
    watched.iter().any(|(p, m)| mtime_of(p) != *m)
}

/// Parse a manifest's text into its module names, in order.
pub fn parse_manifest(text: &str) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let valid = line
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !valid {
            return Err(format!(
                "manifest line {}: '{line}' is not a module name (letters, digits, '_' and '-')",
                i + 1
            ));
        }
        if names.iter().any(|n| n == line) {
            return Err(format!(
                "manifest line {}: module '{line}' listed twice",
                i + 1
            ));
        }
        names.push(line.to_string());
    }
    if names.is_empty() {
        return Err("manifest lists no modules".into());
    }
    Ok(names)
}

/// Read the set `entry` names: a manifest (`*.txt`) or a lone `.lua` file.
pub fn read_set(entry: &Path) -> Result<LoadedSet, String> {
    read_set_with_search_dirs(entry, &[])
}

/// Read the set `entry` names, resolving each manifest module in `entry`'s
/// directory first and then in `search_dirs` in order.
pub fn read_set_with_search_dirs(
    entry: &Path,
    search_dirs: &[PathBuf],
) -> Result<LoadedSet, String> {
    let read = |p: &Path| {
        // Stat before reading, so an edit that lands between the two is seen
        // as a change on the next poll rather than lost.
        let mtime = mtime_of(p);
        std::fs::read_to_string(p)
            .map(|s| (s, mtime))
            .map_err(|e| format!("failed to read '{}': {e}", p.display()))
    };
    let is_lua = entry.extension().is_some_and(|e| e == "lua");
    if is_lua {
        let (src, mtime) = read(entry)?;
        let name = entry
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "main".into());
        return Ok(LoadedSet {
            modules: vec![ModuleSource {
                name,
                path: entry.to_path_buf(),
                src,
            }],
            watched: vec![(entry.to_path_buf(), mtime)],
        });
    }
    let (text, manifest_mtime) = read(entry)?;
    let names = parse_manifest(&text).map_err(|e| format!("{}: {e}", entry.display()))?;
    let dir = entry.parent().unwrap_or(Path::new(""));
    let mut modules = Vec::with_capacity(names.len());
    let mut watched = Vec::with_capacity(names.len() + 1);
    watched.push((entry.to_path_buf(), manifest_mtime));
    for name in names {
        let filename = format!("{name}.lua");
        let local = dir.join(&filename);
        let path = if local.exists() {
            local
        } else {
            search_dirs
                .iter()
                .map(|d| d.join(&filename))
                .find(|p| p.exists())
                .unwrap_or(local)
        };
        let (src, mtime) = read(&path)?;
        watched.push((path.clone(), mtime));
        modules.push(ModuleSource { name, path, src });
    }
    Ok(LoadedSet { modules, watched })
}

/// Registry key of the table holding each loaded module's exports.
const MODULES_KEY: &str = "wgpu_gameui_lua.modules";

/// Install `use(name)` into `lua`: it returns the exports of an already-loaded
/// module and raises for one that is not loaded (yet).
pub fn register_use(lua: &Lua) -> LuaResult<()> {
    lua.set_named_registry_value(MODULES_KEY, lua.create_table()?)?;
    let use_fn = lua.create_function(|lua, name: String| {
        let modules: LuaTable = lua.named_registry_value(MODULES_KEY)?;
        match modules.get::<LuaValue>(name.as_str())? {
            LuaValue::Table(t) => Ok(t),
            _ => Err(LuaError::RuntimeError(format!(
                "use('{name}'): no such module loaded; it must be listed in the manifest \
                 before the module that uses it"
            ))),
        }
    })?;
    lua.globals().set("use", use_fn)
}

/// Run every module of `modules` in order in `lua` (which must have had
/// [`register_use`]), recording each one's exports for later `use` calls.
pub fn exec_modules(lua: &Lua, modules: &[ModuleSource]) -> LuaResult<()> {
    let registry: LuaTable = lua.named_registry_value(MODULES_KEY)?;
    for m in modules {
        let chunk_name = format!("@{}", m.path.display());
        let ret: LuaValue = lua.load(m.src.as_str()).set_name(chunk_name).call(())?;
        let exports = match ret {
            LuaValue::Table(t) => t,
            LuaValue::Nil => lua.create_table()?,
            other => {
                return Err(LuaError::RuntimeError(format!(
                    "module '{}' ({}) must return a table of exports or nothing, \
                     returned a {}",
                    m.name,
                    m.path.display(),
                    other.type_name()
                )));
            }
        };
        registry.set(m.name.as_str(), exports)?;
    }
    Ok(())
}

/// Best-effort mtime of `path`; `None` if it can't be stat'd.
pub fn mtime_of(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_skips_comments_and_blanks() {
        let names = parse_manifest("# header\ncommon\n\n  tools  # the toolbar\nmain\n").unwrap();
        assert_eq!(names, ["common", "tools", "main"]);
    }

    #[test]
    fn manifest_rejects_duplicates_paths_and_emptiness() {
        assert!(parse_manifest("a\nb\na\n").unwrap_err().contains("twice"));
        assert!(
            parse_manifest("../evil\n")
                .unwrap_err()
                .contains("not a module name")
        );
        assert!(parse_manifest("sub/mod\n").is_err());
        assert!(
            parse_manifest("# nothing\n\n")
                .unwrap_err()
                .contains("no modules")
        );
    }

    fn vm() -> Lua {
        let lua = Lua::new();
        register_use(&lua).unwrap();
        lua
    }

    fn module(name: &str, src: &str) -> ModuleSource {
        ModuleSource {
            name: name.into(),
            path: PathBuf::from(format!("ui/hud/{name}.lua")),
            src: src.into(),
        }
    }

    #[test]
    fn later_modules_use_earlier_exports() {
        let lua = vm();
        exec_modules(
            &lua,
            &[
                module(
                    "common",
                    "local M = {}\nfunction M.twice(x) return 2 * x end\nreturn M",
                ),
                module(
                    "main",
                    "local common = use('common')\nRESULT = common.twice(21)",
                ),
            ],
        )
        .unwrap();
        assert_eq!(lua.globals().get::<i64>("RESULT").unwrap(), 42);
    }

    #[test]
    fn using_a_later_or_unknown_module_is_an_error() {
        let lua = vm();
        let err = exec_modules(
            &lua,
            &[
                module("main", "local late = use('late')"),
                module("late", "return {}"),
            ],
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("use('late')"), "{err}");
    }

    #[test]
    fn errors_name_the_module_file() {
        let lua = vm();
        let err = exec_modules(&lua, &[module("pause", "\n\nerror('boom')")])
            .unwrap_err()
            .to_string();
        assert!(err.contains("ui/hud/pause.lua:3"), "{err}");
    }

    #[test]
    fn a_module_returning_a_non_table_is_rejected() {
        let lua = vm();
        let err = exec_modules(&lua, &[module("odd", "return 7")])
            .unwrap_err()
            .to_string();
        assert!(err.contains("must return a table"), "{err}");
    }
}
