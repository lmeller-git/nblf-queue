# Version 0.4.1

- [FIXED] The crate now also compiles with `--cfg loom`, `--cfg shuttle` or `--cfg echeneis` under non test runs.
- [FIXED] `--cfg loom` builds on targets with native 128 bit atomics.

# Version 0.4.0

- [CHANGED] `StaticQueue::new` and `StaticQueue::with_slot` are now `const`.
- [REMOVED] [BREAKING] `AsPackedValue::is_rt_safe`. Implementations of `encode` now panic for values not reconstructable from `MIN_BIT_WIDTH` bits.
- [CHANGED] feature `unsafe-ptr48`: each pointer is now checked when pushed, instead of one heuristic check on construction.

# Version 0.3.1

- [DOC] Updated docs regarding blocking and relaxation behaviour of resize.
- [DOC] Updates constructor docs and panic messages.
- [FIXED] [BREAKING] Unsound sync bounds on slots and pools allowed sending !Send items between threads.
- [FIXED] features `std` and `atomic-fallback` no longer pull in `mpmc-resize` (and thus `alloc`, in the case of `atomic-fallback`) without feature `dynamic`.

# Version 0.3.0

- [ADDED] [BREAKING] feature `unsafe-ptr48`, tagged 64 bit pointers are now opt-in.
- [FIXED] Changed semantics of `DynamicQueue` to properly exhibit `k-FIFO` ordering and `empty-linearizabilty`.
- [FIXED] empty-linearizabilty violations in `DynamicQueue`, introduced in `0.2.1`.
- [FIXED] potential use-after-free in `DynamicQueue` during epoch reclamation.

