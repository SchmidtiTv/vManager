use std::path::Path;

use super::{EXE_MARKER, HEADER, LAUNCHER_HEADER, SHIM_EXTENSION};
use crate::link;

/// Render `<command>.cmd`, handing the call to the `.ps1` beside it; Bypass applies to that script only.
pub(super) fn render_launcher(command: &str) -> String {
    format!(
        "{LAUNCHER_HEADER}\r\n@echo off\r\npowershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File \"%~dp0{command}.{SHIM_EXTENSION}\" %*\r\nexit /b %ERRORLEVEL%\r\n"
    )
}

pub(super) fn parse_exe_marker(content: &str) -> Option<String> {
    content
        .lines()
        .find_map(|line| line.strip_prefix(EXE_MARKER))
        .map(|value| value.trim_end().to_string())
}

/// Interpreter [`render_script`] uses for `.sh`/`.zsh` targets, which must be on `PATH`; PowerShell launches the rest.
fn interpreter_for(relative: &str) -> Option<&'static str> {
    let extension = Path::new(relative)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default();

    if extension.eq_ignore_ascii_case("sh") {
        Some("bash")
    } else if extension.eq_ignore_ascii_case("zsh") {
        Some("zsh")
    } else {
        None
    }
}

/// Render `<command>.ps1`: resolve the target, run the hook first if configured, then forward `$args` and the exit code.
pub(super) fn render_script(relative_exe: &str, hook: Option<&Path>) -> String {
    let mut script = String::new();
    script.push_str(HEADER);
    script.push('\n');
    script.push_str(EXE_MARKER);
    script.push_str(relative_exe);
    script.push('\n');
    script.push_str("$ErrorActionPreference = 'Stop'\n");
    script.push_str("$Root = Split-Path -Parent $PSScriptRoot\n");
    script.push_str(&format!(
        "$Exe = Join-Path $Root '{}\\{}'\n",
        link::LINK_NAME,
        escape_single_quotes(relative_exe)
    ));
    script.push_str(&render_pin_lookup(relative_exe));

    if let Some(hook) = hook {
        script.push_str(&format!(
            "$Hook = '{}'\n",
            escape_single_quotes(&hook.display().to_string())
        ));
        script.push_str("try {\n");
        script.push_str("    & $Hook @args\n");
        script.push_str("} catch {\n");
        script.push_str("    Write-Error \"pre-hook '$Hook' failed: $_\"\n");
        script.push_str("    exit 1\n");
        script.push_str("}\n");
        script.push_str("if ($LASTEXITCODE -ne 0) {\n");
        script.push_str("    Write-Error \"pre-hook '$Hook' exited with code $LASTEXITCODE\"\n");
        script.push_str("    exit $LASTEXITCODE\n");
        script.push_str("}\n");
    }

    match interpreter_for(relative_exe) {
        Some(interpreter) => script.push_str(&format!("& {interpreter} $Exe @args\n")),
        None => script.push_str("& $Exe @args\n"),
    }
    script.push_str("exit $LASTEXITCODE\n");
    script
}

/// The part of a shim that honours `.vmanagerversions`; an unparseable or unusable pin aborts instead of running `current`.
fn render_pin_lookup(relative_exe: &str) -> String {
    format!(
        r##"$Tool = Split-Path -Leaf $Root
$Dir = $PWD.ProviderPath
:search while ($Dir) {{
    $PinFile = Join-Path $Dir '{pin_file}'
    if (Test-Path -LiteralPath $PinFile -PathType Leaf) {{
        foreach ($Line in Get-Content -LiteralPath $PinFile) {{
            if ($Line -notmatch '^\s*["'']?([^"''=\s]+)["'']?\s*=' -or $Matches[1] -cne $Tool) {{
                continue
            }}
            if ($Line -notmatch '^\s*["'']?[^"''=\s]+["'']?\s*=\s*["'']([^"'']*)["'']\s*(#.*)?$') {{
                Write-Error "cannot read the $Tool pin in ${{PinFile}}: $Line"
                exit 1
            }}
            $Pinned = $Matches[1]
            # A pin file can come from any checked-out repository: only a
            # plain folder name may select what runs, never a path out of $Root.
            if ($Pinned -eq '' -or $Pinned -eq '.' -or $Pinned -eq '..' -or $Pinned -match '[\\/:]') {{
                Write-Error "invalid pinned version '$Pinned' for $Tool in ${{PinFile}}: must be a version folder name"
                exit 1
            }}
            $Exe = Join-Path (Join-Path $Root $Pinned) '{relative}'
            if (-not (Test-Path -LiteralPath $Exe -PathType Leaf)) {{
                Write-Error "$Tool is pinned to $Pinned by $PinFile, but $Exe does not exist; run 'vmanager pin' to unpack or change it"
                exit 1
            }}
            break search
        }}
    }}
    $Dir = Split-Path -Parent $Dir
}}
"##,
        pin_file = crate::pinfile::FILE_NAME,
        relative = escape_single_quotes(relative_exe),
    )
}

fn escape_single_quotes(value: &str) -> String {
    value.replace('\'', "''")
}
