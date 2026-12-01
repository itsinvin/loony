# Goals

Five goals. Each has a plain description and a **number that has to be measured**
before it counts as met. A goal without a measurement is a wish.

---

## 1. Controller and keyboard & mouse support

**Plain words:** you can play with an Xbox pad or with a keyboard and mouse, and
you can switch between them without restarting.

**How it is met:** `GameInput.dll` — one of the title's own imports, see
[loony-target.md](loony-target.md) — is answered with a Windows input layer that
receives *both* an XInput-capable pad and raw mouse/keyboard at the same time,
because the title asks for one gamepad and reads keyboard and mouse separately.
This is the part of the input model most forks break: a layer that takes over the
whole pad either feeds it or starves it.

**Already in the base:** `crates/victory-hle/src/modules/gameinput.rs` answers the
console's input API with XInput gamepads (slots 0-3), Sony pads read over raw HID
(DualShock 4, DualSense, DualSense Edge; `VICTORY_HID_PADS=0` for XInput only),
and a keyboard-driven stand-in gamepad when no pad is connected. A poll thread
turns host state into readings and runs connect/disconnect callbacks, which is
what the title expects.

**What this fork adds:** a per-slot log (`VICTORY_PAD_LOG=1`), so "my controller
does not work" is answerable — which path answered each slot (`xinput`, `hid` or
`none`) and when it changed, plus a line when the keyboard's stand-in pad takes
over. That is the same trick VIctory-Turing uses (`VICTORY_GAMEPAD_LOG=1`), and
what it adds; the base's answer of the API itself stays.

**Measured by** (once a controller is attached): `VICTORY_PAD_LOG=1`, then the log
lines naming the slot each pad landed in. The lines themselves are unit-tested;
what they report for a real pad is not measured, because there is no controller on
the development machine.

---

## 2. No noticeable input delay

**Plain words:** you press and the game reacts in the *same* frame. Not two frames
later, not "eventually".

**Measured by:** input-to-photon latency. A frame is submitted with a
mouse-report timestamp on it, and we count how many presentation intervals pass
before a frame carrying it appears on screen. Target: **under one frame at 60
fps** (under 16.67 ms), reported as a distribution, not a best case.

This has to be hardware-timed, not a stopwatch around a software path:
`QueryPerformanceCounter` between two lines of Rust only tells you about those two
lines. What it costs to time it, and where the time goes, is visible in the same
capture as goal 4.

---

## 3. Native keyboard and mouse prompts in the game's own menus

**Plain words:** on a console a menu says "Press **A**". On a PC with a mouse it
should say "**Left Click**". The game's own menus should show PC prompts when you
are on keyboard and mouse.

**How it is met:** the title's prompt system is driven by the input device it
thinks it has. When the layer supplies keyboard/mouse as the active device, the
game picks its own PC prompts — we do not redraw anything, we feed the right
device. Where the title has no PC prompt sprite at all, the overlay draws text
rather than faking a button glyph.

The base already gives the title the keyboard *as a device of its own* alongside
the gamepads, so the switching half of this is in place; the measurement half — a
log of which screen asked for which prompt — is the fork's work.

**Measured by:** driving the menu with a keyboard only and checking the prompt
strings the title asks to render, per screen.

---

## 4. Real ray tracing on the RT cores

**Plain words:** the Xbox sends out its own ray-tracing instructions, aimed at its
own hardware. LOONY reads (decodes) that data, takes the game's original
geometry, and builds structures the **RT cores** on an NVIDIA card can shoot rays
at directly. We are not emulating a console, and we are not replacing ray tracing
with a guess.

**Why this is the point.** Every other build in this family gives up here:

- VIctory-Turing, in its own README: *"No ray tracing. The title's own is off …
  An estimate stands in for indirect light and reflections."*
