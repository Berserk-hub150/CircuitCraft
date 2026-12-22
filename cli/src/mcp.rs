//! stdio only. Keep an isolated, generated project per connection.
//! No caller-supplied paths, circuit files, engine flags or raw SPICE.
use circuitcraft_core::*;
use serde_json::{json, Value};
use std::io::{BufRead, Write};

fn tools() -> Value {
    let empty = json!({"type":"object","properties":{},"additionalProperties":false});
    json!({"tools":[
        {"name":"design","description":"Replace the session draft with an E12 RC low-pass or high-pass (Hz/kHz/MHz), divider (5 V to 3.3 V), or half-wave rectifier.","inputSchema":{"type":"object","properties":{"prompt":{"type":"string","maxLength":2048}},"required":["prompt"],"additionalProperties":false}},
        {"name":"inspect","description":"Check the session schematic and PCB and read the generated SPICE netlist.","inputSchema":empty},
        {"name":"simulate","description":"Run ngspice on the draft. Measure cutoff, divider output or rectifier peak.","inputSchema":empty},
        {"name":"route","description":"Run bounded two-layer routing on the draft. Check remaining connections.","inputSchema":empty},
        {"name":"project","description":"Return the session draft as .cforge JSON for the user to save.","inputSchema":empty}
    ]})
}
fn call(draft: &mut Option<Sheet>, name: &str, args: &Value) -> Result<String, String> {
    let obj = args.as_object().ok_or("Expected arguments object")?;
    if name == "design" {
        let text = args["prompt"]
            .as_str()
            .filter(|s| s.len() <= 2048 && obj.len() == 1)
            .ok_or("Expected a single short prompt")?;
        let mut s = design::design(text)?;
        s.board.tracks.clear();
        s.board.vias.clear();
        let reply = format!("{}\n{}", s.title, s.notes);
        *draft = Some(s);
        return Ok(reply);
    }
    if !obj.is_empty() {
        return Err("Unexpected arguments".into());
    }
    let s = draft.as_mut().ok_or("Call design first")?;
    match name {
        "inspect" => Ok(format!(
            "{}\n{:?}\n{:?}",
            netlist(s)?,
            connect(s).issues,
            s.pcb_drc()
        )),
        "simulate" => design::verify(s, &find_engine()),
        "route" => {
            let report = s.autoroute(&RouteOptions::default())?;
            Ok(format!("{report:?}"))
        }
        "project" => s.to_json(),
        _ => Err("Unknown tool".into()),
    }
}
fn handle(draft: &mut Option<Sheet>, req: Value) -> Option<Value> {
    let id = &req["id"];
    let error = |code, msg: &str| {
        Some(json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":msg}}))
    };
    if req["jsonrpc"] != "2.0" || !req["method"].is_string() {
        return error(-32600, "Invalid request");
    }
    if req.get("id").is_none() {
        return None;
    }
    let params = &req["params"];
    let result = match req["method"].as_str()? {
        "initialize" => {
            let ver = match params["protocolVersion"].as_str() {
                Some(v @ ("2024-11-05" | "2025-03-26" | "2025-06-18")) => v,
                _ => "2025-11-25",
            };
            json!({"protocolVersion":ver,"capabilities":{"tools":{"listChanged":false}},"serverInfo":{"name":"circuitcraft","version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        "tools/list" => tools(),
        "tools/call" => {
            let Some(name) = params["name"].as_str() else {
                return error(-32602, "Missing name");
            };
            if !matches!(
                name,
                "design" | "inspect" | "simulate" | "route" | "project"
            ) {
                return error(-32602, "Unknown tool");
            }
            let res = call(draft, name, params.get("arguments").unwrap_or(&json!({})));
            json!({"isError":res.is_err(),"content":[{"type":"text","text":res.unwrap_or_else(|e|e)}]})
        }
        _ => return error(-32601, "Method not found"),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
pub fn serve() -> Result<(), String> {
    let mut draft = None;
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let response = match serde_json::from_str(&line) {
            Ok(req) => handle(&mut draft, req),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
            ),
        };
        if let Some(value) = response {
            writeln!(out, "{value}")
                .and_then(|_| out.flush())
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session() {
        let mut s = None;
        assert!(handle(
            &mut s,
            json!({"jsonrpc":"2.0","method":"notifications/initialized"})
        )
        .is_none());
        assert!(call(&mut s, "project", &json!({})).is_err());
        call(&mut s, "design", &json!({"prompt":"low pass 1 kHz"})).unwrap();
        assert!(call(&mut s, "simulate", &json!({"engine":"other"})).is_err());
        assert!(call(&mut s, "design", &json!({"prompt":"unknown"})).is_err());
        Sheet::from_json(&call(&mut s, "project", &json!({})).unwrap()).unwrap();
    }
}
