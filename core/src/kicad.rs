//! KiCad library pad geometry. Reject geometry we cannot represent.
use crate::{FootprintDefinition, Mm, PadSpec};

#[derive(Default)]
struct Node {
    atoms: Vec<String>,
    children: Vec<Node>,
}
impl Node {
    fn at(&self, i: usize) -> Result<&str, String> {
        self.atoms
            .get(i)
            .map(String::as_str)
            .ok_or("Missing KiCad field".into())
    }
    fn num(&self, i: usize) -> Result<f64, String> {
        self.at(i)?.parse().map_err(|_| "Invalid dimension".into())
    }
    fn get(&self, key: &str) -> Result<&Self, String> {
        self.children
            .iter()
            .find(|c| c.at(0) == Ok(key))
            .ok_or_else(|| format!("Missing {key}"))
    }
    fn xy(&self) -> Result<Mm, String> {
        Ok(Mm::new(self.num(1)?, self.num(2)?))
    }
}

fn read_node(
    input: &mut std::iter::Peekable<std::str::Chars<'_>>,
    depth: u8,
) -> Result<Node, String> {
    if depth > 64 {
        return Err("KiCad nesting too deep".into());
    }
    let mut node = Node::default();
    while let Some(c) = input.next() {
        match c {
            '(' => node.children.push(read_node(input, depth + 1)?),
            ')' => return Ok(node),
            '"' => {
                let mut s = String::new();
                loop {
                    match input.next().ok_or("Unclosed string")? {
                        '"' => break,
                        '\\' => s.push(input.next().ok_or("Invalid escape")?),
                        c => s.push(c),
                    }
                }
                node.atoms.push(s)
            }
            c if c.is_whitespace() => (),
            _ => {
                let mut s = c.to_string();
                while let Some(c) =
                    input.next_if(|c| !c.is_whitespace() && !matches!(c, '(' | ')' | '"'))
                {
                    s.push(c)
                }
                node.atoms.push(s);
            }
        }
    }
    Err("Unclosed KiCad expression".into())
}
impl FootprintDefinition {
    pub fn from_kicad(text: &str) -> Result<Self, String> {
        if text.len() > 2_000_000 {
            return Err("Footprint exceeds 2 MB".into());
        }
        let mut input = text
            .trim()
            .strip_prefix('(')
            .ok_or("Expected KiCad footprint")?
            .chars()
            .peekable();
        let root = read_node(&mut input, 0)?;
        if input.next().is_some()
            || root.at(0)? != "footprint"
            || root.get("layer")?.at(1)? != "F.Cu"
        {
            return Err("Expected one front-side KiCad footprint".into());
        }
        let mut pads = std::collections::BTreeMap::new();
        for p in root.children.iter().filter(|n| n.at(0) == Ok("pad")) {
            let number: usize = p.at(1)?.parse().map_err(|_| "Use numbered pads")?;
            let layers = p.get("layers")?;
            let drill = match p.at(2)? {
                "smd" if layers.at(1)? == "F.Cu" && p.get("drill").is_err() => 0.,
                "thru_hole" if layers.at(1)? == "*.Cu" => {
                    let hole = p.get("drill")?;
                    if !hole.children.is_empty() || hole.atoms.len() != 2 || hole.num(1)? <= 0. {
                        return Err("Expected a centered round drill".into());
                    }
                    hole.num(1)?
                }
                _ => return Err("Only front SMD and plated through holes supported".into()),
            };
            let rectangular = match p.at(3)? {
                "rect" => true,
                "circle" => false,
                _ => return Err("Expected circle or rect pads".into()),
            };
            let at = p.get("at")?;
            let mut size = p.get("size")?.xy()?;
            if at.atoms.len() > 3 {
                let angle = at.num(3)?.rem_euclid(360.);
                if angle == 90. || angle == 270. {
                    std::mem::swap(&mut size.x, &mut size.y)
                } else if angle != 0. && angle != 180. {
                    return Err("Only quarter turns supported".into());
                }
            }
            if pads
                .insert(
                    number,
                    PadSpec {
                        at: at.xy()?,
                        size,
                        rectangular,
                        drill,
                    },
                )
                .is_some()
            {
                return Err("Repeated pad number".into());
            }
        }
        if pads.keys().copied().ne(1..=pads.len()) {
            return Err("Pad numbers must start at 1 without gaps".into());
        }
        let f = Self {
            name: root.at(1)?.to_string(),
            pads: pads.into_values().collect(),
        };
        f.validate()?;
        Ok(f)
    }

    pub fn to_kicad(&self) -> Result<String, String> {
        self.validate()?;
        if self.name.chars().any(char::is_control) {
            return Err("Invalid footprint name".into());
        }
        let mut out = format!(
            "(footprint {:?} (version 20221018) (generator circuitcraft)\n  (layer \"F.Cu\")\n",
            self.name
        );
        for (i, p) in self.pads.iter().enumerate() {
            let (kind, drill, layers) = if p.drill > 0. {
                (
                    "thru_hole",
                    format!(" (drill {})", p.drill),
                    "\"*.Cu\" \"*.Mask\"",
                )
            } else {
                ("smd", String::new(), "\"F.Cu\" \"F.Paste\" \"F.Mask\"")
            };
            let shape = if p.rectangular { "rect" } else { "circle" };
            out.push_str(&format!(
                "  (pad \"{}\" {kind} {shape} (at {} {}) (size {} {}){drill} (layers {layers}))\n",
                i + 1,
                p.at.x,
                p.at.y,
                p.size.x,
                p.size.y
            ));
        }
        Ok(out + ")\n")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exchange() {
        let src = r#"(footprint "Example (2)" (layer "F.Cu")
        (pad "2" smd rect (at 2 0 90)(size 1 2)(layers "F.Cu" "F.Mask"))
        (pad "1" thru_hole circle (at -2 0)(size 2 2)(drill 1)(layers "*.Cu" "*.Mask")))"#;
        let f = FootprintDefinition::from_kicad(src).unwrap();
        assert_eq!(f.pads[1].size, Mm::new(2., 1.));
        assert_eq!(
            FootprintDefinition::from_kicad(&f.to_kicad().unwrap()).unwrap(),
            f
        );
        for bad in [
            src.replace("rect", "oval"),
            src.replace("90", "45"),
            src.replace("\"2\"", "\"1\""),
            src.replace("drill 1", "drill 3"),
        ] {
            assert!(FootprintDefinition::from_kicad(&bad).is_err())
        }
    }
}
