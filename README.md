# Event Horizon

Debloats Windows 11 and gets your input delay down. Anti-cheat safe.

**[Download](https://github.com/nxtethereal/event-horizon/releases/latest/download/EventHorizon.exe)**

![Event Horizon](screenshot.png)

## Using it

1. Run the installer. It isn't code-signed, so Windows will probably complain. Click More info, then Run anyway.
2. Open the app and press **Recommend for my PC**.
3. Look through the list, press Apply and restart.

Then close it. It doesn't run in the background.

Whatever is already applied shows as on. Every tweak has its own Apply or Revert button, or flip a few switches and press Apply once.

Don't like a change? Switch it back off, or undo the whole run from Home > Restore.

## What it does

- removes bloat apps, and you pick which ones stay
- cuts down background processes and services
- GPU, CPU, network and input tweaks
- picks different settings for X3D chips, laptops and handhelds
- mouse settings like DPI, polling rate and lift-off distance, using OpenMouse
- checks your PC for things like XMP, Resizable BAR and the wrong refresh rate
- uninstaller, startup list and cleanup

If you want Windows even lighter, **Strip Windows** can take out Edge, Xbox, Photos, WSL, Hyper-V and a lot more. Read what each one does before you tick it. Most of it can be put back, but don't tick the lot on day one.

It can also swap Media Player, Photos and the browser's PDF viewer for VLC, qView and SumatraPDF. They come from their own makers through winget.

## Anti-cheat

It never touches Secure Boot, TPM, IOMMU, Exploit Protection or any anti-cheat service.

Turning off Memory Integrity can stop some games letting you in. It's on the Advanced tab, it's off unless you tick it, and it warns you first.

## Still on 1.x?

It can't update itself to 2.x. Install the new one and delete your old `EventHorizon.exe`. Your settings and undo history carry over.

<details>
<summary>Building it yourself</summary>

You need Rust with the `x86_64-pc-windows-gnu` target, mingw-w64 and NSIS.

```
cargo build --release --target x86_64-pc-windows-gnu
python3 tools/gen_notices.py
cp ~/.cargo/registry/src/*/webview2-com-sys-*/x64/WebView2Loader.dll dist/
cp LICENSE dist/LICENSE.txt
makensis -DVERSION=2.7 installer/eventhorizon.nsi
```

`WebView2Loader.dll` has to be next to `EventHorizon.exe`. `panel/` is OpenMouse's control panel, built from its source. `tools/pack_panel.py` makes it again from an OpenMouse checkout.

</details>

## Credits

The mouse section is [OpenMouse](https://github.com/OpenMouse-Project/openmouse) 2.0.0 (commit `6891b93`, unmodified), © the OpenMouse Project, AGPL-3.0-or-later. Talking to the mouse uses `hid.rs` from [OpenMouse Bridge](https://github.com/OpenMouse-Project/OpenMouse-Bridge) 1.0.5, MIT. Everything else is in [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).

Event Horizon is [AGPL-3.0-or-later](LICENSE).

Made by [@EtherealAim](https://x.com/EtherealAim)
