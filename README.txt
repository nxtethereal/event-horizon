Event Horizon - by EtherealAim (@EtherealAim)
===================================================
Windows 11 debloat and latency tuning. Anti-cheat safe by default.
Formerly "Ethereal Tweaks": your old undo journals, logs and saved choices
are carried over automatically.

1. Extract EventHorizon.exe anywhere.
2. Double-click it and allow the admin prompt.
   If Windows shows "Windows protected your PC": More info > Run anyway
   (the app is not code-signed).
3. The app scans this PC by itself when it opens and marks every option
   already set as APPLIED. Read-only. "Scan this PC" runs it again.
4. "Recommend for my PC" then ticks only what is left and suits this
   hardware (laptop, X3D / dual-CCD Ryzen, RAM, SSD/HDD, wired/Wi-Fi),
   and shows a summary: what it ticked, what was already applied, and
   what it held back on this PC and why. Apply straight from there.
5. Preview shows every change without making it. Apply makes them.
6. When a run finishes, the default button closes the app (or restarts
   the PC if a change needs it). Event Horizon leaves nothing running:
   no service, no tray icon, no startup entry.

Window
- No Windows title bar: drag the header to move, double-click it to
  maximise, drag the window edges to resize, and use the three buttons
  top right to minimise / maximise / close.

Shortcuts
- Ctrl+F search   F5 scan again   Ctrl+Enter apply   Esc clear search

Unattended
- EventHorizon.exe --apply my-profile.ehp
  scans, ticks what the file lists (minus anything already applied and
  anything that carries a warning), applies, and closes. For fresh
  installs. Make the file with Profile > Export my selection.

Finding things
- Search box (top left) searches every tweak on every page.
- "Show: All / Not applied / Applied / Ticked" on each page.
- Cards say NEEDS RESTART where that's true, and an applied card has a
  "Revert to default" link of its own.
- Every option has "Show changes": the exact registry values, services
  and apps it touches.

Pages
- THIS PC: PC check, My PC, BIOS, Lab.
- TWEAKS: Performance, GPU & display, CPU & X3D, Input & latency, Network.
- DEBLOAT: Privacy & apps, Services & memory, Desktop, Updates & drivers,
  Hardware & storage, Advanced.
- TOOLS: Games, Mouse, Startup apps, Processes, Services, Uninstaller,
  Cleanup, Browsers.

How to read a card
- The title is the tweak. The line under it says what it does, in plain
  words. "Used for" on the right says what you get out of it: lower input
  delay, steadier frame times, fewer processes, privacy and so on. Type
  one of those into the search box to list every tweak with that use.
- "Details and changes" gives the reasoning, the cost, and the exact
  registry values, services and apps it touches.
- Tool cards (Lab, Mouse, Cleanup...) start with "Use it when/if/to" and
  then say what the button does and whether anything is changed.

Buttons live where they belong
- Scan, Recommend, Check my PC, Copy specs, Undo last run, restore
  point, System Restore, support report, logs, Repair Windows system
  files, Check for updates ............... Overview
- Run check, Copy results, hand checklist  PC check
- Get the latest BIOS, Restart into BIOS,
  Save / Copy my list ................... BIOS
- Leftover tweaks, CPU sleep, core check,
  memory, interrupts, unused hardware .... Lab
- GPU vendor switch, NVIDIA driver settings,
  Clear shader caches ................... GPU & display
- Flush DNS, Test my connection, Test DNS speed, Reset network . Network
- Pause updates, An update broke my games  Updates & drivers
- Optimise SSDs (TRIM) .................. Hardware & storage
- Vanguard check ........................ Advanced
- Per-game switches, Add a game ......... Games
- Polling test, live polling rate, latency
  budget, USB wiring ..................... Mouse
- Match mode, close a program ........... Processes
- Turn a service off or on .............. Services
- Scan for leftovers, biggest files ..... Cleanup
- Restart Explorer ...................... Desktop
- Copy / Paste share code ............... Profile menu (bottom bar)
- Profile, Revert selected, Preview, Apply: the bar at the bottom.

