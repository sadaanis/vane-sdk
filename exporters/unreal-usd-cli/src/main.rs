//! Unreal Engine ASCII OpenUSD (`.usda`) -> `vane-scene.json` scene converter.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// Canonical Vane entity descriptor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsdVaneEntity {
    /// USD prim name.
    pub name: String,
    /// Prim schema (`"Xform"`, `"Mesh"`, etc.).
    pub kind: String,
    /// Translation `[x, y, z]` converted to Y-up meters (`1 USD cm = 0.01 m` or raw meters).
    pub position: [f32; 3],
}

/// Top-level exported `vane-scene.json` document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsdVaneScene {
    /// Exporter identifier.
    pub exporter: String,
    /// Exported prim entities.
    pub entities: Vec<UsdVaneEntity>,
}

/// Parses OpenUSD `.usda` `def Xform|Mesh` blocks and `xformOp:translate` attributes.
#[must_use]
pub fn parse_usda_scene(usda_src: &str) -> UsdVaneScene {
    let mut entities = Vec::new();
    let mut current: Option<UsdVaneEntity> = None;

    for raw in usda_src.lines() {
        let line = raw.trim();
        if line.starts_with("def ") && line.contains('"') {
            if let Some(ent) = current.take() {
                entities.push(ent);
            }
            let parts: Vec<&str> = line.split('"').collect();
            let kind = parts[0]
                .trim_start_matches("def ")
                .trim()
                .to_owned();
            let name = parts.get(1).copied().unwrap_or("Prim").to_owned();
            current = Some(UsdVaneEntity {
                name,
                kind,
                position: [0.0, 0.0, 0.0],
            });
        } else if let Some(ent) = current.as_mut()
            && line.contains("xformOp:translate")
            && let Some(start) = line.find('(')
            && let Some(end) = line.rfind(')')
        {
            let coords: Vec<f32> = line[start + 1..end]
                .split(',')
                .filter_map(|s| s.trim().parse::<f32>().ok())
                .collect();
            if coords.len() == 3 {
                ent.position = [coords[0], coords[1], coords[2]];
            }
        }
    }
    if let Some(ent) = current.take() {
        entities.push(ent);
    }

    UsdVaneScene {
        exporter: "unreal-usd-cli".to_owned(),
        entities,
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        bail!("usage: vane-unreal-usd-cli <scene.usda> <out.vane-scene.json>");
    }
    let src = fs::read_to_string(&args[1])
        .with_context(|| format!("failed reading {}", args[1]))?;
    let json = serde_json::to_string_pretty(&parse_usda_scene(&src))?;
    fs::write(PathBuf::from(&args[2]), json)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_usda_xforms_into_vane_scene() {
        let usda = r#"
#usda 1.0
def Xform "OrbitalStation" {
    double3 xformOp:translate = (0, 240.0, -50.0)
    def Mesh "DockingRing" {
        double3 xformOp:translate = (12.0, 0.0, 4.5)
    }
}
"#;
        let scene = parse_usda_scene(usda);
        assert_eq!(scene.entities.len(), 2);
        assert_eq!(scene.entities[0].name, "OrbitalStation");
        assert_eq!(scene.entities[0].position, [0.0, 240.0, -50.0]);
        assert_eq!(scene.entities[1].name, "DockingRing");
        assert_eq!(scene.entities[1].position, [12.0, 0.0, 4.5]);
    }
}
