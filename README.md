<h1 align="center">Fusion 360 Manufacturing - CAD to G-code CAM Workstation on Windows 10/11</h1>

<p align="center"><i>A CAM environment that turns Fusion 360 solids and meshes into simulated, verified CNC toolpaths and postprocessed G-code. This page documents setup paths, post-processor behavior, keyboard and CLI controls, and field fixes for machinists, job shop programmers, and production engineers running it on Windows.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-2ea44f?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Fusion 360 Manufacturing on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://victoria-foster09.github.io/fusion-360-manufacturing/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#operation-comparison">Operation Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Fusion 360 Manufacturing is the CAM workspace of Autodesk Fusion, exposing 2D, 3D, multi-axis, drilling, and turning strategy dialogs against a live CAD model. Toolpaths regenerate parametrically when the model or setup changes, and material removal is verified in the integrated simulation before a post configuration emits controller-ready code.

### What It Does

Reads part geometry from the active Fusion design, applies stock, work coordinate systems, and tool libraries, then computes cutter engagement along 2D contour, adaptive clearing, pocket, parallel, scallop, swarf, and rotary paths. The Machining Simulation engine voxelizes stock to show gouges, collisions, and remaining material.

### Who It Is For

CNC programmers, prototype machinists, and shop foremen who already model in Fusion and need to move from solid to setup sheet to G-code without exporting to a separate CAM package. It is also used in education for toolpath fundamentals because each operation exposes its lead-in, linking, and feed parameters.

### What Ships in the Build

The manufacturing extension includes the CAM workspace, the local tool library, the post-processor library (Fanuc, Haas, GRBL, Mach3, LinuxCNC, and vendor posts), the simulation kernel, and the setup sheet generator. Cloud services for tool library sync and machine configuration are reached over HTTPS.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 64-bit | Windows 11 23H2 or later |
| CPU | 4-core x86-64, SSE4.2 | 8-core x86-64, 3.0 GHz+ |
| RAM | 8 GB | 16 GB or more for 3D adaptive and simulation |
| GPU or display | 1280x1024, DirectX 11, 512 MB VRAM | 1920x1080+, DX12, 4 GB VRAM discrete GPU |
| Storage | 15 GB free for install and cache | SSD with 40 GB free for simulation caches and tool libraries |
| Post-processor | Generic Fanuc post from bundled library | Vendor-validated post for your controller, `fanuc.cps` variant or custom `.cps` |

## Key Features

