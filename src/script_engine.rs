use macroquad::file::load_string;
use mlua::prelude::{LuaError, LuaResult};
use mlua::Lua;

pub struct ScriptEngine {
    lua: Lua,
    folder: String,
}

impl ScriptEngine {
    pub fn new(folder: String) -> LuaResult<Self> {
        Ok(Self {
            lua: Lua::new(),
            folder,
        })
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
}
