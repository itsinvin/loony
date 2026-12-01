# Research: where the field is, and why this fork exists

Read 2026-11-30. The differences between these projects are the reason this one is
shaped the way it is, so they are written down rather than remembered.

## The family tree

```
VIctory (Marvisak)                        the loader, runtime services, D3D12 back end
 └─ VIctory-NVIDIA (trustno1-coder)       tuned for GeForce RTX
     └─ foxhound (readmet3xt-lab)         Series X at native 1440p, DLSS SR + FG
         ├─ VIctory-Turing (AirKyzzZ)     tuned for RTX 20-series, 6 GB VRAM
         └─ LOONY (this fork)             1080p60 native, real RT on the RT cores
```

This fork stands on foxhound, whose tree and history are kept here in full.
Everything else in the family is a *reference*, not a base: they are Rust too, so
their code could have been forked as easily, and the reason it was not is that
foxhound is the best-measured build of the lot.

## What each reports, in its own numbers

| Project | Hardware | Reported result |
|---|---|---|
| **foxhound** (this fork's base) | RTX 4070 SUPER 12 GB, 7800X3D, 32 GB | median 33.3 ms, mean 34.4 ms over 20 minutes of driving; 16-21 fps in the heaviest early scenes with 8,000 draws a frame; Series X at native 1440p with DLSS Quality |
| **VIctory-Turing** | RTX 5070 12 GB, 9800X3D, 64 GB | 26-30 fps rendered in the opening rooms (33-38 ms a frame), Series X at 2560x1440 with DLSS Quality |
| **VIctory-NVIDIA** | RTX 5070 | ~26-30 fps |

**Ray tracing, in all of them: off.**

- VIctory-Turing, its own words: *"No ray tracing. The title's own is off
  (`VICTORY_BVH_BUILDER=1`, or the menu's RAY TRACING, turns it on: slow and with
  a broken picture on this base). An estimate stands in for indirect light and
  reflections."*
- foxhound: `VICTORY_AMBIENT` estimates the indirect light for next to nothing;
  `VICTORY_BVH_BUILDER=1` runs the title's own builder for about 40 ms/frame
  more (the dorm: 75 of 90 ms busy against 34 of 64).

## Problems the family hit that we should expect

| Problem | Where it was fixed | What it means here |
|---|---|---|
| NVIDIA caps the view heap below what the title asks for; thousands of draws/frame dropped | VIctory-Turing reworked the descriptor-slot pool | the fork reports `drops` per frame; a cap that silently drops draws looks exactly like a slow GPU |
| Two water-light compute programs cost ~15 ms/frame on 32-lane cards | VIctory-Turing left them out on 32-lane hosts | the run logs `host wave lanes` (min/max); per-pass cost is measured before any pass is disabled |
| Translated shaders need Shader Model 6.6 + directly indexed descriptor heaps; mesh shaders need `D3D12_OPTIONS7` | VIctory-Turing bundles the Agility SDK on Windows 10 | `victory get-d3d12` and `agility.rs` already do this |
| Frame generation shows nothing on a full 12 GB card | memory budget held back | budgets are explicit numbers; the frame line reports memory |
| "My pad does not work" is unanswerable | per-slot input logging | the fork's next step, goal 1: the base already answers `GameInput`, the per-slot log does not exist yet |
| Screens turn off mid-session because GameInput's synthetic pad never counts as activity | held a display/sleep request | noted for the input layer: answering `GameInput` must keep the PC awake too |
| First run of every new build stutters while the driver compiles pipelines | pre-warm and a disk PSO cache | `victory warm`, `scripts\play-foxhound.ps1 -PrepareOnly` |

## What this fork does differently

1. **Ray tracing is real, not estimated.** The whole reason for it. See
   [loony-raytracing.md](loony-raytracing.md): `XboxBvhBuilder.dll` speaks
   standard D3D12, so the builder is already asking for the host's own
   acceleration-structure calls — the geometry is *described*, not hidden.
2. **Native 1080p60, no upscaler required.** Frame generation and DLSS may exist;
   they are never a prerequisite for the target.
3. **A capture tool can see the layer.** `VICTORY_MARKS=1` puts this fork's work
   on the card's timeline where PIX and Nsight read it. foxhound's Chrome trace is
   excellent for the CPU; neither upstream build had marker events at all.
4. **One title, measured first.** `victory title` prints the target's facts from a
   real dump, so the work list is a measurement instead of a memory.

## Open questions that need the title running

- What does `chad.dll` (5 imported functions) actually provide? Its 5 functions
  are answered by the layer; nobody has named them yet.
- How large are the ray-tracing structures the console builds for the opening
  scene, how many are rebuilt per frame, and what does it cost? (The decoder
  starts here.)
- What do `d3d12_xs.dll`'s three entry points — a thin forwarder to the OS's
  D3D12, or a real translation surface?
- What is in `D3D12XBOX_XDXR_STREAM_DESC`, the console descriptor the prebuild
  call takes?
- Which of `XboxBvhBuilder`'s four "X" extensions are actually used in a run:
  the batched build, the rehydrate paths, the Morton-code order, or the
  validation entry points?

Each of these is a measurement to take, not a question to debate.