use macroquad::file::load_string;
use mlua::prelude::{LuaError, LuaResult};
use mlua::{Lua, Thread};

pub struct ScriptEngine {
    lua: Lua,
    folder: String,
}

impl ScriptEngine {
    pub fn new(folder: String) -> LuaResult<Self> {
        let lua = Lua::new();
        let engine_say = lua.create_function(|_, dialog: String| {
            println!("{}", dialog);
            Ok(())
        })?;
        lua.globals().set("engine_say", engine_say)?;

        Ok(Self { lua, folder })
    }

    async fn get_script_content(&self, script: &str) -> LuaResult<String> {
        let script_path = format!("{}{}", self.folder, script);

        let content = load_string(&script_path).await.map_err(|err| {
            LuaError::RuntimeError(format!(
                "Impossible de lire le script '{}' : {:?}",
                script_path, err
            ))
        })?;

        Ok(content)
    }

    pub async fn run_script(&self, script: &str) -> mlua::Result<()> {
        let content = self.get_script_content(script).await?;
        self.lua.load(&content).exec()
    }

    pub async fn start_script(&self, script: &str) -> LuaResult<Thread> {
        let content = self.get_script_content(script).await?;
        let function = self.lua.load(&content).into_function()?;
        self.lua.create_thread(function)
    }
}
