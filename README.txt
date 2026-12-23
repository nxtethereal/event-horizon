Event Horizon 2.3.1 - by EtherealAim (@EtherealAim)
===================================================
Windows 11 debloat and latency tuning. Anti-cheat safe by default.

Install
1. Run EventHorizon.exe from the release page. It is the installer: it
   puts Event Horizon in Program Files with a Start Menu entry.
   If Windows shows "Windows protected your PC": More info > Run anyway
   (the app is not code-signed).
2. Open Event Horizon from the Start Menu and allow the admin prompt.
3. The app scans this PC by itself when it opens and marks every option
   already set as APPLIED. The scan changes nothing.
4. "Recommend for my PC" ticks only what is left and suits this hardware,
   and shows the list before anything is applied.
5. Preview shows every change without making it. Apply makes them.
6. Close the app when the run is done. Event Horizon leaves nothing
   running: no service, no tray icon, no startup entry.

Coming from 1.x
- 2.0 is a new program, so 1.x cannot update itself to it. Install 2.0,
  then delete your old EventHorizon.exe.
- Settings, logs and undo journals carry over. Share codes and exported
  profiles from 1.6 still work.
- Do not run 1.x and 2.0 at the same time.

Sections
- Home:     Overview, PC check, My PC, Restore.
- Tweaks:   Performance, GPU & display, CPU & X3D, Input & latency,
            Network.
- Debloat:  Privacy & apps, Strip Windows, Services, Desktop, Updates,
            Hardware, Advanced.
- Mouse:    OpenMouse, Polling, Latency.
- Tools:    Games, Startup, Processes, Services, Uninstaller, Cleanup,
            Browsers.
- Diagnose: Lab, BIOS.

Strip Windows
- Debloat > Strip Windows takes parts out of Windows itself, one by one: Xbox,
  Edge, built-in apps, old components, drivers for hardware you don't have,
  WSL, Hyper-V and more. Nothing there is ticked for you, and each card says
  what you lose.
- A part this PC uses stays, and the card says why.
- "Put back" on a card, or undoing the run, brings a part back. Windows
  downloads it again. Edge is the exception: reinstall it from Microsoft.
- Profile > Lightest Windows ticks every part that is not held back.
  Photos and Snipping Tool are among them, so read the list first.

Keep what you use
- "Choose apps" on Remove bloat apps (Debloat > Privacy & apps): untick the
  apps you want to keep, the Camera or Clock for example.
- Profile > My setups saves what is ticked under a name and loads it back.

Handhelds, laptops and integrated graphics
- Recognised handhelds: ROG Ally and Xbox Ally, Legion Go, MSI Claw, Steam Deck
  on Windows, GPD, AYANEO, OneXPlayer, AOKZOE, Zotac Zone, Acer Nitro Blaze.
- On a handheld the recommended setup keeps Game Bar (the Xbox button and
  Xbox mode open through it), hibernate, background apps, the maker's control
  app and the sensor services. Tick one of those anyway and it says what it
  costs.
- On a laptop the power plan and hibernate are kept.
- PC check adds a handheld section and, for integrated graphics, how much of
  the PC's memory is set aside for them.

If the app itself misbehaves
- Home > Restore > Check this install tests the engine, the graphics driver
  interface, the mouse link, the update server and the program's own files.
  Read-only. The result is kept as self-check.txt and goes into the support
  report.
- EventHorizon.exe --tour opens every tab in turn, notes what each showed in
  tour.txt, runs the self-check and closes. Nothing is changed.

Mouse > OpenMouse
- OpenMouse's control panel for DPI, polling rate, buttons and lift-off
  distance on the mice OpenMouse supports.
- Close your mouse's own software first: two programs cannot talk to the
  mouse at once.
- The link to the mouse runs only while that tab is open.
- It needs the WebView2 runtime, which Windows 11 ships with. If the
  panel stays blank, press "Open in browser".

Undo
- Home > Restore: revert what is ticked, revert everything applied, or
  undo a run. Every run that changed something is listed with its date and
  what it changed, and each one can be undone on its own. A restore point
  is requested before an Apply.
- What Strip Windows removed is downloaded again by an undo. Apps from the
  bloat list are not.
- Uninstalling Event Horizon does not undo tweaks. Use Restore first.

Never touched
- Secure Boot, TPM, IOMMU, Exploit Protection, anti-cheat services.
- Left alone unless you opt in: boot settings (only left-over timer tweaks
  can be cleared), the Windows Update service (Debloat > Advanced), the Store
  and Xbox services (Debloat > Strip Windows).
- The BIOS page reads and suggests. It does not write BIOS settings.

Shortcuts
- Ctrl+F search tweaks and tools    Esc clear search
- F5 scan again    Ctrl+Enter apply
- Ctrl+1 to Ctrl+6 sections    Ctrl+Tab next tab    F1 this list

Unattended
- EventHorizon.exe --apply my-profile.ehp
  scans, ticks what the file lists (minus anything already applied and
  anything that carries a warning), applies, and closes. Make the file
  with Profile > Export my selection.

Updates
- The app says when a new version is out and installs it when you say so.
  A download is run only if it comes from this project's GitHub page and
  matches its published SHA-256.

Where things are kept
- C:\ProgramData\EventHorizon: settings, logs, undo journals. Only
  administrators can write there; anyone can read it. The uninstaller
  asks whether to keep them.

Licence and credits
- Event Horizon is licensed under the AGPL-3.0-or-later. Source:
  https://github.com/nxtethereal/event-horizon
- OpenMouse control panel 2.0.0 (c) the OpenMouse Project,
  AGPL-3.0-or-later. https://github.com/OpenMouse-Project/openmouse
- Mouse link: code from OpenMouse Bridge 1.0.5 (MIT).
  https://github.com/OpenMouse-Project/OpenMouse-Bridge
- Everything else compiled in is listed in THIRD-PARTY-NOTICES.txt,
  installed next to the program.
