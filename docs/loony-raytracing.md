# Ray tracing on the RT cores: what the title actually asks for

The measured state of goal 4, from the title's own files. Everything here was
read out of the dump on 2026-12-01 with this fork's own tools
(`victory inspect`, `victory title`, `victory census`), not from any other
project's write-up.

## The correction that changes the plan

The working assumption — inherited from the family's own notes — was that the
console's ray-tracing structures ship in a **proprietary node format** that a
decoder must turn into host structures, and that the layer must emulate the
console's one hardware node-test instruction. That is true of the *static*
structures in the title's data (64-byte box nodes with four children and 16-bit
float bounds, 128-byte box nodes with 32-bit float bounds, triangle nodes,
instance nodes — see [fork-ray-tracing.md](fork-ray-tracing.md)).

It is **not** true of the builder. `XboxBvhBuilder.dll`:

- is a real file in the dump (884,224 bytes, PE, `.xbld` section and all);
- is already mapped and answered by this fork — `victory run` logs
  `bound xboxbvhbuilder.dll: 9 hle, 48 host, 0 title, 0 missing`;
- speaks **standard D3D12**: it takes an `ID3D12Device11` and
  `ID3D12GraphicsCommandList4/6/8`, and its only console import is
  `d3d12_xs.dll!D3D12SerializeVersionedRootSignature` (plus
  `xmem.dll!XMemVirtualQuery`). It does not import a ray-tracing API of its own.

So the question "can the RT cores do this work?" has a measured answer: the
builder is *already* asking for D3D12 acceleration structures.

## The API the title gives the builder

`victory inspect XboxBvhBuilder.dll --exports` (12 exports; the title imports
7 of them):

| Export | Reads as |
|---|---|
| `XboxBvhBuilder::XboxBvhBuilder(ID3D12Device11*, bool)` | constructor |
| `XboxBvhBuilder::~XboxBvhBuilder()` | destructor |
| `BuildRaytracingAccelerationStructure(ID3D12GraphicsCommandList4*, const D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC*, UINT, const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_DESC*)` | **the standard build** |
| `BuildRaytracingAccelerationStructureBatched2X(ID3D12GraphicsCommandList6*, UINT, const D3D12XBOX_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_BATCHED_DESC2*)` | batched build |
| `CopyRaytracingAccelerationStructure(ID3D12GraphicsCommandList4*, uint64, uint64, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE)` | copy |
| `GetRaytracingAccelerationStructurePrebuildInfo(const D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS*, const D3D12XBOX_XDXR_STREAM_DESC*, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO*)` | sizes |
| `RehydrateRaytracingAccelerationStructureBatched2X(ID3D12GraphicsCommandList8*, UINT, const D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC*, const uint64*)` | rebuild from serialised data |
| `RehydrateRaytracingAccelerationStructureBatchedX(...)` | as above |
| `RehydrateRaytracingAccelerationStructureX(ID3D12Device11*, const D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC*)` | as above |
| `Set64BitMortonCodes(bool)` | build order |
| `ValidateRehydrateAccelerationStructureBuildDesc(...)` / `CpuValidateResultX(...)` | validation |

Four of those (the plain `BuildRaytracingAccelerationStructure`, the `Copy`,
`GetRaytracingAccelerationStructurePrebuildInfo`, and the ctor/dtor) are the
**host's own D3D12 API**. A build description of that shape contains the
geometry: `D3D12_RAYTRACING_GEOMETRY_DESC` with vertex and index buffers, or
procedural AABBs. The card's RT cores build from exactly that.

The ones that are *not* standard are the console's extensions, and they are the
actual work:

| Extension | What it is | What it would take |
|---|---|---|
| `...Batched2X` | build N structures in one recorded batch | N host builds in the same command list |
| `Rehydrate...X` | rebuild structures from serialised data | serialise/deserialise, or a from-geometry rebuild |
| `D3D12XBOX_XDXR_STREAM_DESC` (in prebuild info) | console stream-layout descriptor | its layout, measured from a run |
| `Set64BitMortonCodes` | the order structures are built in | a sort, or the driver's own |
| `Validate...` / `CpuValidate...` | validation paths | may not be needed at all |

## What that means for goal 4

The goal is no longer "decode the console's ray-tracing data" as a single
monster task. It is:

1. **The static world's structures** — pre-built in the title's data, in the
   console's node format, inside the dump's `pack\*_bvh4` archives (7.73 GB in
   `core_bvh4` alone). A decoder that walks those nodes and emits the geometry
   they carry. This part *is* the node-format work the family describes.

   And the container they sit in is **not the problem it was assumed to be** —
   see below.
2. **The dynamic structures** — built every frame by `XboxBvhBuilder` through
   the standard build description, plus the console's batched and rehydrate
   extensions. This part is *translation of the extensions*, not decoding.

The measurement that says how much each part costs does not exist yet: a run with
`VICTORY_BVH_BUILDER=1` on a machine with the RAM for it, with `VICTORY_MARKS=1`
and a PIX/Nsight capture, recording what the builder is asked to build and when.

