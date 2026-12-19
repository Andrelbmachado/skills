# Instala o harness no AndrePC. Idempotente: rodar de novo só atualiza.
# Uso: powershell -ExecutionPolicy Bypass -File install.ps1 [-Root C:\harness]
param([string]$Root = "$env:USERPROFILE\harness")
$ErrorActionPreference = "Stop"
$src = Split-Path -Parent $MyInvocation.MyCommand.Path
New-Item -ItemType Directory -Force "$Root\bin", "$Root\instrucoes" | Out-Null
Copy-Item "$src\harnessd.exe" "$Root\bin\harnessd.exe" -Force
$exe = "$Root\bin\harnessd.exe"

if (-not (Test-Path "$Root\.git")) { git init -q $Root }
if (-not (Test-Path "$Root\.gitignore")) { "heartbeat.json`n*.tmp`nbin/`nPARAR" | Set-Content "$Root\.gitignore" -Encoding utf8 }

if (-not (Test-Path "$Root\harness.json")) {
  $claude = (Get-Command claude -ErrorAction SilentlyContinue).Source
  if (-not $claude) { $claude = "claude" }
  $cfg = Get-Content "$src\harness.example.json" -Raw | ConvertFrom-Json
  $cfg.claude = $claude
  $cfg | ConvertTo-Json -Depth 6 | Set-Content "$Root\harness.json" -Encoding utf8
  Write-Host "Criado $Root\harness.json: confira as pastas dos projetos."
}
if (-not (Test-Path "$Root\tasks.json")) { '{"tasks":[]}' | Set-Content "$Root\tasks.json" -Encoding utf8 }

# índice das skills (nome + descrição) para o roteador escolher só as poucas da tarefa
& $exe index-skills $Root "$env:USERPROFILE\.claude\skills" "$env:USERPROFILE\.claude\plugins"

# skill "harness" para iniciar/retomar pelo Claude Code
New-Item -ItemType Directory -Force "$env:USERPROFILE\.claude\skills\harness" | Out-Null
Copy-Item "$src\skill-harness\SKILL.md" "$env:USERPROFILE\.claude\skills\harness\SKILL.md" -Force

# Agendador: ao ligar o PC (sem precisar fazer login, S4U) e a cada 5 minutos.
# Cada chamada de `run` derruba um supervisor travado e sai na hora se já houver um vivo.
$action = New-ScheduledTaskAction -Execute $exe -Argument "run `"$Root`"" -WorkingDirectory $Root
$boot = New-ScheduledTaskTrigger -AtStartup
$every = New-ScheduledTaskTrigger -Once -At (Get-Date).AddMinutes(1) -RepetitionInterval (New-TimeSpan -Minutes 5)
$set = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable `
        -ExecutionTimeLimit ([TimeSpan]::Zero) -MultipleInstances Parallel -RestartCount 999 -RestartInterval (New-TimeSpan -Minutes 1)
$who = New-ScheduledTaskPrincipal -UserId "$env:USERDOMAIN\$env:USERNAME" -LogonType S4U -RunLevel Limited
Register-ScheduledTask -TaskName "Harness" -Action $action -Trigger $boot, $every -Settings $set -Principal $who -Force | Out-Null
Write-Host "Harness instalado em $Root. Estado: $exe status `"$Root`""
