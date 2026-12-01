# The target, measured

The title this fork is built for is **Grand Theft Auto VI, Xbox Series X|S
build v1.0.2.1**. Everything below was read out of a real dump by this fork's own
code — `victory title` — and cross-checked against a plain PE parser. Nothing
here is guessed, and none of it needed the game to run.

```
$ victory title --dir '<your dump>'
title        Grand Theft Auto VI 1.0.2.1
publisher    Rockstar Games
identity     RockstarGamesInc.28872443D20A7
title id     7952987A   application GTAO (GamingProxyApp.Application.EntryPoint)
executable   game_scarlett_master.exe   120181760 bytes
format       x64, subsystem 2 (windows-gui), image base 0x140000000
sections     .text .rdata .data .pdata .retplne .tls .voltbl .xbld .reloc .xbld
imports      587 functions from 68 DLLs
archives     13 (RPF9 / XVD)
```

## Identity (`appxmanifest.xml`, `MicrosoftGame.Config`)

| Fact | Value |
|---|---|
| Display name | Grand Theft Auto VI |
| Publisher | Rockstar Games |
| Package identity | `RockstarGamesInc.28872443D20A7` |
| Version | `1.0.2.1` |
| Title ID | `7952987A` |
| Application | `GTAO`, entry point `GamingProxyApp.Application.EntryPoint` |
| Target device family | `Windows.Universal` + `Microsoft.GameOs 10.0.18362.0` |
| Executable target | `Scarlett` (Xbox Series X/S) |
| Persistent local storage | 2048 MB |
| SMT | enabled |
| Title memory policy | `Advanced` on both Lockhart and Anaconda |
| Capabilities | `internetClient`, `microphone` |

It is a **Game Core (GDK) application**, not a Win32 desktop app. That single fact
drives the whole design: the OS APIs it uses arrive through *api-set* DLLs
(`api-ms-win-core-*`), which is how a console app talks to Windows at all.

## The executable

| Fact | Value |
|---|---|
| Format | PE32+ (x64), subsystem 2 (GUI) |
| Link timestamp | 2026-11-13 21:40:36 UTC |
| Image base | `0x140000000`, image size `0xb06d000` |
| Entry point RVA | `0x56A1EC8` |
| Sections | 10 |
| Imported modules | **68** |
| Imported functions | **587** |

The sections include two that only a console build has:

```
.retplne (0xe4)     return planes: the console's calling convention
.xbld    (0x6b9)    the Xbox build table
```

`.xbld` and `.retplne` are how you can tell, from the outside, that this is a
console image whose calling conventions and exception model differ from a PC
build's. `victory inspect game_scarlett_master.exe --imports` prints every one of
the 587 slots.

## Which of these are files, and which the layer answers

The 68 modules are what the title *asks for*. Only some of them ship in the
folder beside the executable:

| Ships in the dump | Answered by the layer (no file there) |
|---|---|
| `XboxBvhBuilder.dll` | `d3d12_xs.dll` |
| `Bink2Scarlett.dll` | `xmem.dll` |
| `amd_fidelityfx_loader_xbox.dll` | `AcpHal.dll` |
| `libHttpClient.GDK.dll` | `xapu.dll` |
| | `xg_xs.dll` |
| | `GameInput.dll` |
| | `XCRDAPI.dll` |
| | `chad.dll` |

Asking for one of the right-hand column by path finds nothing to read:
`victory inspect d3d12_xs.dll` fails with "the system cannot find the file".
The census's "hle" column is what answers each one, and the run binds
`xboxbvhbuilder.dll` with 9 hle and 48 host, nothing missing.

## The 68 imports, grouped by what they are

`victory title` prints this itself, because the grouping is the plan:

| Group | Count | Modules |
|---|---:|---|
| Console graphics | 3 | `d3d12_xs.dll` (3 fns), `XboxBvhBuilder.dll` (7), `amd_fidelityfx_loader_xbox.dll` (4) |
| Console input | 2 | `GameInput.dll`, `XCRDAPI.dll` |
| Console audio/video | 1 | `Bink2Scarlett.dll` (23) |
| Console system | 4 | `xmem.dll` (12), `AcpHal.dll` (9), `xapu.dll` (5), `xg_xs.dll` (2) |
| Console networking | 1 | `libHttpClient.GDK.dll` (38) |
| Windows api-set | 33 | `api-ms-win-*` |
| C runtime | 13 | `MSVCP140.dll` (113), `VCRUNTIME140.dll`, … |
| Windows system | 6 | `ADVAPI32.dll`, `WS2_32.dll`, `WINHTTP.dll`, `MFPlat.dll`, … |
| Unclassified | 5 | `chad.dll` and others |

