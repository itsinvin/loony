# Starts your own copy of the title on this fork, with the settings Loony is
# tuned for: the 1080p class output, 60 fps pacing in place of the title's own 30,
# and the capture marks on so a PIX or Nsight capture names this layer's work.
#
#   .\scripts\play-loony.ps1 -Exe 'D:\Games\GTA VI'
#   .\scripts\play-loony.ps1 -Exe ... -Marks off     no marker events
#   .\scripts\play-loony.ps1 -Exe ... -FrameRate 30  the title's own interval
#   .\scripts\play-loony.ps1 -Exe ... -SeriesS       Series S profile (lightest)
#
# Everything else is foxhound's own launcher behaviour: it translates the title's
# shaders and compiles the pipelines earlier runs asked for before the title
# starts, then plays. Each run writes a log to %LOCALAPPDATA%\victory\logs, with
# the frame-time line in it. Run from a normal window, not as administrator.
param(
    [Parameter(Mandatory)][string]$Exe,
    [ValidateSet('release', 'diag')][string]$Build = 'release',
    # 1080: 1920x1080 output; 1080to1440: the scene at 1920x1080 upscaled by the
    # title to 2560x1440 (foxhound's tested setting); 1440, 3440, 4k: Series X.
    [ValidateSet('1080', '1080to1440', '1440', '3440', '4k')][string]$Res = '1080',
    # DLSS Super Resolution in place of the title's upscaling. Off by default:
    # the goal is native 1080p, and an upscaler must never be a prerequisite.
    [ValidateSet('off', 'dlaa', 'quality')][string]$Dlss = 'off',
    # Pacing in place of the title's own interval. 16.667 ms is 60 a second.
    [double]$FrameRate = 16.667,
    # D3D12 marker events, for PIX and NVIDIA Nsight Graphics (crate::marks).
    [ValidateSet('on', 'off')][string]$Marks = 'on'
)

$exe = Resolve-Path $Exe -ErrorAction SilentlyContinue
if (-not $exe) { throw "cannot find $Exe" }
$exe = $exe.Path

# The layer, built here.
$layer = Join-Path $PSScriptRoot '..\target\release\victory.exe'
if (-not (Test-Path $layer)) {
    throw "no layer built yet: cargo build --release --locked -p victory"
}

$env:VICTORY_FRAME_INTERVAL_MS = "$FrameRate"
if ($Marks -eq 'on') { $env:VICTORY_MARKS = '1' } else { Remove-Item Env:VICTORY_MARKS -ErrorAction SilentlyContinue }

Write-Host "loony: $Res output at $FrameRate ms pacing, marks $Marks"
Write-Host "loony: frame times appear in the log once a second; press escape to stop"

& $layer run $exe