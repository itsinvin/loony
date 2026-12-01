# Loony: what works, what does not, and the order the rest comes in

Honest, and updated when the code changes.

## Built on the fork (foxhound's own work, already measured)

Stated here so this fork's own additions are not mistaken for the base's:

| Piece | State | Evidence |
|---|---|---|
| PE loader, and `d3d12_xs.dll`, `GameInput.dll`, `XCRDAPI.dll`, `xmem.dll`, `AcpHal.dll` ... answered | **works** | `victory run` prepares, maps and binds the real title: 587 imports, 0 missing (below) |
| Shader translation | **works**, and it has now been run on this title | `victory shaders <dump>` on the real dump: **25,765 shaders translated into the cache in 481 s**, of 25,985 found, with 220 that do not translate (below) |
| Pipeline cache + warm-up | **works** | `victory warm`, `scripts\play-foxhound.ps1 -PrepareOnly` |
| Frame pacing (including 60 instead of the title's 30) | **works** | `VICTORY_FRAME_INTERVAL_MS=16.667` |
| Frame-time line: median, p95, p99, longest, over-50/over-100 counts | **works** | logged once a second |
| CPU timeline (Chrome/Perfetto trace, spans, waits, GPU submission begin/end) | **works** | `VICTORY_TIMELINE=<file>`, diagnostics build |
| PNG frame capture | **works** | `VICTORY_CAPTURE=<folder>`, diagnostics build |
| DLSS SR + Frame Generation, FSR 3 | **works** | NVIDIA Streamline (`VICTORY_STREAMLINE_DIR`) / AMD folder |
| Config, asset-policy enforcement, launcher script | **works** | `victory config`, `scripts\play-foxhound.ps1` |

foxhound's own measured result, on an RTX 4070 SUPER: median 33.3 ms (30 fps) over
20 minutes of driving, with ray tracing **off**.

## The translation run against this title, 2026-12-01

`victory shaders <dump>` against the real dump (RTX 4060 Ti host, 6 P + 3 E cores,
481 seconds):

```
25765 shaders in the cache, 220 do not translate, 481 s
198  a container without a vertex, pixel, compute or mesh program is not supported
 17  no wave32 lowering for this wave64 program
  5  a descriptor read only as data is not supported
```

So **99.15%** of the title's shaders translate. The three that do not are a
concrete worklist rather than a vague worry, and the 195 `Es`/`Gs` containers the
info scan reports are almost certainly that first bucket (amplification and
mesh-shading export stages, which the translator's stage list does not name).

The whole set is console-format: the info scan reports `PC-standard layout 0`,
so nothing here is a PC shader already.

## Added by this fork

| Piece | State | Evidence |
|---|---|---|
| **PIX + Nsight marker events** (`crates/victory-gpu/src/markers.rs`) | **works** | unit tests pass; `VICTORY_MARKS=1` puts `the title's work: N calls` and the layer's own ranges on the card's timeline |
| **`victory title`** (`apps/victory/src/title.rs`) | **works** | run against a real dump: 587 functions from 68 DLLs, grouped; 13 archives listed, none opened |
| **Loony docs** | done | goals, target, profiling, research, status |
| **A native 1920x1080 profile** (`VICTORY_NATIVE_1080P=1`) | **works** | the display-profile tests run the patch against the real retail executable, and `victory run` (no `--execute`) prints `display 1920x1080 SDR, scene 1920x1080`, maps the patched image and binds 587 imports with 0 missing (below) |
| **`scripts/play-loony.ps1`** | **works** | the base's own prepare steps, plus 1080p native, 60 fps pacing, marks on, no upscaler by default |
| **Per-slot input logging** (`VICTORY_PAD_LOG=1`) | **works** | logs which path answered each slot (`xinput` / `hid` / `none`) when it changes, and when the keyboard's stand-in pad takes over; the log lines are unit-tested |
| The ray-tracing decoder (goal 4) | **not started** | the biggest piece; see below |

## The native 1080p profile

The base could already make a 1440p output, an ultrawide one, and a 1920x1080
*scene* scaled up to a 1440p output — but never a 1920x1080 *output*, because its
runner overrode the output size to 1440p for every native profile. Goal 5 needs
the whole output at 1080p with nothing upscaled, so the profile is this fork's:

`VICTORY_NATIVE_1080P=1` patches the same four fields the base's profiles do —
the SDR display mode, the scanout reservation, the temporal scene scale and the
Settings viewport load — for a 1920x1080 output, with the scene at the whole
output and a temporal scale of 1.0 (so the temporal pass has nothing to do).

Every patched field is checked against the retail build's stock bytes first, as
the base's own code does: another build is refused, not patched. The test at
`apps/victory/src/native_1440p.rs::patches_the_retail_image_for_a_native_output`
runs the patch against the **real retail executable** (named by
`VICTORY_DISPLAY_PROFILE_TEST_IMAGE`), for all four profiles, and a negative
control proves the bytes are really read: point that variable at any other
program and the test fails with "a native output is only known for the retail
build".

Run against the real dump (2026-12-01, `victory run <exe> --console series-x`,
without `--execute`, so the title is prepared, mapped and bound but not started):

```
build          unknown (b99f876b74d4a77f...)      the retail build, by hash
display        1920x1080 SDR, scene 1920x1080     the profile, working
image mapped   ...\images/native-1080p-sdr\victory-image-b99f876b74d4a77f.dll
mapped at      0x7ffa4a760000 (preferred 0x140000000)
title          7952987A, storage ... (2048 MB)
title dll      xboxbvhbuilder.dll, amd_fidelityfx_loader_xbox.dll,
               libhttpclient.gdk.dll, bink2scarlett.dll, ...
bound          game_scarlett_master.exe: 94 hle, 421 host, 72 title, 0 missing
not executing (pass --execute to start the title)
```

**587 imports, zero missing.** That is the whole title bound by the base's
resolver, with this fork's output profile in place.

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

The specification is now measured, not assumed — see
[loony-raytracing.md](loony-raytracing.md):

1. **Ask the title's builder what it calls.** A run with
   `VICTORY_BVH_BUILDER=1` on a machine with the RAM for it. The layer's
   command-list table fills 64 of its 160 slots and logs every other method with
   the caller's module and offset, so the first call from `XboxBvhBuilder.dll`
   says at once whether the RTAS path is used. Nothing to build.
2. **Fill the three `ID3D12GraphicsCommandList4` slots** (build, emit postbuild
   info, copy) in `list_table`, reading the console's build description out of
   title memory — the same mapped-memory copies the BVH trace already does.
3. **The console's extensions translated**: `...Batched2X`, `...Rehydrate...X`,
   `Set64BitMortonCodes`, and `D3D12XBOX_XDXR_STREAM_DESC` (its layout,
   unmeasured).
4. **The static world's structures**: the console node format decoded from the
   title's `pack\*_bvh4` archives, emitting the geometry the nodes carry.

Only after 2 and 4 does the measurement exist that says whether the RT cores are
faster than the translated-shader path foxhound runs today — and the per-frame
cost of the builder already exists as a number to beat (foxhound: ~40 ms/frame).

## The order the rest comes in

1. **A capture with the marks on**, on the reference machine: the first
   measurement this fork can take that the base could not. (Nothing to build.)
2. **The 1080p native profile** — small, self-contained, and it makes goal 5
   measurable at all. (**Done**: `VICTORY_NATIVE_1080P=1`.)
3. **Per-slot input logging** — goal 1's measurement, a day's work.
4. **The ray-tracing work** — goal 4, the large one, now with a specification:
   the static structures' node format, and the builder's extensions.
5. **Frame-time work** to close goal 5, using 1-4's measurements.

Each step lands with its own measurement in the table above, or it does not land.