Three of these decide whether this project is interesting:

- **`d3d12_xs.dll` (3 functions)** — the console's own D3D12. The title does not
  call `d3d12.dll`; it calls this. Every draw, every descriptor heap and every
  ray-tracing dispatch goes through it.
- **`XboxBvhBuilder.dll` (7 functions)** — the console's ray-tracing structure
  builder, and goal 4 lives here. It speaks standard D3D12, which is the whole
  specification: see [loony-raytracing.md](loony-raytracing.md).
- **`GameInput.dll`** — the console's input, a different model from XInput, and
  where the keyboard/mouse prompts of goals 1-3 come from.

`chad.dll` (5 functions) stays in *unclassified*: nobody has named what it does.
What it *is* is no longer a question — `victory census --strict` reports its 5
functions answered by the layer. Sorting it somewhere plausible in the grouping
would hide the question of what it is, which is why it stays where it is.

## The data around the executable

| File | Size | What it is |
|---|---:|---|
| `levels.rpf` | 72627 MB | level data |
| `audio.rpf` | 27221 MB | audio banks |
| `movies.rpf` | 8423 MB | Bink video |
| `navmeshes.rpf` | 6396 MB | navigation meshes |
| `packs.rpf` | 4575 MB | packed content |
| `anim.rpf` | 4203 MB | animation |
| `gameos.xvd` | 331 MB | the Game Core OS layer, XVD container |
| `shaders.rpf` | 392 MB | the title's shader cache |
| `textures.rpf` | 183 MB | console-packed textures |
| `data.rpf` | 459 MB | game data |
| `common.rpf`, `script.rpf`, `appdata0.rpf`, `Catalog000.bin` | — | the rest |

`*.rpf` files are RPF9 archives and `.xvd` is an XVD container. **This fork never
decrypts anything.** See [asset-policy.md](asset-policy.md).

**Which of them are readable, measured** — `victory shader-info` scans a file for
shader containers, so it also answers whether its bytes can be read at all:

| Archive | Containers found | What that says |
|---|---:|---|
| `shaders.rpf` (392 MB) | **26,503** | readable: this is where the title's shaders live, and the fork reads it |
| `game_scarlett_master.exe` | 15 | the plain executable |
| `XboxBvhBuilder.dll` | 52 | the builder's own programs, as compute containers with LLVM bitcode |
| `common.rpf`, `script.rpf`, `data.rpf`, `textures.rpf`, `appdata0.rpf` | 0 | scanned, none found |
| `levels.rpf`, `audio.rpf`, `movies.rpf`, `navmeshes.rpf`, `packs.rpf`, `anim.rpf` | not scanned | too large for the scanner's limit, not claimed either way |
| `gameos.xvd` | 0 | an XVD container, not read |

So "sealed" was a claim this fork made about all thirteen archives at once, and
it was wrong for one of them. The honest statement is the table: the shader
archive is readable, the rest was not measured, and nothing decrypts anything.

**And the container format itself is not encrypted.** The first 32 bytes of
`shaders.rpf`, `core_bvh4.rpf` and `levels.rpf` share the same magic
(`39 46 50 52`, `9FPR`) and the same trailing bytes; entries are zlib-compressed
(1,363 `78 9c` headers in the first 32 MB of `shaders.rpf`, two of which inflate
cleanly, one of them to data with path-like strings). What blocks reading one is
not a key, it is that this fork has no RPF9 reader — and its asset policy says it
does not unpack archives. Both facts, and the decision that follows, are in
[loony-raytracing.md](loony-raytracing.md).

**And the ray-tracing data has its own archives.** The dump has a `pack\` folder
whose `*_bvh4` archives are the title's BVH data:

```
pack\core_bvh4\core_bvh4.rpf                     7.73 GB
pack\story000_bvh4\...   pack\shared_minigame000_bvh4\...
```

That is goal 4's static half, and an RPF9 reader is what stands in front of it.

## Why the work is ordered the way it is

These measurements are why the profiling harness comes before the loader: every
later claim ("1080p60 native", "no stutters", "the translator is fast") has to be
a measurement rather than a hope, and the only way to make that measurement true
is to already be able to time a frame per phase — on the CPU and on the card —
before any of the title's code is involved.