# Latches & Joints for SolidCraft

![Latches & Joints overview](images/workshop-card.png)

Parametric 3D-printable latches, hinges, fluted star thumb knobs, ball-and-socket joints, and quarter-turn panel cam locks in clean-room Rust/WebAssembly.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open Latches & Joints on [SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/latches-joints) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-latches-joints
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

All five tools are in the **Latches & Joints** drop-down.

| Tool | In the Latches & Joints drop-down | Description |
|---|---|---|
| `toggle-latch` | **Over-Center Toggle Latch** | Two-piece toggle latch (`Toggle Latch Base` + `Toggle Latch Catch`) with `M3`/`M4`/`M5` or `#6-32`/`#8-32`/`#10-24` mounting holes and pivot clevis. |
| `detent-hinge` | **Heavy-Duty Leaf Hinge** | Interleaved 3/5/7-knuckle leaf hinge (`Hinge Leaf A` + `Hinge Leaf B`) with configurable pin diameter and print clearance. |
| `thumb-nut` | **Fluted Star Thumb Knob** | Ergonomic 5–10 lobe star grip knob with recessed metric or US hex nut pocket (`M3`–`M8`, `#6-32`–`1/4-20`). |
| `ball-joint` | **Ball-and-Socket Joint** | Two-piece ball stud with flange + slotted snap-fit socket (`Ball Stud` + `Ball Socket`). |
| `cam-lock` | **Quarter-Turn Panel Cam Lock** | Panel-mount quarter-turn knob + M4-fastened locking cam pawl (`Cam Knob` + `Cam Pawl`). |

## Previews

| Toggle Latch | 5-Knuckle Leaf Hinge | M5 6-Lobe Thumb Knob |
|---|---|---|
| ![Over-center toggle latch](images/toggle-latch.png) | ![5-knuckle leaf hinge](images/detent-hinge.png) | ![M5 6-lobe thumb knob](images/thumb-nut.png) |

| M8 8-Lobe Thumb Knob | 16 mm Ball-and-Socket Joint | Quarter-Turn Cam Lock |
|---|---|---|
| ![M8 8-lobe thumb knob](images/thumb-nut-m8.png) | ![16 mm ball-and-socket joint](images/ball-joint.png) | ![Quarter-turn cam lock](images/cam-lock.png) |

## Works well with

- [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures) — screw-mount, snap-fit, and DIN-rail electronics enclosures
- [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets) — L-brackets, U-saddles, DIN-rail clips, and desk clamps
- [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit) — print orientation, preflight checks, and tolerance tests

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [Battery Holders](https://workshop.solidcraft.io/plugin/hainlein/battery-holders), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://workshop.solidcraft.io/plugin/hainlein/fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Propellers & Impellers](https://workshop.solidcraft.io/plugin/hainlein/propellers), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

Found a bug or missing a hardware size? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/latches-joints) or [open an issue](https://github.com/Hainlein4711/solidcraft-latches-joints/issues). Every comment is read and answered.

## Build & Test

```bash
./build.sh
```

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Latches & Joints is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your projects, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
