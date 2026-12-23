# Event Horizon

Windows 11 debloat and latency tuning. Anti-cheat safe.

**[Download the installer](https://github.com/nxtethereal/event-horizon/releases/latest/download/EventHorizon.exe)**

![Event Horizon](screenshot.png)

Run the download, open Event Horizon from the Start Menu, pick what you want, apply, close it. Nothing stays running afterwards. Every run is listed under Home > Restore with what it changed, and can be undone on its own.

The installer is not code-signed, so Windows may show "Windows protected your PC": More info > Run anyway.

## What is in it

| Section | Tabs |
| --- | --- |
| Home | Overview, PC check, My PC, Restore |
| Tweaks | Performance, GPU & display, CPU & X3D, Input & latency, Network |
| Debloat | Privacy & apps, Strip Windows, Services, Desktop, Updates, Hardware, Advanced |
| Mouse | OpenMouse, Polling, Latency |
| Tools | Games, Startup, Processes, Services, Uninstaller, Cleanup, Browsers |
| Diagnose | Lab, BIOS |

It reads the hardware first. Dual-CCD Ryzen, laptops, gaming handhelds (ROG Ally and Xbox Ally, Legion Go, MSI Claw and others) and PCs on integrated graphics each get a recommended setup that leaves out what would hurt them, and every held-back option says why.

Debloat > Strip Windows takes 42 parts out of Windows one by one: Xbox, Edge, built-in apps, old components, spare drivers and languages, WSL, Hyper-V and more. Nothing there is ticked for you, a part this PC uses stays and says why, and each one can be put back (Edge by installing it again from Microsoft).

Remove bloat apps lets you choose which apps go, and what you tick can be saved as a setup under a name of your own.

Never touched: Secure Boot, TPM, IOMMU, Exploit Protection and anti-cheat services. Left alone unless you opt in: boot settings (only left-over timer tweaks can be cleared), the Windows Update service (Debloat > Advanced), the Store and Xbox services (Debloat > Strip Windows).

## Coming from 1.x

2.0 is a new program with an installer, so 1.x cannot update itself to it. Install 2.0, then delete the old `EventHorizon.exe`. Settings, logs and undo journals carry over.

## Building

Needs Rust, the `x86_64-pc-windows-gnu` target with mingw-w64, and NSIS for the installer.

```
cargo build --release --target x86_64-pc-windows-gnu
python3 tools/gen_notices.py
cp ~/.cargo/registry/src/*/webview2-com-sys-*/x64/WebView2Loader.dll dist/
cp LICENSE dist/LICENSE.txt
makensis -DVERSION=2.3.0 installer/eventhorizon.nsi
```

`WebView2Loader.dll` has to sit next to `EventHorizon.exe`. `panel/` holds OpenMouse's control panel as built from its source; `tools/pack_panel.py` regenerates it from an OpenMouse checkout.

## Licence and credits

Event Horizon is licensed under the [AGPL-3.0-or-later](LICENSE).

- The Mouse section carries the [OpenMouse](https://github.com/OpenMouse-Project/openmouse) control panel, version 2.0.0 (commit `6891b93`, unmodified), © the OpenMouse Project, AGPL-3.0-or-later.
- The link to the mouse uses `hid.rs` from [OpenMouse Bridge](https://github.com/OpenMouse-Project/OpenMouse-Bridge) 1.0.5, MIT.
- Everything else compiled in is listed in [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).

By EtherealAim ([@EtherealAim](https://x.com/EtherealAim)).