New in 1.6
- Lab (new page, under This PC). Checks and measurements, in three
  groups. Find what is holding this PC back: settings left behind by
  other tweak tools (with a button that puts them back to the Windows
  default), what is busy right now, memory speed against what the kit is
  sold as, shared interrupts, and a per-core check for unstable Curve
  Optimizer or undervolt values. CPU and drive sleep: how deeply the CPU
  sleeps and where driver work lands, a drive wake test, "NVMe drives
  stay awake", and "Shallow CPU sleep", which measures, applies, measures
  again and keeps the setting only if deep-sleep time at least halves on
  this PC. Hardware you are not using: unused integrated graphics, Wi-Fi
  or Bluetooth off at device level (desktops), and background programs
  moved to the integrated graphics. Everything runs in user mode: no
  driver, nothing that touches a game. Each setting has a Put back
  button on its own card.
- Mouse (new page, under Tools). A latency budget from hand to screen
  for your polling rate, frame rate and refresh rate; a five-second
  polling test that shows late and missing reports; the live polling
  read-out (moved here from Input & latency); which CPU takes the
  mouse's interrupts; and which USB controller the mouse shares with
  what. For DPI, polling rate, lift-off and debounce, a card opens
  OpenMouse, the free open-source configurator by the OpenMouse Project
  (AGPL-3.0). None of its code is in this app.
- Match mode. Programs that draw overlays, poll sensors or drive
  lighting are marked. Helper services of other programs (lighting,
  peripheral and updater services) can be stopped for the session, one
  tick each, nothing ticked until you choose. Optionally Windows' own
  counter logger notes what happened in the background while you played;
  "Bring services back" shows what stood out (a program taking a core,
  driver work, paging, a slow disk, the CPU clock dropping, a background
  program on the graphics card). The logger is Windows' own (logman),
  stops when the services come back, and is not a program of ours left
  running.
- An update broke my games (Updates & drivers). Shows the newest quality
  update, and can remove it and pause updates for two weeks. It removes
  that update's security fixes too: for real regressions only.
- Clearer cards. Every tweak says what it is used for, and every card
  leads with what it does in plain words; the registry notation moved
  into the details.
- Honest defaults. "Power throttling (EcoQoS) off" is no longer
  recommended: it is an option for people who stream or record, and
  leaving it alone keeps background work off the fast cores. "Keep the
  kernel in RAM" is retired (it changes nothing measurable with 16 GB or
  more); it stays listed so a PC that has it can revert it. "Group
  services" now states its cost.

New in 1.5
- Match mode (Processes page). The lowest counts for one session. Tick
  the background programs to close, and it also stops the services a
  match does not need (printing, search indexing, sharing, diagnostics
  and the like) until the next restart. Nothing is switched off for
  good: start types are not changed, a restart puts every service back,
  and "Bring services back" does it without one. Nothing is ticked the
  first time; your ticks are remembered. Services that are in use, that
  something else running depends on, or that Windows, the Store, Xbox,
  audio, security or anti-cheat need are never in the list.
- Counts over time (Overview). The process and service counts now, the
  lowest reached, the counts before the first run, and a small chart.
  One line is recorded each time the app opens: nothing runs in the
  background to collect it.
- Lowest process count (Profile menu). The Competitive profile plus
  every option that brings the counts down. Never ticks anything from
  the Advanced page.
- Turn off all optional (Services page). One button for every optional
  service that is running. It lists the features that stop working
  before it does anything, and each service keeps its Turn on button.
- NVIDIA app background off (GPU & display, NVIDIA only). Switches off
  the NVIDIA app / GeForce Experience background services. The overlay,
  recording and the driver-update check stop until you revert it. The
  driver, NVIDIA Control Panel and G-SYNC keep working.
- Windows Update off (Advanced). Stops Windows Update completely. Off
  by default, asks first, reversible, and no profile ticks it. Costs:
  no security patches arrive, Microsoft Store and Xbox app installs
  stop working, and an anti-cheat can refuse a Windows build it
  considers out of date (Riot Vanguard shows VAN: RESTRICTION). Revert
  it, update, and switch it off again when that happens. "Pause Windows
  updates" on Updates & drivers is the milder choice.
