mod server;

use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result, Worktree};

const LANGUAGE_SERVER_ID: &str = "yulang";

struct YulangExtension;

impl zed::Extension for YulangExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        Ok(
            LspSettings::for_worktree(language_server_id.as_ref(), worktree)?
                .initialization_options,
        )
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        if language_server_id.as_ref() != LANGUAGE_SERVER_ID {
            return Err(format!("unknown language server: {language_server_id}"));
        }

        let binary = LspSettings::for_worktree(LANGUAGE_SERVER_ID, worktree)?.binary;
        let command = resolve(
            binary.as_ref().and_then(|b| b.path.as_deref()),
            |name| worktree.which(name),
            || server::installed_or_download(language_server_id),
        )?;

        Ok(zed::Command {
            command,
            args: binary
                .as_ref()
                .and_then(|b| b.arguments.clone())
                .unwrap_or_default(),
            env: binary
                .and_then(|b| b.env)
                .unwrap_or_default()
                .into_iter()
                .collect(),
        })
    }
}

// Respect a configured command even if it is absent or points to a wrapper.
// An invalid explicit setting must not silently trigger a network request.
fn resolve(
    configured: Option<&str>,
    mut which: impl FnMut(&str) -> Option<String>,
    install: impl FnOnce() -> Result<String>,
) -> Result<String> {
    if let Some(path) = configured {
        return Ok(which(path).unwrap_or_else(|| path.to_owned()));
    }
    match which("yuami-lsp").or_else(|| which("yulang-lsp")) {
        Some(command) => Ok(command),
        None => install(),
    }
}

zed::register_extension!(YulangExtension);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_install_when_no_command_is_available() {
        assert_eq!(
            resolve(Some("/my/wrapper"), |_| None, || panic!()).unwrap(),
            "/my/wrapper"
        );
        assert_eq!(
            resolve(Some("custom"), |p| Some(format!("/bin/{p}")), || panic!()).unwrap(),
            "/bin/custom"
        );
        assert_eq!(
            resolve(None, |p| Some(format!("/bin/{p}")), || panic!()).unwrap(),
            "/bin/yuami-lsp"
        );
        assert_eq!(
            resolve(
                None,
                |p| (p == "yulang-lsp").then(|| format!("/bin/{p}")),
                || panic!()
            )
            .unwrap(),
            "/bin/yulang-lsp"
        );
        assert_eq!(
            resolve(None, |_| None, || Ok("local".into())).unwrap(),
            "local"
        );
    }
}
