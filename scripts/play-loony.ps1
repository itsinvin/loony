# Starts your own copy of the title on this fork, with the settings Loony is
# tuned for: a native 1920x1080 output with nothing upscaled, 60 fps pacing in
# place of the title's own 30, and the capture marks on so a PIX or Nsight
# capture names this layer's work.
#
#   .\scripts\play-loony.ps1 -Exe 'D:\Games\GTA VI'
#   .\scripts\play-loony.ps1 -Exe ... -Marks off     no marker events
#   .\scripts\play-loony.ps1 -Exe ... -FrameRate 30  the title's own interval
#   .\scripts\play-loony.ps1 -Exe ... -Native off    the stock 4K output instead
#   .\scripts\play-loony.ps1 -Exe ... -NoExecute     prepare and bind, do not start
#
# The 1080p profile is this fork's own (`native_1440p`, VICTORY_NATIVE_1080P=1):
# the image's SDR mode, scanout reservation, temporal scene scale and the
# Settings viewport load are patched, so the title makes a 1920x1080 output and
# its temporal pass has nothing to scale. Every patched field is checked against
# the retail build's stock bytes first, and the fork's tests run the patch
# against the real executable (see apps/victory/src/native_1440p.rs).
#
# The prepare steps, the log and the console profile are the base's own
# (`scripts\play-foxhound.ps1`); this one only chooses the switches Loony is
# tuned for. Each run writes a log to %LOCALAPPDATA%\victory\logs with the
# frame-time line in it. Run from a normal window, not as administrator.
param(
    [Parameter(Mandatory)][string]$Exe,
    [ValidateSet('release', 'diag')][string]$Build = 'release',
    # The native output this fork is tuned for. Off leaves the title's own 4K.
    [ValidateSet('on', 'off')][string]$Native = 'on',
    # DLSS Super Resolution in place of the title's upscaling. Off by default:
    # the goal is native 1080p, and an upscaler must never be a prerequisite.
    [ValidateSet('off', 'dlaa', 'quality')][string]$Dlss = 'off',
    # Pacing in place of the title's own interval. 16.667 ms is 60 a second.
    [double]$FrameRate = 16.667,
    # D3D12 marker events, for PIX and NVIDIA Nsight Graphics (crate::markers).
    [ValidateSet('on', 'off')][string]$Marks = 'on',
    # Prepare and bind, then stop: the frame loop never starts. What the
    # measurement side needs on a machine with no capture tool installed.
    [switch]$NoExecute
)

$resolved = Resolve-Path $Exe -ErrorAction SilentlyContinue
if (-not $resolved) { throw "cannot find $Exe" }
$exe = $resolved.Path

$repo = Split-Path -Parent $PSScriptRoot
$victory = Join-Path $repo "target\$Build\victory.exe"
if (-not (Test-Path $victory)) { $victory = Join-Path $repo 'target\release\victory.exe' }
if (-not (Test-Path $victory)) {
    throw "no layer built yet: cargo build --release --locked -p victory"
}

# The switches, and the one the base launcher sets from the console profile.
$settings = [ordered]@{
    VICTORY_FRAME_INTERVAL_MS = "$FrameRate"
    VICTORY_HOST_WAVE         = '32'      # the RTX cards this fork tunes for
}
if ($Marks -eq 'on') { $settings.VICTORY_MARKS = '1' }
# A native 1920x1080 output: the scene is the whole output, so nothing is scaled.
# The runner takes the display mode and output size from the profile.
if ($Native -eq 'on') {
    $settings.VICTORY_NATIVE_1080P = '1'
} else {
    $settings.VICTORY_DLSS_MODE = $Dlss
}
foreach ($pair in $settings.GetEnumerator()) { Set-Item -Path "Env:$($pair.Key)" -Value $pair.Value }

Push-Location $repo
try {
    # Shaders: once per build and per set of switches. Some switches change a
    # translation, and what is already translated is found again.
    Write-Host "Translating the title's shaders (a few minutes on a first install; it uses the processor, not the card)..."
    & $victory shaders (Split-Path -Parent $exe) 2>&1 |
        ForEach-Object { $l = "$_"; if ($l -match '^\d+ shaders in the cache') { Write-Host "  $l" } elseif ($l -notmatch '^\d{4}-\d\d-\d\dT') { $l } } |
        Select-Object -Last 3
    Write-Host "Compiling the pipelines earlier runs asked for..."
    & $victory warm 2>&1 |
        ForEach-Object { $l = "$_"; if ($l -match '^\d+ of \d+') { Write-Host "  $l" } elseif ($l -notmatch '^\d{4}-\d\d-\d\dT') { $l } } |
        Select-Object -Last 2
} finally {
    Pop-Location
    Remove-Item Env:VICTORY_HOST_WAVE -ErrorAction SilentlyContinue
}
if ($NoExecute) {
    Write-Host "loony: prepared and stopping before the title starts (-NoExecute)"
    return
}

$shown = if ($Native -eq 'on') { '1080p native' } else { "the title's own 4K ($Dlss)" }
Write-Host "loony: $shown output at $FrameRate ms pacing, marks $Marks"

$logs = Join-Path $env:LOCALAPPDATA 'victory\logs'
$log = Join-Path $logs ('loony-{0:yyyyMMdd-HHmmss}.log' -f (Get-Date))
$writer = [IO.StreamWriter]::new($log, $false, [Text.UTF8Encoding]::new($false))
$writer.AutoFlush = $true
$writer.WriteLine("# loony, $shown, $FrameRate ms pacing: " + (($settings.GetEnumerator() | Sort-Object Name | ForEach-Object { "$($_.Name)=$($_.Value)" }) -join ' '))
Write-Host "Log: $log"
try {
    Push-Location $repo   # victory.toml is read from here
    try { & $victory run $exe --console series-x --execute 2>&1 | ForEach-Object { $line = "$_"; $writer.WriteLine($line); $line } }
    finally { Pop-Location }
} finally {
    $writer.Dispose()
}