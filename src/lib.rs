use zed_extension_api::{
    self as zed,
    settings::{CommandSettings, LspSettings},
    LanguageServerId, Result, Worktree,
};

const LANGUAGE_SERVER_ID: &str = "yulang";
const SERVER_BINARY: &str = "yulang-lsp";

struct YulangExtension;

impl zed::Extension for YulangExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        if !is_supported_language_server(language_server_id) {
            return Err(format!("unknown language server: {language_server_id}"));
        }

        let settings = LspSettings::for_worktree(LANGUAGE_SERVER_ID, worktree).unwrap_or_default();
        let binary_settings = settings.binary.as_ref();
        let command = if let Some(path) = binary_settings.and_then(|binary| binary.path.as_deref())
        {
            resolve_configured_command(worktree, path)
        } else {
            default_language_server(worktree).ok_or_else(missing_language_server_message)?
        };

        let args = binary_settings
            .and_then(|binary| binary.arguments.clone())
            .unwrap_or_default();
        let env = command_environment(binary_settings);

        Ok(zed::Command { command, args, env })
    }
}

fn is_supported_language_server(language_server_id: &LanguageServerId) -> bool {
    language_server_id.as_ref() == LANGUAGE_SERVER_ID
}

fn resolve_configured_command(worktree: &Worktree, path: &str) -> String {
    worktree.which(path).unwrap_or_else(|| path.into())
}

fn default_language_server(worktree: &Worktree) -> Option<String> {
    worktree.which(SERVER_BINARY)
}

fn command_environment(binary_settings: Option<&CommandSettings>) -> Vec<(String, String)> {
    let mut env = Vec::new();
    if let Some(vars) = binary_settings.and_then(|settings| settings.env.as_ref()) {
        env.extend(vars.iter().map(|(key, value)| (key.clone(), value.clone())));
    }
    env
}

fn missing_language_server_message() -> String {
    format!(
        "`{SERVER_BINARY}` was not found. Install the Yulang language server or set lsp.{LANGUAGE_SERVER_ID}.binary.path."
    )
}

zed::register_extension!(YulangExtension);