## The container the BVH data sits in

The family's note is that the title's data is in sealed, encrypted archives, so
the static structures were out of reach. Three measurements of the dump's own
archives say the container is not encrypted:

**1. The headers are plain.** The first 32 bytes of three archives:

```
shaders.rpf     39 46 50 52 40 86 00 00 20 86 00 00 a0 00 00 00  f9 e3 31 0d 67 3e b3 ef  00 7a 04 00 50 01 00 00
core_bvh4.rpf   39 46 50 52 00 fe 00 00 c0 cb 00 00 f0 1b 01 00  1c b3 7f ff f0 66 0c 56  00 7a 04 00 50 01 00 00
levels.rpf      39 46 50 52 70 b0 01 00 40 5f 01 00 e0 d2 01 00  90 0e 68 e1 c6 7a a2 18  00 7a 04 00 50 01 00 00
```

`39 46 50 52` is `9FPR` in all three; bytes 24 to 31 are identical
(`00 7a 04 00 50 01 00 00`); the only per-archive difference is 8 bytes at
offset 16, which is what an identifier or a checksum looks like, not a key.

**2. Entries are zlib-compressed, and the fork already has the codec.** In the
first 32 MB of `shaders.rpf` there are no shader containers and **1,363
zlib stream headers** (`78 9c`). Two of those streams inflate cleanly with .NET's
deflate: at file offset 229,385 (588 bytes) and 261,000 (1,921 bytes).

**3. The inflated data carries names.** The 1,921-byte stream's text has long
runs of ASCII with repeated path fragments (`nrgK`, `nr`, and a long stretch of
printable characters). A zlib stream of 1,921 bytes decompressing to something
with repeated path-like strings is what a table of contents looks like.

So: **RPF9 is a compressed container, not an encrypted one**, and reading it needs
a deflate — which this fork already depends on (`zlib-rs`) — not a key.

**Where this stops, and why.** This fork's asset policy
([asset-policy.md](asset-policy.md)) says it does not unpack the title's
archives. That policy was written on the assumption that they were sealed, and
this measurement says the assumption was wrong for at least the container part.
The two questions are for the owner, not for an agent:

1. **Is an RPF9 reader in scope?** It unlocks goal 4's static half (the BVH data),
   and also textures and level data, so it is a bigger decision than one goal.
2. **If it is**, the format work is bounded: parse the 32-byte header, find and
   inflate the TOC (the streams above), walk the entries, then decode the console
   BVH node format over the geometry the entries carry. Nothing in that list is
   decryption.

**Not measured:** the TOC's layout past the first inflated stream, how the 32-byte
header's counts map onto it, which entries in `core_bvh4.rpf` are compressed, and
the BVH node format itself. The shader scanner skipped `core_bvh4.rpf` for size
(its limit is 2 GiB), so the archive's own contents have never been read by this
fork's tools.

## What is measured here, and what is not

**Measured:** the DLL's identity, its 12 exports demangled, its imports, that
this fork already binds it with nothing missing, and that no ray-tracing API
other than D3D12 is involved.

**Measured also — and it changes the next step:** the layer's command-list table
(`crates/victory-gpu/src/list.rs`, `list_table`, 160 slots) fills **64** of them.
Every other slot, including anything at or after the `ID3D12GraphicsCommandList4`
methods, is a `missing` entry that logs and returns `E_NOTIMPL`
(`crates/victory-gpu/src/object.rs`):

```
WARN victory_gpu::object: method not implemented
     object = "ID3D12GraphicsCommandList6", slot = 0x..., caller = XboxBvhBuilder.dll+0x...
```

That log names the *caller's module and offset*, which makes it the measurement
that was assumed to be missing: **a run with `VICTORY_BVH_BUILDER=1` on a machine
with the RAM for it will say, on the very first call, whether the title's builder
asks the layer for `BuildRaytracingAccelerationStructure` at all.** Until then
nobody knows, because the layer has never been asked.

The implementation path follows from the same fact, and is not a research
project:

1. Fill the three `ID3D12GraphicsCommandList4` slots in `list_table`
   (build, emit postbuild info, copy) with functions that read the console's
   build description out of title memory and record the equivalent call on the
   host's command list.
2. The memory bridge: the description, and the geometry it points at, live at
   console addresses. The layer already copies such data for its other paths
   (`host::copy_mapped` and the mapped-memory probe used by the BVH trace).
3. Then the console's own builder DLL builds acceleration structures **on the
   RT cores**, because the host's D3D12 does the building, not translated shader
   code.

**Not measured:** the size and frequency of the structures, the batch counts, the
console stream descriptor's layout, and what any of it costs per frame. All four
need a run. This machine has 15.8 GB of RAM where the family's requirement is
32 GB, so the run is not one it can do.

**Not claimed:** that the RT cores will be faster. The claim to test is that they
*could* do the work, because the builder already asks for it in the host's own
terms — and that the emulated-instruction path the rest of the family runs is a
choice, not a necessity.