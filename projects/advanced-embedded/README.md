# RP2040 Advanced Embedded / Avionics Track

Central shared workspace: [SoC-Linux-Systems/projects/avionics-platform](../../../SoC-Linux-Systems/projects/avionics-platform)

**Target role:** Optional low-cost Cortex-M0+ dual-core and PIO state-machine practice target.

This directory is the target-specific entry point for the advanced-embedded /
avionics-platform labs. It is intentionally separate from the generic sensor
sensor/integration project set elsewhere in this repo.

## Boundary

Keep portable protocol, PAL and requirements-based logic in the central
`SoC-Linux-Systems/projects/avionics-platform` workspace. Put only target
startup, peripheral binding, pin/clock configuration, timing measurement and
hardware-specific evidence here. Do not copy the portable core into this repo
unless a deliberate shared-library import mechanism is introduced.

## Initial target work

- [ ] Implement a small dual-core mailbox or producer/consumer exercise.
- [ ] Study a minimal Cortex-M0+ context switch and compare it with Cortex-M33 work.
- [ ] Use PIO as a simple logic capture/generation peripheral for serial timing experiments.
- [ ] Reuse central PAL/ring-buffer concepts where the memory footprint allows.

## Evidence expected

Pico SDK build instructions, dual-core test output, PIO timing notes and logic captures.

## Done when

- the target binding builds without hiding warnings;
- the central host tests still pass;
- target behaviour is captured in a repeatable test or measurement log;
- limitations and electrical assumptions are written down.

## Test suites

This project includes its own Ceedling/Unity, standalone GCC, and Python
hardware-mock tests for GPIO debounce state machine. Run all three from this directory:

```sh
make test
```

Use `make test-ceedling`, `make test-gcc`, or `make test-python` to run one
layer. The hardware mock does not replace on-board HIL checks. See
[`tests/README.md`](tests/README.md) for scope and boundaries.
