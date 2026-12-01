# Profiling: how to find out where a frame went

This project's claims are only worth what its measurements are worth, so the
measurement path matters as much as the code. Every tool named in the goals has a
specific job here. Use them in this order.

## 1. Start with what the layer already reports (no profiler needed)

foxhound measures continuously and prints, once a second, the numbers that decide
everything else:

```
frame times: 1756 frames, median 33.3 ms, p95 38.0, p99 41.2, longest 50.0; 2 over 50 ms, 0 over 100 ms
fps: 29.9  ms/frame 33.4  preparing 4.2 ms  waiting for the card 12.1 ms  draws 8123  drops 0.0
```

- **median / p95 / p99 / longest** — the distribution, never just the average: a
  30 fps with every frame at 33 ms plays smoothly, one with frames of 20 and 80 ms
  stutters.
- **ms preparing** versus **ms waiting for the card** — the single most useful
  split in the whole report. When waiting dominates, the CPU is ahead and the card
  is the limit: a CPU profiler will show you nothing.
- **drops** — draws dropped on the card (the descriptor-pool problem the whole
  family hit on NVIDIA).

The diagnostics build adds more, and is the build to profile with:

```
cargo build --release --locked --features diagnostics -p victory
```

It turns on the frame timeline, the PNG frame capture, the frame-time line and the
debug switches. It is slower, so frame numbers from it are for *attribution*, not
for bragging.

**Switches worth knowing:**

| Switch | What it does |
|---|---|
| `VICTORY_MARKS=1` | D3D12 marker events, so a capture names this layer's work (this fork's addition) |
| `VICTORY_TIMELINE=<file>` | a Chrome trace / Perf trace of a few frames, with every span, wait and wake-up, and the card's submission begin/end |
| `VICTORY_CAPTURE=<folder>` | every presented frame whose number is a power of two, as a PNG |
| `VICTORY_FRAME_INTERVAL_MS=16.667` | pace at 60 a second instead of the title's own 30 |
| `VICTORY_PAD_LOG=1` | log which host path answered each pad slot, and when the keyboard's stand-in pad takes over |
| `VICTORY_NATIVE_1080P=1` | the native 1920x1080 output profile (this fork's) |
| `VICTORY_BVH_BUILDER=1` | the title's own ray tracing (goal 4's before state), for the cost comparison |
| `VICTORY_AMBIENT` / `VICTORY_AMBIENT_SPECULAR` | the light estimate the rest of the family ships |

## 2. Microsoft PIX — GPU submission

PIX answers **"is the card being fed fast enough?"**

```
$env:VICTORY_MARKS = '1'
.\target\release\victory.exe run <game>.exe     # or scripts\play-foxhound.ps1
```

Then: PIX → *Start GPU Capture* on the window, play the scene that stutters, take
the capture.

What to look at, in this order:

1. **The timing view and the gaps.** Between the end of one frame's work and the
   start of the next is the answer to "is the CPU late": a gap means it is, and
   the frame line's *ms preparing* says why before you even open PIX.
2. **The marks.** `the title's work: 8123 calls` at each submission, and ranges
   for the layer's own lists — `state prelude: barriers, copies, uploads`,
   `in-place texture work`, `host mapped copy`. Without them a capture of this
   layer is an undifferentiated run of work named after shaders.
3. **Pipeline states.** How many were created during the capture. Every one is a
   stall in a frame that used it. A first-run capture full of them is a warm-up
   problem, not a rendering problem.
4. **Memory.** Uploads and the resident set: a texture arriving during play is a
   stutter, and `ms preparing` already hints at it.

## 3. NVIDIA Nsight Graphics — GPU execution

Nsight answers **"what does the card actually do inside a frame?"** Attach with
the HUD, or frame-capture a stutter. It reads the same D3D12 marker events as
PIX, so the ranges appear without any extra build.

What to look for:

- **Ray tracing** — whether `TraceRays` / inline ray dispatch executes on the RT
  cores at all, and its share of frame time. This is goal 4's acceptance test, and
  the reason `VICTORY_MARKS` exists: a capture that shows the card's RT cores idle
  while an estimate draws the light is the whole argument of this fork in one
  picture.
- **Wave size.** The console's programs are wave64; an NVIDIA card is wave32.
  Half-empty waves are the family-wide tax, and the occupancy view shows it
  directly. (`VICTORY_HOST_WAVE` names what the layer assumed; the device report
  in `victory doctor` says what the card really does.)
- **Shaders.** The most expensive draws, and whether a compute dispatch is on the
  right queue.

## 4. Intel VTune — the CPU

VTune answers **"which threads are hot, and where does the frame time go on the
CPU?"**

Profile `victory.exe` (a Release build keeps its debug symbols, so a flame graph
names our functions rather than addresses). On a hybrid CPU the topology matters:
`victory doctor` reports the P- and E-cores, and the layer's hot threads — the
submitting thread, the streaming threads — should be on the performance cores.
VTune confirms where the work actually ran.

What to look at:

- Whether the submitting thread is the limit, or waiting (cross-check with the
  frame line's *ms preparing*).
- The texture and streaming pools (`crates/victory-gpu/src/ahead.rs`, the relay):
  whether they spread across cores or serialise behind one lock. The timeline
  records every pool job and every wait, so a contended lock shows up there first.
- Front-end stalls on the submit path: 587 imports to answer is a lot of pointer
  chasing, and a cache miss on the hot path costs more than the call.

## 5. LLVM — the compiler the whole chain runs on

Not a profiler: a second opinion, and the reason tuning is easy here. The release
profile is already set for it:

```toml
[profile.dist]
inherits = "release"
lto = "fat"
codegen-units = 1
```

and `scripts\build-launcher.ps1 -Package` builds the published program with those
plus `-C target-cpu=x86-64-v3` (AVX2, FMA, BMI — instructions the title's own
code needs anyway). Minutes to build, so the everyday release build stays as it
is. If a frame-time difference appears between the two, it is a compiler effect
rather than a code change — which is exactly the experiment you want to be able
to run.

Later, LLVM has a real job: the title's console shaders are recompiled for the
host GPU, and the machinery doing that recompiling is itself code worth
optimising.

## On oneTBB

The goal names oneTBB for spreading work across cores. The honest position, here:

foxhound already distributes work across cores with its own Windows-thread pools —
texture streaming ahead of the frame, tile mappings, relay copying, the race-ahead
paths in `crates/victory-gpu/src/ahead.rs` — and its timeline records every pool
job, every wait and which thread woke it. That is the same job oneTBB would do.

A work-stealing scheduler would be a *change made on evidence*, not on faith. If
VTune shows one of those pools is the bottleneck, the fork's next step is rayon
(the idiomatic Rust equivalent, and a smaller diff than an FFI binding to oneTBB),
measured the same way. Until there is a measurement, the existing pool stays: it
is measured, and it works.

## The rules

1. **Never report a number without the scene it came from.** "30 fps" is not a
   measurement; "30 fps in the opening rooms, Series X profile, 2560x1440, DLSS
   Quality" is.
2. **Report the bad frames.** The worst frame and p99 are printed next to the
   median, always.
3. **One change at a time.** A switch turned on and a code change in the same run
   tells you nothing about either.
4. **Same hardware, run after run.** Cross-machine comparisons are for release
   notes, not for debugging.
5. **The diagnostics build's numbers are for attribution.** It is slower on
   purpose.