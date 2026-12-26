# Circuit gallery

Pick a schematic, open the linked project in CircuitCraft and compare your prediction with the exported netlist. These are simulation exercises. PCB previews are illustrations, not fabrication sign-off.

| Low-pass filter | Voltage divider |
| --- | --- |
| [![RC low-pass schematic](../examples/rc-lowpass/schematic.svg)](../examples/rc-lowpass.cforge) | [![Voltage divider schematic](../examples/voltage-divider/schematic.svg)](../examples/voltage-divider.cforge) |
| **1 kΩ · 1 µF** — Look for a −3 dB corner near 159 Hz. [Project](../examples/rc-lowpass.cforge) · [SPICE](../examples/rc-lowpass/circuit.cir) | **10 V · two 1 kΩ resistors** — Measure 5 V at the unloaded midpoint. [Project](../examples/voltage-divider.cforge) · [SPICE](../examples/voltage-divider/circuit.cir) |
| **Half-wave rectifier** | **Custom SMD footprint** |
| [![Rectifier schematic](../examples/half-wave-rectifier/schematic.svg)](../examples/half-wave-rectifier.cforge) | [![Custom footprint board](../examples/custom-smd-rc/board.svg)](../examples/custom-smd-rc.cforge) |
| **50 Hz · 100 µF** — Compare the charging peaks and discharge intervals. [Project](../examples/half-wave-rectifier.cforge) · [SPICE](../examples/half-wave-rectifier/circuit.cir) | **RC layout** — Compare the board and schematic with the first example. [Project](../examples/custom-smd-rc.cforge) · [SPICE](../examples/custom-smd-rc/circuit.cir) |

## Hierarchical divider

[![Hierarchical divider](../examples/hierarchical-divider/schematic.svg)](../examples/hierarchical-divider.cforge)

Follow the load through the [project](../examples/hierarchical-divider.cforge) and locate R_LOAD_R1 in the [flattened netlist](../examples/hierarchical-divider/circuit.cir).

## Community experiments

[Browse the worked examples](experiments/) or [claim an experiment](README.md). To propose your own design, submit a small original .cforge file, the expected simulation result, and a reviewable schematic in a separate PR for manual review.
