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
| `toggle-latch` | **Over-Center Toggle Latch** | Two-piece toggle latch (`Toggle Latch Base` + `Toggle Latch Catch`) with M3/M4/M5 mounting holes and pivot clevis. |
| `detent-hinge` | **Heavy-Duty Leaf Hinge** | Interleaved 3/5/7-knuckle leaf hinge (`Hinge Leaf A` + `Hinge Leaf B`) with configurable pin diameter and print clearance. |
| `thumb-nut` | **Fluted Star Thumb Knob** | Ergonomic 5–10 lobe star grip knob with recessed metric hex nut pocket (`M3`–`M8`). |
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

## Build & Test

```bash
./build.sh
```

## Feedback

Found a bug or missing a hardware size? [Open an issue](https://github.com/Hainlein4711/solidcraft-latches-joints/issues) or leave a comment on the Workshop page. Every comment is read and answered.

## Support

If this plugin saves you time, you can support its maintenance via [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
