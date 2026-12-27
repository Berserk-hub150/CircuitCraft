# CircuitCraft quick start

Extract the entire Windows ZIP and open **windows/circuitcraft.exe**. If your package includes **Start-CircuitCraft.bat**, you can also use that launcher. Keep the ngspice engine alongside the application. Press **F5** for the frequency response of the initial RC filter. **Examples** includes a divider and a rectifier.

For the standalone linear circuit editor, open **CircuitCraft.html** from the Windows build or the [web directory](web/CircuitCraft.html). Download the file first. Use **New** for an empty project. Add components, select two terminals to connect them and ground a pin with **Ground pin**. Use **Save .cforge** for a durable copy. Open the saved file in the desktop app for ngspice verification and PCB layout.

## Desktop schematic

- Choose **File → New empty schematic**. Select a component and place it on the grid.
- **R** rotates a component. Select a part to edit its value, model, parameters and footprint.
- **W** draws wires and **Esc** finishes wiring. Use **G** for ground, **J** for a junction and **L** for a net label.
- Reconnect wires after moving or rotating a symbol.
- Select an analysis and press **Run**. Linear DC uses the built-in Rust solver.
- **Ctrl+S** saves. **Ctrl+Z** and **Ctrl+Y** undo and redo changes.
- See [Design assistant](docs/DESIGN_ASSISTANT.md) for generation, repair, chat and MCP.

## PCB workflow

1. Choose **Synchronize from schematic** to update footprints and nets.
2. Start a route at a pad to select its net. Choose **Top**, **Bottom** or **Via**.
3. **Run design rule check** reports shorts, clearance issues and missing connections.
4. **Route unrouted connections** uses a two-layer autorouter with optional vias. Cancel the router to stop or undo to restore the previous routing.
5. In **PCB 3D**, drag to orbit, scroll to zoom and middle-drag to pan. Select Top, Bottom or Isometric. Export OBJ for review in millimetres. Component bodies are approximate.
6. **File → Export Gerber + drills** writes fabrication files. Check dimensions and pin assignments against the actual datasheet before production.

## Models and analysis

Use the SPICE workspace for model cards, parameters, subcircuits and include directories. Importing a netlist keeps the source as text. Check the source selector before running. The project saves geometry, models, the netlist, include path and notes. Analysis settings belong to the session.

- Under **Waveforms → Component parameter sweep**, choose R1, enter `500,1k,2k` and run the sweep.
- Use VOUT and V1 for noise analysis. Signal math supports differences, ratios and products.
- Edit custom pads on the selected schematic component and synchronize the PCB again.
- Export BOM, measurements, sweep data, placement coordinates, SPICE and SVG from the File menu.
- Try **Examples → Hierarchical divider**. In the parent page, use **Add port binding** to map a child label to a parent net. Save and simulate the whole hierarchy.

See [Advanced features](docs/ADVANCED_FEATURES.md) and [Engineering workflows](docs/ENGINEERING_WORKFLOWS.md) for details. To test the packaged Windows engine from a source checkout, run `.\scripts\Test-Windows-Engine.ps1` in PowerShell.

The library uses generic parts. Copper pours, push-and-shove routing, manufacturer STEP models, full KiCad and Altium project exchange and MCU co-simulation are outside the current scope.
