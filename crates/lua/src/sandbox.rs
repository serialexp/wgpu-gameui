//! Sandboxed Lua VM constructor for UI scripts.
//!
//! Exposes the data-oriented Lua standard libraries (`table`, `string`, `math`,
//! and `bit` on LuaJIT) while stripping filesystem, OS, package, FFI, JIT and
//! debug globals, and keeping a text-only `loadstring` that rejects binary
//! bytecode chunks.

use mlua::{ChunkMode, Lua, LuaOptions, Result as LuaResult, StdLib, Value as LuaValue};

/// Create a sandboxed Lua VM suitable for UI scripts.
pub fn new_sandboxed_lua() -> LuaResult<Lua> {
    #[cfg(any(feature = "luajit", feature = "luajit-vendored"))]
    let libraries = StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::BIT;
    #[cfg(not(any(feature = "luajit", feature = "luajit-vendored")))]
    let libraries = StdLib::TABLE | StdLib::STRING | StdLib::MATH;

    let lua = Lua::new_with(libraries, LuaOptions::default())?;
    let globals = lua.globals();
    for name in [
        "io", "os", "package", "require", "jit", "ffi", "debug", "dofile", "loadfile", "load",
    ] {
        globals.set(name, LuaValue::Nil)?;
    }
    // Keep text-only `loadstring` while blocking binary bytecode (`\x1b`).
    let safe_loadstring = lua.create_function(
        |lua,
         (code, chunkname): (mlua::String, Option<String>)|
         -> LuaResult<(LuaValue, LuaValue)> {
            let bytes = code.as_bytes();
            if bytes.first() == Some(&0x1b) {
                return Ok((
                    LuaValue::Nil,
                    LuaValue::String(lua.create_string("binary chunks are not allowed")?),
                ));
            }
            let mut chunk = lua.load(bytes.as_ref()).set_mode(ChunkMode::Text);
            if let Some(ref name) = chunkname {
                chunk = chunk.set_name(name.as_str());
            }
            match chunk.into_function() {
                Ok(func) => Ok((LuaValue::Function(func), LuaValue::Nil)),
                Err(e) => Ok((
                    LuaValue::Nil,
                    LuaValue::String(lua.create_string(e.to_string())?),
                )),
            }
        },
    )?;
    globals.set("loadstring", safe_loadstring)?;
    Ok(lua)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dangerous_globals_are_stripped() {
        let lua = new_sandboxed_lua().unwrap();
        let g = lua.globals();
        for name in [
            "io", "os", "package", "require", "jit", "ffi", "debug", "dofile", "loadfile", "load",
        ] {
            let v: LuaValue = g.get(name).unwrap();
            assert!(matches!(v, LuaValue::Nil), "{name} should be stripped");
        }
        let sum: i64 = lua
            .load("return math.floor(1.9) + #('abc')")
            .eval()
            .unwrap();
        assert_eq!(sum, 4);
    }

    #[test]
    fn loadstring_runs_text_and_rejects_bytecode() {
        let lua = new_sandboxed_lua().unwrap();
        let n: i64 = lua
            .load("return loadstring('return 7 * 6')()")
            .eval()
            .unwrap();
        assert_eq!(n, 42);
        let (f, err): (LuaValue, String) =
            lua.load("return loadstring('\\27LJ\\0')").eval().unwrap();
        assert!(matches!(f, LuaValue::Nil));
        assert!(err.contains("binary"), "{err}");
    }
}
