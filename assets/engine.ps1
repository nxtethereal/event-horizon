<#
  Event Horizon engine. Every read and every change the app makes goes through this script.
  Windows 11 x64, 24H2 / 25H2, Windows PowerShell 5.1, administrator.

  Never touched: Secure Boot, TPM, UEFI settings, IOMMU, Exploit Protection, vgc / vgk.
  Only when asked for by name: Memory Integrity (-NoHVCI), Windows Update (-NoWindowsUpdate),
  the Store and Xbox services (-RemoveParts), left-over boot timer flags (-TweakFix).

  Every registry, service and power-plan change is written to an undo journal first (-Undo).
  -DryRun previews, -Detect reads the current state, -VanguardCheck lists what Vanguard looks at.
#>

[CmdletBinding()]
param(
    [switch]$DryRun,
    [switch]$Report,
    [switch]$Detect,
    [switch]$VanguardCheck,
    [switch]$Benchmark,
    [switch]$InstallBrave,
    [switch]$DebloatBrave,
    [switch]$RemoveDefender,
    [switch]$IAcceptDefenderRisk,
    [switch]$Aggressive,
    [switch]$NoHibernate,
    [switch]$ReclaimDisk,
    [switch]$FixOpeners,
    [switch]$NoIndexing,
    [switch]$NoSysMain,
    [switch]$NoMemoryCompression,
    [switch]$NoPrinting,
    [switch]$NoBackgroundApps,
    [switch]$Minimal,
    [switch]$LeanServices,
    [switch]$GamingTweaks,
    [switch]$InputTweaks,
    [switch]$KeepApps,
    [switch]$KeepTelemetry,
    [switch]$KeepAI,
    [switch]$KeepServices,
    [switch]$KeepFeatures,
    [switch]$KeepOneDrive,
    [switch]$KeepEdge,
    [switch]$KeepPowerPlan,
    [switch]$KeepMouseAccel,
    [switch]$DarkMode,
    [switch]$TaskbarLeft,
    [switch]$CleanTaskbar,
    [switch]$ShowHiddenFiles,
    [switch]$OpenToThisPC,
    [switch]$NoRecentItems,
    [switch]$LongPaths,
    [switch]$NoStoreAutoUpdates,
    [switch]$HagsOn,
    [switch]$WindowedVRR,
    [switch]$NoMPO,
    [switch]$NoWakeTimers,
    [switch]$StartNoRecommended,
    [switch]$HideHomeGallery,
    [switch]$ShowSeconds,
    [switch]$CompactExplorer,
    [switch]$CloudflareDNS,
    [string]$RegTweaks = '',
    [string]$RemoveParts = '',
    [string]$SwapApps = '',
    [string]$KeepBloat = '',
    [switch]$InstallFirefox,
    [switch]$InstallChrome,
    [switch]$InstallOperaGX,
    [switch]$InstallVivaldi,
    [switch]$RemoveEdge,
    [switch]$MsiMode,
    [switch]$NoMitigations,
    [switch]$NoHVCI,
    [switch]$NoWindowsUpdate,
    [switch]$NvLean,
    [switch]$SessionPlan,
    [switch]$SessionStop,
    [switch]$SessionRestore,
    [string]$SessionExtra,
    [switch]$SessionRec,
    [switch]$Tweaks,
    [string]$TweakFix,
    [int]$CoreProbe,
    [int]$MouseIrq,
    [int]$TryShallowIdle,
    [switch]$ShallowIdle,
    [switch]$ShallowIdleOff,
    [switch]$NvmeAwake,
    [switch]$NvmeAwakeOff,
    [switch]$OffloadPlan,
    [string]$Offload,
    [switch]$OffloadOff,
    [switch]$DevicePlan,
    [string]$DeviceOff,
    [string]$DeviceOn,
    [switch]$UsbMap,
    [switch]$IrqAudit,
    [switch]$RamCheck,
    [int]$BusyNow,
    [switch]$RecStart,
    [switch]$RecStop,
    [string]$RecGame,
    [switch]$LabState,
    [switch]$UpdateInfo,
    [switch]$UpdateRollback,
    [switch]$NoTeredo,
    [string]$DnsProvider = '',
    [switch]$MsiNic,
    [switch]$Cleanup,
    [string]$RevertTweaks = '',
    [string]$SwitchOff = '',
    [string]$StillOn = '',
    [switch]$TouchList,
    [switch]$Quick,
    [switch]$NvTelemetry,
    [switch]$AmdUlps,
    [string]$GpuVendor = 'auto',
    [switch]$NoTouchKeyboard,
    [switch]$NoConnectedDevices,
    [switch]$SvcTrim,
    [switch]$NoPushNotifications,
    [switch]$GroupServices,
    [switch]$NoBluetooth,
    [switch]$NoWifi,
    [switch]$KeepGameBar,
    [switch]$NoGameBar,
    [switch]$ForceGameBarRemoval,
    [switch]$XboxAchievements,
    [switch]$NicTweaks,
    [switch]$SnappyUI,
    [switch]$NoVendorBloat,
    [switch]$NoDriverUpdates,
    [switch]$Undo,
    [string]$UndoFile = '',
    [switch]$NoRestorePoint,
    [switch]$X3dSteering,
    [switch]$NvPstate,
    [switch]$NoNagle,
    [switch]$ShaderCache,
    [switch]$UsbLpm,
    [switch]$WifiMaxPerf,
    [switch]$NoAutoEncrypt,
    [switch]$NoSyncServices,
    [switch]$NoUpdaterTasks,
    [switch]$DebloatChrome,
    [switch]$NoNetDiscovery,
    [switch]$PinWindowsVersion,
    [switch]$Trim,
    [switch]$DnsTest,
    [switch]$CleanScan,
    [string]$CleanRun = '',
    [switch]$RestorePoint,
    [switch]$FlushDns,
    [switch]$StartupTasks,
    [string]$StartupTaskSet = '',
    [switch]$StartupTaskOn,
    [switch]$RestartExplorer,
    [switch]$PingTest,
    [switch]$Repair,
    [switch]$NetReset,
    [switch]$BigFiles,
    [switch]$BiosInfo,
    [switch]$AppList,
    [string]$AppRemove = '',
    [string]$AppLeftovers = '',
    [string]$AppClean = '',
    [string]$AppItems = '',
    [string]$AppForget = '',
    [switch]$Stability,
    [switch]$Specs,
    [switch]$SvcList,
    [switch]$ProcList,
    [string]$ProcClose = '',
    [int]$PauseUpdates = 0,
    [switch]$ResumeUpdates,
    [string]$SvcOff = '',
    [string]$SvcOn = '',
    [switch]$LoadSample,
    [switch]$AppRestore,
    [switch]$AppPurge,
    [switch]$RebootFirmware,
    [switch]$AllDevicePower,
    [switch]$NoDiskSleep,
    [string]$CpuClass = 'auto',
    [string]$LogDir = "$env:ProgramData\EventHorizon"
)

# 32-bit PowerShell writes HKLM\SOFTWARE into a view Windows ignores, so start again in the 64-bit one.
if ([Environment]::Is64BitOperatingSystem -and -not [Environment]::Is64BitProcess -and $env:OS -eq 'Windows_NT' -and $PSCommandPath) {
    $ps64 = Join-Path $env:WINDIR 'Sysnative\WindowsPowerShell\v1.0\powershell.exe'
    if (Test-Path $ps64) {
        $relaunch = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $PSCommandPath)
        foreach ($k in $PSBoundParameters.Keys) {
            $v = $PSBoundParameters[$k]
            if ($v -is [System.Management.Automation.SwitchParameter]) { if ($v.IsPresent) { $relaunch += "-$k" } else { $relaunch += "-${k}:`$false" } }
            else { $relaunch += "-$k"; $relaunch += "$v" }
        }
        & $ps64 @relaunch
        exit $LASTEXITCODE
    }
}

$ErrorActionPreference = 'Continue'
$script:Changes = New-Object System.Collections.ArrayList
$script:Clock = [Diagnostics.Stopwatch]::StartNew()
$script:GuidRx = '[0-9a-fA-F]{8}-(?:[0-9a-fA-F]{4}-){3}[0-9a-fA-F]{12}'

# Presets and parent switches turn other switches on, unless that switch was passed explicitly (so -LeanServices
# -NoIndexing:$false keeps the indexer).
$script:Bound = $PSBoundParameters

$script:CimOnce = @{}
function Get-CimOnce([string]$Class, [switch]$Stop) {
    if (-not $script:CimOnce.ContainsKey($Class)) {
        try { $script:CimOnce[$Class] = @(Get-CimInstance $Class -ErrorAction Stop) }
        catch { if ($Stop) { throw }; return $null }
    }
    return $script:CimOnce[$Class]
}
function Enable-Implied { param([string[]]$Names)
    foreach ($n in $Names) { if (-not $script:Bound.ContainsKey($n)) { Set-Variable -Name $n -Value ([switch]$true) -Scope Script } }
}
if ($Minimal) {
    Enable-Implied 'NoHibernate','ReclaimDisk','GamingTweaks','InputTweaks','SnappyUI','NoVendorBloat','DebloatBrave','LeanServices'
}
if ($LeanServices) {
    Enable-Implied 'NoSysMain','NoIndexing','NoBackgroundApps','Aggressive','GroupServices','NoMemoryCompression'
}
if ($GamingTweaks) { Enable-Implied 'NicTweaks' }
if ($InstallBrave) { Enable-Implied 'DebloatBrave' }

# Services this script refuses to disable, whatever list they end up in.
$script:NeverTouch = @(
    'vgc','vgk',                                              # Riot Vanguard
    'XblAuthManager','XblGameSave','XboxNetApiSvc','XboxGipSvc',
    'GamingServices','GamingServicesNet',                     # Xbox app / Game Pass
    'wuauserv','UsoSvc','BITS','DoSvc','WaaSMedicSvc','TrustedInstaller', # Windows Update
    'InstallService','AppXSvc','ClipSVC','LicenseManager','TokenBroker','wlidsvc', # Store
    'CryptSvc','TBS','Winmgmt','EventLog','BFE','mpssvc','WpnService','iphlpsvc'
)

$script:SvcMark     = 'HKLM:\SOFTWARE\EventHorizon\Services'
$script:SvcTrimMark = 'HKLM:\SOFTWARE\EventHorizon\ServicesTrim'
$script:SvcTrimKeep = 'HKLM:\SOFTWARE\EventHorizon\ServicesKeep'    # never offered again: Windows protects it, or it was turned back on by hand

# Plumbing
function Get-DimmName { param($Module, $All)
    $loc = "$($Module.DeviceLocator)".Trim(); $bank = "$($Module.BankLabel)".Trim()
    if ($bank -and @($All | Where-Object { "$($_.DeviceLocator)".Trim() -eq $loc }).Count -gt 1) { return "$loc ($bank)" }
    return $loc
}
function Write-Line { param([string]$Msg,[string]$Level='INFO')
    if ($TouchList) { if ($Level -eq 'STEP' -and $Msg -match '\(-([A-Z]\w+)\)') { $script:TouchFor = $Matches[1] }; return }
    $color = 'Gray'
    switch ($Level) {
        'OK'   { $color = 'Green' }
        'WARN' { $color = 'Yellow' }
        'ERR'  { $color = 'Red' }
        'STEP' { $color = 'Cyan' }
        'DRY'  { $color = 'Magenta' }
    }
    $stamp = (Get-Date).ToString('HH:mm:ss')
    if ($env:EVENTHORIZON_APP -or $env:ETHEREALTWEAKS_APP) { Write-Host "@@$Level@@[$stamp] $Msg" }
    else { Write-Host "[$stamp] $Msg" -ForegroundColor $color }
    try { Add-Content -Path $script:LogFile -Value "[$stamp][$Level] $Msg" -ErrorAction SilentlyContinue } catch {}
}

function Test-Admin {
    $id = [Security.Principal.WindowsIdentity]::GetCurrent()
    $p  = New-Object Security.Principal.WindowsPrincipal($id)
    return $p.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

function Get-Snapshot {
    $os = Get-CimOnce Win32_OperatingSystem
    $usedKb = $os.TotalVisibleMemorySize - $os.FreePhysicalMemory
    [pscustomobject]@{
        Processes  = ($procs = @(Get-Process)).Count
        Services   = ($svcs = @(Get-Service | Where-Object { $_.Status -eq 'Running' })).Count
        RamUsedMB  = [math]::Round($usedKb / 1024, 0)
        RamTotalMB = [math]::Round($os.TotalVisibleMemorySize / 1024, 0)
        ProcNames  = @($procs | ForEach-Object { "$($_.ProcessName)" })
        SvcNames   = @($svcs | ForEach-Object { "$($_.Name)" })
    }
}

# What a restart will leave running, worked out from what is switched off but still running now. Services set to
# manual are counted as staying, so this errs towards the higher number. Given the snapshot from before the run, what
# Windows started to carry it out (its installer services and their helpers) counts as going too.
$script:RunHelpers = 'TiWorker','DismHost','Dism','MoUsoCoreWorker','mscorsvw','ngen','ngentask','WindowsPackageManagerServer','CompPkgSrv','backgroundTaskHost','SearchProtocolHost','SearchFilterHost'
function Get-RestartForecast { param($Before, $After)
    $r = [pscustomobject]@{ Ok = $false; GoneServices = 0; GoneProcesses = 0; Helpers = 0 }
    try {
        $root = 'HKLM:\SYSTEM\CurrentControlSet\Services'
        $running = @(Get-CimInstance Win32_Service -ErrorAction Stop | Where-Object { $_.State -eq 'Running' })
        if ($running.Count -eq 0) { return $r }
        $hosts = @{}
        foreach ($s in $running) {
            $off = $false
            try { $off = ((Get-ItemProperty -Path "$root\$($s.Name)" -Name Start -ErrorAction Stop).Start -eq 4) } catch {}
            if (-not $off -and "$($s.Name)" -match '^(.+)_[0-9a-f]{4,8}$') {
                try { $off = ((Get-ItemProperty -Path "$root\$($Matches[1])" -Name Start -ErrorAction Stop).Start -eq 4) } catch {}
            }
            $temp = $false
            if (-not $off -and $Before -and @($Before.SvcNames).Count -gt 0 -and $Before.SvcNames -notcontains "$($s.Name)") {
                try { $temp = ((Get-ItemProperty -Path "$root\$($s.Name)" -Name Start -ErrorAction Stop).Start -eq 3) } catch {}
            }
            if ($off) { $r.GoneServices++ }
            if ($temp) { $r.Helpers++; $off = $true }
            $id = 0; try { $id = [int]$s.ProcessId } catch {}
            if ($id -gt 0) { if (-not $hosts.ContainsKey($id)) { $hosts[$id] = $true }; if (-not $off) { $hosts[$id] = $false } }
        }
        $r.GoneProcesses = @($hosts.Values | Where-Object { $_ }).Count
        if ($Before -and $After) {
            foreach ($h in $script:RunHelpers) { $r.GoneProcesses += [math]::Max(0, @($After.ProcNames | Where-Object { $_ -eq $h }).Count - @($Before.ProcNames | Where-Object { $_ -eq $h }).Count) }
        }
        $r.Ok = $true
    } catch {}
    return $r
}

# Windows reports a mode's refresh rate rounded down, so a 359.97 Hz mode reads as 359. Show the rate it is sold as.
function Get-NominalHz { param($Hz)
    $n = 0; try { $n = [int]$Hz } catch { return $Hz }
    if (($n + 1) -in 24, 30, 50, 60, 75, 90, 100, 120, 144, 165, 170, 175, 180, 200, 240, 280, 300, 360, 390, 480, 500, 540, 600) { return ($n + 1) }
    return $n
}

function Show-Snapshot { param($Snap,[string]$Label)
    Write-Line ("{0,-8} processes: {1,-4} running services: {2,-4} RAM in use: {3} MB / {4} MB" -f `
        $Label, $Snap.Processes, $Snap.Services, $Snap.RamUsedMB, $Snap.RamTotalMB) 'STEP'
}

function Get-CpuInfo {
    $name = ''
    try { $name = "$((Get-CimOnce Win32_Processor | Select-Object -First 1).Name)" } catch {}
    $class = 'other'
    if     ($name -match '9950X3D2')                                       { $class = 'x3d-dualcache' }
    elseif ($name -match '(7900X3D|7950X3D|9900X3D|9950X3D|9965X3D|HX3D)') { $class = 'x3d-dual' }
    elseif ($name -match 'X3D')                                            { $class = 'x3d-single' }
    elseif ($name -match '(9900X|9950X)(?!3D)')                            { $class = 'ryzen-park' }
    elseif ($name -match 'AMD|Ryzen')                                      { $class = 'amd' }
    elseif ($name -match 'Intel')                                          { $class = 'intel' }
    if ($CpuClass -and $CpuClass -ne 'auto') { $class = $CpuClass }
    # DualCcd = "games are steered by Game Bar + Balanced + AMD's driver": never break those three.
    $dual = $class -in 'x3d-dual','x3d-dualcache','ryzen-park'
    [pscustomobject]@{ Name = $name.Trim(); DualCcd = $dual; Class = $class; X3D = ($class -like 'x3d-*') }
}

function Get-SvchostServiceNames {
    Get-ChildItem -Path 'HKLM:\SYSTEM\CurrentControlSet\Services' -ErrorAction SilentlyContinue | ForEach-Object {
        $ip = $null
        try { $ip = "$((Get-ItemProperty -Path $_.PSPath -Name ImagePath -ErrorAction Stop).ImagePath)" } catch {}
        if ($ip -match 'svchost\.exe') { $_.PSChildName }
    }
}

function Get-FsutilValue {
    param([string[]]$QueryArgs)
    $out = ''
    try { $out = (& fsutil.exe @QueryArgs 2>$null) -join ' ' } catch {}
    if ($out -match '(?:=|is:)\s*(\d+)') { return [int]$Matches[1] }
    return $null
}

function Test-SystemDiskIsHdd {
    try {
        $part = Get-Partition -DriveLetter ("$env:SystemDrive".TrimEnd(':')) -ErrorAction Stop
        $disk = Get-PhysicalDisk -ErrorAction Stop | Where-Object { "$($_.DeviceId)" -eq "$($part.DiskNumber)" }
        return ("$($disk.MediaType)" -eq 'HDD')
    } catch { return $false }
}

function Get-ActivePowerScheme {
    $line = ''
    try { $line = (& powercfg.exe /getactivescheme 2>$null) -join ' ' } catch {}
    if ($line -match $script:GuidRx) { return $Matches[0] }
    return $null
}

# Power-plan values (journaled)
function Get-PowerValue { param([string]$Sub,[string]$Setting,[string]$Mode='AC')
    # /qh also lists hidden settings. The labels are translated on non-English Windows, so nothing is matched by name:
    # the last two 0x values printed are always AC then DC.
    try {
        $t = (& powercfg.exe /qh SCHEME_CURRENT $Sub $Setting 2>$null) -join "`n"
        $hex = [regex]::Matches($t, '0x([0-9a-fA-F]{8})')
        if ($hex.Count -ge 2) {
            $i = $hex.Count - 2; if ($Mode -eq 'DC') { $i = $hex.Count - 1 }
            return [convert]::ToInt64($hex[$i].Groups[1].Value, 16)
        }
    } catch {}
    return $null
}
function Set-PowerValue { param([string]$Sub,[string]$Setting,[int]$Value,[string]$Mode='AC',[string]$What='')
    $old = Get-PowerValue $Sub $Setting $Mode
    if ($null -eq $old -and $What) { Write-Line "POWER $What : this PC does not have that setting; skipped" 'INFO'; return $false }
    if ($null -ne $old -and $old -eq $Value) { if ($What) { Write-Line "POWER $What : already set" 'OK' }; return $true }
    $verb = '/setacvalueindex'; if ($Mode -eq 'DC') { $verb = '/setdcvalueindex' }
    & powercfg.exe $verb SCHEME_CURRENT $Sub $Setting $Value
    if ($null -ne $old) { Save-Undo @{ kind='pwrval'; scheme=(Get-ActivePowerScheme); sub=$Sub; setting=$Setting; mode=$Mode; oldValue=$old } }
    if ($What) { Write-Line "POWER $What" 'OK' }
    return $true
}

# Undo journal
function Save-Undo { param([hashtable]$Entry) [void]$script:Changes.Add($Entry) }

# Journals and quarantine records are replayed with administrator rights, so they have to come from an administrator.
# Files this app writes belong to Administrators (or whatever this elevated session creates files as); one that a
# normal program dropped into the folder belongs to the user account and is refused.
function Test-TrustedFile { param([string]$Path)
    if ($env:OS -ne 'Windows_NT') { return $true }
    try {
        $o = (Get-Acl -LiteralPath $Path -ErrorAction Stop).GetOwner([Security.Principal.SecurityIdentifier]).Value
        if ($o -in 'S-1-5-32-544', 'S-1-5-18' -or $o -like 'S-1-5-80-*') { return $true }
        return ($o -eq [Security.Principal.WindowsIdentity]::GetCurrent().Owner.Value)
    } catch { return $false }
}

function Write-UndoJournal {
    if ($script:Changes.Count -eq 0) { return }
    $path = Join-Path $script:LogDir ("undo-{0}-{1}.json" -f (Get-Date -Format 'yyyyMMdd-HHmmss-fff'), (Get-Random -Maximum 9999))
    ConvertTo-Json -InputObject @($script:Changes) -Depth 6 | Set-Content -Path $path -Encoding UTF8
    Write-Line "Undo journal written: $path" 'OK'
}

# Registry helpers (journaled)
function Open-RegKey {
    param([string]$Path)
    if ($Path -match '^(?:Registry::)?(HKLM:|HKCU:|HKEY_LOCAL_MACHINE|HKEY_CURRENT_USER|HKEY_USERS)\\(.*)$') {
        $root = switch ($Matches[1]) { { $_ -in 'HKLM:','HKEY_LOCAL_MACHINE' } { [Microsoft.Win32.Registry]::LocalMachine } 'HKEY_USERS' { [Microsoft.Win32.Registry]::Users } default { [Microsoft.Win32.Registry]::CurrentUser } }
        return $root.OpenSubKey($Matches[2].TrimEnd('\'), $false)
    }
    throw "not a registry path: $Path"
}
function Get-RegSubKeyNames {
    param([string]$Path)
    $k = $null
    try { $k = Open-RegKey $Path; if ($k) { return @($k.GetSubKeyNames()) }; return @() } catch { return @() } finally { if ($k) { $k.Close() } }
}
function Get-RegValueNames {
    param([string]$Path)
    $k = $null
    try { $k = Open-RegKey $Path; if ($k) { return @($k.GetValueNames() | ForEach-Object { if ($_ -eq '') { '(default)' } else { $_ } }) }; return @() } catch { return @() } finally { if ($k) { $k.Close() } }
}
function Test-RegKey {
    param([string]$Path)
    $k = $null
    try { $k = Open-RegKey $Path; return [bool]$k } catch { return $false } finally { if ($k) { $k.Close() } }
}
function Read-RegValue {
    param([string]$Path,[string]$Name)
    $k = $null
    try {
        $k = Open-RegKey $Path; if (-not $k) { return $null }
        $v = $k.GetValue($(if ($Name -eq '(default)') { '' } else { $Name }), $null)
        if ($v -is [int] -and $v -lt 0) { return [BitConverter]::ToUInt32([BitConverter]::GetBytes($v), 0) }
        return ,$v
    } catch { return $null } finally { if ($k) { $k.Close() } }
}
# The registry type of a value that was read, so Undo writes it back as what it was: a text "4000" stays text.
function Get-ValueType($Value, [string]$Fallback = 'DWord') {
    if ($null -eq $Value) { return $Fallback }
    if ($Value -is [string]) { if ($Fallback -eq 'ExpandString') { return 'ExpandString' }; return 'String' }
    if ($Value -is [byte[]]) { return 'Binary' }
    if ($Value -is [string[]]) { return 'MultiString' }
    if ($Value -is [long] -or $Value -is [uint64]) { return 'QWord' }
    return 'DWord'
}
function Test-SameValue($Old, $New, [string]$Type) {
    if ($null -eq $Old) { return $false }
    if ((Get-ValueType $Old $Type) -ne $Type) { return $false }
    if ($Type -eq 'DWord') { try { return ((([int64]$Old) -band 4294967295) -eq (([int64]$New) -band 4294967295)) } catch { return $false } }
    if ($Type -eq 'String' -or $Type -eq 'ExpandString') { return ("$Old" -ceq "$New") }
    return $false
}
function Remove-RegValue { param([string]$Path,[string]$Name)
    if (-not (Test-Path $Path)) { return }
    $old = $null; $had = $false
    try {
        $item = Get-ItemProperty -Path $Path -ErrorAction Stop
        if ($item.PSObject.Properties.Name -contains $Name) { $old = $item.$Name; $had = $true }
    } catch {}
    if (-not $had) { return }
    if ($DryRun) { Write-Line "REG  would reset $Path :: $Name (delete -> Windows default)" 'DRY'; return }
    try {
        Remove-ItemProperty -Path $Path -Name $Name -ErrorAction Stop
        Save-Undo @{ kind='reg'; path=$Path; name=$Name; type=(Get-ValueType $old); hadValue=$had; oldValue=$old; keyExisted=$true; newValue=$null }
        Write-Line "REG  reset $Path :: $Name (Windows default)" 'OK'
    } catch { Write-Line "REG  could not reset $Path :: $Name" 'WARN' }
}
# -TouchList: a silent preview that lists what the given options would write, for switching one of them off again.
$script:Touched = New-Object System.Collections.Generic.List[string]
$script:TouchFor = ''
function Add-Touch([string]$Item) { if ($TouchList) { $script:Touched.Add("$($script:TouchFor)>$Item") } }
$script:Already = 0
function Set-Reg { param([string]$Path,[string]$Name,$Value,[string]$Type='DWord')
    if ($TouchList) { Add-Touch "reg|$Path|$Name|$Type|$Value"; return }
    if (Test-SameValue (Read-RegValue $Path $Name) $Value $Type) { $script:Already++; return }
    $isDefault = ($Name -eq '(Default)')
    $existedKey = Test-Path $Path
    $old = $null; $had = $false
    if ($existedKey) {
        try {
            $item = Get-ItemProperty -Path $Path -ErrorAction Stop
            $probe = $Name
            if ($isDefault) { $probe = '(default)' }
            if ($item.PSObject.Properties.Name -contains $probe) { $old = $item.$probe; $had = $true }
        } catch {}
    }
    if ($DryRun) { Write-Line "REG  $Path :: $Name = $Value" 'DRY'; return }
    try {
        if (-not $existedKey) { New-Item -Path $Path -Force -ErrorAction Stop | Out-Null }
        if ($isDefault) { Set-Item -Path $Path -Value $Value -ErrorAction Stop }
        else { New-ItemProperty -Path $Path -Name $Name -Value $Value -PropertyType $Type -Force -ErrorAction Stop | Out-Null }
        if (-not ($had -and (Test-SameValue $old $Value $Type))) {
            Save-Undo @{ kind='reg'; path=$Path; name=$Name; type=$(if ($had) { Get-ValueType $old $Type } else { $Type }); hadValue=$had; oldValue=$old; keyExisted=$existedKey; newValue=$Value }
        }
        Write-Line "REG  $Path :: $Name = $Value" 'OK'
    } catch {
        $ex = $_.Exception
        if ($ex -is [System.Security.SecurityException] -or $ex -is [System.UnauthorizedAccessException] -or $ex.Message -match 'registry access is not allowed|Access is denied') {
            Write-Line "REG  skipped $Path :: $Name (Windows locks this key; nothing else is affected)" 'INFO'
        } else { Write-Line "REG  failed $Path :: $Name ($($ex.Message))" 'WARN' }
    }
}

function Remove-EmptyKey([string]$Path) {
    if ($DryRun -or -not (Test-Path $Path)) { return }
    if ((Get-RegSubKeyNames $Path).Count -eq 0 -and (Get-RegValueNames $Path).Count -eq 0) { Remove-Item -Path $Path -Force -ErrorAction SilentlyContinue }
}
# JSON turns a byte list into plain numbers and a DWORD into whatever fits.
function ConvertFrom-Journal($Val, [string]$Type) {
    if ($Type -eq 'DWord') { $n = [int64]$Val; if ($n -gt 2147483647) { $n -= 4294967296 }; return [int]$n }
    if ($Type -eq 'QWord') { return [long]$Val }
    if ($Type -eq 'Binary') { return ,([byte[]]$Val) }
    if ($Type -eq 'MultiString') { return ,([string[]]$Val) }
    return $Val
}
function Restore-Reg { param($e)
    if (-not (Test-Path $e.path)) {
        if (-not $e.keyExisted) { return }
        New-Item -Path $e.path -Force | Out-Null
    }
    $isDefault = ($e.name -eq '(Default)')
    if ($e.hadValue) {
        $val = $e.oldValue
        $type = "$($e.type)"; if ($type -eq 'DWord' -and $val -is [string]) { $type = 'String' }
        $val = ConvertFrom-Journal $val $type
        if ($isDefault) { Set-Item -Path $e.path -Value $val }
        else { New-ItemProperty -Path $e.path -Name $e.name -Value $val -PropertyType $type -Force | Out-Null }
        Write-Line "restored REG $($e.path) :: $($e.name)" 'OK'
    } else {
        if ($isDefault) { Remove-ItemProperty -Path $e.path -Name '(default)' -ErrorAction SilentlyContinue }
        else { Remove-ItemProperty -Path $e.path -Name $e.name -ErrorAction SilentlyContinue }
        Write-Line "removed  REG $($e.path) :: $($e.name)" 'OK'
        if ($e.keyExisted -eq $false) { Remove-EmptyKey $e.path }
    }
}

function Remove-RegKey { param([string]$Path)
    # Not journaled: only used for keys Windows recreates on its own.
    if (-not (Test-Path $Path)) { return }
    if ($DryRun) { Write-Line "REG  would delete key $Path" 'DRY'; return }
    Remove-Item -Path $Path -Recurse -Force -ErrorAction SilentlyContinue
    Write-Line "REG  deleted key $Path" 'OK'
}

# Service helpers (journaled, guarded)
# Why a restore point failed. This app never touches the services System Restore needs, so name what is off.
function Get-RestoreFailureReason { param([string]$Message)
    $why = @()
    foreach ($s in 'VSS','swprv') {
        $st = $null; try { $st = (Get-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Services\$s" -Name Start -ErrorAction Stop).Start } catch {}
        if ($st -eq 4) { $why += "the $(if ($s -eq 'VSS') { 'Volume Shadow Copy' } else { 'Microsoft Software Shadow Copy Provider' }) service ($s) is disabled; System Restore cannot work until it is set back to Manual" }
    }
    foreach ($n in 'DisableSR','DisableConfig') {
        $pv = $null; try { $pv = (Get-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\SystemRestore' -Name $n -ErrorAction Stop).$n } catch {}
        if ($pv -eq 1) { $why += "System Restore is switched off by policy ($n)" }
    }
    if ($why.Count -gt 0) { return (($why -join '; ') + '.') }
    if ($Message -match 'Provider load failure') { return "Windows' own System Restore component failed to load (Provider load failure). That is a fault in Windows on this PC, not a setting: Repair Windows on the Restore page usually fixes it." }
    return "$Message. Check that System Protection is turned on for $env:SystemDrive (search 'Create a restore point')."
}

function Disable-Svc { param([string]$Name)
    if ($script:NeverTouch -contains $Name) { Write-Line "SVC  refused (protected) $Name" 'WARN'; return }
    $key = "HKLM:\SYSTEM\CurrentControlSet\Services\$Name"
    if (-not (Test-Path $key)) { return }
    if ($TouchList) { Add-Touch "svc|$Name"; return }
    $oldStart = $null
    try { $oldStart = (Get-ItemProperty -Path $key -Name Start -ErrorAction Stop).Start } catch {}
    if ($oldStart -eq 4) { return }
    if ($DryRun) { Write-Line "SVC  disable $Name (was Start=$oldStart)" 'DRY'; return }
    try { Stop-Service -Name $Name -Force -ErrorAction SilentlyContinue } catch {}
    try {
        Set-ItemProperty -Path $key -Name Start -Value 4 -ErrorAction Stop
        Save-Undo @{ kind='svc'; name=$Name; oldStart=$oldStart }
        Write-Line "SVC  disabled $Name" 'OK'
    } catch {
        # The registry key is locked for some services. Ask the service manager instead; it may be allowed where we
        # are not.
        $ok = $false
        try { & sc.exe config $Name start= disabled 2>$null | Out-Null; $ok = ($LASTEXITCODE -eq 0) } catch {}
        if ($ok) { Save-Undo @{ kind='svc'; name=$Name; oldStart=$oldStart }; Write-Line "SVC  disabled $Name" 'OK' }
        else { Write-Line "SVC  left as it is: $Name (Windows protects this service from being disabled)" 'INFO' }
    }
}

# Disables a service that the engine otherwise never touches.
function Disable-SvcExplicit { param([string]$Name)
    $key = "HKLM:\SYSTEM\CurrentControlSet\Services\$Name"
    if (-not (Test-Path $key)) { return }
    $old = $null; try { $old = (Get-ItemProperty -Path $key -Name Start -ErrorAction Stop).Start } catch {}
    if ($old -eq 4) { return }
    if ($DryRun) { Write-Line "SVC  would disable $Name" 'DRY'; return }
    $ok = $false
    try { Set-ItemProperty -Path $key -Name Start -Value 4 -Type DWord -ErrorAction Stop; $ok = $true } catch {}
    if (-not $ok) { try { & sc.exe config $Name start= disabled 2>$null | Out-Null; $ok = ($LASTEXITCODE -eq 0) } catch {} }
    if (-not $ok) { Write-Line "SVC  Windows guards $Name, so it stays as it is (the policy still blocks updating)" 'INFO'; return }
    Save-Undo @{ kind='svc'; name=$Name; oldStart=$old }
    try { Stop-Service -Name $Name -Force -ErrorAction SilentlyContinue } catch {}
    Write-Line "SVC  disabled $Name" 'INFO'
}

function Restore-Svc { param($e)
    $key = "HKLM:\SYSTEM\CurrentControlSet\Services\$($e.name)"
    if ($null -ne $e.oldStart -and (Test-Path $key)) {
        Set-ItemProperty -Path $key -Name Start -Value ([int]$e.oldStart) -ErrorAction SilentlyContinue
        Write-Line "restored SVC $($e.name) -> Start=$($e.oldStart)" 'OK'
    }
}

# Scheduled task / Appx / feature helpers
function Disable-Task { param([string]$Path,[string]$Name)
    if ($TouchList) { Add-Touch "task|$Path|$Name"; return }
    $t = Get-ScheduledTask -TaskPath $Path -TaskName $Name -ErrorAction SilentlyContinue
    if (-not $t) { return }
    if ("$($t.State)" -eq 'Disabled') { $script:Already++; return }
    if ($DryRun) { Write-Line "TASK disable $Path$Name" 'DRY'; return }
    try {
        Disable-ScheduledTask -TaskPath $Path -TaskName $Name -ErrorAction Stop | Out-Null
        Save-Undo @{ kind='task'; path=$Path; name=$Name }
        Write-Line "TASK disabled $Name" 'OK'
    } catch { Write-Line "TASK could not disable $Name" 'WARN' }
}

# The app only names what was asked for; typed by hand, it helps to see what was not.
function Skip-Line([string]$What) { if (-not $env:EVENTHORIZON_APP) { Write-Line "Skipped: $What" 'INFO' } }
$script:AppxAll = $null
$script:ProvCache = $null
function Get-AppxAllOnce {
    if ($null -eq $script:AppxAll) { $script:AppxAll = @(Get-AppxPackage -AllUsers -ErrorAction SilentlyContinue) }
    return $script:AppxAll
}

function Remove-App { param([string]$Pattern)
    if ($TouchList) { Add-Touch "app|$Pattern"; return }
    $hit = @(Get-AppxAllOnce | Where-Object { $_.Name -like $Pattern })
    if ($hit.Count -eq 0) { $hit = $null }
    else { $script:AppxAll = @($script:AppxAll | Where-Object { $_.Name -notlike $Pattern }) }
    if ($null -eq $script:ProvCache) { $script:ProvCache = @(); try { $script:ProvCache = @(Get-AppxProvisionedPackage -Online -ErrorAction Stop) } catch {} }
    $prov = $script:ProvCache | Where-Object { $_.DisplayName -like $Pattern }
    if (-not $hit -and -not $prov) { return }
    if ($DryRun) { Write-Line "APPX would remove $Pattern" 'DRY'; return }
    # Game Bar keeps helper processes running; a package that is in use can refuse to go.
    if ($Pattern -like '*Xbox*Overlay*') {
        foreach ($pn in 'GameBar','GameBarFTServer','GameBarPresenceWriter','XboxGameBarWidgets','XboxGameBarSpotify','GameBarElevatedFT') {
            try { Get-Process -Name $pn -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue } catch {}
        }
    }
    $why = ''
    try { $hit | Remove-AppxPackage -AllUsers -ErrorAction Stop } catch { $why = $_.Exception.Message }
    foreach ($p in $prov) {
        try { Remove-AppxProvisionedPackage -Online -PackageName $p.PackageName -ErrorAction SilentlyContinue | Out-Null } catch {}
    }
    $left = @(Get-AppxPackage -AllUsers $Pattern -ErrorAction SilentlyContinue)
    foreach ($pkg in $left) {
        if (-not $pkg.PackageFullName) { continue }
        try { Remove-AppxPackage -Package $pkg.PackageFullName -ErrorAction Stop } catch { if (-not $why) { $why = $_.Exception.Message } }
        foreach ($u in @($pkg.PackageUserInformation)) {
            $sid = $null; try { $sid = $u.UserSecurityId.Sid } catch {}
            if ($sid) { try { Remove-AppxPackage -Package $pkg.PackageFullName -User $sid -ErrorAction Stop } catch {} }
        }
    }
    $left = @(Get-AppxPackage -AllUsers $Pattern -ErrorAction SilentlyContinue)
    if ($left.Count -gt 0) {
        $why = ("$why" -split "`n")[0].Trim(); if ($why.Length -gt 140) { $why = $why.Substring(0, 140) + '...' }
        Write-Line "APPX could NOT remove $Pattern - Windows kept it$(if ($why) { " ($why)" }). It is still installed." 'WARN'
    } else { Write-Line "APPX removed $Pattern" 'OK' }
}

function Remove-Capability { param([string]$Pattern)
    $caps = $script:CapCache | Where-Object { $_.Name -like $Pattern -and $_.State -eq 'Installed' }
    foreach ($c in $caps) {
        if ($DryRun) { Write-Line "CAP  would remove $($c.Name)" 'DRY'; continue }
        try {
            Remove-WindowsCapability -Online -Name $c.Name -ErrorAction Stop | Out-Null
            Write-Line "CAP  removed $($c.Name)" 'OK'
        } catch { Write-Line "CAP  could not remove $($c.Name)" 'WARN' }
    }
}

function Disable-Feature { param([string]$Name)
    if ($TouchList) { return }
    $f = Get-WindowsOptionalFeature -Online -FeatureName $Name -ErrorAction SilentlyContinue
    if (-not $f -or $f.State -ne 'Enabled') { return }
    if ($DryRun) { Write-Line "FEAT would disable $Name" 'DRY'; return }
    try {
        Disable-WindowsOptionalFeature -Online -FeatureName $Name -NoRestart -ErrorAction Stop | Out-Null
        Write-Line "FEAT disabled $Name" 'OK'
    } catch { Write-Line "FEAT could not disable $Name" 'WARN' }
}

# Vanguard compliance check (read-only)
# A desktop on a USB UPS reports a battery too, so the chassis type decides and the battery is the fallback.
function Test-IsLaptop {
    try {
        $types = @(Get-CimOnce Win32_SystemEnclosure -Stop | ForEach-Object { $_.ChassisTypes } | Where-Object { $_ })
        if (@($types | Where-Object { $_ -in 8,9,10,11,12,14,30,31,32 }).Count -gt 0) { return $true }
        if (@($types | Where-Object { $_ -in 3,4,5,6,7,13,15,16,35,36 }).Count -gt 0) { return $false }
    } catch {}
    try { if (Get-CimOnce Win32_Battery -Stop) { return $true } } catch {}
    return $false
}

function Get-HandheldName {
    $cs = $null; try { $cs = Get-CimOnce Win32_ComputerSystem } catch {}
    $csp = $null; try { $csp = Get-CimOnce Win32_ComputerSystemProduct } catch {}
    $maker = "$($cs.Manufacturer)".Trim(); $model = "$($cs.Model)".Trim(); $ver = "$($csp.Version)".Trim()
    $both = "$model|$ver"
    if ($both -match '(?i)ROG Xbox Ally X|RC73X') { return 'ROG Xbox Ally X' }
    if ($both -match '(?i)ROG Xbox Ally|RC73Y')   { return 'ROG Xbox Ally' }
    if ($both -match '(?i)ROG Ally X|RC72')       { return 'ROG Ally X' }
    if ($both -match '(?i)ROG Ally|RC71')         { return 'ROG Ally' }
    if ($maker -match '(?i)LENOVO' -and $both -match '(?i)(Legion Go(?: S| 2)?)') { return $Matches[1] }
    if ($maker -match '(?i)Micro-Star|^MSI' -and $both -match '(?i)\bClaw\b') { return ("MSI $model" -replace '\s+', ' ').Trim() }
    if ($maker -match '(?i)^Valve' -and $both -match '(?i)Jupiter|Galileo') { return 'Steam Deck' }
    if ($maker -match '(?i)^GPD' -and $both -match '(?i)WIN|G161[5-9]') { return ("GPD $model" -replace '(?i)^GPD GPD', 'GPD').Trim() }
    if ($maker -match '(?i)AYANEO|AYADEVICE') { return ("AYANEO $model" -replace '(?i)^AYANEO AYANEO', 'AYANEO').Trim() }
    if ($maker -match '(?i)ONE-NETBOOK' -and $both -match '(?i)ONEX ?(PLAYER|FLY)') { return $model }
    if ($maker -match '(?i)AOKZOE') { return ("AOKZOE $model" -replace '(?i)^AOKZOE AOKZOE', 'AOKZOE').Trim() }
    if ($maker -match '(?i)ZOTAC' -and $both -match '(?i)ZONE|ZGC-G') { return 'ZOTAC ZONE' }
    if ($both -match '(?i)Nitro Blaze') { return 'Acer Nitro Blaze' }
    $battery = $false; try { $battery = [bool](Test-IsLaptop) } catch {}
    if ($battery) {
        $form = $null; try { $form = (Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\OEM' -Name 'DeviceForm' -ErrorAction Stop).DeviceForm } catch {}
        $hand = $false; try { $hand = (@(Get-CimOnce Win32_SystemEnclosure | ForEach-Object { $_.ChassisTypes } | Where-Object { $_ -eq 11 }).Count -gt 0) } catch {}
        if ("$form" -eq '46' -or $hand) { $n = ("$maker $model").Trim(); if (-not $n) { $n = 'handheld' }; return $n }
    }
    return ''
}

function Get-MainGpu {
    $base = 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}'
    $present = @(); try { $present = @(Get-CimOnce Win32_VideoController -Stop | Where-Object { $_.Name }) } catch {}
    $best = $null
    foreach ($v in $present) {
        $bytes = [int64]0
        for ($i = 0; $i -le 15; $i++) {
            $k = "{0}\{1:D4}" -f $base, $i
            if (-not (Test-Path $k)) { continue }
            if ("$(Read-DetValLive $k 'DriverDesc')" -ne "$($v.Name)") { continue }
            $q = Read-DetValLive $k 'HardwareInformation.qwMemorySize'
            if ($q -is [byte[]]) { if ($q.Length -ge 8) { $q = [BitConverter]::ToInt64($q, 0) } else { $q = 0 } }
            try { if ([int64]$q -gt $bytes) { $bytes = [int64]$q } } catch {}
        }
        if ($bytes -le 0) { try { $bytes = [int64]$v.AdapterRAM } catch {} }     # 32-bit, stops at 4 GB: last resort only
        $integrated = "$($v.Name)" -match 'Intel\(R\) (UHD|HD|Iris|Graphics)|Intel\(R\) Arc\(TM\) (Graphics|\d+[VT] GPU)|^AMD Radeon(\(TM\))? Graphics$|Radeon(\(TM\))? (RX )?Vega|Radeon(\(TM\))? \d{3,4}[MS]\b|Radeon(\(TM\))? \d+M? Graphics|Microsoft Basic'
        $o = [pscustomobject]@{ Name = "$($v.Name)"; Bytes = $bytes; Pnp = "$($v.PNPDeviceID)"; Integrated = [bool]$integrated; Active = [bool]$v.CurrentHorizontalResolution }
        if (-not $best -or ($best.Integrated -and -not $o.Integrated) -or (($best.Integrated -eq $o.Integrated) -and $o.Bytes -gt $best.Bytes)) { $best = $o }
    }
    $best
}

# Windows cannot read the Resizable BAR switch. How much card memory the CPU can address shows the result.
function Get-AllocatedMemoryRanges { param([string]$PnpId, [byte[]]$Raw)
    $out = @()
    try {
        $b = $Raw
        if (-not $b) { $b = [byte[]](Get-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Enum\$PnpId\Control" -Name 'AllocConfig' -ErrorAction Stop).AllocConfig }
        if (-not $b -or $b.Length -lt 36) { return @() }
        $full = [BitConverter]::ToUInt32($b, 0); if ($full -lt 1 -or $full -gt 8) { return @() }
        $o = 4
        for ($f = 0; $f -lt $full; $f++) {
            if ($o + 16 -gt $b.Length) { return @() }
            $count = [BitConverter]::ToUInt32($b, $o + 12); $o += 16
            if ($count -gt 64) { return @() }
            for ($i = 0; $i -lt $count; $i++) {
                if ($o + 20 -gt $b.Length) { return @() }
                $type = $b[$o]; $flags = [BitConverter]::ToUInt16($b, $o + 2)
                if ($type -eq 3 -or $type -eq 7) {
                    $start = [BitConverter]::ToUInt64($b, $o + 4); $len = [uint64][BitConverter]::ToUInt32($b, $o + 12)
                    if ($type -eq 7) { if ($flags -band 0x0200) { $len = $len * 256 } elseif ($flags -band 0x0400) { $len = $len * 65536 } elseif ($flags -band 0x0800) { $len = $len * 4294967296 } }
                    if ($len -gt 0) { $out += [pscustomobject]@{ Start = $start; Size = $len } }
                }
                $extra = 0; if ($type -eq 5) { $extra = [int][BitConverter]::ToUInt32($b, $o + 4) }
                $o += 20 + $extra
            }
        }
    } catch { return @() }
    return $out
}

function Get-RebarState { param($Gpu)
    $r = [pscustomobject]@{ Known = $false; Rebar = $false; Above4G = $false; BarMB = 0; Capable = $false; State = '' }
    if (-not $Gpu) { return $r }
    $r.Capable = "$($Gpu.Name)" -match 'RTX\s?(30|40|50|60)\d\d|RTX\s?(A\d|PRO)|RX\s?(5|6|7|9)\d{3}|\bArc\b'
    if (-not $Gpu.Pnp) { return $r }
    $sizes = @(); $starts = @()
    foreach ($m in @(Get-AllocatedMemoryRanges $Gpu.Pnp)) { $sizes += [uint64]$m.Size; $starts += [uint64]$m.Start }
    $exact = ($sizes.Count -gt 0)
    if (-not $exact) {
        try {
            $filter = "DeviceID='{0}'" -f (($Gpu.Pnp -replace '\\', '\\') -replace "'", "''")
            $ent = Get-CimInstance Win32_PnPEntity -Filter $filter -ErrorAction Stop | Select-Object -First 1
            if ($ent) { foreach ($m in @(Get-CimAssociatedInstance -InputObject $ent -ResultClassName Win32_DeviceMemoryAddress -ErrorAction Stop)) { $sizes += ([uint64]$m.EndingAddress - [uint64]$m.StartingAddress + 1); $starts += [uint64]$m.StartingAddress } }
        } catch {}
    }
    if ($sizes.Count -gt 0) {
        $largest = [uint64]0; foreach ($s in $sizes) { if ($s -gt $largest) { $largest = $s } }
        foreach ($s in $starts) { if ($s -ge 4GB) { $r.Above4G = $true } }
        $r.Known = $true; $r.BarMB = [int]($largest / 1MB)
        if ($largest -gt 256MB) { $r.State = 'on'; $r.Rebar = $true }
        elseif ($largest -ge 128MB -or $exact) { $r.State = 'off' }
        else { $r.State = 'hidden' }
    }
    if (-not $r.Above4G) { try { if (@(Get-CimInstance Win32_DeviceMemoryAddress -ErrorAction Stop | Where-Object { [uint64]$_.StartingAddress -ge 4GB }).Count -gt 0) { $r.Above4G = $true } } catch {} }
    $r
}

# What a handheld depends on that a desktop tweak list would happily switch off.
function Show-HandheldChecks {
    $hh = ''; try { $hh = "$(Get-HandheldName)" } catch {}
    if (-not $hh) { return }
    Show-Check 'Handheld' 'INFO' "$hh. The recommended setup holds back what a handheld needs: Game Bar, hibernate, background apps and the maker's own app."
    $gb = $null; $asked = $true
    try { $gb = Get-AppxPackage -Name 'Microsoft.XboxGamingOverlay' -ErrorAction Stop } catch { $asked = $false }
    if ($asked -and -not $gb) { Show-Check 'Game Bar' 'WARN' "Xbox Game Bar is not installed. On a handheld the Xbox button, the quick settings and Xbox mode (Settings > Gaming > Xbox mode) all open through it. Put it back from the Microsoft Store, or revert 'Xbox Game Bar off'." }
    elseif ($gb) { Show-Check 'Game Bar' 'OK' 'Installed: the Xbox button, the quick settings and Xbox mode can open.' }
    $hib = $null; try { $hib = (Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Power' -Name 'HibernateEnabled' -ErrorAction Stop).HibernateEnabled } catch {}
    if ("$hib" -eq '0') { Show-Check 'Hibernate' 'WARN' "Hibernate is off. Sleep on a handheld keeps drawing the battery; hibernate draws nothing and resumes the game. Turn it back on: revert 'Hibernate off', or run: powercfg /hibernate on" }
    else { Show-Check 'Hibernate' 'INFO' "Available. Sleep keeps drawing the battery, hibernate draws nothing: to use it every time, set Settings > System > Power & battery > 'Pressing the power button will make my PC' to Hibernate." }
    $app = ''; $rx = ''
    if ($hh -match '(?i)Ally')       { $app = 'Armoury Crate SE'; $rx = '(?i)Armoury ?Crate ?SE' }
    elseif ($hh -match '(?i)Legion') { $app = 'Legion Space';     $rx = '(?i)Legion ?Space' }
    elseif ($hh -match '(?i)Claw')   { $app = 'MSI Center M';     $rx = '(?i)MSI ?Center ?M\b' }
    if ($app) {
        $found = $false
        try { if (@(Get-AppxPackage -ErrorAction Stop | Where-Object { "$($_.Name)" -match $rx }).Count -gt 0) { $found = $true } } catch {}
        if (-not $found) { try { if (@(Get-Service -ErrorAction Stop | Where-Object { "$($_.Name) $($_.DisplayName)" -match $rx }).Count -gt 0) { $found = $true } } catch {} }
        if (-not $found) {
            foreach ($u in 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*') {
                try { if (@(Get-ItemProperty -Path $u -ErrorAction Stop | Where-Object { "$($_.DisplayName)" -match $rx }).Count -gt 0) { $found = $true } } catch {}
            }
        }
        if ($found) { Show-Check "Maker's app" 'OK' "$app is installed: it sets the power limit, the fan curve and the button mapping. Event Horizon leaves it and its services alone." }
        else { Show-Check "Maker's app" 'INFO' "$app was not found. On this device it sets the power limit, the fan curve and the button mapping: if those are missing, reinstall it from the maker's support page." }
    }
}

function Show-IgpuChecks { param($Gpu)
    $ram = 0; try { $ram = [math]::Round((Get-CimOnce Win32_ComputerSystem).TotalPhysicalMemory / 1GB, 1) } catch {}
    if ($Gpu.Bytes -gt 0) {
        $gb = [math]::Round($Gpu.Bytes / 1GB, 1)
        $lvl = 'INFO'; $more = 'Auto, or 4 to 6 GB, suits most games.'
        if ($gb -lt 1.5) { $lvl = 'WARN'; $more = 'That is little: some games refuse to start for lack of video memory. 4 GB is a sensible floor when the PC has 16 GB or more.' }
        Show-Check 'Graphics memory' $lvl "$($Gpu.Name) is integrated: $gb GB of the PC's memory is set aside for it (it borrows more while a game needs it), which leaves about $ram GB for Windows and the game. $more It is changed in the maker's app or the BIOS (UMA frame buffer, or memory assigned to GPU), not in Windows."
    } else {
        Show-Check 'Graphics memory' 'INFO' "$($Gpu.Name) is integrated: it uses the PC's own memory. How much is set aside is changed in the maker's app or the BIOS (UMA frame buffer), not in Windows."
    }
    try {
        $mods = @(Get-CimOnce Win32_PhysicalMemory | Where-Object { $_.Capacity })
        $socketed = @($mods | Where-Object { $_.FormFactor -in 8, 12 })
        if ($mods.Count -eq 1 -and $socketed.Count -eq 1) { Show-Check 'Memory channels' 'WARN' 'One memory module, so the memory runs single-channel. Integrated graphics take their speed from memory: a second matching module is the biggest upgrade this PC can get.' }
    } catch {}
}

function Show-RebarChecks { param($Gpu)
    $rb = Get-RebarState $Gpu
    if (-not $Gpu -or $Gpu.Integrated) { return $rb }
    if (-not $rb.Known) { Show-Check 'Resizable BAR' 'INFO' "could not read the card's memory map. NVIDIA Control Panel > System Information shows it as Resizable BAR: Yes or No"; return $rb }
    $size = if ($rb.BarMB -ge 1024) { "{0:0.#} GB" -f ($rb.BarMB / 1024) } else { "$($rb.BarMB) MB" }
    if ($rb.State -eq 'on') { Show-Check 'Resizable BAR' 'PASS' "on: the CPU can address $size of the card's memory at once" }
    elseif ($rb.State -eq 'hidden') { Show-Check 'Resizable BAR' $(if ($rb.Capable) { 'PASS' } else { 'INFO' }) "looks on: the card's main memory window is too large for Windows' basic device list, which is what happens once it passes 4 GB. For a definite answer: NVIDIA Control Panel > Help > System Information > Resizable BAR" }
    elseif ($rb.Capable) { Show-Check 'Resizable BAR' 'WARN' "off: the card is reached through the old $size window. Switch on Above 4G Decoding and Resizable BAR in the BIOS (a few percent in some games)" }
    else { Show-Check 'Resizable BAR' 'INFO' "not in use ($size window). This card does not support it, so there is nothing to switch on" }
    if ($rb.Above4G) { Show-Check 'Above 4G Decoding' 'PASS' 'on: devices are mapped above the 4 GB mark' }
    elseif ($rb.Capable) { Show-Check 'Above 4G Decoding' 'WARN' 'looks off: nothing is mapped above 4 GB. Resizable BAR cannot work without it. It is a BIOS switch' }
    else { Show-Check 'Above 4G Decoding' 'INFO' 'nothing is mapped above 4 GB. Only matters for Resizable BAR, which this card does not use' }
    return $rb
}

function Get-BoardName {
    try {
        $bb = Get-CimOnce Win32_BaseBoard -Stop | Select-Object -First 1
        $maker = "$($bb.Manufacturer)".Trim(); $model = "$($bb.Product)".Trim()
        if ($maker -match 'ASUS') { $maker = 'ASUS' } elseif ($maker -match 'Micro-Star|MSI') { $maker = 'MSI' } elseif ($maker -match 'Gigabyte|GIGA-BYTE') { $maker = 'Gigabyte' } elseif ($maker -match 'ASRock') { $maker = 'ASRock' }
        $model = ($model -replace '\s*\(MS-[0-9A-Za-z]+\)', '') -replace '-CF$', ''
        return (("$maker $model").Trim() -replace '=', '-')
    } catch { return '' }
}

function Get-RamSpec {
    try {
        $dimms = @(Get-CimOnce Win32_PhysicalMemory -Stop)
        if ($dimms.Count -eq 0) { return '' }
        $speed = [int]($dimms | Measure-Object -Property ConfiguredClockSpeed -Maximum).Maximum
        $type = ($dimms | Select-Object -First 1).SMBIOSMemoryType
        $ddr = if ($type -eq 34) { 'DDR5' } elseif ($type -eq 26) { 'DDR4' } elseif ($type -eq 24) { 'DDR3' } else { '' }
        $each = 0; try { $each = [int][math]::Round(([int64]($dimms | Select-Object -First 1).Capacity) / 1GB) } catch {}
        $s = if ($each -gt 0) { "{0} x {1} GB" -f $dimms.Count, $each } else { "{0} sticks" -f $dimms.Count }
        if ($ddr -and $speed -gt 0) { $s += " $ddr-$speed" } elseif ($ddr) { $s += " $ddr" }
        return $s
    } catch { return '' }
}

function Show-Check { param([string]$Name,[string]$State,[string]$Detail)
    $lvl = 'OK'
    if ($State -eq 'FAIL') { $lvl = 'ERR' }
    if ($State -eq 'INFO') { $lvl = 'INFO' }
    if ($State -eq 'WARN') { $lvl = 'WARN' }
    Write-Line ("  [{0,-4}] {1,-28} {2}" -f $State, $Name, $Detail) $lvl
}

function Test-Vanguard {
    Write-Line "Vanguard / anti-cheat compliance (read-only):" 'STEP'
    $fails = 0

    $build = [int](Get-CimOnce Win32_OperatingSystem).BuildNumber
    if ($build -ge 26200) { Show-Check 'Windows build' 'PASS' "$build (25H2+, on-demand capable)" }
    else { Show-Check 'Windows build' 'WARN' "$build (works, but on-demand mode needs 25H2)" }

    $sb = $false
    try { $sb = [bool](Confirm-SecureBootUEFI -ErrorAction Stop) } catch { $sb = $false }
    if ($sb) { Show-Check 'Secure Boot' 'PASS' 'on' } else { Show-Check 'Secure Boot' 'FAIL' 'OFF or legacy BIOS (VAN9001/9003)'; $fails++ }

    $tpmOk = $false; $tpmVer = 'not found'
    try {
        $tpm = Get-CimInstance -Namespace 'root\cimv2\Security\MicrosoftTpm' -ClassName Win32_Tpm -ErrorAction Stop
        if ($tpm) { $tpmVer = "$($tpm.SpecVersion)"; if ($tpmVer -like '2.0*') { $tpmOk = $true } }
    } catch {}
    if ($tpmOk) { Show-Check 'TPM 2.0' 'PASS' $tpmVer } else { Show-Check 'TPM 2.0' 'FAIL' "$tpmVer (VAN9001/9090)"; $fails++ }

    $vbs = $false; $hvci = $false; $dma = $false
    try {
        $dg = Get-CimInstance -Namespace 'root\Microsoft\Windows\DeviceGuard' -ClassName Win32_DeviceGuard -ErrorAction Stop
        if ($dg.VirtualizationBasedSecurityStatus -eq 2) { $vbs = $true }
        if ($dg.SecurityServicesRunning -contains 2) { $hvci = $true }
        if ($dg.AvailableSecurityProperties -contains 3) { $dma = $true }
    } catch {}
    if ($vbs)  { Show-Check 'VBS' 'PASS' 'running' } else { Show-Check 'VBS' 'WARN' 'not running (needed for on-demand / VAN:RESTRICTION)' }
    if ($hvci) { Show-Check 'Memory Integrity (HVCI)' 'PASS' 'running' } else { Show-Check 'Memory Integrity (HVCI)' 'WARN' 'not running (needed for on-demand / VAN:RESTRICTION)' }
    if ($dma)  { Show-Check 'IOMMU / DMA protection' 'PASS' 'available' } else { Show-Check 'IOMMU / DMA protection' 'INFO' 'not reported - check VT-d / AMD IOMMU in BIOS' }

    # Boot flags Vanguard refuses
    $bcd = ''
    try { $bcd = (& bcdedit.exe /enum '{current}' 2>$null) -join "`n" } catch {}
    if ($bcd -match '(?im)^testsigning\s+Yes')       { Show-Check 'Test signing' 'FAIL' 'ON - run: bcdedit /set testsigning off'; $fails++ } else { Show-Check 'Test signing' 'PASS' 'off' }
    if ($bcd -match '(?im)^nointegritychecks\s+Yes') { Show-Check 'Driver signature checks' 'FAIL' 'DISABLED - run: bcdedit /set nointegritychecks off'; $fails++ } else { Show-Check 'Driver signature checks' 'PASS' 'enforced' }
    if ($bcd -match '(?im)^hypervisorlaunchtype\s+Off') { Show-Check 'Hypervisor launch' 'WARN' 'off - VBS/HVCI cannot run' } else { Show-Check 'Hypervisor launch' 'PASS' 'default' }

    try {
        $m = Get-ProcessMitigation -System -ErrorAction Stop
        $off = @()
        if ("$($m.CFG.Enable)" -eq 'OFF')             { $off += 'CFG' }
        if ("$($m.DEP.Enable)" -eq 'OFF')             { $off += 'DEP' }
        if ("$($m.ASLR.BottomUp)" -eq 'OFF')          { $off += 'BottomUpASLR' }
        if ("$($m.ASLR.HighEntropy)" -eq 'OFF')       { $off += 'HighEntropyASLR' }
        if ("$($m.SEHOP.Enable)" -eq 'OFF')           { $off += 'SEHOP' }
        if ("$($m.Heap.TerminateOnError)" -eq 'OFF')  { $off += 'HeapIntegrity' }
        if ($off.Count -gt 0) { Show-Check 'Exploit Protection' 'FAIL' ("turned off: " + ($off -join ', ') + " (VAN9002)"); $fails++ }
        else { Show-Check 'Exploit Protection' 'PASS' 'system defaults intact' }
    } catch { Show-Check 'Exploit Protection' 'INFO' 'could not query' }

    foreach ($s in 'vgc','vgk') {
        $key = "HKLM:\SYSTEM\CurrentControlSet\Services\$s"
        if (-not (Test-Path $key)) { Show-Check "Vanguard $s" 'INFO' 'not installed'; continue }
        $start = (Get-ItemProperty -Path $key -Name Start -ErrorAction SilentlyContinue).Start
        if ($start -eq 4) { Show-Check "Vanguard $s" 'FAIL' 'DISABLED'; $fails++ } else { Show-Check "Vanguard $s" 'PASS' "present (Start=$start)" }
    }

    if ($fails -eq 0) { Write-Line "Vanguard check: no blockers found." 'OK' }
    else { Write-Line "Vanguard check: $fails blocker(s). Fix those before queueing." 'ERR' }
    return $fails
}

# Rig check (read-only)
function Show-RigCheck {
    Write-Line "Rig check (read-only):" 'STEP'

    switch ($cpu.Class) {
        'x3d-dual'      { Show-Check 'CPU type' 'INFO' 'dual-CCD X3D: games must land on the V-Cache CCD. Needs Balanced + Game Mode + Game Bar (see CPU & X3D)' }
        'x3d-dualcache' { Show-Check 'CPU type' 'INFO' 'dual-CCD X3D, V-Cache on both: steering still helps keep a game on one CCD' }
        'ryzen-park'    { Show-Check 'CPU type' 'INFO' 'dual-CCD Ryzen: AMD parks one CCD in games. Needs Balanced + Game Mode + Game Bar' }
        'x3d-single'    { Show-Check 'CPU type' 'PASS' 'single-CCD X3D: every core has the V-Cache, nothing to steer' }
        default         { Show-Check 'CPU type' 'PASS' "$($cpu.Class): no X3D handling needed" }
    }
    if ($cpu.DualCcd) {
        $pn = ''; try { $pn = (& powercfg.exe /getactivescheme 2>$null) -join ' ' } catch {}
        if ($pn -match 'Balanced|381b4222') { Show-Check 'X3D power plan' 'PASS' 'Balanced' }
        else { Show-Check 'X3D power plan' 'WARN' 'not Balanced - core parking will not engage (fix: CPU & X3D > Game steering)' }
    }

    # Power plan (two-CCD chips have their own row above: they must stay on Balanced)
    if (-not $cpu.DualCcd) {
        try {
            $planLine = (& powercfg.exe /getactivescheme 2>$null) -join ' '
            $planName = ''; if ($planLine -match '\(([^)]+)\)\s*$') { $planName = $Matches[1] }
            if (-not $planName) { $planName = "$(Get-ActivePowerScheme)" }
            if (Test-IsLaptop) { Show-Check 'Power plan' 'INFO' "$planName (laptop: left to you, for battery life)" }
            elseif ($planLine -match '381b4222' -or $planName -match '^Balanced') { Show-Check 'Power plan' 'WARN' "$planName - cores park and clock down between bursts. Ultimate Performance is on the Performance page (a small gain, not a big one)" }
            elseif ($planLine -match 'a1841308') { Show-Check 'Power plan' 'WARN' "$planName - a power-saving plan on a gaming desktop. Switch to Ultimate Performance on the Performance page" }
            elseif ($planName) { Show-Check 'Power plan' 'PASS' $planName }
        } catch {}
    }

    try { Show-HandheldChecks } catch {}

    $mainGpu = $null; try { $mainGpu = Get-MainGpu } catch {}
    if ($mainGpu -and $mainGpu.Integrated) { try { Show-IgpuChecks $mainGpu } catch {} }
    if ($mainGpu -and -not $mainGpu.Integrated) {
        if (-not (Test-IsLaptop)) {
            try {
                $igActive = @(Get-CimOnce Win32_VideoController -Stop | Where-Object { $_.CurrentHorizontalResolution -and "$($_.Name)" -match 'Intel\(R\) (UHD|HD|Iris)|^AMD Radeon\(TM\) Graphics$|Radeon\(TM\) (RX )?Vega' })
                if (-not $mainGpu.Active -and $igActive.Count -gt 0) { Show-Check 'Monitor cable' 'WARN' "the screen is driven by the integrated graphics ($($igActive[0].Name)), not by the $($mainGpu.Name). Move the cable to a port on the graphics card" }
                elseif ($mainGpu.Active -and $igActive.Count -gt 0) { Show-Check 'Monitor cable' 'INFO' "one screen is on the $($mainGpu.Name), another on the motherboard's port. Keep the gaming monitor on the card" }
                elseif ($mainGpu.Active) { Show-Check 'Monitor cable' 'PASS' "plugged into the graphics card" }
            } catch {}
            try {
                $w  = [int](Get-PnpDeviceProperty -InstanceId $mainGpu.Pnp -KeyName 'DEVPKEY_PciDevice_CurrentLinkWidth' -ErrorAction Stop).Data
                $mw = [int](Get-PnpDeviceProperty -InstanceId $mainGpu.Pnp -KeyName 'DEVPKEY_PciDevice_MaxLinkWidth' -ErrorAction Stop).Data
                $s = 0; $ms = 0
                try { $s  = [int](Get-PnpDeviceProperty -InstanceId $mainGpu.Pnp -KeyName 'DEVPKEY_PciDevice_CurrentLinkSpeed' -ErrorAction Stop).Data } catch {}
                try { $ms = [int](Get-PnpDeviceProperty -InstanceId $mainGpu.Pnp -KeyName 'DEVPKEY_PciDevice_MaxLinkSpeed' -ErrorAction Stop).Data } catch {}
                if ($w -gt 0 -and $mw -gt 0) {
                    $gen = if ($s -gt 0) { ", PCIe Gen $s" } else { '' }
                    if ($w -le 4 -and $mw -ge 8) { Show-Check 'GPU slot' 'WARN' "running at x$w of a possible x$mw$gen. That is the wrong slot, a riser cable, or a card not fully seated, and it costs real FPS" }
                    elseif ($w -lt $mw -and $s -gt 0 -and $s -le 3) { Show-Check 'GPU slot' 'WARN' "running at x$w of a possible x$mw$gen. Use the top slot; an M.2 drive or second card can be taking half its lanes" }
                    elseif ($w -lt $mw) { Show-Check 'GPU slot' 'INFO' "running at x$w of a possible x$mw$gen. At Gen 4 and up that costs very little; an M.2 drive sharing the lanes is the usual cause" }
                    else { Show-Check 'GPU slot' 'PASS' "x$w$gen" }
                }
            } catch {}
        }
        try { [void](Show-RebarChecks $mainGpu) } catch {}
    }

    try {
        foreach ($v in @(Get-CimOnce Win32_VideoController -Stop)) {
            if (-not $v.CurrentRefreshRate) { continue }
            $msg = "{0} Hz at {1}x{2}" -f (Get-NominalHz $v.CurrentRefreshRate), $v.CurrentHorizontalResolution, $v.CurrentVerticalResolution
            if ($v.CurrentRefreshRate -le 60 -and $v.MaxRefreshRate -gt $v.CurrentRefreshRate) {
                Show-Check 'Display refresh' 'WARN' "$msg - GPU reports up to $($v.MaxRefreshRate) Hz. Check Settings > Display > Advanced display"
            } else { Show-Check 'Display refresh' 'PASS' $msg }
        }
    } catch { Show-Check 'Display refresh' 'INFO' 'could not query' }

    try {
        $dimms = @(Get-CimOnce Win32_PhysicalMemory -Stop)
        if ($dimms.Count -gt 0) {
            $speed = ($dimms | Measure-Object -Property ConfiguredClockSpeed -Maximum).Maximum
            $type  = ($dimms | Select-Object -First 1).SMBIOSMemoryType     # 26 = DDR4, 34 = DDR5
            $msg   = "{0} stick(s) at {1} MHz" -f $dimms.Count, $speed
            if ($dimms.Count -eq 1) {
                Show-Check 'RAM' 'WARN' "$msg - one stick means single channel, a big FPS loss in CPU-bound games"
            } elseif (($type -eq 34 -and $speed -le 4800) -or ($type -eq 26 -and $speed -le 2666)) {
                Show-Check 'RAM' 'WARN' "$msg - looks like the default speed. Enable XMP / EXPO in the BIOS"
            } else { Show-Check 'RAM' 'PASS' $msg }
        }
    } catch { Show-Check 'RAM' 'INFO' 'could not query' }

    $ms = $null
    try { $ms = (Get-ItemProperty -Path 'HKCU:\Control Panel\Mouse' -Name MouseSpeed -ErrorAction Stop).MouseSpeed } catch {}
    if ("$ms" -eq '0') { Show-Check 'Mouse acceleration' 'PASS' 'off' }
    else { Show-Check 'Mouse acceleration' 'WARN' 'ON (fixed by Frame-time tweaks, Performance page)' }

    $gm = $null
    try { $gm = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\GameBar' -Name AutoGameModeEnabled -ErrorAction Stop).AutoGameModeEnabled } catch {}
    if ($gm -eq 0) { Show-Check 'Game Mode' 'WARN' 'OFF (fixed by Frame-time tweaks, Performance page)' } else { Show-Check 'Game Mode' 'PASS' 'on' }

    $fs = $null
    try { $fs = (Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Power' -Name HiberbootEnabled -ErrorAction Stop).HiberbootEnabled } catch {}
    if ($fs -eq 1) { Show-Check 'Fast Startup' 'WARN' 'on - boots are not clean (fixed by Frame-time tweaks, Performance page)' } else { Show-Check 'Fast Startup' 'PASS' 'off' }

    $hags = $null
    try { $hags = (Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers' -Name HwSchMode -ErrorAction Stop).HwSchMode } catch {}
    if ($hags -eq 2) { Show-Check 'GPU scheduling (HAGS)' 'INFO' 'on' } elseif ($hags -eq 1) { Show-Check 'GPU scheduling (HAGS)' 'INFO' 'off' }

    $mc = $null
    try { $mc = (Get-MMAgent -ErrorAction Stop).MemoryCompression } catch {}
    if ($mc -eq $true) { Show-Check 'Memory compression' 'INFO' 'on' }
    elseif ($mc -eq $false) { Show-Check 'Memory compression' 'INFO' 'off' }
    else { Show-Check 'Memory compression' 'INFO' 'off (SysMain is not running)' }

    try {
        $bl = Get-CimInstance -Namespace 'root/CIMV2/Security/MicrosoftVolumeEncryption' -ClassName Win32_EncryptableVolume -ErrorAction Stop |
              Where-Object { "$($_.DriveLetter)" -eq "$env:SystemDrive" } | Select-Object -First 1
        if (-not $bl -or ("$($bl.ConversionStatus)" -eq '0' -and "$($bl.ProtectionStatus)" -ne '1')) { Show-Check 'Drive encryption' 'PASS' 'system drive is not BitLocker-encrypted' }
        elseif ("$($bl.EncryptionMethod)" -eq '5') { Show-Check 'Drive encryption' 'PASS' 'hardware-encrypted by the SSD itself (no CPU cost)' }
        else { Show-Check 'Drive encryption' 'WARN' 'system drive uses software BitLocker, which costs SSD speed (worst on random reads). Keep it if this PC could be stolen; otherwise Settings > Privacy & security > Device encryption' }
    } catch {
        $prot = $null
        try { $prot = (New-Object -ComObject Shell.Application).NameSpace("$env:SystemDrive\").Self.ExtendedProperty('System.Volume.BitLockerProtection') } catch {}
        if ("$prot" -eq '2') { Show-Check 'Drive encryption' 'PASS' 'system drive is not BitLocker-encrypted' }
        elseif ("$prot" -in '1', '3', '5', '6') { Show-Check 'Drive encryption' 'INFO' 'BitLocker is on for the system drive. Whether it is the SSD''s own hardware encryption or the slower software kind could not be read' }
        else { Show-Check 'Drive encryption' 'INFO' 'could not query' }
    }

    try {
        foreach ($v in @(Get-CimOnce Win32_VideoController -Stop)) {
            if (-not $v.DriverDate -or "$($v.PNPDeviceID)" -notlike 'PCI\*') { continue }
            $months = [int](((Get-Date) - [datetime]$v.DriverDate).TotalDays / 30.4)
            $gname = "$($v.Name)"
            if ($months -ge 8) { Show-Check 'GPU driver' 'WARN' "$gname driver is about $months months old. Update it from the vendor's site" }
            else { Show-Check 'GPU driver' 'PASS' "$gname driver is about $months month(s) old" }
        }
    } catch {}

    try {
        $starts = New-Object System.Collections.ArrayList
        $runKeys = @(
            @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Run', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'),
            @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run', 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'),
            @('HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run', 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32'))
        foreach ($rk in $runKeys) {
            if (-not (Test-Path $rk[0])) { continue }
            $item = Get-ItemProperty -Path $rk[0] -ErrorAction SilentlyContinue
            if (-not $item) { continue }
            foreach ($pr in $item.PSObject.Properties) {
                if ($pr.Name -like 'PS*' -or $pr.Name -eq '(default)') { continue }
                $state = $null; try { $state = (Get-ItemProperty -Path $rk[1] -Name $pr.Name -ErrorAction Stop).($pr.Name) } catch {}
                if ($state -is [byte[]] -and $state.Length -gt 0 -and ($state[0] % 2) -eq 1) { continue }
                if ($starts -notcontains $pr.Name) { [void]$starts.Add($pr.Name) }
            }
        }
        $shown = (@($starts | Select-Object -First 6) -join ', '); if ($starts.Count -gt 6) { $shown += ', ...' }
        if ($starts.Count -ge 8) { Show-Check 'Startup apps' 'WARN' "$($starts.Count) start with Windows: $shown. Each one is processes and RAM from boot. Trim them in Task Manager > Startup apps" }
        elseif ($starts.Count -gt 0) { Show-Check 'Startup apps' 'PASS' "$($starts.Count) start with Windows: $shown" }
        else { Show-Check 'Startup apps' 'PASS' 'none found in the Run keys' }
    } catch {}

    try {
        $sd = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='$env:SystemDrive'" -ErrorAction Stop | Select-Object -First 1
        if ($sd -and $sd.Size) {
            $pct = [math]::Round(100 * $sd.FreeSpace / $sd.Size); $gb = [math]::Round($sd.FreeSpace / 1GB)
            if ($pct -lt 10) { Show-Check 'Free space' 'WARN' "only $gb GB ($pct%) free on $env:SystemDrive. An SSD this full writes slowly and updates can fail. Cleanup page, or Reclaim disk space under Hardware & storage" }
            else { Show-Check 'Free space' 'PASS' "$gb GB ($pct%) free on $env:SystemDrive" }
        }
    } catch {}
    try {
        $sick = @(Get-PhysicalDisk -ErrorAction Stop | Where-Object { "$($_.HealthStatus)" -and "$($_.HealthStatus)" -ne 'Healthy' })
        if ($sick.Count -gt 0) { Show-Check 'Drive health' 'WARN' ((@($sick | ForEach-Object { "$($_.FriendlyName) reports $($_.HealthStatus)" }) -join '; ') + '. Back up what matters') }
        else { Show-Check 'Drive health' 'PASS' 'every drive reports healthy' }
    } catch {}

    # Page file: with none at all, a game that fills RAM crashes instead of slowing down
    try {
        $csys = Get-CimOnce Win32_ComputerSystem -Stop
        $pf = @(Get-CimInstance Win32_PageFileUsage -ErrorAction Stop)
        if ("$($csys.AutomaticManagedPagefile)" -eq 'False' -and $pf.Count -eq 0) { Show-Check 'Page file' 'WARN' 'there is no page file. Games that fill RAM will crash rather than slow down. System > About > Advanced system settings > Performance > Virtual memory' }
        elseif ($pf.Count -gt 0 -or "$($csys.AutomaticManagedPagefile)" -eq 'True') { Show-Check 'Page file' 'PASS' 'present' }
    } catch {}

    try {
        $lt = @(Get-ScheduledTask -ErrorAction Stop | Where-Object {
            "$($_.TaskPath)" -notlike '\Microsoft\*' -and "$($_.State)" -ne 'Disabled' -and
            (@($_.Triggers) | Where-Object { $_ -and "$($_.CimClass.CimClassName)" -eq 'MSFT_TaskLogonTrigger' }) })
        if ($lt.Count -gt 0) {
            $names = (@($lt | Select-Object -First 6 | ForEach-Object { $_.TaskName }) -join ', '); if ($lt.Count -gt 6) { $names += ', ...' }
            Show-Check 'Sign-in tasks' 'INFO' "$($lt.Count) program(s) start through a scheduled task at sign-in: $names. They are listed on the Startup apps page"
        }
    } catch {}

    try {
        $groups = @(Get-Process -ErrorAction Stop | Where-Object { $_.ProcessName } | Group-Object ProcessName | ForEach-Object {
            [pscustomobject]@{ Name = $_.Name; Count = $_.Count; MB = [math]::Round((($_.Group | Measure-Object WorkingSet64 -Sum).Sum) / 1MB) } })
        $top = @($groups | Sort-Object MB -Descending | Select-Object -First 6)
        if ($top.Count -gt 0) {
            $parts = @(); foreach ($g in $top) { $x = ''; if ($g.Count -gt 1) { $x = " x$($g.Count)" }; $parts += ("{0}{1} {2} MB" -f $g.Name, $x, $g.MB) }
            Show-Check 'Biggest in memory' 'INFO' ($parts -join ', ')
        }
    } catch {}

    try {
        $gbar = @(Get-AppxPackage -Name 'Microsoft.XboxGamingOverlay' -ErrorAction Stop)
        if ($cpu.DualCcd) { if ($gbar.Count -gt 0) { Show-Check 'Game Bar' 'PASS' 'installed, as two-CCD Ryzen steering needs it' } else { Show-Check 'Game Bar' 'WARN' 'missing. Two-CCD Ryzen needs it to steer games onto the right cores: reinstall it from the Microsoft Store' } }
        elseif ($gbar.Count -gt 0) { Show-Check 'Game Bar' 'INFO' $(if ((Test-DetVal 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\GameDVR' 'AllowGameDVR' 0) -and (Test-DetVal 'HKCU:\Software\Microsoft\GameBar' 'UseNexusForGameBarEnabled' 0)) { 'package still installed, but switched off: capture is blocked by policy and Win+G / the controller button no longer open it' } else { 'installed and active: Win+G and the controller button open it. Xbox Game Bar off on the Performance page switches it off' }) }
        else { Show-Check 'Game Bar' 'PASS' 'not installed' }
    } catch {}

    try {
        $suites = [ordered]@{
            'Armoury Crate' = '^(ArmouryCrate|ArmourySocketServer|ArmourySwAgent|LightingService|AsusCertService)'
            'iCUE' = '^(iCUE|Corsair\.Service|CorsairCpuIdService|CorsairDeviceControlService)'
            'Razer Synapse' = '^(Razer ?Synapse|RazerCentral|RazerAppEngine|Razer Central|RzSDKService|GameManagerService)'
            'Logitech G HUB' = '^lghub'
            'SteelSeries GG' = '^SteelSeries(GG|Engine|Sonar)'
            'NZXT CAM' = '^NZXT ?CAM'
            'MSI Center' = '^(MSI\.CentralServer|MSI Center|MSI_Central|MSI\.TerminalServer|DragonCenter)'
            'Gigabyte Control Center' = '^(GCC|GraphicsCardEngine|AORUS)$'
            'OMEN Gaming Hub' = '^Omen(CommandCenter|Cap)'
            'Alienware Command Center' = '^AWCC'
            'Lenovo Vantage' = '^(LenovoVantage|Lenovo\.Modern)'
            'Overwolf' = '^Overwolf'
            'Wallpaper Engine' = '^wallpaper(32|64)$'
            'SignalRGB' = '^SignalRgb'
        }
        $procs = @(Get-Process -ErrorAction Stop | Where-Object { $_.ProcessName })
        $hits = @()
        foreach ($s in $suites.Keys) {
            $m = @($procs | Where-Object { $_.ProcessName -match $suites[$s] })
            if ($m.Count -gt 0) { $hits += ("{0} ({1} proc, {2:N0} MB)" -f $s, $m.Count, ((($m | Measure-Object WorkingSet64 -Sum).Sum) / 1MB)) }
        }
        if ($hits.Count -gt 0) { Show-Check 'Background tools' 'INFO' ("running now: " + ($hits -join ', ') + ". Control suites and overlay apps like these work constantly in the background and are a known stutter source on some systems. Close what you don't need while playing") }
        else { Show-Check 'Background tools' 'PASS' 'no control suite or overlay app running' }
    } catch {}

    # Crashes and hardware errors Windows logged over the last 30 days.
    try {
        $since = (Get-Date).AddDays(-30)
        $bsod = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-WER-SystemErrorReporting'; Id = 1001; StartTime = $since } -ErrorAction SilentlyContinue).Count
        $cut  = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-Kernel-Power'; Id = 41; StartTime = $since } -ErrorAction SilentlyContinue).Count
        $whea = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-WHEA-Logger'; Id = 1,18,19,20,46,47; StartTime = $since } -ErrorAction SilentlyContinue).Count
        if ($bsod -eq 0 -and $whea -eq 0 -and $cut -eq 0) { Show-Check 'Stability' 'PASS' 'no blue screens, hard power-offs or hardware errors logged in 30 days' }
        else {
            $bits = @(); if ($bsod) { $bits += "$bsod blue screen(s)" }; if ($cut) { $bits += "$cut unclean shutdown(s)" }; if ($whea) { $bits += "$whea hardware (WHEA) error(s)" }
            $hint = if ($whea) { 'WHEA errors usually mean an unstable overclock, undervolt or memory profile: back it off a step' } elseif ($bsod) { 'look at drivers and memory settings before blaming Windows' } else { 'unclean shutdowns include power cuts and holding the power button' }
            $state = if ($whea -or $bsod) { 'WARN' } else { 'INFO' }
            Show-Check 'Stability' $state ("in 30 days: " + ($bits -join ', ') + ". " + $hint)
        }
    } catch {}

    try {
        $thr = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-Kernel-Processor-Power'; Id = 37; StartTime = (Get-Date).AddDays(-7) } -ErrorAction SilentlyContinue)
        $times = @($thr | ForEach-Object { $_.TimeCreated.ToString('yyyyMMddHHmm') } | Select-Object -Unique).Count
        if ($times -ge 5) { Show-Check 'CPU throttling' 'WARN' "firmware limited the CPU's speed on $times occasions in 7 days. Usually heat (cooler, dust, paste) or a power limit (laptop on battery or in a quiet mode)" }
        elseif ($times -gt 0) { Show-Check 'CPU throttling' 'INFO' "firmware limited the CPU's speed $times time(s) in 7 days. Occasional is normal; frequent means heat or a power limit" }
        else { Show-Check 'CPU throttling' 'PASS' 'no firmware speed limiting logged in 7 days' }
    } catch {}

    try {
        $ev = @(Get-WinEvent -LogName 'Microsoft-Windows-Diagnostics-Performance/Operational' -FilterXPath '*[System[EventID=100]]' -MaxEvents 1 -ErrorAction Stop)[0]
        $ms = 0; try { $ms = [int64]([xml]$ev.ToXml()).Event.EventData.Data.Where({ $_.Name -eq 'BootTime' })[0].'#text' } catch {}
        if ($ms -gt 0) {
            $secs = [math]::Round($ms / 1000)
            if ($secs -ge 60) { Show-Check 'Last boot' 'WARN' "$secs s to a usable desktop - slow. Startup apps page is the first place to look" }
            else { Show-Check 'Last boot' 'PASS' "$secs s to a usable desktop" }
        }
    } catch {}
    try {
        $os = Get-CimOnce Win32_OperatingSystem -Stop
        $up = (Get-Date) - $os.LastBootUpTime
        if ($up.TotalDays -ge 7) { Show-Check 'Uptime' 'WARN' ("{0:N0} days since a real restart. Restart before a session: leaked memory and stuck services clear out" -f [math]::Floor($up.TotalDays)) }
        else { Show-Check 'Uptime' 'PASS' ("{0:N0} h since the last restart" -f [math]::Floor($up.TotalHours)) }
    } catch {}

    try {
        foreach ($a in @(Get-NetAdapter -Physical -ErrorAction Stop | Where-Object { $_.Status -eq 'Up' })) {
            $bps = 0; try { $bps = [int64]$a.ReceiveLinkSpeed } catch {}
            if (-not $bps) { try { $bps = [int64]$a.Speed } catch {} }
            if (-not $bps) { continue }
            $mbps = [math]::Round($bps / 1e6)
            $speed = if ($mbps -ge 1000) { "{0:0.#} Gbps" -f ($mbps / 1000) } else { "$mbps Mbps" }
            $wifi = "$($a.PhysicalMediaType)" -match '802\.11|Wireless'
            if ($wifi) { Show-Check 'Network link' 'INFO' "$($a.Name): Wi-Fi at $speed. A cable beats any Wi-Fi for ping stability" }
            elseif ($mbps -lt 1000) { Show-Check 'Network link' 'WARN' "$($a.Name): wired at only $speed. Usually a damaged or old (Cat5) cable, or a 100 Mbps port" }
            else { Show-Check 'Network link' 'PASS' "$($a.Name): wired at $speed" }
        }
    } catch {}

    try {
        $why = @()
        if (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired') { $why += 'Windows Update' }
        if (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending') { $why += 'component servicing' }
        if ($why.Count -gt 0) { Show-Check 'Restart waiting' 'WARN' ("Windows wants a restart for: " + ($why -join ', ') + ". Half-installed updates run in the background until you do") }
    } catch {}

    Write-Line "  Not checkable from here, but bigger than everything above: Reflex in-game and your mouse polling rate." 'INFO'
}

# Entry
if (-not (Test-Admin)) {
    Write-Host "This needs an ELEVATED PowerShell. Right-click > Run as administrator." -ForegroundColor Red
    exit 1
}
$oldData = "$env:ProgramData\EtherealTweaks"
if (-not $PSBoundParameters.ContainsKey('LogDir') -and $env:ProgramData -and (Test-Path -LiteralPath $oldData) -and -not (Test-Path -LiteralPath $LogDir)) {
    try { Move-Item -LiteralPath $oldData -Destination $LogDir -Force -ErrorAction Stop } catch {}
}
New-Item -ItemType Directory -Path $LogDir -Force | Out-Null
$script:LogDir  = $LogDir
$script:LogFile = Join-Path $LogDir ("run-{0}.log" -f (Get-Date -Format 'yyyyMMdd-HHmmss'))

Write-Line "Event Horizon engine v21 starting. DryRun=$DryRun Minimal=$Minimal" 'STEP'
Write-Line ("Shell: Windows PowerShell {0}, {1}-bit" -f $PSVersionTable.PSVersion, $(if ([Environment]::Is64BitProcess) { 64 } else { 32 })) 'INFO'
if ([Environment]::Is64BitOperatingSystem -and -not [Environment]::Is64BitProcess) { Write-Line "Running in 32-bit PowerShell on 64-bit Windows: system-wide settings will NOT take effect. Start the app normally; do not run this script from a 32-bit shell." 'WARN' }
$os = $null; $cpu = [pscustomobject]@{ Name = ''; DualCcd = $false; Class = '' }
if (-not $TouchList) { $os = Get-CimOnce Win32_OperatingSystem; $cpu = Get-CpuInfo }
Write-Line ("OS: {0}  Build {1}" -f $os.Caption, $os.BuildNumber) 'INFO'
Write-Line ("CPU: {0}" -f $cpu.Name) 'INFO'

# Small-RAM and hard-disk PCs need SysMain and memory compression, so -Minimal leaves them alone there.
$ramGb = 0
if (-not $TouchList) { try { $ramGb = [math]::Round((Get-CimOnce Win32_ComputerSystem).TotalPhysicalMemory / 1GB, 1) } catch {} }
$sysHdd = $(if ($TouchList) { $false } else { Test-SystemDiskIsHdd })
$diskKind = 'SSD'
if ($sysHdd) { $diskKind = 'hard disk' }
Write-Line ("RAM: {0} GB   System drive: {1}" -f $ramGb, $diskKind) 'INFO'
if ((($ramGb -gt 0 -and $ramGb -lt 15) -or $sysHdd) -and $LeanServices) {
    $kept = @()
    if ($NoSysMain -and -not $PSBoundParameters.ContainsKey('NoSysMain')) { $NoSysMain = $false; $kept += 'SysMain' }
    if ($NoMemoryCompression -and -not $PSBoundParameters.ContainsKey('NoMemoryCompression')) { $NoMemoryCompression = $false; $kept += 'memory compression' }
    if ($kept.Count -gt 0) { Write-Line ("Under 16 GB RAM or a hard-disk system drive: keeping " + ($kept -join ' and ') + ".") 'WARN' }
}

# Game Bar goes only when -NoGameBar asks for it. Removing bloat apps does not take it.
$keepGameBar = -not [bool]$NoGameBar
if ($cpu.DualCcd -and -not $ForceGameBarRemoval) {
    if ($NoGameBar) { Write-Line "Dual-CCD Ryzen detected: Xbox Game Bar stays (AMD core parking needs it), so Game Bar off was skipped." 'WARN' }
    $keepGameBar = $true
}

# Single registry tweaks, for -RegTweaks and -Detect
$script:RegTable = [ordered]@{
    gamedvr       = @(@('HKCU:\System\GameConfigStore','GameDVR_Enabled',0,'DWord'),
                      @('HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR','AppCaptureEnabled',0,'DWord'),
                      @('HKLM:\SOFTWARE\Policies\Microsoft\Windows\GameDVR','AllowGameDVR',0,'DWord'))
    flipmodel     = @(,@('DX:','SwapEffectUpgradeEnable','1','DX'))
    mmcss         = @(,@('HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile','SystemResponsiveness',10,'DWord'))
    netthrottle   = @(,@('HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile','NetworkThrottlingIndex',-1,'DWord'))
    powerthrottle = @(,@('HKLM:\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling','PowerThrottlingOff',1,'DWord'))
    gamemode      = @(@('HKCU:\Software\Microsoft\GameBar','AutoGameModeEnabled',1,'DWord'),
                      @('HKCU:\Software\Microsoft\GameBar','AllowAutoGameMode',1,'DWord'))
    fseoff        = @(@('HKCU:\System\GameConfigStore','GameDVR_FSEBehaviorMode',2,'DWord'),
                      @('HKCU:\System\GameConfigStore','GameDVR_FSEBehavior',2,'DWord'),
                      @('HKCU:\System\GameConfigStore','GameDVR_HonorUserFSEBehaviorMode',1,'DWord'),
                      @('HKCU:\System\GameConfigStore','GameDVR_DXGIHonorFSEWindowsCompatible',1,'DWord'))
    mousecurve    = @(@('HKCU:\Control Panel\Mouse','MouseSpeed','0','String'),
                      @('HKCU:\Control Panel\Mouse','MouseThreshold1','0','String'),
                      @('HKCU:\Control Panel\Mouse','MouseThreshold2','0','String'))
    keyrepeat     = @(@('HKCU:\Control Panel\Keyboard','KeyboardDelay','0','String'),
                      @('HKCU:\Control Panel\Keyboard','KeyboardSpeed','31','String'))
    accesskeys    = @(@('HKCU:\Control Panel\Accessibility\StickyKeys','Flags','506','String'),
                      @('HKCU:\Control Panel\Accessibility\Keyboard Response','Flags','122','String'),
                      @('HKCU:\Control Panel\Accessibility\ToggleKeys','Flags','58','String'))
    deliveryopt   = @(,@('HKLM:\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization','DODownloadMode',0,'DWord'))
    autorestart   = @(,@('HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU','NoAutoRebootWithLoggedOnUsers',1,'DWord'))
    startupdelay  = @(@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize','StartupDelayInMSec',0,'DWord'),
                      @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize','WaitForIdleState',0,'DWord'))
    menudelay     = @(@('HKCU:\Control Panel\Desktop','MenuShowDelay','0','String'),
                      @('HKCU:\Control Panel\Mouse','MouseHoverTime','10','String'))
    startweb      = @(@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Search','BingSearchEnabled',0,'DWord'),
                      @('HKCU:\Software\Policies\Microsoft\Windows\Explorer','DisableSearchBoxSuggestions',1,'DWord'))
    transparency  = @(,@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize','EnableTransparency',0,'DWord'))
    prefetch      = @(@('HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters','EnablePrefetcher',0,'DWord'),
                      @('HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters','EnableSuperfetch',0,'DWord'))
    fastshutdown  = @(@('HKCU:\Control Panel\Desktop','AutoEndTasks','1','String'),
                      @('HKCU:\Control Panel\Desktop','HungAppTimeout','4000','String'),
                      @('HKLM:\SYSTEM\CurrentControlSet\Control','WaitToKillServiceTimeout','5000','String'))
    taskbarclean  = @(@('HKLM:\SOFTWARE\Policies\Microsoft\Dsh','AllowNewsAndInterests',0,'DWord'),
                      @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','TaskbarMn',0,'DWord'),
                      @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','ShowCopilotButton',0,'DWord'))
    pagingexec    = @(,@('HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management','DisablePagingExecutive',1,'DWord'))
    automaint     = @(,@('HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Schedule\Maintenance','MaintenanceDisabled',1,'DWord'))
    nolockscreen  = @(,@('HKLM:\SOFTWARE\Policies\Microsoft\Windows\Personalization','NoLockScreen',1,'DWord'))
    aeroshake     = @(,@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','DisallowShaking',1,'DWord'))
    ducking       = @(,@('HKCU:\Software\Microsoft\Multimedia\Audio','UserDuckingPreference',3,'DWord'))
    endtask       = @(,@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings','TaskbarEndTask',1,'DWord'))
    lowdisknag    = @(,@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Policies\Explorer','NoLowDiskSpaceChecks',1,'DWord'))
    mouse611      = @(,@('HKCU:\Control Panel\Mouse','MouseSensitivity','10','String'))
    langhotkey    = @(@('HKCU:\Keyboard Layout\Toggle','Hotkey','3','String'),
                      @('HKCU:\Keyboard Layout\Toggle','Language Hotkey','3','String'),
                      @('HKCU:\Keyboard Layout\Toggle','Layout Hotkey','3','String'))
    gamebartips   = @(,@('HKCU:\Software\Microsoft\GameBar','ShowStartupPanel',0,'DWord'))
    autohdr       = @(,@('DX:','AutoHDREnable','0','DX'))
    penhold       = @(,@('HKCU:\Software\Microsoft\Wisp\Pen\SysEventParameters','HoldMode',3,'DWord'))
    printscreen   = @(,@('HKCU:\Control Panel\Keyboard','PrintScreenKeyForSnippingEnabled',0,'DWord'))
    snapbar       = @(@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','EnableSnapBar',0,'DWord'),
                      @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','EnableSnapAssistFlyout',0,'DWord'))
    droptray      = @(,@('HKCU:\Software\Microsoft\Windows\CurrentVersion\CDP','DragTrayEnabled',0,'DWord'))
    ctxshare      = @(@('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked','{e2bf9676-5f8f-435c-97eb-11607a5bedf7}','','String'),
                  @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked','{f81e9010-6ea4-11ce-a7ff-00aa003ca9f6}','','String'),
                  @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked','{596AB062-B4D2-4215-9F74-E9109B0A8153}','','String'),
                  @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked','{7AD84985-87B4-4a16-BE58-8B72A5B390F7}','','String'),
                  @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked','{1d27f844-3a1f-4410-85ac-14651078412d}','','String'))
    ctxapps       = @(@('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked','{CB3B0003-8088-4EDE-8769-8B354AB2FF8C}','','String'),
                  @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked','{CA6CC9F1-867A-481E-951E-A28C5E4F01EA}','','String'),
                  @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked','{BFE0E2A4-C70C-4AD7-AC3D-10D1ECEBB5B4}','','String'),
                  @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked','{2430F218-B743-4FD6-97BF-5C76541B4AE9}','','String'),
                  @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked','{8AB635F8-9A67-4698-AB99-784AD929F3B4}','','String'),
                  @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked','{8BCF599D-B158-450F-B4C2-430932F2AF2F}','','String'))
    nevercombine  = @(@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','TaskbarGlomLevel',2,'DWord'),
                      @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','MMTaskbarGlomLevel',2,'DWord'))
    settingshome  = @(,@('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer','SettingsPageVisibility','hide:home','String'))
    wallquality   = @(,@('HKCU:\Control Panel\Desktop','JPEGImportQuality',100,'DWord'))
    numlock       = @(@('HKCU:\Control Panel\Keyboard','InitialKeyboardIndicators','2','String'),
                      @('Registry::HKEY_USERS\.DEFAULT\Control Panel\Keyboard','InitialKeyboardIndicators','2147483650','String'))
    verbosestatus = @(,@('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System','VerboseStatus',1,'DWord'))
}
function Get-RegEntries([string]$Id) {
    $list = @($script:RegTable[$Id])
    if ($Id -eq 'gamedvr' -and $cpu.DualCcd) { $list = @($list | Where-Object { $_[0] -notlike '*\Policies\*' }) }
    return ,$list
}
$script:DxKey = 'HKCU:\Software\Microsoft\DirectX\UserGpuPreferences'
function Get-DxString { try { "$((Get-ItemProperty -Path $script:DxKey -Name 'DirectXUserGlobalSettings' -ErrorAction Stop).DirectXUserGlobalSettings)" } catch { '' } }
function Set-DxSetting([string]$Name, [string]$Value) {
    $parts = @((Get-DxString) -split ';' | Where-Object { $_ -and $_ -notmatch "^$Name=" })
    $parts += "$Name=$Value"
    Set-Reg -Path $script:DxKey -Name 'DirectXUserGlobalSettings' -Value (($parts -join ';') + ';') -Type String
}
function Remove-DxSetting([string]$Name) {
    $cur = Get-DxString
    if ($cur -notmatch "(^|;)$Name=") { return }
    $parts = @($cur -split ';' | Where-Object { $_ -and $_ -notmatch "^$Name=" })
    $new = ''; if ($parts.Count -gt 0) { $new = ($parts -join ';') + ';' }
    Set-Reg -Path $script:DxKey -Name 'DirectXUserGlobalSettings' -Value $new -Type String
}
$script:RegDefaults = @{
    'HKCU:\Control Panel\Mouse::MouseSpeed'       = @('1','String')
    'HKCU:\Control Panel\Mouse::MouseThreshold1'  = @('6','String')
    'HKCU:\Control Panel\Mouse::MouseThreshold2'  = @('10','String')
    'HKCU:\Control Panel\Mouse::MouseSensitivity' = @('10','String')
    'HKCU:\Control Panel\Mouse::MouseHoverTime'   = @('400','String')
    'HKCU:\Control Panel\Keyboard::KeyboardDelay' = @('1','String')
    'HKCU:\Control Panel\Keyboard::KeyboardSpeed' = @('31','String')
    'HKCU:\Control Panel\Keyboard::InitialKeyboardIndicators' = @('0','String')
    'Registry::HKEY_USERS\.DEFAULT\Control Panel\Keyboard::InitialKeyboardIndicators' = @('2147483648','String')
    'HKCU:\Control Panel\Desktop::MenuShowDelay'  = @('400','String')
    'HKCU:\Control Panel\Accessibility\StickyKeys::Flags'        = @('510','String')
    'HKCU:\Control Panel\Accessibility\Keyboard Response::Flags' = @('126','String')
    'HKCU:\Control Panel\Accessibility\ToggleKeys::Flags'        = @('62','String')
    'HKCU:\Keyboard Layout\Toggle::Hotkey'          = @('1','String')
    'HKCU:\Keyboard Layout\Toggle::Language Hotkey' = @('1','String')
    'HKCU:\Keyboard Layout\Toggle::Layout Hotkey'   = @('2','String')
    'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile::SystemResponsiveness'   = @(20,'DWord')
    'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile::NetworkThrottlingIndex' = @(10,'DWord')
    'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters::EnablePrefetcher' = @(3,'DWord')
    'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters::EnableSuperfetch' = @(3,'DWord')
    'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management::DisablePagingExecutive' = @(0,'DWord')
    'HKLM:\SYSTEM\CurrentControlSet\Control::WaitToKillServiceTimeout' = @('5000','String')
    'HKCU:\System\GameConfigStore::GameDVR_Enabled' = @(1,'DWord')
}
function Reset-RegValue([string]$Path,[string]$Name) {
    $def = $script:RegDefaults["${Path}::${Name}"]
    if ($def) {
        if ("$(Read-DetValLive $Path $Name)" -eq "$($def[0])") { return }
        Set-Reg -Path $Path -Name $Name -Value $def[0] -Type $def[1]
    } else { Remove-RegValue $Path $Name }
}
function Test-RegTweak([string]$Id) {
    foreach ($e in (Get-RegEntries $Id)) {
        if ($e[3] -eq 'DX') { if ((Get-DxString) -notmatch "(^|;)$($e[1])=$($e[2])(;|$)") { return $false }; continue }
        $v = Read-RegValue $e[0] $e[1]
        if ($null -eq $v) { return $false }
        if ($e[0] -like '*\Shell Extensions\Blocked') { continue }
        $want = $e[2]; if ($e[3] -eq 'DWord' -and [int64]$want -eq -1) { if ([int64]$v -ne -1 -and [int64]$v -ne 4294967295) { return $false }; continue }
        if ("$v" -ne "$want") { return $false }
    }
    return $true
}
$script:BrowserExe = [ordered]@{
    Brave   = @("$env:ProgramFiles\BraveSoftware\Brave-Browser\Application\brave.exe", "$env:LOCALAPPDATA\BraveSoftware\Brave-Browser\Application\brave.exe")
    Firefox = @("$env:ProgramFiles\Mozilla Firefox\firefox.exe")
    Chrome  = @("$env:ProgramFiles\Google\Chrome\Application\chrome.exe", "$env:LOCALAPPDATA\Google\Chrome\Application\chrome.exe")
    OperaGX = @("$env:LOCALAPPDATA\Programs\Opera GX\opera.exe", "$env:ProgramFiles\Opera GX\opera.exe")
    Vivaldi = @("$env:LOCALAPPDATA\Vivaldi\Application\vivaldi.exe", "$env:ProgramFiles\Vivaldi\Application\vivaldi.exe")
}
function Test-Browser([string]$Name) { foreach ($p in $script:BrowserExe[$Name]) { if ($p -and (Test-Path $p)) { return $true } }; return $false }
function Get-EdgeExe { "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe" }
function Get-GpuVendor {
    if ($GpuVendor -and $GpuVendor -ne 'auto') { return $GpuVendor }
    try {
        $ids = @(Get-CimOnce Win32_VideoController -Stop | ForEach-Object { "$($_.PNPDeviceID)" })
        if ($ids -match 'VEN_10DE') { return 'nvidia' }
        if ($ids -match 'VEN_1002') { return 'amd' }
        if ($ids -match 'VEN_8086') { return 'intel' }
    } catch {}
    return 'unknown'
}
function Get-NvidiaClassKeys {
    $base = 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}'
    $out = @()
    for ($i = 0; $i -le 15; $i++) {
        $k = "{0}\{1:D4}" -f $base, $i
        if (-not (Test-Path $k)) { continue }
        $id = "$(Read-DetValLive $k 'MatchingDeviceId')"; $prov = "$(Read-DetValLive $k 'ProviderName')"
        if ($id -match 'ven_10de' -or $prov -match 'NVIDIA') { $out += $k }
    }
    return ,$out
}
function Get-UpdaterTasks {
    $rx = '^(GoogleUpdate|GoogleUpdater|BraveSoftwareUpdate|BraveUpdate|Opera( GX)? scheduled (assistant )?Autoupdate|Adobe Acrobat Update|AdobeGCInvoker|AdobeAAMUpdater|DropboxUpdate|OneDrive Standalone Update|CCleaner(Skip)?Update|CCleaner Update|Overwolf Updater|MicrosoftOfficeUpdate|Vivaldi ?Update|ZoomUpdate|TeamViewer.*Update|Discord.*Update)'
    $out = @()
    try { $out = @(Get-ScheduledTask -ErrorAction Stop | Where-Object { "$($_.TaskPath)" -notlike '\Microsoft\*' -and "$($_.TaskName)" -match $rx }) } catch {}
    return ,$out
}
function Get-TcpInterfaceKeys {
    $out = @()
    try {
        foreach ($a in @(Get-NetAdapter -Physical -ErrorAction Stop | Where-Object { $_.Status -eq 'Up' -and $_.InterfaceGuid })) {
            $out += "HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\$($a.InterfaceGuid)"
        }
    } catch {}
    return ,$out
}
function Read-DetValLive([string]$Path,[string]$Name) { Read-RegValue $Path $Name }

# Parts of Windows, for -RemoveParts
$script:PartMark = 'HKLM:\SOFTWARE\EventHorizon\Parts'
$script:PartTable = [ordered]@{
    xboxapp        = @{ title = 'Xbox app';                 app = @('Microsoft.GamingApp','Microsoft.XboxApp') }
    gamingservices = @{ title = 'Gaming Services';          app = @('Microsoft.GamingServices') }
    xboxid         = @{ title = 'Xbox sign-in';             app = @('Microsoft.XboxIdentityProvider') }
    xboxtcui       = @{ title = 'Xbox friends windows';     app = @('Microsoft.Xbox.TCUI') }
    xboxsvc        = @{ title = 'Xbox services';            svc = @('XblAuthManager','XblGameSave','XboxNetApiSvc','XboxGipSvc') }
    photos         = @{ title = 'Photos';                   app = @('Microsoft.Windows.Photos') }
    players        = @{ title = 'Media Player';             app = @('Microsoft.ZuneMusic','Microsoft.ZuneVideo'); cap = @('Media.WindowsMediaPlayer*'); feat = @('WindowsMediaPlayer') }
    paint          = @{ title = 'Paint';                    app = @('Microsoft.Paint') }
    notepad        = @{ title = 'New Notepad';              app = @('Microsoft.WindowsNotepad') }
    snip           = @{ title = 'Snipping Tool';            app = @('Microsoft.ScreenSketch') }
    terminal       = @{ title = 'Windows Terminal';         app = @('Microsoft.WindowsTerminal') }
    calc           = @{ title = 'Calculator';               app = @('Microsoft.WindowsCalculator') }
    codecs         = @{ title = 'Picture and video codecs'; app = @('Microsoft.HEIFImageExtension','Microsoft.WebpImageExtension','Microsoft.VP9VideoExtensions','Microsoft.AV1VideoExtension','Microsoft.WebMediaExtensions','Microsoft.RawImageExtension','Microsoft.MPEG2VideoExtension') }
    hevc           = @{ title = 'HEVC video';               app = @('Microsoft.HEVCVideoExtension','Microsoft.HEVCVideoExtensions') }
    promos         = @{ title = 'Promoted Store apps';      app = @('7EE7776C.LinkedInforWindows','king.com.*','Facebook.*','*.Facebook','BytedancePte.Ltd.TikTok','Disney.37853FC22B2CE','AmazonVideo.PrimeVideo','4DF9E0F8.Netflix','*.ESPNInc*','*.DuolingoInc*','D5EA27B7.Duolingo-LearnLanguagesforFree','AdobeSystemsIncorporated.AdobePhotoshopExpress','*.HuluLLC*','*.PicsArt*','*.TwitterInc*','9E2F88E3.Twitter') }
    store          = @{ title = 'Microsoft Store';          app = @('Microsoft.WindowsStore','Microsoft.StorePurchaseApp') }
    healthtools    = @{ title = 'Update nags';              custom = $true }
    rdc            = @{ title = 'Remote Desktop Connection'; custom = $true }
    openssh        = @{ title = 'OpenSSH client';           cap = @('OpenSSH.Client~*');              back = @('OpenSSH.Client~~~~0.0.1.0') }
    printmgmt      = @{ title = 'Print Management console'; cap = @('Print.Management.Console~*');    back = @('Print.Management.Console~~~~0.0.1.0') }
    vbscript       = @{ title = 'VBScript';                 cap = @('VBSCRIPT~*');                    back = @('VBSCRIPT~~~~') }
    iemode         = @{ title = 'Internet Explorer mode';   cap = @('Browser.InternetExplorer~*');    back = @('Browser.InternetExplorer~~~~0.0.11.0') }
    helloface      = @{ title = 'Windows Hello Face';       cap = @('Hello.Face*');                   back = @('Hello.Face.20134~~~~0.0.1.0') }
    handwriting    = @{ title = 'Handwriting recognition';  cap = @('Language.Handwriting~*');        lang = 'Language.Handwriting' }
    ocr            = @{ title = 'Text recognition (OCR)';   cap = @('Language.OCR~*');                lang = 'Language.OCR' }
    speech         = @{ title = 'Speech recognition';       cap = @('Language.Speech~*');             lang = 'Language.Speech' }
    tts            = @{ title = 'Text-to-speech voices';    cap = @('Language.TextToSpeech~*');       lang = 'Language.TextToSpeech' }
    onesync        = @{ title = 'Mail and calendar sync';   cap = @('OneCoreUAP.OneSync~*');          back = @('OneCoreUAP.OneSync~~~~0.0.1.0') }
    wordpad        = @{ title = 'WordPad';                  cap = @('Microsoft.Windows.WordPad~*');   back = @('Microsoft.Windows.WordPad~~~~0.0.1.0') }
    wmic           = @{ title = 'WMIC';                     cap = @('WMIC~*');                        back = @('WMIC~~~~') }
    xpsviewer      = @{ title = 'XPS Viewer';               cap = @('XPS.Viewer~*');                  back = @('XPS.Viewer~~~~0.0.1.0') }
    wifidrivers    = @{ title = 'Wi-Fi drivers for other hardware';    cap = @('Microsoft.Windows.Wifi.Client.*');     filter = 'net' }
    landrivers     = @{ title = 'Network drivers for other hardware';  cap = @('Microsoft.Windows.Ethernet.Client.*'); filter = 'net' }
    otherlang      = @{ title = 'Extras for languages you do not use'; cap = @('Language.*');                          filter = 'lang' }
    smb1           = @{ title = 'SMB 1.0';                  feat = @('SMB1Protocol-Client','SMB1Protocol-Server','SMB1Protocol-Deprecation','SMB1Protocol') }
    smbdirect      = @{ title = 'SMB Direct';               feat = @('SmbDirect') }
    pdfprinter     = @{ title = 'Print to PDF';             feat = @('Printing-PrintToPDFServices-Features') }
    webprint       = @{ title = 'Internet printing';        feat = @('Printing-Foundation-InternetPrinting-Client','Printing-Foundation-LPDPrintService','Printing-Foundation-LPRPortMonitor') }
    wcf            = @{ title = 'WCF port sharing';         feat = @('WCF-TCP-PortSharing45') }
    recall         = @{ title = 'Recall';                   feat = @('Recall') }
    wsl            = @{ title = 'Linux subsystem (WSL)';    feat = @('Microsoft-Windows-Subsystem-Linux'); app = @('MicrosoftCorporationII.WindowsSubsystemForLinux') }
    hyperv         = @{ title = 'Hyper-V and Sandbox';      feat = @('Containers-DisposableClientVM','Microsoft-Hyper-V-All','HypervisorPlatform','VirtualMachinePlatform','Containers') }
    netfx3         = @{ title = '.NET Framework 3.5';       feat = @('NetFx3') }
}
$script:StoreIds = @{
    'Microsoft.GamingApp' = '9MV0B5HZVK9Z'; 'Microsoft.GamingServices' = '9MWPM2CQNLHN'; 'Microsoft.XboxIdentityProvider' = '9WZDNCRD1HKW'; 'Microsoft.Xbox.TCUI' = '9NKNC0LD5NN6'
    'Microsoft.Windows.Photos' = '9WZDNCRFJBH4'; 'Microsoft.Paint' = '9PCFS5B6T72H'; 'Microsoft.WindowsNotepad' = '9MSMLRH6LZF3'; 'Microsoft.ScreenSketch' = '9MZ95KL8MR0L'
    'Microsoft.ZuneMusic' = '9WZDNCRFJ3PT'; 'Microsoft.ZuneVideo' = '9WZDNCRFJ3P2'
    'Microsoft.XboxGamingOverlay' = '9NZKPSTSNW4P'; 'Microsoft.WindowsTerminal' = '9N0DX20HK701'; 'Microsoft.WindowsCalculator' = '9WZDNCRFHVN5'; 'Microsoft.HEIFImageExtension' = '9PMMSR1CGPWG'; 'Microsoft.HEVCVideoExtension' = '9N4WGH0Z6VHQ'
    'Microsoft.WebpImageExtension' = '9PG2DK419DRG'; 'Microsoft.VP9VideoExtensions' = '9N4D0MSMP0PT'; 'Microsoft.AV1VideoExtension' = '9MVZQVXJBQ9V'; 'Microsoft.WebMediaExtensions' = '9N5TDP8VCMHS'
    'Microsoft.RawImageExtension' = '9NCTDW2W1BH8'; 'Microsoft.MPEG2VideoExtension' = '9N95Q1ZZPMH4'; 'Microsoft.AVCEncoderVideoExtension' = '9PB0TRCNRHFX'; 'Microsoft.HEVCVideoExtensions' = '9NMZLZ57R3T7'; 'MicrosoftCorporationII.WindowsSubsystemForLinux' = '9P9TQF7MRM4R'
}
$script:CapAll = $null; $script:FeatAll = $null; $script:CapFail = $false; $script:FeatFail = $false
function Get-CapAllOnce {
    if ($null -eq $script:CapAll -and -not $script:CapFail) { try { $script:CapAll = @(Get-WindowsCapability -Online -LimitAccess -ErrorAction Stop) } catch { $script:CapFail = $true } }
    return $script:CapAll
}
function Get-FeatAllOnce {
    if ($null -eq $script:FeatAll -and -not $script:FeatFail) { try { $script:FeatAll = @(Get-WindowsOptionalFeature -Online -ErrorAction Stop) } catch { $script:FeatFail = $true } }
    return $script:FeatAll
}
$script:NetMakers = $null; $script:NetMakersRead = $false
function Get-NetMakersOnce {
    if ($script:NetMakersRead) { return $script:NetMakers }
    $script:NetMakersRead = $true
    try {
        $out = @()
        $devs = @(Get-CimInstance Win32_PnPEntity -Filter "PNPClass='Net'" -ErrorAction Stop | Where-Object { "$($_.PNPDeviceID)" -match '^(PCI|USB)\\' })
        if ($devs.Count -eq 0) { return $null }
        foreach ($d in $devs) {
            $who = switch -Regex ("$($d.PNPDeviceID) $($d.Name)") {
                'VEN_8086|VID_8087|(?i)\bIntel\b' { 'Intel'; break }
                'VEN_10EC|VID_0BDA|(?i)Realtek' { 'Realtek'; break }
                'VEN_14C3|VEN_1814|VID_0E8D|VID_148F|(?i)MediaTek|Ralink' { 'Mediatek|Ralink'; break }
                'VEN_168C|VEN_17CB|VEN_1969|VID_0CF3|(?i)Qualcomm|Atheros|Killer' { 'Qualcomm|Atheros'; break }
                'VEN_14E4|VID_0A5C|(?i)Broadcom' { 'Broadcom'; break }
                'VEN_11AB|VEN_1B4B|(?i)Marvell' { 'Marvel'; break }
                'VEN_1D6A|(?i)Aquantia|AQtion' { 'Aquantia|Marvel'; break }
                'VEN_15AD|(?i)VMware' { 'Vmware'; break }
                '^USB\\.*(RNDIS|NCM|Phone|Bluetooth)' { ''; break }
                default { $null }
            }
            if ($null -eq $who) { return $null }
            if ($who) { $out += $who }
        }
        $script:NetMakers = @($out | Select-Object -Unique)
    } catch { $script:NetMakers = $null }
    return $script:NetMakers
}
$script:LangKeep = $null
function Get-LangKeepOnce {
    if ($null -ne $script:LangKeep) { return $script:LangKeep }
    $l = @()
    try { $l += (Get-UICulture).Name } catch {}
    try { $l += [Globalization.CultureInfo]::InstalledUICulture.Name } catch {}
    try { $l += (Get-WinSystemLocale -ErrorAction Stop).Name } catch {}
    try { $l += @(Get-WinUserLanguageList -ErrorAction Stop | ForEach-Object { "$($_.LanguageTag)" }) } catch { $l = @() }
    $script:LangKeep = @($l | Where-Object { $_ } | Select-Object -Unique)
    return $script:LangKeep
}
function Get-PartCaps([string]$Id) {
    $p = $script:PartTable[$Id]; if (-not $p.cap) { return @() }
    $all = Get-CapAllOnce; if ($null -eq $all) { return @() }
    $hit = @($all | Where-Object { "$($_.State)" -eq 'Installed' } | Where-Object { $n = "$($_.Name)"; @($p.cap | Where-Object { $n -like $_ }).Count -gt 0 } | ForEach-Object { "$($_.Name)" })
    if ($p.filter -eq 'net') {
        $mk = Get-NetMakersOnce; if ($null -eq $mk) { return @() }
        foreach ($m in $mk) { $hit = @($hit | Where-Object { $_ -notmatch "(?i)\.Client\.($m)" }) }
    }
    if ($p.filter -eq 'lang') {
        $keep = Get-LangKeepOnce; if ($keep.Count -eq 0) { return @() }
        $hit = @($hit | Where-Object { $tag = ("$_" -split '~')[3]; $tag -and $tag -notlike 'und-*' -and $keep -notcontains $tag })
    }
    return @($hit)
}
function Get-PartApps([string]$Id) {
    $p = $script:PartTable[$Id]; if (-not $p.app) { return @() }
    return @(Get-AppxAllOnce | Where-Object { -not $_.NonRemovable } | ForEach-Object { "$($_.Name)" } | Where-Object { $n = $_; @($p.app | Where-Object { $n -like $_ }).Count -gt 0 } | Select-Object -Unique)
}
function Get-PartFeats([string]$Id) {
    $p = $script:PartTable[$Id]; if (-not $p.feat) { return @() }
    $all = Get-FeatAllOnce; if ($null -eq $all) { return @() }
    return @($p.feat | Where-Object { $n = $_; @($all | Where-Object { "$($_.FeatureName)" -eq $n -and "$($_.State)" -in 'Enabled','EnablePending' }).Count -gt 0 })
}
function Get-HealthTools {
    $out = @()
    foreach ($root in 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall') {
        foreach ($k in (Get-RegSubKeyNames $root)) {
            if ($k -notmatch "^\{$($script:GuidRx)\}$") { continue }
            $n = "$(Read-DetValLive "$root\$k" 'DisplayName')"
            if ($n -match '^(Microsoft Update Health Tools|Windows PC Health Check|Windows 1[01] Installation Assistant|Windows 10 Update Assistant|Update for .*\(KB(4023057|5001716)\).*)$') { $out += [pscustomobject]@{ Guid = $k; Name = $n } }
        }
    }
    return @($out)
}
$script:XboxHold = $null
# The Xbox app installs to <drive>\XboxGames unless told otherwise; .GamingRoot in the drive's root names the folder.
function Get-XboxFolders {
    $out = @()
    try {
        foreach ($d in @(Get-CimOnce Win32_LogicalDisk | Where-Object { "$($_.DriveType)" -eq '3' })) {
            $root = "$($d.DeviceID)"; $out += "$root\XboxGames"
            try {
                $f = "$root\.GamingRoot"
                if (Test-Path $f) {
                    $b = [IO.File]::ReadAllBytes($f)
                    if ($b.Length -gt 10 -and [Text.Encoding]::ASCII.GetString($b, 0, 4) -eq 'RGBX') {
                        $n = ([Text.Encoding]::Unicode.GetString($b, 8, $b.Length - 8) -split [char]0)[0].Trim('\')
                        if ($n -and $n -notmatch '[:*?"<>|]') { $out += "$root\$n" }
                    }
                }
            } catch {}
        }
    } catch {}
    return @($out | Select-Object -Unique)
}
# Every add-on gets a folder of its own next to the games. Only a game lists a program to start.
function Get-XboxGames {
    $out = @()
    foreach ($dir in (Get-XboxFolders)) {
        if (-not (Test-Path $dir)) { continue }
        foreach ($g in @(Get-ChildItem -Path $dir -Directory -ErrorAction SilentlyContinue | Where-Object { $_.Name -ne 'GameSave' })) {
            $in = "$($g.FullName)\Content"
            $text = $null; try { $text = [IO.File]::ReadAllText("$in\MicrosoftGame.config") } catch {}
            if ($null -ne $text) { if ($text -match '(?i)<Executable\b') { $out += "$($g.Name)" }; continue }
            $exe = $null; try { $exe = @([IO.Directory]::GetFiles($in, '*.exe')).Count } catch [IO.DirectoryNotFoundException] { $exe = 0 } catch {}
            if ($null -eq $exe -or $exe -gt 0) { $out += "$($g.Name)" }
        }
    }
    return @($out | Select-Object -Unique)
}
function Get-XboxHold {
    if ($null -ne $script:XboxHold) { return $script:XboxHold }
    $why = ''
    if (Get-HandheldName) { $why = 'handheld: Xbox mode and the Xbox button use it' }
    if (-not $why) {
        $g = @(Get-XboxGames)
        if ($g.Count -eq 1) { $why = "$($g[0]), installed through the Xbox app, needs it" }
        elseif ($g.Count -eq 2) { $why = "$($g[0]) and $($g[1]), installed through the Xbox app, need it" }
        elseif ($g.Count -gt 2) { $why = "$($g[0]) and $($g.Count - 1) other games installed through the Xbox app need it" }
        elseif (@(Get-AppxAllOnce | Where-Object { "$($_.Name)" -in 'Microsoft.MinecraftUWP','Microsoft.4297127D64EC6' }).Count -gt 0) { $why = 'Minecraft signs in with it' }
    }
    $script:XboxHold = $why
    return $why
}
# What opens a file once the app that did is gone. Windows keeps the default you once had even when that app is removed,
# and then looks at nothing but that and the actions of the file type itself. For a picture the only one of those is
# Print. So the replacement is an Open action on the file type (seen on a real PC: a new default alone is ignored).
$script:OldViewer = 'PhotoViewer.FileAssoc.Tiff'
$script:OldViewerCaps = 'HKLM:\SOFTWARE\Microsoft\Windows Photo Viewer\Capabilities\FileAssociations'
$script:OldPlayerCaps = 'HKLM:\SOFTWARE\Clients\Media\Windows Media Player\Capabilities\FileAssociations'
$script:TypeActions = 'HKCU:\Software\Classes\SystemFileAssociations'
$script:PrtScKey = 'HKCU:\Control Panel\Keyboard'
$script:OpenKinds = @(
    @{ id = 'pictures'; what = 'pictures';           app = @('Microsoft.Windows.Photos'); test = @('.jpg','.png'); ext = @('.jpg','.jpeg','.jpe','.jfif','.png','.bmp','.dib','.tif','.tiff'); by = @('viewer') }
    @{ id = 'webpics';  what = 'GIF and WebP files'; app = @('Microsoft.Windows.Photos'); test = @('.gif'); ext = @('.gif','.webp','.avif'); by = @('browser') }
    @{ id = 'heic';     what = 'iPhone photos';      app = @('Microsoft.Windows.Photos'); ext = @('.heic','.heif'); by = @('viewer') }
    @{ id = 'videos';   what = 'videos';             app = @('Microsoft.ZuneMusic','Microsoft.ZuneVideo'); test = @('.mp4','.mov'); ext = @('.mp4','.m4v','.mov','.avi','.wmv','.mkv','.mpg','.mpeg','.3gp','.mts','.m2ts'); by = @('player','browser') }
    @{ id = 'webvideo'; what = 'WebM videos';        app = @('Microsoft.ZuneMusic','Microsoft.ZuneVideo'); ext = @('.webm'); by = @('browser') }
    @{ id = 'music';    what = 'music';              app = @('Microsoft.ZuneMusic'); test = @('.mp3','.wav'); ext = @('.mp3','.wav','.flac','.m4a','.aac','.wma'); by = @('player','browser') }
    @{ id = 'webmusic'; what = 'OGG and Opus files'; app = @('Microsoft.ZuneMusic'); ext = @('.ogg','.opus'); by = @('browser') }
    @{ id = 'pdf';      what = 'PDF files';          app = @('edge'); test = @('.pdf'); ext = @('.pdf'); by = @('browser') }
    @{ id = 'web';      what = 'saved web pages';    app = @('edge'); ext = @('.htm','.html','.xhtml','.svg'); by = @('browser') }
    @{ id = 'text';     what = 'text files';         app = @('Microsoft.WindowsNotepad'); test = @('.txt'); ext = @('.txt','.log','.md'); by = @('notepad') }
)
$script:BrowserReads = '.gif','.webp','.avif','.svg','.webm','.mp4','.m4v','.mp3','.wav','.flac','.m4a','.ogg','.opus','.pdf','.htm','.html','.xhtml'
# Programs made to look at or play files, as opposed to editors that merely can.
$script:KnownOpeners = '(?i)VLC|mpv|mpc-?(hc|be)|PotPlayer|KMPlayer|SMPlayer|foobar2000|AIMP|Winamp|MusicBee|IrfanView|ImageGlass|XnView|FastStone|Honeyview|BandiView|nomacs|qView|JPEGView|PicView|SumatraPDF|Acro(bat|Exch)|Foxit|PDFXEdit'
function Get-CommandExe([string]$Cmd) { if ($Cmd -match '(?i)^\s*(?:"([^"]+\.exe)"|(\S+\.exe))') { return "$($Matches[1])$($Matches[2])" }; return '' }
function Test-CommandThere([string]$Cmd) {
    if (-not $Cmd) { return $false }
    $exe = Get-CommandExe ([Environment]::ExpandEnvironmentVariables($Cmd))
    return (-not ($exe -like '?:\*' -and -not (Test-Path $exe)))
}
# The command a file type's Open runs; $null when it has none or its program is gone, '' for a Store app.
function Get-ProgIdCommand([string]$ProgId, [string]$Not = '') {
    if (-not $ProgId) { return $null }
    if ($ProgId -like 'cmd:*') { return $ProgId.Substring(4) }
    foreach ($root in 'HKCU:\Software\Classes','HKLM:\SOFTWARE\Classes') {
        $k = "$root\$ProgId"
        $cmd = $null; foreach ($verb in 'open','play') { if ($null -eq $cmd -and (Test-RegKey "$k\shell\$verb\command")) { $cmd = "$(Read-DetValLive "$k\shell\$verb\command" '(default)')" } }
        if ($null -eq $cmd) { continue }
        if ($Not -and "$(Read-DetValLive "$k\Application" 'AppUserModelID')" -like "${Not}_*") { continue }
        $cmd = [Environment]::ExpandEnvironmentVariables($cmd)
        $exe = Get-CommandExe $cmd
        if ($exe -like '?:\*' -and -not (Test-Path $exe)) { continue }
        return $cmd
    }
    return $null
}
function Test-ProgIdOpens([string]$ProgId, [string]$Not = '') { return ($null -ne (Get-ProgIdCommand $ProgId $Not)) }
function Get-PickedProgId([string]$Key) {
    foreach ($k in "$Key\UserChoiceLatest\ProgId","$Key\UserChoiceLatest","$Key\UserChoice") { $v = "$(Read-DetValLive $k 'ProgId')"; if ($v) { return $v } }
    return ''
}
# The types Windows tries for a file: the default you picked and nothing else, or without one what is registered for it.
function Get-FileProgIds([string]$Ext) {
    $fe = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\$Ext"
    $pick = Get-PickedProgId $fe
    if ($pick) { return @($pick) }
    # Windows' own names for web files lead to Internet Explorer
    return @(@("$(Read-DetValLive "HKCU:\Software\Classes\$Ext" '(default)')","$(Read-DetValLive "HKLM:\SOFTWARE\Classes\$Ext" '(default)')") +
        @(foreach ($k in $fe,"HKCU:\Software\Classes\$Ext","HKLM:\SOFTWARE\Classes\$Ext") { Get-RegValueNames "$k\OpenWithProgids" }) | Where-Object { $_ -and $_ -notmatch '(?i)^(x?htmlfile|svgfile)$' })
}
function Test-FileOpens([string]$Ext, [string]$Not = '') {
    foreach ($id in (Get-FileProgIds $Ext)) { if (Test-ProgIdOpens $id $Not) { return $true } }
    if ($Not) { return $false }
    # a type that still names a missing program hides the actions below it
    if (Get-StaleProgId $Ext) { return $false }
    foreach ($root in 'HKCU:\Software\Classes','HKLM:\SOFTWARE\Classes') { if (Test-CommandThere "$(Read-DetValLive "$root\SystemFileAssociations\$Ext\shell\open\command" '(default)')") { return $true } }
    return $false
}
function Get-StaleProgId([string]$Ext) {
    foreach ($id in @(Get-FileProgIds $Ext | Select-Object -First 1)) {
        foreach ($root in 'HKCU:\Software\Classes','HKLM:\SOFTWARE\Classes') { if ("$(Read-DetValLive "$root\$id\shell\open\command" '(default)')" -and -not (Test-ProgIdOpens $id)) { return $id } }
    }
    return ''
}
function Test-OldViewer { return ((Test-Path "$env:ProgramFiles\Windows Photo Viewer\PhotoViewer.dll") -and (Test-ProgIdOpens $script:OldViewer)) }
$script:RegApps = $null
function Get-RegisteredApps {
    if ($null -ne $script:RegApps) { return $script:RegApps }
    $script:RegApps = @(foreach ($h in 'HKCU:','HKLM:') { foreach ($n in (Get-RegValueNames "$h\SOFTWARE\RegisteredApplications")) { $p = "$(Read-DetValLive "$h\SOFTWARE\RegisteredApplications" $n)"; if ($p -and "$n $p" -match $script:KnownOpeners) { "$h\$($p.Trim('\'))\FileAssociations" } } })
    return $script:RegApps
}
function Find-KnownOpener([string]$Ext) {
    foreach ($k in (Get-RegisteredApps)) {
        $id = "$(Read-DetValLive $k $Ext)"
        if ($id -and (Get-ProgIdCommand $id)) { return $id }
    }
    return ''
}
$script:BrowserId = $null
function Get-BrowserProgId {
    if ($null -ne $script:BrowserId) { return $script:BrowserId }
    $script:BrowserId = ''
    $id = Get-PickedProgId 'HKCU:\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https'
    if (Test-ProgIdOpens $id) { $script:BrowserId = $id; return $id }
    foreach ($h in 'HKCU:','HKLM:') {
        foreach ($n in (Get-RegSubKeyNames "$h\SOFTWARE\Clients\StartMenuInternet")) {
            $id = "$(Read-DetValLive "$h\SOFTWARE\Clients\StartMenuInternet\$n\Capabilities\FileAssociations" '.html')"
            if ($id -and (Test-ProgIdOpens $id)) { $script:BrowserId = $id; return $id }
        }
    }
    return ''
}
function Find-Opener([string]$Ext, $By) {
    $id = Find-KnownOpener $Ext; if ($id) { return $id }
    foreach ($b in $By) {
        $id = switch ($b) {
            'viewer'  { if (Test-OldViewer) { $script:OldViewer } }
            'player'  { foreach ($p in "$(Read-DetValLive $script:OldPlayerCaps $Ext)","WMP11.AssocFile.$($Ext.Trim('.').ToUpper())","$(Read-DetValLive $script:OldPlayerCaps '.mp4')") { if (Test-ProgIdOpens $p) { $p; break } } }
            'browser' { if ($script:BrowserReads -contains $Ext) { Get-BrowserProgId } }
            'notepad' { foreach ($e in "$env:SystemRoot\System32\notepad.exe","$env:SystemRoot\notepad.exe") { if (Test-Path $e) { "cmd:`"$e`" `"%1`""; break } } }
        }
        if ($id -and (Get-ProgIdCommand $id)) { return $id }
    }
    return ''
}
function Test-OpenerGone($Kind) {
    if ($Kind.app -contains 'edge') { return (-not (Test-Path (Get-EdgeExe))) }
    $all = @(Get-AppxAllOnce); if ($all.Count -eq 0) { return $false }
    return (@($all | Where-Object { $Kind.app -contains "$($_.Name)" }).Count -eq 0)
}
function Get-BrokenKinds {
    foreach ($k in $script:OpenKinds) {
        if (-not $k.test -or -not (Test-OpenerGone $k)) { continue }
        if (@($k.test | Where-Object { -not (Test-FileOpens $_) }).Count -gt 0) { $k }
    }
}
# Both are Microsoft's own optional features, small, with nothing in the background.
function Add-OldApp([string]$What, [string]$Name, [string]$Cap, [string]$Feature = '') {
    Write-Line "OPEN nothing on this PC opens $What, so Windows' own old $Name comes back. This can take a few minutes..." 'STEP'
    try {
        $f = $null; if ($Feature) { $f = Get-WindowsOptionalFeature -Online -FeatureName $Feature -ErrorAction SilentlyContinue }
        if ($f -and "$($f.State)" -like 'Disabled*') { Enable-WindowsOptionalFeature -Online -FeatureName $Feature -All -NoRestart -WarningAction SilentlyContinue -ErrorAction Stop | Out-Null }
        else { foreach ($c in @(Get-CapAllOnce | Where-Object { "$($_.Name)" -like "$Cap*" -and "$($_.State)" -ne 'Installed' } | Select-Object -First 1)) { Add-WindowsCapability -Online -Name $c.Name -ErrorAction Stop | Out-Null } }
    } catch { Write-Line "OPEN it could not be added ($(("$($_.Exception.Message)" -split "`n")[0].Trim())). Windows Update has to be on for this." 'WARN' }
}
function Test-PlayerLeft { return ((Find-KnownOpener '.mp4') -or @(Get-AppxAllOnce | Where-Object { "$($_.Name)" -eq 'Microsoft.ZuneMusic' }).Count -gt 0) }
function Set-TypeAction([string]$Ext, [string]$Id, [string]$Mark = '1') {
    $a = "$($script:TypeActions)\$Ext\shell"
    Set-Reg -Path $a -Name '(Default)' -Value 'open' -Type String
    Set-Reg -Path "$a\open" -Name 'EventHorizon' -Value $Mark -Type String
    Set-Reg -Path "$a\open\command" -Name '(Default)' -Value (Get-ProgIdCommand $Id) -Type String
    $stale = Get-StaleProgId $Ext
    if (-not $stale) { $stale = @(Get-FileProgIds $Ext | Where-Object { Read-DetValLive "HKCU:\Software\Classes\$_\shell\open" 'EventHorizon' } | Select-Object -First 1) -join '' }
    if ($stale) {
        Set-Reg -Path "HKCU:\Software\Classes\$stale\shell\open" -Name 'EventHorizon' -Value '1' -Type String
        Set-Reg -Path "HKCU:\Software\Classes\$stale\shell\open\command" -Name '(Default)' -Value (Get-ProgIdCommand $Id) -Type String
    }
}
function Set-Openers([switch]$AddMissing) {
    $script:RegApps = $null; $script:BrowserId = $null
    if (@(Get-AppxAllOnce).Count -eq 0) { return }
    $gone = @($script:OpenKinds | Where-Object { Test-OpenerGone $_ })
    Clear-OpenerKinds @($script:OpenKinds | Where-Object { $gone -notcontains $_ }) -KeepSwaps
    $gone = @($gone | Where-Object { $script:SwapDry -notcontains $_.id })
    if ($gone.Count -eq 0) { return }
    if ($AddMissing -and -not $DryRun) {
        $no = @(Get-BrokenKinds | ForEach-Object { $_.id })
        if ($no -contains 'videos' -and -not (Find-Opener '.mov' @('player'))) { Add-OldApp 'videos' 'Media Player' 'Media.WindowsMediaPlayer' 'WindowsMediaPlayer' }
        if ($no -contains 'text' -and -not (Find-Opener '.txt' @('notepad'))) { Add-OldApp 'text files' 'Notepad' 'Microsoft.Windows.Notepad.System' }
    }
    foreach ($k in $gone) {
        $did = @{}
        foreach ($x in $k.ext) {
            if (Test-FileOpens $x) { continue }
            $id = Find-Opener $x $k.by
            if (-not $id) { continue }
            if (-not $DryRun) {
                Set-TypeAction $x $id
            }
            $did[$id] = $true
        }
        if ($did.Count -gt 0) {
            $with = @($did.Keys | ForEach-Object { if ($_ -eq $script:OldViewer) { 'the old Windows Photo Viewer' } elseif ($_ -like 'WMP*') { 'the old Windows Media Player' } elseif ($_ -like 'cmd:*notepad.exe*') { 'the classic Notepad' } elseif ($_ -eq $script:BrowserId) { 'your browser' } else { ($_ -split '[.\-]')[0] } } | Select-Object -Unique) -join ' and '
            Write-Line "OPEN $($k.what): $(if ($DryRun) { 'would open in ' })$with" $(if ($DryRun) { 'DRY' } else { 'OK' })
        }
        # offered under Open with too
        if ($k.id -eq 'pictures' -and -not $DryRun -and (Test-OldViewer)) { foreach ($x in $k.ext) { if (-not (Read-DetValLive $script:OldViewerCaps $x)) { Set-Reg -Path $script:OldViewerCaps -Name $x -Value $script:OldViewer -Type String } } }
    }
    if ($DryRun) { return }
    foreach ($k in @(Get-BrokenKinds)) { Write-Line "OPEN nothing on this PC opens $($k.what) any more. $(if ($k.id -in 'videos','music') { 'Fix it on Home brings back a small player, or install VLC' } elseif ($k.id -eq 'text') { 'Fix it on Home brings back the classic Notepad' } else { 'Install a program for them' })." 'WARN' }
}
# The app is back, so its file types go back to it. Only what this app set: the mark says which.
function Clear-OpenerKinds($Kinds, [switch]$KeepSwaps) {
    $have = @(Get-RegSubKeyNames $script:TypeActions)
    foreach ($x in @($Kinds | ForEach-Object { $_.ext } | Where-Object { $have -contains $_ })) {
        $mark = "$(Read-DetValLive "$($script:TypeActions)\$x\shell\open" 'EventHorizon')"
        if ($mark -and $mark -ne '1') {
            if ($KeepSwaps -and (Get-ProgIdCommand $mark)) { continue }
            if ("$(Read-DetValLive "HKCU:\Software\Classes\$x" '(default)')" -eq $mark) { Remove-RegValue "HKCU:\Software\Classes\$x" '(Default)' }
        }
        foreach ($id in (Get-FileProgIds $x)) {
            $o = "HKCU:\Software\Classes\$id\shell\open"
            if (-not (Read-DetValLive $o 'EventHorizon')) { continue }
            Remove-RegValue "$o\command" '(Default)'; Remove-RegValue $o 'EventHorizon'
            foreach ($k in "$o\command",$o) { Remove-EmptyKey $k }
        }
        $a = "$($script:TypeActions)\$x\shell"
        if (-not (Read-DetValLive "$a\open" 'EventHorizon')) { continue }
        Remove-RegValue "$a\open\command" '(Default)'; Remove-RegValue "$a\open" 'EventHorizon'; Remove-RegValue $a '(Default)'
        foreach ($k in "$a\open\command","$a\open",$a) { Remove-EmptyKey $k }
    }
}
function Clear-Openers([string]$AppName) {
    if ($AppName -eq 'Microsoft.ScreenSketch' -and "$(Read-DetValLive $script:PartMark 'prtsc')") { Remove-RegValue $script:PrtScKey 'PrintScreenKeyForSnippingEnabled'; Remove-RegValue $script:PartMark 'prtsc' }
    Clear-OpenerKinds @($script:OpenKinds | Where-Object { $_.app -contains $AppName })
}
# A better program goes in, its files go to it, and then Windows' own goes. In that order: if the download fails,
# nothing is taken away.
$script:SwapMark = 'HKLM:\SOFTWARE\EventHorizon\Swaps'
$script:SwapDry = @()
$script:SwapTable = [ordered]@{
    vlc     = @{ title = 'VLC';        from = 'videolan.org';          winget = 'VideoLAN.VLC';          reg = 'VLC';        exe = 'VideoLAN\VLC\vlc.exe';        part = 'players'; kinds = @('videos','webvideo','music','webmusic') }
    qview   = @{ title = 'qView';      from = 'interversehq.com/qview'; winget = 'jurplel.qView';         reg = 'qView';      exe = 'qView\qView.exe';             part = 'photos';  kinds = @('pictures','webpics','heic') }
    sumatra = @{ title = 'SumatraPDF'; from = 'sumatrapdfreader.org';  winget = 'SumatraPDF.SumatraPDF'; reg = 'SumatraPDF'; exe = 'SumatraPDF\SumatraPDF.exe';   part = '';        kinds = @('pdf') }
}
function Get-SwapExe($S) {
    foreach ($b in $env:ProgramFiles,${env:ProgramFiles(x86)},$env:LOCALAPPDATA,"$env:LOCALAPPDATA\Programs") { if ($b -and (Test-Path "$b\$($S.exe)")) { return "$b\$($S.exe)" } }
    return ''
}
function Get-SwapHive($S) { foreach ($h in 'HKLM:','HKCU:') { if ("$(Read-DetValLive "$h\SOFTWARE\RegisteredApplications" $S.reg)") { return $h } }; return '' }
function Get-SwapProgId($S, [string]$Ext) {
    $h = Get-SwapHive $S; if (-not $h) { return '' }
    $id = "$(Read-DetValLive "$h\$("$(Read-DetValLive "$h\SOFTWARE\RegisteredApplications" $S.reg)".Trim('\'))\FileAssociations" $Ext)"
    if ($id -and (Get-ProgIdCommand $id)) { return $id }
    return ''
}
# A default you picked yourself, still working and not this program. Windows signs those so that no program can change them.
function Get-OtherPick([string]$Ext, [string]$Mine) {
    $pick = Get-PickedProgId "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\$Ext"
    if (-not $pick -or $pick -eq $Mine -or -not (Test-ProgIdOpens $pick)) { return '' }
    if (Read-DetValLive "HKCU:\Software\Classes\$pick\shell\open" 'EventHorizon') { return '' }
    return $pick
}
function Get-ProgIdName([string]$ProgId) {
    if ($ProgId -like 'PhotoViewer*' -or "$(Get-ProgIdCommand $ProgId)" -match 'PhotoViewer\.dll') { return 'the old Windows Photo Viewer' }
    $exe = Get-CommandExe "$(Get-ProgIdCommand $ProgId)"
    if (-not $exe) { return 'the app you picked' }
    $n = ''; try { $n = "$((Get-Item -LiteralPath $exe -ErrorAction Stop).VersionInfo.FileDescription)".Trim() } catch {}
    if ($n -and $n.Length -le 40) { return $n }
    return [IO.Path]::GetFileNameWithoutExtension(($exe -split '\\')[-1])
}
function Test-SwapDone([string]$Id) {
    $s = $script:SwapTable[$Id]
    if (-not (Get-SwapExe $s)) { return $false }
    if (-not $s.part) { return $true }
    return (Test-PartGone $s.part)
}
function Get-SwapAsks {
    foreach ($id in $script:SwapTable.Keys) {
        if (-not "$(Read-DetValLive $script:SwapMark $id)") { continue }
        $s = $script:SwapTable[$id]; if (-not (Get-SwapExe $s)) { continue }
        $what = @(); $who = ''; $ext = @()
        foreach ($k in @($script:OpenKinds | Where-Object { $s.kinds -contains $_.id -and $_.test })) {
            $mine = @($k.test | Where-Object { Get-OtherPick $_ (Get-SwapProgId $s $_) })
            if ($mine.Count -gt 0) { $what += $(if ($mine.Count -lt @($k.test).Count) { "$(($mine | ForEach-Object { $_.Trim('.').ToUpper() }) -join ' and ') files" } else { $k.what }); $ext += $mine; if (-not $who) { $who = Get-ProgIdName (Get-OtherPick $mine[0] '') } }
        }
        if ($what.Count -gt 0) { "$id|$($s.title)|$(if ((Get-SwapHive $s) -eq 'HKCU:') { 'registeredAppUser' } else { 'registeredAppMachine' })|$($s.reg)|$($what -join ' and ')|$($who -replace '\|','')|$($ext -join ' ')" }
    }
}
function Install-Swap([string]$Id) {
    $s = $script:SwapTable[$Id]
    if (Get-SwapExe $s) { Write-Line "$($s.title) is already installed" 'OK' }
    elseif ($DryRun) {
        Write-Line "would install $($s.title) from $($s.from) (winget $($s.winget))" 'DRY'
        if ($s.part) { Write-Line "would then remove $($script:PartTable[$s.part].title)" 'DRY' }
        $script:SwapDry += $s.kinds
        return
    }
    else {
        if (-not (Get-Command winget -ErrorAction SilentlyContinue)) { Write-Line "winget isn't on this PC, so $($s.title) was skipped and Windows' own app stays. Install App Installer from the Microsoft Store and try again, or get $($s.title) from $($s.from)." 'WARN'; return }
        Write-Line "Downloading $($s.title). This can take a few minutes..." 'INFO'
        $said = @(winget install --id $s.winget -e --source winget --scope machine --silent --accept-source-agreements --accept-package-agreements)
        $code = $LASTEXITCODE
        if (-not (Get-SwapExe $s)) {
            $last = @($said | ForEach-Object { "$_".Trim() } | Where-Object { $_ -match '[A-Za-z]{3}' } | Select-Object -Last 1) -join ''
            Write-Line "$($s.title) was not installed (winget said: $(if ($last) { $last } else { $code })). Windows' own app stays." 'WARN'
            return
        }
        Write-Line "$($s.title) installed" 'OK'
    }
    $script:RegApps = $null
    if ($s.part) { Remove-Part $s.part; $script:AppxAll = $null; $script:CapAll = $null; $script:FeatAll = $null }
    Set-Reg -Path $script:SwapMark -Name $Id -Value '1' -Type String
    $n = 0
    foreach ($x in @($script:OpenKinds | Where-Object { $s.kinds -contains $_.id } | ForEach-Object { $_.ext })) {
        $to = Get-SwapProgId $s $x
        if (-not $to -or (Get-OtherPick $x $to)) { continue }
        $n++
        if ($DryRun) { continue }
        $pick = Get-PickedProgId "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\$x"
        if ($pick -eq $to) { continue }
        Set-TypeAction $x $to $to
        if ($pick) { continue }
        # nothing picked: name the default, or Windows asks as soon as two programs offer to open it
        $def = "$(Read-DetValLive "HKCU:\Software\Classes\$x" '(default)')"; if (-not $def) { $def = "$(Read-DetValLive "HKLM:\SOFTWARE\Classes\$x" '(default)')" }
        if ($def -ne $to) { Set-Reg -Path "HKCU:\Software\Classes\$x" -Name '(Default)' -Value $to -Type String }
    }
    if ($n -gt 0) { Write-Line "OPEN $n file type$(if ($n -ne 1) { 's' }) $(if ($DryRun) { 'would ' })open in $($s.title)" $(if ($DryRun) { 'DRY' } else { 'OK' }) }
}
function Restore-Swap([string]$Id) {
    $s = $script:SwapTable[$Id]
    if ($s.part) { Restore-Part $s.part }
    if (-not $DryRun) {
        Clear-OpenerKinds @($script:OpenKinds | Where-Object { $s.kinds -contains $_.id })
        Remove-RegValue $script:SwapMark $Id
        Set-Openers
    }
    Write-Line "$($s.title) stays installed. Tools > Uninstaller takes it off." 'INFO'
}
function Get-PartHold([string]$Id) {
    switch -Regex ($Id) {
        '^xbox|^gamingservices$' { return (Get-XboxHold) }
        '^photos$' { if (-not (Test-OldViewer) -and -not (Find-KnownOpener '.jpg') -and -not (Test-FileOpens '.jpg' 'Microsoft.Windows.Photos')) { return 'nothing else on this PC opens pictures: install a viewer first' } }
        '^players$' { if (-not (Find-KnownOpener '.mp4')) { return 'nothing else on this PC plays videos: install VLC first' } }
        '^notepad$' { if (-not (Test-Path "$env:SystemRoot\System32\notepad.exe") -and -not (Test-Path "$env:SystemRoot\notepad.exe")) { return 'the classic Notepad is not on this PC, so there would be none left' } }
        '^(wifidrivers|landrivers)$' { if ($null -eq (Get-NetMakersOnce)) { return "the maker of a network adapter in this PC was not recognised" } }
        '^otherlang$' { if ((Get-LangKeepOnce).Count -eq 0) { return 'the languages in use could not be read' } }
        '^(wsl|hyperv)$' {
            if (@(Get-RegSubKeyNames 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Lxss' | Where-Object { $_ -match $script:GuidRx }).Count -gt 0) { return 'a Linux distribution is installed' }
            if ($Id -eq 'hyperv') {
                if (@(Get-ChildItem -Path "$env:ProgramData\Microsoft\Windows\Hyper-V\Virtual Machines" -Filter '*.vmcx' -ErrorAction SilentlyContinue).Count -gt 0) { return 'a virtual machine is set up' }
                $s = @(Get-RegSubKeyNames 'HKLM:\SYSTEM\CurrentControlSet\Services' | Where-Object { $_ -match '^(com\.docker\.service|BstHdDrv|BlueStacksDrv|MEmuSVC|LdBoxDrv|NoxDrv)' })
                if ($s.Count -gt 0) { return 'Docker or an Android emulator is installed' }
            }
        }
    }
    return ''
}
# $true = not on this PC (any more), $false = still here, '?' = cannot be read.
function Test-PartGone([string]$Id) {
    $p = $script:PartTable[$Id]; if (-not $p) { return '?' }
    if ($Id -eq 'healthtools') { return (@(Get-HealthTools).Count -eq 0) }
    if ($Id -eq 'rdc') { return (-not (Test-Path "$env:SystemRoot\System32\mstsc.exe")) }
    if ($p.cap -and $null -eq (Get-CapAllOnce)) { return '?' }
    if ($p.feat -and $null -eq (Get-FeatAllOnce)) { return '?' }
    if ($p.filter -eq 'net' -and $null -eq (Get-NetMakersOnce)) { return '?' }
    if ($p.filter -eq 'lang' -and (Get-LangKeepOnce).Count -eq 0) { return '?' }
    if ((Get-PartApps $Id).Count + (Get-PartCaps $Id).Count + (Get-PartFeats $Id).Count -gt 0) { return $false }
    foreach ($s in @($p.svc)) {
        if (-not $s) { continue }
        $k = "HKLM:\SYSTEM\CurrentControlSet\Services\$s"
        if ((Test-Path $k) -and "$(Read-DetValLive $k 'Start')" -ne '4') { return $false }
    }
    return $true
}
function Remove-Part([string]$Id) {
    $p = $script:PartTable[$Id]
    $hold = Get-PartHold $Id
    if ($hold) { Write-Line "PART kept $($p.title): $hold" 'WARN'; return }
    $noted = New-Object System.Collections.Generic.List[string]
    $apps = @(Get-PartApps $Id)
    foreach ($a in $apps) { Remove-App $a }
    if ($apps.Count -gt 0 -and -not $DryRun) {
        $script:AppxAll = $null
        $still = @(Get-PartApps $Id)
        foreach ($a in $apps) { if ($still -notcontains $a) { Save-Undo @{ kind = 'app'; name = $a; store = "$($script:StoreIds[$a])" }; $noted.Add("app:$a") } }
    }
    foreach ($c in @(Get-PartCaps $Id)) {
        if ($DryRun) { Write-Line "CAP  would remove $c" 'DRY'; continue }
        try { Remove-WindowsCapability -Online -Name $c -ErrorAction Stop | Out-Null; Save-Undo @{ kind = 'cap'; name = $c }; $noted.Add("cap:$c"); Write-Line "CAP  removed $c" 'OK' }
        catch { Write-Line "CAP  could not remove $c ($(("$($_.Exception.Message)" -split "`n")[0].Trim()))" 'WARN' }
    }
    foreach ($f in @(Get-PartFeats $Id)) {
        if ($DryRun) { Write-Line "FEAT would switch off $f" 'DRY'; continue }
        try { Disable-WindowsOptionalFeature -Online -FeatureName $f -NoRestart -WarningAction SilentlyContinue -ErrorAction Stop | Out-Null; Save-Undo @{ kind = 'feat'; name = $f }; $noted.Add("feat:$f"); Write-Line "FEAT switched off $f" 'OK' }
        catch { Write-Line "FEAT could not switch off $f ($(("$($_.Exception.Message)" -split "`n")[0].Trim()))" 'WARN' }
        $script:FeatAll = $null
    }
    # These four are on the never-touch list everywhere else, and only go when this part is asked for by name.
    foreach ($s in @($p.svc)) {
        if (-not $s) { continue }
        $k = "HKLM:\SYSTEM\CurrentControlSet\Services\$s"
        if (-not (Test-Path $k)) { continue }
        $old = Read-DetValLive $k 'Start'
        if ("$old" -eq '4') { continue }
        if ($DryRun) { Write-Line "SVC  would switch off $s" 'DRY'; continue }
        try {
            Set-ItemProperty -Path $k -Name Start -Value 4 -ErrorAction Stop
            Save-Undo @{ kind = 'svc'; name = $s; oldStart = $old }
            try { Stop-Service -Name $s -Force -ErrorAction SilentlyContinue } catch {}
            Write-Line "SVC  switched off $s" 'OK'
        } catch { Write-Line "SVC  could not switch off $s" 'WARN' }
    }
    if ($Id -eq 'snip' -and $noted.Count -gt 0 -and "$(Read-DetValLive $script:PrtScKey 'PrintScreenKeyForSnippingEnabled')" -ne '0') {
        Set-Reg -Path $script:PrtScKey -Name 'PrintScreenKeyForSnippingEnabled' -Value 0
        Set-Reg -Path $script:PartMark -Name 'prtsc' -Value '1' -Type String
        Write-Line "OPEN Print Screen copies the whole screen now, and Win+Print Screen saves it in Pictures > Screenshots" 'OK'
    }
    if ($Id -eq 'notepad' -and $noted.Count -gt 0) { Remove-RegValue 'HKLM:\SOFTWARE\Classes\Applications\notepad.exe' 'NoOpenWith' }
    if ($Id -eq 'healthtools') {
        foreach ($h in @(Get-HealthTools)) {
            if ($DryRun) { Write-Line "MSI  would uninstall $($h.Name)" 'DRY'; continue }
            try { $x = Start-Process -FilePath "$env:SystemRoot\System32\msiexec.exe" -ArgumentList "/x $($h.Guid) /qn /norestart" -Wait -PassThru -ErrorAction Stop; if ($x.ExitCode -in 0,1605,3010) { Write-Line "MSI  uninstalled $($h.Name)" 'OK' } else { Write-Line "MSI  $($h.Name) was not uninstalled (code $($x.ExitCode))" 'WARN' } }
            catch { Write-Line "MSI  $($h.Name) was not uninstalled ($($_.Exception.Message))" 'WARN' }
        }
    }
    if ($noted.Count -gt 0) {
        $old = "$(Read-DetValLive $script:PartMark $Id)"
        Set-Reg -Path $script:PartMark -Name $Id -Value ((@($old -split ';' | Where-Object { $_ }) + $noted | Select-Object -Unique) -join ';') -Type String
    }
}
# Putting parts back
function Add-PartCap([string]$Name) {
    if ($DryRun) { Write-Line "CAP  would add $Name" 'DRY'; return }
    try { Add-WindowsCapability -Online -Name $Name -ErrorAction Stop | Out-Null; Write-Line "CAP  added $Name" 'OK' }
    catch { Write-Line "CAP  could not add $Name ($(("$($_.Exception.Message)" -split "`n")[0].Trim())). Windows downloads it from Windows Update: that has to be on and online. It is also under Settings > System > Optional features." 'WARN' }
}
function Add-PartFeat([string]$Name) {
    if ($DryRun) { Write-Line "FEAT would switch on $Name" 'DRY'; return }
    try { Enable-WindowsOptionalFeature -Online -FeatureName $Name -All -NoRestart -WarningAction SilentlyContinue -ErrorAction Stop | Out-Null; Write-Line "FEAT switched on $Name (a restart finishes it)" 'OK' }
    catch { Write-Line "FEAT could not switch on $Name ($(("$($_.Exception.Message)" -split "`n")[0].Trim())). It is also under 'Turn Windows features on or off'." 'WARN' }
}
function Add-PartApp([string]$Name) {
    if (@(Get-AppxPackage -Name $Name -ErrorAction SilentlyContinue).Count -gt 0) { Write-Line "APPX $Name is already back" 'OK'; Clear-Openers $Name; return }
    if ($DryRun) { Write-Line "APPX would install $Name from the Microsoft Store" 'DRY'; return }
    if ($Name -eq 'Microsoft.WindowsStore') {
        try { Start-Process -FilePath "$env:SystemRoot\System32\WSReset.exe" -ArgumentList '-i' -ErrorAction Stop; Write-Line "APPX Windows is downloading the Microsoft Store again. It appears in Start in a few minutes." 'OK' }
        catch { Write-Line "APPX the Store could not be asked for. Press Win+R and run: wsreset -i" 'WARN' }
        return
    }
    $id = "$($script:StoreIds[$Name])"
    if (-not $id) { if ($Name -ne 'Microsoft.StorePurchaseApp') { Write-Line "APPX $Name comes back from the Microsoft Store: search for it there" 'WARN' }; return }
    if (Get-Command winget -ErrorAction SilentlyContinue) {
        winget install --id $id --source msstore --silent --accept-source-agreements --accept-package-agreements | Out-Null
        if (@(Get-AppxPackage -Name $Name -ErrorAction SilentlyContinue).Count -gt 0) {
            Write-Line "APPX installed $Name from the Microsoft Store" 'OK'
            Clear-Openers $Name
            return
        }
    }
    if ($Name -like 'Microsoft.HEVCVideoExtension*') { Write-Line "APPX HEVC could not be installed from here. Microsoft took the free one off the Store; the paid one (about a dollar) is at https://apps.microsoft.com/detail/9NMZLZ57R3T7" 'WARN'; return }
    Write-Line "APPX $Name could not be installed from here. Get it at https://apps.microsoft.com/detail/$id" 'WARN'
}
function Restore-Part([string]$Id) {
    $p = $script:PartTable[$Id]
    if ($Id -eq 'rdc') { Write-Line "Remote Desktop Connection comes back with Microsoft's installer: https://go.microsoft.com/fwlink/?linkid=2247659" 'WARN'; return }
    if ($Id -eq 'healthtools') { Write-Line "Windows Update installs its health tools again by itself when it wants them. Nothing to put back." 'INFO'; return }
    $noted = @("$(Read-DetValLive $script:PartMark $Id)" -split ';' | Where-Object { $_ })
    if ($noted.Count -eq 0) {
        foreach ($c in @($p.back)) { if ($c) { $noted += "cap:$c" } }
        if ($p.lang) { foreach ($l in (Get-LangKeepOnce)) { $noted += "cap:$($p.lang)~~~$l~0.0.1.0" } }
        foreach ($f in @($p.feat)) { if ($f -and $Id -notin 'smb1') { $noted += "feat:$f" } }
        if ($Id -ne 'promos') { foreach ($a in @($p.app)) { if ($a -and $script:StoreIds[$a] -or $a -eq 'Microsoft.WindowsStore') { $noted += "app:$a" } } }
        if ($noted.Count -eq 0 -and -not $p.svc) { Write-Line "$($p.title): nothing was noted when it went, so there is nothing to put back from here" 'WARN' }
    }
    foreach ($n in $noted) {
        $k, $v = $n -split ':', 2
        switch ($k) { 'cap' { Add-PartCap $v } 'feat' { Add-PartFeat $v } 'app' { Add-PartApp $v } }
    }
    foreach ($s in @($p.svc)) { if ($s) { Reset-Svc $s 3 } }
    if (-not $DryRun) { Remove-RegValue $script:PartMark $Id }
}

$script:RevertMap = @{
    HagsOn             = @(,@('HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers','HwSchMode'))
    NoMPO              = @(,@('HKLM:\SOFTWARE\Microsoft\Windows\Dwm','OverlayTestMode'))
    NoMitigations      = @(@('HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management','FeatureSettingsOverride'),@('HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management','FeatureSettingsOverrideMask'))
    NoHVCI             = @(,@('HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity','Enabled'))
    NoTeredo           = @(,@('HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters','DisabledComponents'))
    DarkMode           = @(@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize','AppsUseLightTheme'),@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize','SystemUsesLightTheme'))
    TaskbarLeft        = @(,@('ADV','TaskbarAl'))
    CleanTaskbar       = @(@('ADV','ShowTaskViewButton'),@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Search','SearchboxTaskbarMode'))
    StartNoRecommended = @(@('ADV','Start_IrisRecommendations'),@('ADV','Start_AccountNotifications'))
    OpenToThisPC       = @(,@('ADV','LaunchTo'))
    CompactExplorer    = @(,@('ADV','UseCompactMode'))
    ShowSeconds        = @(,@('ADV','ShowSecondsInSystemClock'))
    ShowHiddenFiles    = @(,@('ADV','Hidden'))
    NoRecentItems      = @(@('ADV','Start_TrackDocs'),@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer','ShowRecent'),@('HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer','ShowFrequent'))
    LongPaths          = @(,@('HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem','LongPathsEnabled'))
    NoStoreAutoUpdates = @(,@('HKLM:\SOFTWARE\Policies\Microsoft\WindowsStore','AutoDownload'))
    NoDriverUpdates    = @(@('HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate','ExcludeWUDriversInQualityUpdate'),@('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\DriverSearching','SearchOrderConfig'))
    NoPushNotifications = @(@('HKCU:\Software\Microsoft\Windows\CurrentVersion\PushNotifications','ToastEnabled'),@('HKCU:\Software\Policies\Microsoft\Windows\Explorer','DisableNotificationCenter'))
    NoAutoEncrypt      = @(,@('HKLM:\SYSTEM\CurrentControlSet\Control\BitLocker','PreventDeviceEncryption'))
    DebloatChrome      = @(@('HKLM:\SOFTWARE\Policies\Google\Chrome','BackgroundModeEnabled'),@('HKLM:\SOFTWARE\Policies\Google\Chrome','MetricsReportingEnabled'))
    PinWindowsVersion  = @(@('HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate','TargetReleaseVersion'),@('HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate','ProductVersion'),@('HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate','TargetReleaseVersionInfo'))
}
$script:SvcDefaults = @{
    NvLean             = @(@('NvContainerLocalSystem',2),@('NvContainerNetworkService',3),@('FvSvc',2))
    NoPrinting         = @(@('Spooler',2),@('PrintNotify',3),@('PrintWorkflowUserSvc',3),@('StiSvc',3),@('WiaRpc',3))
    NoBluetooth        = @(@('bthserv',3),@('BTAGService',3),@('BthAvctpSvc',3),@('BluetoothUserService',3))
    NoWifi             = @(@('WlanSvc',2),@('WwanSvc',3))
    NoTouchKeyboard    = @(,@('TabletInputService',3))
    NoSyncServices     = @(@('OneSyncSvc',2),@('PimIndexMaintenanceSvc',3),@('UnistoreSvc',3),@('UserDataSvc',3))
    NoNetDiscovery     = @(@('FDResPub',3),@('fdPHost',3),@('SSDPSRV',3),@('upnphost',3))
    NoConnectedDevices = @(@('CDPSvc',2),@('CDPUserSvc',2),@('NcbService',3),@('DevicesFlowUserSvc',3))
    NoIndexing         = @(,@('WSearch',2))
    NoSysMain          = @(,@('SysMain',2))
}
function Reset-Svc([string]$Name,[int]$DefaultStart) {
    $key = "HKLM:\SYSTEM\CurrentControlSet\Services\$Name"
    if (-not (Test-Path $key)) { return }
    $cur = $null; try { $cur = (Get-ItemProperty -Path $key -Name Start -ErrorAction Stop).Start } catch {}
    if ($cur -ne 4) { return }
    if ($DryRun) { Write-Line "SVC  would re-enable $Name (Start=$DefaultStart)" 'DRY'; return }
    try {
        Set-ItemProperty -Path $key -Name Start -Value $DefaultStart -ErrorAction Stop
        Save-Undo @{ kind='svc'; name=$Name; oldStart=4 }
        Write-Line "SVC  re-enabled $Name (Windows default start type; running again after a restart)" 'OK'
    } catch { Write-Line "SVC  could not re-enable $Name ($($_.Exception.Message))" 'WARN' }
}
# Switching off a bundle: ask a silent preview what it writes, then put each of those back to what was there before this
# app first changed it (the undo journals know), or to what Windows ships. What another option that stays on also
# sets is left alone.
$script:OneWay = 'KeepApps','KeepOneDrive','KeepFeatures','ReclaimDisk','RemoveEdge','X3dSteering'
$script:StockStart = @{
    DiagTrack = 2; dmwappushservice = 3; 'diagnosticshub.standardcollector.service' = 3; diagsvc = 3; WerSvc = 3; wercplsupport = 3; TroubleshootingSvc = 3; PcaSvc = 3; wisvc = 3; RetailDemo = 3
    MapsBroker = 2; Fax = 3; TrkWks = 2; PhoneSvc = 3; SmsRouter = 3; MessagingService = 3; WalletService = 3; SEMgrSvc = 3; WpcMonSvc = 3; SharedRealitySvc = 3; perceptionsimulation = 3; spectrum = 3; VacSvc = 3
    AssignedAccessManagerSvc = 3; NaturalAuthentication = 3; WSAIFabricSvc = 3; DPS = 2; WdiServiceHost = 3; WdiSystemHost = 3; ShellHWDetection = 2; LanmanServer = 2; icssvc = 3; lfsvc = 3; BcastDVRUserService = 3
}
$script:Bundles = 'GamingTweaks','NicTweaks','InputTweaks','UsbLpm','WifiMaxPerf','NoGameBar','DebloatBrave','LeanServices','Aggressive','GroupServices','NoBackgroundApps','NoWakeTimers','NoDiskSleep','AllDevicePower','SnappyUI','HideHomeGallery','NoVendorBloat','RemoveDefender','KeepTelemetry','KeepAI','KeepEdge','KeepServices'
$script:TouchAll = $null
# One silent preview covers what is being switched off and what stays on; each line says which option it belongs to.
function Get-Touches([string]$Id, [string[]]$All) {
    if ($null -eq $script:TouchAll) {
        $script:TouchAll = @{}
        $ids = @(@($All) + @($StillOn -split '[,;\s]+') | Where-Object { $script:Bundles -contains $_ } | Select-Object -Unique)
        $a = @{ DryRun = $true; TouchList = $true; NoRestorePoint = $true; LogDir = $LogDir }
        foreach ($k in 'KeepApps','KeepTelemetry','KeepAI','KeepServices','KeepFeatures','KeepOneDrive','KeepEdge','KeepPowerPlan','KeepMouseAccel') { if ($ids -notcontains $k) { $a[$k] = $true } }
        foreach ($k in 'NicTweaks','NoSysMain','NoMemoryCompression','NoIndexing','NoBackgroundApps','GroupServices','Aggressive') { if ($ids -notcontains $k) { $a[$k] = $false } }
        foreach ($k in $ids) { if ($k -notlike 'Keep*') { $a[$k] = $true } }
        if ($ids -contains 'RemoveDefender') { $a['IAcceptDefenderRisk'] = $true }
        if ($ids.Count -gt 0) {
            foreach ($t in @(& $PSCommandPath @a | Where-Object { "$_" -like '@@TOUCH@@*' })) {
                $for, $what = "$t".Substring(9) -split '>', 2
                if (-not $script:TouchAll.ContainsKey($for)) { $script:TouchAll[$for] = New-Object System.Collections.Generic.List[string] }
                $script:TouchAll[$for].Add($what)
            }
        }
    }
    if ($script:TouchAll.ContainsKey($Id)) { return @($script:TouchAll[$Id]) }
    return @()
}
$script:FirstOld = $null
# What a value was before this app first changed it, from the oldest journal that has it.
function Get-FirstOld([string]$Key) {
    if ($null -eq $script:FirstOld) {
        $script:FirstOld = @{}; $script:Olds = @{}
        foreach ($f in @(Get-ChildItem -Path $LogDir -Filter 'undo-*.json' -ErrorAction SilentlyContinue | Sort-Object Name)) {
            if (-not (Test-TrustedFile $f.FullName)) { continue }
            try { $parsed = Get-Content $f.FullName -Raw -ErrorAction Stop | ConvertFrom-Json } catch { continue }
            foreach ($e in $parsed) {
                $k = switch ("$($e.kind)") { 'reg' { "reg|$($e.path)|$($e.name)" } 'svc' { "svc|$($e.name)" } 'pwrval' { "pwr|$($e.sub)|$($e.setting)|$($e.mode)" } 'fsutil' { "fs|$($e.setting)" } 'nic' { "nic|$($e.adapter)|$($e.keyword)" } 'devpower' { "dev|$($e.instance)" } default { '' } }
                if ($k -and -not $script:FirstOld.ContainsKey($k.ToLowerInvariant())) { $script:FirstOld[$k.ToLowerInvariant()] = $e }
                if ("$($e.kind)" -in 'reg','power','dns') { $k = "$($e.kind)|$($e.path)|$($e.name)".ToLowerInvariant(); if (-not $script:Olds.ContainsKey($k)) { $script:Olds[$k] = @() }; $script:Olds[$k] = @($e) + $script:Olds[$k] }
            }
        }
    }
    return $script:FirstOld[$Key.ToLowerInvariant()]
}
# Every earlier state the journals know, newest first.
function Get-Olds([string]$Kind, [string]$Path = '', [string]$Name = '') {
    [void](Get-FirstOld '-')
    $k = "$Kind|$Path|$Name".ToLowerInvariant()
    if ($script:Olds.ContainsKey($k)) { return @($script:Olds[$k]) }
    return @()
}
# One value back to what it was before it became what it is now, or to Windows' own.
function Restore-RegValue([string]$Path, [string]$Name, [switch]$Ours) {
    $now = Read-RegValue $Path $Name; $olds = @(Get-Olds 'reg' $Path $Name)
    # the rest of this option was changed by the app and this value was not: it was like that already
    if ($Ours -and $olds.Count -eq 0) { return }
    $was = @($olds | Where-Object { -not $_.hadValue -or -not ((Test-SameValue $now $_.oldValue "$($_.type)") -or "$($_.oldValue)" -ceq "$now") }) | Select-Object -First 1
    if ($was -and $was.hadValue) { Set-Reg -Path $Path -Name $Name -Value (ConvertFrom-Journal $was.oldValue "$($was.type)") -Type "$($was.type)" }
    elseif ($was) { Remove-RegValue $Path $Name }
    else { Reset-RegValue $Path $Name }
}
# GamingTweaks shares one text value with other options, a part of it each.
function Get-TouchKey([string]$Touch) {
    $p = $Touch -split '\|', 5
    if ($p[0] -ne 'reg') { return $Touch }
    if ($p[2] -eq 'DirectXUserGlobalSettings') { return 'dx|SwapEffectUpgradeEnable' }
    return "reg|$($p[1])|$($p[2])"
}
$script:Held = $null
# What the options that stay on also set: item -> option, value, type.
function Get-Held {
    if ($null -ne $script:Held) { return $script:Held }
    $script:Held = @{}
    $on = @($StillOn -split '[,;\s]+' | Where-Object { $_ })
    foreach ($id in $on) {
        if ($id -like 'Reg_*' -and $script:RegTable.Contains($id.Substring(4))) { foreach ($e in (Get-RegEntries $id.Substring(4))) { $k = if ($e[3] -eq 'DX') { "dx|$($e[1])" } else { "reg|$($e[0])|$($e[1])" }; $script:Held[$k.ToLowerInvariant()] = @($id, $e[2], $e[3]) } }
        elseif ($id -eq 'WindowedVRR') { $script:Held['dx|vrroptimizeenable'] = @($id, '1', 'DX') }
        elseif ($script:SvcDefaults.ContainsKey($id)) { foreach ($sv in $script:SvcDefaults[$id]) { $script:Held["svc|$($sv[0])".ToLowerInvariant()] = @($id, 4, '') } }
        elseif ($id -eq 'SvcTrim') { foreach ($n in @(Get-RegValueNames $script:SvcTrimMark)) { $script:Held["svc|$n".ToLowerInvariant()] = @($id, 4, '') } }
        elseif ($id -eq 'KeepMouseAccel') { foreach ($n in 'MouseSpeed','MouseThreshold1','MouseThreshold2') { $script:Held["reg|hkcu:\control panel\mouse|$n".ToLowerInvariant()] = @($id, '0', 'String') } }
    }
    foreach ($id in @($on | Where-Object { $script:Bundles -contains $_ })) {
        foreach ($t in (Get-Touches $id)) { $p = $t -split '\|', 5; $k = Get-TouchKey $t; if (-not $script:Held.ContainsKey($k.ToLowerInvariant())) { $script:Held[$k.ToLowerInvariant()] = @($id, $p[4], $p[3]) } }
    }
    return $script:Held
}
function Undo-Bundles([string[]]$Ids) {
    foreach ($id in $Ids) {
        if ($script:Bundles -notcontains $id) { Write-Line "unknown option '$id'" 'WARN'; continue }
        $touch = @(Get-Touches $id); $n = 0; $shared = @{}
        $held = Get-Held
        # changed by this app at some point? Then a value with no record was already like that before, and stays.
        $known = @($touch | Where-Object { Get-FirstOld (Get-TouchKey $_) }).Count -gt 0
        foreach ($t in $touch) {
            $p = $t -split '\|', 5
            $key = Get-TouchKey $t
            $h = $held[$key.ToLowerInvariant()]
            if ($h) { $shared["$($h[0])"] = $true; if ($p[0] -eq 'reg' -and $key -notlike 'dx|*' -and "$($h[1])" -ne "$($p[4])") { Set-Reg -Path $p[1] -Name $p[2] -Value $h[1] -Type $h[2] }; continue }
            $was = Get-FirstOld $key
            switch ($p[0]) {
                'reg' {
                    if ($key -like 'dx|*') { Remove-DxSetting 'SwapEffectUpgradeEnable'; $n++; break }
                    if (-not $was -and $known) { break }
                    if ($was -and $was.hadValue) { Set-Reg -Path $p[1] -Name $p[2] -Value $was.oldValue -Type "$($was.type)" }
                    else { if ($was) { Remove-RegValue $p[1] $p[2] } else { Reset-RegValue $p[1] $p[2] }; if ($p[1] -match '\\CLSID\\') { Remove-EmptyKey $p[1]; if ($p[1] -like '*\InprocServer32') { Remove-EmptyKey ($p[1] -replace '\\InprocServer32$', '') } } }
                    $n++
                }
                'svc' {
                    $start = 0; if ($was -and "$($was.oldStart)" -in '2','3') { $start = [int]$was.oldStart } elseif ($script:StockStart.ContainsKey($p[1])) { $start = $script:StockStart[$p[1]] }
                    if ($start) { Reset-Svc $p[1] $start; $n++ }
                }
                'task' {
                    $tk = Get-ScheduledTask -TaskPath $p[1] -TaskName $p[2] -ErrorAction SilentlyContinue
                    if (-not $tk -or "$($tk.State)" -ne 'Disabled') { break }
                    if ($DryRun) { Write-Line "TASK would re-enable $($p[2])" 'DRY'; break }
                    try { Enable-ScheduledTask -TaskPath $p[1] -TaskName $p[2] -ErrorAction Stop | Out-Null; Save-Undo @{ kind='task-disable'; path=$p[1]; name=$p[2] }; Write-Line "TASK re-enabled $($p[2])" 'OK'; $n++ } catch { Write-Line "TASK could not re-enable $($p[2])" 'WARN' }
                }
                'pwr' {
                    $v = if ($was) { $was.oldValue } else { Read-RegValue "HKLM:\SYSTEM\CurrentControlSet\Control\Power\PowerSettings\$($p[1])\$($p[2])\DefaultPowerSchemeValues\381b4222-f694-41f0-9685-ff5bb260df2e" "$($p[3])SettingIndex" }
                    if ($null -eq $v) { break }
                    if ($DryRun) { Write-Line "POWER would set $($p[2]) back to $v" 'DRY'; break }
                    [void](Set-PowerValue $p[1] $p[2] ([int]$v) $p[3]); & powercfg.exe /setactive SCHEME_CURRENT; Write-Line "POWER $($p[2]) back to $v" 'OK'; $n++
                }
                'fs' {
                    $v = if ($was) { $was.oldValue } else { 2 }
                    if ($DryRun) { Write-Line "FS   would set $($p[1]) back to $v" 'DRY'; break }
                    if ($p[1] -eq 'disablelastaccess') { & fsutil.exe behavior set disablelastaccess $v | Out-Null } else { & fsutil.exe 8dot3name set $v | Out-Null }
                    Save-Undo @{ kind='fsutil'; setting=$p[1]; oldValue=1 }; Write-Line "FS   $($p[1]) back to $v" 'OK'; $n++
                }
                'dev' {
                    [void](Get-FirstOld '-')
                    $want = @($script:FirstOld.Keys | Where-Object { $_ -like 'dev|*' -and (($_ -match '^dev\|(usb|hid)\\') -eq ($p[1] -eq 'usbhid')) } | ForEach-Object { "$($script:FirstOld[$_].instance)" })
                    if ($want.Count -eq 0) { break }
                    if ($DryRun) { Write-Line "DEV  would let Windows power off $($want.Count) devices again" 'DRY'; break }
                    try {
                        foreach ($d in @(Get-CimInstance -Namespace root\wmi -ClassName MSPower_DeviceEnable -ErrorAction Stop | Where-Object { $want -contains $_.InstanceName -and -not $_.Enable })) {
                            try { $d | Set-CimInstance -Property @{ Enable = $true } -ErrorAction Stop; Save-Undo @{ kind='devpower'; instance=$d.InstanceName; oldValue=$false }; $n++ } catch { Write-Line "DEV  could not change $($d.InstanceName)" 'WARN' }
                        }
                        Write-Line "DEV  Windows may power those devices off again" 'OK'
                    } catch { Write-Line "DEV  could not read device power settings" 'WARN' }
                }
                'nic' {
                    [void](Get-FirstOld '-')
                    foreach ($e in @($script:FirstOld.Keys | Where-Object { $_ -like 'nic|*' } | ForEach-Object { $script:FirstOld[$_] })) {
                        if ($DryRun) { Write-Line "NIC  would set $($e.adapter) $($e.keyword) back to $($e.oldValue)" 'DRY'; continue }
                        try {
                            $now = "$(@((Get-NetAdapterAdvancedProperty -Name $e.adapter -RegistryKeyword $e.keyword -ErrorAction Stop).RegistryValue)[0])"
                            if ($now -eq "$($e.oldValue)") { continue }
                            Set-NetAdapterAdvancedProperty -Name $e.adapter -RegistryKeyword $e.keyword -RegistryValue "$($e.oldValue)" -ErrorAction Stop
                            Save-Undo @{ kind='nic'; adapter=$e.adapter; keyword=$e.keyword; oldValue=$now }; Write-Line "NIC  $($e.adapter) $($e.keyword) back to $($e.oldValue)" 'OK'; $n++
                        } catch { Write-Line "NIC  could not change $($e.adapter) $($e.keyword)" 'WARN' }
                    }
                }
                'app' { if ($p[1] -eq 'Microsoft.XboxGamingOverlay') { Add-PartApp $p[1]; $n++ } }
            }
        }
        if ($id -eq 'LeanServices' -and -not $DryRun) { foreach ($log in 'Microsoft-Windows-SleepStudy/Diagnostic','Microsoft-Windows-Kernel-Processor-Power/Diagnostic','Microsoft-Windows-UserModePowerService/Diagnostic') { & wevtutil.exe set-log $log /e:true 2>$null | Out-Null } }
        if ($shared.Count -gt 0) { Write-Output "@@HELD@@$id|$($shared.Keys -join ',')"; Write-Line "$id shares settings with $($shared.Keys -join ', '), which stays on, so those were left" 'INFO' }
        Write-Line "$id switched off" 'OK'
    }
}
function Switch-Off([string[]]$Ids) {
    $bundles = @()
    [void](Get-Touches '' $Ids)
    $advPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'
    foreach ($id in $Ids) {
        if ($id -like 'Reg_*') {
            $rid = $id.Substring(4)
            if ($script:RegTable.Contains($rid)) {
                $held = Get-Held; $shared = @{}
                $ours = $false; foreach ($e in (Get-RegEntries $rid)) { if (@(Get-Olds 'reg' $e[0] $e[1]).Count -gt 0) { $ours = $true } }
                foreach ($e in (Get-RegEntries $rid)) {
                    $h = $held[$(if ($e[3] -eq 'DX') { "dx|$($e[1])" } else { "reg|$($e[0])|$($e[1])" }).ToLowerInvariant()]
                    if ($h) { $shared["$($h[0])"] = $true; if ($e[3] -ne 'DX' -and "$($h[1])" -ne "$($e[2])") { Set-Reg -Path $e[0] -Name $e[1] -Value $h[1] -Type $h[2] }; continue }
                    if ($e[3] -ne 'DX') { Restore-RegValue $e[0] $e[1] -Ours:$ours } else { Remove-DxSetting $e[1] }
                }
                if ($shared.Count -eq 0 -and -not $DryRun -and (Test-RegTweak $rid)) { Write-Output "@@STOCK@@$id"; Write-Line "$id is how Windows comes, so there is nothing to go back to" 'INFO' }
                if ($shared.Count -gt 0) { Write-Output "@@HELD@@$id|$($shared.Keys -join ',')"; Write-Line "$id shares settings with $($shared.Keys -join ', '), which stays on, so those were left" 'INFO' }
            } else { Write-Line "unknown tweak $id" 'WARN' }
        }
        elseif ($id -like 'Part_*') {
            $pid2 = $id.Substring(5)
            if ($script:PartTable.Contains($pid2)) { Restore-Part $pid2 } else { Write-Line "unknown part $id" 'WARN' }
        }
        elseif ($id -like 'Swap_*') {
            $sid2 = $id.Substring(5)
            if ($script:SwapTable.Contains($sid2)) { Restore-Swap $sid2 } else { Write-Line "unknown swap $id" 'WARN' }
        }
        elseif ($script:RevertMap.Contains($id)) {
            foreach ($pair in $script:RevertMap[$id]) {
                $path = if ($pair[0] -eq 'ADV') { $advPath } else { $pair[0] }
                Restore-RegValue $path $pair[1]
            }
        }
        elseif ($id -eq 'MsiMode' -or $id -eq 'MsiNic') {
            $cls = if ($id -eq 'MsiMode') { 'Win32_VideoController' } else { 'Win32_NetworkAdapter' }
            try {
                $devs = @(Get-CimInstance $cls -ErrorAction Stop | Where-Object { $_.PNPDeviceID -like 'PCI\*' })
                foreach ($dv in $devs) { Remove-RegValue "HKLM:\SYSTEM\CurrentControlSet\Enum\$($dv.PNPDeviceID)\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties" 'MSISupported' }
            } catch { Write-Line "could not revert $id" 'WARN' }
        }
        elseif ($id -eq 'AmdUlps') {
            for ($i=0;$i -le 15;$i++){ $gk="HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\$('{0:D4}' -f $i)"; if ($null -ne (Read-DetValLive $gk 'EnableUlps')) { Set-Reg -Path $gk -Name 'EnableUlps' -Value 1 } }
        }
        elseif ($id -eq 'NoUpdaterTasks') {
            foreach ($tk in (Get-UpdaterTasks)) {
                if ("$($tk.State)" -ne 'Disabled') { continue }
                if ($DryRun) { Write-Line "TASK would re-enable $($tk.TaskName)" 'DRY'; continue }
                try { Enable-ScheduledTask -TaskPath $tk.TaskPath -TaskName $tk.TaskName -ErrorAction Stop | Out-Null; Save-Undo @{ kind='task-disable'; path=$tk.TaskPath; name=$tk.TaskName }; Write-Line "re-enabled $($tk.TaskName)" 'OK' } catch { Write-Line "could not re-enable $($tk.TaskName)" 'WARN' }
            }
        }
        elseif ($id -eq 'NvTelemetry') {
            try { foreach ($tk in @(Get-ScheduledTask -ErrorAction Stop | Where-Object { $_.TaskName -like 'NvTm*' })) { if (-not $DryRun) { Enable-ScheduledTask -TaskPath $tk.TaskPath -TaskName $tk.TaskName -ErrorAction SilentlyContinue | Out-Null; Save-Undo @{ kind='task-disable'; path=$tk.TaskPath; name=$tk.TaskName } }; Write-Line "re-enabled $($tk.TaskName)" 'OK' } } catch {}
        }
        elseif ($id -eq 'NoWindowsUpdate') {
            $wuPol = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate'
            foreach ($pair in @("$wuPol\AU", 'NoAutoUpdate'), @("$wuPol\AU", 'UseWUServer'), @($wuPol, 'WUServer'), @($wuPol, 'WUStatusServer'), @($wuPol, 'DoNotConnectToWindowsUpdateInternetLocations')) { Remove-RegValue $pair[0] $pair[1] }
            Reset-Svc 'wuauserv' 3; Reset-Svc 'UsoSvc' 2; Reset-Svc 'DoSvc' 2
        }
        elseif ($id -eq 'SvcTrim') {
            $trimmed = @(Get-RegValueNames $script:SvcTrimMark)
            if ($trimmed.Count -eq 0) { Write-Line "No service is off because of 'Unused services off'" 'INFO' }
            $allKeys = @(Get-RegSubKeyNames 'HKLM:\SYSTEM\CurrentControlSet\Services')
            foreach ($tn in $trimmed) {
                $was = 3; try { $was = [int](Get-ItemProperty -Path $script:SvcTrimMark -Name $tn -ErrorAction Stop).$tn } catch {}
                if ($was -lt 2 -or $was -gt 3) { $was = 3 }
                Reset-Svc $tn $was
                foreach ($inst in @($allKeys | Where-Object { $_ -match ('^' + [regex]::Escape($tn) + '_[0-9a-fA-F]{4,8}$') })) { Reset-Svc $inst $was }
                Remove-RegValue $script:SvcTrimMark $tn; Remove-RegValue $script:SvcMark $tn
            }
        }
        elseif ($script:SvcDefaults.ContainsKey($id)) {
            $held = Get-Held
            foreach ($sv in $script:SvcDefaults[$id]) {
                if ($held["svc|$($sv[0])".ToLowerInvariant()]) { continue }
                $was = Get-FirstOld "svc|$($sv[0])"
                Reset-Svc $sv[0] $(if ($was -and "$($was.oldStart)" -in '2','3') { [int]$was.oldStart } else { $sv[1] })
            }
        }
        elseif ($id -eq 'NoHibernate') {
            if ($DryRun) { Write-Line "would run: powercfg /hibernate on" 'DRY' }
            else { & powercfg.exe /hibernate on; Write-Line "POWER hibernation back on (Windows recreates hiberfil.sys)" 'OK' }
        }
        elseif ($id -eq 'WindowedVRR') { Remove-DxSetting 'VRROptimizeEnable' }
        elseif ($id -eq 'XboxAchievements') {
            Remove-RegValue 'HKLM:\SOFTWARE\EventHorizon' 'KeepAchievements'
            $still = @($StillOn -split '[,;\s]+'); $dcKey = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection'
            if ($still -contains 'KeepTelemetry') { Set-Reg -Path $dcKey -Name 'AllowTelemetry' -Value 0 } else { Reset-RegValue $dcKey 'AllowTelemetry' }
            if ($still -contains 'KeepTelemetry' -or $still -contains 'KeepServices') { foreach ($sv in 'DiagTrack','dmwappushservice') { Disable-Svc $sv } }
        }
        elseif ($id -eq 'KeepMouseAccel') { foreach ($n in 'MouseSpeed','MouseThreshold1','MouseThreshold2') { Restore-RegValue 'HKCU:\Control Panel\Mouse' $n } }
        elseif ($id -eq 'KeepPowerPlan') {
            $bal = '381b4222-f694-41f0-9685-ff5bb260df2e'; $curPlan = Get-ActivePowerScheme; $to = 'the Balanced plan'
            $have = ''; try { $have = (& powercfg.exe /list 2>$null) -join ' ' } catch {}
            $own = @(Get-Olds 'power' | ForEach-Object { "$($_.scheme)" } | Where-Object { $_ -match "^$($script:GuidRx)$" -and $_ -ne $curPlan -and $have -match $_ }) | Select-Object -First 1
            if ($own -and $own -ne $bal) { $bal = $own; $to = 'the plan you had before' }
            if ($curPlan -eq $bal) { Write-Line "POWER already on $to" 'OK' }
            elseif ($DryRun) { Write-Line "POWER would switch back to $to" 'DRY' }
            else {
                & powercfg.exe /setactive $bal
                if ($LASTEXITCODE -eq 0) { Save-Undo @{ kind='power'; scheme=$curPlan }; Write-Line "POWER back on $to (was $curPlan)" 'OK' }
                else { Write-Line "POWER could not activate $to" 'WARN' }
            }
        }
        elseif ($id -eq 'NvPstate') { foreach ($k in (Get-NvidiaClassKeys)) { Remove-RegValue $k 'DisableDynamicPstate' } }
        elseif ($id -eq 'NoNagle')  { foreach ($k in (Get-TcpInterfaceKeys)) { Remove-RegValue $k 'TcpAckFrequency'; Remove-RegValue $k 'TCPNoDelay' } }
        elseif ($id -like 'Dns*') {
            try {
                foreach ($a in @(Get-NetAdapter -Physical -ErrorAction Stop | Where-Object { $_.Status -eq 'Up' })) {
                    if ($DryRun) { Write-Line "DNS  would reset $($a.Name) to automatic" 'DRY'; continue }
                    $oldStatic=''; try { $oldStatic = "$((Get-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\$($a.InterfaceGuid)" -Name NameServer -ErrorAction Stop).NameServer)" } catch {}
                    # servers of your own from before, not one of the four offered here
                    $own = @(Get-Olds 'dns' | Where-Object { "$($_.ifIndex)" -eq "$($a.ifIndex)" -and "$($_.oldStatic)" -notmatch '(^|[ ,])(1\.1\.1\.1|8\.8\.8\.8|9\.9\.9\.9|94\.140\.14\.14)([ ,]|$)' }) | Select-Object -First 1
                    $mine = @("$($own.oldStatic)" -split '[,\s]+' | Where-Object { $_ })
                    if ($mine.Count -gt 0) { Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ServerAddresses $mine -ErrorAction SilentlyContinue } else { Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ResetServerAddresses -ErrorAction SilentlyContinue }
                    Save-Undo @{ kind='dns'; adapter=$a.Name; ifIndex=$a.ifIndex; oldStatic=$oldStatic }
                    Write-Line "DNS  $($a.Name) $(if ($mine.Count -gt 0) { "back to $($mine -join ', ')" } else { 'reset to automatic' })" 'OK'
                }
            } catch {}
        }
        elseif ($id -eq 'NoMemoryCompression') {
            if ($DryRun) { Write-Line "MEM  would switch memory compression back on" 'DRY'; continue }
            foreach ($mf in 'MemoryCompression','PageCombining') {
                $mp = @{ $mf = $true }
                try { Enable-MMAgent @mp -ErrorAction Stop; Write-Line "MEM  $mf back on (after a restart)" 'OK' }
                catch { Write-Line "MEM  $mf could not be switched on: it needs the SysMain service. Switch 'SysMain off' off first, restart, and try again." 'WARN'; break }
            }
        }
        elseif ($id -in $script:OneWay -or $id -like 'Install*') { Write-Line "'$id' can't be switched off from here: what it removed has to be installed again." 'WARN' }
        else { $bundles += $id }
    }
    if ($bundles.Count -gt 0) { Undo-Bundles $bundles }
}
if ($RevertTweaks) {
    $ids = @($RevertTweaks -split '[,;\s]+' | Where-Object { $_ })
    Write-Line ("Switching off: " + ($ids -join ', ')) 'STEP'
    Switch-Off $ids
    Write-UndoJournal
    Write-Line "Done. Restart if you switched off graphics or start-up options." 'OK'
    exit 0
}
if ($Cleanup) {
    Write-Line "Cleanup: temp files, caches and DNS (read-nothing, deletes temp only)" 'STEP'
    $freed = 0L
    $targets = @("$env:TEMP", "$env:SystemRoot\Temp", "$env:SystemRoot\Prefetch", "$env:LOCALAPPDATA\Microsoft\Windows\Explorer")
    foreach ($dir in $targets) {
        if (-not (Test-Path $dir)) { continue }
        try {
            $before = (Get-ChildItem -Path $dir -Recurse -Force -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum).Sum
            if ($DryRun) { Write-Line "CLEAN would clear $dir (~$([math]::Round(($before/1MB),1)) MB)" 'DRY'; continue }
            Get-ChildItem -Path $dir -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
            $after = (Get-ChildItem -Path $dir -Recurse -Force -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum).Sum
            $freed += [math]::Max(0, ($before - $after))
            Write-Line "CLEAN cleared $dir" 'OK'
        } catch { Write-Line "CLEAN skipped $dir (in use)" 'INFO' }
    }
    $wu = "$env:SystemRoot\SoftwareDistribution\Download"
    if ((Test-Path $wu) -and -not $DryRun) {
        try { Get-ChildItem -Path $wu -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue; Write-Line "CLEAN cleared Windows Update cache" 'OK' } catch {}
    }
    if (-not $DryRun) {
        try { & ipconfig.exe /flushdns | Out-Null; Write-Line "CLEAN flushed DNS resolver cache" 'OK' } catch {}
        try { Clear-RecycleBin -Force -ErrorAction SilentlyContinue; Write-Line "CLEAN emptied Recycle Bin" 'OK' } catch {}
    }
    Write-Line ("Cleanup done. Freed about {0:N0} MB. Nothing else changed." -f ($freed/1MB)) 'OK'
    exit 0
}

# Cleanup
function Join-Parts { param([string]$Base, [string[]]$Parts)
    if ([string]::IsNullOrWhiteSpace($Base)) { return $null }
    $p = $Base; foreach ($x in $Parts) { $p = Join-Path $p $x }; return $p
}
function Get-TreeSize([string]$Path) {
    $total = 0L; $count = 0
    if (-not $Path -or -not [IO.Directory]::Exists($Path)) { return ,@($total, $count) }
    $stack = New-Object System.Collections.Stack; $stack.Push($Path)
    while ($stack.Count -gt 0) {
        $d = $stack.Pop()
        try { foreach ($f in [IO.Directory]::GetFiles($d)) { try { $total += (New-Object IO.FileInfo($f)).Length; $count++ } catch {} } } catch {}
        try { foreach ($s in [IO.Directory]::GetDirectories($d)) { try { if (-not ([IO.File]::GetAttributes($s) -band [IO.FileAttributes]::ReparsePoint)) { $stack.Push($s) } } catch {} } } catch {}
    }
    return ,@($total, $count)
}
function Test-TreeHasFile([string]$Path) {
    $stack = New-Object System.Collections.Stack; $stack.Push($Path)
    while ($stack.Count -gt 0) {
        $d = $stack.Pop()
        try {
            if ([IO.Directory]::GetFiles($d).Length -gt 0) { return $true }
            foreach ($s in [IO.Directory]::GetDirectories($d)) {
                if ([IO.File]::GetAttributes($s) -band [IO.FileAttributes]::ReparsePoint) { return $true }   # a link: treat as "in use", never touch
                $stack.Push($s)
            }
        } catch { return $true }                                                                        # can't read it: leave it alone
    }
    return $false
}
# Refuses anything that is not clearly a leftover location: drive roots and the big system / profile folders.
function Test-CleanTarget([string]$Path) {
    if ([string]::IsNullOrWhiteSpace($Path)) { return $false }
    $full = $null; try { $full = [IO.Path]::GetFullPath($Path).TrimEnd('\', '/') } catch { return $false }
    if ($full.Length -lt 4) { return $false }
    $root = "$([IO.Path]::GetPathRoot($full))".TrimEnd('\', '/')
    if ($full -ieq $root) { return $false }
    $never = @($env:SystemRoot, $env:ProgramFiles, ${env:ProgramFiles(x86)}, $env:ProgramData, $env:USERPROFILE, $env:APPDATA, $env:LOCALAPPDATA, $env:PUBLIC,
               (Join-Parts $env:SystemRoot @('System32')), (Join-Parts $env:SystemRoot @('SysWOW64')), (Join-Parts $env:SystemRoot @('WinSxS')),
               (Join-Parts $env:USERPROFILE @('Documents')), (Join-Parts $env:USERPROFILE @('Desktop')), (Join-Parts $env:USERPROFILE @('Downloads')))
    foreach ($p in $never) {
        if (-not $p) { continue }
        try { if ($full -ieq [IO.Path]::GetFullPath($p).TrimEnd('\', '/')) { return $false } } catch {}
    }
    return $true
}
# Deletes what is inside $Dir (never through a link). Adds freed bytes / locked count to the refs.
function Remove-TreeInner([string]$Dir, [datetime]$Cut, [ref]$Freed, [ref]$Left) {
    try {
        foreach ($f in [IO.Directory]::GetFiles($Dir)) {
            try {
                $fi = New-Object IO.FileInfo($f)
                if ($fi.LastWriteTime -gt $Cut) { $Left.Value++; continue }
                $len = $fi.Length
                if ($fi.IsReadOnly) { $fi.IsReadOnly = $false }
                [IO.File]::Delete($f); $Freed.Value += $len
            } catch { $Left.Value++ }
        }
    } catch {}
    try {
        foreach ($s in [IO.Directory]::GetDirectories($Dir)) {
            try {
                if ([IO.File]::GetAttributes($s) -band [IO.FileAttributes]::ReparsePoint) { [IO.Directory]::Delete($s, $false); continue }
                Remove-TreeInner $s $Cut $Freed $Left
                if ([IO.Directory]::GetFileSystemEntries($s).Length -eq 0) { [IO.Directory]::Delete($s, $false) }
            } catch { $Left.Value++ }
        }
    } catch {}
}
function Get-CleanItems {
    $sd = "$env:SystemDrive"; if ($sd -match '^[A-Za-z]:$') { $sd += '\' }
    $win = "$env:SystemRoot"; $lad = "$env:LOCALAPPDATA"; $rad = "$env:APPDATA"; $pd = "$env:ProgramData"
    $items = [ordered]@{}
    $items.temp     = @{ Age = 60; Paths = @("c:$env:TEMP") }
    $items.wintemp  = @{ Age = 60; Paths = @("c:$(Join-Parts $win @('Temp'))") }
    $items.wucache  = @{ Paths = @("c:$(Join-Parts $win @('SoftwareDistribution','Download'))") }
    $items.docache  = @{ Paths = @("c:$(Join-Parts $win @('ServiceProfiles','NetworkService','AppData','Local','Microsoft','Windows','DeliveryOptimization','Cache'))") }
    $items.wer      = @{ Paths = @("c:$(Join-Parts $pd @('Microsoft','Windows','WER','ReportQueue'))", "c:$(Join-Parts $pd @('Microsoft','Windows','WER','ReportArchive'))", "c:$(Join-Parts $pd @('Microsoft','Windows','WER','Temp'))",
                                   "c:$(Join-Parts $lad @('Microsoft','Windows','WER','ReportQueue'))", "c:$(Join-Parts $lad @('Microsoft','Windows','WER','ReportArchive'))", "c:$(Join-Parts $lad @('CrashDumps'))") }
    $items.dumps    = @{ Paths = @("c:$(Join-Parts $win @('Minidump'))", "c:$(Join-Parts $win @('LiveKernelReports'))", "f:$(Join-Parts $win @('MEMORY.DMP'))") }
    $items.logs     = @{ Paths = @("c:$(Join-Parts $win @('Logs','CBS'))", "c:$(Join-Parts $win @('Logs','DISM'))", "c:$(Join-Parts $win @('Logs','WindowsUpdate'))") }
    $items.gpuinst  = @{ Paths = @("w:$(Join-Parts $sd @('AMD'))", "w:$(Join-Parts $sd @('NVIDIA'))", "c:$(Join-Parts $pd @('NVIDIA Corporation','Downloader'))") }
    $items.thumbs   = @{ Paths = @("g:$(Join-Parts $lad @('Microsoft','Windows','Explorer'))|thumbcache_*.db", "g:$(Join-Parts $lad @('Microsoft','Windows','Explorer'))|iconcache_*.db") }
    $items.prefetch = @{ Paths = @("c:$(Join-Parts $win @('Prefetch'))") }
    $items.shaders  = @{ Paths = @("c:$(Join-Parts $lad @('D3DSCache'))", "c:$(Join-Parts $lad @('NVIDIA','DXCache'))", "c:$(Join-Parts $lad @('NVIDIA','GLCache'))", "c:$(Join-Parts $lad @('AMD','DxCache'))", "c:$(Join-Parts $lad @('AMD','DxcCache'))", "c:$(Join-Parts $lad @('AMD','VkCache'))") }
    $br = @()
    foreach ($b in @(@($lad,'Google','Chrome','User Data'), @($lad,'Microsoft','Edge','User Data'), @($lad,'BraveSoftware','Brave-Browser','User Data'), @($lad,'Vivaldi','User Data'))) {
        $base = Join-Parts $b[0] $b[1..($b.Count - 1)]
        if (-not $base -or -not [IO.Directory]::Exists($base)) { continue }
        foreach ($prof in @([IO.Directory]::GetDirectories($base) | Where-Object { (Split-Path $_ -Leaf) -match '^(Default|Profile \d+)$' })) {
            foreach ($c in 'Cache','Code Cache','GPUCache') { $br += "c:$(Join-Path $prof $c)" }
        }
    }
    $ogx = Join-Parts $lad @('Opera Software','Opera GX Stable'); if ($ogx) { foreach ($c in 'Cache','Code Cache','GPUCache') { $br += "c:$(Join-Path $ogx $c)" } }
    $ff = Join-Parts $lad @('Mozilla','Firefox','Profiles')
    if ($ff -and [IO.Directory]::Exists($ff)) { foreach ($prof in [IO.Directory]::GetDirectories($ff)) { $br += "c:$(Join-Path $prof 'cache2')" } }
    $items.browsers = @{ Paths = $br }
    $items.appcache = @{ Paths = @("c:$(Join-Parts $rad @('discord','Cache'))", "c:$(Join-Parts $rad @('discord','Code Cache'))", "c:$(Join-Parts $rad @('discord','GPUCache'))",
                                   "c:$(Join-Parts $lad @('Steam','htmlcache'))", "c:$(Join-Parts $lad @('Spotify','Data'))", "c:$(Join-Parts $lad @('EpicGamesLauncher','Saved','webcache'))") }
    $items.oldwin   = @{ Own = $true; Paths = @("w:$(Join-Parts $sd @('Windows.old'))", "w:$(Join-Parts $sd @('$Windows.~BT'))", "w:$(Join-Parts $sd @('$Windows.~WS'))", "w:$(Join-Parts $sd @('$GetCurrent'))", "w:$(Join-Parts $sd @('$SysReset'))", "w:$(Join-Parts $sd @('ESD'))") }
    $items.gpudrivers = @{ Special = 'gpudrivers' }
    $items.olddrivers = @{ Special = 'olddrivers' }
    $items.recycle  = @{ Special = 'recycle' }
    $items.emptydirs = @{ Special = 'emptydirs' }
    $items.rootjunk = @{ Special = 'rootjunk' }
    return $items
}
function Get-EmptyLeftoverDirs {
    $skip = '^(Microsoft.*|Windows.*|Packages|Temp|Common Files|Internet Explorer|ModifiableWindowsApps|Reference Assemblies|MSBuild|dotnet|Uninstall Information|Application Data|Desktop|Documents|Start Menu|Templates|Programs|History|Temporary Internet Files|VirtualStore|Publishers|ConnectedDevicesPlatform|D3DSCache|CrashDumps|Comms|PlaceholderTileLogoFolder|SquirrelTemp|ssh|regid\..*|USOShared|USOPrivate|SoftwareDistribution|Package Cache|NVIDIA.*|AMD|Intel|Riot.*|VALORANT|EventHorizon|EtherealTweaks|LocalLow|Local|Roaming)$'
    $out = @()
    foreach ($base in @($env:ProgramFiles, ${env:ProgramFiles(x86)}, $env:ProgramData, $env:APPDATA, $env:LOCALAPPDATA)) {
        if (-not $base -or -not [IO.Directory]::Exists($base)) { continue }
        try {
            foreach ($d in [IO.Directory]::GetDirectories($base)) {
                $leaf = Split-Path $d -Leaf
                if ($leaf -match $skip) { continue }
                try { if ([IO.File]::GetAttributes($d) -band ([IO.FileAttributes]::ReparsePoint -bor [IO.FileAttributes]::System)) { continue } } catch { continue }
                if (-not (Test-TreeHasFile $d)) { $out += $d }
            }
        } catch {}
    }
    return ,$out
}
function Get-RootJunk {
    $sd = "$env:SystemDrive"; if ($sd -match '^[A-Za-z]:$') { $sd += '\' }
    $out = @()
    if (-not $sd -or -not [IO.Directory]::Exists($sd)) { return ,$out }
    $keep = '^(pagefile\.sys|hiberfil\.sys|swapfile\.sys|DumpStack\.log(\.tmp)?|bootmgr|BOOTNXT|bootTel\.dat)$'
    try {
        foreach ($f in [IO.Directory]::GetFiles($sd)) {
            $leaf = Split-Path $f -Leaf
            if ($leaf -match $keep) { continue }
            if ($leaf -match '\.(tmp|log|old|bak|dmp|etl)$') { $out += $f }
        }
    } catch {}
    return ,$out
}
function Get-RecycleDirs {
    $out = @(); $sid = $null
    try { $sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value } catch {}
    if (-not $sid) { return ,$out }
    try { foreach ($dr in [IO.DriveInfo]::GetDrives()) { if ("$($dr.DriveType)" -eq 'Fixed' -and $dr.IsReady) { $p = Join-Parts $dr.RootDirectory.FullName @('$Recycle.Bin', $sid); if ([IO.Directory]::Exists($p)) { $out += $p } } } } catch {}
    return ,$out
}
# Graphics driver packages that stay in Windows' driver store after a newer one was installed. Only packages from the
# same maker as a driver in use now, in the display class, that no device uses. pnputil's labels are translated, so
# lines are read by position and shape, never by label.
function Get-DriverPackages {
    $text = @(& pnputil.exe /enum-drivers 2>$null)
    $blocks = @(); $cur = @()
    foreach ($line in $text) { if ("$line".Trim() -eq '') { if ($cur.Count -gt 0) { $blocks += ,$cur; $cur = @() } } else { $cur += "$line" } }
    if ($cur.Count -gt 0) { $blocks += ,$cur }
    $pk = @()
    foreach ($b in $blocks) {
        $vals = @($b | ForEach-Object { $i = $_.IndexOf(':'); if ($i -ge 0) { $_.Substring($i + 1).Trim() } else { '' } })
        $pubIdx = -1; for ($i = 0; $i -lt $vals.Count; $i++) { if ($vals[$i] -match '^oem\d+\.inf$') { $pubIdx = $i; break } }
        if ($pubIdx -lt 0 -or $vals.Count -lt $pubIdx + 3) { continue }
        $guid = @($vals | Where-Object { $_ -match '^\{[0-9a-fA-F\-]{36}\}$' } | Select-Object -First 1)
        $ver = ''; foreach ($v in $vals) { if ($v -match '(\d+\.\d+\.\d+\.\d+)\s*$') { $ver = $Matches[1] } }
        $pk += [pscustomobject]@{ Published = $vals[$pubIdx].ToLower(); Original = $vals[$pubIdx + 1]; Provider = $vals[$pubIdx + 2]; Guid = "$guid".ToLower(); Version = $ver }
    }
    return ,$pk
}
function Get-DriverPackageSize($p) {
    $folder = ''
    try { $active = "$((Get-ItemProperty -Path "HKLM:\SYSTEM\DriverDatabase\DriverInfFiles\$($p.Published)" -Name Active -ErrorAction Stop).Active)"; if ($active) { $folder = Join-Parts $env:SystemRoot @('System32', 'DriverStore', 'FileRepository', $active) } } catch {}
    if ($folder) { return [int64](Get-TreeSize $folder)[0] }
    return 0L
}
$script:DisplayClass = '{4d36e968-e325-11ce-bfc1-08002be10318}'
function Get-OldGpuDriverPackages {
    $out = @()
    try {
        $inUse = @(Get-CimInstance Win32_PnPSignedDriver -Filter "DeviceClass='DISPLAY'" -ErrorAction Stop | ForEach-Object { "$($_.InfName)".ToLower() } | Where-Object { $_ -match '^oem\d+\.inf$' })
        if ($inUse.Count -eq 0) { return ,$out }
        $pk = Get-DriverPackages
        $makers = @($pk | Where-Object { $_.Published -in $inUse } | ForEach-Object { $_.Provider } | Where-Object { $_ } | Sort-Object -Unique)
        if ($makers.Count -eq 0) { return ,$out }
        foreach ($p in $pk) {
            if ($p.Guid -ne $script:DisplayClass -or $p.Published -in $inUse -or $p.Provider -notin $makers) { continue }
            $out += [pscustomobject]@{ Published = $p.Published; Original = $p.Original; Provider = $p.Provider; Version = $p.Version; Bytes = (Get-DriverPackageSize $p) }
        }
    } catch {}
    return ,$out
}
function Get-OldOtherDriverPackages {
    $out = @()
    try {
        $inUse = @(Get-CimInstance Win32_PnPSignedDriver -ErrorAction Stop | ForEach-Object { "$($_.InfName)".ToLower() } | Where-Object { $_ -match '^oem\d+\.inf$' } | Sort-Object -Unique)
        if ($inUse.Count -eq 0) { return ,$out }
        $pk = Get-DriverPackages
        $live = @($pk | Where-Object { $_.Published -in $inUse -and $_.Version -and $_.Guid })
        foreach ($p in $pk) {
            if ($p.Published -in $inUse -or -not $p.Version -or -not $p.Guid -or $p.Guid -eq $script:DisplayClass) { continue }
            $newer = @($live | Where-Object { $_.Original -eq $p.Original -and $_.Provider -eq $p.Provider -and $_.Guid -eq $p.Guid -and [version]$_.Version -gt [version]$p.Version })
            if ($newer.Count -eq 0) { continue }
            $out += [pscustomobject]@{ Published = $p.Published; Original = $p.Original; Provider = $p.Provider; Version = $p.Version; Bytes = (Get-DriverPackageSize $p) }
        }
    } catch { $out = @() }
    return ,$out
}
function Measure-CleanItem([string]$Id, $Item) {
    $bytes = 0L; $count = 0; $detail = ''
    if ($Item.Special -in 'gpudrivers','olddrivers') {
        $old = if ($Item.Special -eq 'gpudrivers') { Get-OldGpuDriverPackages } else { Get-OldOtherDriverPackages }
        $old = @($old); $count = $old.Count
        foreach ($o in $old) { $bytes += $o.Bytes }
        $detail = (@($old | Select-Object -First 6 | ForEach-Object { if ($Item.Special -eq 'gpudrivers') { ("{0} {1}" -f $_.Provider, $_.Version).Trim() } else { ("{0} {1} {2}" -f $_.Provider, $_.Original, $_.Version).Trim() } }) -join ', '); if ($old.Count -gt 6) { $detail += ", +$($old.Count - 6) more" }
    } elseif ($Item.Special -eq 'recycle') {
        foreach ($d in (Get-RecycleDirs)) {
            $n = 0
            try { foreach ($u in @($d) + @([IO.Directory]::GetDirectories($d))) { if ([IO.Path]::GetFileName($u) -like '$R*') { continue }; try { $n += @([IO.Directory]::GetFileSystemEntries($u, '$I*')).Count } catch {} } } catch {}
            if ($n -gt 0) { $bytes += (Get-TreeSize $d)[0]; $count += $n }
        }
    } elseif ($Item.Special -eq 'emptydirs') {
        $dirs = Get-EmptyLeftoverDirs; $count = $dirs.Count
        $detail = (@($dirs | Select-Object -First 8 | ForEach-Object { Split-Path $_ -Leaf }) -join ', '); if ($dirs.Count -gt 8) { $detail += ", +$($dirs.Count - 8) more" }
    } elseif ($Item.Special -eq 'rootjunk') {
        $files = Get-RootJunk; $count = $files.Count
        foreach ($f in $files) { try { $bytes += (New-Object IO.FileInfo($f)).Length } catch {} }
        $detail = (@($files | Select-Object -First 8 | ForEach-Object { Split-Path $_ -Leaf }) -join ', '); if ($files.Count -gt 8) { $detail += ", +$($files.Count - 8) more" }
    } else {
        $found = @()
        foreach ($e in @($Item.Paths)) {
            if (-not $e -or $e.Length -lt 3) { continue }
            $kind = $e.Substring(0, 1); $path = $e.Substring(2)
            if ($kind -eq 'f') { if ($path -and [IO.File]::Exists($path)) { try { $bytes += (New-Object IO.FileInfo($path)).Length; $count++; $found += $path } catch {} } }
            elseif ($kind -eq 'g') {
                $dir, $pat = $path -split '\|', 2
                if ($dir -and [IO.Directory]::Exists($dir)) { try { foreach ($f in [IO.Directory]::GetFiles($dir, $pat)) { try { $bytes += (New-Object IO.FileInfo($f)).Length; $count++ } catch {} } } catch {} }
            }
            elseif ($path -and [IO.Directory]::Exists($path)) { $r = Get-TreeSize $path; $bytes += $r[0]; $count += $r[1]; if ($r[1] -gt 0 -or $kind -eq 'w') { $found += $path } }
        }
        $detail = (@($found | Select-Object -First 3) -join '; '); if ($found.Count -gt 3) { $detail += "; +$($found.Count - 3) more" }
    }
    return [pscustomobject]@{ Id = $Id; Bytes = $bytes; Count = $count; Detail = $detail }
}
function Invoke-CleanItem([string]$Id, $Item) {
    $freed = 0L; $left = 0
    $now = Get-Date
    if ($Item.Special -in 'gpudrivers','olddrivers') {
        $old = if ($Item.Special -eq 'gpudrivers') { Get-OldGpuDriverPackages } else { Get-OldOtherDriverPackages }
        foreach ($o in @($old)) {
            # no /force and no /uninstall: Windows itself refuses if any device still uses the package
            $null = & pnputil.exe /delete-driver $o.Published 2>&1
            if ($LASTEXITCODE -eq 0) { $freed += $o.Bytes; Write-Line "CLEAN removed driver package $($o.Published) ($($o.Provider) $($o.Version))" 'INFO' }
            else { $left++; Write-Line "CLEAN Windows kept driver package $($o.Published) ($($o.Provider) $($o.Version)): it is still in use" 'INFO' }
        }
    } elseif ($Item.Special -eq 'recycle') {
        $before = 0L; foreach ($d in (Get-RecycleDirs)) { $before += (Get-TreeSize $d)[0] }
        try { Clear-RecycleBin -Force -ErrorAction Stop } catch {}
        $after = 0L; foreach ($d in (Get-RecycleDirs)) { $after += (Get-TreeSize $d)[0] }
        $freed = [math]::Max(0, $before - $after)
    } elseif ($Item.Special -eq 'emptydirs') {
        foreach ($d in (Get-EmptyLeftoverDirs)) {
            if (-not (Test-CleanTarget $d)) { continue }
            try { Remove-TreeInner $d $now ([ref]$freed) ([ref]$left); if ([IO.Directory]::GetFileSystemEntries($d).Length -eq 0) { [IO.Directory]::Delete($d, $false); Write-Line "CLEAN removed empty folder $d" 'INFO' } } catch { $left++ }
        }
    } elseif ($Item.Special -eq 'rootjunk') {
        foreach ($f in (Get-RootJunk)) { try { $len = (New-Object IO.FileInfo($f)).Length; [IO.File]::Delete($f); $freed += $len; Write-Line "CLEAN deleted $f" 'INFO' } catch { $left++ } }
    } else {
        $cut = $now; if ($Item.Age) { $cut = $now.AddMinutes(-[int]$Item.Age) }
        foreach ($e in @($Item.Paths)) {
            if (-not $e -or $e.Length -lt 3) { continue }
            $kind = $e.Substring(0, 1); $path = $e.Substring(2)
            if ($kind -eq 'f') { if ($path -and [IO.File]::Exists($path)) { try { $len = (New-Object IO.FileInfo($path)).Length; [IO.File]::Delete($path); $freed += $len } catch { $left++ } }; continue }
            if ($kind -eq 'g') {
                $dir, $pat = $path -split '\|', 2
                if ($dir -and [IO.Directory]::Exists($dir)) { try { foreach ($f in [IO.Directory]::GetFiles($dir, $pat)) { try { $len = (New-Object IO.FileInfo($f)).Length; [IO.File]::Delete($f); $freed += $len } catch { $left++ } } } catch {} }
                continue
            }
            if (-not $path -or -not [IO.Directory]::Exists($path) -or -not (Test-CleanTarget $path)) { continue }
            if ($Item.Own) {
                # old Windows folders are owned by TrustedInstaller: hand them to Administrators first (SIDs, so it
                # works in every language)
                try { & icacls.exe $path /setowner '*S-1-5-32-544' /T /C /Q 2>$null | Out-Null; & icacls.exe $path /grant '*S-1-5-32-544:(OI)(CI)F' /T /C /Q 2>$null | Out-Null } catch {}
            }
            Remove-TreeInner $path $cut ([ref]$freed) ([ref]$left)
            if ($kind -eq 'w') { try { if ([IO.Directory]::GetFileSystemEntries($path).Length -eq 0) { [IO.Directory]::Delete($path, $false) } } catch { $left++ } }
        }
    }
    return [pscustomobject]@{ Freed = $freed; Left = $left }
}
if ($CleanScan) {
    Write-Line "Looking for leftovers (read-only)..." 'STEP'
    $items = Get-CleanItems; $total = 0L
    foreach ($id in $items.Keys) {
        $m = Measure-CleanItem $id $items[$id]; $total += $m.Bytes
        Write-Output ("@@CLEAN@@{0}|{1}|{2}|{3}" -f $m.Id, $m.Bytes, $m.Count, ($m.Detail -replace '\|', '/'))
        if ($m.Bytes -ge 1MB -or $m.Count -gt 0) { try { Add-Content -Path $script:LogFile -Value ("           {0,-11} {1,10:N0} MB  {2,7} item(s)" -f $m.Id, ($m.Bytes / 1MB), $m.Count) -ErrorAction SilentlyContinue } catch {} }
    }
    Write-Line ("Leftover scan finished: about {0:N0} MB could be cleaned. Nothing was deleted." -f ($total / 1MB)) 'OK'
    exit 0
}
if ($CleanRun) {
    $ids = @($CleanRun -split '[,;\s]+' | Where-Object { $_ })
    Write-Line ("Cleaning: " + ($ids -join ', ')) 'STEP'
    $items = Get-CleanItems; $total = 0L; $leftAll = 0
    foreach ($id in $ids) {
        if (-not $items.Contains($id)) { Write-Line "unknown cleanup item '$id' (skipped)" 'WARN'; continue }
        if ($DryRun) { $m = Measure-CleanItem $id $items[$id]; Write-Line ("CLEAN would clean {0}: about {1:N0} MB" -f $id, ($m.Bytes / 1MB)) 'DRY'; continue }
        $r = Invoke-CleanItem $id $items[$id]; $total += $r.Freed; $leftAll += $r.Left
        $note = ''; if ($r.Left -gt 0) { $note = "  ($($r.Left) in use or too new, left alone)" }
        Write-Line ("CLEAN {0,-10} freed {1,8:N1} MB{2}" -f $id, ($r.Freed / 1MB), $note) 'OK'
    }
    Write-Line ("Cleanup done. Freed about {0:N0} MB." -f ($total / 1MB)) 'OK'
    exit 0
}
if ($RestorePoint) {
    Write-Line "Creating a restore point..." 'STEP'
    $srKey = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore'; $oldFreq = $null; $hadFreq = $false
    try { $oldFreq = (Get-ItemProperty -Path $srKey -Name SystemRestorePointCreationFrequency -ErrorAction Stop).SystemRestorePointCreationFrequency; $hadFreq = $true } catch {}
    try {
        # Windows only allows one restore point a day unless this is 0. Put back afterwards.
        New-ItemProperty -Path $srKey -Name SystemRestorePointCreationFrequency -Value 0 -PropertyType DWord -Force -ErrorAction SilentlyContinue | Out-Null
        Enable-ComputerRestore -Drive "$env:SystemDrive\" -ErrorAction SilentlyContinue
        Checkpoint-Computer -Description "Event Horizon (manual)" -RestorePointType 'MODIFY_SETTINGS' -ErrorAction Stop
        Write-Line "Restore point created: 'Event Horizon (manual)'." 'OK'
    } catch { Write-Line "Could not create a restore point: $(Get-RestoreFailureReason $_.Exception.Message)" 'WARN' }
    try { if ($hadFreq) { New-ItemProperty -Path $srKey -Name SystemRestorePointCreationFrequency -Value $oldFreq -PropertyType DWord -Force -ErrorAction SilentlyContinue | Out-Null } else { Remove-ItemProperty -Path $srKey -Name SystemRestorePointCreationFrequency -ErrorAction SilentlyContinue } } catch {}
    exit 0
}
if ($StartupTasks) {
    try {
        foreach ($tk in @(Get-ScheduledTask -ErrorAction Stop | Where-Object { "$($_.TaskPath)" -notlike '\Microsoft\*' })) {
            $logon = $false
            foreach ($tr in @($tk.Triggers)) { if ("$($tr.CimClass.CimClassName)" -eq 'MSFT_TaskLogonTrigger') { $logon = $true } }
            if (-not $logon) { continue }
            $cmd = ''
            foreach ($a in @($tk.Actions)) { if ("$($a.CimClass.CimClassName)" -eq 'MSFT_TaskExecAction') { $cmd = ("$($a.Execute) $($a.Arguments)").Trim(); break } }
            Write-Host ("@@STASK@@{0}|{1}|{2}|{3}" -f "$($tk.TaskPath)$($tk.TaskName)", "$($tk.TaskName)", [int]("$($tk.State)" -ne 'Disabled'), ($cmd -replace '\|', '/'))
        }
    } catch { Write-Line "Scheduled tasks could not be read: $($_.Exception.Message)" 'WARN' }
    exit 0
}
if ($StartupTaskSet) {
    # The same Enabled switch Task Scheduler shows. Windows' own tasks are refused.
    $full = "$StartupTaskSet"
    if ($full -like '\Microsoft\*' -or $full -notmatch '^\\[^\\].*$') { Write-Line 'That task is not one this page switches.' 'WARN'; exit 0 }
    $cut = $full.LastIndexOf('\'); $tp = $full.Substring(0, $cut + 1); $tn = $full.Substring($cut + 1)
    try {
        if ($StartupTaskOn) { Enable-ScheduledTask -TaskPath $tp -TaskName $tn -ErrorAction Stop | Out-Null; Write-Line "$tn starts at sign-in again." 'OK' }
        else { Disable-ScheduledTask -TaskPath $tp -TaskName $tn -ErrorAction Stop | Out-Null; Write-Line "$tn no longer starts at sign-in. Nothing was deleted." 'OK' }
    } catch { Write-Line "Could not switch ${tn}: $($_.Exception.Message)" 'WARN' }
    exit 0
}
if ($FlushDns) {
    Write-Line "Flushing the DNS cache..." 'STEP'
    try { & ipconfig.exe /flushdns | Out-Null; Write-Line "DNS resolver cache flushed. Sites and game servers are looked up fresh on their next connection." 'OK' } catch { Write-Line "Could not flush DNS." 'WARN' }
    exit 0
}
if ($RestartExplorer) {
    Write-Line "Restarting Explorer (taskbar, Start and desktop go away for a second)..." 'STEP'
    try {
        Stop-Process -Name explorer -Force -ErrorAction Stop
        Start-Sleep -Seconds 3
        if (-not (Get-Process -Name explorer -ErrorAction SilentlyContinue)) { Start-Process explorer.exe }
        Write-Line "Explorer restarted. Taskbar, Start menu and File Explorer changes are live now." 'OK'
    } catch { Write-Line "Could not restart Explorer ($($_.Exception.Message))." 'WARN' }
    exit 0
}

# Uninstaller
$script:UninstRoots = [ordered]@{
    'M64' = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall'
    'M32' = 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall'
    'U'   = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
}
$script:StopNames = @('microsoft','windows','common files','intel','amd','nvidia','nvidia corporation','google','adobe','steam','steamapps','common','epic games','riot games','games','game',
    'program files','program files (x86)','programdata','system','system32','temp','data','update','updater','setup','install','installer','tools','apps','app','packages','programs','users','public',
    'default','local','roaming','locallow','desktop','documents','downloads','drivers','driver','software','classes','policies','wow6432node','valve','ubisoft','electronic arts','blizzard','battle.net',
    'mozilla','oracle','java','python','apple','logitech','razer','corsair','asus','gigabyte','realtek','dell','lenovo','acer','samsung','user','cache','config','logs','launcher','client','service','services')

function Test-UninstallerMissing { param([string]$Cmd, [bool]$Msi)
    if ($Msi -or -not $Cmd -or $Cmd -match 'msiexec|rundll32') { return $false }
    $exe = [Environment]::ExpandEnvironmentVariables((Split-CommandLine $Cmd)[0]).Trim('"')
    $rooted = $false; try { $rooted = [IO.Path]::IsPathRooted($exe) } catch {}
    if (-not $rooted -or $exe -notmatch '\.exe$') { return $false }      # not a full path to an .exe: cannot tell, so do not claim it
    try { return (-not [IO.File]::Exists($exe)) } catch { return $false }
}

function Get-InstalledPrograms {
    $out = @()
    foreach ($tag in $script:UninstRoots.Keys) {
        $root = $script:UninstRoots[$tag]
        foreach ($sub in (Get-RegSubKeyNames $root)) {
            $k = "$root\$sub"
            $name = "$(Read-DetValLive $k 'DisplayName')".Trim()
            if (-not $name) { continue }
            if ("$(Read-DetValLive $k 'SystemComponent')" -eq '1') { continue }
            if ("$(Read-DetValLive $k 'ParentKeyName')") { continue }
            if ("$(Read-DetValLive $k 'ReleaseType')" -match 'Update|Hotfix') { continue }
            $un = "$(Read-DetValLive $k 'UninstallString')".Trim(); $msi = ("$(Read-DetValLive $k 'WindowsInstaller')" -eq '1')
            if (-not $un -and -not $msi) { continue }
            $size = [int64]0; try { $size = [int64](Read-DetValLive $k 'EstimatedSize') * 1024 } catch {}
            $loc = "$(Read-DetValLive $k 'InstallLocation')".Trim().Trim('"'); if ($loc.Length -gt 3) { $loc = $loc.TrimEnd('\','/') }
            $out += [pscustomobject]@{
                Id = "${tag}:$sub"; Key = $k; Sub = $sub; Name = $name; Publisher = "$(Read-DetValLive $k 'Publisher')".Trim(); Version = "$(Read-DetValLive $k 'DisplayVersion')".Trim()
                Size = $size; Date = "$(Read-DetValLive $k 'InstallDate')".Trim(); Location = $loc; Uninstall = $un; Msi = $msi
                Broken = (Test-UninstallerMissing $un $msi)
            }
        }
    }
    return $out
}

# Programs this app will not uninstall: anti-cheat, and runtimes other programs silently depend on.
function Get-ProgramGuard { param($P)
    if ($P.Name -match 'Riot Vanguard') { return 'Protected: anti-cheat' }
    if ($P.Name -match 'Microsoft Visual C\+\+ .*(Redistributable|Runtime)') { return 'Protected: shared runtime' }
    if ($P.Name -match 'Microsoft \.NET|Windows Desktop Runtime|ASP\.NET Core|\.NET (Framework|Runtime)') { return 'Protected: shared runtime' }
    if ($P.Name -match 'WebView2 Runtime') { return 'Protected: shared runtime' }
    if ($P.Name -match '^Microsoft Edge$') { return 'See Privacy & apps' }
    if ($P.Name -match 'Microsoft (Update Health|Windows SDK)|Windows (Software Development|PC Health)') { return 'Protected: Windows component' }
    return ''
}

function Get-StateId { param([string]$Id)
    $md5 = [System.Security.Cryptography.MD5]::Create()
    return (-join ($md5.ComputeHash([Text.Encoding]::UTF8.GetBytes($Id)) | ForEach-Object { $_.ToString('x2') })).Substring(0, 12)
}
function Get-UninstDir { $d = Join-Path $LogDir 'uninstall'; if (-not (Microsoft.PowerShell.Management\Test-Path -LiteralPath $d)) { [void][IO.Directory]::CreateDirectory($d) }; return $d }
function Get-QuarantineRoot { return (Join-Path $LogDir 'removed') }

function Test-LeftoverName { param([string]$N)
    $n2 = "$N".Trim()
    if ($n2.Length -lt 4) { return $false }
    if ($n2 -match '^[\d\.\s]+$') { return $false }
    return ($script:StopNames -notcontains $n2.ToLowerInvariant())
}

function Get-ProgramNames { param($P)
    $names = New-Object System.Collections.Generic.List[string]
    $clean = ($P.Name -replace '\s*\([^)]*\)', '' -replace '\s+v?\d+(\.\d+)+\S*$', '' -replace '\s+(x64|x86|64-bit|32-bit)$', '' -replace '\s+version\s*$', '').Trim()
    $leaf = ''; if ($P.Location) { try { $leaf = [IO.Path]::GetFileName($P.Location) } catch {} }
    $sub = ''; if ($P.Sub -and $P.Sub -notmatch '^\{') { $sub = ($P.Sub -replace '_is1$', '') }
    foreach ($n in @($P.Name, $clean, $leaf, $sub)) { if ($n -and (Test-LeftoverName $n) -and -not ($names -contains $n)) { $names.Add($n) } }
    return $names.ToArray()
}
function Get-PublisherNames { param($P)
    $out = @()
    if ($P.Publisher) {
        $c = ($P.Publisher -replace ',?\s+(Inc\.?|LLC|Ltd\.?|Limited|Corporation|Corp\.?|GmbH|S\.?A\.?|Co\.?|AB|B\.?V\.?|Pty|s\.r\.o\.)\.?$', '').Trim()
        foreach ($n in @($P.Publisher, $c)) { if ($n -and $n.Length -ge 2 -and ($out -notcontains $n)) { $out += $n } }
    }
    return $out
}

function Get-FullPath { param([string]$Path) try { return [IO.Path]::GetFullPath($Path).TrimEnd([IO.Path]::DirectorySeparatorChar, [IO.Path]::AltDirectorySeparatorChar) } catch { return '' } }
function Test-PathInside { param([string]$Child, [string]$Parent)
    if (-not $Child -or -not $Parent) { return $false }
    $sep = [IO.Path]::DirectorySeparatorChar
    return ($Child.Equals($Parent, [StringComparison]::OrdinalIgnoreCase) -or $Child.StartsWith($Parent + $sep, [StringComparison]::OrdinalIgnoreCase))
}

# May this folder be offered as a leftover? Never a drive root, a shared root, Windows, a user content folder,
# or one that holds (or sits inside) another installed program.
function Test-OwnLocation { param([string]$Path, [string[]]$OtherLocations)
    $full = Get-FullPath $Path
    if (-not $full) { return $false }
    $root = Get-FullPath ([IO.Path]::GetPathRoot($full))
    if ($full -eq $root -or -not [IO.Path]::GetFileName($full)) { return $false }
    if (-not (Test-LeftoverName ([IO.Path]::GetFileName($full)))) { return $false }
    $never = @($env:SystemRoot, $env:ProgramFiles, ${env:ProgramFiles(x86)}, $env:ProgramData, $env:USERPROFILE, $env:APPDATA, $env:LOCALAPPDATA, $env:PUBLIC,
               $(if ($env:ProgramFiles) { Join-Path $env:ProgramFiles 'Common Files' }), $(if (${env:ProgramFiles(x86)}) { Join-Path ${env:ProgramFiles(x86)} 'Common Files' }),
               $(if ($env:LOCALAPPDATA) { Join-Path $env:LOCALAPPDATA 'Programs' }), $(if ($env:LOCALAPPDATA) { Join-Path $env:LOCALAPPDATA 'Packages' }),
               $(if ($env:ProgramFiles) { Join-Path $env:ProgramFiles 'WindowsApps' })) | Where-Object { $_ } | ForEach-Object { Get-FullPath $_ }
    foreach ($n in $never) { if ($full.Equals($n, [StringComparison]::OrdinalIgnoreCase)) { return $false } }
    if ($env:SystemRoot -and (Test-PathInside $full (Get-FullPath $env:SystemRoot))) { return $false }
    if ($env:USERPROFILE) {
        foreach ($u in 'Documents','Desktop','Downloads','Pictures','Videos','Music','OneDrive','Saved Games') { if (Test-PathInside $full (Get-FullPath (Join-Path $env:USERPROFILE $u))) { return $false } }
    }
    foreach ($o in @($OtherLocations)) {
        $of = Get-FullPath $o
        if ($of -and ((Test-PathInside $of $full) -or (Test-PathInside $full $of))) { return $false }
    }
    return $true
}

function Test-LeftoverDir { param([string]$Path, [string[]]$OtherLocations)
    $full = Get-FullPath $Path
    if (-not $full) { return $false }
    if (-not [IO.Directory]::Exists($full)) { return $false }
    try { if ((New-Object IO.DirectoryInfo $full).Attributes -band [IO.FileAttributes]::ReparsePoint) { return $false } } catch { return $false }
    return (Test-OwnLocation $full $OtherLocations)
}

# Does a command line run something inside this folder? Matches on a folder boundary, so "C:\Apps\Foo" never matches
# "C:\Apps\FooBar".
function Test-CommandInFolder { param([string]$Cmd, [string]$Folder)
    if (-not $Cmd -or -not $Folder) { return $false }
    $c = [Environment]::ExpandEnvironmentVariables("$Cmd")
    $f = $Folder.TrimEnd('\','/')
    return ($c.IndexOf($f + '\', [StringComparison]::OrdinalIgnoreCase) -ge 0) -or ($c.IndexOf($f + '/', [StringComparison]::OrdinalIgnoreCase) -ge 0)
}

# Services Windows itself or the anti-cheat depends on: never offered, never removed, whatever their path says.
function Test-ServiceOffLimits { param([string]$Name) return ("$Name" -match '^(vgc|vgk|vgkbootstatus|wuauserv|bits|trustedinstaller|gamingservices(net)?|xbl.*|xboxgipsvc|windefend|mpssvc|rpcss|eventlog)$') }

function ConvertTo-RegExePath { param([string]$PsPath) return ($PsPath -replace '^HKLM:\\', 'HKLM\' -replace '^HKCU:\\', 'HKCU\') }

function Find-ProgramLeftovers { param($State)
    $found = New-Object System.Collections.Generic.List[object]
    $seen = New-Object System.Collections.Generic.HashSet[string]
    $names = @($State.Names); $pubs = @($State.Publishers)
    $others = @(Get-InstalledPrograms | Where-Object { $_.Location -and $_.Id -ne $State.Id } | ForEach-Object { $_.Location } | Where-Object { Test-OwnLocation $_ @() })
    $addDir = { param($path, $note, $user)
        $full = Get-FullPath $path
        if ($full -and (Test-LeftoverDir $full $others) -and $seen.Add($full.ToLowerInvariant())) { $found.Add([pscustomobject]@{ Kind = 'dir'; Path = $full; Bytes = [int64]((Get-TreeSize $full)[0]); Note = $note; User = [bool]$user }) }
    }
    if ($State.Location) { & $addDir $State.Location 'what is left of the install folder' $false }
    $roots = @(
        @($env:ProgramFiles, 'Program Files', $false), @(${env:ProgramFiles(x86)}, 'Program Files (x86)', $false), @($env:ProgramData, 'ProgramData', $false),
        @($env:APPDATA, 'your settings (AppData\Roaming)', $true), @($env:LOCALAPPDATA, 'your settings and caches (AppData\Local)', $true),
        @($(if ($env:LOCALAPPDATA) { Join-Path $env:LOCALAPPDATA 'Programs' }), 'per-user install folder', $false)
    )
    foreach ($r in $roots) {
        if (-not $r[0] -or -not [IO.Directory]::Exists($r[0])) { continue }
        foreach ($n in $names) {
            & $addDir (Join-Path $r[0] $n) $r[1] $r[2]
            foreach ($pb in $pubs) { & $addDir (Join-Path (Join-Path $r[0] $pb) $n) $r[1] $r[2] }
        }
    }
    foreach ($sm in @($(if ($env:ProgramData) { Join-Parts $env:ProgramData @('Microsoft','Windows','Start Menu','Programs') }), $(if ($env:APPDATA) { Join-Parts $env:APPDATA @('Microsoft','Windows','Start Menu','Programs') }))) {
        if (-not $sm -or -not [IO.Directory]::Exists($sm)) { continue }
        foreach ($n in $names) {
            & $addDir (Join-Path $sm $n) 'Start menu folder' $false
            $lnk = Join-Path $sm ($n + '.lnk')
            if ([IO.File]::Exists($lnk) -and $seen.Add($lnk.ToLowerInvariant())) { $found.Add([pscustomobject]@{ Kind = 'file'; Path = $lnk; Bytes = [int64]0; Note = 'Start menu shortcut'; User = $false }) }
        }
    }
    foreach ($desk in @($(if ($env:USERPROFILE) { Join-Path $env:USERPROFILE 'Desktop' }), $(if ($env:PUBLIC) { Join-Path $env:PUBLIC 'Desktop' }))) {
        if (-not $desk -or -not [IO.Directory]::Exists($desk)) { continue }
        foreach ($n in $names) { $lnk = Join-Path $desk ($n + '.lnk'); if ([IO.File]::Exists($lnk) -and $seen.Add($lnk.ToLowerInvariant())) { $found.Add([pscustomobject]@{ Kind = 'file'; Path = $lnk; Bytes = [int64]0; Note = 'Desktop shortcut'; User = $false }) } }
    }
    # registry keys named after it, directly under Software or under its publisher. Never a publisher key itself.
    foreach ($hive in @(@('HKCU:\Software', $true), @('HKLM:\SOFTWARE', $false), @('HKLM:\SOFTWARE\WOW6432Node', $false))) {
        foreach ($n in $names) {
            $cands = @("$($hive[0])\$n"); foreach ($pb in $pubs) { if ($pb -ne $n) { $cands += "$($hive[0])\$pb\$n" } }
            foreach ($k in $cands) {
                if ((Test-Path $k) -and $seen.Add($k.ToLowerInvariant())) { $found.Add([pscustomobject]@{ Kind = 'reg'; Path = $k; Bytes = [int64]0; Note = $(if ($hive[1]) { 'your settings in the registry' } else { 'registry key' }); User = [bool]$hive[1] }) }
            }
        }
    }
    # Only when the install folder is specific to this program: one that registered "C:\Program Files" as its location
    # must never make every start-up entry, service or task under it look like a leftover.
    $locOk = $false
    if ($State.Location) { $locOk = Test-OwnLocation $State.Location $others }
    if ($locOk) {
        foreach ($run in 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run','HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run') {
            foreach ($vn in @(Get-RegValueNames $run)) {
                $cmd = "$(Read-DetValLive $run $vn)"
                if (Test-CommandInFolder $cmd $State.Location) { $found.Add([pscustomobject]@{ Kind = 'run'; Path = "${run}::$vn"; Bytes = [int64]0; Note = 'start-with-Windows entry'; User = $false }) }
            }
        }
        $svcRoot = 'HKLM:\SYSTEM\CurrentControlSet\Services'
        foreach ($sn in @(Get-RegSubKeyNames $svcRoot)) {
            if (Test-ServiceOffLimits $sn) { continue }
            $img = "$(Read-DetValLive "$svcRoot\$sn" 'ImagePath')"
            if (Test-CommandInFolder $img $State.Location) { $found.Add([pscustomobject]@{ Kind = 'svc'; Path = $sn; Bytes = [int64]0; Note = 'background service left registered'; User = $false }) }
        }
        # scheduled tasks that run something from the removed folder (never Microsoft's own)
        foreach ($tk in @(Get-LeftoverTasks $State.Location)) { $found.Add([pscustomobject]@{ Kind = 'task'; Path = $tk; Bytes = [int64]0; Note = 'scheduled task'; User = $false }) }
    }
    return $found
}
function Get-LeftoverTasks { param([string]$Folder)
    $out = @()
    try {
        foreach ($tk in @(Get-ScheduledTask -ErrorAction Stop)) {
            if ("$($tk.TaskPath)" -like '\Microsoft\*') { continue }
            foreach ($ac in @($tk.Actions)) { if (Test-CommandInFolder "$($ac.Execute)" $Folder) { $out += "$($tk.TaskPath)$($tk.TaskName)"; break } }
        }
    } catch {}
    return $out
}

function Split-CommandLine { param([string]$Cmd)
    $c = "$Cmd".Trim()
    if ($c.StartsWith('"')) { $end = $c.IndexOf('"', 1); if ($end -gt 0) { return @($c.Substring(1, $end - 1), $c.Substring($end + 1).Trim()) } }
    $m = [regex]::Match($c, '^(.*?\.exe)\s*(.*)$', 'IgnoreCase')
    if ($m.Success) { return @($m.Groups[1].Value, $m.Groups[2].Value.Trim()) }
    return @($c, '')
}

if ($AppList) {
    Write-Line "Reading installed programs (read-only)..." 'STEP'
    $progs = @(Get-InstalledPrograms | Sort-Object Name)
    foreach ($p in $progs) {
        $guard = Get-ProgramGuard $p
        $f = { param($s) ("$s" -replace '\|', '/') }
        Write-Output ("@@APP@@{0}|{1}|{2}|{3}|{4}|{5}|{6}|{7}|{8}" -f (& $f $p.Id), (& $f $p.Name), (& $f $p.Publisher), (& $f $p.Version), $p.Size, (& $f $p.Date), (& $f $guard), (& $f $p.Location), $(if ($p.Broken) { 1 } else { 0 }))
    }
    $q = Get-QuarantineRoot; $qb = [int64]0; $qn = 0
    if ([IO.Directory]::Exists($q)) { $qb = [int64]((Get-TreeSize $q)[0]); $qn = @([IO.Directory]::GetDirectories($q) | Where-Object { [IO.File]::Exists((Join-Path $_ 'manifest.json')) }).Count }
    Write-Output "@@QUAR@@$qb|$qn"
    Write-Line ("{0} programs listed. Nothing was changed." -f $progs.Count) 'OK'
    exit 0
}

# A program whose uninstaller file is gone cannot be uninstalled, only forgotten: back up its list entry, remove the
# entry, then the normal leftover search runs. Refused unless the uninstaller really is missing.
if ($AppForget) {
    $p = @(Get-InstalledPrograms | Where-Object { $_.Id -eq $AppForget })[0]
    if (-not $p) { Write-Line "That entry is no longer there. Refresh the list." 'WARN'; Write-Output "@@APPDONE@@$AppForget|0|"; exit 0 }
    $guard = Get-ProgramGuard $p
    if ($guard) { Write-Line "Refused: $($p.Name). $guard." 'WARN'; Write-Output "@@APPDONE@@$AppForget|0|"; exit 0 }
    if (-not $p.Broken) { Write-Line "Refused: $($p.Name) still has a working uninstaller. Use Uninstall." 'WARN'; Write-Output "@@APPDONE@@$AppForget|0|"; exit 0 }
    $sid = Get-StateId $p.Id
    $state = [pscustomobject]@{ Id = $p.Id; Name = $p.Name; Publisher = $p.Publisher; Location = $p.Location; Key = $p.Key; Names = @(Get-ProgramNames $p); Publishers = @(Get-PublisherNames $p); When = (Get-Date).ToString('s') }
    try { $state | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path (Get-UninstDir) "$sid.json") -Encoding UTF8 } catch {}
    Write-Line "Removing the dead list entry for $($p.Name) (its uninstaller no longer exists)..." 'STEP'
    $qdir = Join-Path (Get-QuarantineRoot) ((Get-Date).ToString('yyyyMMdd-HHmmss') + '-entry'); [void][IO.Directory]::CreateDirectory($qdir)
    $bak = Join-Path $qdir '001-uninstall-entry.reg'
    try { & reg.exe export (ConvertTo-RegExePath $p.Key) $bak /y 2>$null | Out-Null } catch {}
    $bakOk = $false; try { $bakOk = [IO.File]::Exists($bak) -and ((New-Object IO.FileInfo $bak).Length -gt 0) } catch {}
    if (-not $bakOk) {
        try { [IO.Directory]::Delete($qdir, $true) } catch {}
        Write-Line "The entry could not be backed up first, so it was left alone." 'WARN'; Write-Output "@@APPDONE@@$($p.Id)|0|$sid"; exit 0
    }
    try {
        Remove-Item -Path $p.Key -Recurse -Force -ErrorAction Stop
        ConvertTo-Json -InputObject @([pscustomobject]@{ Kind = 'reg'; From = $p.Key; To = $bak }) -Depth 3 | Set-Content -LiteralPath (Join-Path $qdir 'manifest.json') -Encoding UTF8
        Write-Line "Entry removed (backup kept). Looking for what the program left behind is the next step." 'OK'
        Write-Output "@@APPDONE@@$($p.Id)|1|$sid"
    } catch { Write-Line "The entry could not be removed ($($_.Exception.Message))." 'WARN'; Write-Output "@@APPDONE@@$($p.Id)|0|$sid" }
    exit 0
}

if ($AppRemove) {
    $p = @(Get-InstalledPrograms | Where-Object { $_.Id -eq $AppRemove })[0]
    if (-not $p) { Write-Line "That program is no longer registered. Refresh the list." 'WARN'; Write-Output "@@APPDONE@@$AppRemove|0|"; exit 0 }
    $guard = Get-ProgramGuard $p
    if ($guard) { Write-Line "Refused: $($p.Name). $guard." 'WARN'; Write-Output "@@APPDONE@@$AppRemove|0|"; exit 0 }
    $sid = Get-StateId $p.Id
    $state = [pscustomobject]@{ Id = $p.Id; Name = $p.Name; Publisher = $p.Publisher; Location = $p.Location; Key = $p.Key; Names = @(Get-ProgramNames $p); Publishers = @(Get-PublisherNames $p); When = (Get-Date).ToString('s') }
    try { $state | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path (Get-UninstDir) "$sid.json") -Encoding UTF8 } catch {}
    Write-Line "Uninstalling $($p.Name). Its own uninstaller opens now: follow it to the end." 'STEP'
    try {
        if ($p.Msi -or $p.Uninstall -match 'msiexec') {
            $guid = ''; if ($p.Sub -match '^\{[0-9A-Fa-f\-]+\}$') { $guid = $p.Sub } elseif ($p.Uninstall -match '(\{[0-9A-Fa-f\-]+\})') { $guid = $Matches[1] }
            if (-not $guid) { throw "no product code in the uninstall command" }
            Start-Process -FilePath 'msiexec.exe' -ArgumentList "/x $guid" -Wait
        } else {
            $parts = Split-CommandLine $p.Uninstall
            if ($parts[1]) { Start-Process -FilePath $parts[0] -ArgumentList $parts[1] -Wait } else { Start-Process -FilePath $parts[0] -Wait }
        }
    } catch { Write-Line "The uninstaller could not be started ($($_.Exception.Message))." 'WARN' }
    $sw = [Diagnostics.Stopwatch]::StartNew(); $told = 0
    while ((Test-Path $p.Key) -and $sw.Elapsed.TotalSeconds -lt 600) {
        $busy = @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match '^(Au_|Un_[A-Z]|unins\d{3}|_iu14D2N|uninst(all(er)?)?\d*|msiexec)$' }).Count -gt 0
        if (-not $busy -and $sw.Elapsed.TotalSeconds -ge 8) { break }
        if ($sw.Elapsed.TotalSeconds -ge $told + 30) { $told += 30; Write-Line "  waiting for the uninstaller to finish..." 'INFO' }
        Start-Sleep -Seconds 2
    }
    if (Test-Path $p.Key) {
        Write-Line "$($p.Name) is still registered: the uninstaller was cancelled or did not finish. Nothing else was touched." 'WARN'
        Write-Output "@@APPDONE@@$($p.Id)|0|$sid"
    } else {
        Write-Line "$($p.Name) is uninstalled. Looking for what it left behind is the next step." 'OK'
        Write-Output "@@APPDONE@@$($p.Id)|1|$sid"
    }
    exit 0
}

if ($AppLeftovers) {
    $sf = Join-Path (Get-UninstDir) "$AppLeftovers.json"
    if ($AppLeftovers -notmatch '^[0-9a-f]{12}$' -or -not [IO.File]::Exists($sf)) { Write-Line "No record of that uninstall." 'WARN'; exit 0 }
    $state = Get-Content -LiteralPath $sf -Raw | ConvertFrom-Json
    if ($state.Key -and (Test-Path $state.Key)) { Write-Line "$($state.Name) is still installed, so there is nothing to call a leftover yet." 'WARN'; exit 0 }
    Write-Line "Looking for what $($state.Name) left behind (read-only)..." 'STEP'
    $left = @(Find-ProgramLeftovers $state)
    $i = 0; $list = @()
    foreach ($l in $left) {
        $list += [pscustomobject]@{ Index = $i; Kind = $l.Kind; Path = $l.Path }
        Write-Output ("@@LEFT@@{0}|{1}|{2}|{3}|{4}|{5}" -f $i, $l.Kind, $l.Bytes, [int]$l.User, ($l.Note -replace '\|', '/'), ($l.Path -replace '\|', '/'))
        $i++
    }
    # The list is saved so the removal step can only ever act on what this scan found.
    try { ConvertTo-Json -InputObject @($list) -Depth 3 | Set-Content -LiteralPath (Join-Path (Get-UninstDir) "$AppLeftovers.left.json") -Encoding UTF8 } catch {}
    $locFound = @($left | Where-Object { $_.Kind -eq 'dir' -and $state.Location -and $_.Path -eq (Get-FullPath $state.Location) }).Count -gt 0
    if ($state.Location -and [IO.Directory]::Exists($state.Location) -and -not $locFound) {
        Write-Line "Its folder is still there ($($state.Location)) but is not offered: the name is shared with other things, or another program lives inside it. Delete it by hand if you are sure." 'WARN'
    }
    if ($left.Count -eq 0) { Write-Line "Nothing left behind that this app can safely tie to $($state.Name)." 'OK' }
    else { Write-Line ("{0} leftover(s) found. Nothing was changed." -f $left.Count) 'OK' }
    exit 0
}

if ($AppClean) {
    $lf = Join-Path (Get-UninstDir) "$AppClean.left.json"; $sf = Join-Path (Get-UninstDir) "$AppClean.json"
    if ($AppClean -notmatch '^[0-9a-f]{12}$' -or -not [IO.File]::Exists($lf) -or -not [IO.File]::Exists($sf)) { Write-Line "No leftover scan on record for that program. Scan first." 'WARN'; exit 0 }
    if (-not (Test-TrustedFile $lf) -or -not (Test-TrustedFile $sf)) { Write-Line "The leftover list was not written by Event Horizon with administrator rights, so nothing is removed. Scan again." 'ERR'; exit 1 }
    $state = Get-Content -LiteralPath $sf -Raw | ConvertFrom-Json
    $list = @((Get-Content -LiteralPath $lf -Raw | ConvertFrom-Json) | ForEach-Object { $_ })
    $want = @("$AppItems" -split ',' | Where-Object { $_ -match '^\d+$' } | ForEach-Object { [int]$_ })
    $others = @(Get-InstalledPrograms | Where-Object { $_.Location } | ForEach-Object { $_.Location } | Where-Object { Test-OwnLocation $_ @() })
    $stamp = (Get-Date).ToString('yyyyMMdd-HHmmss'); $qdir = Join-Path (Get-QuarantineRoot) $stamp
    [void][IO.Directory]::CreateDirectory($qdir)
    $manifest = @(); $n = 0; $moved = 0; $bytes = [int64]0
    Write-Line "Moving the selected leftovers of $($state.Name) to quarantine..." 'STEP'
    foreach ($it in $list) {
        if ($want -notcontains [int]$it.Index) { continue }
        $n++
        try {
            switch ("$($it.Kind)") {
                'dir' {
                    if (-not (Test-LeftoverDir $it.Path $others)) { Write-Line "  skipped (no longer safe to remove): $($it.Path)" 'WARN'; break }
                    $sz = [int64]((Get-TreeSize $it.Path)[0]); $dst = Join-Path $qdir ("{0:D3}-{1}" -f $n, [IO.Path]::GetFileName($it.Path))
                    Move-Item -LiteralPath $it.Path -Destination $dst -Force -ErrorAction Stop
                    $manifest += [pscustomobject]@{ Kind = 'dir'; From = $it.Path; To = $dst }; $moved++; $bytes += $sz
                    Write-Line "  moved folder $($it.Path)" 'OK'
                }
                'file' {
                    if (-not [IO.File]::Exists($it.Path) -or $it.Path -notmatch '\.lnk$') { break }
                    $dst = Join-Path $qdir ("{0:D3}-{1}" -f $n, [IO.Path]::GetFileName($it.Path))
                    Move-Item -LiteralPath $it.Path -Destination $dst -Force -ErrorAction Stop
                    $manifest += [pscustomobject]@{ Kind = 'file'; From = $it.Path; To = $dst }; $moved++
                    Write-Line "  moved shortcut $($it.Path)" 'OK'
                }
                'reg' {
                    $leaf = ($it.Path -split '\\')[-1]
                    if (-not (Test-LeftoverName $leaf) -or ($it.Path -split '\\').Count -lt 3 -or -not (Test-Path $it.Path)) { Write-Line "  skipped registry key: $($it.Path)" 'WARN'; break }
                    $bak = Join-Path $qdir ("{0:D3}-{1}.reg" -f $n, ($leaf -replace '[^\w\-\. ]', '_'))
                    try { & reg.exe export (ConvertTo-RegExePath $it.Path) $bak /y 2>$null | Out-Null } catch {}
                    $bakOk = $false; try { $bakOk = [IO.File]::Exists($bak) -and ((New-Object IO.FileInfo $bak).Length -gt 0) } catch {}
                    if (-not $bakOk) { Write-Line "  left registry key in place, it could not be backed up first: $($it.Path)" 'WARN'; break }
                    Remove-Item -Path $it.Path -Recurse -Force -ErrorAction Stop
                    $manifest += [pscustomobject]@{ Kind = 'reg'; From = $it.Path; To = $bak }; $moved++
                    Write-Line "  removed registry key $($it.Path) (backup kept)" 'OK'
                }
                'svc' {
                    $sn = "$($it.Path)"; $sk = "HKLM:\SYSTEM\CurrentControlSet\Services\$sn"
                    # re-check everything: only a service that still points into the removed folder, and never a
                    # protected one
                    if ($sn -notmatch '^[\w\.\-\$ ]+$' -or (Test-ServiceOffLimits $sn) -or -not (Test-Path $sk) -or -not (Test-CommandInFolder "$(Read-DetValLive $sk 'ImagePath')" $state.Location)) { Write-Line "  skipped service: $sn" 'WARN'; break }
                    $bak = Join-Path $qdir ("{0:D3}-service-{1}.reg" -f $n, ($sn -replace '[^\w\-\. ]', '_'))
                    try { & reg.exe export "HKLM\SYSTEM\CurrentControlSet\Services\$sn" $bak /y 2>$null | Out-Null } catch {}
                    $bakOk = $false; try { $bakOk = [IO.File]::Exists($bak) -and ((New-Object IO.FileInfo $bak).Length -gt 0) } catch {}
                    if (-not $bakOk) { Write-Line "  left service in place, it could not be backed up first: $sn" 'WARN'; break }
                    try { & sc.exe stop $sn 2>$null | Out-Null } catch {}
                    $scOut = ''; try { $scOut = "$(& sc.exe delete $sn 2>&1)" } catch { $scOut = $_.Exception.Message }
                    if ($LASTEXITCODE -ne 0 -and (Test-Path $sk) -and $scOut -notmatch 'marked for deletion') { Write-Line "  Windows refused to remove service $sn ($scOut)" 'WARN'; break }
                    $manifest += [pscustomobject]@{ Kind = 'svc'; From = $sn; To = $bak }; $moved++
                    Write-Line "  removed service $sn (backup kept)" 'OK'
                }
                'task' {
                    $full = "$($it.Path)"; $ix = $full.LastIndexOf('\'); $tp = $full.Substring(0, $ix + 1); $tn = $full.Substring($ix + 1)
                    if (-not $tn -or $tp -like '\Microsoft\*' -or @(Get-LeftoverTasks $state.Location) -notcontains $full) { Write-Line "  skipped task: $full" 'WARN'; break }
                    $bak = Join-Path $qdir ("{0:D3}-task-{1}.xml" -f $n, ($tn -replace '[^\w\-\. ]', '_'))
                    Export-ScheduledTask -TaskName $tn -TaskPath $tp -ErrorAction Stop | Set-Content -LiteralPath $bak -Encoding Unicode
                    if (-not [IO.File]::Exists($bak) -or (New-Object IO.FileInfo $bak).Length -eq 0) { Write-Line "  left task in place, it could not be backed up first: $full" 'WARN'; break }
                    Unregister-ScheduledTask -TaskName $tn -TaskPath $tp -Confirm:$false -ErrorAction Stop
                    $manifest += [pscustomobject]@{ Kind = 'task'; From = $full; To = $bak }; $moved++
                    Write-Line "  removed scheduled task $full (backup kept)" 'OK'
                }
                'run' {
                    $kp = $it.Path -split '::', 2
                    $val = "$(Read-DetValLive $kp[0] $kp[1])"
                    if ($val) { Remove-ItemProperty -Path $kp[0] -Name $kp[1] -ErrorAction Stop; $manifest += [pscustomobject]@{ Kind = 'run'; From = $it.Path; To = $val }; $moved++; Write-Line "  removed start-up entry $($kp[1])" 'OK' }
                }
            }
        } catch { Write-Line "  could not remove $($it.Path) ($($_.Exception.Message))" 'WARN' }
    }
    try { ConvertTo-Json -InputObject @($manifest) -Depth 3 | Set-Content -LiteralPath (Join-Path $qdir 'manifest.json') -Encoding UTF8 } catch {}
    try { [IO.File]::Delete($lf) } catch {}
    Write-Line ("Leftovers done: {0} item(s), about {1:N0} MB, moved to quarantine. Restore last removal puts them back." -f $moved, ($bytes / 1MB)) 'OK'
    exit 0
}

if ($AppRestore) {
    $q = Get-QuarantineRoot
    $last = $null; if ([IO.Directory]::Exists($q)) { $last = @([IO.Directory]::GetDirectories($q) | Where-Object { [IO.File]::Exists((Join-Path $_ 'manifest.json')) } | Sort-Object)[-1] }
    if (-not $last) { Write-Line "Nothing in quarantine to restore." 'WARN'; exit 0 }
    if (-not (Test-TrustedFile (Join-Path $last 'manifest.json'))) { Write-Line "The quarantine record was not written by Event Horizon with administrator rights, so it is not replayed." 'ERR'; exit 1 }
    Write-Line "Putting the last removed leftovers back..." 'STEP'
    $back = 0
    foreach ($m in @((Get-Content -LiteralPath (Join-Path $last 'manifest.json') -Raw | ConvertFrom-Json) | ForEach-Object { $_ })) {
        try {
            switch ("$($m.Kind)") {
                { $_ -in 'dir','file' } {
                    $existsNow = [IO.Directory]::Exists($m.From) -or [IO.File]::Exists($m.From)
                    if ($existsNow) { Write-Line "  not restored, something is there again: $($m.From)" 'WARN'; break }
                    $parent = [IO.Path]::GetDirectoryName($m.From); if ($parent -and -not [IO.Directory]::Exists($parent)) { [void][IO.Directory]::CreateDirectory($parent) }
                    Move-Item -LiteralPath $m.To -Destination $m.From -Force -ErrorAction Stop; $back++; Write-Line "  restored $($m.From)" 'OK'
                }
                'reg' { if ([IO.File]::Exists($m.To)) { & reg.exe import $m.To 2>$null | Out-Null; $back++; Write-Line "  restored registry key $($m.From)" 'OK' } else { Write-Line "  no backup file for $($m.From)" 'WARN' } }
                'svc' { if ([IO.File]::Exists($m.To)) { & reg.exe import $m.To 2>$null | Out-Null; $back++; Write-Line "  restored service $($m.From) (it comes back after a restart)" 'OK' } else { Write-Line "  no backup file for service $($m.From)" 'WARN' } }
                'task' { Register-ScheduledTask -Xml ([IO.File]::ReadAllText($m.To)) -TaskName ($m.From.Substring($m.From.LastIndexOf('\') + 1)) -TaskPath ($m.From.Substring(0, $m.From.LastIndexOf('\') + 1)) -Force -ErrorAction Stop | Out-Null; $back++; Write-Line "  restored scheduled task $($m.From)" 'OK' }
                'run' { $kp = $m.From -split '::', 2; New-ItemProperty -Path $kp[0] -Name $kp[1] -Value $m.To -PropertyType String -Force | Out-Null; $back++; Write-Line "  restored start-up entry $($kp[1])" 'OK' }
            }
        } catch { Write-Line "  could not restore $($m.From) ($($_.Exception.Message))" 'WARN' }
    }
    try {
        if (@([IO.Directory]::GetFileSystemEntries($last) | Where-Object { [IO.Path]::GetFileName($_) -ne 'manifest.json' }).Count -eq 0) { [IO.Directory]::Delete($last, $true) }
        else { [IO.File]::Move((Join-Path $last 'manifest.json'), (Join-Path $last 'manifest.restored.json')) }
    } catch {}
    Write-Line "Restore finished: $back item(s) put back. The program itself is not reinstalled." 'OK'
    exit 0
}

if ($AppPurge) {
    $q = Get-QuarantineRoot
    if (-not [IO.Directory]::Exists($q)) { Write-Line "Quarantine is already empty." 'OK'; exit 0 }
    $sz = [int64]((Get-TreeSize $q)[0])
    try { [IO.Directory]::Delete($q, $true); Write-Line ("Quarantine emptied: about {0:N0} MB deleted for good." -f ($sz / 1MB)) 'OK' } catch { Write-Line "Could not empty quarantine ($($_.Exception.Message))." 'WARN' }
    exit 0
}

if ($BiosInfo) {
    Write-Line "Reading what Windows can see of the BIOS (read-only)..." 'STEP'
    $bb = $null; $bios = $null; $cs = $null; $proc = $null
    try { $bb = Get-CimOnce Win32_BaseBoard -Stop | Select-Object -First 1 } catch {}
    try { $bios = Get-CimInstance Win32_BIOS -ErrorAction Stop | Select-Object -First 1 } catch {}
    try { $cs = Get-CimOnce Win32_ComputerSystem -Stop | Select-Object -First 1 } catch {}
    try { $proc = Get-CimOnce Win32_Processor -Stop | Select-Object -First 1 } catch {}

    $maker = "$($bb.Manufacturer)".Trim(); $model = "$($bb.Product)".Trim()
    $vendor = 'other'
    if ($maker -match 'ASUS') { $vendor = 'asus' } elseif ($maker -match 'Micro-Star|MSI') { $vendor = 'msi' } elseif ($maker -match 'Gigabyte|GIGA-BYTE') { $vendor = 'gigabyte' } elseif ($maker -match 'ASRock') { $vendor = 'asrock' }
    $prebuilt = "$($cs.Manufacturer)" -match 'Dell|Alienware|HP|Hewlett|Lenovo|Acer|Razer|Samsung|Microsoft|LG Electronics|Framework'
    if ($prebuilt -and $vendor -eq 'other') { $vendor = 'oem' }
    $short = $maker
    if ($vendor -eq 'asus') { $short = 'ASUS' } elseif ($vendor -eq 'msi') { $short = 'MSI' } elseif ($vendor -eq 'gigabyte') { $short = 'Gigabyte' } elseif ($vendor -eq 'asrock') { $short = 'ASRock' }
    $boardName = (("$short $model").Trim() -replace '=', '-'); if (-not $boardName) { $boardName = 'unknown' }
    Write-Output "@@HW@@board=$boardName"
    Write-Output "@@HW@@boardvendor=$vendor"
    $csp = $null; try { $csp = Get-CimInstance Win32_ComputerSystemProduct -ErrorAction Stop | Select-Object -First 1 } catch {}
    $isLaptop = Test-IsLaptop
    $hwOut = { param($k, $v) Write-Output ("@@HW@@{0}={1}" -f $k, (("$v").Trim() -replace '=', '-')) }
    & $hwOut 'bbmaker' $maker; & $hwOut 'bbproduct' $model; & $hwOut 'bbversion' $bb.Version
    & $hwOut 'sysmaker' $cs.Manufacturer; & $hwOut 'sysmodel' $cs.Model; & $hwOut 'sysversion' $csp.Version
    & $hwOut 'islaptop' ([int]$isLaptop)
    $serial = "$($bios.SerialNumber)".Trim()
    if ("$($cs.Manufacturer)" -match 'Dell|Alienware|^HP$|Hewlett|Lenovo' -and $serial -match '^[A-Za-z0-9]{5,20}$') { & $hwOut 'serial' $serial }
    Show-Check 'Motherboard' 'INFO' $boardName

    $biosDate = $null; try { $biosDate = [datetime]$bios.ReleaseDate } catch {}
    $biosVer = "$($bios.SMBIOSBIOSVersion)".Trim()
    Write-Output "@@HW@@biosver=$($biosVer -replace '=', '-')"
    if ($biosDate) {
        Write-Output "@@HW@@biosdate=$($biosDate.ToString('yyyy-MM-dd'))"
        $months = [int][math]::Floor(((Get-Date) - $biosDate).TotalDays / 30.44)
        $txt = "version $biosVer, released $($biosDate.ToString('d MMM yyyy')) ($months months old)"
        if ($months -ge 12) { Show-Check 'BIOS version' 'INFO' "$txt. Worth checking the board's support page for a newer one" }
        else { Show-Check 'BIOS version' 'PASS' $txt }
    } elseif ($biosVer) { Show-Check 'BIOS version' 'INFO' "version $biosVer" }

    $fw = 0; try { $fw = [int](Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control' -Name PEFirmwareType -ErrorAction Stop).PEFirmwareType } catch {}
    if ($fw -eq 2) { Write-Output "@@HW@@firmware=uefi"; Show-Check 'Firmware mode' 'PASS' 'UEFI' }
    elseif ($fw -eq 1) { Write-Output "@@HW@@firmware=legacy"; Show-Check 'Firmware mode' 'WARN' 'Legacy (CSM). Windows was installed the old way, so Secure Boot cannot be on. Do NOT just switch CSM off: the disk has to be converted to GPT first (mbr2gpt) or Windows will not boot' }

    $sb = $null; try { $sb = [int](Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\SecureBoot\State' -Name UEFISecureBootEnabled -ErrorAction Stop).UEFISecureBootEnabled } catch {}
    if ($sb -eq 1) { Show-Check 'Secure Boot' 'PASS' 'on' }
    elseif ($fw -eq 2) { Show-Check 'Secure Boot' 'WARN' 'off. VALORANT on Windows 11 needs it on. It is a BIOS switch (Boot or Security menu); this app never changes it' }

    try {
        $tpm = Get-CimInstance -Namespace 'root\cimv2\Security\MicrosoftTpm' -ClassName Win32_Tpm -ErrorAction Stop | Select-Object -First 1
        if ($tpm -and $tpm.IsEnabled_InitialValue) {
            $mf = "$($tpm.ManufacturerIdTxt)".Trim(); $kind = if ($mf -match 'AMD|INTC') { 'firmware TPM' } else { 'TPM' }
            if ($mf -match 'AMD' -and $biosDate -and $biosDate -lt [datetime]'2022-06-01') { Show-Check 'TPM' 'WARN' "AMD firmware TPM on a BIOS from before mid-2022. That combination has a known random-stutter bug; AMD fixed it in a BIOS update (AGESA 1.2.0.7)" }
            else { Show-Check 'TPM' 'PASS' "$kind on ($mf)" }
        } else { Show-Check 'TPM' 'WARN' 'not enabled. VALORANT on Windows 11 needs TPM 2.0 (BIOS: fTPM on AMD, PTT on Intel)' }
    } catch { Show-Check 'TPM' 'INFO' 'could not query' }

    try {
        $dimms = @(Get-CimOnce Win32_PhysicalMemory -Stop)
        if ($dimms.Count -gt 0) {
            $speed = [int]($dimms | Measure-Object -Property ConfiguredClockSpeed -Maximum).Maximum
            $rated = [int]($dimms | Measure-Object -Property Speed -Maximum).Maximum
            $type  = ($dimms | Select-Object -First 1).SMBIOSMemoryType
            $ddr = if ($type -eq 34) { 'DDR5' } elseif ($type -eq 26) { 'DDR4' } else { 'RAM' }
            $msg = "{0} x {1} at {2} MHz" -f $dimms.Count, $ddr, $speed
            if (($type -eq 34 -and $speed -le 4800) -or ($type -eq 26 -and $speed -le 2666)) { Write-Output "@@HW@@xmp=0"; Show-Check 'Memory profile' 'WARN' "${msg}: that is the default speed. XMP / EXPO is off, or the kit has no faster profile" }
            elseif ($rated -gt 0 -and $speed -gt 0 -and $speed -lt ($rated - 100)) { Write-Output "@@HW@@xmp=0"; Show-Check 'Memory profile' 'WARN' "$msg, but the sticks report $rated MHz. The profile looks off or only partly applied" }
            else { Write-Output "@@HW@@xmp=1"; Show-Check 'Memory profile' 'PASS' "$msg (a profile is active)" }
        }
    } catch {}

    try {
        $bg = Get-MainGpu
        if ($bg -and -not $bg.Integrated) {
            $rbs = Show-RebarChecks $bg
            if ($rbs.Known) { Write-Output "@@HW@@rebar=$([int]($rbs.Rebar -or $rbs.State -eq 'hidden'))" }
        }
    } catch {}

    if ($proc) {
        $cores = [int]$proc.NumberOfCores; $threads = [int]$proc.NumberOfLogicalProcessors; $name = "$($proc.Name)"
        $expect = 0
        if ($name -match '(79|99)50X') { $expect = 16 } elseif ($name -match '(79|99)00X') { $expect = 12 } elseif ($name -match '(78|98)00X3D|7700X|9700X|5800X') { $expect = 8 }
        if ($expect -gt 0 -and $cores -lt $expect) { Show-Check 'CPU cores' 'WARN' "$cores of $expect cores visible. A BIOS mode (Turbo Game Mode, X3D Turbo, legacy Game Mode) has cores switched off" }
        elseif ($name -match 'Ryzen' -and $threads -le $cores) { Show-Check 'CPU cores' 'INFO' "$cores cores, $threads threads: SMT is off in the BIOS (X3D Turbo and Turbo Game Mode do this)" }
        else { Show-Check 'CPU cores' 'PASS' "$cores cores, $threads threads" }

        $virt = $false; try { $virt = [bool]$proc.VirtualizationFirmwareEnabled -or [bool]$cs.HypervisorPresent } catch {}
        if ($virt) { Show-Check 'Virtualization' 'PASS' 'on (SVM / VT-x). Leave it: Memory integrity and some anti-cheat restrictions rely on it' }
        else { Show-Check 'Virtualization' 'INFO' 'off (SVM / VT-x). Fine for most players; needed for Memory integrity, WSL and Android emulators' }
    }

    try {
        $cp = Get-ItemProperty -Path 'HKLM:\HARDWARE\DESCRIPTION\System\CentralProcessor\0' -ErrorAction Stop
        if ("$($cp.Identifier)" -match 'Family 6 Model 183' -and $cp.'Update Revision') {
            $b = [byte[]]$cp.'Update Revision'; $rev = 0
            if ($b.Length -ge 8) { $rev = [BitConverter]::ToUInt32($b, 4) } elseif ($b.Length -ge 4) { $rev = [BitConverter]::ToUInt32($b, 0) }
            $hex = '0x{0:X}' -f $rev
            if ($rev -ge 0x12F) { Show-Check 'Intel microcode' 'PASS' "${hex}: has Intel's latest fix for the 13th/14th-gen instability" }
            elseif ($rev -ge 0x12B) { Show-Check 'Intel microcode' 'INFO' "${hex}: has the main instability fix. A newer BIOS carries 0x12F, which covers one more case" }
            elseif ($rev -gt 0) { Show-Check 'Intel microcode' 'WARN' "${hex}: older than Intel's fix for 13th/14th-gen instability (0x12B, then 0x12F). Update the BIOS and load the Intel Default Settings profile" }
        }
    } catch {}

    Write-Line "BIOS read-out finished. Nothing was changed." 'OK'
    exit 0
}
if ($RebootFirmware) {
    Write-Line "Asking Windows to restart into the BIOS setup..." 'STEP'
    $code = 1
    try { & shutdown.exe /r /fw /t 5 2>$null | Out-Null; $code = $LASTEXITCODE } catch {}
    if ($code -ne 0) { Start-Sleep -Milliseconds 800; try { & shutdown.exe /r /fw /t 5 2>$null | Out-Null; $code = $LASTEXITCODE } catch {} }
    if ($code -eq 0) { Write-Line "Restarting in 5 seconds, straight into the BIOS setup. To cancel: shutdown /a" 'OK' }
    else { Write-Line "This PC's firmware does not accept that request from Windows. Restart normally and tap Del or F2 as soon as the screen lights up." 'WARN' }
    exit 0
}
if ($PingTest) {
    Write-Line "Connection test: 25 pings each to your router and two internet hosts (about 10 seconds). Nothing is changed." 'STEP'
    $gw = $null
    try { $gw = "$(@(Get-NetRoute -DestinationPrefix '0.0.0.0/0' -ErrorAction Stop | Sort-Object RouteMetric | Select-Object -First 1)[0].NextHop)" } catch {}
    $targets = [ordered]@{}
    if ($gw -and $gw -ne '0.0.0.0') { $targets["Your router  $gw"] = $gw }
    $targets['Cloudflare   1.1.1.1'] = '1.1.1.1'; $targets['Google       8.8.8.8'] = '8.8.8.8'
    $pinger = New-Object System.Net.NetworkInformation.Ping
    $stats = @()
    foreach ($label in $targets.Keys) {
        $times = @(); $lost = 0
        for ($i = 0; $i -lt 25; $i++) {
            try { $r = $pinger.Send($targets[$label], 1000); if ("$($r.Status)" -eq 'Success') { $times += [double]$r.RoundtripTime } else { $lost++ } } catch { $lost++ }
            Start-Sleep -Milliseconds 80
        }
        if ($times.Count -eq 0) { Write-Line ("  {0,-24} no reply (25/25 lost)" -f $label) 'WARN'; $stats += [pscustomobject]@{ Router = ($targets[$label] -eq $gw); Lost = 25; Avg = 0; Max = 0; Jitter = 0; Dead = $true }; continue }
        $avg = ($times | Measure-Object -Average).Average; $max = ($times | Measure-Object -Maximum).Maximum; $min = ($times | Measure-Object -Minimum).Minimum
        $jit = 0.0; if ($times.Count -gt 1) { $d = 0.0; for ($i = 1; $i -lt $times.Count; $i++) { $d += [math]::Abs($times[$i] - $times[$i - 1]) }; $jit = $d / ($times.Count - 1) }
        $lvl = 'INFO'; if ($lost -gt 0 -or $jit -ge 8) { $lvl = 'WARN' }
        Write-Line ("  {0,-24} avg {1,4:N0} ms   best {2,3:N0}   worst {3,4:N0}   jitter {4,4:N1} ms   lost {5}/25" -f $label, $avg, $min, $max, $jit, $lost) $lvl
        $stats += [pscustomobject]@{ Router = ($targets[$label] -eq $gw); Lost = $lost; Avg = $avg; Max = $max; Jitter = $jit; Dead = $false }
    }
    $rt = @($stats | Where-Object { $_.Router })[0]; $net = @($stats | Where-Object { -not $_.Router -and -not $_.Dead })
    if ($net.Count -eq 0) { Write-Line "No internet host answered. Either you're offline or pings are blocked on this network." 'WARN' }
    elseif ($rt -and -not $rt.Dead -and ($rt.Lost -gt 0 -or $rt.Jitter -ge 5 -or $rt.Max -ge 30)) { Write-Line "The trouble starts before the internet: packets to your own router are late or lost. That is Wi-Fi, the cable, or the router itself, and no Windows tweak fixes it. Go wired or swap the cable." 'WARN' }
    elseif (@($net | Where-Object { $_.Lost -gt 0 -or $_.Jitter -ge 8 }).Count -gt 0) { Write-Line "Your side of the router is clean; the loss or jitter is on the line beyond it (ISP or a busy connection). Check nothing is downloading, then it's one for the provider." 'WARN' }
    else { Write-Line "Clean: no loss and steady timing. If a game still feels laggy the cause is its server or route, not this PC or your home network." 'OK' }
    exit 0
}
if ($Repair) {
    Write-Line "Repairing Windows system files. Usually 10 to 20 minutes; leave it running." 'STEP'
    function Invoke-Waited { param([string]$Exe,[string]$ArgLine,[string]$What,[switch]$UnicodeOut)
        $tmp = Join-Path $env:TEMP ("eh-repair-" + [guid]::NewGuid().ToString('N') + ".txt")
        $code = -1; $tail = @()
        try {
            $p = Start-Process -FilePath $Exe -ArgumentList $ArgLine -NoNewWindow -PassThru -RedirectStandardOutput $tmp -ErrorAction Stop
            $sw = [Diagnostics.Stopwatch]::StartNew(); $next = 60
            while (-not $p.HasExited) { Start-Sleep -Seconds 2; if ($sw.Elapsed.TotalSeconds -ge $next) { Write-Line ("  {0}: still working ({1:N0} min)..." -f $What, [math]::Floor($sw.Elapsed.TotalMinutes)) 'INFO'; $next += 60 } }
            $code = $p.ExitCode
            $enc = if ($UnicodeOut) { 'Unicode' } else { 'Default' }
            $tail = @(Get-Content -Path $tmp -Encoding $enc -ErrorAction SilentlyContinue | ForEach-Object { "$_".Trim() } | Where-Object { $_ -and $_ -notmatch '%' -and $_ -notmatch '^\[=' } | Select-Object -Last 3)
        } catch { Write-Line "  $What could not start ($($_.Exception.Message))." 'WARN' }
        Remove-Item -Path $tmp -Force -ErrorAction SilentlyContinue
        [pscustomobject]@{ Code = $code; Tail = $tail }
    }
    Write-Line "Step 1 of 2: DISM checks the component store and downloads clean copies of anything damaged." 'INFO'
    $r1 = Invoke-Waited -Exe 'dism.exe' -ArgLine '/Online /Cleanup-Image /RestoreHealth' -What 'DISM'
    if ($r1.Code -eq 0) { Write-Line "DISM finished: the component store is healthy." 'OK' }
    elseif ($r1.Code -ne -1) { Write-Line ("DISM ended with code 0x{0:X}. Details: $env:SystemRoot\Logs\DISM\dism.log" -f $r1.Code) 'WARN' }
    Write-Line "Step 2 of 2: System File Checker verifies every protected Windows file." 'INFO'
    $r2 = Invoke-Waited -Exe 'sfc.exe' -ArgLine '/scannow' -What 'SFC' -UnicodeOut
    foreach ($l in $r2.Tail) { Write-Line "  $l" 'INFO' }
    if ($r2.Code -ne -1) { Write-Line "Repair finished. If SFC says it fixed files, restart the PC. Full detail: $env:SystemRoot\Logs\CBS\CBS.log" 'OK' }
    exit 0
}
if ($NetReset) {
    Write-Line "Resetting the Windows network stack..." 'STEP'
    try { & netsh.exe winsock reset | Out-Null; Write-Line "Winsock catalogue reset." 'OK' } catch { Write-Line "Winsock reset failed." 'WARN' }
    try { & netsh.exe int ip reset | Out-Null; Write-Line "TCP/IP settings reset to Windows defaults." 'OK' } catch { Write-Line "TCP/IP reset failed." 'WARN' }
    try { & ipconfig.exe /flushdns | Out-Null } catch {}
    Write-Line "Restart the PC to finish. A manually set IP address or DNS server is gone, and so are this app's Network-page tweaks: scan after the restart and re-apply the ones you want." 'WARN'
    exit 0
}
if ($BigFiles) {
    $root = "$env:SystemDrive\"
    if ($env:EVENTHORIZON_CLEANROOT) { $root = $env:EVENTHORIZON_CLEANROOT }
    Write-Line "Looking for the biggest files on $root (read-only, can take a minute)..." 'STEP'
    $skip = @('Windows','Program Files','Program Files (x86)','ProgramData','$Recycle.Bin','System Volume Information','Recovery','$WinREAgent','Windows.old','$Windows.~BT','$Windows.~WS','PerfLogs','Config.Msi')
    $min = 250MB; if ($env:EVENTHORIZON_BIGMIN) { $min = [int64]$env:EVENTHORIZON_BIGMIN }
    $found = New-Object System.Collections.Generic.List[object]
    $stack = New-Object System.Collections.Generic.Stack[string]
    try { foreach ($d in [IO.Directory]::GetDirectories($root)) { if ($skip -notcontains [IO.Path]::GetFileName($d)) { $stack.Push($d) } } } catch {}
    try { foreach ($f in (New-Object IO.DirectoryInfo $root).GetFiles()) { if ($f.Length -ge $min -and $f.Name -notmatch '^(pagefile|hiberfil|swapfile)\.sys$|^DumpStack') { $found.Add([pscustomobject]@{ Bytes = $f.Length; Path = $f.FullName }) } } } catch {}
    $dirs = 0
    while ($stack.Count -gt 0) {
        $dir = $stack.Pop(); $dirs++
        try {
            $di = New-Object IO.DirectoryInfo $dir
            if ($di.Attributes -band [IO.FileAttributes]::ReparsePoint) { continue }      # never follow links
            foreach ($f in $di.EnumerateFiles()) { if ($f.Length -ge $min) { $found.Add([pscustomobject]@{ Bytes = $f.Length; Path = $f.FullName }) } }
            foreach ($s in $di.EnumerateDirectories()) { if (-not ($s.Attributes -band [IO.FileAttributes]::ReparsePoint)) { $stack.Push($s.FullName) } }
        } catch {}
    }
    $top = @($found | Sort-Object Bytes -Descending | Select-Object -First 30)
    foreach ($f in $top) { Write-Output ("@@BIG@@{0}|{1}" -f $f.Bytes, $f.Path) }
    $sum = 0; foreach ($f in $top) { $sum += $f.Bytes }
    if ($top.Count -eq 0) { Write-Line ("Nothing over {0:N0} MB outside Windows and installed programs ({1:N0} folders checked)." -f ($min / 1MB), $dirs) 'OK' }
    else { Write-Line ("Biggest files: {0} listed, {1:N1} GB between them ({2:N0} folders checked). Nothing was changed." -f $top.Count, ($sum / 1GB), $dirs) 'OK' }
    exit 0
}
if ($DnsTest) {
    Write-Line "DNS speed test: 5 lookups against each resolver. Nothing is changed." 'STEP'
    $servers = [ordered]@{ 'Cloudflare  1.1.1.1' = '1.1.1.1'; 'Google      8.8.8.8' = '8.8.8.8'; 'Quad9       9.9.9.9' = '9.9.9.9'; 'AdGuard     94.140.14.14' = '94.140.14.14' }
    $mine = $null
    try { $mine = @(Get-DnsClientServerAddress -AddressFamily IPv4 -ErrorAction Stop | ForEach-Object { $_.ServerAddresses } | Where-Object { $_ } | Select-Object -Unique)[0] } catch {}
    if ($mine -and ($servers.Values -notcontains $mine)) { $servers["Yours now   $mine"] = $mine }
    $names = 'riotgames.com','steampowered.com','epicgames.com','discord.com','microsoft.com'
    $results = @()
    foreach ($label in $servers.Keys) {
        $ip = $servers[$label]; $times = @()
        foreach ($n in $names) {
            try { $times += (Measure-Command { Resolve-DnsName -Name $n -Server $ip -Type A -DnsOnly -NoHostsFile -ErrorAction Stop | Out-Null }).TotalMilliseconds } catch {}
        }
        if ($times.Count -eq 0) { Write-Line ("  {0,-26} no answer" -f $label) 'WARN'; continue }
        $sorted = @($times | Sort-Object); $median = $sorted[[int][math]::Floor(($sorted.Count - 1) / 2)]
        $results += [pscustomobject]@{ Label = $label; Ip = $ip; Ms = [math]::Round($median, 1); Ok = $times.Count }
    }
    foreach ($r in @($results | Sort-Object Ms)) {
        $mark = ''; if ($mine -and $r.Ip -eq $mine) { $mark = '   <- in use' }
        Write-Line ("  {0,-26} {1,6} ms  ({2}/{3} answered){4}" -f $r.Label, $r.Ms, $r.Ok, $names.Count, $mark) 'INFO'
    }
    $best = @($results | Sort-Object Ms)[0]
    if ($best) { Write-Line ("Fastest from here: {0} at {1} ms. Pick it on the Network page if you like." -f ($best.Label -replace '\s{2,}', ' '), $best.Ms) 'OK' }
    Write-Line "DNS speed is how fast names are looked up when something connects. It does not change your in-game ping." 'INFO'
    exit 0
}

if ($Trim) {
    Write-Line "SSD TRIM: telling each drive which blocks are free (read-only for your files)" 'STEP'
    $vols = @()
    try { $vols = @(Get-Volume -ErrorAction Stop | Where-Object { $_.DriveLetter -and "$($_.DriveType)" -eq 'Fixed' }) } catch {}
    if ($vols.Count -eq 0) { Write-Line "No fixed drives found." 'INFO' }
    foreach ($v in $vols) {
        if ($DryRun) { Write-Line "TRIM would run on $($v.DriveLetter):" 'DRY'; continue }
        try { Optimize-Volume -DriveLetter $v.DriveLetter -ReTrim -ErrorAction Stop; Write-Line "TRIM $($v.DriveLetter): done" 'OK' }
        catch { Write-Line "TRIM $($v.DriveLetter): skipped (not an SSD, or the drive does not support it)" 'INFO' }
    }
    Write-Line "TRIM finished. Windows normally does this weekly; run it by hand if you turned Automatic Maintenance off." 'OK'
    exit 0
}

if ($ShaderCache) {
    Write-Line "Shader caches: clearing (games rebuild them on next launch)" 'STEP'
    $freed = 0L
    $dirs = @("$env:LOCALAPPDATA\D3DSCache", "$env:LOCALAPPDATA\NVIDIA\DXCache", "$env:LOCALAPPDATA\NVIDIA\GLCache",
              "$env:LOCALAPPDATA\NVIDIA Corporation\NV_Cache", "$env:ProgramData\NVIDIA Corporation\NV_Cache",
              "$env:LOCALAPPDATA\AMD\DxCache", "$env:LOCALAPPDATA\AMD\DxcCache", "$env:LOCALAPPDATA\AMD\VkCache",
              "$env:LOCALAPPDATA\AMD\OglCache", "$env:LOCALAPPDATA\AMD\GLCache", "$env:LOCALAPPDATA\Intel\ShaderCache")
    $found = 0
    foreach ($dir in $dirs) {
        if (-not $dir -or $dir.StartsWith('\') -or -not (Test-Path -LiteralPath $dir)) { continue }
        $found++
        try {
            $before = (Get-ChildItem -LiteralPath $dir -Recurse -Force -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum).Sum
            if ($DryRun) { Write-Line "CLEAN would clear $dir (~$([math]::Round(($before/1MB),1)) MB)" 'DRY'; continue }
            Get-ChildItem -LiteralPath $dir -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
            $after = (Get-ChildItem -LiteralPath $dir -Recurse -Force -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum).Sum
            $freed += [math]::Max(0, ($before - $after))
            Write-Line "CLEAN cleared $dir" 'OK'
        } catch { Write-Line "CLEAN skipped $dir (in use)" 'INFO' }
    }
    if ($found -eq 0) { Write-Line "No shader cache folders found." 'INFO' }
    Write-Line ("Shader caches cleared: about {0:N0} MB. Files a running game or the driver had open were left alone. Expect one slower first launch per game while shaders rebuild." -f ($freed/1MB)) 'OK'
    exit 0
}

# App lists: used by bloat removal and by the scan (which must look at the whole list, not a sample).
$Protected = @(
    'Microsoft.WindowsStore','Microsoft.StorePurchaseApp','Microsoft.DesktopAppInstaller',
    'Microsoft.GamingApp','Microsoft.GamingServices','Microsoft.XboxIdentityProvider','Microsoft.Xbox.TCUI',
    'Microsoft.VCLibs','Microsoft.UI.Xaml','Microsoft.NET.Native','Microsoft.WindowsAppRuntime',
    'Microsoft.WindowsTerminal','Microsoft.SecHealthUI','Microsoft.Windows.Photos',
    'Microsoft.WindowsNotepad','Microsoft.ScreenSketch','Microsoft.Paint','Microsoft.WindowsCalculator',
    'MicrosoftWindows.Client.CBS','MicrosoftWindows.Client.Core',
    'Microsoft.HEIFImageExtension','Microsoft.HEVCVideoExtension','Microsoft.WebpImageExtension',
    'Microsoft.VP9VideoExtensions','Microsoft.AV1VideoExtension','Microsoft.WebMediaExtensions','Microsoft.RawImageExtension'
)

$Bloat = @(
    'Microsoft.XboxGamingOverlay',          # the Game Bar itself
    'Microsoft.XboxGameOverlay',
    'Microsoft.XboxSpeechToTextOverlay',
    'Microsoft.549981C3F5F10',              # Cortana
    'Microsoft.Windows.Copilot','Microsoft.Copilot',
    'Microsoft.Windows.Ai.Copilot.Provider',
    'Microsoft.MicrosoftOfficeHub',
    'Microsoft.MicrosoftSolitaireCollection',
    'Microsoft.BingNews','Microsoft.BingWeather','Microsoft.BingSearch',
    'Microsoft.GetHelp','Microsoft.Getstarted',
    'Microsoft.WindowsFeedbackHub',
    'Microsoft.WindowsMaps',
    'Microsoft.WindowsAlarms',
    'Microsoft.WindowsSoundRecorder',
    'Microsoft.WindowsCamera',
    'Microsoft.People',
    'Microsoft.Todos',
    'Microsoft.PowerAutomateDesktop',
    'Microsoft.MicrosoftStickyNotes',
    'Microsoft.ZuneMusic','Microsoft.ZuneVideo',
    'Microsoft.MixedReality.Portal',
    'Microsoft.Microsoft3DViewer',
    'Microsoft.Office.OneNote',
    'Microsoft.MicrosoftJournal',
    'Microsoft.Whiteboard',
    'Microsoft.Clipchamp','Clipchamp.Clipchamp',
    'MicrosoftCorporationII.QuickAssist',
    'MicrosoftCorporationII.MicrosoftFamily',
    'Microsoft.Windows.DevHome',
    'Microsoft.OutlookForWindows',
    'Microsoft.M365Companions',             # People / Files / Calendar companions: start with Windows, retired by Microsoft in Dec 2026
    'Microsoft.windowscommunicationsapps',  # legacy Mail and Calendar
    'Microsoft.Windows.Teams','MicrosoftTeams','MSTeams',
    'Microsoft.YourPhone',                  # Phone Link
    'MicrosoftWindows.CrossDevice',         # Phone Link's Explorer/Start hooks
    'Microsoft.StartExperiencesApp',        # widgets feed
    'Microsoft.WidgetsPlatformRuntime',
    'MicrosoftWindows.Client.WebExperience' # Widgets
)

$script:SvcInfo = @{
    'TrkWks' = 'safe|Keeps shortcuts pointing at files moved between network drives'
    'PcaSvc' = 'safe|Program Compatibility Assistant: the "did this install correctly?" prompts'
    'DusmSvc' = 'safe|Data-usage figures in Settings'
    'SEMgrSvc' = 'safe|Payments and NFC'
    'MapsBroker' = 'safe|Offline maps downloads'
    'RetailDemo' = 'safe|Shop demo mode'
    'WalletService' = 'safe|Wallet'
    'PhoneSvc' = 'safe|Phone call state for phone-linking apps'
    'Fax' = 'safe|Fax'
    'AJRouter' = 'safe|AllJoyn smart-home device routing'
    'WMPNetworkSvc' = 'safe|Windows Media Player library sharing'
    'WerSvc' = 'safe|Sends crash reports to Microsoft'
    'DiagTrack' = 'safe|Telemetry upload'
    'dmwappushservice' = 'safe|Telemetry message routing'
    'diagnosticshub.standardcollector.service' = 'safe|Diagnostics Hub collector (developer profiling)'
    'TapiSrv' = 'safe|Telephony for dial-up modems'
    'NcdAutoSetup' = 'safe|Auto-installs printers and devices it finds on the network'
    'MessagingService' = 'safe|Text messaging for old Store apps'
    'WpcMonSvc' = 'safe|Parental controls'
    'ALG' = 'safe|Legacy connection-sharing helper'
    'tzautoupdate' = 'safe|Automatic time zone'
    'SensorService' = 'safe|Rotation and light sensors'
    'SensrSvc' = 'safe|Sensor monitoring'
    'SensorDataService' = 'safe|Sensor data'
    'GraphicsPerfSvc' = 'safe|Graphics performance monitor'
    'wisvc' = 'safe|Windows Insider programme (only matters on Insider builds)'
    'DsSvc' = 'safe|Data sharing between apps'
    'diagsvc' = 'safe|Diagnostic execution for troubleshooters'
    'TroubleshootingSvc' = 'safe|Recommended troubleshooting'
    'wercplsupport' = 'safe|Problem reports control panel'
    'SmsRouter' = 'safe|SMS routing'
    'SharedRealitySvc' = 'safe|Mixed reality'; 'MixedRealityOpenXRSvc' = 'safe|Mixed reality'; 'perceptionsimulation' = 'safe|Mixed reality simulation'; 'spectrum' = 'safe|Mixed reality'; 'VacSvc' = 'safe|Mixed reality audio'
    'AssignedAccessManagerSvc' = 'safe|Kiosk mode'
    'NaturalAuthentication' = 'safe|Dynamic lock from a paired phone'
    'lltdsvc' = 'safe|Draws the old network map'
    'NcaSvc' = 'safe|DirectAccess status for company networks'
    'PeerDistSvc' = 'safe|BranchCache for company networks'
    'CscService' = 'safe|Offline Files'
    'workfolderssvc' = 'safe|Work Folders sync for company file servers'
    'EntAppSvc' = 'safe|Enterprise app management'
    'AxInstSV' = 'safe|ActiveX installer for Internet Explorer'
    'autotimesvc' = 'safe|Clock setting from a mobile network'
    'wlpasvc' = 'safe|eSIM profiles'
    'SNMPTrap' = 'safe|SNMP trap messages for network monitoring'
    'RpcLocator' = 'safe|Legacy RPC name service'
    'lfsvc' = 'opt|Location. Apps and Windows can no longer find where you are'
    'SCardSvr' = 'opt|Smart cards. Card-reader logins stop working (USB security keys are not affected)'
    'ScDeviceEnum' = 'opt|Smart card readers'
    'CertPropSvc' = 'opt|Smart card certificates'
    'SCPolicySvc' = 'opt|Smart card removal policy'
    'WbioSrvc' = 'opt|Windows Hello fingerprint and face sign-in'
    'stisvc' = 'opt|Scanners and older cameras'
    'Spooler' = 'opt|Printing'
    'PrintNotify' = 'opt|Printer notifications'
    'bthserv' = 'opt|Bluetooth'
    'BTAGService' = 'opt|Bluetooth headsets (calls)'
    'BthAvctpSvc' = 'opt|Bluetooth audio and media buttons'
    'BluetoothUserService' = 'opt|Bluetooth (your account)'
    'WlanSvc' = 'opt|Wi-Fi'
    'wcncsvc' = 'opt|Wi-Fi set-up by WPS button'
    'WwanSvc' = 'opt|Mobile broadband (SIM card modems)'
    'RmSvc' = 'opt|Radio management: the airplane-mode switch'
    'RasMan' = 'opt|VPN and dial-up. Windows'' built-in VPN and some VPN apps stop working'
    'SstpSvc' = 'opt|SSTP VPN'
    'LanmanServer' = 'opt|Sharing this PC''s folders and printers with other PCs'
    'LanmanWorkstation' = 'opt|Opening shared folders on other PCs or a NAS'
    'lmhosts' = 'opt|NetBIOS name lookups for old network shares'
    'SSDPSRV' = 'opt|Network discovery (finding devices on the local network)'
    'upnphost' = 'opt|UPnP device hosting'
    'FDResPub' = 'opt|Makes this PC visible on the network'
    'fdPHost' = 'opt|Network discovery host'
    'iphlpsvc' = 'opt|IPv6 tunnelling (Teredo). Xbox party chat and some peer-to-peer games use it'
    'WSearch' = 'opt|Search indexing. Start and File Explorer searches get slower'
    'SysMain' = 'opt|Preloading (Superfetch) and memory compression'
    'CDPSvc' = 'opt|Nearby sharing, Phone Link and cross-device features'
    'CDPUserSvc' = 'opt|Nearby sharing, Phone Link and cross-device features (your account)'
    'OneSyncSvc' = 'opt|Mail, Calendar and People sync'
    'UnistoreSvc' = 'opt|Contact and calendar storage for Mail and People'
    'UserDataSvc' = 'opt|Contact and calendar access for apps'
    'PimIndexMaintenanceSvc' = 'opt|Contact search indexing'
    'WpnService' = 'opt|Push notifications for Store apps'
    'WpnUserService' = 'opt|Push notifications for Store apps (your account)'
    'NPSMSvc' = 'opt|Media controls in the volume flyout and on the lock screen'
    'cbdhsvc' = 'opt|Clipboard history (Win+V)'
    'DevicesFlowUserSvc' = 'opt|The Cast / connect-to-device picker'
    'DevicePickerUserSvc' = 'opt|Device picker for casting'
    'BcastDVRUserService' = 'opt|Game Bar recording and broadcasting'
    'CaptureService' = 'opt|Screen capture for apps that record the screen'
    'DisplayEnhancementService' = 'opt|Automatic brightness and display colour management'
    'hidserv' = 'opt|Media keys, volume wheels and extra buttons on many keyboards and headsets'
    'SharedAccess' = 'opt|Internet connection sharing, and the network of WSL and Hyper-V virtual machines'
    'icssvc' = 'opt|Mobile hotspot'
    'TermService' = 'opt|Remote Desktop into this PC'
    'SessionEnv' = 'opt|Remote Desktop configuration'
    'UmRdpService' = 'opt|Remote Desktop device redirection'
    'RemoteRegistry' = 'opt|Remote registry editing'
    'WinRM' = 'opt|Windows Remote Management'
    'Wecsvc' = 'opt|Event log forwarding'
    'TabletInputService' = 'opt|Touch keyboard and handwriting panel'
    'vgc' = 'keep|Riot Vanguard'; 'vgk' = 'keep|Riot Vanguard'
    'wuauserv' = 'keep|Windows Update'; 'UsoSvc' = 'keep|Windows Update'; 'DoSvc' = 'keep|Windows Update downloads'; 'BITS' = 'keep|Windows Update downloads'; 'WaaSMedicSvc' = 'keep|Windows Update'
    'XblAuthManager' = 'keep|Xbox sign-in'; 'XblGameSave' = 'keep|Xbox saves'; 'XboxNetApiSvc' = 'keep|Xbox networking'; 'XboxGipSvc' = 'keep|Xbox accessories'; 'GamingServices' = 'keep|Xbox / Game Pass games'; 'GamingServicesNet' = 'keep|Xbox / Game Pass games'; 'GameInputSvc' = 'keep|Controller and input for games'
    'AppXSvc' = 'keep|Microsoft Store apps'; 'ClipSVC' = 'keep|Microsoft Store licences'; 'InstallService' = 'keep|Microsoft Store installs'; 'LicenseManager' = 'keep|Microsoft Store licences'; 'StorSvc' = 'keep|Storage for Store installs'; 'TokenBroker' = 'keep|Account sign-in'; 'wlidsvc' = 'keep|Microsoft account sign-in'
    'WinDefend' = 'keep|Antivirus. It has its own switch on the Advanced page'; 'WdNisSvc' = 'keep|Antivirus network inspection'; 'SecurityHealthService' = 'keep|Windows Security'; 'wscsvc' = 'keep|Security Center'; 'mpssvc' = 'keep|Firewall'; 'BFE' = 'keep|Firewall engine'; 'webthreatdefsvc' = 'keep|Phishing protection'; 'SgrmBroker' = 'keep|System Guard'; 'MDCoreSvc' = 'keep|Antivirus core'
    'IKEEXT' = 'keep|Xbox networking (party chat, multiplayer) and IPsec VPN'
    'Audiosrv' = 'keep|Sound'; 'AudioEndpointBuilder' = 'keep|Sound devices'
    'TextInputManagementService' = 'keep|Typing in Start, search and Store apps'; 'camsvc' = 'keep|Microphone and camera permissions'; 'NgcSvc' = 'keep|PIN sign-in'; 'NgcCtnrSvc' = 'keep|PIN sign-in'
    'whesvc' = 'opt|Windows health checks and Adaptive Energy Saver (battery PCs)'
    'ShellHWDetection' = 'opt|AutoPlay when a drive or disc is inserted'
    'DPS' = 'opt|Windows troubleshooters and network problem detection'
    'WdiServiceHost' = 'opt|Windows troubleshooters (diagnostic host)'
    'WdiSystemHost' = 'opt|Windows troubleshooters (diagnostic host)'
    'MidiSrv' = 'opt|MIDI instruments and controllers'
    'DeviceAssociationService' = 'keep|Pairing Bluetooth and wireless devices'
    'NcbService' = 'keep|Network connections for Store apps'
    'W32Time' = 'keep|Clock synchronisation'
}
function Get-SvcVerdict { param([string]$Name, [string]$Path)
    $base = $Name -replace '_[0-9a-fA-F]{4,8}$', ''
    if ($script:SvcInfo.ContainsKey($base)) { $v = $script:SvcInfo[$base] -split '\|', 2; return @($(if ($script:NeverTouch -contains $base) { 'keep' } else { $v[0] }), $v[1], $base) }
    $exe = ''; if ("$Path" -match '^\s*"([^"]+)"') { $exe = $Matches[1] } elseif ("$Path" -match '^\s*(\S+)') { $exe = $Matches[1] }
    $thirdParty = $exe -and ($exe -notmatch '(?i)\\Windows\\(System32|SysWOW64|servicing|WinSxS|Microsoft\.NET)\\') -and ($exe -notmatch '(?i)\\(WindowsApps|Windows Defender|Microsoft\\Edge)')
    if ($thirdParty) {
        if ($base -match '(?i)^(EasyAntiCheat|BEService|BEDaisy|FACEIT|ESEADriver|PnkBstr|xhunter|vanguard|atvi-|EAAntiCheat|mhyprot)') { return @('keep', 'Anti-cheat', $base) }
        if ($base -match '(?i)^(NVDisplay\.Container|AMD External Events|igfxCUIService|igccservice|IntelAudio|RtkAudio|Realtek|AMD Crash|amdfendr|AmdPPM)') { return @('keep', 'Graphics or audio driver service', $base) }
        $co = ''; try { if ([IO.File]::Exists($exe)) { $co = "$([Diagnostics.FileVersionInfo]::GetVersionInfo($exe).CompanyName)".Trim() } } catch {}
        return @('third', $(if ($co) { "Installed by $co. Turn it off only if you know what it is for; uninstalling the program is cleaner" } else { 'Installed by a program, not Windows. Turn it off only if you know what it is for' }), $base)
    }
    return @('keep', 'Windows service, left alone', $base)
}
$script:SvcUse = @{}
function Get-SvcInUse([string]$Base) {
    $kind = switch -Regex ($Base) { '^SharedAccess$' { 'vm' } '^LanmanWorkstation$' { 'drive' } '^(bthserv|BTAGService|BthAvctpSvc|BluetoothUserService)$' { 'bt' } '^(Spooler|PrintNotify)$' { 'print' } '^LanmanServer$' { 'share' } '^(RasMan|SstpSvc)$' { 'vpn' } '^(TermService|SessionEnv|UmRdpService)$' { 'rdp' } '^WbioSrvc$' { 'hello' } default { '' } }
    if (-not $kind) { return '' }
    if ($script:SvcUse.ContainsKey($kind)) { return $script:SvcUse[$kind] }
    $why = ''
    try {
        switch ($kind) {
            'vm'    { $vm = @(Get-CimInstance Win32_Service -ErrorAction Stop | Where-Object { "$($_.State)" -eq 'Running' -and "$($_.Name)" -match '^(vmcompute|vmms|hns|WSLService|LxssManager|com\.docker\.service)$' }); if ($vm.Count -gt 0) { $why = 'WSL, Hyper-V or another virtual machine on this PC gets its network through it' } }
            'drive' { if (@(Get-RegSubKeyNames 'HKCU:\Network').Count -gt 0) { $why = 'a network drive is mapped on this PC' } }
            'bt'    { $n = @(Get-RegSubKeyNames 'HKLM:\SYSTEM\CurrentControlSet\Services\BTHPORT\Parameters\Devices').Count; if ($n -gt 0) { $why = "$n Bluetooth device$(if ($n -eq 1) { ' is' } else { 's are' }) paired" } }
            'print' { $pr = @(Get-Printer -ErrorAction Stop | Where-Object { "$($_.Name) $($_.DriverName)" -notmatch '(?i)Microsoft (Print to PDF|XPS)|Fax|OneNote|Send to' }); if ($pr.Count -gt 0) { $why = "a printer is set up ($($pr[0].Name))" } }
            'share' { if (@(Get-SmbShare -ErrorAction Stop | Where-Object { -not $_.Special }).Count -gt 0) { $why = 'this PC shares a folder or a printer' } }
            'vpn'   { foreach ($f in "$env:ProgramData\Microsoft\Network\Connections\Pbk\rasphone.pbk", "$env:APPDATA\Microsoft\Network\Connections\Pbk\rasphone.pbk") { if ((Test-Path $f) -and (Get-Item -Path $f -Force -ErrorAction Stop).Length -gt 0) { $why = 'a Windows VPN connection is set up' } } }
            'rdp'   { if ("$env:SESSIONNAME" -like 'RDP-*') { $why = 'you are connected over Remote Desktop right now' } }
            'hello' { if (@(Get-CimInstance Win32_PnPEntity -Filter "PNPClass='Biometric'" -ErrorAction Stop | Where-Object { $_.Present -ne $false }).Count -gt 0) { $why = 'this PC has a fingerprint reader or face camera' } }
        }
    } catch { $why = '' }
    $script:SvcUse[$kind] = $why
    return $why
}
$script:SvcFriendly = @{ cbdhsvc = 'Clipboard history (your account)'; WpnUserService = 'Push notifications (your account)'; BluetoothUserService = 'Bluetooth (your account)'; CDPUserSvc = 'Connected devices (your account)'
    OneSyncSvc = 'Mail and calendar sync (your account)'; UnistoreSvc = 'Contact storage (your account)'; UserDataSvc = 'Contact access (your account)'; PimIndexMaintenanceSvc = 'Contact search (your account)'
    NPSMSvc = 'Media controls (your account)'; DevicesFlowUserSvc = 'Cast and connect (your account)'; DevicePickerUserSvc = 'Device picker (your account)'; BcastDVRUserService = 'Game Bar recording (your account)'
    CaptureService = 'Screen capture (your account)'; UdkUserSvc = 'Windows shell components (your account)'; AarSvc = 'Voice assistant (your account)'; webthreatdefusersvc = 'Phishing protection (your account)'; PrintWorkflowUserSvc = 'Print workflow (your account)'; ConsentUxUserSvc = 'Consent prompts (your account)'; CredentialEnrollmentManagerUserSvc = 'Credential enrolment (your account)'; DeviceAssociationBrokerSvc = 'Device pairing broker (your account)'; P9RdrService = 'WSL file access (your account)' }
function Test-WifiInUse { try { return [bool](Get-NetAdapter -Physical -ErrorAction Stop | Where-Object { $_.Status -eq 'Up' -and "$($_.PhysicalMediaType)$($_.MediaType)" -match '802\.11|Wireless|Wi-?Fi' }) } catch { return $false } }

# Unused services off. An optional one goes only when its feature is provably unused here; a check that cannot be
# made counts as "in use".
function Get-SvcTrimPlan {
    $root = 'HKLM:\SYSTEM\CurrentControlSet\Services'
    $want = New-Object System.Collections.Generic.List[object]
    $put = { param([string[]]$Names, [string]$Why) foreach ($x in $Names) { $want.Add(@($x, $Why)) } }
    # Rotation, gyro and brightness sensors: kept on a handheld and on any PC that has a sensor. A failed query counts
    # as "has one".
    $keepSensors = $false
    try { if (Get-HandheldName) { $keepSensors = $true } } catch { $keepSensors = $true }
    if (-not $keepSensors) { try { $keepSensors = (@(Get-CimInstance Win32_PnPEntity -Filter "PNPClass='Sensor'" -ErrorAction Stop | Where-Object { $_.Present -ne $false }).Count -gt 0) } catch { $keepSensors = $true } }
    foreach ($k in @($script:SvcInfo.Keys | Sort-Object)) {
        if ($keepSensors -and $k -in 'SensorService', 'SensrSvc', 'SensorDataService') { continue }
        if ($k -in 'DiagTrack', 'dmwappushservice') { continue }
        $v = $script:SvcInfo[$k] -split '\|', 2; if ($v[0] -eq 'safe') { & $put @($k) "not needed: $($v[1])" }
    }

    $dev = $null
    try { $dev = @(Get-CimInstance Win32_PnPEntity -Filter "PNPClass='Bluetooth' OR PNPClass='Biometric' OR PNPClass='SmartCardReader'" -ErrorAction Stop | Where-Object { $_.Present -ne $false }) } catch { $dev = $null }
    $btOff = $false; $wifiOff = $false
    if ($null -ne $dev) {
        $bt = @($dev | Where-Object { "$($_.PNPClass)" -eq 'Bluetooth' })
        $btWhy = ''
        if ($bt.Count -eq 0) { $btOff = $true; $btWhy = 'this PC has no Bluetooth adapter' }
        elseif (@($bt | Where-Object { "$($_.DeviceID)$($_.PNPDeviceID)" -match '(?i)BTH(ENUM|LE)\\DEV_' }).Count -eq 0) {
            # an adapter, but is anything paired? The pairing list is a registry key; unreadable counts as "something
            # is paired".
            $pairKey = "$root\BTHPORT\Parameters\Devices"; $paired = $null
            if (-not (Test-Path $pairKey)) { $paired = 0 } else { try { $paired = @(Get-ChildItem -Path $pairKey -ErrorAction Stop).Count } catch { $paired = $null } }
            if ($paired -eq 0) { $btOff = $true; $btWhy = 'nothing is paired over Bluetooth' }
        }
        if ($btOff) { & $put @('bthserv', 'BTAGService', 'BthAvctpSvc', 'BluetoothUserService') $btWhy }
        if (@($dev | Where-Object { "$($_.PNPClass)" -eq 'Biometric' }).Count -eq 0) { & $put @('WbioSrvc') 'this PC has no fingerprint reader or face camera' }
        if (@($dev | Where-Object { "$($_.PNPClass)" -eq 'SmartCardReader' }).Count -eq 0) { & $put @('SCardSvr', 'ScDeviceEnum', 'CertPropSvc', 'SCPolicySvc') 'this PC has no smart card reader' }
    }

    $ad = $null; try { $ad = @(Get-NetAdapter -Physical -ErrorAction Stop) } catch { $ad = $null }
    if ($null -ne $ad -and $ad.Count -gt 0) {
        $wifi = @($ad | Where-Object { "$($_.PhysicalMediaType)$($_.MediaType)" -match '802\.11|Wireless LAN|Wi-?Fi' })
        $wired = @($ad | Where-Object { $_.Status -eq 'Up' -and "$($_.PhysicalMediaType)" -match '802\.3' })
        $wifiWhy = ''
        if ($wifi.Count -eq 0) { $wifiOff = $true; $wifiWhy = 'this PC has no Wi-Fi adapter' }
        elseif ($wired.Count -gt 0 -and @($wifi | Where-Object { $_.Status -eq 'Up' }).Count -eq 0 -and -not (Test-IsLaptop)) {
            $saved = $null
            try { $dir = "$env:ProgramData\Microsoft\Wlansvc\Profiles\Interfaces"; if (Test-Path $dir) { $saved = @(Get-ChildItem -Path $dir -Recurse -Filter *.xml -ErrorAction Stop).Count } else { $saved = 0 } } catch { $saved = $null }
            if ($saved -eq 0) { $wifiOff = $true; $wifiWhy = 'wired desktop with no Wi-Fi network saved' }
        }
        if ($wifiOff) { & $put @('WlanSvc', 'wcncsvc') $wifiWhy }
        if (@($ad | Where-Object { "$($_.PhysicalMediaType)$($_.MediaType)" -match 'Wireless WAN|WWAN|Mobile Broadband' }).Count -eq 0) { & $put @('WwanSvc') 'this PC has no mobile-broadband modem' }
    }
    if ($btOff -and $wifiOff) { & $put @('RmSvc') 'no radio is left for the airplane-mode switch to manage' }

    if (-not (Test-IsLaptop)) { & $put @('whesvc') 'Adaptive Energy Saver, which it runs, is for battery PCs' }

    $cs = $null; try { $cs = Get-CimOnce Win32_ComputerSystem } catch {}
    if ($cs -and ($cs.PSObject.Properties.Name -contains 'PartOfDomain') -and ($cs.PartOfDomain -eq $false)) { & $put @('WinRM', 'Wecsvc', 'RemoteRegistry') 'this PC is not on a company domain' }

    $books = $null
    try {
        $books = 0
        foreach ($f in @("$env:ProgramData\Microsoft\Network\Connections\Pbk\rasphone.pbk") + @(Get-ChildItem -Path "$env:SystemDrive\Users\*\AppData\Roaming\Microsoft\Network\Connections\Pbk\rasphone.pbk" -Force -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName })) {
            if (Test-Path $f) { $books += [int64](Get-Item -Path $f -Force -ErrorAction Stop).Length }
        }
    } catch { $books = $null }
    $vpnApps = $null
    try { $vpnApps = @(Get-InstalledPrograms | Where-Object { "$($_.Name)" -match '(?i)VPN|WireGuard|Tailscale|ZeroTier|AnyConnect|Secure Client|GlobalProtect|FortiClient|Proton|Mullvad|Nord|Surfshark|Hamachi|Radmin|WARP|Windscribe|TunnelBear|Private Internet|Pulse Secure|Check Point|SonicWall|Zscaler' }).Count } catch { $vpnApps = $null }
    if ($books -eq 0 -and $vpnApps -eq 0) { & $put @('RasMan', 'SstpSvc') 'no VPN or dial-up connection is set up' }

    $shares = $null; try { $shares = @(Get-SmbShare -ErrorAction Stop | Where-Object { -not $_.Special }).Count } catch { $shares = $null }
    if ($shares -eq 0) { & $put @('LanmanServer') 'this PC shares no folders or printers' }

    $apps = $null; try { $apps = @(Get-AppxAllOnce | ForEach-Object { "$($_.Name)" }) } catch { $apps = $null }
    if ($null -ne $apps -and $apps.Count -gt 0) {
        if (@($apps | Where-Object { $_ -match '(?i)^(microsoft\.windowscommunicationsapps|Microsoft\.People|Microsoft\.YourPhone)$' }).Count -eq 0) { & $put @('OneSyncSvc', 'UnistoreSvc', 'UserDataSvc', 'PimIndexMaintenanceSvc') 'Mail, Calendar, People and Phone Link are not installed' }
        if (@($apps | Where-Object { $_ -match '(?i)^Microsoft\.XboxGamingOverlay$' }).Count -eq 0) { & $put @('BcastDVRUserService') 'Xbox Game Bar is not installed' }
    }

    # keep only what exists, is still on, is not protected and was not turned back on by hand
    $keep = @(Get-RegValueNames $script:SvcTrimKeep)
    $out = @(); $seen = @{}
    foreach ($w in $want) {
        $n = "$($w[0])"; if ($seen[$n]) { continue }; $seen[$n] = $true
        if (($script:NeverTouch -contains $n) -or (Test-ServiceOffLimits $n) -or ($keep -contains $n)) { continue }
        $start = $null; try { $start = (Get-ItemProperty -Path "$root\$n" -Name Start -ErrorAction Stop).Start } catch { continue }
        if ($null -eq $start -or [int]$start -eq 4) { continue }
        $out += [pscustomobject]@{ Name = $n; Why = "$($w[1])"; Start = [int]$start }
    }
    return $out
}

function Disable-SvcTrimmed { param($Item, [string[]]$AllServiceKeys)
    $root = 'HKLM:\SYSTEM\CurrentControlSet\Services'; $n = $Item.Name
    if ($DryRun) { Write-Line "SVC  would turn off $n ($($Item.Why))" 'DRY'; return $true }
    Disable-Svc $n
    $now = $null; try { $now = (Get-ItemProperty -Path "$root\$n" -Name Start -ErrorAction Stop).Start } catch {}
    if ($now -ne 4) {
        # Windows will not let it go. Remember that, so the scan stops listing it as something still to do.
        Set-Reg -Path $script:SvcTrimKeep -Name $n -Value 1
        return $false
    }
    Set-Reg -Path $script:SvcTrimMark -Name $n -Value $Item.Start
    $has = $false; try { $has = ($null -ne (Get-ItemProperty -Path $script:SvcMark -Name $n -ErrorAction SilentlyContinue)) } catch {}
    if (-not $has) { Set-Reg -Path $script:SvcMark -Name $n -Value $Item.Start }
    foreach ($inst in @($AllServiceKeys | Where-Object { $_ -match ('^' + [regex]::Escape($n) + '_[0-9a-fA-F]{4,8}$') })) { Disable-Svc $inst }
    Write-Line "     reason: $($Item.Why)" 'INFO'
    return $true
}

function Get-DetectState { param([string[]]$Want)
    $all = (-not $Want) -or ($Want.Count -eq 0)
    # with -Quick the slow questions are only asked about what this run touched
    function Ask([string[]]$For) { $all -or -not $Quick -or @($For | Where-Object { $Want -contains $_ }).Count -gt 0 }
    # One line per feature: @@DETECT@@<Switch>=1 (already done), 0 (not done), ? (can't tell).
    function SvcOff([string]$Name) {
        $v = Read-DetVal "HKLM:\SYSTEM\CurrentControlSet\Services\$Name" 'Start'
        ($null -eq $v) -or ($v -eq 4)
    }
    $P   = 'HKLM:\SOFTWARE\Policies\Microsoft'
    $ADV = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'
    $dx  = "$(Read-DetVal 'HKCU:\Software\Microsoft\DirectX\UserGpuPreferences' 'DirectXUserGlobalSettings')"
    $d = [ordered]@{}
    $d.GamingTweaks   = (Test-DetVal 'HKCU:\System\GameConfigStore' 'GameDVR_Enabled' 0) -and ($dx -match 'SwapEffectUpgradeEnable=1')
    $plan = ''; try { $plan = (& powercfg.exe /getactivescheme 2>$null) -join ' ' } catch {}
    $ultGuid = ''; foreach ($mk in 'HKLM:\SOFTWARE\EventHorizon','HKLM:\SOFTWARE\EtherealTweaks') { if (-not $ultGuid) { $ultGuid = "$(Read-DetVal $mk 'UltimatePlanGuid')" } }
    $d.KeepPowerPlan  = if ($plan) { ($plan -match 'Ultimate') -or ($ultGuid -and $plan -match [regex]::Escape($ultGuid)) } else { '?' }
    $d.KeepMouseAccel = Test-DetVal 'HKCU:\Control Panel\Mouse' 'MouseSpeed' '0'
    if (Ask 'NicTweaks','GamingTweaks') { try {
        $nicOff = $false; $nicAny = $false
        foreach ($a in @(Get-NetAdapter -Physical -ErrorAction Stop | Where-Object { $_.Status -eq 'Up' -and $_.PhysicalMediaType -notlike '*802.11*' })) {
            $nicAny = $true
            $nicAdv = Get-NetAdapterAdvancedProperty -Name $a.Name -ErrorAction SilentlyContinue | Where-Object { $_.RegistryKeyword -in '*EEE','EnableGreenEthernet','*InterruptModeration' }
            if ($nicAdv | Where-Object { "$($_.RegistryValue)" -eq '0' }) { $nicOff = $true }
        }
        $d.NicTweaks = if (-not $nicAny) { '?' } else { $nicOff }
    } catch { $d.NicTweaks = '?' } }
    $d.InputTweaks    = (Test-DetVal 'HKCU:\Control Panel\Keyboard' 'KeyboardSpeed' '31') -and (Test-DetVal 'HKCU:\Control Panel\Keyboard' 'KeyboardDelay' '0')
    $d.HagsOn         = Test-DetVal 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers' 'HwSchMode' 2
    $d.WindowedVRR    = $dx -match 'VRROptimizeEnable=1'
    $d.NoMPO          = Test-DetVal 'HKLM:\SOFTWARE\Microsoft\Windows\Dwm' 'OverlayTestMode' 5
    $tel = "$(Read-DetVal "$P\Windows\DataCollection" 'AllowTelemetry')"
    $telMin = ($tel -eq '1') -and (Test-DetVal "$P\Windows\DataCollection" 'AllowCommercialDataPipeline' 0)
    $d.XboxAchievements = -not (SvcOff 'DiagTrack') -and ($telMin -or (Test-DetVal 'HKLM:\SOFTWARE\EventHorizon' 'KeepAchievements' 1))
    $d.KeepTelemetry  = ($tel -in '0','1') -and ((SvcOff 'DiagTrack') -or $telMin)
    $d.KeepAI         = Test-DetVal "$P\Windows\WindowsAI" 'DisableAIDataAnalysis' 1
    if (Ask 'KeepApps') { try {
        $inst = @(Get-AppxAllOnce | Where-Object { -not $_.NonRemovable } | ForEach-Object { $_.Name })
        $keptApps = @($KeepBloat -split '[,;\s]+' | Where-Object { $_ })
        $leftApps = @($Bloat | Where-Object { $_ -notin 'Microsoft.XboxGamingOverlay','Microsoft.XboxGameOverlay' -and $_ -notin $keptApps } | Where-Object { $pat = $_; @($inst | Where-Object { $_ -like $pat }).Count -gt 0 })
        $d.KeepApps = ($leftApps.Count -eq 0)
    } catch { $d.KeepApps = '?' } }
    $d.NoGameBar      = (Test-DetVal 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\GameDVR' 'AllowGameDVR' 0) -and (Test-DetVal 'HKCU:\Software\Microsoft\GameBar' 'UseNexusForGameBarEnabled' 0) -and (Test-DetVal 'HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR' 'AppCaptureEnabled' 0)
    $d.KeepOneDrive   = -not ((Test-Path "$env:LOCALAPPDATA\Microsoft\OneDrive\OneDrive.exe") -or (Test-Path "$env:ProgramFiles\Microsoft OneDrive\OneDrive.exe"))
    $d.KeepEdge       = Test-DetVal "$P\Edge" 'StartupBoostEnabled' 0
    $d.InstallBrave   = Test-Browser 'Brave'
    $d.DebloatBrave   = Test-DetVal 'HKLM:\SOFTWARE\Policies\BraveSoftware\Brave' 'BraveRewardsDisabled' 1
    $d.KeepServices   = (SvcOff 'RetailDemo') -and (SvcOff 'WerSvc') -and (SvcOff 'MapsBroker')
    if ($all -or $Want -contains 'KeepFeatures') {
        try {
            $cap = @(Get-CapAllOnce | Where-Object { "$($_.Name)" -like 'App.StepsRecorder*' }) | Select-Object -First 1
            $d.KeepFeatures = if ($cap) { $cap.State -ne 'Installed' } else { '?' }
        } catch { $d.KeepFeatures = '?' }
    }
    $d.LeanServices   = Test-DetVal 'HKLM:\SOFTWARE\Microsoft\FTH' 'Enabled' 0
    $d.NoSysMain      = SvcOff 'SysMain'
    if (Ask 'NoMemoryCompression','NoSysMain','LeanServices') { try { $d.NoMemoryCompression = -not [bool](Get-MMAgent -ErrorAction Stop).MemoryCompression } catch { $d.NoMemoryCompression = if ($d.NoSysMain) { $true } else { '?' } } }
    $d.NoIndexing     = SvcOff 'WSearch'
    $d.NoBackgroundApps = Test-DetVal "$P\Windows\AppPrivacy" 'LetAppsRunInBackground' 2
    $d.GroupServices  = (Test-DetVal 'HKLM:\SYSTEM\CurrentControlSet\Services\Themes' 'SvcHostSplitDisable' 1) -or (Test-DetVal 'HKLM:\SYSTEM\CurrentControlSet\Services\Winmgmt' 'SvcHostSplitDisable' 1)
    $d.Aggressive     = SvcOff 'lfsvc'
    $d.NoTouchKeyboard     = SvcOff 'TabletInputService'
    $d.NoSyncServices      = (SvcOff 'OneSyncSvc') -and (SvcOff 'UnistoreSvc') -and (SvcOff 'UserDataSvc')
    $d.NoConnectedDevices  = SvcOff 'CDPSvc'
    if ($all -or $Want -contains 'SvcTrim') { try { $d.SvcTrim = (@(Get-SvcTrimPlan).Count -eq 0) } catch { $d.SvcTrim = '?' } }
    $d.NoPushNotifications = Test-DetVal 'HKCU:\Software\Microsoft\Windows\CurrentVersion\PushNotifications' 'ToastEnabled' 0
    $d.NoHibernate    = Test-DetVal 'HKLM:\SYSTEM\CurrentControlSet\Control\Power' 'HibernateEnabled' 0
    if ($all -or $Want -contains 'ReclaimDisk') { try { $rs = "$(& dism.exe /Online /Get-ReservedStorageState 2>$null)"; $d.ReclaimDisk = if ($rs -match 'Disabled') { $true } elseif ($rs -match 'Enabled') { $false } else { '?' } } catch { $d.ReclaimDisk = '?' } }
    $d.SnappyUI       = (Test-DetVal 'HKCU:\Control Panel\Desktop' 'MenuShowDelay' '0') -and (Test-DetVal $ADV 'HideFileExt' 0)
    $d.DarkMode       = Test-DetVal 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' 'AppsUseLightTheme' 0
    $d.TaskbarLeft    = Test-DetVal $ADV 'TaskbarAl' 0
    $d.CleanTaskbar   = Test-DetVal $ADV 'ShowTaskViewButton' 0
    $d.StartNoRecommended = Test-DetVal $ADV 'Start_IrisRecommendations' 0
    $d.HideHomeGallery = Test-DetVal 'HKCU:\Software\Classes\CLSID\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}' 'System.IsPinnedToNameSpaceTree' 0
    $d.OpenToThisPC   = Test-DetVal $ADV 'LaunchTo' 1
    $d.CompactExplorer = Test-DetVal $ADV 'UseCompactMode' 1
    $d.ShowSeconds    = Test-DetVal $ADV 'ShowSecondsInSystemClock' 1
    $d.ShowHiddenFiles = Test-DetVal $ADV 'Hidden' 1
    $d.NoRecentItems  = Test-DetVal $ADV 'Start_TrackDocs' 0
    $d.LongPaths      = Test-DetVal 'HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem' 'LongPathsEnabled' 1
    $d.NoVendorBloat  = Test-DetVal "$P\Windows\Device Metadata" 'PreventDeviceMetadataFromNetwork' 1
    $d.NoStoreAutoUpdates = Test-DetVal "$P\WindowsStore" 'AutoDownload' 2
    $d.NoDriverUpdates = Test-DetVal "$P\Windows\WindowsUpdate" 'ExcludeWUDriversInQualityUpdate' 1
    $pv = Get-PowerValue '238c9fa8-0aad-41ed-83f4-97be242c8f20' 'bd3b718a-0680-4d9d-8ab2-e1d2b4ac806d'
    $d.NoWakeTimers = if ($null -eq $pv) { '?' } else { $pv -eq 0 }
    if ($all -or $Want -contains 'NoUpdaterTasks') { $ut = Get-UpdaterTasks; $d.NoUpdaterTasks = if ($ut.Count -eq 0) { $true } else { -not ($ut | Where-Object { "$($_.State)" -ne 'Disabled' }) } }
    $d.DebloatChrome  = Test-DetVal 'HKLM:\SOFTWARE\Policies\Google\Chrome' 'BackgroundModeEnabled' 0
    $d.NoNetDiscovery = (SvcOff 'FDResPub') -and (SvcOff 'SSDPSRV')
    $d.PinWindowsVersion = Test-DetVal "$P\Windows\WindowsUpdate" 'TargetReleaseVersion' 1
    $d.NoAutoEncrypt = Test-DetVal 'HKLM:\SYSTEM\CurrentControlSet\Control\BitLocker' 'PreventDeviceEncryption' 1
    if (Ask 'AllDevicePower','InputTweaks') { try {
        $pd = @(Get-CimInstance -Namespace root\wmi -ClassName MSPower_DeviceEnable -ErrorAction Stop | Where-Object { $_.InstanceName })
        $d.AllDevicePower = if ($pd.Count -eq 0) { '?' } else { -not ($pd | Where-Object { $_.Enable }) }
    } catch { $d.AllDevicePower = '?' } }
    $pv = Get-PowerValue '2a737441-1930-4402-8d77-b2bebba308a3' 'd4e98f31-5ffe-4ce1-be31-1b38b384c009'
    $d.UsbLpm = if ($null -eq $pv) { '?' } else { $pv -eq 0 }
    $pv = Get-PowerValue '0012ee47-9041-4b5d-9b77-535fba8b1442' '6738e2c4-e8a5-4a42-b16a-e040e769756e'
    $d.NoDiskSleep = if ($null -eq $pv) { '?' } else { $pv -eq 0 }
    $pv = Get-PowerValue '19cbb8fa-5279-450e-9fac-8a3d5fedd0c1' '12bbebe6-58d6-4636-95bb-3217ef867c1a'
    $d.WifiMaxPerf = if ($null -eq $pv) { '?' } else { $pv -eq 0 }
    if (Ask 'DnsCloudflare','DnsGoogle','DnsQuad9','DnsAdguard') { try {
        $dns = @(Get-DnsClientServerAddress -AddressFamily IPv4 -ErrorAction Stop | ForEach-Object { $_.ServerAddresses })
        $d.DnsCloudflare = ($dns -contains '1.1.1.1')
        $d.DnsGoogle     = ($dns -contains '8.8.8.8')
        $d.DnsQuad9      = ($dns -contains '9.9.9.9')
        $d.DnsAdguard    = ($dns -contains '94.140.14.14')
    } catch { $d.DnsCloudflare = '?'; $d.DnsGoogle = '?'; $d.DnsQuad9 = '?'; $d.DnsAdguard = '?' } }
    if (Ask 'MsiNic') { try {
        $nd = @(Get-CimInstance Win32_NetworkAdapter -ErrorAction Stop | Where-Object { $_.PNPDeviceID -like 'PCI\*' -and $_.PhysicalAdapter })
        if ($nd.Count -eq 0) { $d.MsiNic = '?' }
        else { $d.MsiNic = -not ($nd | Where-Object { (Read-DetVal "HKLM:\SYSTEM\CurrentControlSet\Enum\$($_.PNPDeviceID)\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties" 'MSISupported') -ne 1 }) }
    } catch { $d.MsiNic = '?' } }
    $d.NoPrinting     = SvcOff 'Spooler'
    $d.NoBluetooth    = SvcOff 'bthserv'
    $d.NoWifi         = SvcOff 'WlanSvc'
    $d.RemoveDefender = Test-DetVal "$P\Windows Defender\Real-Time Protection" 'DisableRealtimeMonitoring' 1
    $d.InstallFirefox = Test-Browser 'Firefox'
    $d.InstallChrome  = Test-Browser 'Chrome'
    $d.InstallOperaGX = Test-Browser 'OperaGX'
    $d.InstallVivaldi = Test-Browser 'Vivaldi'
    $d.RemoveEdge     = -not (Test-Path (Get-EdgeExe))
    foreach ($partId in $script:PartTable.Keys) {
        if (-not $all -and $Want -notcontains "Part_$partId") { continue }
        try { $d["Part_$partId"] = Test-PartGone $partId } catch { $d["Part_$partId"] = '?' }
    }
    foreach ($swapId in $script:SwapTable.Keys) {
        if (-not $all -and $Want -notcontains "Swap_$swapId") { continue }
        try { $d["Swap_$swapId"] = Test-SwapDone $swapId } catch { $d["Swap_$swapId"] = '?' }
    }
    if (Ask 'MsiMode') { try {
        $gp = @(Get-CimOnce Win32_VideoController -Stop | Where-Object { $_.PNPDeviceID -like 'PCI\*' })
        if ($gp.Count -eq 0) { $d.MsiMode = '?' }
        else { $d.MsiMode = -not ($gp | Where-Object { (Read-DetVal "HKLM:\SYSTEM\CurrentControlSet\Enum\$($_.PNPDeviceID)\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties" 'MSISupported') -ne 1 }) }
    } catch { $d.MsiMode = '?' } }
    if ($all -or $Want -contains 'NvTelemetry') {
        try {
            $nvt = @(Get-ScheduledTask -ErrorAction Stop | Where-Object { $_.TaskName -like 'NvTm*' })
            $d.NvTelemetry = if ($nvt.Count -eq 0) { $true } else { -not ($nvt | Where-Object { $_.State -ne 'Disabled' }) }
        } catch { $d.NvTelemetry = '?' }
    }
    $ulpsAny = $false; $ulpsOff = $true
    for ($gi = 0; $gi -le 15; $gi++) {
        $gk = "HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\$('{0:D4}' -f $gi)"
        $uv = Read-DetVal $gk 'EnableUlps'
        if ($null -ne $uv) { $ulpsAny = $true; if ("$uv" -ne '0') { $ulpsOff = $false } }
    }
    $d.AmdUlps = if (-not $ulpsAny) { '?' } else { $ulpsOff }
    foreach ($id in $script:RegTable.Keys) { $d["Reg_$id"] = Test-RegTweak $id }
    $nvk = Get-NvidiaClassKeys
    $d.NvPstate = if ($nvk.Count -eq 0) { '?' } else { -not ($nvk | Where-Object { "$(Read-DetVal $_ 'DisableDynamicPstate')" -ne '1' }) }
    $tik = Get-TcpInterfaceKeys
    $d.NoNagle = if ($tik.Count -eq 0) { '?' } else { -not ($tik | Where-Object { "$(Read-DetVal $_ 'TcpAckFrequency')" -ne '1' -or "$(Read-DetVal $_ 'TCPNoDelay')" -ne '1' }) }
    if ($cpu.DualCcd) {
        $planName = ''; try { $planName = (& powercfg.exe /getactivescheme 2>$null) -join ' ' } catch {}
        $gmOn = "$(Read-DetVal 'HKCU:\Software\Microsoft\GameBar' 'AutoGameModeEnabled')" -ne '0'
        $polOk = "$(Read-DetVal 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\GameDVR' 'AllowGameDVR')" -ne '0'
        $d.X3dSteering = ($planName -match 'Balanced|381b4222') -and $gmOn -and $polOk
    } else { $d.X3dSteering = '?' }
    $d.NoMitigations = Test-DetVal 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management' 'FeatureSettingsOverride' 1
    $nvl = @('NvContainerLocalSystem', 'NvContainerNetworkService', 'FvSvc' | Where-Object { Test-Path "HKLM:\SYSTEM\CurrentControlSet\Services\$_" })
    $d.NvLean        = if ($nvl.Count -eq 0) { $true } else { -not ($nvl | Where-Object { "$(Read-DetVal "HKLM:\SYSTEM\CurrentControlSet\Services\$_" 'Start')" -ne '4' }) }
    $wuPol = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate'
    $d.NoWindowsUpdate = (Test-DetVal "$wuPol\AU" 'NoAutoUpdate' 1) -and (Test-DetVal "$wuPol\AU" 'UseWUServer' 1) -and (Test-DetVal $wuPol 'DoNotConnectToWindowsUpdateInternetLocations' 1)
    $d.NoHVCI        = Test-DetVal 'HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity' 'Enabled' 0
    $d.NoTeredo      = Test-DetVal 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters' 'DisabledComponents' 1
    return $d
}
function Read-DetVal([string]$Path, [string]$Name) { Read-RegValue $Path $Name }
function Test-DetVal([string]$Path, [string]$Name, $Want) { $v = Read-DetVal $Path $Name; ($null -ne $v) -and ("$v" -eq "$Want") }

if ($Detect) {
    $d = Get-DetectState
    try { $instNow = @(Get-AppxAllOnce | ForEach-Object { "$($_.Name)" }); foreach ($b in $Bloat) { if (@($instNow | Where-Object { $_ -like $b }).Count -gt 0) { Write-Output "@@BLOAT@@$b" } } } catch {}
    # parts this app took out (the mark stays until they are put back), as opposed to ones this Windows never had
    foreach ($partId in $script:PartTable.Keys) { if ($d["Part_$partId"] -eq $true -and "$(Read-DetValLive $script:PartMark $partId)") { Write-Output "@@PARTMARK@@Part_$partId" } }
    try { foreach ($k in @(Get-BrokenKinds)) { Write-Output "@@NOOPEN@@$($k.id)|$($k.what)|$($k.test -join ' ')" } } catch {}
    try { foreach ($k in @(Get-SwapAsks)) { Write-Output "@@SWAPASK@@$k" } } catch {}
    foreach ($partId in $script:PartTable.Keys) { if ($d["Part_$partId"] -eq $false) { try { $why = Get-PartHold $partId; if ($why) { Write-Output "@@PARTHOLD@@Part_$partId|$why" } } catch {} } }
    $hwLaptop = Test-IsLaptop
    $hwRam = 0; try { $hwRam = [math]::Round((Get-CimOnce Win32_ComputerSystem).TotalPhysicalMemory / 1GB, 1) } catch {}
    $hwHdd = $false; try { $hwHdd = [bool](Test-SystemDiskIsHdd) } catch {}
    $hwWifi = $false; try { $hwWifi = [bool](Get-NetAdapter -Physical -ErrorAction Stop | Where-Object { $_.Status -eq 'Up' -and $_.PhysicalMediaType -like '*802.11*' }) } catch {}
    $hwWired = $false; try { $hwWired = [bool](Get-NetAdapter -Physical -ErrorAction Stop | Where-Object { $_.Status -eq 'Up' -and $_.PhysicalMediaType -notlike '*802.11*' }) } catch {}
    $hwDual = $false; try { $hwDual = [bool]$cpu.DualCcd } catch {}
    Write-Output "@@HW@@laptop=$([int]$hwLaptop)"
    $hwHand = ''; try { $hwHand = "$(Get-HandheldName)" } catch {}
    Write-Output "@@HW@@handheld=$([int][bool]$hwHand)"
    if ($hwHand) { Write-Output ("@@HW@@handheldname={0}" -f ($hwHand -replace '=', '-')) }
    Write-Output "@@HW@@ram=$hwRam"
    Write-Output "@@HW@@hdd=$([int]$hwHdd)"
    Write-Output "@@HW@@wifi=$([int]$hwWifi)"
    Write-Output "@@HW@@wired=$([int]$hwWired)"
    Write-Output "@@HW@@dualccd=$([int]$hwDual)"
    Write-Output "@@HW@@cpuclass=$($cpu.Class)"
    Write-Output "@@HW@@gpu=$(Get-GpuVendor)"
    try {
        $pl = (& powercfg.exe /getactivescheme 2>$null) -join ' '
        if ($pl -match "($($script:GuidRx))\s*\((.+)\)") {
            $plGuid = "$($Matches[1])".ToLower(); $plName = "$($Matches[$Matches.Count - 1])".Trim()
            $ours = "$(Read-DetVal 'HKLM:\SOFTWARE\EventHorizon' 'UltimatePlanGuid')".ToLower()
            $known = @('381b4222-f694-41f0-9685-ff5bb260df2e', '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c', 'a1841308-3541-4fab-bc81-f71556f20b4a', 'e9a42b02-d5df-448d-aa00-03f14749eb61', $ours)
            Write-Output ("@@HW@@planname={0}" -f ($plName -replace '=', '-'))
            Write-Output "@@HW@@plancustom=$([int](($plGuid -notin $known) -and ($plName -notmatch 'Ultimate Performance')))"
        }
    } catch {}
    try { $mg = Get-MainGpu; if ($mg) { Write-Output ("@@HW@@gpuname={0}" -f ($mg.Name -replace '=', '-')); Write-Output "@@HW@@gpuvram=$($mg.Bytes)"; Write-Output "@@HW@@igpu=$([int][bool]$mg.Integrated)" } } catch {}
    try { $bn = Get-BoardName; if ($bn) { Write-Output "@@HW@@boardname=$bn" } } catch {}
    try { $rs = Get-RamSpec; if ($rs) { Write-Output ("@@HW@@ramspec={0}" -f ($rs -replace '=', '-')) } } catch {}
    try {
        $pu = "$((Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings' -Name PauseUpdatesExpiryTime -ErrorAction Stop).PauseUpdatesExpiryTime)"
        $pd = [datetime]::Parse($pu, [Globalization.CultureInfo]::InvariantCulture, [Globalization.DateTimeStyles]::AdjustToUniversal)
        Write-Output ("@@HW@@updpause={0}" -f $(if ($pd -gt [datetime]::UtcNow) { $pd.ToString('yyyy-MM-ddTHH:mm:ssZ') } else { '' }))
    } catch { Write-Output "@@HW@@updpause=" }
    $done = 0; $gone = 0; $parts = 0
    foreach ($k in $d.Keys) {
        $isPart = "$k".StartsWith('Part_'); if ($isPart) { $parts++ }
        $v = $d[$k]; $s = if ("$v" -eq '?') { '?' } elseif ($v) { if ($isPart) { $gone++ } else { $done++ }; '1' } else { '0' }
        Write-Output "@@DETECT@@$k=$s"
    }
    Write-Line "Scan finished: $done of $($d.Count - $parts) features already in place$(if ($parts) { ", $gone of $parts Windows parts not installed" }). Nothing changed. ($([math]::Round($script:Clock.Elapsed.TotalSeconds)) s)" 'OK'
    exit 0
}
# This PC in detail. Read-only, and nothing is read through a kernel driver.
function Get-RamRating { param([string]$Part)
    $p = "$Part".Trim().ToUpper()
    if ($p -match '^F[45]-(\d{4})[A-Z](\d{2})(\d{2})') { return "$($Matches[1]) MHz CL$($Matches[2])-$($Matches[3])" }          # G.Skill DDR5: F5-6000J3038F16G
    if ($p -match '^F4-(\d{4})C(\d{2})') { return "$($Matches[1]) MHz CL$($Matches[2])" }                                       # G.Skill DDR4: F4-3600C16D
    if ($p -match '^CM[A-Z]\d+GX[45]M\d[A-Z](\d{4})C(\d{2})') { return "$($Matches[1]) MHz CL$($Matches[2])" }                 # Corsair: CMK32GX5M2B6000C30
    if ($p -match '^KF[45](\d{2})C(\d{2})') { return "$([int]$Matches[1] * 100) MHz CL$($Matches[2])" }                         # Kingston Fury: KF560C36
    if ($p -match '^(?:CT|BL)\d+G(\d{2})C(\d{2})') { return "$([int]$Matches[1] * 100) MHz CL$($Matches[2])" }                  # Crucial: CT16G56C46U5
    if ($p -match '^AX[45]U(\d{4})C(\d{2})') { return "$($Matches[1]) MHz CL$($Matches[2])" }                                   # ADATA XPG: AX5U6000C3016G
    if ($p -match '(\d{4})C(\d{2})') { $cl = [int]$Matches[2]; if ($cl -ge 14 -and $cl -le 46 -and [int]$Matches[1] -ge 2133) { return "$($Matches[1]) MHz CL$cl" } }
    return ''
}

if ($Specs) {
    Write-Line "Reading this PC's hardware (read-only)..." 'STEP'
    $sp = { param($section, $label, $value) $v = ("$value" -replace '[\|\r\n]+', ' ').Trim(); if ($v) { Write-Output "@@SPEC@@$section|$label|$v" } }
    $gb = { param($bytes) if ([double]$bytes -ge 1TB) { '{0:0.##} TB' -f ([double]$bytes / 1TB) } else { '{0:0.#} GB' -f ([double]$bytes / 1GB) } }
    try {
        $os = Get-CimOnce Win32_OperatingSystem -Stop | Select-Object -First 1
        $cv = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' -ErrorAction SilentlyContinue
        & $sp 'Windows' 'Edition' "$($os.Caption)".Replace('Microsoft ', '')
        & $sp 'Windows' 'Version' "$($cv.DisplayVersion) (build $($os.BuildNumber).$($cv.UBR))"
        try { & $sp 'Windows' 'Installed' $os.InstallDate.ToString('d MMM yyyy') } catch {}
        try { & $sp 'Windows' 'Last restart' $os.LastBootUpTime.ToString('d MMM, HH:mm') } catch {}
        $sb = $null; try { $sb = Confirm-SecureBootUEFI -ErrorAction Stop } catch {}
        & $sp 'Windows' 'Secure Boot' $(if ($sb -eq $true) { 'On' } elseif ($sb -eq $false) { 'Off' } else { '' })
    } catch {}
    try {
        $bb = Get-CimOnce Win32_BaseBoard -Stop | Select-Object -First 1; $bios = Get-CimInstance Win32_BIOS -ErrorAction Stop | Select-Object -First 1
        & $sp 'Motherboard' 'Board' "$($bb.Manufacturer) $($bb.Product)"
        & $sp 'Motherboard' 'BIOS' "$($bios.SMBIOSBIOSVersion)$(try { ', ' + $bios.ReleaseDate.ToString('d MMM yyyy') } catch { '' })"
        & $sp 'Motherboard' 'Firmware' $(if ($env:firmware_type) { $env:firmware_type } else { '' })
    } catch {}
    try {
        $c = Get-CimOnce Win32_Processor -Stop | Select-Object -First 1
        & $sp 'Processor' 'Model' "$($c.Name)".Trim()
        & $sp 'Processor' 'Cores' "$($c.NumberOfCores) cores, $($c.NumberOfLogicalProcessors) threads"
        & $sp 'Processor' 'Socket' $c.SocketDesignation
        & $sp 'Processor' 'Rated clock' ("{0:0.00} GHz" -f ($c.MaxClockSpeed / 1000))
        if ($c.L3CacheSize) { & $sp 'Processor' 'Cache' ("L2 {0} MB, L3 {1} MB" -f [math]::Round($c.L2CacheSize / 1024, 1), [math]::Round($c.L3CacheSize / 1024)) }
        try {
            $pf = @(Get-CimInstance Win32_PerfFormattedData_Counters_ProcessorInformation -ErrorAction Stop | Where-Object { $_.Name -match '^\d+,\d+$' })
            $mhz = @($pf | ForEach-Object { [double]$_.PercentProcessorPerformance * [double]$_.ProcessorFrequency / 100 } | Where-Object { $_ -gt 0 })
            if ($mhz.Count -gt 0) { & $sp 'Processor' 'Clock right now' ("fastest core {0:0.00} GHz, average {1:0.00} GHz" -f (($mhz | Measure-Object -Maximum).Maximum / 1000), (($mhz | Measure-Object -Average).Average / 1000)) }
        } catch {}
        try { $rev = (Get-ItemProperty 'HKLM:\HARDWARE\DESCRIPTION\System\CentralProcessor\0' -ErrorAction Stop).'Update Revision'; if ($rev) { $hex = (($rev[7..0] | ForEach-Object { $_.ToString('X2') }) -join '').TrimStart('0'); if ($hex) { & $sp 'Processor' 'Microcode' "0x$hex" } } } catch {}
        & $sp 'Processor' 'Tuning' $(if ("$($c.Name)" -match 'AMD|Ryzen') { 'Core voltage, PBO and Curve Optimizer values are not exposed to Windows. They can only be read in the BIOS or with a tool that loads a kernel driver' } else { 'Core voltage and overclock settings are not exposed to Windows. They can only be read in the BIOS or with a tool that loads a kernel driver' })
    } catch {}
    try {
        $mem = @(Get-CimOnce Win32_PhysicalMemory -Stop)
        if ($mem.Count -gt 0) {
            $total = ($mem | Measure-Object Capacity -Sum).Sum
            $type = switch ([int]$mem[0].SMBIOSMemoryType) { 26 { 'DDR4' } 34 { 'DDR5' } 24 { 'DDR3' } default { '' } }
            & $sp 'Memory' 'Installed' ("{0}, {1} x {2} {3}" -f (& $gb $total), $mem.Count, (& $gb $mem[0].Capacity), $type)
            $spd = @($mem | ForEach-Object { [int]$_.ConfiguredClockSpeed } | Where-Object { $_ -gt 0 } | Sort-Object -Unique)
            $volt = @($mem | ForEach-Object { [int]$_.ConfiguredVoltage } | Where-Object { $_ -gt 0 } | Sort-Object -Unique)
            $run = @(); if ($spd.Count -gt 0) { $run += "$($spd -join ' / ') MHz" }; if ($volt.Count -gt 0) { $run += (($volt | ForEach-Object { '{0:0.00#} V' -f ($_ / 1000) }) -join ' / ') }
            if ($run.Count -gt 0) { & $sp 'Memory' 'Running at' (($run -join ', ') + ' (as set in the BIOS)') }
            $rated = @($mem | ForEach-Object { Get-RamRating $_.PartNumber } | Where-Object { $_ } | Sort-Object -Unique)
            if ($rated.Count -gt 0) { & $sp 'Memory' 'Kit rating' (($rated -join ' / ') + ' (from the part number)') }
            $nominal = @($mem | ForEach-Object { [int]$_.Speed } | Where-Object { $_ -gt 0 } | Sort-Object -Unique)
            if ($spd.Count -gt 0 -and $rated.Count -gt 0 -and "$($rated[0])" -match '^(\d{4})') { $rk = [int]$Matches[1]; if ($spd[0] -lt $rk - 50) { & $sp 'Memory' 'Note' "The kit is rated for $rk MHz but is running at $($spd[0]) MHz: the XMP / EXPO profile is off or has been lowered" } }
            foreach ($m in $mem) {
                $bits = @((& $gb $m.Capacity), "$($m.Manufacturer)".Trim(), "$($m.PartNumber)".Trim()) | Where-Object { $_ -and $_ -notmatch '^(Unknown|Undefined|0+)$' }
                & $sp 'Memory' (Get-DimmName $m $mem) ($bits -join '  ')
            }
            & $sp 'Memory' 'Timings' 'The timings set in the BIOS (CL, tRCD, tRP, tRAS) are not exposed to Windows. Reading them needs a kernel driver, which this app does not load'
        }
    } catch {}
    try {
        $main = Get-MainGpu
        foreach ($g in @(Get-CimOnce Win32_VideoController -Stop | Where-Object { $_.Name -and $_.PNPDeviceID -notmatch '^ROOT\\' })) {
            $vr = ''; if ($main -and $main.Name -eq $g.Name -and [double]$main.Bytes -gt 0) { $vr = ', ' + (& $gb $main.Bytes) }
            & $sp 'Graphics' 'Card' "$($g.Name)$vr"
            $dd = ''; try { $dd = ', ' + $g.DriverDate.ToString('d MMM yyyy') } catch {}
            & $sp 'Graphics' 'Driver' "$($g.DriverVersion)$dd"
            try {
                $lw = [int](Get-PnpDeviceProperty -InstanceId $g.PNPDeviceID -KeyName 'DEVPKEY_PciDevice_CurrentLinkWidth' -ErrorAction Stop).Data
                $lm = [int](Get-PnpDeviceProperty -InstanceId $g.PNPDeviceID -KeyName 'DEVPKEY_PciDevice_MaxLinkWidth' -ErrorAction Stop).Data
                $ls = 0; $lx = 0
                try { $ls = [int](Get-PnpDeviceProperty -InstanceId $g.PNPDeviceID -KeyName 'DEVPKEY_PciDevice_CurrentLinkSpeed' -ErrorAction Stop).Data } catch {}
                try { $lx = [int](Get-PnpDeviceProperty -InstanceId $g.PNPDeviceID -KeyName 'DEVPKEY_PciDevice_MaxLinkSpeed' -ErrorAction Stop).Data } catch {}
                if ($lw -gt 0) {
                    $now = "x$lw$(if ($ls -gt 0) { " at PCIe Gen $ls" })"
                    $can = "x$lm$(if ($lx -gt 0) { " at Gen $lx" })"
                    & $sp 'Graphics' 'Slot link' $(if ($lm -gt 0 -and ($lw -lt $lm -or ($lx -gt 0 -and $ls -lt $lx))) { "$now (the card supports $can)" } else { $now })
                }
            } catch {}
        }
    } catch {}
    try {
        $ids = @(Get-CimInstance -Namespace root\wmi -ClassName WmiMonitorID -ErrorAction Stop)
        $n = 0
        foreach ($d in $ids) {
            $n++
            $name = ''; try { $name = (-join ($d.UserFriendlyName | Where-Object { $_ -gt 0 } | ForEach-Object { [char]$_ })).Trim() } catch {}
            $mk = ''; try { $mk = (-join ($d.ManufacturerName | Where-Object { $_ -gt 0 } | ForEach-Object { [char]$_ })).Trim() } catch {}
            & $sp 'Displays' "Monitor $n" $(if ($name) { "$name ($mk, made $($d.YearOfManufacture))" } else { "$mk, made $($d.YearOfManufacture)" })
        }
        foreach ($g in @(Get-CimOnce Win32_VideoController -Stop | Where-Object { $_.CurrentHorizontalResolution })) { & $sp 'Displays' 'Main output' "$($g.CurrentHorizontalResolution) x $($g.CurrentVerticalResolution) at $(Get-NominalHz $g.CurrentRefreshRate) Hz, $($g.CurrentBitsPerPixel)-bit" }
    } catch {}
    try {
        foreach ($d in @(Get-PhysicalDisk -ErrorAction Stop | Sort-Object DeviceId)) {
            $kind = "$($d.MediaType)"; if ("$($d.BusType)" -eq 'NVMe') { $kind = 'NVMe SSD' } elseif ($kind -eq 'Unspecified') { $kind = "$($d.BusType)" }
            & $sp 'Storage' "Drive $($d.DeviceId)" ("{0}  {1}, {2}, health: {3}" -f "$($d.FriendlyName)".Trim(), (& $gb $d.Size), $kind, $d.HealthStatus)
        }
        foreach ($v in @(Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3' -ErrorAction Stop)) { & $sp 'Storage' "$($v.DeviceID)" ("{0} free of {1}" -f (& $gb $v.FreeSpace), (& $gb $v.Size)) }
    } catch {}
    try {
        foreach ($a in @(Get-NetAdapter -Physical -ErrorAction Stop | Sort-Object @{ Expression = { $_.Status -ne 'Up' } }, Name)) {
            & $sp 'Network' "$($a.Name)" ("{0}{1}" -f "$($a.InterfaceDescription)".Trim(), $(if ($a.Status -eq 'Up') { ", connected at $($a.LinkSpeed)" } else { ', not connected' }))
        }
    } catch {}
    try { $i = 0; foreach ($s in @(Get-CimInstance Win32_SoundDevice -ErrorAction Stop | Where-Object { $_.Name })) { $i++; & $sp 'Audio' "Device $i" $s.Name } } catch {}
    Write-Line "Hardware read-out finished. Nothing was changed." 'OK'
    exit 0
}

# Windows Update pause: the same switch as Settings > Windows Update > Pause updates, which allows 35 days at most.
$script:WuUx = 'HKLM:\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings'
if ($PauseUpdates -gt 0) {
    $days = [math]::Min(35, [math]::Max(1, $PauseUpdates))
    $from = [datetime]::UtcNow; $to = $from.AddDays($days)
    $f = $from.ToString('yyyy-MM-ddTHH:mm:ssZ'); $e = $to.ToString('yyyy-MM-ddTHH:mm:ssZ')
    Write-Line "Pausing Windows updates for $days day(s)..." 'STEP'
    try {
        if (-not (Test-Path $script:WuUx)) { New-Item -Path $script:WuUx -Force | Out-Null }
        foreach ($pair in @('PauseUpdatesStartTime', $f), @('PauseUpdatesExpiryTime', $e), @('PauseFeatureUpdatesStartTime', $f), @('PauseFeatureUpdatesEndTime', $e), @('PauseQualityUpdatesStartTime', $f), @('PauseQualityUpdatesEndTime', $e)) {
            New-ItemProperty -Path $script:WuUx -Name $pair[0] -Value $pair[1] -PropertyType String -Force -ErrorAction Stop | Out-Null
        }
        Write-Output "@@HW@@updpause=$e"
        Write-Line ("Windows updates are paused until {0}. Windows allows 35 days at most, then installs what is waiting before it can be paused again." -f $to.ToLocalTime().ToString('d MMM yyyy')) 'OK'
    } catch { Write-Line "Could not pause updates: $($_.Exception.Message)" 'ERROR' }
    exit 0
}
if ($ResumeUpdates) {
    Write-Line "Resuming Windows updates..." 'STEP'
    foreach ($n in 'PauseUpdatesStartTime', 'PauseUpdatesExpiryTime', 'PauseFeatureUpdatesStartTime', 'PauseFeatureUpdatesEndTime', 'PauseQualityUpdatesStartTime', 'PauseQualityUpdatesEndTime') {
        try { Remove-ItemProperty -Path $script:WuUx -Name $n -ErrorAction SilentlyContinue } catch {}
    }
    Write-Output "@@HW@@updpause="
    Write-Line "Windows updates are no longer paused. Windows will check again on its own schedule." 'OK'
    exit 0
}

# Processes: never closes Windows' own processes, services, anti-cheat or security software.
function Get-ProcGroups {
    $win = "$env:SystemRoot".TrimEnd('\').ToLower()
    $roots = @()
    foreach ($r in @($env:ProgramFiles, ${env:ProgramFiles(x86)}, $env:ProgramW6432, $env:ProgramData, (Join-Parts "$env:LOCALAPPDATA" @('Programs')), $env:LOCALAPPDATA, $env:APPDATA)) { if ($r) { $roots += "$r".TrimEnd('\').ToLower() } }
    $roots = @($roots | Sort-Object -Unique | Sort-Object { $_.Length } -Descending)
    $all = @(Get-CimInstance Win32_Process -ErrorAction Stop)
    $svcPids = @{}
    $script:SvcByPid = @{}
    try { foreach ($s in @(Get-CimInstance Win32_Service -ErrorAction Stop)) { $id = 0; try { $id = [int]$s.ProcessId } catch {}; if ($id -gt 0) { $svcPids[$id] = $true; if (-not $script:SvcByPid.ContainsKey($id)) { $script:SvcByPid[$id] = @() }; $script:SvcByPid[$id] += ,@("$($s.Name)", "$($s.PathName)") } } } catch {}
    $byPid = @{}; foreach ($p in $all) { $byPid[[int]$p.ProcessId] = $p }
    $me = $PID
    $groups = @{}; $nWin = 0; $nHost = 0
    foreach ($p in $all) {
        $id = [int]$p.ProcessId; $name = "$($p.Name)"; $path = "$($p.ExecutablePath)"
        if ($id -eq 0) { continue }
        if ($name -ieq 'svchost.exe') { $nHost++; continue }
        # a WebView2 or crash-handler helper counts with the program that started it
        $owner = $p; $hops = 0
        while ($hops -lt 6 -and "$($owner.Name)" -match '^(?i)(msedgewebview2|crashpad_handler|conhost)\.exe$') {
            $par = $byPid[[int]$owner.ParentProcessId]; if (-not $par -or [int]$par.ProcessId -eq [int]$owner.ProcessId) { break }
            $owner = $par; $hops++
        }
        $opath = "$($owner.ExecutablePath)"; $oname = "$($owner.Name)"
        if (-not $opath -or $opath.ToLower().StartsWith("$win\") -or $oname -ieq 'svchost.exe') { $nWin++; continue }
        $key = [IO.Path]::GetFileNameWithoutExtension($oname); $low = $opath.ToLower()
        foreach ($r in $roots) {
            if ($low.StartsWith("$r\")) {
                $rest = $opath.Substring($r.Length + 1); $seg = ($rest -split '\\')[0]
                if ($seg -ieq 'WindowsApps') { $seg = (((($rest -split '\\')[1]) -split '_')[0]) }
                if ($seg -and $seg -notmatch '(?i)\.exe$') { $key = $seg }
                break
            }
        }
        if (-not $groups.ContainsKey($key)) { $groups[$key] = [pscustomobject]@{ Key = $key; Pids = @(); Bytes = 0L; Helpers = 0; SvcPids = @(); Names = @{}; Path = $opath; Mine = $false } }
        $g = $groups[$key]
        $g.Pids += $id; $g.Bytes += [int64]$p.WorkingSetSize
        if ($owner -ne $p) { $g.Helpers++ }
        if ($svcPids.ContainsKey($id)) { $g.SvcPids += $id }
        $g.Names["$name".ToLower()] = $true
        if ($id -eq $me -or $name -match '^(?i)EventHorizon\.exe$') { $g.Mine = $true }
    }
    return [pscustomobject]@{ Total = @($all | Where-Object { [int]$_.ProcessId -ne 0 }).Count; Windows = $nWin; Hosts = $nHost; Groups = @($groups.Values) }
}
function Get-ProcDisplayName { param($Group)
    $n = ''
    try { $vi = [Diagnostics.FileVersionInfo]::GetVersionInfo($Group.Path); $n = "$($vi.ProductName)".Trim(); if (-not $n) { $n = "$($vi.FileDescription)".Trim() } } catch {}
    if (-not $n -or $n.Length -gt 48 -or $n -match '(?i)^(operating system|microsoft.? windows)') { $n = $Group.Key }
    return ($n -replace '[\|\r\n]+', ' ')
}
# Never ended from here: anti-cheat, security software, and what the PC needs to stay usable.
function Test-ProcOffLimits { param($Group)
    $names = @($Group.Names.Keys) -join ' '
    return ("$($Group.Key) $names" -match '(?i)vgtray|vanguard|easyanticheat|battleye|beservice|faceit|defender|msmpeng|securityhealth|malwarebytes|kaspersky|bitdefender|mcafee|sophos|crowdstrike|sentinelone|sentinelagent|(?<![a-z])(vgc|esea|eset|ekrn|egui|avast|avg|norton)(?![a-z])|(?<![a-z])(esea|avast|avg|norton)')
}
$script:SessionFile = Join-Path $LogDir 'session-stopped.txt'
$script:SessionNames = @('Spooler', 'PrintNotify', 'WSearch', 'SysMain', 'DPS', 'WdiServiceHost', 'WdiSystemHost', 'lfsvc', 'WbioSrvc', 'SSDPSRV', 'upnphost',
    'FDResPub', 'fdPHost', 'LanmanServer', 'OneSyncSvc', 'UnistoreSvc', 'UserDataSvc', 'PimIndexMaintenanceSvc', 'stisvc', 'WiaRpc', 'WinRM', 'Wecsvc',
    'whesvc', 'ShellHWDetection', 'MidiSrv')
function Get-BootTime { try { return ([datetime](Get-CimInstance Win32_OperatingSystem -ErrorAction Stop).LastBootUpTime) } catch { return $null } }
function Get-SessionStopped {
    try {
        if (-not [IO.File]::Exists($script:SessionFile)) { return @() }
        $lines = @([IO.File]::ReadAllLines($script:SessionFile))
        if ($lines.Count -lt 2) { return @() }
        $boot = Get-BootTime
        if ($boot -and $lines[0] -ne '?') {
            $was = [datetime]::Parse($lines[0], [Globalization.CultureInfo]::InvariantCulture, [Globalization.DateTimeStyles]::RoundtripKind)
            if ([math]::Abs(($boot - $was).TotalSeconds) -gt 300) { try { [IO.File]::Delete($script:SessionFile) } catch {}; return @() }
        }
        return @($lines | Select-Object -Skip 1 | Where-Object { $_ })
    } catch { return @() }
}
function Get-SessionPlan {
    $why = @{}
    foreach ($k in @($script:SvcInfo.Keys)) {
        if ($k -in 'DiagTrack', 'dmwappushservice') { continue }
        $v = $script:SvcInfo[$k] -split '\|', 2; if ($v[0] -eq 'safe') { $why[$k] = $v[1] }
    }
    foreach ($n in $script:SessionNames) { if (-not $why.ContainsKey($n)) { $d = ''; if ($script:SvcInfo.ContainsKey($n)) { $d = ($script:SvcInfo[$n] -split '\|', 2)[1] }; $why[$n] = $(if ($d) { $d } else { 'not needed during a match' }) } }
    try { foreach ($p in @(Get-SvcTrimPlan)) { if (-not $why.ContainsKey($p.Name)) { $why[$p.Name] = $p.Why } } } catch {}
    $keep = @(Get-RegValueNames $script:SvcTrimKeep)                          # turned back on by hand: the user wants it
    $run = @(Get-CimInstance Win32_Service -ErrorAction Stop | Where-Object { $_.State -eq 'Running' })
    $cand = @()
    foreach ($s in $run) {
        $n = "$($s.Name)"; $base = $n
        if ($n -match '^(.+)_[0-9a-fA-F]{4,8}$' -and $why.ContainsKey($Matches[1])) { $base = $Matches[1] }
        if (-not $why.ContainsKey($base)) { continue }
        if (($script:NeverTouch -contains $base) -or (Test-ServiceOffLimits $base) -or ($keep -contains $base)) { continue }
        if ($base -eq 'WlanSvc' -and (Test-WifiInUse)) { continue }
        $cand += [pscustomobject]@{ Name = $n; Base = $base; Display = "$($s.DisplayName)"; Why = "$($why[$base])" }
    }
    $set = @{}; foreach ($c in $cand) { $set[$c.Name] = $true }
    $out = @()
    foreach ($c in $cand) {
        $ok = $true
        try { foreach ($d in @(Get-Service -Name $c.Name -DependentServices -ErrorAction Stop | Where-Object { "$($_.Status)" -eq 'Running' })) { if (-not $set.ContainsKey("$($d.Name)")) { $ok = $false } } } catch {}
        if ($ok) { $out += $c }
    }
    return $out
}
# Lab: measurements, and a detector for settings left by other tweak tools
$script:SubProc      = '54533251-82be-4824-96c1-47b60b740d00'
$script:IdleDisable  = '5d76a2ca-e8c0-402f-a133-2158492d58ad'
$script:IdleStateMax = '9943e905-9a30-4ec1-9b99-44dd3b76f7a2'
$script:KernelKey    = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\kernel'
$script:MemKey       = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management'
$script:MouseKey     = 'HKCU:\Control Panel\Mouse'
$script:GamesTask    = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games'
$script:FolkKernel   = @('DistributeTimers','DpcTimeout','IdealDpcRate','MaximumDpcQueueDepth','MinimumDpcRate','DpcWatchdogProfileOffset','DpcWatchdogPeriod',
                         'SerializeTimerExpiration','InterruptSteeringDisabled','MaxDynamicTickDuration','MaximumSharedReadyQueueSize','BufferSize','IoQueueWorkItem')
$script:IfeoKey      = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options'
$script:SysExes      = @('csrss.exe','dwm.exe','lsass.exe','audiodg.exe','winlogon.exe','svchost.exe')
$script:FolkMem      = @('LargeSystemCache','IoPageLockLimit','CacheUnmapBehindLengthInMB','SecondLevelDataCache','ModifiedWriteMaximum','SystemPages','PoolUsageMaximum')

function New-Tweak([string]$Id,[string]$Sev,[string]$Title,[string]$Found,[string]$Why,[string]$Fix) {
    [pscustomobject]@{ Id = $Id; Sev = $Sev; Title = $Title; Found = $Found; Why = $Why; Fix = $Fix }
}

# Sev: harm = costs performance or stability, pointless = does nothing, note = worth knowing. Fix: reg / power / cmd =
# this app can put it back; boot / ifeo = it lives where this app never writes; manual = uninstall the tool.
function Get-ForeignTweaks {
    $out = @()
    # boot timer flags (bcdedit is read here, never written)
    $bcd = ''; try { $bcd = (& bcdedit.exe /enum '{current}' 2>$null) -join "`n" } catch {}
    $flags = @(); foreach ($f in 'useplatformclock','disabledynamictick','useplatformtick','tscsyncpolicy') { if ($bcd -match "(?im)^$f\s+(\S+)") { $flags += "$f $($Matches[1])" } }
    if ($flags.Count) { $out += New-Tweak 'bootclock' 'harm' 'Boot clock options' ($flags -join ', ') 'Debugging options that force a slower clock source or a fixed tick. They cost frame rate and fix nothing on a healthy PC.' 'boot' }
    $tools = @()
    foreach ($n in 'STR','Set Timer Resolution Service','SetTimerResolutionService','TimerResolution') { if ($null -ne (Read-DetValLive "HKLM:\SYSTEM\CurrentControlSet\Services\$n" 'Start')) { $tools += "$n (service)" } }
    try { foreach ($p in @(Get-Process -Name 'SetTimerResolution','TimerTool','Intelligent standby list cleaner ISLC','MeasureSleep' -ErrorAction SilentlyContinue)) { $tools += "$($p.ProcessName) (running)" } } catch {}
    if ($tools.Count) { $out += New-Tweak 'timertool' 'pointless' 'Timer-resolution tool' (($tools | Select-Object -Unique) -join ', ') 'Since Windows 10 2004 a raised timer only applies to the program that asked for it, so a separate tool changes nothing for a game.' 'manual' }
    if ((Read-DetValLive $script:KernelKey 'GlobalTimerResolutionRequests') -eq 1) { $out += New-Tweak 'globaltimer' 'harm' 'Global timer requests' 'GlobalTimerResolutionRequests = 1' 'Makes one program''s timer request apply to every process again: more wake-ups and power for all of them.' 'reg' }
    $v = Read-DetValLive 'HKLM:\SYSTEM\CurrentControlSet\Control\PriorityControl' 'Win32PrioritySeparation'
    if ($null -ne $v) {
        $b = [int]$v -band 0x3F; $sep = $b -band 3; $len = ($b -shr 2) -band 3; $int = ($b -shr 4) -band 3
        if ($sep -ne 2 -or $len -eq 2 -or $int -eq 1) {
            $desc = '0x{0:X}: {1} quanta, {2}, foreground boost {3}' -f [int]$v, $(if ($int -eq 1) { 'long' } else { 'short' }), $(if ($len -eq 2) { 'fixed' } else { 'variable' }), $sep
            $out += New-Tweak 'quantum' 'pointless' 'Win32PrioritySeparation' $desc 'The default already gives the foreground program the longest boost. Input arrives as interrupts and is not scheduled by this value.' 'reg'
        }
    }
    foreach ($q in @(@('kbdclass','KeyboardDataQueueSize'), @('mouclass','MouseDataQueueSize'))) {
        $v = Read-DetValLive "HKLM:\SYSTEM\CurrentControlSet\Services\$($q[0])\Parameters" $q[1]
        if ($null -ne $v -and [int]$v -ne 100) {
            $sev = 'pointless'; $why = 'The queue only matters when it overflows. Changing its size does not make input arrive sooner.'
            if ([int]$v -lt 50) { $sev = 'harm'; $why = 'A queue this small can overflow and drop input under load. It never made input arrive sooner.' }
            $out += New-Tweak "queue-$($q[0])" $sev $q[1] "$v (Windows default 100)" $why 'reg'
        }
    }
    if ((Read-DetValLive $script:KernelKey 'ThreadDpcEnable') -eq 0) { $out += New-Tweak 'threaddpc' 'pointless' 'Threaded DPCs off' 'ThreadDpcEnable = 0' 'Microsoft added threaded DPCs to lower latency under load. Switching them off is not an optimisation.' 'reg' }
    $folk = @(); foreach ($n in $script:FolkKernel) { if ($null -ne (Read-DetValLive $script:KernelKey $n)) { $folk += $n } }
    if ($folk.Count) { $out += New-Tweak 'kernelvals' 'pointless' 'Undocumented kernel values' ($folk -join ', ') 'No Windows install sets these. They come from tweak packs and have no documented effect on a game.' 'reg' }
    $folk = @(); foreach ($n in $script:FolkMem) { $v = Read-DetValLive $script:MemKey $n; if ($null -ne $v -and "$v" -ne '0') { $folk += "$n=$v" } }
    if ($folk.Count) { $out += New-Tweak 'memvals' 'pointless' 'Memory-manager values' ($folk -join ', ') 'Left over from Windows XP-era guides. On a 64-bit PC they do nothing, or shrink the memory left for the game.' 'reg' }
    $pf = Read-DetValLive $script:MemKey 'PagingFiles'
    $exist = Read-DetValLive $script:MemKey 'ExistingPageFiles'
    if ($null -ne $pf -and (("$(@($pf) -join '')").Trim() -eq '')) { $out += New-Tweak 'nopagefile' 'harm' 'No paging file' 'PagingFiles is empty' 'With no paging file a game that asks for more memory than is free crashes or stutters instead. Several games are known to hitch without one.' 'reg' }
    $idle = Get-PowerValue $script:SubProc $script:IdleDisable
    if ($idle -eq 1) { $out += New-Tweak 'idleoff' 'harm' 'CPU idle states off' 'the active power plan never lets a core sleep' 'Every core spins at full power. On Ryzen (PBO) and Intel (Turbo) the busy cores usually boost lower as a result, and the CPU runs hotter.' 'power' }
    $rt = Read-DetValLive $script:MouseKey 'RawMouseThrottleEnabled'
    if ($null -ne $rt -and [int]$rt -eq 0) { $out += New-Tweak 'mousethrottle' 'harm' 'Background mouse throttle off' 'RawMouseThrottleEnabled = 0' 'Windows 11 limits how often background programs are sent mouse movement. With that off, every program listening gets the full polling rate, which is what made high polling-rate mice stutter games.' 'reg' }
    $pr = Read-DetValLive $script:GamesTask 'Priority'; $sc = Read-DetValLive $script:GamesTask 'Scheduling Category'
    if (($null -ne $pr -and [int]$pr -ne 2) -or ($null -ne $sc -and "$sc" -ne 'Medium')) { $out += New-Tweak 'mmcssgames' 'pointless' 'Multimedia "Games" task' "Priority=$pr, Scheduling Category=$sc" 'Only programs that register with the multimedia scheduler under this task are affected. Almost no game does.' 'reg' }
    try { $t = (& fsutil.exe behavior query DisableDeleteNotify 2>$null) -join ' '; if ($t -match 'DisableDeleteNotify\s*=\s*1') { $out += New-Tweak 'trimoff' 'harm' 'TRIM off' 'DisableDeleteNotify = 1' 'An SSD that is never told which blocks are free gets slower as it fills, and wears faster.' 'cmd' } } catch {}
    try { $ts = Get-NetTCPSetting -SettingName Internet -ErrorAction Stop; if ("$($ts.AutoTuningLevelLocal)" -eq 'Disabled') { $out += New-Tweak 'autotuning' 'harm' 'TCP auto-tuning off' 'AutoTuningLevelLocal = Disabled' 'Caps download speed on fast connections. Game traffic is UDP and never used it.' 'cmd' } } catch {}
    # priority overrides on system processes (Image File Execution Options is read here, never written)
    $hits = @()
    foreach ($exe in $script:SysExes) { $c = Read-DetValLive "$script:IfeoKey\$exe\PerfOptions" 'CpuPriorityClass'; if ($null -ne $c) { $hits += "$exe=$c" } }
    if ($hits.Count) { $out += New-Tweak 'syspriority' 'harm' 'Priority overrides on Windows processes' ($hits -join ', ') 'Raising a critical Windows process above everything else takes CPU time from the game, and a hang in it takes the PC down.' 'ifeo' }
    $pins = @()
    foreach ($ven in @(Get-RegSubKeyNames 'HKLM:\SYSTEM\CurrentControlSet\Enum\PCI')) {
        foreach ($inst in @(Get-RegSubKeyNames "HKLM:\SYSTEM\CurrentControlSet\Enum\PCI\$ven")) {
            $dk = "HKLM:\SYSTEM\CurrentControlSet\Enum\PCI\$ven\$inst"
            $pol = Read-DetValLive "$dk\Device Parameters\Interrupt Management\Affinity Policy" 'DevicePolicy'
            $pri = Read-DetValLive "$dk\Device Parameters\Interrupt Management\Affinity Policy" 'DevicePriority'
            if (($null -ne $pol -and [int]$pol -eq 4) -or ($null -ne $pri -and [int]$pri -ne 0 -and [int]$pri -ne 2)) {
                $nm = "$(Read-DetValLive $dk 'DeviceDesc')" -replace '^@[^;]*;', ''; if (-not $nm) { $nm = $ven }
                $pins += "$nm" + $(if ($null -ne $pol -and [int]$pol -eq 4) { ' (pinned to chosen cores)' } else { " (priority $pri)" })
            }
        }
    }
    if ($pins.Count) { $out += New-Tweak 'irqpins' 'note' 'Interrupts pinned by another tool' ($pins -join '; ') 'A device''s interrupts were tied to chosen cores or given a raised priority. That can help or hurt; it is listed so you know it is there.' 'manual' }
    return $out
}

function Repair-ForeignTweak([string]$Id) {
    switch -Regex ($Id) {
        '^globaltimer$'   { Remove-RegValue $script:KernelKey 'GlobalTimerResolutionRequests'; return $true }
        '^quantum$'       { Set-Reg -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\PriorityControl' -Name 'Win32PrioritySeparation' -Value 2; return $true }
        '^queue-kbdclass$' { Remove-RegValue 'HKLM:\SYSTEM\CurrentControlSet\Services\kbdclass\Parameters' 'KeyboardDataQueueSize'; return $true }
        '^queue-mouclass$' { Remove-RegValue 'HKLM:\SYSTEM\CurrentControlSet\Services\mouclass\Parameters' 'MouseDataQueueSize'; return $true }
        '^threaddpc$'     { Remove-RegValue $script:KernelKey 'ThreadDpcEnable'; return $true }
        '^kernelvals$'    { foreach ($n in $script:FolkKernel) { if ($null -ne (Read-DetValLive $script:KernelKey $n)) { Remove-RegValue $script:KernelKey $n } }; return $true }
        '^memvals$'       { foreach ($n in $script:FolkMem) { if ($null -ne (Read-DetValLive $script:MemKey $n)) { Remove-RegValue $script:MemKey $n } }; return $true }
        '^nopagefile$'    { Set-Reg -Path $script:MemKey -Name 'PagingFiles' -Value @('?:\pagefile.sys') -Type 'MultiString'; return $true }
        '^idleoff$'       { [void](Set-PowerValue $script:SubProc $script:IdleDisable 0 'AC' 'CPU idle states back on'); [void](Set-PowerValue $script:SubProc $script:IdleDisable 0 'DC'); & powercfg.exe /setactive SCHEME_CURRENT; return $true }
        '^mousethrottle$' { foreach ($n in 'RawMouseThrottleEnabled','RawMouseThrottleForced','RawMouseThrottleDuration','RawMouseThrottleLeeway') { if ($null -ne (Read-DetValLive $script:MouseKey $n)) { Remove-RegValue $script:MouseKey $n } }; return $true }
        '^mmcssgames$'    { Set-Reg -Path $script:GamesTask -Name 'Priority' -Value 2; Set-Reg -Path $script:GamesTask -Name 'Scheduling Category' -Value 'Medium' -Type 'String'; Set-Reg -Path $script:GamesTask -Name 'SFIO Priority' -Value 'Normal' -Type 'String'; return $true }
        '^trimoff$'       { & fsutil.exe behavior set DisableDeleteNotify 0 | Out-Null; return $true }
        '^autotuning$'    { try { Set-NetTCPSetting -SettingName Internet -AutoTuningLevelLocal Normal -ErrorAction Stop; return $true } catch { return $false } }
        # The next two live where this app otherwise never writes (boot settings, Image File Execution Options).
        # Putting exactly these values back to the Windows default is the one exception, and only when asked for by
        # name here.
        '^bootclock$'     { $bcd = ''; try { $bcd = (& bcdedit.exe /enum '{current}' 2>$null) -join "`n" } catch {}
                            foreach ($f in 'useplatformclock','disabledynamictick','useplatformtick','tscsyncpolicy') { if ($bcd -match "(?im)^$f\s+(\S+)") { Write-Line "BOOT removed $f (it was $($Matches[1])). Not covered by Undo: set it again with bcdedit if you ever want it back." 'INFO'; $null = & bcdedit.exe /deletevalue '{current}' $f 2>&1 } }
                            return $true }
        '^syspriority$'   { foreach ($exe in $script:SysExes) { $k = "$script:IfeoKey\$exe\PerfOptions"; foreach ($n in 'CpuPriorityClass','IoPriority','PagePriority') { if ($null -ne (Read-DetValLive $k $n)) { Remove-RegValue $k $n } } }; return $true }
        default           { return $false }
    }
}

# Raw counters twice, so nothing depends on the display language
function Get-CoreSample {
    $h = @{}
    foreach ($r in @(Get-CimInstance -ClassName Win32_PerfRawData_Counters_ProcessorInformation -ErrorAction Stop)) { $h["$($r.Name)"] = $r }
    return $h
}
function Measure-Cores([int]$Seconds) {
    $a = Get-CoreSample; Start-Sleep -Seconds $Seconds; $b = Get-CoreSample
    $rows = @()
    foreach ($name in @($b.Keys)) {
        if (-not $a.ContainsKey($name)) { continue }
        $x = $a[$name]; $y = $b[$name]
        $dt = [double]$y.Timestamp_Sys100NS - [double]$x.Timestamp_Sys100NS; if ($dt -le 0) { continue }
        $sec = $dt / 1e7
        $pct = { param($p) [math]::Round((([double]$y.$p - [double]$x.$p) / $dt) * 100, 1) }
        $rows += [pscustomobject]@{
            Name = $name
            C1 = (& $pct 'PercentC1Time'); C2 = (& $pct 'PercentC2Time'); C3 = (& $pct 'PercentC3Time')
            Dpc = (& $pct 'PercentDPCTime'); Int = (& $pct 'PercentInterruptTime')
            DpcRate = [math]::Round(([double]$y.DPCsQueuedPersec - [double]$x.DPCsQueuedPersec) / $sec)
            IntRate = [math]::Round(([double]$y.InterruptsPersec - [double]$x.InterruptsPersec) / $sec)
        }
    }
    return $rows
}

# What the firmware reported about each core at boot
# Read from the event's data fields, not its text, so the display language does not matter.
function Get-CorePowerInfo {
    $rows = @(); $seen = @{}
    $evs = @(); try { $evs = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-Kernel-Processor-Power'; Id = 55 } -MaxEvents 256 -ErrorAction Stop) } catch {}
    foreach ($ev in $evs) {
        $d = @{}
        try { $x = [xml]$ev.ToXml(); foreach ($n in @($x.Event.EventData.Data)) { $d["$($n.Name)"] = "$($n.'#text')" } } catch { continue }
        $num = $d['Number']; if ($null -eq $num -or $seen.ContainsKey($num)) { continue }
        $seen[$num] = 1
        $rows += [pscustomobject]@{ Cpu = [int]$num; IdleStates = [int]$d['IdleStateCount']; MaxPerf = [int]$d['MaximumPerformancePercent']; Nominal = [int]$d['NominalFrequency'] }
    }
    return @($rows | Sort-Object Cpu)
}

# The speed a memory kit is sold as
function Get-RamRating([string]$Part) {
    $p = "$Part".Trim().ToUpper()
    if ($p -match '^F5-(\d{4})J(\d{2})')            { return @{ Speed = [int]$Matches[1]; CL = [int]$Matches[2] } }           # G.Skill   F5-6000J3038F16G
    if ($p -match '^CM[A-Z]\d+GX5M\d[A-Z](\d{4})C(\d{2})') { return @{ Speed = [int]$Matches[1]; CL = [int]$Matches[2] } }    # Corsair   CMK32GX5M2B6000C30
    if ($p -match '^KF5(\d{2})C(\d{2})')            { return @{ Speed = [int]$Matches[1] * 100; CL = [int]$Matches[2] } }     # Kingston  KF560C30BBEK2-32
    if ($p -match '^(?:CT|CP)\d+G(\d{2})C(\d{2})')  { return @{ Speed = [int]$Matches[1] * 100; CL = [int]$Matches[2] } }     # Crucial   CP16G60C36U5B
    if ($p -match '^AX5U(\d{4})C(\d{2})')           { return @{ Speed = [int]$Matches[1]; CL = [int]$Matches[2] } }           # ADATA     AX5U6000C3016G
    if ($p -match '(\d{4})HC(\d{2})')               { return @{ Speed = [int]$Matches[1]; CL = [int]$Matches[2] } }           # TeamGroup FF3D532G6000HC30DC01
    if ($p -match '^LD5[A-Z]*\d+G(\d{2})C(\d{2})')  { return @{ Speed = [int]$Matches[1] * 100; CL = [int]$Matches[2] } }     # Lexar     LD5U16G60C30LG
    if ($p -match '^F4-(\d{4})C(\d{2})')            { return @{ Speed = [int]$Matches[1]; CL = [int]$Matches[2] } }           # G.Skill DDR4
    if ($p -match '^CM[A-Z]\d+GX4M\d[A-Z](\d{4})C(\d{2})') { return @{ Speed = [int]$Matches[1]; CL = [int]$Matches[2] } }    # Corsair DDR4
    return $null
}

# What is busy right now
$script:BusyNotes = @{
    'tiworker' = 'installing Windows updates'; 'trustedinstaller' = 'installing Windows updates'; 'mousocoreworker' = 'Windows Update'
    'msmpeng' = 'Defender scanning'; 'mpcmdrun' = 'Defender scanning'; 'searchindexer' = 'search indexing'; 'searchprotocolhost' = 'search indexing'
    'compattelrunner' = 'compatibility telemetry'; 'mscorsvw' = '.NET optimisation after an update'; 'ngen' = '.NET optimisation after an update'
    'onedrive' = 'syncing files'; 'steamwebhelper' = 'Steam store / library pages'; 'steam' = 'Steam (download or shader pre-caching)'
    'dismhost' = 'Windows servicing'; 'cleanmgr' = 'disk cleanup'; 'defrag' = 'drive optimisation'; 'wsappx' = 'Store app updates'
}
$script:ProcRoles = @{
    'discord' = 'overlay'; 'gameoverlayui' = 'overlay'; 'nvidia overlay' = 'overlay'; 'nvidia share' = 'overlay'; 'gamebar' = 'overlay'; 'gamebarftserver' = 'overlay'
    'overwolf' = 'overlay'; 'medal' = 'overlay'; 'medalencoder' = 'overlay'; 'rtss' = 'overlay'; 'radeonsoftware' = 'overlay'; 'outplayed' = 'overlay'
    'hwinfo64' = 'sensors'; 'hwinfo32' = 'sensors'; 'hwmonitor' = 'sensors'; 'msiafterburner' = 'sensors'; 'aida64' = 'sensors'; 'nzxt cam' = 'sensors'; 'coretemp' = 'sensors'; 'core temp' = 'sensors'
    'fancontrol' = 'sensors'; 'argusmonitor' = 'sensors'; 'amd ryzen master' = 'sensors'; 'aisuite3' = 'sensors'; 'librehardwaremonitor' = 'sensors'; 'openhardwaremonitor' = 'sensors'
    'icue' = 'rgb'; 'armourycrate' = 'rgb'; 'armourysocketserver' = 'rgb'; 'lightingservice' = 'rgb'; 'signalrgb' = 'rgb'; 'openrgb' = 'rgb'; 'lghub' = 'rgb'; 'lghub_agent' = 'rgb'
    'razer synapse 3' = 'rgb'; 'razerappengine' = 'rgb'; 'steelseriesgg' = 'rgb'; 'msi center' = 'rgb'; 'gcc' = 'rgb'; 'mysticlight' = 'rgb'
}
function Get-ProcRole([string]$Exe) { $k = ("$Exe" -replace '\.exe$', '').ToLower(); if ($script:ProcRoles.ContainsKey($k)) { return $script:ProcRoles[$k] }; return '' }
function Get-RoleText([string]$Role) {
    switch ($Role) {
        'overlay' { return 'can draw over games, which costs the low-latency display path while it is showing' }
        'sensors' { return 'reads hardware sensors on a timer, a known source of periodic stutter' }
        'rgb'     { return 'talks to lighting and peripherals on a timer' }
        default   { return '' }
    }
}
function Measure-Busy([int]$Seconds) {
    $cores = 1; try { $cores = [int](@(Get-CimInstance -ClassName Win32_ComputerSystem -ErrorAction Stop)[0].NumberOfLogicalProcessors) } catch {}; if ($cores -lt 1) { $cores = 1 }
    $a = @{}; foreach ($p in @(Get-CimInstance -ClassName Win32_Process -ErrorAction Stop)) { $a[[int]$p.ProcessId] = $p }
    Start-Sleep -Seconds $Seconds
    $by = @{}
    foreach ($p in @(Get-CimInstance -ClassName Win32_Process -ErrorAction Stop)) {
        $id = [int]$p.ProcessId; if ($id -le 4 -or -not $a.ContainsKey($id)) { continue }
        $o = $a[$id]
        $cpu = (([double]$p.KernelModeTime + [double]$p.UserModeTime) - ([double]$o.KernelModeTime + [double]$o.UserModeTime)) / 1e7
        $io  = ([double]$p.ReadTransferCount + [double]$p.WriteTransferCount) - ([double]$o.ReadTransferCount + [double]$o.WriteTransferCount)
        if ($cpu -lt 0) { $cpu = 0 }; if ($io -lt 0) { $io = 0 }
        $n = "$($p.Name)" -replace '\.exe$', ''
        if (-not $by.ContainsKey($n)) { $by[$n] = [pscustomobject]@{ Name = $n; Cpu = 0.0; Io = 0.0 } }
        $by[$n].Cpu += $cpu; $by[$n].Io += $io
    }
    $rows = @()
    foreach ($r in $by.Values) {
        $pct = [math]::Round(($r.Cpu / $Seconds / $cores) * 100, 1); $mbs = [math]::Round($r.Io / $Seconds / 1MB, 1)
        if ($pct -lt 0.5 -and $mbs -lt 1) { continue }
        $note = ''; $k = $r.Name.ToLower(); if ($script:BusyNotes.ContainsKey($k)) { $note = $script:BusyNotes[$k] } else { $note = Get-RoleText (Get-ProcRole $r.Name) }
        $rows += [pscustomobject]@{ Name = $r.Name; Pct = $pct; Mbs = $mbs; Note = $note }
    }
    return @($rows | Sort-Object @{ Expression = { $_.Pct + $_.Mbs / 10 }; Descending = $true })
}

if ($Tweaks) {
    Write-Line 'Looking for settings left behind by other tweak tools (read-only)...' 'STEP'
    $found = @(Get-ForeignTweaks)
    foreach ($t in $found) { Write-Host ("@@TWK@@{0}|{1}|{2}|{3}|{4}|{5}" -f $t.Id, $t.Sev, $t.Title, $t.Found, $t.Why, $t.Fix); Write-Line ("{0}: {1}. {2}" -f $t.Title, $t.Found, $t.Why) $(if ($t.Sev -eq 'harm') { 'WARN' } else { 'INFO' }); try { Add-Content -Path $script:LogFile -Value "TWEAK $($t.Sev) $($t.Title): $($t.Found) [$($t.Fix)]" -ErrorAction SilentlyContinue } catch {} }
    $harm = @($found | Where-Object { $_.Sev -eq 'harm' }).Count
    Write-Host ("@@TWKSUM@@{0}|{1}" -f $found.Count, $harm)
    if ($found.Count -eq 0) { Write-Line 'Nothing found: no known harmful or pointless tweak is set on this PC.' 'OK' }
    else { Write-Line "$($found.Count) leftover setting(s) from other tools, $harm of them costing performance or stability. Nothing was changed." 'OK' }
    exit 0
}
if ($TweakFix) {
    Write-Line 'Putting leftover tweaks back to the Windows default...' 'STEP'
    $done = 0; $no = 0
    foreach ($id in @("$TweakFix" -split '[;,]' | ForEach-Object { $_.Trim() } | Where-Object { $_ })) {
        if (Repair-ForeignTweak $id) { $done++; Write-Line "TWEAK restored: $id" 'OK' } else { $no++; Write-Line "TWEAK left alone: $id (not something this app changes)" 'WARN' }
    }
    Write-UndoJournal
    Write-Line "$done setting(s) back to the Windows default$(if ($no) { ", $no left alone" }). Undo last run reverses this. Restart for all of it to apply." 'OK'
    exit 0
}
if ($CoreProbe) {
    $n = [int]$CoreProbe; if ($n -lt 2) { $n = 5 }; if ($n -gt 30) { $n = 30 }
    Write-Line "Sampling the CPU for $n seconds (read-only)..." 'STEP'
    try {
        $rows = @(Measure-Cores $n)
        $tot = $rows | Where-Object { $_.Name -eq '_Total' } | Select-Object -First 1
        $cores = @($rows | Where-Object { $_.Name -match '^\d+,\d+$' } | Sort-Object { [int](($_.Name -split ',')[1]) })
        foreach ($c in $cores) { Write-Host ("@@CORE@@{0}|{1}|{2}|{3}|{4}|{5}|{6}|{7}" -f (($c.Name -split ',')[1]), $c.C1, $c.C2, $c.C3, $c.Dpc, $c.Int, $c.DpcRate, $c.IntRate) }
        $cp = @(Get-CorePowerInfo)
        if ($cp.Count) {
            $states = ($cp | Measure-Object IdleStates -Maximum).Maximum
            $bestPerf = ($cp | Measure-Object MaxPerf -Maximum).Maximum
            $fast = @($cp | Where-Object { $_.MaxPerf -eq $bestPerf } | ForEach-Object { $_.Cpu })
            $ranked = (@($cp | Where-Object { $_.MaxPerf -ne $bestPerf }).Count -gt 0)
            Write-Host ("@@COREPWR@@{0}|{1}|{2}" -f $states, $(if ($ranked) { $fast -join ',' } else { '' }), $bestPerf)
            if ($states -le 1) { Write-Line 'The BIOS exposes only the lightest sleep state (C1): deep CPU sleep is already off at the firmware level.' 'OK' }
            else { Write-Line "The BIOS exposes $states CPU sleep states." 'OK' }
            if ($ranked) { Write-Line "Fastest cores according to the CPU: logical CPU $($fast -join ', ')." 'OK' }
        }
        $max = Get-PowerValue $script:SubProc $script:IdleStateMax; $dis = Get-PowerValue $script:SubProc $script:IdleDisable
        Write-Host ("@@IDLE@@{0}|{1}|{2}|{3}|{4}" -f $max, $dis, $tot.C1, $tot.C2, $tot.C3)
        $deep = [math]::Round([double]$tot.C2 + [double]$tot.C3, 1)
        Write-Line "CPU sleep: $($tot.C1)% of the time in light sleep (C1), $deep% in deep sleep (C2 and below)." 'OK'
        $sumD = 0.0; $sumI = 0.0; foreach ($c in $cores) { $sumD += [double]$c.DpcRate; $sumI += [double]$c.IntRate }
        if ($cores.Count -gt 1 -and $sumD -gt 0) {
            $top = $cores | Sort-Object DpcRate -Descending | Select-Object -First 1
            $share = [math]::Round(([double]$top.DpcRate / $sumD) * 100)
            $topI = $cores | Sort-Object IntRate -Descending | Select-Object -First 1
            $shareI = 0; if ($sumI -gt 0) { $shareI = [math]::Round(([double]$topI.IntRate / $sumI) * 100) }
            Write-Host ("@@CORESUM@@{0}|{1}|{2}|{3}|{4}|{5}" -f (($top.Name -split ',')[1]), $share, (($topI.Name -split ',')[1]), $shareI, [math]::Round($sumD), [math]::Round($sumI))
            Write-Line "Driver work: CPU $((($top.Name -split ',')[1])) handles $share% of all DPCs, CPU $((($topI.Name -split ',')[1])) $shareI% of all interrupts ($([math]::Round($sumI)) interrupts a second in total)." 'OK'
        }
    } catch { Write-Line "Could not sample the CPU counters: $($_.Exception.Message)" 'WARN' }
    exit 0
}
if ($RamCheck) {
    Write-Line 'Reading the memory modules (read-only)...' 'STEP'
    try {
        $mods = @(Get-CimInstance -ClassName Win32_PhysicalMemory -ErrorAction Stop)
        $slots = 0; try { foreach ($ar in @(Get-CimInstance -ClassName Win32_PhysicalMemoryArray -ErrorAction Stop)) { $slots += [int]$ar.MemoryDevices } } catch {}
        $below = 0; $unknown = 0
        foreach ($m in $mods) {
            $run = [int]$m.ConfiguredClockSpeed; if ($run -le 0) { $run = [int]$m.Speed }
            $rt = Get-RamRating "$($m.PartNumber)"
            $verdict = 'unknown'
            if ($null -eq $rt) { $unknown++ } elseif ($run -gt 0 -and $run -lt ($rt.Speed - 50)) { $verdict = 'below'; $below++ } else { $verdict = 'ok' }
            Write-Host ("@@RAM@@{0}|{1}|{2}|{3}|{4}|{5}" -f (Get-DimmName $m $mods), "$($m.PartNumber)".Trim(), $(if ($rt) { $rt.Speed } else { '' }), $(if ($rt) { $rt.CL } else { '' }), $run, $verdict)
            Write-Line ("{0}: {1}, running at {2} MT/s{3}" -f (Get-DimmName $m $mods), "$($m.PartNumber)".Trim(), $run, $(if ($rt) { ", sold as $($rt.Speed) CL$($rt.CL)" } else { '' })) 'INFO'
        }
        $locs = @($mods | ForEach-Object { "$($_.DeviceLocator)" })
        $wrongSlots = ($mods.Count -eq 2 -and $slots -eq 4 -and @($locs | Where-Object { $_ -match '[AB]1\b' }).Count -eq 2)
        Write-Host ("@@RAMSUM@@{0}|{1}|{2}|{3}|{4}" -f $mods.Count, $slots, $below, $unknown, [int]$wrongSlots)
        if ($below) { $m0 = $mods | Select-Object -First 1; $r0 = Get-RamRating "$($m0.PartNumber)"; Write-Line "Memory is running at $([int]$m0.ConfiguredClockSpeed) MT/s but the kit is sold as $($r0.Speed) CL$($r0.CL). Unless that was lowered on purpose, switch on EXPO / XMP in the BIOS." 'WARN' }
        elseif ($unknown -eq $mods.Count) { Write-Line 'Could not tell the rated speed from the part number. Compare the speed on the My PC page with the label on the kit.' 'INFO' }
        else { Write-Line 'Memory is running at the speed the kit is sold as.' 'OK' }
        if ($mods.Count -eq 1 -and $slots -ge 2) { Write-Line 'One memory module: the PC runs in single-channel mode. A second matching module raises minimum frame rates more than any setting here.' 'WARN' }
        if ($wrongSlots) { Write-Line 'Two modules in the first slot of each channel (A1 / B1). Most four-slot boards want two modules in A2 / B2: check the manual, the wrong pair can limit the speed that is stable.' 'WARN' }
    } catch { Write-Line "Could not read the memory modules: $($_.Exception.Message)" 'WARN' }
    exit 0
}
if ($BusyNow) {
    $n = [int]$BusyNow; if ($n -lt 2) { $n = 5 }; if ($n -gt 30) { $n = 30 }
    Write-Line "Watching what is busy for $n seconds (read-only)..." 'STEP'
    try {
        $rows = @(Measure-Busy $n)
        foreach ($r in ($rows | Select-Object -First 12)) { Write-Host ("@@BUSY@@{0}|{1}|{2}|{3}" -f $r.Name, $r.Pct, $r.Mbs, $r.Note); Write-Line ("{0}: {1}% of the CPU{2}{3}" -f $r.Name, $r.Pct, $(if ($r.Mbs -ge 1) { ", $($r.Mbs) MB/s of disk" } else { '' }), $(if ($r.Note) { " ($($r.Note))" } else { '' })) 'INFO' }
        $named = @($rows | Where-Object { $_.Note })
        Write-Host ("@@BUSYSUM@@{0}|{1}" -f $rows.Count, $named.Count)
        if ($rows.Count -eq 0) { Write-Line 'Nothing in the background is using the CPU or the disk right now.' 'OK' }
        else { Write-Line "$($rows.Count) program(s) busy in the background$(if ($named.Count) { ': ' + (($named | Select-Object -First 3 | ForEach-Object { "$($_.Name) ($($_.Note))" }) -join ', ') })." 'OK' }
    } catch { Write-Line "Could not sample the running programs: $($_.Exception.Message)" 'WARN' }
    exit 0
}

# Which controller each input device hangs off
function Get-UsbControllerKind([string]$PciId) {
    if ($PciId -match 'VEN_1022&DEV_(149C|15B6|15B7|15B8)') { return 'cpu' }
    if ($PciId -match 'VEN_1022&DEV_43') { return 'chipset' }
    if ($PciId -match 'VEN_8086') { return 'chipset' }
    if ($PciId -match 'VEN_(1B21|1106|1912|1B73)') { return 'addon' }   # ASMedia, VIA, Renesas, Fresco: an extra controller chip
    return '?'
}
function Get-UsbMap {
    $all = @(Get-PnpDevice -PresentOnly -ErrorAction Stop)
    $kindBy = @{}
    foreach ($d in $all) {
        if ("$($d.InstanceId)" -match '^(?:HID|USB|USBSTOR|BTHUSB)\\.*?(VID_[0-9A-F]{4}&PID_[0-9A-F]{4})') {
            $k = $Matches[1].ToUpper(); $cls = "$($d.Class)"
            $kind = switch -Regex ($cls) { '^Mouse$' { 'mouse' } '^Keyboard$' { 'keyboard' } '^(MEDIA|AudioEndpoint)$' { 'audio' } '^(Camera|Image)$' { 'camera' } '^(DiskDrive|USBSTOR|WPD)$' { 'storage' } '^Bluetooth$' { 'bluetooth' } '^Net$' { 'network' } default { '' } }
            if ($kind) { $rank = @{ mouse = 6; audio = 5; camera = 4; storage = 3; keyboard = 2; bluetooth = 1; network = 1 }
                if (-not $kindBy.ContainsKey($k) -or $rank[$kind] -gt $rank[$kindBy[$k]]) { $kindBy[$k] = $kind } }
        }
    }
    $boot = @{}
    foreach ($d in $all) {
        $id = "$($d.InstanceId)"
        if ($id -notmatch '^USB\\(VID_[0-9A-F]{4}&PID_[0-9A-F]{4})(?:&MI_([0-9A-F]{2}))?\\') { continue }
        $k = $Matches[1].ToUpper(); $mi = $(if ($Matches[2]) { [Convert]::ToInt32($Matches[2], 16) } else { 0 })
        $compat = "$(@($d.CompatibleID) -join ' ')"
        $say = $(if ($compat -match '(?i)Class_03&SubClass_01&Prot_01') { 'keyboard' } elseif ($compat -match '(?i)Class_03&SubClass_01&Prot_02') { 'mouse' } else { '' })
        if ($say -and (-not $boot.ContainsKey($k) -or $mi -lt $boot[$k][0])) { $boot[$k] = @($mi, $say) }
    }
    $rows = @()
    foreach ($d in $all) {
        $id = "$($d.InstanceId)"
        if ($id -notmatch '^USB\\(VID_[0-9A-F]{4}&PID_[0-9A-F]{4})\\') { continue }
        $vp = $Matches[1].ToUpper()
        if ("$($d.Service)" -match '(?i)^usbhub') { continue }
        $hubs = 0; $ctl = ''; $cur = $id; $guard = 0
        while ($cur -and $guard -lt 12) {
            $guard++; $par = ''
            try { $par = "$((Get-PnpDeviceProperty -InstanceId $cur -KeyName 'DEVPKEY_Device_Parent' -ErrorAction Stop).Data)" } catch {}
            if (-not $par) { break }
            if ($par -like 'PCI\*') { $ctl = $par; break }
            if ($par -like 'USB\VID_*') { $hubs++ }
            $cur = $par
        }
        $name = ''; try { $name = "$((Get-PnpDeviceProperty -InstanceId $id -KeyName 'DEVPKEY_Device_BusReportedDeviceDesc' -ErrorAction Stop).Data)" } catch {}
        if (-not $name) { $name = "$($d.FriendlyName)" }
        $kind = 'other'; if ($kindBy.ContainsKey($vp)) { $kind = $kindBy[$vp] }
        if ($kind -in 'mouse', 'keyboard') {
            if ($boot.ContainsKey($vp)) { $kind = $boot[$vp][1] }
            if ($vp -match '^VID_(056A|28BD|256C|5543|2FEB)' -or $name -match '(?i)\b(Intuos|Cintiq|Wacom|Huion|XP-?Pen|Gaomon|Veikk)\b') { $kind = 'tablet' }      # Wacom, XP-Pen, Huion, UC-Logic, Veikk
            elseif ($vp -match '^VID_31E3' -or $name -match '(?i)\b(Wooting|Keychron|DrunkDeer|keyboard|60HE|80HE)\b') { $kind = 'keyboard' }
        }
        $rows += [pscustomobject]@{ Id = $id; Name = $name; Kind = $kind; Hubs = $hubs; Ctl = $ctl }
    }
    return $rows
}
if ($UsbMap) {
    Write-Line 'Reading how the USB devices are wired (read-only)...' 'STEP'
    try {
        $rows = @(Get-UsbMap)
        $ctls = @($rows | Where-Object { $_.Ctl } | ForEach-Object { $_.Ctl } | Select-Object -Unique)
        $cname = @{}; foreach ($c in $ctls) { $n = ''; try { $n = "$((Get-PnpDevice -InstanceId $c -ErrorAction Stop).FriendlyName)" } catch {}; if (-not $n) { $n = 'USB controller' }; $cname[$c] = $n }
        $i = 0; $cnum = @{}
        foreach ($c in $ctls) {
            $i++; $cnum[$c] = $i; $kind = Get-UsbControllerKind $c; Write-Host ("@@USBCTL@@{0}|{1}|{2}" -f $i, $cname[$c], $kind)
            $where = switch ($kind) { 'cpu' { 'in the CPU' } 'chipset' { 'in the chipset' } 'addon' { 'an extra controller chip' } default { '' } }
            $devs = @($rows | Where-Object { $_.Ctl -eq $c } | Sort-Object Kind | ForEach-Object { "$($_.Name) ($($_.Kind)$(if ($_.Hubs -gt 0) { ', through a hub' }))" })
            Write-Line ("Controller {0}{1}: {2}" -f $i, $(if ($where) { " ($where)" } else { '' }), $(if ($devs.Count) { $devs -join '; ' } else { 'nothing plugged in' })) 'INFO'
        }
        foreach ($r in ($rows | Sort-Object Ctl, Kind)) { Write-Host ("@@USB@@{0}|{1}|{2}|{3}" -f $(if ($r.Ctl) { $cnum[$r.Ctl] } else { 0 }), $r.Kind, $r.Name, $r.Hubs) }
        $tips = @()
        foreach ($m in @($rows | Where-Object { $_.Kind -in 'mouse', 'tablet' })) {
            if ($m.Hubs -gt 0) { $tips += "$($m.Name) is plugged in through a hub. Plug it straight into a port on the PC." }
            $mates = @($rows | Where-Object { $_.Ctl -eq $m.Ctl -and $_.Id -ne $m.Id -and $_.Kind -in 'audio','camera','storage' })
            if ($mates.Count -gt 0 -and $ctls.Count -gt 1) { $tips += "$($m.Name) shares a USB controller with $((($mates | ForEach-Object { $_.Name }) | Select-Object -Unique) -join ', '). A port on another controller keeps its polling steadier while those are busy." }
            elseif ($mates.Count -gt 0) { $tips += "$($m.Name) shares the only USB controller with $((($mates | ForEach-Object { $_.Name }) | Select-Object -Unique) -join ', '). Nothing to move it to on this PC." }
        }
        foreach ($m in @($rows | Where-Object { $_.Kind -eq 'mouse' -and $_.Name -match '(?i)receiver|dongle|wireless|lightspeed|hyperspeed|2\.4' })) {
            if (@($rows | Where-Object { $_.Kind -eq 'storage' }).Count -gt 0) { $tips += "$($m.Name) is a wireless receiver and a USB drive is plugged in too. USB 3 devices radiate in the 2.4 GHz band: use the extension cable so the receiver sits by the mouse, away from the drive." }
        }
        foreach ($t in ($tips | Select-Object -Unique)) { Write-Host "@@USBTIP@@$t"; Write-Line $t 'WARN' }
        Write-Line "$($rows.Count) USB device(s) on $($ctls.Count) controller(s). $(if ($tips.Count) { "$($tips.Count) suggestion(s)." } else { 'The mouse has a controller path to itself or shares it only with low-traffic devices.' }) Nothing was changed." 'OK'
    } catch { Write-Line "Could not read the USB devices: $($_.Exception.Message)" 'WARN' }
    exit 0
}

# CPU sleeps no deeper than C1
$script:PowerMark = 'HKLM:\SOFTWARE\EventHorizon\Power'
function Enable-ShallowIdle {
    $old = Get-PowerValue $script:SubProc $script:IdleStateMax
    if ($null -eq $old) { Write-Line 'POWER this PC does not expose the idle-state limit; skipped' 'INFO'; return }
    if ($null -eq (Read-DetValLive $script:PowerMark 'IdleStateMax')) { Set-Reg -Path $script:PowerMark -Name 'IdleStateMax' -Value ([int]$old) }
    [void](Set-PowerValue $script:SubProc $script:IdleStateMax 1 'AC' 'CPU sleeps no deeper than C1 (plugged in)')
    & powercfg.exe /setactive SCHEME_CURRENT
}
function Disable-ShallowIdle {
    $old = Read-DetValLive $script:PowerMark 'IdleStateMax'; if ($null -eq $old) { $old = 0 }
    [void](Set-PowerValue $script:SubProc $script:IdleStateMax ([int]$old) 'AC' 'CPU idle-state limit back to what it was')
    & powercfg.exe /setactive SCHEME_CURRENT
    if ($null -ne (Read-DetValLive $script:PowerMark 'IdleStateMax')) { Remove-RegValue $script:PowerMark 'IdleStateMax' }
}
function Test-ShallowIdle { $v = Get-PowerValue $script:SubProc $script:IdleStateMax; if ($null -eq $v) { return '?' }; return ([int]$v -eq 1) }
if ($ShallowIdle -and -not $Detect -and -not $RevertTweaks) {
    Write-Line 'Shallow CPU sleep (-ShallowIdle)' 'STEP'
    if ($DryRun) { Write-Line 'POWER would limit the CPU to its lightest sleep state (C1) while plugged in' 'DRY' } else { Enable-ShallowIdle; Write-UndoJournal }
    Write-Host ("@@DETECT@@ShallowIdle={0}" -f $(if ((Test-ShallowIdle) -eq $true) { 1 } else { 0 }))
    exit 0
}

# Match mode: helper services of other programs
$script:HelperSvc  = '(?i)^(Corsair(Service|LLAService|CpuIdService)|iCUE.*|LGHUB.*|logi_.*|Razer.*|RzActionSvc|ArmouryCrate.*|asComSvc|AsusCertService|ASUSOptimization|AsusUpdateCheck|LightingService|ROG Live Service|AsSysCtrlService|asus.*|GigabyteUpdateService|MSI.*(Center|Service).*|NZXT.*|SteelSeriesUpdate.*|AdobeARMservice|AGSService|AGMService|AdobeUpdateService|gupdate.*|GoogleUpdater.*|edgeupdate.*|brave.*|BraveElevationService|Steam Client Service|DropboxUpdate.*|HPSupportSolutions.*|SupportAssistAgent|DellClientManagementService|LenovoVantageService|SignalRgb.*|OpenRGB.*)$'
$script:HelperKeep = '(?i)(audio|sound|nahimic|sonar|voicemeeter|dolby|dts|realtek|anticheat|anti-cheat|vanguard|faceit|esea|battleye|easyanticheat|vpn|wireguard|tailscale|zerotier|defender|security|firewall|backup)'
function Get-SessionExtras {
    $out = @()
    foreach ($s in @(Get-CimInstance -ClassName Win32_Service -ErrorAction Stop)) {
        if ("$($s.State)" -ne 'Running') { continue }
        $n = "$($s.Name)"; $disp = "$($s.DisplayName)"; $path = "$($s.PathName)"
        if ($path -match '(?i)\\Windows\\(System32|SysWOW64)\\') { continue }
        if ($n -notmatch $script:HelperSvc) { continue }
        if ("$n $disp $path" -match $script:HelperKeep) { continue }
        if (Test-ServiceOffLimits $n) { continue }
        $out += [pscustomobject]@{ Name = $n; Display = $disp }
    }
    return $out
}
# Match recorder
# Counter names are translated on non-English Windows, so each path is built from the Perflib index tables.
$script:RecName = 'EventHorizonMatch'
$script:RecWant = @(
    @('freq',  'Processor Information', '_Total', '% Processor Performance'),
    @('dpc',   'Processor Information', '_Total', '% DPC Time'),
    @('int',   'Processor Information', '_Total', '% Interrupt Time'),
    @('fault', 'Memory', '', 'Pages Input/sec'),
    @('disk',  'PhysicalDisk', '_Total', 'Avg. Disk sec/Transfer'),
    @('proc',  'Process', '*', '% Processor Time'),
    @('pid',   'Process', '*', 'ID Process'),
    @('gpu',   'GPU Engine', '*engtype_3D', 'Utilization Percentage'))
function Get-PerfNameMap {
    $en = @(); $loc = @()
    try { $en = @((Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Perflib\009' -Name 'Counter' -ErrorAction Stop).Counter) } catch {}
    try { $loc = @((Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Perflib\CurrentLanguage' -Name 'Counter' -ErrorAction Stop).Counter) } catch {}
    $byIdx = @{}; for ($i = 0; $i + 1 -lt $loc.Count; $i += 2) { $byIdx["$($loc[$i])"] = "$($loc[$i + 1])" }
    $map = @{}; for ($i = 0; $i + 1 -lt $en.Count; $i += 2) { $name = "$($en[$i + 1])"; if (-not $map.ContainsKey($name)) { $idx = "$($en[$i])"; $map[$name] = $(if ($byIdx.ContainsKey($idx)) { $byIdx[$idx] } else { $name }) } }
    return $map
}
function Get-RecPaths {
    $map = Get-PerfNameMap; $out = @()
    foreach ($w in $script:RecWant) {
        $obj = $w[1]; if ($map.ContainsKey($obj)) { $obj = $map[$obj] }; $ctr = $w[3]; if ($map.ContainsKey($ctr)) { $ctr = $map[$ctr] }
        $inst = ''; if ($w[2]) { $inst = "($($w[2]))" }
        $out += [pscustomobject]@{ Kind = $w[0]; Path = "\$obj$inst\$ctr"; Object = $obj; Counter = $ctr }
    }
    return $out
}
function Split-CsvLine([string]$Line) { $l = $Line.Trim(); if ($l.StartsWith('"')) { $l = $l.Substring(1) }; if ($l.EndsWith('"')) { $l = $l.Substring(0, $l.Length - 1) }; return [regex]::Split($l, '","') }
function Read-MatchLog([string]$Csv, $Paths, [string]$Game) {
    $lines = [IO.File]::ReadAllLines($Csv); if ($lines.Count -lt 5) { return @() }
    $head = Split-CsvLine $lines[0]
    $col = @{}; $procCols = @{}; $pidCols = @{}; $gpuCols = @{}
    for ($i = 1; $i -lt $head.Count; $i++) {
        $h = $head[$i]
        foreach ($p in $Paths) {
            if ($p.Kind -eq 'proc') { if ($h -match ('\\' + [regex]::Escape($p.Object) + '\((.+)\)\\' + [regex]::Escape($p.Counter) + '$')) { $procCols[$i] = $Matches[1] } }
            elseif ($p.Kind -eq 'pid') { if ($h -match ('\\' + [regex]::Escape($p.Object) + '\((.+)\)\\' + [regex]::Escape($p.Counter) + '$')) { $pidCols[$i] = $Matches[1] } }
            elseif ($p.Kind -eq 'gpu') { if ($h -match ('\\' + [regex]::Escape($p.Object) + '\(pid_(\d+)_.*\)\\' + [regex]::Escape($p.Counter) + '$')) { $gpuCols[$i] = [int]$Matches[1] } }
            elseif ($h.EndsWith($p.Path)) { $col[$p.Kind] = $i }
        }
    }
    $n = $lines.Count - 1; $t = New-Object string[] $n; $rows = New-Object object[] $n
    for ($r = 0; $r -lt $n; $r++) { $f = Split-CsvLine $lines[$r + 1]; $t[$r] = ($f[0] -replace '^\S+\s+', '' -replace '\.\d+$', ''); $rows[$r] = $f }
    $num = { param($f, $i) $v = 0.0; if ($i -lt $f.Count) { [void][double]::TryParse(("$($f[$i])".Trim() -replace ',', '.'), [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$v) }; $v }
    $finds = @()
    $scan = { param($idx, $limit, $kind, $what, $minSecs, $fmt)
        $start = -1; $peak = 0.0
        for ($r = 0; $r -le $n; $r++) {
            $v = if ($r -lt $n) { & $num $rows[$r] $idx } else { -1 }
            if ($v -gt $limit) { if ($start -lt 0) { $start = $r; $peak = $v } elseif ($v -gt $peak) { $peak = $v } }
            elseif ($start -ge 0) { $len = $r - $start; if ($len -ge $minSecs) { [pscustomobject]@{ Time = $t[$start]; Kind = $kind; What = $what; Peak = ($fmt -f $peak); Secs = $len; Score = $len * $peak / $limit } }; $start = -1 }
        }
    }
    foreach ($i in $procCols.Keys) {
        $name = $procCols[$i] -replace '#\d+$', ''
        if ($name -match '^(?i)(Idle|_Total|System)$' -or ($Game -and $name -ieq $Game)) { continue }
        $finds += @(& $scan $i 25 'program' $name 2 '{0:0}% of a core')
    }
    if ($gpuCols.Count) {
        $nameOf = @{}; foreach ($i in $pidCols.Keys) { for ($r = 0; $r -lt $n; $r++) { $v = [int](& $num $rows[$r] $i); if ($v -gt 0) { $nameOf[$v] = ($pidCols[$i] -replace '#\d+$', ''); break } } }
        $byPid = @{}; foreach ($i in $gpuCols.Keys) { $id = $gpuCols[$i]; if (-not $byPid.ContainsKey($id)) { $byPid[$id] = @() }; $byPid[$id] += $i }
        foreach ($id in $byPid.Keys) {
            $name = if ($nameOf.ContainsKey($id)) { $nameOf[$id] } else { "process $id" }
            if (($Game -and $name -ieq $Game) -or $name -match '^(?i)(dwm|csrss)$') { continue }
            $start = -1; $peak = 0.0
            for ($r = 0; $r -le $n; $r++) {
                $v = -1.0; if ($r -lt $n) { $v = 0.0; foreach ($i in $byPid[$id]) { $v += (& $num $rows[$r] $i) } }
                if ($v -gt 8) { if ($start -lt 0) { $start = $r; $peak = $v } elseif ($v -gt $peak) { $peak = $v } }
                elseif ($start -ge 0) { $len = $r - $start; if ($len -ge 3) { $finds += [pscustomobject]@{ Time = $t[$start]; Kind = 'gpu'; What = "$name drawing on the graphics card"; Peak = ('{0:0}% of the graphics card' -f $peak); Secs = $len; Score = $len * $peak / 8 } }; $start = -1 }
            }
        }
    }
    if ($col.ContainsKey('dpc'))   { $finds += @(& $scan $col['dpc'] 3 'drivers' 'driver work (DPCs)' 1 '{0:0.0}% of the CPU') }
    if ($col.ContainsKey('fault')) { $finds += @(& $scan $col['fault'] 500 'paging' 'memory read back from disk' 1 '{0:0} pages a second') }
    if ($col.ContainsKey('disk'))  { $finds += @(& $scan $col['disk'] 0.05 'disk' 'slow disk' 1 '{0:0.00} s per transfer') }
    if ($col.ContainsKey('freq')) {
        $vals = @(); for ($r = 0; $r -lt $n; $r++) { $vals += (& $num $rows[$r] $col['freq']) }
        $med = (@($vals | Sort-Object))[[int]($n / 2)]
        if ($med -gt 0) {
            $start = -1; $low = 0.0
            for ($r = 0; $r -le $n; $r++) {
                $v = if ($r -lt $n) { $vals[$r] } else { $med }
                if ($v -lt $med * 0.85) { if ($start -lt 0) { $start = $r; $low = $v } elseif ($v -lt $low) { $low = $v } }
                elseif ($start -ge 0) { $len = $r - $start; if ($len -ge 2) { $finds += [pscustomobject]@{ Time = $t[$start]; Kind = 'clock'; What = 'CPU clock dropped'; Peak = ('{0:0}% of its usual speed' -f ($low / $med * 100)); Secs = $len; Score = $len * 2 } }; $start = -1 }
            }
        }
    }
    return @($finds | Sort-Object Score -Descending)
}
function Test-MatchRecorder { return [IO.File]::Exists((Join-Path (Join-Path $LogDir 'match') 'recording.txt')) }
function Start-MatchRecorder {
    $paths = @(Get-RecPaths)
    $dir = Join-Path $LogDir 'match'; if (-not [IO.Directory]::Exists($dir)) { [void][IO.Directory]::CreateDirectory($dir) }
    foreach ($old in @([IO.Directory]::GetFiles($dir, 'match*.csv'))) { try { [IO.File]::Delete($old) } catch {} }
    [IO.File]::WriteAllLines((Join-Path $dir 'columns.txt'), [string[]]@($paths | ForEach-Object { "$($_.Kind)|$($_.Path)|$($_.Object)|$($_.Counter)" }))
    $null = & logman.exe stop $script:RecName 2>&1; $null = & logman.exe delete $script:RecName 2>&1
    $cargs = @('create', 'counter', $script:RecName, '-f', 'csv', '-si', '1', '-ow', '-max', '64', '-o', (Join-Path $dir 'match'), '-c') + @($paths | ForEach-Object { $_.Path })
    $r1 = (& logman.exe @cargs 2>&1) -join ' '; $c1 = $LASTEXITCODE
    $r2 = (& logman.exe start $script:RecName 2>&1) -join ' '; $c2 = $LASTEXITCODE
    if ($c1 -eq 0 -and $c2 -eq 0) { [IO.File]::WriteAllText((Join-Path $dir 'recording.txt'), (Get-Date).ToString('o')); Write-Host '@@HW@@recorder=1'; return $true }
    Write-Host '@@HW@@recorder=0'; Write-Line "The recorder did not start: $r1 $r2" 'WARN'; return $false
}
function Stop-MatchRecorder([string]$Game) {
    $null = & logman.exe stop $script:RecName 2>&1; $null = & logman.exe delete $script:RecName 2>&1
    Write-Host '@@HW@@recorder=0'
    $dir = Join-Path $LogDir 'match'
    try { [IO.File]::Delete((Join-Path $dir 'recording.txt')) } catch {}
    $csv = $null; if ([IO.Directory]::Exists($dir)) { $csv = @([IO.Directory]::GetFiles($dir, 'match*.csv') | Sort-Object { [IO.File]::GetLastWriteTimeUtc($_) } -Descending) | Select-Object -First 1 }
    if (-not $csv) { Write-Line 'No recording was found.' 'WARN'; return }
    $paths = @(); foreach ($l in @([IO.File]::ReadAllLines((Join-Path $dir 'columns.txt')))) { $f = $l -split '\|'; if ($f.Count -ge 4) { $paths += [pscustomobject]@{ Kind = $f[0]; Path = $f[1]; Object = $f[2]; Counter = $f[3] } } }
    $finds = @(Read-MatchLog $csv $paths $Game)
    foreach ($f in ($finds | Select-Object -First 10)) {
        Write-Host ("@@REC@@{0}|{1}|{2}|{3}|{4}" -f $f.Time, $f.Kind, $f.What, $f.Peak, $f.Secs)
        Write-Line ("{0}  {1}, {2}, for {3} s" -f $f.Time, $f.What, $f.Peak, $f.Secs) 'INFO'
    }
    Write-Host ("@@RECSUM@@{0}" -f $finds.Count)
    if ($finds.Count -eq 0) { Write-Line 'Recording: nothing in the background stood out.' 'OK' }
    else { $f = $finds[0]; Write-Line "Recording: $($finds.Count) thing(s) stood out. Biggest: $($f.What) at $($f.Time) for $($f.Secs) s ($($f.Peak))." 'OK' }
}
if ($RecStart) {
    Write-Line 'Starting the match recorder (Windows logs one line a second; this app can be closed)...' 'STEP'
    if (Start-MatchRecorder) { Write-Line 'Recorder running. Play, then come back and press Stop.' 'OK' }
    exit 0
}
if ($RecStop) {
    Write-Line 'Stopping the match recorder and reading what it saw...' 'STEP'
    Stop-MatchRecorder "$RecGame"
    exit 0
}

# Hardware that is present, has a driver loaded, and is not used
$script:DevMark = 'HKLM:\SOFTWARE\EventHorizon\Devices'
function Get-DevicePlan {
    $out = @()
    if (Test-IsLaptop) { return $out }
    try {
        $vc = @(Get-CimInstance -ClassName Win32_VideoController -ErrorAction Stop)
        $live = @($vc | Where-Object { [int]$_.CurrentHorizontalResolution -gt 0 })
        foreach ($v in $vc) {
            $igpu = ("$($v.Name)" -match '(?i)Radeon\(TM\) Graphics$|UHD Graphics|Iris|Intel\(R\) Graphics') -and ("$($v.PNPDeviceID)" -match 'VEN_(1002|8086)')
            if ($igpu -and [int]$v.CurrentHorizontalResolution -le 0 -and @($live | Where-Object { $_.PNPDeviceID -ne $v.PNPDeviceID }).Count -gt 0) {
                $out += [pscustomobject]@{ Id = "$($v.PNPDeviceID)"; Kind = 'igpu'; Name = "$($v.Name)"; Why = 'Integrated graphics with no screen plugged into the motherboard. Its driver and helper processes load for nothing. Leave it on if you encode or record with it.' }
            }
        }
    } catch {}
    try {
        $na = @(Get-NetAdapter -Physical -ErrorAction Stop)
        $wiredUp = @($na | Where-Object { "$($_.Status)" -eq 'Up' -and "$($_.PhysicalMediaType)" -notmatch '802\.11' }).Count -gt 0
        foreach ($a in $na) {
            if ("$($a.PhysicalMediaType)" -match '802\.11' -and "$($a.Status)" -ne 'Up' -and $wiredUp -and $a.PnPDeviceID) {
                $out += [pscustomobject]@{ Id = "$($a.PnPDeviceID)"; Kind = 'wifi'; Name = "$($a.InterfaceDescription)"; Why = 'Wi-Fi card not connected while the PC is on a cable. Its driver still scans for networks in the background.' }
            }
        }
    } catch {}
    try {
        $pnp = @(Get-CimInstance -ClassName Win32_PnPEntity -ErrorAction Stop | Where-Object { "$($_.PNPClass)" -eq 'Bluetooth' -and $_.Present })
        $paired = @($pnp | Where-Object { "$($_.PNPDeviceID)" -match '^(BTHENUM|BTHLE)\\DEV_' }).Count
        if ($paired -eq 0) {
            foreach ($r in @($pnp | Where-Object { "$($_.PNPDeviceID)" -match '^(USB|PCI)\\' })) {
                $out += [pscustomobject]@{ Id = "$($r.PNPDeviceID)"; Kind = 'bluetooth'; Name = "$($r.Name)"; Why = 'Bluetooth radio with nothing paired to it.' }
            }
        }
    } catch {}
    return $out
}
if ($DevicePlan) {
    Write-Line 'Looking for hardware that is switched on but not used (read-only)...' 'STEP'
    $plan = @(Get-DevicePlan)
    foreach ($p in $plan) { Write-Host ("@@DEV@@{0}|{1}|{2}|{3}|{4}" -f $p.Id, $p.Kind, $p.Name, $p.Why, 0); Write-Line "$($p.Name): $($p.Why)" 'INFO' }
    foreach ($n in @(Get-RegValueNames $script:DevMark)) { Write-Host ("@@DEV@@{0}|{1}|{2}|{3}|{4}" -f $n, (Read-DetValLive $script:DevMark $n), '', 'Switched off by this app.', 1); Write-Line "Switched off by this app: $(Read-DetValLive $script:DevMark $n) ($n)" 'INFO' }
    Write-Line "$($plan.Count) unused device(s) found. Nothing was changed." 'OK'
    exit 0
}
if ($DeviceOff) {
    $plan = @(Get-DevicePlan)
    foreach ($id in @("$DeviceOff" -split ';' | ForEach-Object { $_.Trim() } | Where-Object { $_ })) {
        $p = $plan | Where-Object { $_.Id -eq $id } | Select-Object -First 1
        if (-not $p) { Write-Line "DEV  refused: $id is not on the list of unused devices" 'WARN'; continue }
        $r = (& pnputil.exe /disable-device "$id" 2>&1) -join ' '
        if ($LASTEXITCODE -eq 0) { Set-Reg -Path $script:DevMark -Name $id -Value $p.Kind -Type 'String'; Write-Line "DEV  switched off: $($p.Name)" 'OK' } else { Write-Line "DEV  could not switch off $($p.Name): $r" 'WARN' }
    }
    Write-UndoJournal; exit 0
}
if ($DeviceOn) {
    foreach ($id in @("$DeviceOn" -split ';' | ForEach-Object { $_.Trim() } | Where-Object { $_ })) {
        if ($null -eq (Read-DetValLive $script:DevMark $id)) { Write-Line "DEV  refused: $id was not switched off by this app" 'WARN'; continue }
        $what = switch ("$(Read-DetValLive $script:DevMark $id)") { 'igpu' { 'the integrated graphics' } 'wifi' { 'the Wi-Fi card' } 'bluetooth' { 'the Bluetooth radio' } default { $id } }
        $r = (& pnputil.exe /enable-device "$id" 2>&1) -join ' '
        if ($LASTEXITCODE -eq 0) { Remove-RegValue $script:DevMark $id; Write-Line "DEV  switched on again: $what" 'OK' } else { Write-Line "DEV  could not switch on $id : $r" 'WARN' }
    }
    Write-UndoJournal; exit 0
}

# Devices on a shared interrupt line instead of MSI
function Get-IrqAudit {
    $names = @{}; foreach ($e in @(Get-CimInstance -ClassName Win32_PnPEntity -ErrorAction Stop)) { $names["$($e.DeviceID)".ToUpper()] = $e }
    $byDev = @{}; $byLine = @{}
    foreach ($r in @(Get-CimInstance -ClassName Win32_PnPAllocatedResource -ErrorAction Stop)) {
        if ("$($r.Antecedent.CimClass.CimClassName)" -ne 'Win32_IRQResource') { continue }
        $irq = [uint32]$r.Antecedent.IRQNumber; $id = "$($r.Dependent.DeviceID)".ToUpper()
        if (-not $byDev.ContainsKey($id)) { $byDev[$id] = @() }; $byDev[$id] += $irq
        if ($irq -lt 0x10000) { if (-not $byLine.ContainsKey($irq)) { $byLine[$irq] = @() }; if ($byLine[$irq] -notcontains $id) { $byLine[$irq] += $id } }
    }
    $out = @()
    foreach ($id in $byDev.Keys) {
        $e = $names[$id]; if (-not $e) { continue }
        $cls = "$($e.PNPClass)"; $svc = "$($e.Service)"
        $kind = if ($cls -eq 'Display') { 'graphics' } elseif ($svc -match '(?i)xhci|usbehci') { 'usb' } elseif ($cls -eq 'Net') { 'network' } elseif ($svc -match '(?i)hdaudbus') { 'audio' } elseif ($cls -match '^(SCSIAdapter|HDC)$') { 'storage' } else { '' }
        if (-not $kind) { continue }
        $line = @($byDev[$id] | Where-Object { $_ -lt 0x10000 })
        $mates = @(); foreach ($l in $line) { foreach ($o in $byLine[$l]) { if ($o -ne $id -and $names[$o]) { $mates += "$($names[$o].Name)" } } }
        $out += [pscustomobject]@{ Name = "$($e.Name)"; Kind = $kind; Msi = ($line.Count -eq 0); Irq = $(if ($line.Count) { $line -join ',' } else { '' }); Shares = (($mates | Select-Object -Unique) -join ', ') }
    }
    return @($out | Sort-Object Msi, Kind)
}
if ($IrqAudit) {
    Write-Line 'Reading how each device signals the CPU (read-only)...' 'STEP'
    try {
        $rows = @(Get-IrqAudit)
        foreach ($r in $rows) { Write-Host ("@@IRQ@@{0}|{1}|{2}|{3}|{4}" -f $r.Name, $r.Kind, $(if ($r.Msi) { 'msi' } else { 'line' }), $r.Irq, $r.Shares); if (-not $r.Msi) { Write-Line ("{0}: interrupt line {1}{2}" -f $r.Name, $r.Irq, $(if ($r.Shares) { ", shared with $($r.Shares)" } else { '' })) $(if ($r.Shares) { 'WARN' } else { 'INFO' }) } }
        $line = @($rows | Where-Object { -not $_.Msi }); $shared = @($line | Where-Object { $_.Shares })
        Write-Host ("@@IRQSUM@@{0}|{1}|{2}" -f $rows.Count, $line.Count, $shared.Count)
        if ($line.Count -eq 0) { Write-Line "All $($rows.Count) graphics, USB, network, audio and storage controllers have an interrupt of their own (MSI). Nothing to do." 'OK' }
        else { Write-Line "$($line.Count) of $($rows.Count) controller(s) use an interrupt line$(if ($shared.Count) { ", $($shared.Count) of them shared with another device" }). Nothing was changed." 'OK' }
    } catch { Write-Line "Could not read the interrupt assignments: $($_.Exception.Message)" 'WARN' }
    exit 0
}

# Measure, apply, measure again, and keep a setting only if it did something. Never the all-or-nothing "idle disable".
$script:IdleThr = @(@('IDLEPROMOTE', 'IdlePromote', 100), @('IDLEDEMOTE', 'IdleDemote', 100), @('6c2993b0-8f48-481f-bcc6-00dd2742aa06', 'IdleScaling', 1))
function Enable-IdleThresholds {
    foreach ($s in $script:IdleThr) { if ($null -eq (Get-PowerValue $script:SubProc $s[0])) { return $false } }
    foreach ($s in $script:IdleThr) {
        $old = Get-PowerValue $script:SubProc $s[0]
        if ($null -eq (Read-DetValLive $script:PowerMark $s[1])) { Set-Reg -Path $script:PowerMark -Name $s[1] -Value ([int]$old) }
        [void](Set-PowerValue $script:SubProc $s[0] ([int]$s[2]) 'AC')
    }
    & powercfg.exe /setactive SCHEME_CURRENT; return $true
}
function Disable-IdleThresholds {
    foreach ($s in $script:IdleThr) { $old = Read-DetValLive $script:PowerMark $s[1]; if ($null -ne $old) { [void](Set-PowerValue $script:SubProc $s[0] ([int]$old) 'AC'); Remove-RegValue $script:PowerMark $s[1] } }
    & powercfg.exe /setactive SCHEME_CURRENT
}
if ($ShallowIdleOff) {
    Write-Line 'Shallow CPU sleep: back to what the power plan had' 'STEP'
    if ($null -ne (Read-DetValLive $script:PowerMark 'IdleStateMax')) { Disable-ShallowIdle }
    Disable-IdleThresholds; Write-UndoJournal
    Write-Line 'Shallow CPU sleep is off again: the CPU uses its deep sleep states as before.' 'OK'
    exit 0
}
function Measure-DeepSleep([int]$Seconds) { $r = @(Measure-Cores $Seconds) | Where-Object { $_.Name -eq '_Total' } | Select-Object -First 1; return [math]::Round([double]$r.C2 + [double]$r.C3, 1) }
if ($TryShallowIdle) {
    $n = [int]$TryShallowIdle; if ($n -lt 3) { $n = 8 }; if ($n -gt 30) { $n = 30 }
    Write-Line "Shallow CPU sleep, tested on this PC ($n seconds per measurement)..." 'STEP'
    try {
        $before = Measure-DeepSleep $n
        if ($before -lt 2) { Write-Host ("@@AB@@ShallowIdle|{0}||nothing|" -f $before); Write-Line "The CPU already spends only $before% of the time in deep sleep (switched off in the BIOS, or the power plan already avoids it). Nothing to gain; nothing was changed." 'OK'; exit 0 }
        $kept = ''; $after = $before; $tried = 0
        if ((Test-ShallowIdle) -ne '?') {
            $tried++; Enable-ShallowIdle; $after = Measure-DeepSleep $n
            if ($after -le $before * 0.5) { $kept = 'limit' } else { Disable-ShallowIdle; Write-Line "The idle-state limit did nothing here ($before% before, $after% after) and was put back. Trying the thresholds..." 'INFO' }
        }
        if (-not $kept) {
            if (Enable-IdleThresholds) { $tried++; $after = Measure-DeepSleep $n; if ($after -le $before * 0.5) { $kept = 'thresholds' } else { Disable-IdleThresholds } }
        }
        if ($kept) { Write-Host ("@@AB@@ShallowIdle|{0}|{1}|works|{2}" -f $before, $after, $kept); Write-Line "Working: time in deep sleep went from $before% to $after% (method: $kept). It is applied, and Put back on this card undoes it. Expect a little more idle power." 'OK' }
        elseif ($tried -eq 0) { Write-Host '@@AB@@ShallowIdle|||unsupported|'; Write-Line 'This PC exposes neither setting. Nothing was changed.' 'INFO' }
        else { Write-Host ("@@AB@@ShallowIdle|{0}|{1}|ignored|" -f $before, $after); Write-Line "No effect on this PC: deep sleep stayed at about $after% with either setting, and both were put back. Only the BIOS switch (Global C-state Control) can change this here." 'WARN' }
        Write-UndoJournal
    } catch { Write-Line "Could not run the test: $($_.Exception.Message)" 'WARN' }
    exit 0
}

# Background programs on the integrated GPU
$script:GpuPrefKey  = 'HKCU:\Software\Microsoft\DirectX\UserGpuPreferences'
$script:OffloadMark = 'HKCU:\Software\EventHorizon\Offload'
function Get-OffloadApps {
    $pf = "$env:ProgramFiles"; $pf86 = "${env:ProgramFiles(x86)}"; $la = "$env:LOCALAPPDATA"; $ad = "$env:APPDATA"
    $want = @(
        @('Brave',   @("$pf\BraveSoftware\Brave-Browser\Application\brave.exe", "$la\BraveSoftware\Brave-Browser\Application\brave.exe")),
        @('Chrome',  @("$pf\Google\Chrome\Application\chrome.exe", "$pf86\Google\Chrome\Application\chrome.exe")),
        @('Edge',    @("$pf86\Microsoft\Edge\Application\msedge.exe")),
        @('Firefox', @("$pf\Mozilla Firefox\firefox.exe")),
        @('Steam',   @("$pf86\Steam\bin\cef\cef.win7x64\steamwebhelper.exe")),
        @('Spotify', @("$ad\Spotify\Spotify.exe")),
        @('Discord', @()))
    $out = @()
    foreach ($w in $want) {
        $paths = @($w[1] | Where-Object { $_ -and [IO.File]::Exists($_) })
        if ($w[0] -eq 'Discord' -and $la -and [IO.Directory]::Exists("$la\Discord")) {
            $apps = @([IO.Directory]::GetDirectories("$la\Discord", 'app-*') | Sort-Object { [IO.Directory]::GetLastWriteTimeUtc($_) } -Descending)
            if ($apps.Count -and [IO.File]::Exists("$($apps[0])\Discord.exe")) { $paths = @("$($apps[0])\Discord.exe") }
        }
        foreach ($p in $paths) { $out += [pscustomobject]@{ Name = $w[0]; Path = $p; Moves = ($w[0] -eq 'Discord') } }
    }
    return $out
}
function Test-OffloadPossible {
    if (Test-IsLaptop) { return 'laptop' }
    try { $vc = @(Get-CimInstance -ClassName Win32_VideoController -ErrorAction Stop) } catch { return 'unknown' }
    $ig = @($vc | Where-Object { "$($_.Name)" -match '(?i)Radeon\(TM\) Graphics$|UHD Graphics|Iris|Intel\(R\) Graphics' -and "$($_.PNPDeviceID)" -match 'VEN_(1002|8086)' })
    $dg = @($vc | Where-Object { $ig -notcontains $_ -and [int]$_.CurrentHorizontalResolution -gt 0 })
    if ($ig.Count -eq 0) { return 'noigpu' }; if ($dg.Count -eq 0) { return 'nodgpu' }
    return 'ok'
}
if ($OffloadPlan) {
    $st = Test-OffloadPossible; Write-Host "@@OFFSTATE@@$st"
    $apps = @(Get-OffloadApps)
    foreach ($a in $apps) { $cur = Read-DetValLive $script:GpuPrefKey $a.Path; Write-Host ("@@OFF@@{0}|{1}|{2}|{3}" -f $a.Name, $a.Path, $(if ("$cur" -match 'GpuPreference=1') { 1 } else { 0 }), [int]$a.Moves) }
    if ($st -eq 'ok' -and $apps.Count) { Write-Line ("Found: " + ((($apps | ForEach-Object { $_.Name }) | Select-Object -Unique) -join ', ') + ".$(if (@($apps | Where-Object { $_.Moves }).Count) { ' Discord changes folder with each of its updates, so it needs moving again after one.' })") 'INFO' }
    $msg = switch ($st) { 'ok' { 'This PC has integrated graphics switched on next to the graphics card: background programs can be moved to it.' } 'noigpu' { 'No integrated graphics is switched on (none in the CPU, or disabled in the BIOS).' } 'laptop' { 'Laptops already do this by themselves.' } default { 'Could not tell which graphics adapters are active.' } }
    Write-Line "$msg Nothing was changed." 'OK'; exit 0
}
if ($Offload) {
    if ((Test-OffloadPossible) -ne 'ok') { Write-Line 'GPU  nothing to move programs to on this PC; skipped' 'INFO'; exit 0 }
    $apps = @(Get-OffloadApps)
    foreach ($n in @("$Offload" -split ';' | ForEach-Object { $_.Trim() } | Where-Object { $_ })) {
        foreach ($a in @($apps | Where-Object { $_.Name -eq $n })) {
            $old = Read-DetValLive $script:GpuPrefKey $a.Path
            if ($null -eq (Read-DetValLive $script:OffloadMark $a.Path)) { Set-Reg -Path $script:OffloadMark -Name $a.Path -Value $(if ($null -eq $old) { '' } else { "$old" }) -Type 'String' }
            Set-Reg -Path $script:GpuPrefKey -Name $a.Path -Value 'GpuPreference=1;' -Type 'String'
            Write-Line "GPU  $($a.Name) now draws on the integrated graphics (from its next start)" 'OK'
        }
    }
    Write-UndoJournal; exit 0
}
if ($OffloadOff) {
    foreach ($p in @(Get-RegValueNames $script:OffloadMark)) {
        $old = Read-DetValLive $script:OffloadMark $p
        if ("$old" -eq '') { Remove-RegValue $script:GpuPrefKey $p } else { Set-Reg -Path $script:GpuPrefKey -Name $p -Value "$old" -Type 'String' }
        Remove-RegValue $script:OffloadMark $p
        Write-Line "GPU  put back: $p" 'OK'
    }
    Write-UndoJournal; exit 0
}

# Which CPU takes the mouse's interrupts
if ($MouseIrq) {
    $n = [int]$MouseIrq; if ($n -lt 3) { $n = 5 }; if ($n -gt 15) { $n = 15 }
    try {
        Write-Line "Keep the mouse still for $n seconds..." 'STEP'; Write-Host '@@MIRQPHASE@@still'
        $still = @(Measure-Cores $n)
        Write-Line "Now move the mouse in circles for $n seconds..." 'STEP'; Write-Host '@@MIRQPHASE@@move'
        $move = @(Measure-Cores $n)
        $rows = @()
        foreach ($m in @($move | Where-Object { $_.Name -match '^\d+,\d+$' })) {
            $s = $still | Where-Object { $_.Name -eq $m.Name } | Select-Object -First 1; if (-not $s) { continue }
            $d = [double]$m.IntRate - [double]$s.IntRate; if ($d -lt 0) { $d = 0 }
            $rows += [pscustomobject]@{ Cpu = [int](($m.Name -split ',')[1]); Extra = [math]::Round($d) }
        }
        $total = 0.0; foreach ($r in $rows) { $total += $r.Extra }
        if ($total -lt 200) { Write-Host '@@MIRQSUM@@0||'; Write-Line 'The mouse did not add a measurable number of interrupts. Was it moving?' 'WARN'; exit 0 }
        $top = $rows | Sort-Object Extra -Descending | Select-Object -First 1
        $share = [math]::Round($top.Extra / $total * 100)
        foreach ($r in ($rows | Sort-Object Cpu)) { Write-Host ("@@MIRQ@@{0}|{1}" -f $r.Cpu, $r.Extra) }
        $fast = @(); $cp = @(Get-CorePowerInfo)
        if ($cp.Count) { $best = ($cp | Measure-Object MaxPerf -Maximum).Maximum; if (@($cp | Where-Object { $_.MaxPerf -ne $best }).Count) { $fast = @($cp | Where-Object { $_.MaxPerf -eq $best } | ForEach-Object { $_.Cpu }) } }
        $onFast = ($fast -contains $top.Cpu)
        Write-Host ("@@MIRQSUM@@{0}|{1}|{2}|{3}" -f [math]::Round($total), $top.Cpu, $share, [int]$onFast)
        $tail = if ($fast.Count -eq 0) { '' } elseif ($onFast) { " That is one of the CPU's fastest cores (logical CPU $($fast -join ', ')), the ones a game's main thread prefers." } else { " The fastest cores (logical CPU $($fast -join ', ')) are left alone." }
        Write-Line "Moving the mouse adds about $([math]::Round($total)) interrupts a second, $share% of them on CPU $($top.Cpu).$tail Nothing was changed." 'OK'
    } catch { Write-Line "Could not run the test: $($_.Exception.Message)" 'WARN' }
    exit 0
}

# NVMe drives stay awake while plugged in
$script:SubDisk = '0012ee47-9041-4b5d-9b77-535fba8b1442'
$script:NvmeTol = @(@('fc95af4d-40e7-4b6d-835a-56d131dbc80e', 'NvmeTol1'), @('dbc9e238-6de9-49e3-92cd-8c2b4946b472', 'NvmeTol2'))
function Test-NvmeAwake { $n = 0; foreach ($t in $script:NvmeTol) { $v = Get-PowerValue $script:SubDisk $t[0]; if ($null -eq $v) { return '?' }; if ([int]$v -eq 0) { $n++ } }; return ($n -eq $script:NvmeTol.Count) }
if ($NvmeAwake -or $NvmeAwakeOff) {
    if ($NvmeAwake) {
        Write-Line 'NVMe drives stay awake while plugged in (-NvmeAwake)' 'STEP'
        if ((Test-NvmeAwake) -eq $true) { Write-Line 'POWER the active plan already keeps NVMe drives awake (both tolerances are 0 ms): nothing to change' 'OK' }
        else { foreach ($t in $script:NvmeTol) {
            $old = Get-PowerValue $script:SubDisk $t[0]
            if ($null -eq $old) { Write-Line 'POWER this PC does not expose the NVMe power settings; skipped' 'INFO'; break }
            if ([int]$old -eq 0) { continue }
            if ($null -eq (Read-DetValLive $script:PowerMark $t[1])) { Set-Reg -Path $script:PowerMark -Name $t[1] -Value ([int]$old) }
            [void](Set-PowerValue $script:SubDisk $t[0] 0 'AC' "NVMe power-state tolerance $($t[1].Substring(7)) = 0 ms (was $old ms)")
        } }
    } else {
        Write-Line 'NVMe power states: back to what the plan had' 'STEP'
        foreach ($t in $script:NvmeTol) { $old = Read-DetValLive $script:PowerMark $t[1]; if ($null -ne $old) { [void](Set-PowerValue $script:SubDisk $t[0] ([int]$old) 'AC' "NVMe power-state tolerance $($t[1].Substring(7)) back to $old ms"); Remove-RegValue $script:PowerMark $t[1] } }
    }
    & powercfg.exe /setactive SCHEME_CURRENT
    Write-UndoJournal
    Write-Host ("@@DETECT@@NvmeAwake={0}" -f $(if ((Test-NvmeAwake) -eq $true) { 1 } elseif ((Test-NvmeAwake) -eq '?') { '?' } else { 0 }))
    exit 0
}

# Lab options applied right now
function Write-LabState {
    $idle = ''; $v = Test-ShallowIdle
    if ($v -eq $true -and $null -ne (Read-DetValLive $script:PowerMark 'IdleStateMax')) { $idle = 'limit' } elseif ($null -ne (Read-DetValLive $script:PowerMark 'IdlePromote')) { $idle = 'thresholds' }
    $nv = ''; if ($null -ne (Read-DetValLive $script:PowerMark 'NvmeTol1') -or $null -ne (Read-DetValLive $script:PowerMark 'NvmeTol2')) { $nv = '1' }
    Write-Host "@@HW@@labidle=$idle"; Write-Host "@@HW@@labnvme=$nv"
    Write-Host "@@HW@@laboffload=$(@(Get-RegValueNames $script:OffloadMark).Count)"
    Write-Host "@@HW@@labdevices=$((@(Get-RegValueNames $script:DevMark)) -join ';')"
    Write-Host "@@HW@@recorder=$([int](Test-MatchRecorder))"
}
if ($LabState) { try { Write-LabState } catch {}; exit 0 }

# Take the newest quality update off again
# Since 2021 the monthly update ships combined with its servicing stack, which is why wusa /uninstall refuses it; the
# cumulative part comes off by its package name instead.
function Get-LastQualityUpdate {
    $pk = $null
    try { $pk = @(Get-WindowsPackage -Online -ErrorAction Stop | Where-Object { "$($_.PackageName)" -like 'Package_for_RollupFix*' -and "$($_.PackageState)" -eq 'Installed' } | Sort-Object InstallTime -Descending) | Select-Object -First 1 } catch {}
    $hf = $null
    try { $hf = @(Get-HotFix -ErrorAction Stop | Where-Object { $_.InstalledOn -and "$($_.Description)" -match 'Security' } | Sort-Object InstalledOn -Descending) | Select-Object -First 1 } catch {}
    $build = ''; if ($pk -and "$($pk.PackageName)" -match '~~\d+\.(\d+)\.') { $build = $Matches[1] }
    $when = $null; if ($pk -and $pk.InstallTime) { $when = [datetime]$pk.InstallTime } elseif ($hf) { $when = [datetime]$hf.InstalledOn }
    return [pscustomobject]@{ Package = $(if ($pk) { "$($pk.PackageName)" } else { '' }); When = $when; Kb = $(if ($hf) { "$($hf.HotFixID)" } else { '' }); Build = $build }
}
if ($UpdateInfo) {
    try {
        $u = Get-LastQualityUpdate
        Write-Host ("@@UPD@@{0}|{1}|{2}|{3}" -f $u.Kb, $(if ($u.When) { $u.When.ToString('yyyy-MM-dd') } else { '' }), $u.Package, $u.Build)
    } catch { Write-Host '@@UPD@@|||' }
    exit 0
}
if ($UpdateRollback) {
    Write-Line 'Taking the newest quality update off again...' 'STEP'
    $u = Get-LastQualityUpdate
    if (-not $u.Package) { Write-Line 'Could not find the newest quality update among the installed packages. Nothing was changed.' 'WARN'; exit 0 }
    if ($DryRun) { Write-Line "UPD  would remove $($u.Package) and pause updates for 14 days" 'DRY'; exit 0 }
    $ok = $false
    try { Remove-WindowsPackage -Online -PackageName $u.Package -NoRestart -ErrorAction Stop | Out-Null; $ok = $true }
    catch { Write-Line "Windows would not remove it: $($_.Exception.Message)" 'WARN' }
    if ($ok) {
        Write-Line "Removed $(if ($u.Kb) { $u.Kb } else { 'the update' })$(if ($u.Build) { " (build .$($u.Build))" }). Restart to finish. Windows will offer it again once the pause ends." 'OK'
        try {
            $from = [datetime]::UtcNow; $to = $from.AddDays(14); $f = $from.ToString('yyyy-MM-ddTHH:mm:ssZ'); $e = $to.ToString('yyyy-MM-ddTHH:mm:ssZ')
            if (-not (Test-Path $script:WuUx)) { New-Item -Path $script:WuUx -Force | Out-Null }
            foreach ($pair in @('PauseUpdatesStartTime', $f), @('PauseUpdatesExpiryTime', $e), @('PauseFeatureUpdatesStartTime', $f), @('PauseFeatureUpdatesEndTime', $e), @('PauseQualityUpdatesStartTime', $f), @('PauseQualityUpdatesEndTime', $e)) {
                New-ItemProperty -Path $script:WuUx -Name $pair[0] -Value $pair[1] -PropertyType String -Force -ErrorAction Stop | Out-Null
            }
            Write-Host "@@HW@@updpause=$e"; Write-Host '@@HW@@updremoved=1'
            Write-Line ("Updates are paused until {0}, so it does not come straight back." -f $to.ToLocalTime().ToString('d MMM yyyy')) 'OK'
        } catch { Write-Line "The update is off, but updates could not be paused: $($_.Exception.Message)" 'WARN' }
    }
    exit 0
}

if ($ProcList) {
    Write-Line "Reading running processes (read-only)..." 'STEP'
    try {
        $pg = Get-ProcGroups
        $apps = @($pg.Groups | Sort-Object @{ Expression = { $_.Pids.Count }; Descending = $true }, @{ Expression = { $_.Bytes }; Descending = $true })
        $appProcs = 0; foreach ($g in $apps) { $appProcs += $g.Pids.Count }
        foreach ($g in $apps) {
            $note = ''; $can = 1
            if ($g.Mine) { $can = 0; $note = 'this app' }
            elseif (Test-ProcOffLimits $g) { $can = 0; $note = 'anti-cheat or security software: left alone' }
            elseif ($g.SvcPids.Count -ge $g.Pids.Count) {
                $can = 0; $free = $false
                foreach ($sid in $g.SvcPids) { foreach ($sv in @($script:SvcByPid[[int]$sid])) { if ($sv -and (Get-SvcVerdict $sv[0] $sv[1])[0] -ne 'keep') { $free = $true } } }
                $note = $(if ($free) { 'runs as a service: it has a switch on the Services tab' } else { 'runs as a service that is left alone' })
            }
            elseif ($g.SvcPids.Count -gt 0) { $note = $(if ($g.SvcPids.Count -eq 1) { '1 of these runs as a service and stays' } else { "$($g.SvcPids.Count) of these run as services and stay" }) }
            if ($g.Helpers -gt 0 -and $can -eq 1) { $note = (@($note, $(if ($g.Helpers -eq 1) { 'includes 1 helper process' } else { "includes $($g.Helpers) helper processes" })) | Where-Object { $_ }) -join '; ' }
            $exes = (@($g.Names.Keys | Sort-Object | Select-Object -First 8) -join ',') -replace '\|', ' '
            $shown = Get-ProcDisplayName $g
            $role = ''; foreach ($x in @("$exes" -split ',')) { $rr = Get-ProcRole $x; if ($rr) { $role = $rr; break } }
            Write-Output ("@@PROC@@{0}|{1}|{2}|{3}|{4}|{5}|{6}|{7}" -f ($g.Key -replace '\|', ' '), $shown, $g.Pids.Count, [int64]$g.Bytes, $can, $note, $exes, $role)
            try { Add-Content -Path $script:LogFile -Value ("           {0,3} x  {1,7:N0} MB  {2}  [{3}]  {4}" -f $g.Pids.Count, ($g.Bytes / 1MB), $shown, $exes, $note) -ErrorAction SilentlyContinue } catch {}
        }
        Write-Output "@@PROCSUM@@$($pg.Total)|$($pg.Windows)|$($pg.Hosts)|$appProcs|$($apps.Count)"
        Write-Output "@@HW@@session=$(@(Get-SessionStopped).Count)"
        Write-Line "$($pg.Total) processes: $($pg.Windows) Windows, $($pg.Hosts) service hosts, $appProcs from $($apps.Count) program(s). Nothing was changed." 'OK'
    } catch { Write-Line "Could not read the process list: $($_.Exception.Message)" 'ERROR' }
    exit 0
}
function Close-ProcGroups { param([string[]]$Want)
    $closed = 0
    $pg = Get-ProcGroups
    foreach ($w in $Want) {
        $g = @($pg.Groups | Where-Object { $_.Key -ieq $w }) | Select-Object -First 1
        if (-not $g) { Write-Line "PROC $w is not running any more" 'INFO'; continue }
        if ($g.Mine -or (Test-ProcOffLimits $g)) { Write-Line "PROC refused: $w is left alone" 'WARN'; continue }
        $ids = @($g.Pids | Where-Object { $_ -notin $g.SvcPids })
        if ($ids.Count -eq 0) { Write-Line "PROC refused: $w runs as a service (Services tab)" 'WARN'; continue }
        if ($DryRun) { Write-Line "PROC would close $w ($($ids.Count) process(es))" 'DRY'; continue }
        foreach ($id in $ids) { try { $pr = [Diagnostics.Process]::GetProcessById($id); if ($pr.MainWindowHandle -ne [IntPtr]::Zero) { [void]$pr.CloseMainWindow() } } catch {} }
        $deadline = (Get-Date).AddSeconds(3)
        while ((Get-Date) -lt $deadline) { $alive = @($ids | Where-Object { try { -not [Diagnostics.Process]::GetProcessById($_).HasExited } catch { $false } }); if ($alive.Count -eq 0) { break }; Start-Sleep -Milliseconds 200 }
        $n = 0
        foreach ($id in $ids) { try { $pr = [Diagnostics.Process]::GetProcessById($id); if (-not $pr.HasExited) { $pr.Kill() }; $n++ } catch { $n++ } }   # already gone counts as closed
        $closed += $n
        Write-Line "PROC closed $w ($n process(es))" 'OK'
    }
    return $closed
}

# Match mode: the lowest counts for one session. A restart, or -SessionRestore, brings every service back.
if ($SessionPlan) {
    Write-Line "Working out what a match does not need (read-only)..." 'STEP'
    try {
        $plan = @(Get-SessionPlan)
        foreach ($c in $plan) { Write-Output ("@@SES@@{0}|{1}|{2}" -f ($c.Name -replace '\|', ' '), ($c.Display -replace '\|', ' '), ($c.Why -replace '\|', ' ')) }
        try { foreach ($x in @(Get-SessionExtras)) { Write-Output ("@@SES3@@{0}|{1}" -f ($x.Name -replace '\|', ' '), ($x.Display -replace '\|', ' ')) } } catch {}
        Write-Output "@@SESSUM@@$($plan.Count)|$(@(Get-SessionStopped).Count)"
        Write-Line "$($plan.Count) running service(s) can be stopped until the next restart. Nothing was changed." 'OK'
    } catch { Write-Line "Could not work it out: $($_.Exception.Message)" 'ERROR' }
    exit 0
}
if ($SessionStop) {
    Write-Line "Match mode: stopping what a match does not need, until the next restart" 'STEP'
    $closed = 0; $stopped = @(); $failed = 0
    try {
        if ($ProcClose) { $closed = Close-ProcGroups @($ProcClose -split '[;]+' | ForEach-Object { $_.Trim() } | Where-Object { $_ }) }
        foreach ($c in @(Get-SessionPlan)) {
            if ($DryRun) { Write-Line "SES  would stop $($c.Display) ($($c.Why))" 'DRY'; continue }
            $state = ''; try { $state = "$((Get-Service -Name $c.Name -ErrorAction Stop).Status)" } catch {}
            if ($state -eq 'Stopped') { $stopped += $c.Name; continue }
            try { Stop-Service -Name $c.Name -Force -ErrorAction Stop; $stopped += $c.Name; Write-Line "SES  stopped $($c.Display)" 'INFO' }
            catch { $failed++; Write-Line "SES  $($c.Display) would not stop, left running" 'INFO' }
        }
        if ($SessionExtra) {
            $known = @(Get-SessionExtras | ForEach-Object { $_.Name })
            foreach ($n in @("$SessionExtra" -split '[;]+' | ForEach-Object { $_.Trim() } | Where-Object { $_ })) {
                if ($known -notcontains $n) { Write-Line "SES  $n is not on the list of helper services, left alone" 'INFO'; continue }
                if ($DryRun) { Write-Line "SES  would stop $n" 'DRY'; continue }
                try { Stop-Service -Name $n -Force -ErrorAction Stop; $stopped += $n; Write-Line "SES  stopped $n" 'INFO' } catch { $failed++; Write-Line "SES  $n would not stop, left running" 'INFO' }
            }
        }
        if (-not $DryRun) {
            $all = @(@(Get-SessionStopped) + $stopped | Where-Object { $_ } | Sort-Object -Unique)
            $boot = Get-BootTime
            if ($all.Count -gt 0) { try { [IO.File]::WriteAllLines($script:SessionFile, [string[]](@($(if ($boot) { $boot.ToString('o') } else { '?' })) + $all)) } catch {} }
            Write-Output "@@HW@@session=$($all.Count)"
            if ($SessionRec) { try { if (Start-MatchRecorder) { Write-Line 'SES  recorder running: Windows notes what happens in the background while you play' 'INFO' } } catch { Write-Line "SES  the recorder did not start: $($_.Exception.Message)" 'INFO' } }
        }
    } catch { Write-Line "Match mode stopped early: $($_.Exception.Message)" 'ERROR' }
    $nowP = 0; $nowS = 0
    try { $nowP = @(Get-Process -ErrorAction SilentlyContinue).Count; $nowS = @(Get-Service -ErrorAction SilentlyContinue | Where-Object { "$($_.Status)" -eq 'Running' }).Count } catch {}
    Write-Output "@@SESDONE@@$($stopped.Count)|$closed|$nowP|$nowS|$failed"
    Write-Line "Match mode is on: $($stopped.Count) service(s) stopped, $closed process(es) closed. Now $nowP processes and $nowS services. A restart brings every service back." 'OK'
    exit 0
}
if ($SessionRestore) {
    Write-Line "Starting again what match mode stopped..." 'STEP'
    if (Test-MatchRecorder) { try { Stop-MatchRecorder "$RecGame" } catch { Write-Line "Could not read the recording: $($_.Exception.Message)" 'WARN' } }
    $names = @(Get-SessionStopped); $n = 0
    if ($names.Count -eq 0) { Write-Line "Nothing to start: Windows has restarted since, or match mode was not on" 'OK' }
    foreach ($s in $names) {
        $start = $null; try { $start = (Get-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Services\$s" -Name Start -ErrorAction Stop).Start } catch {}
        if ($start -eq 4) { continue }
        try { Start-Service -Name $s -ErrorAction Stop; $n++ } catch { Write-Line "SES  $s did not start (Windows starts it when something needs it)" 'INFO' }
    }
    try { [IO.File]::Delete($script:SessionFile) } catch {}
    Write-Output "@@HW@@session=0"
    if ($names.Count -gt 0) { Write-Line "$n service(s) started again. Programs you closed come back when you open them." 'OK' }
    exit 0
}
if ($ProcClose) {
    $want = @($ProcClose -split '[;]+' | ForEach-Object { $_.Trim() } | Where-Object { $_ })
    Write-Line ("Closing: " + ($want -join ', ')) 'STEP'
    $closed = 0
    try { $closed = Close-ProcGroups $want } catch { Write-Line "Could not close: $($_.Exception.Message)" 'ERROR' }
    Write-Line "$closed process(es) closed. They come back when you start the program again." 'OK'
    exit 0
}

# Services tool: what is running, what each service is for, and which can go.
# safe = nothing most gaming PCs would miss. opt = you lose the named feature. keep = Windows, the Store, Xbox,
# security or anti-cheat needs it, so there is no switch.

if ($SvcList) {
    Write-Line "Reading running services (read-only)..." 'STEP'
    $all = @(); try { $all = @(Get-CimInstance Win32_Service -ErrorAction Stop) } catch { Write-Line "Could not list services ($($_.Exception.Message))" 'WARN'; exit 0 }
    $marks = @(); try { $marks = @(Get-RegValueNames $script:SvcMark) } catch {}
    $f = { param($s) ("$s" -replace '[\|\r\n]', ' ').Trim() }
    $run = 0; $nSafe = 0; $nOpt = 0; $seen = @{}; $wifi = Test-WifiInUse
    foreach ($s in @($all | Sort-Object DisplayName)) {
        $v = Get-SvcVerdict $s.Name $s.PathName
        $running = ("$($s.State)" -eq 'Running')
        $offByUs = ($marks -contains $v[2])
        if ($running) { $run++ }
        if (-not $running -and -not $offByUs) { continue }
        if ($offByUs -and -not $running) { if ($seen[$v[2]]) { continue }; $seen[$v[2]] = $true }
        $tier = $v[0]
        if ($tier -eq 'opt' -and $v[2] -eq 'WlanSvc' -and $wifi) { $tier = 'keep'; $v[1] = 'Wi-Fi: this PC is using it' }
        $pending = $false
        if ($running) { try { $pending = ((Get-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Services\$($v[2])" -Name Start -ErrorAction Stop).Start -eq 4) } catch {} }
        $use = ''; if ($running -and $tier -eq 'opt' -and -not $pending) { $use = "$(Get-SvcInUse $v[2])" }
        if ($running -and -not $pending) { if ($tier -eq 'safe') { $nSafe++ } elseif ($tier -eq 'opt' -and -not $use) { $nOpt++ } }
        $shown = "$($s.DisplayName)"; if ((-not $shown -or $shown -eq "$($s.Name)") -and $script:SvcFriendly.ContainsKey($v[2])) { $shown = $script:SvcFriendly[$v[2]] }
        Write-Output ("@@SVC@@{0}|{1}|{2}|{3}|{4}|{5}|{6}|{7}" -f (& $f $s.Name), (& $f $shown), $tier, $(if ($running) { 1 } else { 0 }), $(if ($offByUs) { 1 } else { 0 }), (& $f $v[1]), [int]$pending, (& $f $use))
        try { Add-Content -Path $script:LogFile -Value ("           {0,-5} {1} {2}  ({3}){4}" -f $tier, $(if ($pending) { 'end' } elseif ($running) { 'run' } else { 'off' }), $s.Name, $shown, $(if ($use) { "  in use: $use" } else { '' })) -ErrorAction SilentlyContinue } catch {}
    }
    $procs = 0; try { $procs = @(Get-Process -ErrorAction SilentlyContinue).Count } catch {}
    $fc = Get-RestartForecast
    Write-Output "@@SVCSUM@@$run|$nSafe|$nOpt|$procs|$(if ($fc.Ok) { [math]::Max(0, $run - $fc.GoneServices) } else { $run })|$(if ($fc.Ok) { [math]::Max(0, $procs - $fc.GoneProcesses) } else { $procs })"
    Write-Line "$run services running: $nSafe that nothing here needs, $nOpt optional. Nothing was changed." 'OK'
    exit 0
}

if ($SvcOff -or $SvcOn) {
    $names = @(("$SvcOff$SvcOn") -split '[,;]+' | ForEach-Object { $_.Trim() } | Where-Object { $_ -match '^[\w\.\-\$ ]{1,80}$' })
    $done = 0
    foreach ($n in $names) {
        $path = ''; try { $path = "$((Get-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Services\$n" -Name ImagePath -ErrorAction Stop).ImagePath)" } catch {}
        $v = Get-SvcVerdict $n $path; $base = $v[2]
        $keys = @("HKLM:\SYSTEM\CurrentControlSet\Services\$base"); if ($base -ne $n) { $keys += "HKLM:\SYSTEM\CurrentControlSet\Services\$n" }
        if (-not (Test-Path $keys[0])) { Write-Line "SVC  not found: $n" 'WARN'; continue }
        if ($SvcOff) {
            if ($v[0] -eq 'keep' -or ($script:NeverTouch -contains $base)) { Write-Line "SVC  refused: $n ($($v[1]))" 'WARN'; continue }
            if ($base -eq 'WlanSvc' -and (Test-WifiInUse)) { Write-Line "SVC  refused: Wi-Fi is this PC's connection" 'WARN'; continue }
            $old = $null; try { $old = (Get-ItemProperty -Path $keys[0] -Name Start -ErrorAction Stop).Start } catch {}
            if ($old -eq 4) { $still = $false; try { $still = ("$((Get-Service -Name $n -ErrorAction Stop).Status)" -eq 'Running') } catch {}; Write-Line "SVC  already switched off: $n$(if ($still) { ' (it stops at the next restart)' })" 'INFO'; continue }
            try {
                if (-not (Test-Path $script:SvcMark)) { New-Item -Path $script:SvcMark -Force | Out-Null }
                if ($null -eq (Get-ItemProperty -Path $script:SvcMark -Name $base -ErrorAction SilentlyContinue)) { New-ItemProperty -Path $script:SvcMark -Name $base -Value ([int]$(if ($null -ne $old) { $old } else { 3 })) -PropertyType DWord -Force | Out-Null }
                $ok = $true
                foreach ($k in $keys) { try { Set-ItemProperty -Path $k -Name Start -Value 4 -Type DWord -ErrorAction Stop } catch { if ($k -eq $keys[0]) { $ok = $false } } }
                if (-not $ok) { try { & sc.exe config $base start= disabled 2>$null | Out-Null; $ok = ($LASTEXITCODE -eq 0) } catch {} }
                if (-not $ok) { Remove-ItemProperty -Path $script:SvcMark -Name $base -ErrorAction SilentlyContinue; Write-Line "SVC  Windows protects $n, so it stays on" 'WARN'; continue }
                $stopped = $false; try { Stop-Service -Name $n -Force -ErrorAction Stop; $stopped = $true } catch {}
                Write-Line ("SVC  turned off $n" + $(if ($stopped) { '' } else { ' (it stops at the next restart)' })) 'OK'; $done++
            } catch { Write-Line "SVC  could not turn off $n ($($_.Exception.Message))" 'WARN' }
        } else {
            $old = 3; try { $mv = (Get-ItemProperty -Path $script:SvcMark -Name $base -ErrorAction Stop).$base; if ($null -ne $mv) { $old = [int]$mv } } catch {}
            if ($old -lt 2 -or $old -gt 3) { $old = 3 }
            try {
                foreach ($k in $keys) { try { Set-ItemProperty -Path $k -Name Start -Value $old -Type DWord -ErrorAction Stop } catch {} }
                Remove-ItemProperty -Path $script:SvcMark -Name $base -ErrorAction SilentlyContinue
                if ($null -ne (Get-ItemProperty -Path $script:SvcTrimMark -Name $base -ErrorAction SilentlyContinue)) {
                    Remove-ItemProperty -Path $script:SvcTrimMark -Name $base -ErrorAction SilentlyContinue
                    if (-not (Test-Path $script:SvcTrimKeep)) { New-Item -Path $script:SvcTrimKeep -Force | Out-Null }
                    New-ItemProperty -Path $script:SvcTrimKeep -Name $base -Value 1 -PropertyType DWord -Force | Out-Null
                }
                if ($old -eq 2) { try { Start-Service -Name $n -ErrorAction Stop } catch {} }
                Write-Line "SVC  turned back on $n ($(if ($old -eq 2) { 'starts with Windows' } else { 'starts when something needs it' }))" 'OK'; $done++
            } catch { Write-Line "SVC  could not turn on $n ($($_.Exception.Message))" 'WARN' }
        }
    }
    Write-Line ("{0} service(s) {1}. Restart for the process count to settle." -f $done, $(if ($SvcOff) { 'turned off' } else { 'turned back on' })) 'OK'
    exit 0
}

# Stability: the hardware-error and crash logs, decoded
function Get-BugcheckMeaning { param([string]$Code)
    switch -Regex ($Code.ToLower()) {
        '^0x0*124$' { return 'WHEA_UNCORRECTABLE_ERROR: the CPU or memory reported a hardware fault. Almost always an unstable overclock, undervolt (Curve Optimizer) or memory profile' }
        '^0x0*1a$'  { return 'MEMORY_MANAGEMENT: usually unstable RAM (XMP / EXPO too tight) or a failing stick' }
        '^0x0*50$'  { return 'PAGE_FAULT_IN_NONPAGED_AREA: unstable RAM, or a driver' }
        '^0x0*3b$'  { return 'SYSTEM_SERVICE_EXCEPTION: a driver, or unstable RAM / CPU' }
        '^0x0*d1$'  { return 'DRIVER_IRQL_NOT_LESS_OR_EQUAL: a driver (network and audio drivers are the usual ones)' }
        '^0x0*a$'   { return 'IRQL_NOT_LESS_OR_EQUAL: a driver, or unstable RAM / CPU' }
        '^0x0*116$' { return 'VIDEO_TDR_FAILURE: the graphics driver stopped answering. GPU driver, GPU overclock / undervolt, or power to the card' }
        '^0x0*119$' { return 'VIDEO_SCHEDULER_INTERNAL_ERROR: graphics driver or an unstable GPU' }
        '^0x0*133$' { return 'DPC_WATCHDOG_VIOLATION: a driver held the CPU too long (storage, network and GPU drivers are the usual ones)' }
        '^0x0*9f$'  { return 'DRIVER_POWER_STATE_FAILURE: a driver failed going to or from sleep' }
        '^0x0*101$' { return 'CLOCK_WATCHDOG_TIMEOUT: a CPU core stopped responding. Classic sign of a CPU undervolt / overclock that is too aggressive' }
        '^0x0*ef$'  { return 'CRITICAL_PROCESS_DIED: a core Windows process crashed. Disk or system-file damage, sometimes unstable RAM' }
        '^0x0*7e$|^0x0*1000007e$' { return 'SYSTEM_THREAD_EXCEPTION_NOT_HANDLED: a driver' }
        default     { return 'look the code up; the dump in C:\Windows\Minidump names the driver' }
    }
}

if ($Stability) {
    Write-Line "Reading hardware-error and crash records from the last 30 days (read-only)..." 'STEP'
    $since = (Get-Date).AddDays(-30); $found = 0
    $smt = $false; try { $pr = Get-CimOnce Win32_Processor -Stop | Select-Object -First 1; $smt = ([int]$pr.NumberOfLogicalProcessors -gt [int]$pr.NumberOfCores) } catch {}
    $isAmd = "$($cpu.Name)" -match 'AMD|Ryzen'
    $whea = @(); try { $whea = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-WHEA-Logger'; StartTime = $since } -MaxEvents 400 -ErrorAction Stop) } catch {}
    $groups = @{}
    foreach ($ev in $whea) {
        $m = "$($ev.Message)"
        $fatal = ($m -match 'fatal hardware error') -or ($ev.Id -in 1, 18, 20)
        $comp = ''; if ($m -match '(?:Reported by component|Component):\s*([^\r\n]+)') { $comp = $Matches[1].Trim() }
        $type = ''; if ($m -match 'Error Type:\s*([^\r\n]+)') { $type = $Matches[1].Trim() }
        $apic = ''; if ($m -match 'Processor APIC ID:\s*(\d+)') { $apic = $Matches[1] }
        $dev = '';  if ($m -match 'Primary Device Name:\s*(\S+)') { $dev = $Matches[1] }
        $kind = if ($comp -match 'Memory') { 'mem' } elseif ($comp -match 'PCI') { 'pci' } elseif ($comp -match 'Processor' -or $apic) { 'cpu' } else { 'other' }
        $coreNo = ''; if ($apic -ne '') { $coreNo = if ($smt) { [int][math]::Floor([int]$apic / 2) } else { [int]$apic } }
        $key = "$kind|$fatal|$coreNo|$dev|$type|$comp"
        if (-not $groups.ContainsKey($key)) { $groups[$key] = [pscustomobject]@{ Kind = $kind; Fatal = $fatal; Apic = $apic; Core = $coreNo; Dev = $dev; Type = $type; Comp = $comp; Count = 0; Last = $ev.TimeCreated } }
        $g = $groups[$key]; $g.Count++; if ($ev.TimeCreated -gt $g.Last) { $g.Last = $ev.TimeCreated }
    }
    foreach ($g in @($groups.Values | Sort-Object @{ Expression = 'Fatal'; Descending = $true }, @{ Expression = 'Count'; Descending = $true })) {
        $found++
        $when = "last on $($g.Last.ToString('d MMM'))"
        $sev = if ($g.Fatal) { 'fatal' } else { 'corrected' }
        switch ($g.Kind) {
            'cpu' {
                $core = ''; if ("$($g.Core)" -ne '') { $core = "core $($g.Core)" }
                $fix = if ($isAmd) { "That is what a Curve Optimizer value that is too negative looks like on that core: make it 5 to 10 less negative for that core (or all cores) and watch whether these stop" } else { "That is what an undervolt or overclock that is too aggressive looks like on that core: back it off a step" }
                Show-Check $(if ($core) { "CPU $core" } else { 'CPU' }) 'WARN' ("{0} x {1} {2}{3}, {4}. {5}" -f $g.Count, $sev, $(if ($g.Type) { $g.Type.ToLower() } else { 'machine check' }), $(if ($g.Fatal) { ' (each one is a crash or reset)' } else { ' (caught and corrected, but a warning shot)' }), $when, $fix)
            }
            'mem' { Show-Check 'Memory' 'WARN' ("{0} x {1} memory error, {2}. The memory profile (XMP / EXPO) is not stable: loosen it, raise memory voltage a notch, or run at default speed to confirm" -f $g.Count, $sev, $when) }
            'pci' { Show-Check 'PCIe device' 'WARN' ("{0} x {1} link error{2}, {3}. Reseat the card, drop any riser cable, or set that slot one PCIe generation lower in the BIOS" -f $g.Count, $sev, $(if ($g.Dev) { " on $($g.Dev)" } else { '' }), $when) }
            default { Show-Check 'Hardware error' 'WARN' ("{0} x {1} error{2}, {3}" -f $g.Count, $sev, $(if ($g.Comp) { " from $($g.Comp)" } else { '' }), $when) }
        }
    }
    $bc = @{}
    try {
        foreach ($ev in @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-WER-SystemErrorReporting'; Id = 1001; StartTime = $since } -MaxEvents 100 -ErrorAction Stop)) {
            if ("$($ev.Message)" -match '(0x[0-9a-fA-F]{8,16})') { $c = $Matches[1]; if (-not $bc.ContainsKey($c)) { $bc[$c] = [pscustomobject]@{ Count = 0; Last = $ev.TimeCreated } }; $bc[$c].Count++; if ($ev.TimeCreated -gt $bc[$c].Last) { $bc[$c].Last = $ev.TimeCreated } }
        }
    } catch {}
    foreach ($c in @($bc.Keys | Sort-Object { -$bc[$_].Count })) {
        $found++
        $short = '0x' + ($c.Substring(2).TrimStart('0')).ToUpper(); if ($short -eq '0x') { $short = '0x0' }
        Show-Check "Blue screen $short" 'WARN' ("{0} time(s), last on {1}. {2}" -f $bc[$c].Count, $bc[$c].Last.ToString('d MMM'), (Get-BugcheckMeaning $short))
    }
    try {
        $kp = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-Kernel-Power'; Id = 41; StartTime = $since } -MaxEvents 100 -ErrorAction Stop)
        $silent = @($kp | Where-Object { $v = $null; try { $v = $_.Properties[0].Value } catch {}; "$v" -eq '0' })
        if ($silent.Count -gt 0) { $found++; Show-Check 'Hard resets' 'WARN' ("{0} restart(s) with no blue screen, last on {1}: the PC froze or lost power. With hardware errors above, treat it as the same instability; with none, look at the power supply and its cables" -f $silent.Count, ($silent | Sort-Object TimeCreated | Select-Object -Last 1).TimeCreated.ToString('d MMM')) }
    } catch {}
    try {
        $tdr = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = 'Display'; Id = 4101; StartTime = $since } -MaxEvents 100 -ErrorAction Stop)
        if ($tdr.Count -gt 0) { $found++; Show-Check 'Graphics driver resets' 'WARN' ("{0} time(s), last on {1}: the display driver stopped responding and was restarted (a black flash or a game closing). GPU driver, GPU overclock / undervolt, or an unstable CPU / RAM under load" -f $tdr.Count, ($tdr | Sort-Object TimeCreated | Select-Object -Last 1).TimeCreated.ToString('d MMM')) }
    } catch {}
    # which programs crashed most
    try {
        $ac = @(Get-WinEvent -FilterHashtable @{ LogName = 'Application'; ProviderName = 'Application Error'; Id = 1000; StartTime = $since } -MaxEvents 300 -ErrorAction Stop)
        $byApp = @($ac | ForEach-Object { $n = ''; try { $n = "$($_.Properties[0].Value)" } catch {}; $n } | Where-Object { $_ } | Group-Object | Sort-Object Count -Descending | Select-Object -First 5)
        if ($byApp.Count -gt 0) { Show-Check 'Program crashes' $(if ($found -gt 0) { 'WARN' } else { 'INFO' }) (($byApp | ForEach-Object { "$($_.Name) x$($_.Count)" }) -join ', ') }
    } catch {}
    if ($found -eq 0) { Show-Check 'Stability' 'PASS' 'no hardware errors, blue screens, hard resets or graphics driver resets recorded in the last 30 days' }
    else { Show-Check 'How to read this' 'INFO' 'Windows only logs what the hardware reports. Fix the cause at the top of the list first, then run this again after a few days of normal use: the counts should stop climbing' }
    Write-Line "Stability read-out finished. Nothing was changed." 'OK'
    exit 0
}

# What uses the CPU while the PC should be idle, and how busy drivers are
if ($LoadSample) {
    $secs = 8
    Write-Line "Measuring background load for $secs seconds. Leave the PC alone: no game, no video, hands off the mouse..." 'STEP'
    $cores = 1; try { $cores = [int](Get-CimOnce Win32_ComputerSystem -Stop | Select-Object -First 1).NumberOfLogicalProcessors } catch {}; if ($cores -lt 1) { $cores = 1 }
    $me = $PID
    $snap = { $h = @{}; foreach ($p in @(Get-Process -ErrorAction SilentlyContinue)) { try { if ($p.Id -ne 0 -and $p.Id -ne $me -and $null -ne $p.CPU) { $h[$p.Id] = @($p.ProcessName, [double]$p.CPU) } } catch {} }; $h }
    $a = & $snap; $sw = [Diagnostics.Stopwatch]::StartNew()
    $dpc = @(); $isr = @()
    for ($i = 0; $i -lt $secs; $i++) {
        Start-Sleep -Seconds 1
        try { $pf = Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'" -ErrorAction Stop | Select-Object -First 1; if ($pf) { $dpc += [double]$pf.PercentDPCTime; $isr += [double]$pf.PercentInterruptTime } } catch {}
    }
    $b = & $snap; $elapsed = [math]::Max(0.5, $sw.Elapsed.TotalSeconds)
    $byName = @{}
    foreach ($id in $b.Keys) { if ($a.ContainsKey($id) -and $a[$id][0] -eq $b[$id][0]) { $d = $b[$id][1] - $a[$id][1]; if ($d -gt 0) { $byName[$b[$id][0]] = [double]$byName[$b[$id][0]] + $d } } }
    $totalPct = 0.0; foreach ($v in $byName.Values) { $totalPct += $v }; $totalPct = $totalPct / $elapsed / $cores * 100
    $top = @($byName.GetEnumerator() | Sort-Object Value -Descending | Select-Object -First 6 | Where-Object { ($_.Value / $elapsed * 100) -ge 0.5 })
    if ($totalPct -ge 5) { Show-Check 'Idle CPU load' 'WARN' ("{0:N1}% of the whole CPU is busy while nothing should be running. That is CPU time and cache a game does not get. The list below says who" -f $totalPct) }
    else { Show-Check 'Idle CPU load' 'PASS' ("{0:N1}% of the CPU in use at idle" -f $totalPct) }
    if ($top.Count -gt 0) { Show-Check 'Busiest in background' $(if ($totalPct -ge 5) { 'WARN' } else { 'INFO' }) ((($top | ForEach-Object { "{0} {1:N1}%" -f $_.Key, ($_.Value / $elapsed * 100) }) -join ', ') + ' (percent of one core). Close or uninstall what you do not need; Startup apps stops it coming back') }
    else { Show-Check 'Busiest in background' 'PASS' 'nothing used even half a percent of a core' }
    if ($dpc.Count -gt 0) {
        $avg = (($dpc | Measure-Object -Average).Average + ($isr | Measure-Object -Average).Average)
        $peak = (($dpc | Measure-Object -Maximum).Maximum + ($isr | Measure-Object -Maximum).Maximum)
        if ($avg -ge 2 -or $peak -ge 8) { Show-Check 'Driver interrupt load' 'WARN' ("drivers used {0:N1}% of the CPU on average (peak {1:N1}%) just handling hardware at idle. Over about 2% is a driver problem and it is felt as stutter: update or roll back the network, audio, USB and GPU drivers, and unplug USB devices one at a time to find it" -f $avg, $peak) }
        else { Show-Check 'Driver interrupt load' 'PASS' ("drivers used {0:N1}% of the CPU on average (peak {1:N1}%) handling hardware: normal" -f $avg, $peak) }
    } else { Show-Check 'Driver interrupt load' 'INFO' 'could not read the interrupt counters on this PC' }
    $n = 0; try { $n = @(Get-Process -ErrorAction SilentlyContinue).Count } catch {}
    Show-Check 'Processes running' 'INFO' "$n. The number matters less than the two rows above: a hundred idle processes cost nothing, one busy one does"
    Write-Line "Background load measured. Nothing was changed." 'OK'
    exit 0
}

if ($Report) {
    Show-Snapshot (Get-Snapshot) 'CURRENT'
    [void](Test-Vanguard)
    Show-RigCheck
    Write-Line "Report only. Nothing changed." 'OK'
    exit 0
}
if ($VanguardCheck) { $f = Test-Vanguard; exit $f }

if ($FixOpeners) {
    Write-Line "Giving files something to open them again" 'STEP'
    Set-Openers -AddMissing
    if (@(Get-BrokenKinds).Count -eq 0) { Write-Line "Everything opens again. If Windows asks once which program to use, the one named above is the right pick." 'OK' }
    Write-UndoJournal; exit 0
}

if ($Undo) {
    $journal = Get-ChildItem -Path $LogDir -Filter 'undo-*.json' -ErrorAction SilentlyContinue |
               Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($UndoFile) {
        $journal = $null
        if ($UndoFile -match '^undo-[0-9-]+\.json$') { $journal = Get-ChildItem -Path $LogDir -Filter $UndoFile -ErrorAction SilentlyContinue | Select-Object -First 1 }
        if (-not $journal) { Write-Line "That run's undo journal is not there any more ($UndoFile). Nothing was changed." 'ERR'; exit 1 }
    }
    if (-not $journal) { Write-Line "Nothing left to undo: every run that left a journal has been taken back." 'WARN'; exit 0 }
    if (-not (Test-TrustedFile $journal.FullName)) { Write-Line "$($journal.Name) was not written by Event Horizon with administrator rights, so it is not replayed. Nothing was changed. Switch the tweaks off one by one instead." 'ERR'; exit 1 }
    Write-Line "Replaying $($journal.Name)" 'STEP'
    $parsed = Get-Content $journal.FullName -Raw | ConvertFrom-Json
    $entries = @()
    foreach ($x in $parsed) { $entries += $x }
    for ($i = $entries.Count - 1; $i -ge 0; $i--) {
        $e = $entries[$i]
        switch ($e.kind) {
            'reg'   { Restore-Reg $e }
            'svc'   { Restore-Svc $e }
            'power' { if ($e.scheme) { & powercfg.exe /setactive $e.scheme; Write-Line "restored power plan $($e.scheme)" 'OK' } }
            'pwrval' {
                $verb = '/setacvalueindex'; if ($e.mode -eq 'DC') { $verb = '/setdcvalueindex' }
                $sch = 'SCHEME_CURRENT'; if ($e.scheme) { $sch = $e.scheme }
                & powercfg.exe $verb $sch $e.sub $e.setting ([int]$e.oldValue)
                & powercfg.exe /setactive SCHEME_CURRENT
                Write-Line "restored power setting $($e.setting) = $($e.oldValue)" 'OK'
            }
            'nic'   {
                try {
                    Set-NetAdapterAdvancedProperty -Name $e.adapter -RegistryKeyword $e.keyword -RegistryValue "$($e.oldValue)" -ErrorAction Stop
                    Write-Line "restored NIC $($e.adapter) :: $($e.keyword) = $($e.oldValue)" 'OK'
                } catch { Write-Line "could not restore NIC $($e.adapter) :: $($e.keyword)" 'WARN' }
            }
            'regkey' {
                if (Test-Path $e.path) { Remove-Item -Path $e.path -Recurse -Force -ErrorAction SilentlyContinue; Write-Line "removed  KEY $($e.path)" 'OK' }
            }
            'fsutil' {
                if ($null -ne $e.oldValue) {
                    if ($e.setting -eq 'disablelastaccess') { & fsutil.exe behavior set disablelastaccess $e.oldValue | Out-Null }
                    if ($e.setting -eq '8dot3name')         { & fsutil.exe 8dot3name set $e.oldValue | Out-Null }
                    Write-Line "restored fsutil $($e.setting) = $($e.oldValue)" 'OK'
                }
            }
            'devpower' {
                try {
                    $d = Get-CimInstance -Namespace root\wmi -ClassName MSPower_DeviceEnable -ErrorAction Stop | Where-Object { $_.InstanceName -eq $e.instance }
                    if ($d) { $d | Set-CimInstance -Property @{ Enable = [bool]$e.oldValue } -ErrorAction Stop; Write-Line "restored device power saving: $($e.instance)" 'OK' }
                } catch { Write-Line "could not restore device power saving for $($e.instance)" 'WARN' }
            }
            'task' {
                try { Enable-ScheduledTask -TaskPath $e.path -TaskName $e.name -ErrorAction Stop | Out-Null; Write-Line "re-enabled task $($e.name)" 'OK' }
                catch { Write-Line "could not re-enable task $($e.name)" 'WARN' }
            }
            'task-disable' {
                try { Disable-ScheduledTask -TaskPath $e.path -TaskName $e.name -ErrorAction Stop | Out-Null; Write-Line "re-disabled task $($e.name)" 'OK' } catch {}
            }
            'dns' {
                try {
                    if ([string]::IsNullOrWhiteSpace($e.oldStatic)) {
                        Set-DnsClientServerAddress -InterfaceIndex $e.ifIndex -ResetServerAddresses -ErrorAction Stop
                    } else {
                        Set-DnsClientServerAddress -InterfaceIndex $e.ifIndex -ServerAddresses ($e.oldStatic -split '[,\s]+' | Where-Object { $_ }) -ErrorAction Stop
                    }
                    Write-Line "restored DNS on $($e.adapter)" 'OK'
                } catch { Write-Line "could not restore DNS on $($e.adapter)" 'WARN' }
            }
            'cap'  { Add-PartCap "$($e.name)" }
            'feat' { Add-PartFeat "$($e.name)" }
            'app'  { Add-PartApp "$($e.name)" }
            'mmagent' {
                if ("$($e.feature)" -eq 'PageCombining') {
                    try { Start-Service -Name SysMain -ErrorAction SilentlyContinue; Enable-MMAgent -PageCombining -ErrorAction Stop; Write-Line "restored page combining (reboot to apply)" 'OK' }
                    catch { Write-Line "could not re-enable page combining now. After the reboot run: Enable-MMAgent -PageCombining" 'WARN' }
                } else {
                try {
                    Start-Service -Name SysMain -ErrorAction SilentlyContinue
                    Enable-MMAgent -MemoryCompression -ErrorAction Stop
                    Write-Line "restored memory compression (reboot to apply)" 'OK'
                } catch { Write-Line "could not re-enable memory compression now. After the reboot run: Enable-MMAgent -MemoryCompression" 'WARN' }
                }
            }
        }
    }
    try { [IO.File]::Move($journal.FullName, (Join-Path $LogDir ($journal.Name -replace '^undo-', 'undone-'))) } catch { Write-Line "The journal could not be marked as used ($($_.Exception.Message))" 'INFO' }
    Write-Output "@@UNDONE@@$($journal.Name)"
    Write-Line "Undo complete. Reboot. (What went with the Strip Windows tab is asked for again; apps from the bloat list come back from the Store.)" 'OK'
    exit 0
}

$before = $null
if ($Benchmark) { $before = Get-Snapshot; Show-Snapshot $before 'BEFORE' }

$rpAge = 999; try { $rpAge = ([datetime]::UtcNow - [datetime]::Parse("$(Read-RegValue 'HKLM:\SOFTWARE\EventHorizon' 'RestorePoint')", [Globalization.CultureInfo]::InvariantCulture, [Globalization.DateTimeStyles]::AdjustToUniversal)).TotalHours } catch {}
if (-not $DryRun -and -not $NoRestorePoint -and $rpAge -ge 0 -and $rpAge -lt 24) { Write-Line "Using today's restore point." 'INFO' }
elseif ($Quick -and "$(Read-RegValue 'HKLM:\SOFTWARE\EventHorizon' 'RestorePointFailed')" -eq (Get-Date).ToString('yyyy-MM-dd')) { Write-Line "No restore point: Windows could not make one earlier today. Undo last run still works." 'INFO' }
elseif (-not $DryRun -and -not $NoRestorePoint) {
    try {
        Enable-ComputerRestore -Drive "$env:SystemDrive\" -ErrorAction SilentlyContinue
        Checkpoint-Computer -Description "Before Event Horizon" -RestorePointType 'MODIFY_SETTINGS' -ErrorAction Stop
        try { if (-not (Test-Path 'HKLM:\SOFTWARE\EventHorizon')) { New-Item -Path 'HKLM:\SOFTWARE\EventHorizon' -Force | Out-Null }; New-ItemProperty -Path 'HKLM:\SOFTWARE\EventHorizon' -Name RestorePoint -Value ([datetime]::UtcNow.ToString('o')) -PropertyType String -Force | Out-Null } catch {}
        Write-Line "System restore point created." 'OK'
    } catch {
        $today = (Get-Date).ToString('yyyy-MM-dd')
        Write-Line "Could not create restore point: $(Get-RestoreFailureReason $_.Exception.Message) Continuing; Undo last run still works." $(if ("$(Read-RegValue 'HKLM:\SOFTWARE\EventHorizon' 'RestorePointFailed')" -eq $today) { 'INFO' } else { 'WARN' })
        try { if (-not (Test-Path 'HKLM:\SOFTWARE\EventHorizon')) { New-Item -Path 'HKLM:\SOFTWARE\EventHorizon' -Force | Out-Null }; New-ItemProperty -Path 'HKLM:\SOFTWARE\EventHorizon' -Name RestorePointFailed -Value $today -PropertyType String -Force | Out-Null } catch {}
    }
}

$offIds = @($SwitchOff -split '[,;\s]+' | Where-Object { $_ })
if ($offIds.Count -gt 0) {
    Write-Line "Switching off $($offIds.Count) option$(if ($offIds.Count -ne 1) { 's' })" 'STEP'
    Switch-Off $offIds
    $script:AppxAll = $null
}

$pol     = 'HKLM:\SOFTWARE\Policies\Microsoft'
$hkcuPol = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Policies\Explorer'
$hklmExp = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer'

# Bloat apps
if (-not $KeepApps) {
Write-Line "Removing bloatware apps..." 'STEP'

$keepBloatList = @($KeepBloat -split '[,;\s]+' | Where-Object { $_ })
foreach ($app in $Bloat) {
    if ($app -in $keepBloatList) { if (@(Get-AppxAllOnce | Where-Object { $_.Name -like $app }).Count -gt 0) { Write-Line "APPX keeping $app (you chose to keep it)" 'INFO' }; continue }
    $guard = $Protected | Where-Object { $app -like "$_*" }
    if ($guard) { Write-Line "APPX skip (protected) $app" 'WARN'; continue }
    if ($keepGameBar -and $app -in 'Microsoft.XboxGamingOverlay','Microsoft.XboxGameOverlay') {
        Write-Line "APPX keeping $app (Game Bar kept)" 'INFO'; continue
    }
    Remove-App $app
}

Remove-RegKey 'HKLM:\SOFTWARE\Microsoft\WindowsUpdate\Orchestrator\UScheduler_Oobe\OutlookUpdate'
Remove-RegKey 'HKLM:\SOFTWARE\Microsoft\WindowsUpdate\Orchestrator\UScheduler_Oobe\DevHomeUpdate'
} else { Skip-Line "bloat app removal (-KeepApps)" }

# Game Bar
if (-not $keepGameBar) {
    Write-Line "Xbox Game Bar off (-NoGameBar): overlay, capture, Win+G and the controller button..." 'STEP'
    foreach ($gbApp in 'Microsoft.XboxGamingOverlay','Microsoft.XboxGameOverlay') { Remove-App $gbApp }
    foreach ($proto in 'ms-gamebar','ms-gamebarservices','ms-gamingoverlay') {
        $base = "HKLM:\SOFTWARE\Classes\$proto"
        Set-Reg -Path $base -Name '(Default)'    -Value "URL:$proto" -Type String
        Set-Reg -Path $base -Name 'URL Protocol' -Value ''           -Type String
        Set-Reg -Path $base -Name 'NoOpenWith'   -Value ''           -Type String
        Set-Reg -Path "$base\shell\open\command" -Name '(Default)' `
                -Value "`"$env:SystemRoot\System32\systray.exe`"" -Type String
    }
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR' -Name 'AppCaptureEnabled' -Value 0
    Set-Reg -Path 'HKCU:\System\GameConfigStore' -Name 'GameDVR_Enabled' -Value 0
    Set-Reg -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'UseNexusForGameBarEnabled' -Value 0
    Set-Reg -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'ShowStartupPanel' -Value 0
    Set-Reg -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\GameDVR' -Name 'AllowGameDVR' -Value 0
    Disable-Svc 'BcastDVRUserService'
}

# Telemetry, ads, suggestions
if (-not $KeepTelemetry) {
$script:TouchFor = 'KeepTelemetry'
Write-Line "Disabling telemetry, ads and suggestions..." 'STEP'
$pol = 'HKLM:\SOFTWARE\Policies\Microsoft'
$dc = "$pol\Windows\DataCollection"
$telLevel = 0
if ($XboxAchievements) { $telLevel = 1 }
Set-Reg -Path $dc -Name 'AllowTelemetry' -Value $telLevel
if (-not $XboxAchievements) { foreach ($s in 'DiagTrack','dmwappushservice') { Disable-Svc $s } }
Set-Reg -Path $dc -Name 'AllowCommercialDataPipeline' -Value 0
Set-Reg -Path $dc -Name 'AllowDeviceNameInTelemetry' -Value 0
Set-Reg -Path $dc -Name 'DoNotShowFeedbackNotifications' -Value 1
Set-Reg -Path $dc -Name 'LimitDiagnosticLogCollection' -Value 1
Set-Reg -Path $dc -Name 'LimitDumpCollection' -Value 1
Set-Reg -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection' -Name 'AllowTelemetry' -Value $telLevel
Set-Reg -Path "$pol\Windows\AdvertisingInfo" -Name 'DisabledByGroupPolicy' -Value 1
Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo' -Name 'Enabled' -Value 0

Set-Reg -Path "$pol\SQMClient\Windows" -Name 'CEIPEnable' -Value 0
Set-Reg -Path "$pol\Windows\AppCompat" -Name 'AITEnable' -Value 0
Set-Reg -Path "$pol\Windows\AppCompat" -Name 'DisableInventory' -Value 1
Set-Reg -Path "$pol\Windows\AppCompat" -Name 'DisableUAR' -Value 1
Set-Reg -Path "$pol\Windows\Windows Error Reporting" -Name 'Disabled' -Value 1
Set-Reg -Path 'HKLM:\SOFTWARE\Microsoft\Windows\Windows Error Reporting' -Name 'Disabled' -Value 1

Set-Reg -Path "$pol\Windows\System" -Name 'EnableActivityFeed' -Value 0
Set-Reg -Path "$pol\Windows\System" -Name 'PublishUserActivities' -Value 0
Set-Reg -Path "$pol\Windows\System" -Name 'UploadUserActivities' -Value 0
Set-Reg -Path 'HKCU:\Software\Policies\Microsoft\Windows\CloudContent' -Name 'DisableTailoredExperiencesWithDiagnosticData' -Value 1
Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Privacy' -Name 'TailoredExperiencesWithDiagnosticDataEnabled' -Value 0
Set-Reg -Path 'HKCU:\Software\Microsoft\InputPersonalization' -Name 'RestrictImplicitInkCollection' -Value 1
Set-Reg -Path 'HKCU:\Software\Microsoft\InputPersonalization' -Name 'RestrictImplicitTextCollection' -Value 1
Set-Reg -Path 'HKCU:\Software\Microsoft\InputPersonalization\TrainedDataStore' -Name 'HarvestContacts' -Value 0
Set-Reg -Path "$pol\Windows\TextInput" -Name 'AllowLinguisticDataCollection' -Value 0
Set-Reg -Path 'HKCU:\Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy' -Name 'HasAccepted' -Value 0
Set-Reg -Path 'HKCU:\Software\Microsoft\Siuf\Rules' -Name 'NumberOfSIUFInPeriod' -Value 0

$cc = "$pol\Windows\CloudContent"
Set-Reg -Path $cc -Name 'DisableWindowsConsumerFeatures' -Value 1
Set-Reg -Path $cc -Name 'DisableSoftLanding' -Value 1
Set-Reg -Path $cc -Name 'DisableCloudOptimizedContent' -Value 1
Set-Reg -Path $cc -Name 'DisableConsumerAccountStateContent' -Value 1
$cdm = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager'
foreach ($v in 'ContentDeliveryAllowed','FeatureManagementEnabled','OemPreInstalledAppsEnabled','PreInstalledAppsEnabled',
               'PreInstalledAppsEverEnabled','SilentInstalledAppsEnabled','SoftLandingEnabled','SystemPaneSuggestionsEnabled',
               'RotatingLockScreenOverlayEnabled','SubscribedContent-310093Enabled','SubscribedContent-338388Enabled',
               'SubscribedContent-338389Enabled','SubscribedContent-338393Enabled','SubscribedContent-353694Enabled',
               'SubscribedContent-353696Enabled','SubscribedContent-353698Enabled') {
    Set-Reg -Path $cdm -Name $v -Value 0
}

$ws = "$pol\Windows\Windows Search"
Set-Reg -Path $ws -Name 'AllowCortana' -Value 0
Set-Reg -Path $ws -Name 'DisableWebSearch' -Value 1
Set-Reg -Path $ws -Name 'ConnectedSearchUseWeb' -Value 0
Set-Reg -Path $ws -Name 'AllowCloudSearch' -Value 0
Set-Reg -Path $ws -Name 'EnableDynamicContentInWSB' -Value 0
Set-Reg -Path 'HKCU:\Software\Policies\Microsoft\Windows\Explorer' -Name 'DisableSearchBoxSuggestions' -Value 1
Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search' -Name 'BingSearchEnabled' -Value 0
Set-Reg -Path "$pol\Dsh" -Name 'AllowNewsAndInterests' -Value 0

Set-Reg -Path "$pol\Windows\DeliveryOptimization" -Name 'DODownloadMode' -Value 0

Set-Reg -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Remote Assistance' -Name 'fAllowToGetHelp' -Value 0

# Deeper privacy: usage tracking, cloud sync, input data, vendor telemetry, nags
Write-Line "Deeper privacy settings..." 'STEP'
$hkcuPol = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Policies\Explorer'
$hklmExp = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer'
Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'Start_TrackProgs' -Value 0
Set-Reg -Path $hklmExp -Name 'NoInstrumentation' -Value 1
Set-Reg -Path "$pol\Windows\WDI\{9c5a40da-b965-4fc3-8781-88dd50a6299d}" -Name 'ScenarioExecutionEnabled' -Value 0
# Control\Diagnostics\Performance is locked by Windows; the WDI policy above turns the same tracing off.
$ss = "$pol\Windows\SettingSync"
Set-Reg -Path $ss -Name 'DisableSettingSync' -Value 2
Set-Reg -Path $ss -Name 'DisableSettingSyncUserOverride' -Value 1
Set-Reg -Path $ss -Name 'DisableWindowsSettingSync' -Value 2
Set-Reg -Path "$pol\Windows\System" -Name 'AllowCrossDeviceClipboard' -Value 0
Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\CrossDeviceResume\Configuration' -Name 'IsResumeAllowed' -Value 0
Set-Reg -Path "$pol\Windows\Messaging" -Name 'AllowMessageSync' -Value 0
Set-Reg -Path 'HKCU:\Software\Microsoft\Input\Settings' -Name 'InsightsEnabled' -Value 0
Set-Reg -Path 'HKCU:\Software\Microsoft\Input\TIPC' -Name 'Enabled' -Value 0
Set-Reg -Path 'HKLM:\SOFTWARE\Microsoft\Input\TIPC' -Name 'Enabled' -Value 0
Set-Reg -Path "$pol\Windows\TabletPC" -Name 'PreventHandwritingDataSharing' -Value 1
Set-Reg -Path "$pol\Windows\HandwritingErrorReports" -Name 'PreventHandwritingErrorReports' -Value 1
Set-Reg -Path "$pol\Speech" -Name 'AllowSpeechModelUpdate' -Value 0
Set-Reg -Path "$pol\MRT" -Name 'DontReportInfectionInformation' -Value 1
Set-Reg -Path 'HKCU:\Software\NVIDIA Corporation\NVControlPanel2\Client' -Name 'OptInOrOutPreference' -Value 0
Set-Reg -Path 'HKCU:\Software\Policies\Microsoft\office\16.0\common' -Name 'sendcustomerdata' -Value 0
Set-Reg -Path 'HKCU:\Software\Policies\Microsoft\office\16.0\common' -Name 'qmenable' -Value 0
Set-Reg -Path 'HKCU:\Software\Policies\Microsoft\office\common\clienttelemetry' -Name 'sendtelemetry' -Value 3
Set-Reg -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment' -Name 'DOTNET_CLI_TELEMETRY_OPTOUT' -Value '1' -Type String
Set-Reg -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment' -Name 'POWERSHELL_TELEMETRY_OPTOUT' -Value '1' -Type String
Set-Reg -Path "$pol\FindMyDevice" -Name 'AllowFindMyDevice' -Value 0
Set-Reg -Path "$pol\Windows\WindowsAI" -Name 'DisableSettingsAgent' -Value 1
Set-Reg -Path 'HKCU:\Control Panel\International\User Profile' -Name 'HttpAcceptLanguageOptOut' -Value 1
$cs = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore'
Set-Reg -Path "$cs\appDiagnostics" -Name 'Value' -Value 'Deny' -Type String
Set-Reg -Path "$cs\generativeAI" -Name 'Value' -Value 'Deny' -Type String
foreach ($v in 'DisableWindowsSpotlightFeatures','DisableWindowsSpotlightWindowsWelcomeExperience','DisableWindowsSpotlightOnActionCenter','DisableWindowsSpotlightOnSettings','DisableThirdPartySuggestions') {
    Set-Reg -Path "$pol\Windows\CloudContent" -Name $v -Value 1
}
Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' -Name 'RotatingLockScreenEnabled' -Value 0
Set-Reg -Path $hklmExp -Name 'AllowOnlineTips' -Value 0
Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'ShowSyncProviderNotifications' -Value 0
Set-Reg -Path "$pol\Windows\OOBE" -Name 'DisablePrivacyExperience' -Value 1
Set-Reg -Path "$pol\Windows\PreviewBuilds" -Name 'AllowBuildPreview' -Value 0
Set-Reg -Path "$pol\Windows\PreviewBuilds" -Name 'EnableExperimentation' -Value 0
Set-Reg -Path "$pol\Windows\WindowsUpdate\AU" -Name 'NoAutoRebootWithLoggedOnUsers' -Value 1
Set-Reg -Path "$pol\Windows\WindowsUpdate\AU" -Name 'AUPowerManagement' -Value 0
Set-Reg -Path "$pol\Windows\Task Scheduler\Maintenance" -Name 'WakeUp' -Value 0

} else { Skip-Line "telemetry, ads and privacy settings (-KeepTelemetry)" }

if ($NoVendorBloat) {
    Write-Line "Blocking manufacturer app auto-installs (-NoVendorBloat)" 'STEP'
    Set-Reg -Path "$pol\Windows\Device Metadata" -Name 'PreventDeviceMetadataFromNetwork' -Value 1
    Set-Reg -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager' -Name 'DisableWpbtExecution' -Value 1
}

if ($NoDriverUpdates) {
    Write-Line "Windows Update will no longer deliver drivers (-NoDriverUpdates)" 'STEP'
    Set-Reg -Path "$pol\Windows\WindowsUpdate" -Name 'ExcludeWUDriversInQualityUpdate' -Value 1
    Set-Reg -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\DriverSearching' -Name 'SearchOrderConfig' -Value 0
}

if (-not $KeepTelemetry) {
$script:TouchFor = 'KeepTelemetry'
$tasks = @(
    @('\Microsoft\Windows\Application Experience\','Microsoft Compatibility Appraiser'),
    @('\Microsoft\Windows\Application Experience\','Microsoft Compatibility Appraiser Exp'),
    @('\Microsoft\Windows\Application Experience\','ProgramDataUpdater'),
    @('\Microsoft\Windows\Application Experience\','StartupAppTask'),
    @('\Microsoft\Windows\Application Experience\','PcaPatchDbTask'),
    @('\Microsoft\Windows\Application Experience\','MareBackup'),
    @('\Microsoft\Windows\Customer Experience Improvement Program\','Consolidator'),
    @('\Microsoft\Windows\Customer Experience Improvement Program\','UsbCeip'),
    @('\Microsoft\Windows\Autochk\','Proxy'),
    @('\Microsoft\Windows\Feedback\Siuf\','DmClient'),
    @('\Microsoft\Windows\Feedback\Siuf\','DmClientOnScenarioDownload'),
    @('\Microsoft\Windows\DiskDiagnostic\','Microsoft-Windows-DiskDiagnosticDataCollector'),
    @('\Microsoft\Windows\DiskFootprint\','Diagnostics'),
    @('\Microsoft\Windows\Windows Error Reporting\','QueueReporting'),
    @('\Microsoft\Windows\Power Efficiency Diagnostics\','AnalyzeSystem'),
    @('\Microsoft\Windows\PI\','Sqm-Tasks'),
    @('\Microsoft\Windows\NetTrace\','GatherNetworkInfo'),
    @('\Microsoft\Windows\Device Information\','Device'),
    @('\Microsoft\Windows\Device Information\','Device User'),
    @('\Microsoft\Windows\Maps\','MapsUpdateTask'),
    @('\Microsoft\Windows\Maps\','MapsToastTask'),
    @('\Microsoft\Windows\Shell\','FamilySafetyMonitor'),
    @('\Microsoft\Windows\Shell\','FamilySafetyRefreshTask')
)
foreach ($t in $tasks) { Disable-Task $t[0] $t[1] }

} else { Skip-Line "telemetry scheduled tasks (-KeepTelemetry)" }

# Windows AI
if (-not $KeepAI) {
$script:TouchFor = 'KeepAI'
Write-Line "Killing Recall / Windows AI / Copilot..." 'STEP'
$ai = "$pol\Windows\WindowsAI"
Set-Reg -Path $ai -Name 'AllowRecallEnablement' -Value 0
Set-Reg -Path $ai -Name 'DisableAIDataAnalysis' -Value 1
Set-Reg -Path $ai -Name 'DisableClickToDo' -Value 1
Set-Reg -Path 'HKCU:\Software\Policies\Microsoft\Windows\WindowsAI' -Name 'DisableAIDataAnalysis' -Value 1
Set-Reg -Path "$pol\Windows\WindowsCopilot" -Name 'TurnOffWindowsCopilot' -Value 1
Set-Reg -Path 'HKCU:\Software\Policies\Microsoft\Windows\WindowsCopilot' -Name 'TurnOffWindowsCopilot' -Value 1
$paint = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint'
Set-Reg -Path $paint -Name 'DisableCocreator' -Value 1
Set-Reg -Path $paint -Name 'DisableGenerativeFill' -Value 1
Set-Reg -Path $paint -Name 'DisableImageCreator' -Value 1
Set-Reg -Path 'HKLM:\SOFTWARE\Policies\WindowsNotepad' -Name 'DisableAIFeatures' -Value 1
Disable-Feature 'Recall'

} else { Skip-Line "Recall / Copilot / AI settings (-KeepAI)" }

# Services
$script:TouchFor = 'KeepServices'
if (-not $KeepServices) { Write-Line "Disabling dead-weight services..." 'STEP' }
$killSvc = @(
    'DiagTrack','dmwappushservice','diagnosticshub.standardcollector.service','diagsvc',
    'WerSvc','wercplsupport','TroubleshootingSvc','PcaSvc','wisvc','RetailDemo',
    'MapsBroker',                      # maps app removed
    'Fax','WMPNetworkSvc','TrkWks','AJRouter','RemoteRegistry',
    'PhoneSvc','SmsRouter','MessagingService','WalletService','SEMgrSvc',
    'WpcMonSvc',                       # parental controls (Family app removed)
    'SharedRealitySvc','MixedRealityOpenXRSvc','perceptionsimulation','spectrum','VacSvc',
    'AssignedAccessManagerSvc',        # kiosk mode
    'NaturalAuthentication',           # dynamic lock via phone
    'WSAIFabricSvc'                    # Windows AI fabric
)
if ($XboxAchievements) {
    $killSvc = $killSvc | Where-Object { $_ -notin 'DiagTrack','dmwappushservice' }
    Write-Line "Keeping the telemetry service for Xbox achievements (-XboxAchievements)" 'STEP'
    Set-Reg -Path 'HKLM:\SOFTWARE\EventHorizon' -Name 'KeepAchievements' -Value 1
    if ($KeepTelemetry -and "$(Read-RegValue "$pol\Windows\DataCollection" 'AllowTelemetry')" -eq '0') { Set-Reg -Path "$pol\Windows\DataCollection" -Name 'AllowTelemetry' -Value 1 }
    $dtKey = 'HKLM:\SYSTEM\CurrentControlSet\Services\DiagTrack'
    $dtStart = $null
    try { $dtStart = (Get-ItemProperty -Path $dtKey -Name Start -ErrorAction Stop).Start } catch {}
    if ($dtStart -eq 4) {
        if ($DryRun) { Write-Line "SVC  would re-enable DiagTrack" 'DRY' }
        else {
            Set-ItemProperty -Path $dtKey -Name Start -Value 2 -ErrorAction SilentlyContinue
            Save-Undo @{ kind='svc'; name='DiagTrack'; oldStart=4 }
            Write-Line "SVC  re-enabled DiagTrack (Automatic)" 'OK'
        }
    }
} elseif (-not $KeepServices) {
    Write-Line "Telemetry service goes off (Xbox games still run; achievements may not unlock - add -XboxAchievements if that ever matters)." 'INFO'
}
if (-not $KeepServices) { foreach ($s in $killSvc) { Disable-Svc $s } } else { Skip-Line "dead-weight services (-KeepServices)" }

if ($NoIndexing) { Write-Line "Search indexer off (-NoIndexing)" 'STEP'; Disable-Svc 'WSearch' }
if ($NoMemoryCompression) {
    # Must run before SysMain is disabled: the MMAgent cmdlets talk to that service.
    Write-Line "Memory compression off (-NoMemoryCompression), applies after reboot" 'STEP'
    $smStart = $null
    try { $smStart = (Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\SysMain' -Name Start -ErrorAction Stop).Start } catch {}
    $mc = $null
    try { $mc = (Get-MMAgent -ErrorAction Stop).MemoryCompression } catch {}
    if ($smStart -eq 4)     { Write-Line "MEM  already off (SysMain is disabled)" 'INFO' }
    elseif ($mc -eq $false) { Write-Line "MEM  already off" 'INFO' }
    elseif ($DryRun)        { Write-Line "MEM  would run Disable-MMAgent -MemoryCompression" 'DRY' }
    else {
        try {
            Disable-MMAgent -MemoryCompression -ErrorAction Stop
            Save-Undo @{ kind='mmagent'; feature='MemoryCompression' }
            Write-Line "MEM  memory compression disabled" 'OK'
        } catch {
            if ("$($_.Exception.Message)" -match 'not recognized') {
                if ($NoSysMain) { Write-Line "MEM  the memory-compression command is not available here; SysMain is being switched off in this run, which turns compression off with it" 'INFO' }
                else { Write-Line "MEM  the memory-compression command is not available on this PC. Turn on 'SysMain off' (Services & memory) instead: compression runs inside SysMain" 'WARN' }
            } else { Write-Line "MEM  could not disable memory compression ($($_.Exception.Message))" 'WARN' }
        }
    }
    # Page combining: the memory manager periodically scans RAM for identical pages to merge. Same trade as
    # compression (CPU time for RAM), so it goes with it.
    $pc = $null
    try { $pc = (Get-MMAgent -ErrorAction Stop).PageCombining } catch {}
    if ($pc -eq $true -and $smStart -ne 4) {
        if ($DryRun) { Write-Line "MEM  would run Disable-MMAgent -PageCombining" 'DRY' }
        else {
            try {
                Disable-MMAgent -PageCombining -ErrorAction Stop
                Save-Undo @{ kind='mmagent'; feature='PageCombining' }
                Write-Line "MEM  page combining disabled" 'OK'
            } catch { Write-Line "MEM  could not disable page combining ($($_.Exception.Message))" 'INFO' }
        }
    }
}
if ($NoSysMain)  { Write-Line "SysMain off (-NoSysMain); memory compression goes with it" 'STEP'; Disable-Svc 'SysMain' }
if ($NoPrinting) {
    Write-Line "Printing + scanning off (-NoPrinting)" 'STEP'
    foreach ($s in 'Spooler','PrintNotify','PrintWorkflowUserSvc','StiSvc','WiaRpc') { Disable-Svc $s }
}
if ($NoBluetooth) {
    Write-Line "Bluetooth off (-NoBluetooth)" 'STEP'
    foreach ($s in 'bthserv','BTAGService','BthAvctpSvc','BluetoothUserService') { Disable-Svc $s }
}
if ($NoWifi) {
    $onWifi = $false
    try {
        $up = @(Get-NetAdapter -Physical -ErrorAction Stop | Where-Object { $_.Status -eq 'Up' })
        if ($up | Where-Object { "$($_.PhysicalMediaType)" -match '802\.11' }) { $onWifi = $true }
        if ($up.Count -eq 0) { $onWifi = $true }   # cannot tell: play it safe
    } catch { $onWifi = $true }
    if ($onWifi) { Write-Line "-NoWifi refused: this PC is on Wi-Fi (or the adapter state could not be read)." 'ERR' }
    else { Write-Line "Wi-Fi off (-NoWifi)" 'STEP'; foreach ($s in 'WlanSvc','WwanSvc') { Disable-Svc $s } }
}

if ($Aggressive) {
    $script:TouchFor = 'Aggressive'
    Write-Line "Aggressive extras (location)..." 'STEP'
    Disable-Svc 'lfsvc'
    Set-Reg -Path "$pol\Windows\LocationAndSensors" -Name 'DisableLocation' -Value 1
}

if ($NoSyncServices) {
    # Per-user services behind the Mail, Calendar and People apps. Disabling the template stops a copy being created
    # at the next sign-in (Microsoft's documented way to turn these off).
    Write-Line "Mail / calendar / contacts sync services off (-NoSyncServices); takes effect at next sign-in" 'STEP'
    foreach ($s in 'OneSyncSvc','PimIndexMaintenanceSvc','UnistoreSvc','UserDataSvc') { Disable-Svc $s }
}
if ($NoTouchKeyboard) {
    Write-Line "Touch keyboard / handwriting service off (-NoTouchKeyboard)" 'STEP'
    Disable-Svc 'TabletInputService'
}
if ($NoConnectedDevices) {
    Write-Line "Connected Devices Platform off (-NoConnectedDevices)" 'STEP'
    foreach ($s in 'CDPSvc','CDPUserSvc','NcbService','DevicesFlowUserSvc') { Disable-Svc $s }
}
if ($SvcTrim) {
    Write-Line "Unused services off: working out what this PC has no use for (-SvcTrim)" 'STEP'
    $trimPlan = @(Get-SvcTrimPlan)
    if ($trimPlan.Count -eq 0) { Write-Line "Every service this PC has no use for is already off" 'OK' }
    else {
        $svcKeys = @(Get-RegSubKeyNames 'HKLM:\SYSTEM\CurrentControlSet\Services')
        $trimDone = 0
        foreach ($item in $trimPlan) { if (Disable-SvcTrimmed $item $svcKeys) { $trimDone++ } }
        Write-Line ("{0} unused service(s) {1}. Each is on the Services page with a Turn on button." -f $trimDone, $(if ($DryRun) { 'would be turned off' } else { 'turned off' })) 'OK'
    }
}
if ($NoPushNotifications) {
    Write-Line "Windows toast notifications off (-NoPushNotifications)" 'STEP'
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\PushNotifications' -Name 'ToastEnabled' -Value 0
    Set-Reg -Path 'HKCU:\Software\Policies\Microsoft\Windows\Explorer' -Name 'DisableNotificationCenter' -Value 1
}

if ($LeanServices) {
    $script:TouchFor = 'LeanServices'
    Write-Line "Fault Tolerant Heap, NTFS bookkeeping, SleepStudy logs off ..." 'STEP'
    # FTH quietly slows down any program that crashed a few times; off, and clear its list
    Set-Reg -Path 'HKLM:\SOFTWARE\Microsoft\FTH' -Name 'Enabled' -Value 0
    if (-not $DryRun -and [IO.File]::Exists("$env:SystemRoot\System32\fthsvc.dll")) { & rundll32.exe fthsvc.dll,FthSysprepSpecialize }
    foreach ($fs in @(@('disablelastaccess', @('behavior','query','disablelastaccess'), @('behavior','set','disablelastaccess','1'), 1),
                      @('8dot3name',         @('8dot3name','query'),                    @('8dot3name','set','1'),                 1))) {
        if ($TouchList) { Add-Touch "fs|$($fs[0])"; continue }
        $old = Get-FsutilValue -QueryArgs $fs[1]
        if ($old -eq $fs[3]) { continue }
        if ($DryRun) { Write-Line "FS   would set $($fs[0]) = $($fs[3]) (was $old)" 'DRY'; continue }
        $fsArgs = $fs[2]
        & fsutil.exe @fsArgs | Out-Null
        if ($LASTEXITCODE -eq 0) { Save-Undo @{ kind='fsutil'; setting=$fs[0]; oldValue=$old }; Write-Line "FS   $($fs[0]) = $($fs[3]) (was $old)" 'OK' }
        else { Write-Line "FS   could not set $($fs[0])" 'WARN' }
    }
    if (-not $DryRun) {
        foreach ($log in 'Microsoft-Windows-SleepStudy/Diagnostic','Microsoft-Windows-Kernel-Processor-Power/Diagnostic','Microsoft-Windows-UserModePowerService/Diagnostic') {
            & wevtutil.exe set-log $log /e:false 2>$null | Out-Null
        }
    }

    Write-Line "Lean services: diagnostics, AutoPlay, file-sharing host, hotspot off..." 'STEP'
    foreach ($s in 'DPS','WdiServiceHost','WdiSystemHost','ShellHWDetection','LanmanServer','icssvc') { Disable-Svc $s }
}

if ($GroupServices) {
    # Microsoft's documented per-service value. Xbox and Gaming Services keep their own processes, so the Xbox app
    # and Game Bar keep working. Cost: a crashing service can take the rest of its group down with it.
    Write-Line "Grouping services into shared svchost processes, Xbox kept separate (-GroupServices)" 'STEP'
    $grouped = 0; $skipped = 0
    foreach ($name in @(Get-SvchostServiceNames)) {
        if ($name -match 'Xbl|Xbox|GamingServices') { continue }
        $key = "HKLM:\SYSTEM\CurrentControlSet\Services\$name"
        if ($TouchList) { Add-Touch "reg|$key|SvcHostSplitDisable|DWord|1"; continue }
        $old = $null; $had = $false
        try { $old = (Get-ItemProperty -Path $key -Name SvcHostSplitDisable -ErrorAction Stop).SvcHostSplitDisable; $had = $true } catch {}
        if ($had -and $old -eq 1) { continue }
        if ($DryRun) { $grouped++; continue }
        try {
            New-ItemProperty -Path $key -Name 'SvcHostSplitDisable' -Value 1 -PropertyType DWord -Force -ErrorAction Stop | Out-Null
            Save-Undo @{ kind='reg'; path=$key; name='SvcHostSplitDisable'; type='DWord'; hadValue=$had; oldValue=$old; keyExisted=$true }
            $grouped++
        } catch { $skipped++ }   # a few services are locked down by Windows; that is fine
    }
    $verb = 'grouped'; if ($DryRun) { $verb = 'would group' }
    Write-Line ("SVC  {0} {1} services ({2} protected by Windows, left alone)" -f $verb, $grouped, $skipped) 'OK'
    $thr = $null
    try { $thr = (Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control' -Name SvcHostSplitThresholdInKB -ErrorAction Stop).SvcHostSplitThresholdInKB } catch {}
    if ($null -ne $thr -and $thr -ne 3670016) { Set-Reg -Path 'HKLM:\SYSTEM\CurrentControlSet\Control' -Name 'SvcHostSplitThresholdInKB' -Value 3670016 }
}

if ($NoBackgroundApps) {
    Write-Line "Blocking Store apps from running in the background (-NoBackgroundApps)" 'STEP'
    Set-Reg -Path "$pol\Windows\AppPrivacy" -Name 'LetAppsRunInBackground' -Value 2
}

# Optional features
if (-not $KeepFeatures) {
Write-Line "Removing unused optional features..." 'STEP'
$script:CapCache = @()
$script:CapCache = @(Get-CapAllOnce); if ($null -eq $script:CapAll) { Write-Line "Could not list capabilities" 'WARN' }
foreach ($c in 'App.StepsRecorder*','MathRecognizer*','Print.Fax.Scan*','Microsoft.Wallpapers.Extended*','App.Support.QuickAssist*') {
    Remove-Capability $c
}
foreach ($f in 'WorkFolders-Client','Printing-XPSServices-Features','MSRDC-Infrastructure','MicrosoftWindowsPowerShellV2Root','MicrosoftWindowsPowerShellV2') {
    Disable-Feature $f
}
if ($Aggressive) {
    Remove-Capability 'Microsoft.Windows.PowerShell.ISE*'
    if (Test-PlayerLeft) { Remove-Capability 'Media.WindowsMediaPlayer*'; Disable-Feature 'WindowsMediaPlayer' }
    else { Write-Line "Kept the old Windows Media Player: nothing else here plays videos" 'INFO' }
}

} else { Skip-Line "optional feature removal (-KeepFeatures)" }

# Better programs in place of Windows' own
if ($SwapApps) {
    foreach ($swapId in @($SwapApps -split '[,;\s]+' | Where-Object { $_ } | Select-Object -Unique)) {
        if (-not $script:SwapTable.Contains($swapId)) { Write-Line "unknown program '$swapId' (skipped)" 'WARN'; continue }
        Write-Line "Replacing with $($script:SwapTable[$swapId].title)" 'STEP'
        Install-Swap $swapId
    }
}

# Parts of Windows
$script:RdcAsked = $false
if ($RemoveParts) {
    $partIds = @($RemoveParts -split '[,;\s]+' | Where-Object { $_ } | Select-Object -Unique)
    $partNo = 0
    foreach ($partId in $partIds) {
        $partNo++
        if (-not $script:PartTable.Contains($partId)) { Write-Line "unknown part '$partId' (skipped)" 'WARN'; continue }
        Write-Line "Removing $($script:PartTable[$partId].title) ($partNo of $($partIds.Count))" 'STEP'
        if ($partId -eq 'rdc') { if (Test-PartGone 'rdc') { Write-Line "Remote Desktop Connection is not installed" 'OK' } else { $script:RdcAsked = $true; Write-Line "$(if ($DryRun) { 'would run' } else { 'runs at the very end, because it can ask for a restart' }): mstsc /uninstall" $(if ($DryRun) { 'DRY' } else { 'INFO' }) }; continue }
        Remove-Part $partId
    }
    $script:CapAll = $null; $script:FeatAll = $null; $script:CapFail = $false; $script:FeatFail = $false; $script:AppxAll = $null
}

# OneDrive
if (-not $KeepOneDrive) {
Write-Line "Removing OneDrive..." 'STEP'
if (-not $DryRun) {
    foreach ($proc in 'OneDrive','FileCoAuth') { Stop-Process -Name $proc -Force -ErrorAction SilentlyContinue }
    $setup = @("$env:SystemRoot\System32\OneDriveSetup.exe","$env:SystemRoot\SysWOW64\OneDriveSetup.exe") |
             Where-Object { Test-Path $_ } | Select-Object -First 1
    if ($setup) { Start-Process $setup '/uninstall' -Wait -ErrorAction SilentlyContinue }
}
Set-Reg -Path "$pol\Windows\OneDrive" -Name 'DisableFileSyncNGSC' -Value 1

} else { Skip-Line "OneDrive removal (-KeepOneDrive)" }

# Edge policies
if (-not $KeepEdge) {
$script:TouchFor = 'KeepEdge'
Write-Line "Debloating Edge (keeping it installed)..." 'STEP'
$edge = "$pol\Edge"
foreach ($kv in @(
    @('StartupBoostEnabled',0), @('BackgroundModeEnabled',0), @('HideFirstRunExperience',1),
    @('MetricsReportingEnabled',0), @('DiagnosticData',0), @('PersonalizationReportingEnabled',0),
    @('UserFeedbackAllowed',0), @('ShowRecommendationsEnabled',0), @('SpotlightExperiencesAndRecommendationsEnabled',0),
    @('EdgeShoppingAssistantEnabled',0), @('HubsSidebarEnabled',0), @('DefaultBrowserSettingEnabled',0)
)) { Set-Reg -Path $edge -Name $kv[0] -Value $kv[1] }

} else { Skip-Line "Edge settings (-KeepEdge)" }

# Gaming and input
if ($GamingTweaks) {
    Write-Line "Gaming / input tweaks (-GamingTweaks)..." 'STEP'

    if (-not $KeepMouseAccel) {
        $mouse = 'HKCU:\Control Panel\Mouse'
        Set-Reg -Path $mouse -Name 'MouseSpeed'      -Value '0' -Type String
        Set-Reg -Path $mouse -Name 'MouseThreshold1' -Value '0' -Type String
        Set-Reg -Path $mouse -Name 'MouseThreshold2' -Value '0' -Type String
    }

    Set-Reg -Path 'HKCU:\Control Panel\Accessibility\StickyKeys'        -Name 'Flags' -Value '506' -Type String
    Set-Reg -Path 'HKCU:\Control Panel\Accessibility\Keyboard Response' -Name 'Flags' -Value '122' -Type String
    Set-Reg -Path 'HKCU:\Control Panel\Accessibility\ToggleKeys'        -Name 'Flags' -Value '58'  -Type String

    Set-Reg -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'AutoGameModeEnabled' -Value 1
    Set-Reg -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'AllowAutoGameMode'   -Value 1

    Set-Reg -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Power' -Name 'HiberbootEnabled' -Value 0

    $mm = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile'
    Set-Reg -Path $mm -Name 'SystemResponsiveness' -Value 10
    Set-Reg -Path $mm -Name 'NetworkThrottlingIndex' -Value -1

    # "Optimizations for windowed games": DX10/11 games in a window or borderless get the flip presentation model
    # instead of the legacy blt one = lower frame latency. Merge, never clobber, the string.
    $dxKey = 'HKCU:\Software\Microsoft\DirectX\UserGpuPreferences'
    $dxCur = ''
    try { $dxCur = "$((Get-ItemProperty -Path $dxKey -Name 'DirectXUserGlobalSettings' -ErrorAction Stop).DirectXUserGlobalSettings)" } catch {}
    $dxParts = @($dxCur -split ';' | Where-Object { $_ -and $_ -notmatch '^SwapEffectUpgradeEnable=' })
    $dxParts += 'SwapEffectUpgradeEnable=1'
    Set-Reg -Path $dxKey -Name 'DirectXUserGlobalSettings' -Value (($dxParts -join ';') + ';') -Type String

    Set-Reg -Path 'HKCU:\System\GameConfigStore' -Name 'GameDVR_Enabled' -Value 0
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\GameDVR' -Name 'HistoricalCaptureEnabled' -Value 0

    Set-Reg -Path 'HKCU:\Software\Microsoft\Multimedia\Audio' -Name 'UserDuckingPreference' -Value 3

    $isLaptop = $false
    if (Test-IsLaptop) { $isLaptop = $true }
    if ($KeepPowerPlan) {
        Write-Line "POWER keeping your current power plan (-KeepPowerPlan)" 'INFO'
    } elseif ($isLaptop) {
        Write-Line "POWER battery detected: leaving the power plan alone." 'WARN'
    } elseif ($cpu.DualCcd) {
        Write-Line "POWER dual-CCD Ryzen: staying on Balanced so core parking keeps working." 'WARN'
    } elseif ($DryRun) {
        Write-Line "POWER would activate the Ultimate Performance plan" 'DRY'
    } else {
        $prev = Get-ActivePowerScheme
        $list = ''
        try { $list = (& powercfg.exe /list 2>$null) -join "`n" } catch {}
        $target = $null
        $marker = $null
        foreach ($mk in 'HKLM:\SOFTWARE\EventHorizon','HKLM:\SOFTWARE\EtherealTweaks') { if (-not $marker) { try { $marker = (Get-ItemProperty -Path $mk -Name 'UltimatePlanGuid' -ErrorAction Stop).UltimatePlanGuid } catch {} } }
        if ($marker -and $list -match [regex]::Escape($marker)) {
            $target = $marker
        } elseif ($list -match "($($script:GuidRx))\s+\(Ultimate Performance\)") {
            $target = $Matches[1]
        } else {
            $out = ''
            try { $out = (& powercfg.exe /duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61 2>$null) -join ' ' } catch {}
            if ($out -match $script:GuidRx) {
                $target = $Matches[0]
                Set-Reg -Path 'HKLM:\SOFTWARE\EventHorizon' -Name 'UltimatePlanGuid' -Value $target -Type String
            }
        }
        if (-not $target) { $target = '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c' }   # High performance fallback
        & powercfg.exe /setactive $target
        if ($LASTEXITCODE -eq 0) {
            Save-Undo @{ kind='power'; scheme=$prev }
            Write-Line "POWER plan active: $target (was $prev)" 'OK'
        } else { Write-Line "POWER could not activate $target" 'WARN' }
    }

    # On whichever plan is active: no USB selective suspend (mouse/keyboard never nap) and no PCIe link power saving
    # (GPU/NVMe/NIC never wake from a low state).
    if (-not $isLaptop) {
        if ($DryRun) { Add-Touch 'pwr|2a737441-1930-4402-8d77-b2bebba308a3|48e6b7a6-50f5-4782-a5d4-53bb8f07e226|AC'; Add-Touch 'pwr|501a4d13-42af-4429-9fd1-a8218c268e20|ee12f906-d277-404b-b6da-e5fa1a576df5|AC'; Write-Line "POWER would turn off USB selective suspend + PCIe link power saving" 'DRY' }
        else {
            [void](Set-PowerValue '2a737441-1930-4402-8d77-b2bebba308a3' '48e6b7a6-50f5-4782-a5d4-53bb8f07e226' 0)
            [void](Set-PowerValue '501a4d13-42af-4429-9fd1-a8218c268e20' 'ee12f906-d277-404b-b6da-e5fa1a576df5' 0)
            & powercfg.exe /setactive SCHEME_CURRENT
            Write-Line "POWER USB selective suspend + PCIe link power saving off" 'OK'
        }
    }
}

# Input path
if ($InputTweaks) {
    Write-Line "Input path tweaks (-InputTweaks)..." 'STEP'
    Add-Touch 'dev|usbhid'

    # USB and HID devices: untick "Allow the computer to turn off this device to save power", so the mouse, keyboard
    # and the hubs they hang off never get suspended.
    try {
        $devs = @(Get-CimInstance -Namespace root\wmi -ClassName MSPower_DeviceEnable -ErrorAction Stop |
                  Where-Object { $_.InstanceName -match '^(USB|HID)\\' -and $_.Enable })
        foreach ($d in $devs) {
            if ($DryRun) { Write-Line "DEV  would stop Windows powering off $($d.InstanceName)" 'DRY'; continue }
            try {
                $d | Set-CimInstance -Property @{ Enable = $false } -ErrorAction Stop
                Save-Undo @{ kind='devpower'; instance=$d.InstanceName; oldValue=$true }
                Write-Line "DEV  power-off disabled: $($d.InstanceName)" 'OK'
            } catch { Write-Line "DEV  could not change $($d.InstanceName)" 'WARN' }
        }
        if ($devs.Count -eq 0) { Write-Line "DEV  no USB/HID devices allowed to power off; nothing to do" 'INFO' }
    } catch { Write-Line "DEV  could not read device power settings" 'WARN' }

    Set-Reg -Path 'HKCU:\Control Panel\Keyboard' -Name 'KeyboardDelay' -Value '0' -Type String
    Set-Reg -Path 'HKCU:\Control Panel\Keyboard' -Name 'KeyboardSpeed' -Value '31' -Type String

}

# Snappy desktop
if ($SnappyUI) {
    Write-Line "Desktop responsiveness (-SnappyUI)..." 'STEP'
    # Submenus open instantly instead of after 400 ms
    Set-Reg -Path 'HKCU:\Control Panel\Desktop' -Name 'MenuShowDelay' -Value '0' -Type String
    # Startup apps launch at sign-in instead of after an artificial delay
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize' -Name 'StartupDelayInMSec' -Value 0
    Set-Reg -Path 'HKCU:\Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\Bags\AllFolders\Shell' -Name 'FolderType' -Value 'NotSpecified' -Type String
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' -Name 'EnableTransparency' -Value 0
    Set-Reg -Path 'HKCU:\Control Panel\Desktop\WindowMetrics' -Name 'MinAnimate' -Value '0' -Type String
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'TaskbarAnimations' -Value 0
    Set-Reg -Path 'HKCU:\Control Panel\Mouse' -Name 'MouseHoverTime' -Value '10' -Type String
    Set-Reg -Path $hklmExp -Name 'NoInternetOpenWith' -Value 1
    Set-Reg -Path $hkcuPol -Name 'NoResolveSearch' -Value 1
    Set-Reg -Path $hkcuPol -Name 'NoResolveTrack' -Value 1
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer' -Name 'MultipleInvokePromptMinimum' -Value 100
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings' -Name 'TaskbarEndTask' -Value 1
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'HideFileExt' -Value 0
    Set-Reg -Path 'HKCU:\Software\Microsoft\Shell\USB' -Name 'NotifyOnUsbErrors' -Value 0
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\NamingTemplates' -Name 'ShortcutNameTemplate' -Value '"%s.lnk"' -Type String
    $ctxRoot = 'HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}'
    if (-not $DryRun -and -not (Test-Path $ctxRoot)) { Save-Undo @{ kind='regkey'; path=$ctxRoot } }
    Set-Reg -Path "$ctxRoot\InprocServer32" -Name '(Default)' -Value '' -Type String
}

# Personal preferences
$adv = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'
if ($DarkMode) {
    Write-Line "Dark mode (-DarkMode)" 'STEP'
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' -Name 'AppsUseLightTheme' -Value 0
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' -Name 'SystemUsesLightTheme' -Value 0
}
if ($TaskbarLeft) {
    Write-Line "Taskbar aligned left (-TaskbarLeft)" 'STEP'
    Set-Reg -Path $adv -Name 'TaskbarAl' -Value 0
}
if ($CleanTaskbar) {
    Write-Line "Clean taskbar: no Task View button, search as an icon (-CleanTaskbar)" 'STEP'
    Set-Reg -Path $adv -Name 'ShowTaskViewButton' -Value 0
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search' -Name 'SearchboxTaskbarMode' -Value 1
}
if ($ShowHiddenFiles) {
    Write-Line "Hidden files shown in Explorer (-ShowHiddenFiles)" 'STEP'
    Set-Reg -Path $adv -Name 'Hidden' -Value 1
}
if ($OpenToThisPC) {
    Write-Line "Explorer opens to This PC (-OpenToThisPC)" 'STEP'
    Set-Reg -Path $adv -Name 'LaunchTo' -Value 1
}
if ($NoRecentItems) {
    Write-Line "No recent files / frequent folders (-NoRecentItems)" 'STEP'
    Set-Reg -Path $adv -Name 'Start_TrackDocs' -Value 0
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer' -Name 'ShowRecent' -Value 0
    Set-Reg -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer' -Name 'ShowFrequent' -Value 0
}
if ($LongPaths) {
    Write-Line "Long file paths allowed (-LongPaths)" 'STEP'
    Set-Reg -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem' -Name 'LongPathsEnabled' -Value 1
}
if ($NoUpdaterTasks) {
    Write-Line "Third-party updater tasks off (-NoUpdaterTasks)" 'STEP'
    $upd = Get-UpdaterTasks
    if ($upd.Count -eq 0) { Write-Line "TASK no third-party updater tasks found" 'INFO' }
    foreach ($tk in $upd) {
        if ("$($tk.State)" -eq 'Disabled') { continue }
        if ($DryRun) { Write-Line "TASK would disable $($tk.TaskName)" 'DRY'; continue }
        try { Disable-ScheduledTask -TaskPath $tk.TaskPath -TaskName $tk.TaskName -ErrorAction Stop | Out-Null; Save-Undo @{ kind='task'; path=$tk.TaskPath; name=$tk.TaskName }; Write-Line "TASK disabled $($tk.TaskName)" 'OK' }
        catch { Write-Line "TASK could not disable $($tk.TaskName)" 'WARN' }
    }
}
if ($DebloatChrome) {
    Write-Line "Stripped Chrome policies (-DebloatChrome)..." 'STEP'
    $cp = 'HKLM:\SOFTWARE\Policies\Google\Chrome'
    Set-Reg -Path $cp -Name 'BackgroundModeEnabled'   -Value 0
    Set-Reg -Path $cp -Name 'MetricsReportingEnabled' -Value 0     # usage and crash reporting
}
if ($NoNetDiscovery) {
    Write-Line "Network discovery / UPnP services off (-NoNetDiscovery)" 'STEP'
    foreach ($s in 'FDResPub','fdPHost','SSDPSRV','upnphost') { Disable-Svc $s }
}
if ($PinWindowsVersion) {
    Write-Line "Stay on this Windows version (-PinWindowsVersion)" 'STEP'
    $ver = ''; try { $ver = "$((Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' -Name DisplayVersion -ErrorAction Stop).DisplayVersion)" } catch {}
    if ($ver -notmatch '^\d\dH\d$') { Write-Line "Could not read the current version ('$ver'); nothing pinned." 'WARN' }
    else {
        $wu = "$pol\Windows\WindowsUpdate"
        Set-Reg -Path $wu -Name 'TargetReleaseVersion'     -Value 1
        Set-Reg -Path $wu -Name 'ProductVersion'           -Value 'Windows 11' -Type String
        Set-Reg -Path $wu -Name 'TargetReleaseVersionInfo' -Value $ver -Type String
        Write-Line "Pinned to Windows 11 $ver. Switch it off when you want the next feature update." 'INFO'
    }
}
if ($NoStoreAutoUpdates) {
    Write-Line "Microsoft Store apps update only when you ask (-NoStoreAutoUpdates)" 'STEP'
    Set-Reg -Path "$pol\WindowsStore" -Name 'AutoDownload' -Value 2
}

# Graphics, Start, Explorer, power and network
if ($HagsOn) {
    Write-Line "Hardware-accelerated GPU scheduling on (-HagsOn)" 'STEP'
    Set-Reg -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers' -Name 'HwSchMode' -Value 2
}
if ($WindowedVRR) {
    Write-Line "Variable refresh rate for games without native support (-WindowedVRR)" 'STEP'
    $dxKey = 'HKCU:\Software\Microsoft\DirectX\UserGpuPreferences'
    $dxCur = ''
    try { $dxCur = "$((Get-ItemProperty -Path $dxKey -Name 'DirectXUserGlobalSettings' -ErrorAction Stop).DirectXUserGlobalSettings)" } catch {}
    $dxParts = @($dxCur -split ';' | Where-Object { $_ -and $_ -notmatch '^VRROptimizeEnable=' })
    $dxParts += 'VRROptimizeEnable=1'
    Set-Reg -Path $dxKey -Name 'DirectXUserGlobalSettings' -Value (($dxParts -join ';') + ';') -Type String
}
if ($NoMPO) {
    Write-Line "Multiplane overlay (MPO) off (-NoMPO)" 'STEP'
    Set-Reg -Path 'HKLM:\SOFTWARE\Microsoft\Windows\Dwm' -Name 'OverlayTestMode' -Value 5
}
if ($StartNoRecommended) {
    Write-Line "Start menu: no recommendations or account nags (-StartNoRecommended)" 'STEP'
    Set-Reg -Path $adv -Name 'Start_IrisRecommendations' -Value 0
    Set-Reg -Path $adv -Name 'Start_AccountNotifications' -Value 0
}
if ($HideHomeGallery) {
    Write-Line "File Explorer: Home and Gallery hidden (-HideHomeGallery)" 'STEP'
    foreach ($clsid in '{f874310e-b6b7-47dc-bc84-b9e6b38f5903}','{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}') {
        $k = "HKCU:\Software\Classes\CLSID\$clsid"
        if (-not $DryRun -and -not (Test-Path $k)) { Save-Undo @{ kind='regkey'; path=$k } }
        Set-Reg -Path $k -Name 'System.IsPinnedToNameSpaceTree' -Value 0
    }
}
if ($ShowSeconds) {
    Write-Line "Seconds shown in the taskbar clock (-ShowSeconds)" 'STEP'
    Set-Reg -Path $adv -Name 'ShowSecondsInSystemClock' -Value 1
}
if ($CompactExplorer) {
    Write-Line "File Explorer compact view (-CompactExplorer)" 'STEP'
    Set-Reg -Path $adv -Name 'UseCompactMode' -Value 1
}
if ($NoWakeTimers) {
    Write-Line "Wake timers off (-NoWakeTimers)" 'STEP'
    if ($DryRun) { foreach ($m in 'AC','DC') { Add-Touch "pwr|238c9fa8-0aad-41ed-83f4-97be242c8f20|bd3b718a-0680-4d9d-8ab2-e1d2b4ac806d|$m" }; Write-Line "POWER would turn off wake timers on the active plan" 'DRY' }
    else {
        [void](Set-PowerValue '238c9fa8-0aad-41ed-83f4-97be242c8f20' 'bd3b718a-0680-4d9d-8ab2-e1d2b4ac806d' 0 'AC')
        [void](Set-PowerValue '238c9fa8-0aad-41ed-83f4-97be242c8f20' 'bd3b718a-0680-4d9d-8ab2-e1d2b4ac806d' 0 'DC')
        & powercfg.exe /setactive SCHEME_CURRENT
        Write-Line "POWER wake timers off" 'OK'
    }
}
if ($NoAutoEncrypt) {
    # 24H2+ turns on BitLocker device encryption by itself on clean installs signed in with a Microsoft account. This
    # only stops that happening; it never decrypts anything.
    Write-Line "No automatic BitLocker device encryption (-NoAutoEncrypt)" 'STEP'
    Set-Reg -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\BitLocker' -Name 'PreventDeviceEncryption' -Value 1
}
if ($AllDevicePower) {
    Write-Line "No device may power itself down (-AllDevicePower)" 'STEP'
    Add-Touch 'dev|all'
    $isLap2 = Test-IsLaptop
    if ($isLap2) { Write-Line "Battery detected: skipped, this is what gives a laptop its idle battery life." 'WARN' }
    else {
        try {
            $devs = @(Get-CimInstance -Namespace root\wmi -ClassName MSPower_DeviceEnable -ErrorAction Stop | Where-Object { $_.InstanceName -and $_.Enable })
            foreach ($dv in $devs) {
                if ($DryRun) { Write-Line "DEV  would stop Windows powering off $($dv.InstanceName)" 'DRY'; continue }
                try {
                    $dv | Set-CimInstance -Property @{ Enable = $false } -ErrorAction Stop
                    Save-Undo @{ kind='devpower'; instance=$dv.InstanceName; oldValue=$true }
                    Write-Line "DEV  power-off disabled: $($dv.InstanceName)" 'OK'
                } catch { Write-Line "DEV  could not change $($dv.InstanceName)" 'INFO' }
            }
            if ($devs.Count -eq 0) { Write-Line "DEV  no device is allowed to power off; nothing to do" 'OK' }
        } catch { Write-Line "DEV  could not read device power settings" 'WARN' }
    }
}
if ($UsbLpm) {
    Write-Line "USB 3 link power management off (-UsbLpm)" 'STEP'
    if ($DryRun) { Add-Touch 'pwr|2a737441-1930-4402-8d77-b2bebba308a3|d4e98f31-5ffe-4ce1-be31-1b38b384c009|AC'; Write-Line "POWER would turn off USB 3 link power management on the active plan" 'DRY' }
    else {
        [void](Set-PowerValue '2a737441-1930-4402-8d77-b2bebba308a3' 'd4e98f31-5ffe-4ce1-be31-1b38b384c009' 0 'AC' 'USB 3 link power management off')
        & powercfg.exe /setactive SCHEME_CURRENT
    }
}
if ($WifiMaxPerf) {
    Write-Line "Wi-Fi adapter power saving off (-WifiMaxPerf)" 'STEP'
    if ($DryRun) { Add-Touch 'pwr|19cbb8fa-5279-450e-9fac-8a3d5fedd0c1|12bbebe6-58d6-4636-95bb-3217ef867c1a|AC'; Write-Line "POWER would set the Wi-Fi adapter to Maximum Performance on the active plan (plugged in)" 'DRY' }
    else {
        [void](Set-PowerValue '19cbb8fa-5279-450e-9fac-8a3d5fedd0c1' '12bbebe6-58d6-4636-95bb-3217ef867c1a' 0 'AC' 'Wi-Fi adapter power saving off (Maximum Performance)')
        & powercfg.exe /setactive SCHEME_CURRENT
    }
}
if ($NoDiskSleep) {
    Write-Line "Drives never power down (-NoDiskSleep)" 'STEP'
    if ($DryRun) { Add-Touch 'pwr|0012ee47-9041-4b5d-9b77-535fba8b1442|6738e2c4-e8a5-4a42-b16a-e040e769756e|AC'; Write-Line "POWER would set 'turn off hard disk after' to Never on the active plan" 'DRY' }
    else {
        [void](Set-PowerValue '0012ee47-9041-4b5d-9b77-535fba8b1442' '6738e2c4-e8a5-4a42-b16a-e040e769756e' 0 'AC' 'hard disks never power down')
        & powercfg.exe /setactive SCHEME_CURRENT
    }
}
if ($CloudflareDNS -and -not $DnsProvider) { $DnsProvider = 'cloudflare' }
if ($DnsProvider) {
    $dnsMap = @{
        cloudflare = @('1.1.1.1','1.0.0.1')
        google     = @('8.8.8.8','8.8.4.4')
        quad9      = @('9.9.9.9','149.112.112.112')
        adguard    = @('94.140.14.14','94.140.15.15')
    }
    if (-not $dnsMap.ContainsKey($DnsProvider)) { Write-Line "Unknown DNS provider '$DnsProvider'; skipped." 'WARN' }
    else {
        $servers = $dnsMap[$DnsProvider]
        Write-Line "DNS set to $DnsProvider ($($servers -join ', '))" 'STEP'
        try {
            foreach ($a in @(Get-NetAdapter -Physical -ErrorAction Stop | Where-Object { $_.Status -eq 'Up' })) {
                $ifKey = "HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\$($a.InterfaceGuid)"
                $oldStatic = ''
                try { $oldStatic = "$((Get-ItemProperty -Path $ifKey -Name NameServer -ErrorAction Stop).NameServer)" } catch {}
                if ($DryRun) { Write-Line "DNS  would set $($a.Name) to $($servers -join ', ') (was: $(if ($oldStatic) { $oldStatic } else { 'automatic' }))" 'DRY'; continue }
                try {
                    Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ServerAddresses $servers -ErrorAction Stop
                    Save-Undo @{ kind='dns'; adapter=$a.Name; ifIndex=$a.ifIndex; oldStatic=$oldStatic }
                    Write-Line "DNS  $($a.Name): $($servers -join ', ')" 'OK'
                } catch { Write-Line "DNS  could not change $($a.Name)" 'WARN' }
            }
        } catch { Write-Line "DNS  could not read adapters" 'WARN' }
    }
}

# MSI mode for the GPU
if ($MsiMode) {
    Write-Line "MSI mode for the GPU (-MsiMode)" 'STEP'
    $gpus = @()
    try { $gpus = @(Get-CimOnce Win32_VideoController -Stop | Where-Object { $_.PNPDeviceID -like 'PCI\*' }) } catch {}
    if ($gpus.Count -eq 0) { Write-Line "No PCI GPU found; MSI mode skipped." 'WARN' }
    foreach ($g in $gpus) {
        $im = "HKLM:\SYSTEM\CurrentControlSet\Enum\$($g.PNPDeviceID)\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties"
        $cur = $null
        try { $cur = (Get-ItemProperty -Path $im -Name MSISupported -ErrorAction Stop).MSISupported } catch {}
        if ($cur -eq 1) { Write-Line "MSI already on for $($g.Name)" 'OK'; continue }
        if ($DryRun) { Write-Line "MSI  would set MSISupported=1 for $($g.Name)" 'DRY'; continue }
        Set-Reg -Path $im -Name 'MSISupported' -Value 1
        Write-Line "MSI on for $($g.Name) (reboot; black screen on boot -> Safe Mode, then Undo)" 'OK'
    }
}
if ($MsiNic) {
    Write-Line "MSI mode for the network adapter (-MsiNic)" 'STEP'
    $nicDev = @()
    try { $nicDev = @(Get-CimInstance Win32_NetworkAdapter -ErrorAction Stop | Where-Object { $_.PNPDeviceID -like 'PCI\*' -and $_.PhysicalAdapter }) } catch {}
    if ($nicDev.Count -eq 0) { Write-Line "No PCI network adapter found; MSI-NIC skipped." 'INFO' }
    foreach ($n in $nicDev) {
        $im = "HKLM:\SYSTEM\CurrentControlSet\Enum\$($n.PNPDeviceID)\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties"
        $cur = $null
        try { $cur = (Get-ItemProperty -Path $im -Name MSISupported -ErrorAction Stop).MSISupported } catch {}
        if ($cur -eq 1) { Write-Line "MSI already on for $($n.Name)" 'OK'; continue }
        if ($DryRun) { Write-Line "MSI  would set MSISupported=1 for $($n.Name)" 'DRY'; continue }
        Set-Reg -Path $im -Name 'MSISupported' -Value 1
        Write-Line "MSI on for $($n.Name) (restart to apply)" 'OK'
    }
}

# GPU vendor tweaks
if ($NvLean) {
    Write-Line "NVIDIA app background services off (-NvLean)" 'STEP'
    $nvFound = 0
    foreach ($s in 'NvContainerLocalSystem', 'NvContainerNetworkService', 'FvSvc') { if (Test-Path "HKLM:\SYSTEM\CurrentControlSet\Services\$s") { $nvFound++; Disable-Svc $s } }
    if ($nvFound -eq 0) { Write-Line "None of the NVIDIA app's services is installed: this is already a driver-only setup" 'OK' }
}
if ($NvTelemetry) {
    Write-Line "NVIDIA telemetry tasks off (-NvTelemetry)" 'STEP'
    $nvt = @()
    try { $nvt = @(Get-ScheduledTask -ErrorAction Stop | Where-Object { $_.TaskName -like 'NvTm*' }) } catch {}
    if (-not $nvt -or $nvt.Count -eq 0) { Write-Line "No NVIDIA telemetry tasks found (driver may not install them)." 'INFO' }
    foreach ($tk in $nvt) {
        if ($DryRun) { Write-Line "TASK would disable $($tk.TaskName)" 'DRY'; continue }
        try { Disable-ScheduledTask -TaskPath $tk.TaskPath -TaskName $tk.TaskName -ErrorAction Stop | Out-Null; Save-Undo @{ kind='task'; path=$tk.TaskPath; name=$tk.TaskName }; Write-Line "TASK disabled $($tk.TaskName)" 'OK' } catch { Write-Line "TASK could not disable $($tk.TaskName)" 'WARN' }
    }
}
if ($AmdUlps) {
    Write-Line "AMD ULPS off (-AmdUlps); idle GPU power rises a little" 'STEP'
    $clsBase = 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}'
    $anyUlps = $false
    for ($i = 0; $i -le 15; $i++) {
        $k = "{0}\{1:D4}" -f $clsBase, $i
        if (-not (Test-Path $k)) { continue }
        $cur = Read-DetValLive $k 'EnableUlps'
        if ($null -eq $cur) { continue }
        $anyUlps = $true
        if ("$cur" -eq '0') { Write-Line "ULPS already off on $k" 'OK'; continue }
        Set-Reg -Path $k -Name 'EnableUlps' -Value 0
    }
    if (-not $anyUlps) { Write-Line "No AMD ULPS key found (not an AMD GPU?)." 'INFO' }
}

if ($NvPstate) {
    Write-Line "NVIDIA: lock the GPU at full clocks (-NvPstate); idle power and heat go up" 'STEP'
    $isLap = Test-IsLaptop
    $nvk = Get-NvidiaClassKeys
    if ($isLap) { Write-Line "Battery detected: skipped, this would drain a laptop and cook it idle." 'WARN' }
    elseif ($nvk.Count -eq 0) { Write-Line "No NVIDIA display adapter key found (not an NVIDIA GPU?)." 'INFO' }
    else { foreach ($k in $nvk) { Set-Reg -Path $k -Name 'DisableDynamicPstate' -Value 1 } }
}
if ($NoNagle) {
    Write-Line "Nagle's algorithm off for TCP (-NoNagle)" 'STEP'
    $tik = Get-TcpInterfaceKeys
    if ($tik.Count -eq 0) { Write-Line "No connected adapter found." 'INFO' }
    foreach ($k in $tik) {
        if (-not (Test-Path $k)) { continue }
        Set-Reg -Path $k -Name 'TcpAckFrequency' -Value 1
        Set-Reg -Path $k -Name 'TCPNoDelay'      -Value 1
    }
}

# Ryzen game steering (dual-CCD parts only)
if ($X3dSteering) {
    Write-Line "Ryzen game steering (-X3dSteering)..." 'STEP'
    if (-not $cpu.DualCcd) {
        Write-Line "X3D  this CPU ($($cpu.Class)) has nothing to steer: one CCD, or no AMD core parking. Nothing changed." 'INFO'
    } else {
        $bal = '381b4222-f694-41f0-9685-ff5bb260df2e'
        $curPlan = Get-ActivePowerScheme
        $curName = ''; try { $curName = (& powercfg.exe /getactivescheme 2>$null) -join ' ' } catch {}
        if ($curName -match 'Balanced' -or $curPlan -eq $bal) { Write-Line "X3D  power plan is Balanced - good" 'OK' }
        elseif ($DryRun) { Write-Line "X3D  would switch the power plan back to Balanced" 'DRY' }
        else {
            & powercfg.exe /setactive $bal
            if ($LASTEXITCODE -eq 0) { Save-Undo @{ kind='power'; scheme=$curPlan }; Write-Line "X3D  power plan set to Balanced (was $curPlan): High / Ultimate stop the non-game CCD parking" 'OK' }
            else { Write-Line "X3D  could not activate Balanced. Pick it in Control Panel > Power Options." 'WARN' }
        }
        Set-Reg -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'AutoGameModeEnabled' -Value 1
        Set-Reg -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'AllowAutoGameMode'   -Value 1
        if ("$(Read-DetValLive 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\GameDVR' 'AllowGameDVR')" -eq '0') {
            Remove-RegValue 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\GameDVR' 'AllowGameDVR'
        }
        $gb = $null; try { $gb = Get-AppxPackage -Name 'Microsoft.XboxGamingOverlay' -ErrorAction Stop } catch {}
        if ($gb) { Write-Line "X3D  Xbox Game Bar is installed - good (keep it updated in the Store)" 'OK' }
        else { Write-Line "X3D  Xbox Game Bar is MISSING. Install it from the Microsoft Store, or games will not be steered." 'WARN' }
        $svcBase = 'HKLM:\SYSTEM\CurrentControlSet\Services'
        if ((Test-Path "$svcBase\amd3dvcache") -or (Test-Path "$svcBase\amd3dvcacheSvc")) { Write-Line "X3D  AMD 3D V-Cache Performance Optimizer driver found - good" 'OK' }
        elseif ($cpu.X3D) { Write-Line "X3D  AMD's 3D V-Cache Performance Optimizer driver was not found. Install the chipset driver from amd.com, then reboot." 'WARN' }
        else { Write-Line "X3D  make sure the current AMD chipset driver from amd.com is installed; it carries the core-parking profile." 'INFO' }
        Write-Line "X3D  check it worked: start a game, open Task Manager > Performance > CPU > logical processors. Half the cores should sit parked." 'INFO'
    }
}

# Single registry tweaks
if ($RegTweaks) {
    $ids = @($RegTweaks -split '[,;\s]+' | Where-Object { $_ })
    Write-Line ("Registry tweaks: " + ($ids -join ', ')) 'STEP'
    foreach ($id in $ids) {
        if (-not $script:RegTable.Contains($id)) { Write-Line "unknown registry tweak '$id' (skipped)" 'WARN'; continue }
        if ($id -eq 'gamedvr' -and $cpu.DualCcd) { Write-Line "dual-CCD Ryzen: capture is turned off for you, but the machine-wide Game DVR policy is left alone so Game Bar keeps recognising games." 'INFO' }
        foreach ($e in (Get-RegEntries $id)) {
            if ($e[3] -eq 'DX') { Set-DxSetting $e[1] $e[2] }
            else { Set-Reg -Path $e[0] -Name $e[1] -Value $e[2] -Type $e[3] }
        }
    }
}

# Advanced: security and anti-cheat trade-offs
if ($NoMitigations) {
    Write-Line "CPU security mitigations OFF (-NoMitigations) - reduces security; needs restart" 'WARN'
    $mm = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management'
    Set-Reg -Path $mm -Name 'FeatureSettingsOverride' -Value 1
    Set-Reg -Path $mm -Name 'FeatureSettingsOverrideMask' -Value 3
}
if ($NoWindowsUpdate) {
    Write-Line "Windows Update OFF (-NoWindowsUpdate): no security patches arrive, and Microsoft Store / Xbox app installs stop working too" 'WARN'
    $wuPol = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate'
    Set-Reg -Path "$wuPol\AU" -Name 'NoAutoUpdate' -Value 1
    Set-Reg -Path "$wuPol\AU" -Name 'UseWUServer' -Value 1
    Set-Reg -Path $wuPol -Name 'WUServer' -Value 'http://127.0.0.1:9' -Type String
    Set-Reg -Path $wuPol -Name 'WUStatusServer' -Value 'http://127.0.0.1:9' -Type String
    Set-Reg -Path $wuPol -Name 'DoNotConnectToWindowsUpdateInternetLocations' -Value 1
    foreach ($s in 'UsoSvc', 'wuauserv', 'DoSvc') { Disable-SvcExplicit $s }
}
if ($NoHVCI) {
    Write-Line "Memory Integrity / HVCI OFF (-NoHVCI) - reduces security; needs restart" 'WARN'
    Set-Reg -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity' -Name 'Enabled' -Value 0
}
if ($NoTeredo) {
    Write-Line "IPv6 transition tunnels (Teredo/6to4/ISATAP) OFF (-NoTeredo)" 'WARN'
    Set-Reg -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters' -Name 'DisabledComponents' -Value 1
}

# Disk and power
if ($NoHibernate) {
    Write-Line "Hibernate + Fast Startup off (-NoHibernate)" 'STEP'
    if ($DryRun) { Write-Line "would run: powercfg /hibernate off" 'DRY' }
    else { & powercfg.exe /hibernate off; Write-Line "hiberfil.sys removed" 'OK' }
}
function Get-DismReason([int]$Code) {
    switch ('{0:X8}' -f $Code) {
        '800F0806' { return 'Windows has changes waiting for a restart' }
        '800F0975' { return 'Windows Update is using it right now' }
        '800F082F' { return 'Windows is busy installing something' }
        default    { return "DISM code 0x$_" }
    }
}
if ($ReclaimDisk) {
    Write-Line "Reclaiming disk (-ReclaimDisk). This takes a few minutes..." 'STEP'
    if ($DryRun) {
        Write-Line "would disable reserved storage, run component cleanup /ResetBase, purge temp + DO cache" 'DRY'
    } else {
        $why = @()
        & dism.exe /Online /Set-ReservedStorageState /State:Disabled | Out-Null; $rc1 = $LASTEXITCODE
        if ($rc1 -notin 0, 3010) { $why += "Reserved Storage stayed on ($(Get-DismReason $rc1))" }
        & dism.exe /Online /Cleanup-Image /StartComponentCleanup /ResetBase | Out-Null; $rc2 = $LASTEXITCODE
        if ($rc2 -notin 0, 3010) { $why += "old update files were not cleaned ($(Get-DismReason $rc2))" }
        try { Delete-DeliveryOptimizationCache -Force -ErrorAction SilentlyContinue } catch {}
        foreach ($tmp in "$env:TEMP","$env:SystemRoot\Temp") {
            Get-ChildItem -Path $tmp -Force -ErrorAction SilentlyContinue |
                Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
        }
        if ($why.Count -eq 0) { Write-Line "Disk reclaim done." 'OK' }
        else { Write-Line "Disk reclaim only got part of the way: $($why -join '; '). Restart, then apply this one again: it stays ticked." 'WARN'; Write-Output '@@REDO@@ReclaimDisk' }
    }
}

# Defender antivirus off
if ($RemoveDefender) {
    Write-Line "=============================================================" 'WARN'
    $script:TouchFor = 'RemoveDefender'
    Write-Line " DEFENDER ANTIVIRUS DISABLE REQUESTED" 'WARN'
    Write-Line " On 24H2/25H2, Tamper Protection blocks this on a running system." 'WARN'
    Write-Line " These policy keys only stick if you FIRST turn Tamper Protection" 'WARN'
    Write-Line " OFF by hand: Windows Security > Virus and threat protection >" 'WARN'
    Write-Line " Manage settings > Tamper Protection = Off." 'WARN'
    Write-Line " The reliable route is the ISO builder (-RemoveDefender, offline)." 'WARN'
    Write-Line "=============================================================" 'WARN'
    if (-not $IAcceptDefenderRisk) {
        Write-Line "Re-run with -IAcceptDefenderRisk to proceed. Skipping Defender." 'ERR'
    } else {
        $dp = "$pol\Windows Defender"
        Set-Reg -Path $dp -Name 'DisableAntiSpyware' -Value 1
        Set-Reg -Path "$dp\Real-Time Protection" -Name 'DisableRealtimeMonitoring' -Value 1
        Set-Reg -Path "$dp\Real-Time Protection" -Name 'DisableBehaviorMonitoring' -Value 1
        Write-Line "Defender policy keys set. Reboot. If Tamper Protection was on, they will not apply." 'WARN'
    }
}

# Brave
if ($InstallBrave) {
    Write-Line "Installing Brave (official)..." 'STEP'
    if ($DryRun) {
        Write-Line "Would install Brave via winget Brave.Brave (fallback: official standalone exe)" 'DRY'
    } else {
        $done = $false
        if (Get-Command winget -ErrorAction SilentlyContinue) {
            winget install --id Brave.Brave -e --silent --accept-source-agreements --accept-package-agreements
            if ($LASTEXITCODE -eq 0) { $done = $true; Write-Line "Brave installed via winget." 'OK' }
        }
        if (-not $done) {
            $url = 'https://brave-browser-downloads.s3.brave.com/latest/brave_installer-x64.exe'
            $tmp = Join-Path $LogDir 'brave_installer-x64.exe'
            Write-Line "winget unavailable; downloading official installer: $url" 'INFO'
            try {
                Invoke-WebRequest -Uri $url -OutFile $tmp -UseBasicParsing
                $sig = Get-AuthenticodeSignature -FilePath $tmp
                if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'Brave Software') {
                    throw "installer signature check failed ($($sig.Status))"
                }
                Start-Process $tmp '--install --silent --system-level' -Wait
                try { [IO.File]::Delete($tmp) } catch {}
                Write-Line "Brave installed via official standalone setup." 'OK'
            } catch { Write-Line "Brave install failed: $($_.Exception.Message)" 'ERR' }
        }
    }
}

# Brave policies
if ($DebloatBrave) {
    Write-Line "Stripped Brave policies (-DebloatBrave)..." 'STEP'
    $bp = 'HKLM:\SOFTWARE\Policies\BraveSoftware\Brave'
    foreach ($kv in @(
        @('BraveRewardsDisabled',1), @('BraveWalletDisabled',1), @('BraveVPNDisabled',1),
        @('BraveAIChatEnabled',0),   @('TorDisabled',1),         @('BraveNewsDisabled',1),
        @('BraveTalkDisabled',1),    @('BravePlaylistEnabled',0),
        @('BraveP3AEnabled',0),      @('BraveStatsPingEnabled',0), @('BraveWebDiscoveryEnabled',0),
        @('MetricsReportingEnabled',0),
        @('BackgroundModeEnabled',0),        # nothing left running after the last window closes
        @('HighEfficiencyModeEnabled',1),    # Memory Saver on
        @('MemorySaverModeSavings',1)        # 1 = balanced (2 = maximum reloads tabs too eagerly)
    )) { Set-Reg -Path $bp -Name $kv[0] -Value $kv[1] }
    Set-Reg -Path $bp -Name 'DnsOverHttpsMode' -Value 'automatic' -Type String
}

# Other browsers
$browserIds = [ordered]@{ Firefox = 'Mozilla.Firefox'; Chrome = 'Google.Chrome'; OperaGX = 'Opera.OperaGX'; Vivaldi = 'Vivaldi.Vivaldi' }
foreach ($b in $browserIds.Keys) {
    if (-not (Get-Variable -Name "Install$b" -ValueOnly)) { continue }
    $id = $browserIds[$b]
    Write-Line "Installing $b (winget $id)" 'STEP'
    if (Test-Browser $b) { Write-Line "$b is already installed" 'OK'; continue }
    if ($DryRun) { Write-Line "would run: winget install --id $id -e --silent" 'DRY'; continue }
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) { Write-Line "winget isn't available, so $b was skipped. Install App Installer from the Microsoft Store, or get $b from its official site." 'WARN'; continue }
    winget install --id $id -e --silent --accept-source-agreements --accept-package-agreements
    if ($LASTEXITCODE -eq 0) { Write-Line "$b installed" 'OK' } else { Write-Line "$b install failed (winget exit $LASTEXITCODE)" 'WARN' }
}

# Edge browser only: WebView2 stays, because the Xbox app and others are built on it
if ($RemoveEdge) {
    Write-Line "Removing Microsoft Edge (browser only; WebView2 stays)" 'STEP'
    $others = @('Brave','Firefox','Chrome','OperaGX','Vivaldi' | Where-Object { (Test-Browser $_) -or [bool](Get-Variable -Name "Install$_" -ValueOnly) })
    $edgeExe = Get-EdgeExe
    if (-not (Test-Path $edgeExe)) { Write-Line "Edge isn't installed" 'OK' }
    elseif ($others.Count -eq 0) { Write-Line "No other browser found or being installed, so Edge was kept. Tick a browser to install and run again." 'WARN' }
    else {
        $setup = @(Get-ChildItem -Path "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\*\Installer\setup.exe" -ErrorAction SilentlyContinue | Sort-Object FullName -Descending | Select-Object -First 1)
        if ($setup.Count -eq 0) { Write-Line "Edge's uninstaller wasn't found; Edge kept." 'WARN' }
        elseif ($DryRun) {
            Write-Line "would allow Edge's own uninstaller and run: $($setup[0].FullName) --uninstall --system-level --force-uninstall" 'DRY'
            Write-Line "would block Edge Update reinstalling the browser (WebView2 updates keep working)" 'DRY'
        } else {
            # Edge's own uninstaller refuses outside the EEA unless these are present
            Set-Reg -Path 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdateDev' -Name 'AllowUninstall' -Value 1
            $stub = "$env:SystemRoot\SystemApps\Microsoft.MicrosoftEdge_8wekyb3d8bbwe\MicrosoftEdge.exe"
            $madeStub = $false
            if (-not (Test-Path $stub)) { try { New-Item -Path $stub -ItemType File -Force -ErrorAction Stop | Out-Null; $madeStub = $true } catch {} }
            Get-Process -Name msedge -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
            $p = Start-Process -FilePath $setup[0].FullName -ArgumentList '--uninstall --system-level --force-uninstall' -Wait -PassThru
            if ($madeStub) { Remove-Item -Path $stub -Force -ErrorAction SilentlyContinue }
            if (Test-Path $edgeExe) { Write-Line "Edge's uninstaller refused (exit $($p.ExitCode)); Edge is still installed." 'WARN' }
            else {
                Set-Reg -Path 'HKLM:\SOFTWARE\Policies\Microsoft\EdgeUpdate' -Name 'Install{56EB18F8-B008-4CBD-B6D2-8C97FE7E9062}' -Value 0
                Write-Line "Edge removed. To get it back: undo, then install from microsoft.com/edge." 'OK'
            }
            if (-not (Test-Path "${env:ProgramFiles(x86)}\Microsoft\EdgeWebView\Application")) {
                Write-Line "WebView2 runtime not found. Apps like the Xbox app need it: install 'Microsoft Edge WebView2 Runtime' from Microsoft." 'WARN'
            }
        }
    }
}

# Files whose app went, in this run or before it
if ($RemoveParts -or $SwapApps -or $RemoveEdge -or -not $KeepApps -or $SwitchOff -match 'Part_|Swap_') { $script:AppxAll = $null }
$appsMoved = $RemoveParts -or $SwapApps -or $RemoveEdge -or -not $KeepApps -or $NoGameBar -or $SwitchOff -match 'Part_|Swap_'
if (-not $TouchList -and (-not $Quick -or $appsMoved)) { Set-Openers }

# Wired network adapter: last, because the adapter restarts
if ($NicTweaks) {
    Write-Line "Wired NIC: power saving + interrupt batching off (-NicTweaks)..." 'STEP'
    Add-Touch 'nic'
    $nicKeys = '*EEE','EEELinkAdvertisement','AdvancedEEE','EnableGreenEthernet','PowerSavingMode','ULPMode','*InterruptModeration','DMACoalescing','AutoDisableGigabit','ReduceSpeedOnPowerDown','SipsEnabled'
    try {
        $nics = @(if (-not $TouchList) { Get-NetAdapter -Physical -ErrorAction Stop |
                  Where-Object { $_.Status -eq 'Up' -and "$($_.PhysicalMediaType)" -match '802\.3' } })
        if ($nics.Count -eq 0) { Write-Line "NIC  no wired adapter is up; nothing to do." 'INFO' }
        foreach ($nic in $nics) {
            $touched = $false
            foreach ($p in @(Get-NetAdapterAdvancedProperty -Name $nic.Name -ErrorAction SilentlyContinue)) {
                if ($nicKeys -notcontains $p.RegistryKeyword) { continue }
                $old = "$($p.RegistryValue)"
                if ($old -eq '0') { continue }
                if ($DryRun) { Write-Line "NIC  $($nic.Name) :: $($p.RegistryKeyword) $old -> 0" 'DRY'; continue }
                try {
                    Set-NetAdapterAdvancedProperty -Name $nic.Name -RegistryKeyword $p.RegistryKeyword -RegistryValue 0 -NoRestart -ErrorAction Stop
                    Save-Undo @{ kind='nic'; adapter=$nic.Name; keyword=$p.RegistryKeyword; oldValue=$old }
                    Write-Line "NIC  $($nic.Name) :: $($p.RegistryKeyword) $old -> 0" 'OK'
                    $touched = $true
                } catch { Write-Line "NIC  could not set $($p.RegistryKeyword) on $($nic.Name)" 'WARN' }
            }
            if ($touched) {
                Write-Line "NIC  restarting $($nic.Name) (a few seconds offline)" 'INFO'
                Restart-NetAdapter -Name $nic.Name -ErrorAction SilentlyContinue
            }
        }
    } catch { Write-Line "NIC  could not read adapters ($($_.Exception.Message))" 'WARN' }
}

# Finish
if ($TouchList) { foreach ($t in @($script:Touched | Select-Object -Unique)) { Write-Output "@@TOUCH@@$t" }; exit 0 }
if ($script:Already -gt 0) { Write-Line "$($script:Already) setting$(if ($script:Already -ne 1) { 's were' } else { ' was' }) already right and left alone" 'INFO' }
Write-UndoJournal

if ($Benchmark -and -not $DryRun) {
    $after = Get-Snapshot
    Show-Snapshot $before 'BEFORE'
    Show-Snapshot $after  'AFTER'
    $fc = Get-RestartForecast $before $after
    if ($fc.Ok) {
        Write-Line ("FORECAST processes: {0,-4} running services: {1,-4} after a restart ({2} switched-off service(s) still run until then; {3} more were started by Windows for this run and stop by themselves)" -f `
            [math]::Max(0, $after.Processes - $fc.GoneProcesses), [math]::Max(0, $after.Services - $fc.GoneServices - $fc.Helpers), $fc.GoneServices, $fc.Helpers) 'OK'
    } else { Write-Line "The counts above are immediate; a restart gives the settled figure." 'INFO' }
    Write-Line ("DELTA    processes: {0}   running services: {1}   RAM: {2} MB" -f `
        ($after.Processes - $before.Processes), ($after.Services - $before.Services), ($after.RamUsedMB - $before.RamUsedMB)) 'OK'
}

# Did it stick? Read every tweak from this run back from Windows instead of trusting that the write worked.
if (-not $DryRun) {
    try {
        $asked = New-Object System.Collections.Generic.List[string]
        foreach ($k in 'KeepTelemetry','KeepAI','KeepApps','KeepOneDrive','KeepEdge','KeepServices','KeepFeatures') { if (-not (Get-Variable -Name $k -ValueOnly -ErrorAction SilentlyContinue)) { $asked.Add($k) } }
        if ($GamingTweaks) {
            if (-not $KeepPowerPlan -and -not $cpu.DualCcd -and -not (Test-IsLaptop)) { $asked.Add('KeepPowerPlan') }
            if (-not $KeepMouseAccel) { $asked.Add('KeepMouseAccel') }
        }
        foreach ($k in @($PSBoundParameters.Keys)) {
            $pv = $PSBoundParameters[$k]
            if ($pv -is [System.Management.Automation.SwitchParameter] -and $pv.IsPresent -and $k -notlike 'Keep*') { $asked.Add($k) }
        }
        if ($RemoveParts) { foreach ($rp in @($RemoveParts -split '[,;\s]+' | Where-Object { $_ -and $_ -ne 'rdc' })) { if ($script:PartTable.Contains($rp) -and -not (Get-PartHold $rp)) { $asked.Add("Part_$rp") } } }
        if ($SwapApps) { foreach ($sw in @($SwapApps -split '[,;\s]+' | Where-Object { $_ })) { $asked.Add("Swap_$sw") } }
        if ($RegTweaks) { foreach ($rid in @($RegTweaks -split '[,;\s]+' | Where-Object { $_ })) { $asked.Add("Reg_$rid") } }
        switch ("$DnsProvider".ToLowerInvariant()) { 'cloudflare' { $asked.Add('DnsCloudflare') } 'google' { $asked.Add('DnsGoogle') } 'quad9' { $asked.Add('DnsQuad9') } 'adguard' { $asked.Add('DnsAdguard') } }
        if ($cpu.DualCcd) { [void]$asked.Remove('NoGameBar') }
        $state = Get-DetectState -Want @($asked.ToArray() + $offIds)
        foreach ($k in $state.Keys) { $v = $state[$k]; Write-Output "@@DETECT@@$k=$(if ("$v" -eq '?') { '?' } elseif ($v) { '1' } else { '0' })" }
        if ($offIds.Count -gt 0) {
            $stuck = @($offIds | Where-Object { $state.Contains($_) -and "$($state[$_])" -eq 'True' })
            Write-Line ("VERIFY  {0} of {1} read back as switched off." -f ($offIds.Count - $stuck.Count), $offIds.Count) $(if ($stuck.Count -eq 0) { 'OK' } else { 'STEP' })
            if ($stuck.Count -gt 0) { Write-Line ("VERIFY  still on: " + ($stuck -join ', ')) 'WARN' }
        }
        $okN = @(); $noN = @(); $unkN = @()
        foreach ($k in @($asked | Select-Object -Unique)) {
            if (-not $state.Contains($k)) { continue }
            $v = $state[$k]
            if ("$v" -eq '?') { $unkN += $k } elseif ($v) { $okN += $k } else { $noN += $k }
        }
        if (($okN.Count + $noN.Count + $unkN.Count) -gt 0) {
            Write-Line ("VERIFY  {0} of {1} tweaks from this run read back as in place." -f $okN.Count, ($okN.Count + $noN.Count + $unkN.Count)) $(if ($noN.Count -eq 0) { 'OK' } else { 'STEP' })
            if ($noN.Count -gt 0) { Write-Line ("VERIFY  NOT in place: " + ($noN -join ', ') + ". Windows refused or reverted these (the lines above say why where it is known). If one only shows after a restart, it will read as applied on the next scan.") 'WARN' }
            if ($unkN.Count -gt 0) { Write-Line ("VERIFY  cannot be read back on this PC: " + ($unkN -join ', ')) 'INFO' }
        }
    } catch { Write-Line "VERIFY  skipped ($($_.Exception.Message))" 'INFO' }
}

if (-not $Quick -or $NoHVCI -or $NoMitigations -or $NoTeredo -or $NoWindowsUpdate -or $RemoveDefender) { [void](Test-Vanguard) }

# Microsoft's own uninstaller for Remote Desktop Connection. Its silent form restarts the PC without asking, so this
# is the one that asks, and it comes after everything else has been written down.
if ($script:RdcAsked -and -not $DryRun) {
    try {
        $rd = Start-Process -FilePath "$env:SystemRoot\System32\mstsc.exe" -ArgumentList '/uninstall' -PassThru -ErrorAction Stop
        if ($rd) { [void]$rd.WaitForExit(120000) }
        Write-Line "Remote Desktop Connection: its uninstaller has run. It is gone after a restart." 'OK'
    } catch { Write-Line "Remote Desktop Connection could not be uninstalled ($($_.Exception.Message)). Settings > Apps > Installed apps has it too." 'WARN' }
}

Write-Line "Done in $([math]::Round($script:Clock.Elapsed.TotalSeconds)) s. Restart if a change needs one." 'OK'
if (-not $DryRun) { Write-Line "To revert: Undo last run (Restore page) in Event Horizon" 'INFO' }