* **Adaptive Clearing**, computes constant-engagement roughing paths that hold radial load across corners and reduce full-width cuts.
* **3D Toolpath Suite**, generates parallel, contour, scallop, pencil, and horizontal passes over organic or imported surfaces.
* **Machining Simulation**, voxelizes stock to detect gouges, holder collisions, and leftover material before posting.
* **Post Processor Library**, emits G-code for Fanuc, Haas, GRBL, Mach3, LinuxCNC, and vendor controllers via `.cps` files.
* **Tool Library**, stores cutter geometry, speeds, feeds, and holder data locally and syncs assets to the cloud.
* **Turning and Mill-Turn**, programs OD/ID turning, grooving, threading, and live-tool operations on the same setup.
* **Setup Sheets**, exports HTML or PDF operation summaries with tool lists, stock dimensions, and zero-point notes.
* **Parametric Regeneration**, recomputes affected toolpaths when model geometry or setup stock changes, keeping operation order intact.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\Autodesk\Autodesk Fusion 360\` | Per-user install cache, logs, and web services data |
| `%APPDATA%\Autodesk\Autodesk Fusion 360\` | User preferences, login tokens, and UI layout state |
| `%APPDATA%\Autodesk\CAM360\` | Local tool library, post-processor working copies, and personal cloud cache |
| `%PROGRAMDATA%\Autodesk\` | Machine-level shared assets and post configuration staging |
| `%LOCALAPPDATA%\Autodesk\Autodesk Fusion 360\Logs\` | Session logs and post output diagnostics |
| `%USERPROFILE%\Documents\Fusion 360\` | Default NC program export and setup sheet output location |

| Setting | Default | Notes |
|---|---|---|
| Post output folder | `Documents\Fusion 360` | Change per post in the post dialog or via `ncProgramDirectory`-style preference |
| Simulation quality | Standard | Raise to High for gouge checks on complex 5-axis parts, costs regeneration time |
| Tool library sync | On | Toggle off to keep cutters local on air-gapped shop PCs |
| Update channel | Production | Switch to Preview in the Autodesk Access panel to test new posts early |
| Log verbosity | Info | Set to Debug in preferences to capture CAM regeneration and post errors |
| Auto-start on login | Off | Enable via Windows Startup apps if the shop machine is dedicated to CAM |
| Default post | Fanuc generic | Point to your validated `.cps` post to avoid reselecting per setup |

## Operation Comparison

| Strategy | Typical Use | Stock Removal Rate | CPU Cost | Best For |
|---|---|---|---|---|
| 2D Adaptive | Open pockets, slots | High (near constant engagement) | Low | Aluminum and plastic roughing |
| 3D Adaptive | Sculpted surfaces | High | Medium to High | Mold and die roughing |
| Pocket Clearing | Shallow rectangular pockets | Medium | Low | Simple plate work |
| Parallel | Finishing shallow slopes | Low | Medium | Blend and contour finish |
| Scallop | Curved 3D surfaces | Low | High | Ball-nose finishing on organic forms |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open the CAM workspace | `Shift+2` (workspace switch) |
| New Setup | `S` then type `Setup` |
| Create toolpath via search | `S` |
| Simulate selected operation | `Ctrl+Shift+S` inside CAM |
| Regenerate all toolpaths | `Ctrl+G` |
| Post process selected setup | `Ctrl+P` |
| Toggle toolpath visibility | `V` while toolpath selected |
| Show/hide stock | `Shift+V` |
| Pan / Orbit / Zoom in canvas | Middle drag / `Shift+Middle` / scroll wheel |
| Search commands | `Shift+S` |

## Command-Line Options

Fusion's CAM engine is driven through the desktop client and the `Fusion360.exe` launcher; the CAM-specific switches below are the documented ones used by integrators and shop scripts.

| Flag | Argument | Purpose |
|---|---|---|
| `/quiet` | none | Launch without splash or update prompt for automated setups |
| `/language` | locale code | Force UI language independently of OS locale |
| `/update` | none | Check for and apply client updates then exit |
| `/install` | path | Run a prescribed install from a deployment package |
| `/standalone` | none | Start without contacting the licensing service on first paint |
| `/log` | level | Override log verbosity for the current session |
| `/post` | `.cps` path | Load a specific post processor into the active document on open |
| `/nc` | output path | Prefill the NC program output directory for post dialogs |

```bash
"C:\Program Files\Autodesk\Fusion 360\Fusion360.exe" /quiet /log debug /post "%APPDATA%\Autodesk\CAM360\haas_vf2.cps" /nc "D:\Shop\NC"
```

| Exit Code | Meaning |
|---|---|
| 0 | Launch or update completed successfully |
| 1 | General startup failure, check session log |
| 2 | License or sign-in unavailable |
| 3 | Update package missing or corrupt |
| 4 | Post processor path rejected |

## Troubleshooting

### Toolpath regeneration hangs at 90 percent and never finishes

Typically caused by a stale simulation cache or a corrupt operation referencing deleted geometry.

1. Delete the contents of `%LOCALAPPDATA%\Autodesk\Autodesk Fusion 360\` cache subfolders with Fusion closed.
2. Reopen the design, suppress then re-enable the affected operation to force a clean recompute.
3. Check `%LOCALAPPDATA%\Autodesk\Autodesk Fusion 360\Logs\` for a CAM kernel error and note the operation ID.
4. Reduce Simulation quality to Standard and regenerate before raising again.

### Posted G-code triggers a controller alarm on arcs (G2/G3)

The post is emitting arc output the controller does not accept, often due to plane or IJK mode.

1. Open the post dialog and check `useCircularInterpolation` and `useRadius` options.
2. Switch the post to the vendor-validated `.cps` for your exact controller model.
3. Post the operation and inspect the header comments for the mode declared.
4. If needed, force linear output to confirm the geometry is correct before re-enabling arcs.

### Simulator reports holder collision on a 5-axis path that looks clear

Machine configuration in the setup does not match the physical head and table.

1. Open the machine configuration and confirm spindle, holder, and table stock are correct.
2. Verify the work coordinate offset matches the physical zero point.
3. Re-run simulation at High quality and step to the flagged move.
4. Adjust tool stickout or holder assignment in the tool library and regenerate.

### NC program export goes to the wrong folder after update

The post output path resets to the default documents folder after client updates.

1. Confirm the active post dialog output path, re-pin it in the operation.
2. Set `%USERPROFILE%\Documents\Fusion 360\` as a junction or point the post preference at your shop share.
3. Re-post one setup to verify the path sticks.
4. Apply machine configuration to the new document template so setup copies inherit it.

## FAQ

### Can I run the same setup on a lathe and a mill from one Fusion design?

Yes. Each setup has its own machine, WCS, and post. Create a mill setup and a turning setup against the same part body, assign the appropriate post to each, and post separately. Simulation respects the active setup's machine.

### Where do custom post processors live and how are they versioned?

Place `.cps` files under `%APPDATA%\Autodesk\CAM360\` in the posts folder, or bundle them with a machine configuration. Use source control for shop-customized posts; each update can overwrite vendor copies, so keep local edits separate and re-point the setup after updates.

### Does CAM simulation require cloud processing or network access?

The voxel simulation runs locally on the workstation GPU and CPU. Cloud services are used for tool library sync, machine configuration assets, and licensing, not for toolpath computation or simulation. Air-gapped shops can disable sync and keep posts and tools local.

## Notes

Fusion 360 and Fusion 360 Manufacturing are trademarks of Autodesk, Inc. Controller and post-processor names (Fanuc, Haas, GRBL, Mach3, LinuxCNC) belong to their respective owners. Feature availability can differ by subscription tier and client version.