- Processes: programs that start with Windows are marked.
- More services recognised on the Services page (Windows Health and
  Optimized Experiences, Shell Hardware Detection, the diagnostic
  hosts, MIDI).
- The retired Microsoft 365 companion apps (People, Files, Calendar)
  are on the app removal list.
- The process and service lists are written to the log, so a support
  report shows what was running.
- Fix: the Services page buttons no longer run off the right edge.

New in 1.4
- Processes (new page under Tools). Shows where the process count comes
  from: Windows itself, service hosts, and each program with its helper
  processes and memory. Any program can be closed for the session from
  there: its windows are asked to close first, anything left after three
  seconds is ended. Anti-cheat, security software and services have no
  button. It comes back when you start the program again.
- After a restart. A run now ends with a forecast of where the process
  and service counts will land after the restart. Once you have
  restarted, the Overview shows the real figures against that forecast.
- Unused services off (Services & memory). See below.
- Live graphics card (My PC). Temperature, load, memory in use, power,
  fan and core clock for NVIDIA cards, read from nvidia-smi, the tool
  that ships with the driver. It runs only while that page is open.
  The processor's temperature cannot be read without a kernel driver.
- Pause Windows updates (Updates & drivers). Pauses updates for the
  35-day maximum and resumes them: the same switch as Settings >
  Windows Update. For match days and LANs. The service is not touched.
- Old graphics driver packages (Cleanup). Removes the earlier graphics
  driver packages Windows keeps in its driver store after an update,
  1 to 2 GB each. Only ones no device uses; Windows itself refuses
  otherwise. Device Manager can then no longer roll back to them.
- Support report (Restore & logs). One zip on the desktop with the
  recent logs, this app's settings, the scan result and the hardware
  read-out. Nothing from your documents or other folders.
- Fixes found on a real PC:
    * a 359.97 Hz mode was shown as 359 Hz; it now reads 360 Hz
    * drive encryption is read a second way when the first one fails
    * every scan left a log file behind; old ones are now cleared out
    * a file from the app's old name was left in its data folder
    * PC check sent you to Task Scheduler for sign-in tasks that the
      Startup apps page already lists
    * typing in the search box filled the back / forward history
    * "Unused services off" no longer touches the telemetry services,
      which belong to the telemetry option and its Xbox achievements
      setting
    * a Cleanup scan now writes each category's size to the log, and
      the NVIDIA settings window keeps a log of what the driver said

Also in 1.4 (built as 1.3.2, never released on its own)
- Unused services off (Services & memory). One option that works out
  which services THIS PC has no use for and turns them all off:
    * every service on the Services page's "not needed" list
    * Bluetooth, when there is no adapter or nothing is paired
    * Wi-Fi, when there is no adapter, or on a wired desktop with no
      saved network
    * fingerprint / face sign-in and smart cards without a reader
    * VPN and dial-up when no connection is set up
    * folder sharing when nothing is shared
    * remote management when the PC is not on a company domain
    * mail sync and Game Bar recording when those apps are gone
  A check that cannot be made counts as "in use", so it leans towards
  leaving things on. Preview lists each service with its reason first.
  Every one it turns off shows on the Services page with a Turn on
  button, and one you turn back on is not turned off again. Revert and
  Undo put all of them back. Windows Update, Store, Xbox, audio,
  security and anti-cheat services are never touched.
- Services page: the IPsec keying service is now marked as needed, as
  Xbox networking (party chat, multiplayer) depends on it.
- After-restart forecast. The summary at the end of a run used to show
  the counts before and straight after, which barely move until Windows
  restarts. It now shows where they will land:
    Processes ......... 131 now -> about 118 after a restart
    Running services .. 84 now  -> about 71 after a restart
  The forecast counts services that are switched off but still running,
  and the processes that only exist to host them. Services set to
  manual are counted as staying, so it leans towards the higher number.
- The Services page shows the same forecast next to the live counts.

