//! 输出 shell 集成代码：进入有 once.toml 的目录时自动切换 PATH。

use anyhow::Result;

pub fn run(shell: &str) -> Result<()> {
    let code = match shell.to_lowercase().as_str() {
        "bash" => BASH,
        "fish" => FISH,
        _ => ZSH,
    };
    print!("{code}");
    Ok(())
}

const ZSH: &str = r#"# once 集成：进入有 once.toml 的目录自动切换 PATH
typeset -g _ONCE_BASE_PATH="$PATH"

_once_chpwd() {
  local dirs
  dirs="$(once env --paths 2>/dev/null)"
  if [[ -n "$dirs" ]]; then
    export PATH="$dirs:$_ONCE_BASE_PATH"
  else
    export PATH="$_ONCE_BASE_PATH"
  fi
}

autoload -Uz add-zsh-hook
add-zsh-hook chpwd _once_chpwd
_once_chpwd
"#;

const BASH: &str = r#"# once 集成：进入有 once.toml 的目录自动切换 PATH
_ONCE_BASE_PATH="$PATH"

_once_chpwd() {
  local dirs
  dirs="$(once env --paths 2>/dev/null)"
  if [[ -n "$dirs" ]]; then
    export PATH="$dirs:$_ONCE_BASE_PATH"
  else
    export PATH="$_ONCE_BASE_PATH"
  fi
}

PROMPT_COMMAND="_once_chpwd${PROMPT_COMMAND:+;$PROMPT_COMMAND}"
_once_chpwd
"#;

const FISH: &str = r#"# once 集成：进入有 once.toml 的目录自动切换 PATH
set -g _ONCE_BASE_PATH $PATH

function _once_chpwd --on-variable PWD
  set -l dirs (once env --paths 2>/dev/null | string split :)
  if test (count $dirs) -gt 0
    set -gx PATH $dirs $_ONCE_BASE_PATH
  else
    set -gx PATH $_ONCE_BASE_PATH
  end
end

_once_chpwd
"#;
