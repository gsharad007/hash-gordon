$icon = New-Object System.Windows.Forms.NotifyIcon
$icon.Icon = Get-AppIcon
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

$menu.Items.Add('Settings...').Add_Click({ Show-Settings })
$null = Add-Item 'Open log' 'log'
$null = Add-Item 'Scan all downloads' 'scan'
$pause = Add-Item 'Pause' 'pause'
$start = Add-Item 'Start at login' 'autostart'
$quit = $menu.Items.Add('Quit')
$quit.Add_Click({
    Say 'quit'
    [System.Windows.Forms.Application]::Exit()
})

$menu.Add_Opening({
    try { $pause.Checked = [bool](Read-Choices $env:HASH_GORDON_SETTINGS).paused }
    catch { $pause.Checked = $false }
    $start.Checked = Test-Starts
})

# WHY: '&' in a menu entry underlines the next letter, and a file name may hold one
function Add-Seen($at, $text) {
    $item = New-Object System.Windows.Forms.ToolStripMenuItem($text.Replace('&', '&&'))
    $item.Enabled = $false
    $menu.Items.Insert($at, $item)
    $script:seen += $item
}

function Show-Seen($lines) {
    foreach ($item in $script:seen) { $menu.Items.Remove($item) }
    $script:seen = @()
    if ($lines.Count -lt 2) { return }
    $icon.Text = $lines[0].Replace("`t", "`n")
    $at = 0
    foreach ($line in $lines[1..($lines.Count - 1)]) { Add-Seen $at $line; $at++ }
    $line = New-Object System.Windows.Forms.ToolStripSeparator
    $menu.Items.Insert($at, $line)
    $script:seen += $line
}

$icon.ContextMenuStrip = $menu
$icon.Add_DoubleClick({ Show-Settings })
$icon.Visible = $true

$timer = New-Object System.Windows.Forms.Timer
$timer.Interval = 500
$script:read = $null
$script:seen = @()
$script:said = $null
$timer.Add_Tick({
    $file = [IO.Path]::ChangeExtension($env:HASH_GORDON_ICON, 'txt')
    $stamp = (Get-Item -LiteralPath $file -ErrorAction SilentlyContinue).LastWriteTimeUtc
    if ($stamp -and $stamp -ne $script:said) {
        try { Show-Seen @([IO.File]::ReadAllLines($file)); $script:said = $stamp } catch { $script:said = $null }
    }
    $written = (Get-Item -LiteralPath $env:HASH_GORDON_ICON -ErrorAction SilentlyContinue).LastWriteTimeUtc
    if ($written -and $written -ne $script:read) {
        try { $icon.Icon = Get-AppIcon; $script:read = $written } catch { $script:read = $null }
    }
    if (-not (Get-Process -Id $env:HASH_GORDON_PARENT -ErrorAction SilentlyContinue)) {
        [System.Windows.Forms.Application]::Exit()
    }
})
$timer.Start()

[System.Windows.Forms.Application]::Run()
$icon.Dispose()