New in 1.3 / 1.3.1
- NVIDIA driver settings (GPU & display > Open). Reads the global
  settings from NVIDIA Control Panel and sets four of them in one go:
    Power management mode ... Prefer maximum performance
    Low Latency Mode ........ On
    Shader cache size ....... Unlimited
    Vertical sync ........... Off (1.3.1: lowest latency, games run
                              uncapped; expect tearing without VRR)
  The driver frame cap is shown but not changed. Each write
  is read back from the driver. The values that were there before are
  kept, and "Put back" restores them. It uses NVAPI, the interface that
  ships with the NVIDIA driver: nothing is installed, no kernel driver.
  A game with its own profile in NVIDIA Control Panel keeps its values.
- Sidebar: PC check, My PC and BIOS sit together under THIS PC.
  Restore & logs has its own place at the bottom.
- Getting around: Alt+Left / Alt+Right or the back and forward buttons
  on a mouse move between the pages you opened. Ctrl+1 to Ctrl+9 opens
  a page. Page Up / Page Down / Ctrl+Home / Ctrl+End scroll it. Clicking
  the page that is already open returns to the top. F1 lists it all.
- Search: type a page name and press Enter to open that page.
- My PC: click any value to copy it. The graphics card's slot link
  (lanes and PCIe generation) is listed.

New in 1.2
- My PC: a new page listing this PC's hardware in detail: Windows,
  motherboard and BIOS, processor, memory, graphics, displays, storage,
  network and audio. "Copy all" puts it on the clipboard. Read-only.
- Live CPU clock: the clock of every logical processor once a second,
  with the fastest core, the average and the highest seen. It only runs
  while the My PC page is open.
- Memory as tuned in the BIOS: the speed and voltage the BIOS has set,
  the kit's rated speed and CAS latency decoded from its part number,
  and a note when the kit runs below its rating (XMP / EXPO off).
- Not shown, on purpose: memory timings (CL, tRCD, tRP, tRAS), live
  voltages and Curve Optimizer values. Windows does not expose them
  without a kernel driver, and this app does not load one.

New in 1.1
- Services page (Tools). Lists every running service, says what it is for
  and gives a switch to the ones that can go:
    Not needed ... nothing on a gaming PC uses it. One button turns all of
                   these off.
    Optional ..... you lose the feature it names (VPN, file sharing,
                   printing, Bluetooth, clipboard history and so on).
    Third-party .. installed by a program; asks before turning off.
    Needed ....... Windows, the Store, Xbox, security and anti-cheat
                   services: listed under "Show: all running", no switch.
  Anything turned off there can be turned back on from the same page, with
  its original start type. Fewer services means fewer processes after a
  restart.

New in 1.0 (first full release; version numbers start again here)
- Shorter cards: each setting shows what it does in one paragraph.
  "Details" opens the reasoning, the cost and the exact changes.
- Fewer pages: Privacy and Apps are one page, Disk and Hardware are one
  page, Install is now Browsers. The Registry page was dissolved earlier.
- Less on screen: the header shows CPU, GPU and memory; the sidebar shows
  a number only where something is ticked or a filter is on; per-page
  presets are Select all and Clear (full presets are under Profile).
- With Not applied, Applied or Ticked selected, the sidebar numbers show
  how many settings each page is listing.
- The scan lists installed Store apps once instead of twice.
Earlier builds were numbered 2.x to 4.1; their notes follow.

New in 4.1
- Sidebar regrouped into Tweaks, Debloat and Tools. The Registry page is
  gone: its settings moved to the pages they relate to (Performance,
  Desktop, Services & memory, Updates & drivers, Privacy).
- With Not applied, Applied or Ticked selected, or while searching, the
  number beside each page is how many settings that page is showing.
- Wording tightened throughout.

New in 4.0
- PC check > Stability details: decodes the crash and hardware-error logs
  of the last 30 days. CPU errors per core (with what to change in Curve
  Optimizer / the undervolt), memory errors, PCIe link errors, each
  blue-screen code in plain words, hard resets, graphics driver resets and
  the programs that crashed most.
- PC check > Background load: a 10-second measurement of what uses the CPU
  while the PC idles, and how much time drivers spend handling hardware
  (high driver load is stutter no tweak fixes).
- Test mouse polling rate (now on the Mouse page): live report rate, steadiness
  and longest gap. Reads mouse movement only while its window is open.
- New tweaks:
    Wi-Fi power saving off .............. Network page, Wi-Fi PCs only
    Don't lower game volume during calls  Registry page
    End task on the taskbar ............. Registry page
