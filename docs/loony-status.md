# Loony: what works, what does not, and the order the rest comes in

Honest, and updated when the code changes.

## Built on the fork (foxhound's own work, already measured)

Stated here so this fork's own additions are not mistaken for the base's:

| Piece | State | Evidence |
|---|---|---|
| PE loader, and `d3d12_xs.dll`, `GameInput.dll`, `XCRDAPI.dll`, `xmem.dll`, `AcpHal.dll` … answered | **works** | the title runs: 587 imports bound, its own code runs |
| Shader translation + pipeline cache + warm-up | **works** | `victory shaders`, `victory warm`, `scripts\play-foxhound.ps1 -PrepareOnly` |
| Frame pacing (including 60 instead of the title's 30) | **works** | `VICTORY_FRAME_INTERVAL_MS=16.667` |
| Frame-time line: median, p95, p99, longest, over-50/over-100 counts | **works** | logged once a second |
| CPU timeline (Chrome/Perfeto trace, spans, waits, GPU submission begin/end) | **works** | `VICTORY_TIMELINE=<file>`, diagnostics build |
| PNG frame capture | **works** | `VICTORY_CAPTURE=<folder>`, diagnostics build |
| DLSS SR + Frame Generation, FSR 3 | **works** | NVIDIA Streamline (`VICTORY_STREAMLINE_DIR`) / AMD folder |
| Config, asset-policy enforcement, launcher script | **works** | `victory config`, `scripts\play-foxhound.ps1` |

foxhound's own measured result, on an RTX 4070 SUPER: median 33.3 ms (30 fps) over
20 minutes of driving, with ray tracing **off**.

## Added by this fork

| Piece | State | Evidence |
|---|---|---|
| **PIX + Nsight marker events** (`crates/victory-gpu/src/markers.rs`) | **works** | unit tests pass; `VICTORY_MARKS=1` puts `the title's work: N calls` and the layer's own ranges on the card's timeline |
| **`victory title`** (`apps/victory/src/title.rs`) | **works** | run against a real dump: 587 functions from 68 DLLs, grouped; 13 sealed archives listed, nothing opened |
| **Loony docs** | done | goals, target, profiling, research, status |
| **`scripts/play-loony.ps1`** | **works** | 1080p class output, 60 fps pacing, marks on, DLSS off by default |
| Per-slot input logging (goal 1's measurement) | **not started** | the input layer itself is in the base; the log is not |
| 1080p *native* output profile | **not started** | the base has 1440 / 3440 / 4k / 1080-to-1440; a scene-and-output native 1920x1080 profile is a small, contained change to the profiles patch |
| The ray-tracing decoder (goal 4) | **not started** | the biggest piece; see below |

Everything above "not started" is the fork's work; everything above "works" was
already there, and is credited as such.

## What the runtime covers today, measured

`victory census <dump> --strict` — the strict mode, where nothing is passed
through to a host DLL, so what is not answered shows up as missing. Run against
the real dump, 2026-11-30:

```
TOTAL            1167    134      0    1033
```

The console's own libraries, per module (functions / answered):

| Module | Functions | Answered by the layer |
|---|---:|---:|
| `d3d12_xs.dll` | 4 | **4** — the console's D3D12, fully answered |
| `xmem.dll` | 13 | **13** |
| `xapu.dll` | 5 | **5** |
| `acphal.dll` | 9 | **9** |
| `xg_xs.dll` | 2 | **2** |
| `gameinput.dll` | 1 | **1** |
| `xcrdapi.dll` | 1 | **1** |
| `chad.dll` | 5 | **5** — still unidentified, but answered |
| **`xboxbvhbuilder.dll`** | **7** | **0** — goal 4, and the whole of it |
| `amd_fidelityfx_loader_xbox.dll` | 4 | 0 |
| `bink2scarlett.dll` | 23 | 0 |
| `libhttpclient.GDK.dll` | 38 | 0 |
| `xinput1_4.dll` | 2 | 0 (host pass-through covers it in a normal run) |

Two things this says, plainly:

1. **The base is not a stub.** The console's own system, input and graphics
   libraries are answered; 134 functions are the layer's own code even with
   pass-through forbidden.
2. **Goal 4 is exactly seven functions wide at the entry point**, and the decoder
   behind them is the work. Nothing else on the title's import list is closer to
   the goal.

The 1033 "missing" in strict mode are mostly the api-sets and the C runtime that
a normal run passes straight through to the host's own DLLs; the strict number is
a floor, not a gap.

## What is honest about the markers

The encoding is unit-tested and the call sites sit in the paths a live run uses
(the host-list close, the copy list, the state prelude, the in-place rig). What
has **not** happened yet is a capture with a real tool over a real run: neither
PIX nor Nsight Graphics is installed on the development machine, so the names have
not been *seen* in a timeline. That is the first thing to do on a machine that has
one — `VICTORY_MARKS=1`, then attach — and it is why this is listed as done-but-
to-be-seen rather than proven.

## What goal 4 needs, in order

1. A capture of the title running with `VICTORY_BVH_BUILDER=1`, on this fork's
   reference machine, with the marks on: what the builder is asked to build, and
   when. That is the specification for the decoder, and it does not exist yet.
2. The console BVH node format read from the title's data — the static structures
   ship pre-built, so the geometry is inside the nodes to decode.
3. `XboxBvhBuilder.dll`'s 7 imports bound, and the geometry it is handed recorded
   rather than discarded.
4. D3D12 acceleration structures built over that geometry
   (`BuildRaytracingAccelerationStructure`), with the cost per frame reported.

Only after step 4 does the measurement exist that says whether the RT cores are
faster than the translated-shader path foxhound runs today.

## The order the rest comes in

1. **A capture with the marks on**, on the reference machine: the first
   measurement this fork can take that the base could not. (Nothing to build.)
2. **The 1080p native profile** — small, self-contained, and it makes goal 5
   measurable at all.
3. **Per-slot input logging** — goal 1's measurement, a day's work.
4. **The ray-tracing decoder** — goal 4, the large one.
5. **Frame-time work** to close goal 5, using 1-4's measurements.

Each step lands with its own measurement in the table above, or it does not land.