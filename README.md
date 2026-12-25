# Sim Rig for SolidCraft

![Sim Rig overview](images/workshop-card.png)

4040/4080 aluminum-extrusion sim-racing and flight-sim mounting hardware in clean-room Rust/WebAssembly: VESA 75/100 profile brackets, PCD 145/135/78.4×66 wheelbase dash mounts, parametric button-box faceplates with `0.96"`/`1.3"` OLED windows, HOTAS/shifter plates, and 70 mm PCD wheel hangers.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open [Sim Rig on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/sim-rig) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-sim-rig
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

All five tools are in the **Sim Rig** drop-down.

| Tool | In the Sim Rig drop-down | Description |
|---|---|---|
| `vesa-profile-mount` | **VESA 4040/4080 Profile Mount** | VESA 75×75, 100×100, or combo plate for 4040/4080 extrusions with 8/10 mm slot anti-twist tabs and M8 bolt holes. |
| `wheelbase-dash-mount` | **Wheelbase / Profile Dash Mount** | 4.3"/5.0"/6.8"/custom dash mount with a display plate tilted by `0°–45°` for 145 mm PCD, 135 mm PCD, 78.4×66 mm bottom-pattern, or 4040 extrusion. |
| `button-box-plate` | **Parametric Button-Box Faceplate** | Parametric faceplate with push-button grid, rotary encoders, toggle switches, corner M3 holes, and optional `0.96"`/`1.3"` OLED window. |
| `hotas-plate` | **HOTAS / Shifter Profile Plate** | 4040/4080 profile adapter plate with universal M6 adjustment slots or custom X×Y bolt pattern. |
| `wheel-wall-hanger` | **Steering Wheel Hanger** | 4040/4080 extrusion or wall-mounted hanger with 70 mm PCD 6-bolt flange or cylindrical quick-release spigot; the flange holes run square to the tilted flange. |

## In SolidCraft

![Sim Rig in SolidCraft](images/in-app.png)

## Previews

| VESA 75/100 4080 Mount | 145 mm PCD Dash Mount | Button-Box Faceplate |
|---|---|---|
| ![VESA 75/100 4080 profile mount](images/vesa-profile-mount.png) | ![145 mm PCD wheelbase dash mount](images/wheelbase-dash-mount.png) | ![Button-box faceplate with OLED window](images/button-box-plate.png) |

| HOTAS 4080 Slot Plate | 70 mm PCD Wheel Hanger | QR Spigot Wall Hanger |
|---|---|---|
| ![HOTAS 4080 universal slot plate](images/hotas-plate.png) | ![70 mm PCD 6-bolt wheel hanger](images/wheel-hanger-pcd70.png) | ![Quick-release spigot wall hanger](images/wheel-hanger-spigot.png) |

## Build & Test

```sh
./build.sh
```

## Works well with

- **[Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit)** — 2020–4040 extrusion frames, end caps, T-nuts, and corner brackets.
- **[OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup)** — Project live telemetry and menus onto `button-box-plate` OLED windows.
- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Build housing boxes behind your button-box faceplate.
- **[Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets)** — Desk clamps, pipe clamps and shelf brackets around the rig.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/sim-rig) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-sim-rig/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Sim Rig is free and open-source (`MIT OR Apache-2.0`).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
