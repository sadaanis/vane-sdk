<p align="center">
  <img src="https://raw.githubusercontent.com/sadaanis/Vane/main/docs/assets/banner.png" alt="Vane SDK" width="100%">
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/sadaanis/Vane/main/docs/assets/vanebit-teal.png" alt="VaneBit" height="34">
</p>

<p align="center">
  <a href="https://vane.sadaani.com/docs"><img alt="Docs" src="https://img.shields.io/badge/docs-vane.sadaani.com-2DD4BF?style=for-the-badge&labelColor=0B0F14"></a>
  <img alt="WIT" src="https://img.shields.io/badge/WIT-Component_Model-654FF0?style=flat-square&logo=webassembly&logoColor=white">
  <img alt="MoonBit" src="https://img.shields.io/badge/MoonBit-3B82F6?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white">
  <img alt="License" src="https://img.shields.io/badge/MIT_or_Apache--2.0-22C55E?style=flat-square">
</p>

# Vane SDK

Everything you need to build worlds, games and mods for [Vane](https://github.com/sadaanis/Vane). Your code compiles to WebAssembly and runs inside Vane's sandbox.

| Folder | What you get |
|---|---|
| 📜 `wit/` | The canonical Component Model interfaces (`vane:game@0.1.0` and friends) |
| 🌙 `sdk-moonbit/` | MoonBit bindings, deterministic PRNG and noise, templates |
| 🦀 `sdk-rust/` | Rust guest SDK with a batched command-buffer builder |
| 🎯 `sdk-csharp/` | C# bindings and Unity/Godot porting shims |
| 🎁 `starter-kit/` | CC0/MIT demo pack: VRM rig, vehicle, building, foliage, sandbox world |
| 🔄 `exporters/` | Scene exporters for Godot, Unity and Unreal |

## Try it first

The [in-browser playground](https://vane.sadaani.com/learn) compiles VaneBit to WebAssembly with nothing to install.

Dual-licensed under MIT (`LICENSE-MIT`) or Apache-2.0 (`LICENSE-APACHE`).