- New versions also appear on the GitHub Releases page.

New in 3.9 (look only, no behaviour changes)
- One text line: page titles, captions and card text all start at the
  same x; cards and buttons stick out past it. Same in the sidebar.
- One hue: every background, border, text shade and the accent is a
  shade of the same blue.
- Pop-ups dim the whole window behind them as a single layer.
- Smoother glow around the black hole; button labels stay on one line.

New in 3.8
- Updates. The app looks for a newer version when it starts (one request
  to GitHub, nothing else) and says so at the bottom left. Nothing
  downloads until you press Update now. A download replaces the app only
  if it came from the app's own GitHub releases, matches the SHA-256
  published with it, and really is a newer Event Horizon build. The old
  file is kept until the new one has started.
  Restore & logs page: Check for updates, and a switch to stop the
  start-up check.
- Always runs its engine in 64-bit PowerShell, by full path. If a PC's
  PATH led to the 32-bit one, system-wide settings were written to a
  place Windows never reads, restore points failed with "Provider load
  failure", and a "problem starting fthsvc.dll" box appeared. The engine
  also restarts itself in 64-bit if it is ever started in 32-bit, and
  logs which one it is running in.
- The "fthsvc.dll" pop-up is gone: that file is only called where it
  exists.
- Remove bloat apps no longer tries to remove Edge's Game Assist (it is
  part of Edge and Windows refuses), and the scan ignores apps Windows
  marks as non-removable, so the card can read as applied.
- Memory compression: where the Windows command for it is missing, the
  log says to use SysMain off instead of failing with a script error.

New in 3.7
- "Keep Xbox Game Bar" is replaced by a normal switch, Xbox Game Bar off
  (Performance page). It no longer depends on Remove bloat apps. It removes
  the app, blocks capture by policy and stops Win+G and the controller
  button opening it, so it stays off even if Windows keeps the app.
  Skipped on dual-CCD Ryzen, which needs Game Bar. Remove bloat apps now
  leaves Game Bar to this switch.
- After every Apply the engine reads each tweak back from Windows and
  prints VERIFY lines: how many held, and which did not.
- Tweaks that could never show as applied:
    NVIDIA telemetry .... a driver with no telemetry tasks now reads as done
    Hide Widgets ........ Windows blocks scripts from the old value, so the
                          Widgets policy is used instead
    Remove bloat apps ... judged on the whole app list, not a sample of 7
    Updater tasks ....... none on the PC now reads as done
- Two registry writes Windows never allowed are gone (no more warnings).
  Services Windows protects (DPS and the two diagnostic hosts) are tried
  through the service manager and otherwise reported as protected.
- Resizable BAR check reads the card's real memory allocation, including
  windows over 4 GB. It no longer says "off" when the BIOS has it on.
