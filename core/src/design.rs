//! Deterministic design tools shared by the desktop and MCP.
use crate::*;
use std::collections::HashSet;
use std::f64::consts::TAU;

pub const E12: [f64; 12] = [1., 1.2, 1.5, 1.8, 2.2, 2.7, 3.3, 3.9, 4.7, 5.6, 6.8, 8.2];
fn series(lo: i32, hi: i32) -> impl Iterator<Item = f64> {
    (lo..=hi).flat_map(|d| {
        E12.map(|n| {
            if d >= 0 {
                (n * 10f64.powi(d)).round()
            } else {
                n * 10f64.powi(d)
            }
        })
    })
}

fn quantity(text: &str, unit: &str) -> Result<Vec<f64>, String> {
    let mut values = vec![];
    for (i, _) in text.match_indices(unit) {
        let s = text[..i].trim_end();
        let (s, m) = if unit == "hz" && s.ends_with('k') {
            (&s[..s.len() - 1], 1e3)
        } else if unit == "hz" && s.ends_with('m') {
            (&s[..s.len() - 1], 1e6)
        } else {
            (s, 1.)
        };
        let token = s
            .trim_end()
            .rsplit(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | ',' | '-' | '+'))
            .next()
            .unwrap_or("");
        if token.chars().any(|c| c.is_ascii_digit()) {
            let n = token
                .replace(',', ".")
                .parse::<f64>()
                .map_err(|_| "Invalid number")?
                * m;
            if !n.is_finite() || n <= 0. {
                return Err("Use positive values".into());
            }
            values.push(n);
        }
    }
    Ok(values)
}

pub fn design(prompt: &str) -> Result<Sheet, String> {
    let p = prompt.to_lowercase().replace(['-', '‐', '‑'], " ");
    let low = p.contains("low pass")
        || p.contains("lowpass")
        || p.contains("passa basso")
        || p.contains("passabasso");
    let high = p.contains("high pass")
        || p.contains("highpass")
        || p.contains("passa alto")
        || p.contains("passaalto");
    let divider = p.contains("divider") || p.contains("partitore");
    let rect = p.contains("rectifier") || p.contains("raddrizzatore");
    if [low, high, divider, rect]
        .into_iter()
        .filter(|x| *x)
        .count()
        != 1
    {
        return Err("Choose one: RC low-pass 1 kHz, RC high-pass 2 kHz, divider 5 V to 3.3 V, half-wave rectifier.".into());
    }
    if rect {
        if p.contains("bridge") || p.contains("ponte") || p.contains("full") {
            return Err("Only half-wave rectification is supported".into());
        }
        return Ok(Sheet::rectifier());
    }
    let mut s = Sheet::divider();
    if divider {
        let v = quantity(&prompt.to_lowercase(), "v")?;
        let (vin, vout) = match v.as_slice() {
            [] if !p.chars().any(|c| c.is_ascii_digit()) => (10., 5.),
            [a, b] if a > b && *a <= 100. => (*a, *b),
            _ => return Err("Expected e.g. divider 5 V to 3.3 V (Vin > Vout, up to 100 V)".into()),
        };
        let output = |a: f64, b: f64| vin * b / (a + b);
        let mut best = (f64::INFINITY, 0., 0.);
        for a in series(3, 5) {
            for b in series(3, 5) {
                let err = (output(a, b) - vout).abs();
                if err < best.0 {
                    best = (err, a, b)
                }
            }
        }
        let (_, a, b) = best;
        s.components[0].value = format!("DC {vin} AC 1");
        s.components[1].value = format!("{a}");
        s.components[2].value = format!("{b}");
        s.title = format!("Divider {vin} V to {:.5} V", output(a, b));
        s.notes = format!(
            "Target {vout} V, unloaded E12 estimate {:.6} V (R1 {a} ohm, R2 {b} ohm).",
            output(a, b)
        );
        return Ok(s);
    }
    let hz = quantity(&prompt.to_lowercase(), "hz")?;
    let target = match hz.as_slice() {
        [] if !p.contains("hz") && !p.chars().any(|c| c.is_ascii_digit()) => 1000.,
        [n] if (1.0..=1e6).contains(n) => *n,
        _ => return Err("Specify one cutoff from 1 Hz to 1 MHz".into()),
    };
    let mut best = (f64::INFINITY, 0., 0.);
    for r in series(3, 4) {
        for c in series(-10, -5) {
            let err = (1. / (TAU * r * c * target) - 1.).abs();
            if err < best.0 {
                best = (err, r, c)
            }
        }
    }
    let (_, r, c) = best;
    let fc = 1. / (TAU * r * c);
    let ri = if high { 2 } else { 1 };
    let ci = 3 - ri;
    s.components[ri].value = format!("{r}");
    s.components[ri].reference = "R1".into();
    s.components[ci].kind = Kind::Capacitor;
    s.components[ci].reference = "C1".into();
    s.components[ci].value = format!("{c:.2e}");
    s.components[0].value = "DC 0 AC 1 PULSE(0 1 0 1n 1n 1 2)".into();
    s.title = format!("RC {}-pass · {fc:.3} Hz", if high { "high" } else { "low" });
    s.notes=format!("E12 search for {target} Hz: R1 {r} ohm, C1 {c:.2e} F. Ideal cutoff {fc:.4} Hz ({:.3}% error). Unloaded, nominal values.",best.0*100.);
    s.try_sync_board()?;
    netlist(&s)?;
    Ok(s)
}