- foxhound: `VICTORY_AMBIENT` puts an **estimate** of the indirect light in place
  for next to nothing, and `VICTORY_BVH_BUILDER=1` runs the title's own builder as
  translated shaders with the one hardware instruction emulated — for about 40 ms
  more of the card a frame (the dorm: 75 of 90 ms busy against 34 of 64).

An estimate of light is not ray tracing, and it does not get faster when the card
has RT cores sitting idle.

**Why the RT-core path is possible** — measured, against foxhound's own
conclusion that it is not practical, see
[loony-raytracing.md](loony-raytracing.md) for the full reading:

- `XboxBvhBuilder.dll` is a real file in the dump, already bound by this fork,
  and it **speaks standard D3D12**: it takes `ID3D12Device11` and
  `ID3D12GraphicsCommandList4/6/8`, and its exports include
  `BuildRaytracingAccelerationStructure(const D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC*)`,
  `GetRaytracingAccelerationStructurePrebuildInfo` and
  `CopyRaytracingAccelerationStructure`. Those descriptions *contain the
  geometry*: vertex and index buffers, or procedural AABBs.
- foxhound's reading is that DXR is impractical because "the layer would have to
  know the geometry behind structures the title never describes to it". The
  measured facts say the geometry is described: in a standard D3D12 build
  description.
- The static world's structures that ship pre-built in the console's node format
  are the other half, and they are inside sealed archives.

So the work splits in two, and only one of them is the node-format decoder the
family describes:

1. **The static structures** — decode the console's node format and emit the
   geometry it carries.
2. **The dynamic structures** — the builder's own standard build descriptions,
   plus the console's extensions (`...Batched2X`, `Rehydrate...X`,
   `Set64BitMortonCodes`), translated into host calls.

**How it is met, in order:**

1. `d3d12_xs.dll` is already answered; the title's draws and dispatches reach
   D3D12 today.
2. `XboxBvhBuilder.dll` is already bound — the next step is to put the host's
   own `BuildRaytracingAccelerationStructure` behind its 4 standard exports, so
   the RT cores do the building.
3. Report what was built: how many structures, how many instances, how much
   memory, and what it cost to build them. A ray-tracing pass that costs more
   than it saves is measured and then turned off, not left running.

**Measured by:** a capture in Nsight Graphics showing `TraceRays` / inline rays
executing on the RT cores, the per-frame structure-build cost, and frame time with
ray tracing on versus the light-estimate path the rest of the family takes.

---

## 5. 1080p60, native, no stutters, on a mid-range PC

**Plain words:** 1920x1080, 60 frames per second, without upscaling or generated
frames, and without the hitches that make an average look good and a game feel
bad.

- **Native** means the picture is produced at 1080p. DLSS and frame generation may
  exist as options, but they are never required to hit the target.
- **No stutters** means the *worst* frames are as good as the average. A 60 fps
  average built from 30 ms frames every third frame is not 60 fps.

**Measured by** — on the mid-range bar fixed in
[../README.md](../README.md) (RTX 4060 Ti 8 GB): median frame time under 16.67 ms,
95th percentile under 16.67 ms, and zero frames over 2× budget, in the same
scene, run after run. The title's own 30 fps interval is lifted with
`VICTORY_FRAME_INTERVAL_MS=16.667` (foxhound already does this); what is missing
is the frame time to fit inside it. Frame times come from the same intervals
`frame times:` already reports, and from the card's timestamps in the diagnostics
build.

---

## Honest context

foxhound, the best-measured build in the family, reports **median 33.3 ms (30 fps,
the title's own limit) on an RTX 4070 SUPER with ray tracing off**. VIctory-Turing
reports 26-30 fps on an RTX 5070, also with ray tracing off.

So goal 5 is not an incremental step over that state of the art: it is roughly
**2× the frame rate at a harder resolution with the hard part (real ray tracing)
turned on**. That is why the measurements come first — we need to know what a
frame costs here before spending months on a translator to reach a number
somebody already told us is impossible.