- A failed restore point now says why (a disabled shadow-copy service, a
  policy, or Windows' own restore component failing to load).

New in 3.6
- Uninstaller finds more leftovers:
    services ........ background services whose program file was inside the
                      removed folder. Registry backup first, then removed.
                      Windows, Xbox and anti-cheat services are never offered.
    tasks ........... scheduled tasks that run something from the removed
                      folder (never Microsoft's own). Exported first.
- Dead entries: a program whose uninstaller file no longer exists shows
  "Remove entry" instead of "Uninstall". The list entry is backed up and
  removed, then the normal leftover search runs.
- Sort the program list by size, name or newest install.
- "Restore last removal" walks back one removal per press, newest first.
- Fix: a program that registered a shared folder (for example all of
  Program Files) as its install location could make unrelated start-up
  entries look like its leftovers, or hide another program's real ones.
  Shared folders no longer count as anyone's install folder, and matches
  are made on whole folder names only.
- Faster: one scan asked Windows for the graphics card three or four times
  and for the installed-app list once per app. Each is now asked once per
  run. PC check makes 13 hardware queries instead of 22.
- Source tidy-up: the main window code is split into one file per page.

New in 3.5
- Uninstaller page (DEBLOAT group). Lists installed desktop programs with
  size and install date. Uninstall runs the program's OWN uninstaller, then
  looks for what it left behind:
    folders ......... the install folder, plus folders named after the
                      program in Program Files, ProgramData and AppData
    registry ........ HKCU / HKLM Software keys named after the program
    shortcuts ....... Start menu and Desktop
    start-up ........ Run entries pointing into its old folder
  You get the list and tick what goes. Your own settings and saves (AppData
  and your part of the registry) start unticked.
- Nothing is deleted outright. Leftovers move to a quarantine folder under
  C:\ProgramData\EventHorizon\removed, registry keys are exported to .reg
  first (no backup = the key is left alone). "Restore last removal" puts it
  all back; "Empty quarantine" is the only thing that deletes for good.
- Strict matching, on purpose. Only things named exactly after the program.
  Never a folder another installed program lives in, never a shared name
  (Steam, Microsoft, NVIDIA...), never Documents / Desktop / Downloads,
  never Windows. If a folder is still there but not safe to offer, the log
  says so and leaves it to you.
- Protected: Riot Vanguard, Visual C++ redistributables, .NET runtimes,
  WebView2, Edge and Windows components show up in the list but have no
  Uninstall button.
- Store apps are not in this list (those are on the Apps page).
- BIOS page and the hand-check list on PC check: the switches are gone.
  They never changed a setting, so they are plain suggestions now.

New in 3.4
- Header: the graphics card sits next to the CPU, with its video memory
  (read from the driver's own 64-bit figure, not the Windows one that stops
  at 4 GB).
- Copy specs copies PC specs only: Windows, CPU, the actual GPU and its
  memory, RAM kit, motherboard, display. No process count, no app line.
- PC check, new rows:
    Resizable BAR / Above 4G Decoding ... read from the card's memory map
                                          (Windows cannot read the BIOS
                                          switch itself); links to the BIOS
                                          page when off
    Monitor cable ....................... warns when the screen is driven by
                                          the motherboard port, not the card
    GPU slot ............................ x16 / x8 / x4 and PCIe generation
    Power plan .......................... now a proper row with a fix link
    Game Bar ............................ says whether it is really gone
  Save report writes specs + results to a text file.
- Sync advice is your call: the G-SYNC / FreeSync tips give both setups
  (uncapped for least input delay, or VRR with a cap about 3 under refresh
  for tear-free pacing) instead of recommending one. Reflex 2 games: NVIDIA
  says run uncapped.
- BIOS page: C-states advice depends on the CPU. Single-CCD Ryzen and Intel
  get a "your call" card with the trade; two-CCD Ryzen keeps the warning.
- Fixed: app removal claimed success without checking. It now stops Game
  Bar's helper processes first, retries per user, and says so plainly when
  Windows refuses.
- Fixed: a startup entry with nothing recorded to run showed a blank line.

New in 3.3
- Get the latest BIOS (BIOS page): reads the motherboard and the installed
  BIOS version and date, and one button opens the maker's own download page
  for that exact board. The newest version is at the top of that page.
    ASUS, MSI, ASRock ...... straight to the board's BIOS page
    Gigabyte ............... a search of gigabyte.com for the board (their
                             addresses include a board revision Windows
                             does not report reliably)
    Dell, HP, Lenovo ....... their support page, with the service tag /
                             serial copied to the clipboard to paste in
    ASUS laptops ........... straight to the model's BIOS page
    everyone else .......... a search limited to the maker's own website;
                             unknown makers get a plain web search and a
                             warning to download only from the maker
  "Wrong page?" underneath always offers the search instead.
  The app downloads nothing and flashes nothing, and makes no web requests
  of its own: it opens your browser.
- The what-to-set list is split by platform; you only see your own side.
    AMD ONLY: CPPC Dynamic Preferred Cores and Global C-state Control on
      two-CCD Ryzen, Memory Context Restore on AM5 (start-up time), optional
      PBO + Curve Optimizer.
    INTEL ONLY: Intel Default Settings on 13th/14th gen, Application
      Optimization (Dynamic Tuning / DTT) on P+E-core chips, optional
      Intel 200S Boost on Core Ultra 200S K-series.
  The leave-alone list gained E-cores and Intel VMD/RST.
- Fixed: a desktop PC on a USB UPS was treated as a laptop (it reports a
  battery). Laptop detection now goes by chassis type first. That affected
  the power-plan recommendation, not just this page.

New in 3.2: BIOS page (SYSTEM group)
- What it does NOT do: write BIOS settings. Windows has no supported way to
  change them on consumer motherboards; the unofficial tools write raw
  firmware memory and can leave a PC that won't start. Not shipping that.
- Read from this PC (read-only): board and BIOS version/age, UEFI or legacy
  install, Secure Boot, TPM (and the old AMD fTPM stutter BIOSes), whether a
  memory profile is active, cores hidden by a vendor "turbo" mode, and on
  Intel 13th/14th-gen desktop chips whether the microcode has Intel's
  instability fix (0x12B / 0x12F).
- Set these: a list built for this CPU and board, with where each setting
  usually lives on ASUS / MSI / Gigabyte / ASRock. Memory profile, BIOS
  update (with the BitLocker and settings-reset warnings), Resizable BAR,
  Intel Default Settings on 13th/14th gen, CPPC on two-CCD Ryzen, optional
  PBO + Curve Optimizer on AMD. Ticks are remembered.
- Leave these alone: Secure Boot, TPM, IOMMU, virtualization, CSM, C-states,
  SMT, vendor X3D turbo modes, and why.
- Restart into BIOS: one button, same request as Settings > Recovery >
  Advanced startup > UEFI Firmware Settings. No boot setting is edited.
- Save my list / Copy my list: you can't see the app from inside the BIOS,
  so put the list on your phone first.
- PC check's RAM row now links here.

New in 3.1
- PC check page (under Overview): "Check my PC" now shows its results as a
  list, worst first, each marked OK / LOOK / NOTE with a link to the page
  that fixes it. Copy results puts the lot on the clipboard. Read-only.
- Three new checks: blue screens and hardware (WHEA) errors in the last 30
  days, the CPU being throttled by firmware (heat or a power limit), and
  control suites / overlay apps running in the background (Armoury Crate,
  iCUE, Synapse, G HUB, Overwolf and friends).
- Only-you-can-check list on the same page: XMP/EXPO, monitor cable and
  menu, Reflex, mouse polling, wireless receiver placement, chipset driver,
  in-game FPS cap. Ticks are remembered.
- Overview keeps a baseline: processes, services and RAM from before your
  first Apply.
- What's new box once after each update; click the version number in the
  bottom-left corner to see it again.
- Keyboard: Ctrl+Tab / Ctrl+Shift+Tab step through pages, Alt+Left goes back.
- Fixed: opening straight onto Cleanup could block the startup scan.

New in 3.0
- Games page: finds VALORANT, Steam shooters and aim trainers, Epic games
  and osu!, plus anything you add with "Add a game...". Two switches per
  game, both instant and both the same values Windows' own settings write:
    High-performance GPU ........ pins the game to the dedicated card. Only
                                  matters with two GPUs (laptops, monitor in
                                  the motherboard port).
    Fullscreen optimizations off  true exclusive fullscreen. Contested: on
                                  Windows 11 it usually makes no difference.
                                  Try per game, keep what feels better.
  Switch off = value removed. HKCU only; not Image File Execution Options.
- Share codes: Profile > Copy share code puts your ticked setup on the
  clipboard as one line (EH1-...). Profile > Paste share code loads one.
  Risky options never arrive ticked, same rule as importing a file.
- Test my connection: 25 pings to your router, Cloudflare and Google with
  jitter and loss, and a verdict on whether the problem is your Wi-Fi/cable,
  your provider, or nothing.
- Biggest files: lists the 30 largest files on the Windows drive outside
  Windows and Program Files with "Show in folder". Lists only, never deletes.
- Repair Windows system files: DISM /RestoreHealth then SFC /scannow.
- Reset the network stack: Winsock + TCP/IP reset for a broken connection.
  Wipes manual IP/DNS and the Network tweaks; needs a restart.
- Check my PC now also reports: last boot time, uptime, wired link speed
  (a 100 Mbps link usually means a bad cable) and a restart Windows is
  waiting for.
- Opens on the page you were last on.

Cleanup (new in 2.9)
- Opens with a read-only scan: 17 kinds of leftovers, each with its size,
  item count and where it lives. Nothing is deleted until you press Clean
  selected and confirm.
- Ticked for you: temp files (anything under an hour old is left alone),
  Windows Update downloads, Delivery Optimization cache, error reports and
  crash dumps, servicing logs, C:\AMD / C:\NVIDIA installer leftovers,
  thumbnail cache.
- Your call (off until ticked): Prefetch, shader caches, browser caches
  (cookies, logins, history untouched), Discord/Steam/Spotify/Epic caches,
  Recycle Bin, empty leftover folders in Program Files/ProgramData/AppData,
  loose junk files in the root of C:, and Windows.old (no rollback after).
- Never touched: Documents, Desktop, Downloads, pictures, any program's own
  files. Links/junctions are removed as links, never followed. Files in use
  are skipped. Cleanup is not undoable; that's what the confirm box is for.

Also new in 2.9
- Overview shows "Recommended setup for this PC: N of M in place".
- Green dot in the sidebar on pages where everything reads as applied.
- Search also matches registry value and service names (try "HwSchMode").
- Copy specs: CPU, GPU, RAM, display, process count to the clipboard.
- Fixed: search box lost the keyboard after the first letter when the
  result was on another page.

Startup apps
- Lists everything that launches at sign-in with an on/off switch each.
  Same switch Task Manager uses: instant, nothing uninstalled, switch it
  back on to undo. Takes effect at your next sign-in.
- The header shows the live process count and RAM use; after an Apply
  you get before/after numbers for processes, services and RAM.

Also
- GPU & display: if your main monitor is running below its top refresh
  rate, one button switches it (12 s to confirm, else it switches back).
- Overview: if Windows has put back tweaks you applied before, it says
  which ones and re-ticks them for you.
- Profile menu: export your selection to a file and import one someone
  shared. Options that carry a warning are never switched on by an import.
- Disk: Run TRIM. Network: Test DNS speed. Output panel: Copy.
- Startup apps also lists programs that start from a scheduled task.
- Restore & logs: Revert everything that's applied, and recent runs.
- The window reopens where you left it.

GPU
- NVIDIA vs AMD is auto-detected; only your vendor's tweaks and control
  panel tips are shown, the other vendor's are never applied. Wrong
  guess? Switch it at the top of the GPU page.

CPU / X3D
- Dual-CCD Ryzen (7900X3D, 7950X3D, 9900X3D, 9950X3D, 9900X, 9950X):
  the Ultimate Performance plan is blocked and Game Bar is kept, because
  AMD's driver needs Balanced + Game Mode + Game Bar to put games on the
  right cores. "Ryzen game steering" repairs those three if another
  tweaker broke them. It only appears on these chips.
- Single-CCD X3D (5800X3D, 7800X3D, 9800X3D...) and everything else:
  treated normally; X3D-only options are hidden.

Safety
- Most options are one click. You are only asked to confirm the few that
  are irreversible, can black-screen, or are large.
- You are only prompted to restart when something you changed needs one.
- The Advanced page holds the risky toggles (CPU mitigations off, Memory
  Integrity off, IPv6 tunnels off, Windows Update off, Defender
  antivirus off). All off by
  default, all reversible, each asks first, and no profile or
  recommendation ever ticks them.
- A restore point is created before every Apply.
- Revert selected: resets just the ticked tweaks to what Windows ships
  (real stock values, not just deleted keys). Works for registry tweaks,
  the power plan, DNS, MSI mode, and the service toggles (printing,
  Bluetooth, Wi-Fi, indexing, SysMain, touch keyboard, hibernate).
- Undo last run: puts back everything the last run changed. Removed apps
  come back from the Store.
- Logs and undo journals: C:\ProgramData\EventHorizon
- Never touched: Secure Boot, TPM, IOMMU, Exploit Protection, boot
  settings (bcdedit), Riot Vanguard, Store, Xbox app. Windows Update
  stays on unless you switch it off yourself on the Advanced page.
  Timer resolution is deliberately left alone.

Tested against a simulated Windows registry, not yet on a real install.
Try it in a VM, or make your own restore point first.