/// Only repair deterministic ERC violations. Never infer wiring or ground.
pub fn repair(s: &mut Sheet) -> Result<Vec<String>, String> {
    if s.raw_mode || !s.children.is_empty() {
        return Err("Repair supports flat graphical projects".into());
    }
    let mut reserved: HashSet<_> = s
        .components
        .iter()
        .map(|c| c.reference.to_lowercase())
        .collect();
    let mut seen = HashSet::new();
    let mut changes = vec![];
    for c in &mut s.components {
        let prefix = c.kind.prefix();
        if !valid_node(&c.reference)
            || !c.reference.starts_with(prefix)
            || !seen.insert(c.reference.to_lowercase())
        {
            let name = (1..)
                .map(|i| format!("{prefix}{i}"))
                .find(|r| reserved.insert(r.to_lowercase()))
                .unwrap();
            changes.push(format!("{} → {name}", c.reference));
            c.reference = name;
        }
        if matches!(c.kind, Kind::Resistor | Kind::Capacitor | Kind::Inductor)
            && !c.value.trim().starts_with('{')
            && !matches!(parse_value(&c.value),Ok(n) if n>0.)
        {
            changes.push(format!(
                "{}: {} → {} (default)",
                c.reference,
                c.value,
                c.kind.default_value()
            ));
            c.value = c.kind.default_value().into();
        }
    }
    for f in &mut s.board.footprints {
        if let Some(c) = s.components.iter().find(|c| c.id == f.component_id) {
            f.reference.clone_from(&c.reference)
        }
    }
    Ok(changes)
}

/// Verification for the built-in three families. Never pass model text to SPICE.
pub fn verify(s: &Sheet, engine: &std::path::Path) -> Result<String, String> {
    let ac = s.components.len() == 3 && s.components.iter().any(|c| c.kind == Kind::Capacitor);
    let analysis = if ac {
        Analysis::Ac {
            start: 0.1,
            stop: 1e7,
            points_per_decade: 100,
        }
    } else if s.components.iter().any(|c| c.kind == Kind::Diode) {
        Analysis::Transient {
            step: 1e-4,
            stop: 0.2,
            uic: false,
        }
    } else {
        Analysis::OperatingPoint
    };
    let sim = run_spice(&netlist(s)?, &analysis, engine, None)?;
    let v = sim.trace("v(vout)").ok_or("Missing VOUT")?;
    if ac {
        let target = std::f64::consts::FRAC_1_SQRT_2;
        for i in 1..sim.axis.len() {
            let (a, b) = (v.magnitude(i - 1), v.magnitude(i));
            if a != b && (a - target) * (b - target) <= 0. {
                let fc = sim.axis[i - 1] + (target - a) / (b - a) * (sim.axis[i] - sim.axis[i - 1]);
                return Ok(format!(
                    "ngspice: -3.01 dB at {fc:.5} Hz ({} samples)",
                    sim.axis.len()
                ));
            }
        }
        Err("No cutoff in sweep".into())
    } else {
        let peak = v
            .real
            .iter()
            .copied()
            .reduce(f64::max)
            .ok_or("No samples")?;
        Ok(format!(
            "ngspice: maximum VOUT {peak:.6} V ({} samples)",
            sim.axis.len()
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn designs() {
        for p in [
            "filtro passa-basso da 1 kHz",
            "high pass 2.5kHz",
            "partitore da 5V a 3,3 V",
            "half-wave rectifier",
        ] {
            let s = design(p).unwrap();
            netlist(&s).unwrap();
            Sheet::from_json(&s.to_json().unwrap()).unwrap();
        }
        assert_eq!(
            design("passa alto 1 kHz").unwrap().components[1].kind,
            Kind::Capacitor
        );
        for p in [
            "high pass -1 Hz",
            "low-pass 0 hz",
            "divider 3V to 9V",
            "motor",
            "high-pass low-pass",
        ] {
            assert!(design(p).is_err())
        }
    }
    #[test]
    fn repair_is_idempotent() {
        let mut s = Sheet::divider();
        s.components[2].reference = "R1".into();
        s.components[1].value = "-1".into();
        assert_eq!(repair(&mut s).unwrap().len(), 2);
        netlist(&s).unwrap();
        assert!(repair(&mut s).unwrap().is_empty());
    }
}
