//! Godot `.tscn` -> `vane-scene.json` scene importer & `naga 30.0.2` GLSL/WGSL -> WESL converter.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use naga::valid::{Capabilities, ValidationFlags, Validator};
use serde::{Deserialize, Serialize};

/// Canonical Vane entity descriptor serialized into `vane-scene.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VaneSceneEntity {
    /// Node/GameObject name.
    pub name: String,
    /// Godot node type or Unreal/Unity role.
    pub kind: String,
    /// Optional parent node name.
    pub parent: Option<String>,
    /// Local/world translation `[x, y, z]`.
    pub position: [f32; 3],
    /// Uniform scale `[sx, sy, sz]`.
    pub scale: [f32; 3],
}

/// Top-level exported `vane-scene.json` document consumed by Vane VANTAGE.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VaneSceneDocument {
    /// Exporter identifier.
    pub exporter: String,
    /// Scene entities.
    pub entities: Vec<VaneSceneEntity>,
}

/// Parses a Godot text scene (`.tscn`) into [`VaneSceneDocument`].
#[must_use]
pub fn parse_tscn_scene(tscn_src: &str) -> VaneSceneDocument {
    let mut entities = Vec::new();
    let mut current: Option<VaneSceneEntity> = None;

    for raw_line in tscn_src.lines() {
        let line = raw_line.trim();
        if line.starts_with("[node ") && line.ends_with(']') {
            if let Some(ent) = current.take() {
                entities.push(ent);
            }
            let name = extract_quoted_attr(line, "name=\"").unwrap_or_else(|| "Node".to_owned());
            let kind = extract_quoted_attr(line, "type=\"").unwrap_or_else(|| "Node3D".to_owned());
            let parent = extract_quoted_attr(line, "parent=\"");
            current = Some(VaneSceneEntity {
                name,
                kind,
                parent,
                position: [0.0, 0.0, 0.0],
                scale: [1.0, 1.0, 1.0],
            });
        } else if let Some(ent) = current.as_mut()
            && line.starts_with("transform = Transform3D(")
            && let Some(vals) = parse_transform3d_translation(line)
        {
            ent.position = vals;
        }
    }
    if let Some(ent) = current.take() {
        entities.push(ent);
    }

    VaneSceneDocument {
        exporter: "godot-tscn-cli".to_owned(),
        entities,
    }
}

/// Converts a fragment/compute GLSL shader into validated WGSL/WESL source via `naga 30.0.2`.
///
/// # Errors
/// Returns an error if GLSL parsing, `naga` validation, or WGSL emission fails.
pub fn convert_glsl_to_wesl(glsl_src: &str, stage: naga::ShaderStage) -> Result<String> {
    let mut frontend = naga::front::glsl::Frontend::default();
    let opts = naga::front::glsl::Options::from(stage);
    let module = frontend
        .parse(&opts, glsl_src)
        .map_err(|errs| anyhow::anyhow!("GLSL parse failed: {errs:?}"))?;
    let info = Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .context("naga IR validation failed")?;
    let wgsl = naga::back::wgsl::write_string(
        &module,
        &info,
        naga::back::wgsl::WriterFlags::empty(),
    )
    .context("naga WGSL emission failed")?;
    Ok(format!("// Converted cleanly via vane-godot-tscn-cli (naga 30.0.2)\n{wgsl}"))
}

fn extract_quoted_attr(line: &str, prefix: &str) -> Option<String> {
    let idx = line.find(prefix)?;
    let rest = &line[idx + prefix.len()..];
    let end = rest.find('"')?;
    Some(rest[..end].to_owned())
}

fn parse_transform3d_translation(line: &str) -> Option<[f32; 3]> {
    let start = line.find('(')?;
    let end = line.rfind(')')?;
    let nums: Vec<f32> = line[start + 1..end]
        .split(',')
        .filter_map(|s| s.trim().parse::<f32>().ok())
        .collect();
    if nums.len() >= 12 {
        Some([nums[9], nums[10], nums[11]])
    } else {
        None
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        bail!("usage: vane-godot-tscn-cli <input.tscn|shader.frag> <output.json|.wesl>");
    }
    let input_path = PathBuf::from(&args[1]);
    let output_path = PathBuf::from(&args[2]);
    let src = fs::read_to_string(&input_path)
        .with_context(|| format!("failed reading {}", input_path.display()))?;

    let ext = input_path.extension().and_then(|s| s.to_str()).unwrap_or("");
    let rendered = match ext {
        "tscn" => serde_json::to_string_pretty(&parse_tscn_scene(&src))?,
        "frag" => convert_glsl_to_wesl(&src, naga::ShaderStage::Fragment)?,
        "vert" => convert_glsl_to_wesl(&src, naga::ShaderStage::Vertex)?,
        "comp" => convert_glsl_to_wesl(&src, naga::ShaderStage::Compute)?,
        other => bail!("unsupported input extension `.{other}`"),
    };
    fs::write(&output_path, rendered)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_godot_tscn_and_glsl_fragment_to_wgsl() {
        let tscn = r#"
[gd_scene load_steps=2 format=3]

[node name="Spaceport" type="Node3D"]

[node name="LandingPad" type="MeshInstance3D" parent="."]
transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 12.5, 4.0, -8.25)
"#;
        let doc = parse_tscn_scene(tscn);
        assert_eq!(doc.entities.len(), 2);
        assert_eq!(doc.entities[1].name, "LandingPad");
        assert_eq!(doc.entities[1].position, [12.5, 4.0, -8.25]);

        let glsl = r#"
#version 450
layout(location = 0) out vec4 outColor;
void main() {
    outColor = vec4(0.08, 0.72, 0.65, 1.0);
}
"#;
        let wgsl = convert_glsl_to_wesl(glsl, naga::ShaderStage::Fragment)
            .expect("GLSL -> WGSL via naga must succeed");
        assert!(wgsl.contains("@fragment"));
        assert!(naga::front::wgsl::parse_str(&wgsl).is_ok());
    }
}
