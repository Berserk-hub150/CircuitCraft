# Design assistant

## Try a circuit

Open [CircuitCraft.html](../demo/CircuitCraft.html) locally in a browser. Switch high-pass and low-pass, choose a frequency from 1 Hz to 1 MHz and press **Optimize R and C**. The graph uses the ideal unloaded first-order transfer function. Download the project and run an AC sweep in CircuitCraft to check it with ngspice.

For the other features, build this branch with stable Rust. The 0.3.1 release predates these changes.

```sh
cargo build --locked --workspace
cargo run --locked -p circuitcraft
```

Open **Design assistant · AI** in the left panel. Offline mode recognizes English and Italian keywords. Include units on each target. Only these templates and constraints are interpreted. Additional requirements in prose may be ignored.

| Prompt | What is optimized | Verification |
| --- | --- | --- |
| filtro passa basso 1 kHz | Minimum relative cutoff error | Interpolated AC crossing at 1/√2 |
| high-pass 500 Hz | Same search with R and C exchanged | AC crossing |
| partitore da 5 V a 3,3 V | Minimum output voltage error without a load | DC operating point |
| half-wave rectifier | Fixed 50 Hz teaching example | Peak transient VOUT |

The RC search tests 1,728 E12 pairs from 1 kΩ to 82 kΩ and 100 pF to 82 µF. Divider resistors range from 1 kΩ to 820 kΩ. These are nominal results. Check the displayed error, loading, ratings and tolerance before using any design. The selected engine runs in the background. If unavailable, the preview marks the result unverified.

Save your work first. **Apply preview** replaces the project with an unsaved copy. Undo with Ctrl+Z. **Repair preview** works offline on flat schematics. It renames duplicate or invalid designators and replaces invalid passive values with visible defaults. Verify those assumptions and any references in SPICE expressions. Run ERC again. Wiring, missing ground and unresolved connections need review.

### Model chat

Select **Model chat** and enter an available model ID. The client uses system curl and a Chat Completions compatible endpoint. The default URL is `https://api.openai.com/v1/chat/completions`. Provide `CIRCUITCRAFT_CHAT_KEY` through your environment for authenticated HTTPS. Use a provider-specific key and only configure a trusted URL. The last nine chat messages, including any simulation summaries in chat, are sent on each request. The project file is never attached. API usage may incur charges.

To use a local compatible server in PowerShell, start that server first, then run

```powershell
$env:CIRCUITCRAFT_CHAT_URL = "http://127.0.0.1:11434/v1/chat/completions"
cargo run --locked -p circuitcraft
```

Loopback HTTP uses no bearer token. Responses beginning with `DESIGN ` pass through the same bounded template parser. Other text stays in chat. Changing mode clears the transcript. Compatibility depends on the provider's API. No special access to any particular model is included.

## CLI and MCP

Put ngspice on PATH (ngspice_con.exe on Windows) or use the existing bundled engine layout. Use a fresh output path. The design command writes the project before running verification and reports a failure if the simulation fails.

```sh
cargo run -p circuitcraft-cli -- design "low-pass 1 kHz" filter.cforge
cargo run -p circuitcraft-cli -- repair filter.cforge repaired.cforge
cargo run -p circuitcraft-cli -- validate repaired.cforge
```

Configure a stdio MCP client with the absolute path to the built binary, adding .exe on Windows.

```json
{
  "mcpServers": {
    "circuitcraft": {
      "command": "/absolute/path/to/target/debug/circuitcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Call `design` with `{"prompt":"high-pass 2 kHz"}`, then `simulate`, `route`, `inspect` and `project` with empty arguments. Each connection owns one in-memory draft. A successful design replaces it and clears example copper for routing. Check remaining connections and diagnostics. Save the text returned by project as a .cforge file before disconnecting. No direct access to desktop state, arbitrary paths or raw netlists is exposed.

## Parts and KiCad

Expand **Part presets** for 48 resistance, capacitance, inductance and voltage-source choices. These use the existing symbols. Choose a preset and click the grid.

Select a schematic component and use **Import KiCad pads** or **Export selected pads to KiCad** in the file menu. The .kicad_mod converter exchanges numbered front SMD and plated through-hole pads with circular or rectangular copper and quarter turns. Numbers start at 1 and must match the SPICE pin order. Re-sync the PCB after import. Only pad geometry transfers. Graphics, mask overrides, models, board layouts and schematics are outside this converter. Export to a new file to preserve the original.

## Checks

Run `cargo test --workspace --locked` with curl installed. The model adapter test uses a loopback mock. For a live engine check, run the four prompts above via the CLI or MCP and inspect the reported VOUT or cutoff. The demo needs no server or build step.
