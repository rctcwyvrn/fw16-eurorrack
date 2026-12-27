# RackKit processors can be patched together inside one Rust program, though its docs only show one processor per firmware

The C interface (`cargo rackkit ffi`) exports one processor per static library, and the browser chain carries only
audio and MIDI. In Rust, `Processor` is an ordinary trait: build an `AudioBlock` with `AudioBlock::new`, attach
per-sample CV with `with_cv_signals`, and call `process_block`.

- RackKit has no CV *output* type. Use an extra output channel (`ChannelLayout::new(0, 2)`) and feed that buffer to
  the next module as `Signal::samples`.
- CV signals are matched to `CvInput` fields by index, in declaration order.
- `Processor` has associated types and constants, so a rack needs its own type-erased wrapper around it.
- Checked 2026-12-27 on the host with rackkit-core 0.1.1 (source, osc, VCA patched by CV). Not checked on a Daisy.
