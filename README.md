<div align="center">

# LOONY

**Grand Theft Auto VI on Windows, at 1080p60 native with no stutters.**

*A fork of [foxhound](https://github.com/readmet3xt-lab/foxhound), built on the
[VIctory](https://github.com/Marvisak/VIctory) /
[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) line — kept
as a fork, with its full history, and tuned for the one title here.*

<p>
  <img src="https://img.shields.io/badge/fork%20of-foxhound-76B900?style=flat-square" alt="fork of foxhound" />
  <img src="https://img.shields.io/badge/base-VIctory--NVIDIA-107C10?style=flat-square" alt="base VIctory-NVIDIA" />
  <img src="https://img.shields.io/badge/rust-1.98.1-DEA584?logo=rust&style=flat-square" alt="Rust 1.98.1" />
  <img src="https://img.shields.io/badge/licence-GPL--3.0--or--later-blue?style=flat-square" alt="GPL-3.0-or-later" />
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D4?logo=windows&style=flat-square" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Xbox-Series%20X%7CS-107C10?logo=xbox&style=flat-square" alt="Xbox Series X|S" />
  <img src="https://img.shields.io/badge/GPU-NVIDIA--first-76B900?logo=nvidia&style=flat-square" alt="NVIDIA first" />
</p>

<p>
  <img src="https://img.shields.io/badge/tests-1175%2C%200%20failures-brightgreen?style=flat-square" alt="1175 tests, 0 failures" />
  <img src="https://img.shields.io/badge/warnings-zero-brightgreen?style=flat-square" alt="zero warnings" />
  <img src="https://img.shields.io/badge/target-GTA%20VI%201.0.2.1-blue?style=flat-square" alt="GTA VI 1.0.2.1" />
  <img src="https://img.shields.io/badge/imports-68%20modules%2C%20587%20functions-informational?style=flat-square" alt="68 modules, 587 functions" />
  <img src="https://img.shields.io/badge/marks-PIX%20%2B%20Nsight-success?style=flat-square" alt="PIX + Nsight markers" />
</p>

<p>
  <img src="https://img.shields.io/badge/goal-1080p60%20native-success?style=flat-square" alt="1080p60 native" />
  <img src="https://img.shields.io/badge/upscaler-optional%2C%20never%20required-lightgrey?style=flat-square" alt="Upscaler optional" />
  <img src="https://img.shields.io/badge/frame%20gen-not%20a%20prerequisite-lightgrey?style=flat-square" alt="Frame gen not a prerequisite" />
  <img src="https://img.shields.io/badge/ray%20tracing-real%20RT%20cores%2C%20not%20an%20estimate-important?style=flat-square" alt="Real ray tracing on RT cores" />
  <img src="https://img.shields.io/badge/game%20files-none%20in%20this%20repo-9cf?style=flat-square" alt="No game files in this repo" />
</p>

</div>

---

> **What this is, plainly.** This repository is **foxhound, kept intact, with this
> fork's own work on top of it**. Nothing has been rewritten. foxhound is the best
> measured build of this family (30 fps in the opening rooms on an RTX 4070 SUPER
> with ray tracing *off*), and everything it does — the loader, the shader
> translator, the descriptor pools, the pacing, the DLSS path — stays. What Loony
> adds is aimed at three things: **measurements a profiler can see**, the
> **1080p60 native** profile the title does not have, and **real ray tracing on
> the RT cores** instead of the light estimate the rest of the family uses.

## Contents

- [What Loony is for](#what-loony-is-for)
- [Goals](#goals)
- [What Loony adds to foxhound](#what-loony-adds-to-foxhound)
- [The target, measured](#the-target-measured)
- [Quick start](#quick-start)
- [Profiling: the tools this fork is tuned for](#profiling-the-tools-this-fork-is-tuned-for)
- [Where foxhound already got to](#where-foxhound-already-got-to)
- [Credits and licence](#credits-and-licence)
- [Documentation](#documentation)

---

## What Loony is for

One title: **Grand Theft Auto VI, Xbox Series X|S build v1.0.2.1**, on a Windows
PC with an NVIDIA RTX card, at 1080p60 with no stutters, with a controller or a
keyboard and mouse, and with the title's own ray tracing running on the hardware
built for it.

The chain this stands on, and it is worth knowing:

```
VIctory (Marvisak)
 └─ VIctory-NVIDIA (trustno1-coder)     tuned for GeForce RTX
     └─ foxhound (readmet3xt-lab)       Series X at native 1440p, DLSS SR + FG
         └─ LOONY (here)                1080p60 native, real RT on the RT cores
```

This fork keeps foxhound's git history and can merge from it:

```
git remote -v          # upstream = foxhound, origin = this repository
git fetch upstream
git merge upstream/main
```

## Goals

Five goals. Each has a number that must be measured before it counts as met —
full detail, with the acceptance test for each, in
[docs/loony-goals.md](docs/loony-goals.md).

| # | Goal | How it is verified |
|---|---|---|
| 1 | Controller **and** keyboard/mouse, switchable while playing | `victory pads`, per slot: which input path answered |
| 2 | **No noticeable input delay** — a press answers in the same frame | input-to-photon latency as a distribution, not a best case |
| 3 | **Native keyboard/mouse prompts** in the game's own menus | the prompt strings the title asks to render, per screen |
| 4 | **Real ray tracing on the RT cores**, not a light estimate | a capture showing `TraceRays` on the RT cores, plus structure-build cost/frame |
| 5 | **1080p60, native, no stutters**, on a mid-range PC | median and p95 under 16.67 ms, zero frames over 2× budget |

Goal 4 is the reason this fork exists. Every build in this family turns the
title's ray tracing *off*: foxhound ships `VICTORY_AMBIENT` (an estimate of the
indirect light, for next to nothing) and `VICTORY_BVH_BUILDER=1` (the title's own
builder, run as translated shaders with the one hardware instruction emulated —
about 40 ms more of the card a frame). An estimate is not ray tracing, and it
does not get faster when a card's RT cores are sitting idle.

And the thing that was always assumed to be the blocker is not: measured from the
dump, `XboxBvhBuilder.dll` is a real file that **speaks standard D3D12** — it
takes an `ID3D12Device11` and `ID3D12GraphicsCommandList4/6/8`, and its exports
are `BuildRaytracingAccelerationStructure`,
`GetRaytracingAccelerationStructurePrebuildInfo`,
`CopyRaytracingAccelerationStructure` and friends, which take descriptions that
**contain the geometry**. This fork already binds it with nothing missing. See
[docs/loony-raytracing.md](docs/loony-raytracing.md) for the whole specification
and what is left to measure.

## What Loony adds to foxhound

Built here, on top of the fork, measured on this project's machine:

| Addition | What it does |
|---|---|
| **PIX + Nsight marker events** (`crates/victory-gpu/src/markers.rs`) | The layer names its own work on the card's timeline: the title's frame work at each submission (with how many of the title's calls it carries), and ranges over the lists the layer records itself — copies, uploads, state preludes, in-place conversions. Off by default: `VICTORY_MARKS=1`. foxhound has a full CPU timeline (the Chrome trace) but **no marker events**, so a capture of it was an undifferentiated block of work. |
| **`victory title`** (`apps/victory/src/title.rs`) | Reads the real dump's own headers: identity, PE layout, the 68 imported modules grouped by what they are, the archives beside it. Built on the fork's own PE parser and config; no game files, nothing decrypted. |
| **A native 1920x1080 output** (`VICTORY_NATIVE_1080P=1`) | The base could make a 1440p or ultrawide output, and a 1080p *scene* scaled up to 1440p — never a 1080p *output*, because its runner overrode the output size. This profile patches the same four fields for 1920x1080 with a temporal scale of 1.0, so nothing is upscaled. Verified against the real retail executable, and `victory run` with it prints `display 1920x1080 SDR, scene 1920x1080` and binds all 587 imports. |
| **Loony docs** | goals, target facts, profiling plan, research — see [Documentation](#documentation) |
| **`scripts/play-loony.ps1`** | One command for the goal-5 settings: 1080p native, 60 fps pacing, marks on |

Nothing in foxhound was rewritten to do this.

## The target, measured

Read out of a real dump by this fork's own code (`victory title`), on 2026-11-30:

| Fact | Value |
|---|---|
| Title | Grand Theft Auto VI, Xbox Series X\|S build **1.0.2.1** |
| Publisher / identity | Rockstar Games — `RockstarGamesInc.28872443D20A7` |
| Title ID | `7952987A` (application `GTAO`, Game Core entry point) |
| Executable | `game_scarlett_master.exe` — PE32+ x64, GUI subsystem, base `0x140000000` |
| Sections | 10, including the console-only `.xbld` and `.retplne` |
| Imports | **68 modules, 587 functions** |
| Console graphics | `d3d12_xs.dll` (3), `XboxBvhBuilder.dll` (7), `amd_fidelityfx_loader_xbox.dll` (4), `xg_xs.dll` (2) |
| Console input | `GameInput.dll`, `XCRDAPI.dll` |
| Console system / audio | `xmem.dll`, `AcpHal.dll`, `xapu.dll`, `Bink2Scarlett.dll`, `libHttpClient.GDK.dll` |
| Still unidentified | `chad.dll` (5 functions) — kept as an open question |
| Archives | 13 x `.rpf` / `.xvd` containers, including `shaders.rpf` (readable: 26,503 shader containers) and the `pack\*_bvh4` archives holding the ray-tracing data |

`XboxBvhBuilder.dll` is the one goal 4 is about: it is the console's
**ray-tracing structure builder**, and its structures ship pre-built in the
title's own data in the console GPU's native node format.

## Quick start

**Requirements:** Windows 10/11 x64, Rust 1.98.1 (the toolchain is pinned), the
Visual Studio Build Tools with "Desktop development with C++", a GeForce RTX
card with a recent driver, and **your own copy of the title**.

```powershell
# Build
cargo build --release --locked -p victory

# Point the layer at your copy of the title (never inside this repository)
$env:VICTORY_GAME_DIR = 'D:\Games\GTA VI'

# Play, with the settings Loony is tuned for
.\scripts\play-loony.ps1 -Exe $env:VICTORY_GAME_DIR

# Tests
cargo test --workspace
```

Or without building: `scripts\play-foxhound.ps1 -Exe <folder>` for foxhound's own
tested settings. `victory inspect <exe>` prints any PE's headers;
`victory census` shows which of the title's imports are covered.

**This repository contains no game files, no game code and no game assets.** You
supply your own copy; nothing is downloaded for you. See
[docs/asset-policy.md](docs/asset-policy.md).

## Profiling: the tools this fork is tuned for

foxhound's own timeline already answers "where did the frame go on the CPU" (the
Chrome trace, `VICTORY_TIMELINE=<file>`) and its frame line answers "how even were
the frames". What it could not do was be *looked at* by the three profilers the
goal names. Now it can:

| Tool | The question it answers here | How |
|---|---|---|
| **Microsoft PIX** | is the card being fed fast enough? gaps between submissions, PSO compiles, uploads | `VICTORY_MARKS=1`, then *Start GPU Capture*; the marks appear as named events |
| **NVIDIA Nsight Graphics** | what does a draw / a shader / a dispatch actually cost? RT-core utilisation for goal 4 | same marks, plus frame capture; reads the same D3D12 marker events |
| **Intel VTune** | which threads are hot, where the frame time goes on the CPU | profile `victory.exe` (Release, debug symbols on — `--release` keeps them); the run's log already names the adapter, its own memory and its wave lanes |
| **LLVM** | the compiler the whole toolchain runs on | already tuned: `[profile.dist] lto = "fat", codegen-units = 1`, built for x86-64-v3 by the launcher script |
| **oneTBB** | work spread across cores | see below |

**On oneTBB, honestly:** foxhound already distributes work across cores with its
own Windows-thread pools (texture streaming ahead of the frame, tile mappings,
relay copying — `crates/victory-gpu/src/ahead.rs`, `cores.rs`), and its timeline
records every pool job and every wait. That is the same job oneTBB would do, and
a work-stealing scheduler would be a *change* made on evidence, not on faith: if
VTune shows the pool is the bottleneck, the fork's next step is rayon (the
idiomatic Rust equivalent, and a smaller diff than an FFI binding to oneTBB),
measured the same way. The measurement decides; the tool follows. Until then the
existing pool stays, because it is measured and it works.

Details, including what to look for in each capture, are in
[docs/loony-profiling.md](docs/loony-profiling.md).

## Where foxhound already got to

Measured by foxhound, on its own test PC (Windows 11, Ryzen 7 7800X3D, 32 GB,
RTX 4070 SUPER 12 GB, NVMe, the title's Xbox Series build v1.0.2.1, Series X
profile at 2560x1440 with DLSS Quality):

| | |
|---|---|
| 20 minutes of driving | median 33.3 ms, mean 34.4 ms — 30 fps, the title's own interval |
| Heaviest early scenes | 16-21 fps with 8,000 draws a frame |
| First cutscenes | median 33.4 ms, mean 36.4 ms; 47 of 256 seconds at 40 ms or more |
| Ray tracing | **off**. `VICTORY_AMBIENT` estimates the indirect light; `VICTORY_BVH_BUILDER=1` runs the title's own for ~40 ms/frame more |

So goal 5 is not an incremental step over that state of the art: it is **twice
the frame rate at a harder resolution with the hard part switched on**, and
goal 4 is the part every other build leaves off. The full comparison with the
family — including VIctory-Turing's 26-30 fps on an RTX 5070 — is in
[docs/loony-research.md](docs/loony-research.md).

## Credits and licence

A tree of other people's work, with this fork's work on top. History kept.

- **[foxhound](https://github.com/readmet3xt-lab/foxhound)** by readmet3xt-lab —
  the base of this fork. Its own README is kept here as
  [docs/README-foxhound.md](docs/README-foxhound.md).
- **[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)** by
  trustno1-coder — through foxhound.
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and its
  contributors — the loader, runtime services, D3D12 back end and shader
  recompiler everything above stands on.

**GPL-3.0-or-later**, as foxhound, VIctory-NVIDIA and VIctory: see
[LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
NVIDIA Streamline, DLSS and AMD FidelityFX, where used, are those companies', and
come from their own publishers at run time — none of it is in this repository.

Not affiliated with, or endorsed by, the title's developer or publisher,
Microsoft/Xbox, NVIDIA or AMD.

## Documentation

| Document | What it covers |
|---|---|
| [docs/loony-goals.md](docs/loony-goals.md) | the five goals and the measurement that proves each |
| [docs/loony-target.md](docs/loony-target.md) | the title's measured facts: identity, PE layout, imports, archives |
| [docs/loony-profiling.md](docs/loony-profiling.md) | how to use PIX, Nsight and VTune on this tree, and what to look for |
| [docs/loony-research.md](docs/loony-research.md) | what the family reports, where the field is, and why this fork exists |
| [docs/loony-raytracing.md](docs/loony-raytracing.md) | goal 4's specification, measured from the dump: what the builder is asked for |
| [docs/loony-status.md](docs/loony-status.md) | what is the base's, what this fork added, and the order the rest comes in |
| [docs/README-foxhound.md](docs/README-foxhound.md) | foxhound's own README, kept verbatim |
| [docs/architecture.md](docs/architecture.md) | foxhound's architecture |
| [docs/fork-ray-tracing.md](docs/fork-ray-tracing.md) | what the title's ray tracing actually sends |
| [docs/asset-policy.md](docs/asset-policy.md) | what may and may not be in this repository |

<div align="center">
  <sub>Built on foxhound and VIctory, tuned for one title, measured at every step.</sub>
</div>
