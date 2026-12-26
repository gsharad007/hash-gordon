Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$icon = New-Object System.Windows.Forms.NotifyIcon
$icon.Icon = [System.Drawing.SystemIcons]::Shield
$icon.Text = 'Hash Gordon'
$menu = New-Object System.Windows.Forms.ContextMenuStrip

function Say($word) {
    [Console]::Out.WriteLine($word)
    [Console]::Out.Flush()
}

function Add-Item($text, $word) {
    $item = $menu.Items.Add($text)
    $item.Tag = $word
    $item.Add_Click({ Say $this.Tag })
    return $item
}

$null = Add-Item 'Settings...' 'settings'
$null = Add-Item 'Open log' 'log'
$null = Add-Item 'Scan now' 'scan'
$pause = Add-Item 'Pause' 'pause'
$start = Add-Item 'Start at login' 'autostart'
$quit = $menu.Items.Add('Quit')
$quit.Add_Click({
    Say 'quit'
    [System.Windows.Forms.Application]::Exit()
})

$menu.Add_Opening({
    $settings = Get-Content -Raw -ErrorAction SilentlyContinue $env:HASH_GORDON_SETTINGS
    $pause.Checked = [bool]($settings -match '"paused": true')
    $run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    $start.Checked = $null -ne (Get-ItemProperty -ErrorAction SilentlyContinue $run).'hash-gordon'
})

$icon.ContextMenuStrip = $menu
$icon.Add_DoubleClick({ Say 'settings' })
$icon.Visible = $true

$timer = New-Object System.Windows.Forms.Timer
$timer.Interval = 2000
$timer.Add_Tick({
    if (-not (Get-Process -Id $env:HASH_GORDON_PARENT -ErrorAction SilentlyContinue)) {
        [System.Windows.Forms.Application]::Exit()
    }
})
$timer.Start()

[System.Windows.Forms.Application]::Run()
$icon.Dispose()
