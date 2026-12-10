# Compressed Mesh Profile v1

This is the canonical byte profile of the Bunny compressed mesh format, version 1, read by `decode_compressed_mesh` in `bunny-codec` and written by the encoder described in [`README.md`](README.md). It began as the v0.4.0 decoder work (PR #105), and the original delivery note is still readable with `git show b0d82a4:docs/goalposts/v0.4.0-gp3.md`.

## Purpose

A Bunny-native compressed byte profile reconstructs validated quantized mesh records without depending on OBJ, PLY, glTF, STL, or other external format semantics. The rest of this page defines the byte layout, the allocation contract and the error model that make a stream canonical.

## Non-goals

Profile v1 is deliberately narrow. These items are out of scope:

* New OBJ, PLY, glTF, STL, and other external format profiles remain out of scope.
* Transform, animation, material, texture, and scene graph semantics remain future work.
* The decoder's zero-copy parser claims for external formats must remain intact.
* Typed slice borrowing over arbitrary input bytes is not claimed. Rust cannot safely reinterpret arbitrary `&[u8]` as `&[QuantizedVertex]` or triangle slices without `unsafe`, and this repository forbids unsafe code.
* Profile version 1 omits checksums. Content verification remains the responsibility of `bunny-mesh` hashing over decoded records and bounds.

Anything outside this list is not promised by profile v1.

## Canonical byte profile

A stream is a 76-byte header, a vertex payload and a triangle payload, in that order, and it decodes into existing `bunny-mesh` record types through checked accessors. All integer fields are little-endian. Table 1 gives the header and the two payload sections.

| Offset | Size | Field | Rule |
| ---: | ---: | --- | --- |
| 0 | 8 | Magic | ASCII `BUNNYQZ!` |
| 8 | 1 | Version | `1` |
| 9 | 1 | Index width | `16` or `32` |
| 10 | 2 | Flags | Must be `0` |
| 12 | 4 | Vertex count | `1..=1_000_000` |
| 16 | 4 | Triangle count | `1..=1_000_000` |
| 20 | 8 | Payload length | Must equal canonical payload size |
| 28 | 48 | Bounds | Six Q32.32 raw `i64` values: min xyz, max xyz |
| 76 | N | Vertex payload | `vertex_count * 6` bytes |
| 76 + N | M | Triangle payload | `triangle_count * stride(index_width)` bytes |

_Table 1. The canonical byte layout of profile v1. N is the vertex payload size and M the triangle payload size; the decoder rejects any stream whose payload length differs from the canonical size._

The vertex payload stores each quantized vertex as three little-endian `u16` values: `x`, `y`, and `z`.

The triangle payload stores each face as either:

* Width 16: three little-endian `u16` vertex indices.
* Width 32: three little-endian `u32` vertex indices.

For width 16, `vertex_count` must be at most `65_536`, because no `u16` index can address vertices beyond that range. For both widths, every decoded triangle index must be `< vertex_count`.

Bounds use `FixedAabb3::try_new`; inverted min/max bounds are rejected. Flat axes are permitted because existing quantization helpers already define deterministic behavior for zero-span axes. A stream that breaks any rule in this section is rejected with one of the canonical errors below.

## Allocation contract

The accepted decode path performs zero heap allocations after warm-up, because the decoder borrows from the caller's bytes instead of copying them. `decode_compressed_mesh` returns a borrowed `CompressedMesh<'_>` view. The view borrows the vertex and triangle byte sections from the caller-owned input, validates all indices before returning, and exposes typed `bunny-mesh` records through checked accessors.

The native test `parsers_allocate_zero_times_after_warm_up` in `crates/bunny-codec/tests/ply_allocation_tests.rs` witnesses the zero-allocation claim for `decode_compressed_mesh`. The decoder deliberately does not expose typed slices, because doing that over arbitrary byte input would require `unsafe`. In short, the decoder borrows, validates every index up front, and hands back checked accessors instead of typed slices.

## Canonical errors

Every rejection maps to one variant of the public error type. The public error model is:

* `InvalidMagic`
* `UnsupportedVersion`
* `UnsupportedFlags`
* `InvalidIndexWidth`
* `InvalidCount`
* `InvalidBounds`
* `InvalidPayloadLength`
* `PayloadTooShort`
* `TrailingData`
* `IndexOutOfBounds`
* `IntegerOverflow`

The malformed-input corpus covers every public error variant except `IntegerOverflow`. No decoder test asserts it: the `u64::MAX` payload-length case in `crates/bunny-codec/tests/compressed_tests.rs` is rejected earlier as `InvalidPayloadLength`, so the offset arithmetic that raises `IntegerOverflow` has no direct witness yet.

Until a test reaches it, treat `IntegerOverflow` as specified but unwitnessed.
