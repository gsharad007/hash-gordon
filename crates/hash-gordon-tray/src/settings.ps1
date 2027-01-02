Add-Type -AssemblyName System.Windows.Forms, System.Drawing
[System.Windows.Forms.Application]::EnableVisualStyles()

function Get-AppIcon {
    if ($env:HASH_GORDON_ICON -and (Test-Path -LiteralPath $env:HASH_GORDON_ICON)) {
        return New-Object System.Drawing.Icon($env:HASH_GORDON_ICON)
    }
    # WHY: never the system's own shield, which reads as another program's icon
    return [System.Drawing.SystemIcons]::Application
}

function Read-Choices($path) {
    $choices = [pscustomobject]@{ folders = @(); online = $true; passes = $true; detect = $false
        record = $true; hide = $true; scan = $true; key = $null; paused = $false }
    if (Test-Path -LiteralPath $path) {
        $kept = [IO.File]::ReadAllText($path) | ConvertFrom-Json
        foreach ($one in $kept.PSObject.Properties) {
            $choices | Add-Member -Force NoteProperty $one.Name $one.Value
        }
    }
    return $choices
}

function Save-Choices($path, $choices) {
    New-Item -ItemType Directory -Force -ErrorAction Stop (Split-Path -Parent $path) | Out-Null
    $beside = $path + '.new'
    [IO.File]::WriteAllText($beside, (ConvertTo-Json $choices))
    Move-Item -Force -ErrorAction Stop -LiteralPath $beside -Destination $path
}

function Test-Starts {
    $run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    return $null -ne (Get-ItemProperty -ErrorAction SilentlyContinue $run).'hash-gordon'
}

# WHY: the tray menu can change it while the window is open, and the word only turns it over
function Test-Flip($wanted, $opened, $now) {
    return $wanted -ne $opened -and $wanted -ne $now
}

function New-Control($panel, $kind, $text) {
    $control = New-Object ('System.Windows.Forms.' + $kind)
    $control.Text = $text
    $control.AutoSize = $true
    $panel.Controls.Add($control)
    return $control
}

function New-Panel($panel, $direction) {
    $inner = New-Control $panel 'FlowLayoutPanel' ''
    $inner.FlowDirection = $direction
    $inner.WrapContents = $false
    $inner.AutoSizeMode = 'GrowAndShrink'
    return $inner
}

function New-Tick($panel, $text, $on) {
    $box = New-Control $panel 'CheckBox' $text
    $box.Checked = [bool]$on
    return $box
}

function Add-Folders($ui, $choices) {
    $null = New-Control $ui.panel 'Label' 'Folders to check for new downloads'
    $ui.folders = New-Control $ui.panel 'ListBox' ''
    $ui.folders.AutoSize = $false
    $ui.folders.Size = New-Object System.Drawing.Size(440, 80)
    foreach ($one in @($choices.folders)) { $null = $ui.folders.Items.Add($one) }
    $null = New-Control $ui.panel 'Label' 'With none listed, your Downloads folder is checked.'
    $row = New-Panel $ui.panel 'LeftToRight'
    $ui.add = New-Control $row 'Button' 'Add folder...'
    $ui.remove = New-Control $row 'Button' 'Remove'
    $ui.add.Add_Click({
        $picker = New-Object System.Windows.Forms.FolderBrowserDialog
        if ($picker.ShowDialog() -eq 'OK') { $null = $script:ui.folders.Items.Add($picker.SelectedPath) }
    })
    $ui.remove.Add_Click({
        if ($script:ui.folders.SelectedIndex -ge 0) { $script:ui.folders.Items.RemoveAt($script:ui.folders.SelectedIndex) }
    })
}

function Add-Main($ui, $choices, $starts) {
    $ui.online = New-Tick $ui.panel 'Check files against online databases (sends a fingerprint, never the file)' $choices.online
    $ui.start = New-Tick $ui.panel 'Start when I sign in' $starts
    $group = New-Panel $ui.panel 'TopDown'
    $null = New-Control $group 'Label' 'Notify me about'
    $ui.every = New-Control $group 'RadioButton' 'Every checked download'
    $ui.problems = New-Control $group 'RadioButton' 'Only problems'
    $ui.every.Checked = [bool]$choices.passes
    $ui.problems.Checked = -not $choices.passes
}

function Add-Advanced($ui, $choices) {
    $ui.more = New-Tick $ui.panel 'Show advanced settings' $false
    $ui.advanced = New-Panel $ui.panel 'TopDown'
    $ui.advanced.Visible = $false
    $ui.detect = New-Tick $ui.advanced 'Also check where download apps save' $choices.detect
    $ui.record = New-Tick $ui.advanced 'Keep a report file next to each download' $choices.record
    $ui.hide = New-Tick $ui.advanced 'Hide the report files' $choices.hide
    $ui.scan = New-Tick $ui.advanced 'Scan each download with the antivirus' $choices.scan
    $null = New-Control $ui.advanced 'Label' 'Publisher''s public key file, for checking signed downloads'
    $row = New-Panel $ui.advanced 'LeftToRight'
    $ui.key = New-Control $row 'TextBox' ([string]$choices.key)
    $ui.key.Width = 340
    $browse = New-Control $row 'Button' 'Browse...'
    $browse.Add_Click({
        $picker = New-Object System.Windows.Forms.OpenFileDialog
        if ($picker.ShowDialog() -eq 'OK') { $script:ui.key.Text = $picker.FileName }
    })
    $ui.more.Add_CheckedChanged({ $script:ui.advanced.Visible = $script:ui.more.Checked })
}

function Add-Ending($ui) {
    $row = New-Panel $ui.panel 'LeftToRight'
    $save = New-Control $row 'Button' 'Save'
    $save.DialogResult = 'OK'
    $cancel = New-Control $row 'Button' 'Cancel'
    $cancel.DialogResult = 'Cancel'
    $ui.form.AcceptButton = $save
    $ui.form.CancelButton = $cancel
}

function New-SettingsWindow($choices, $starts) {
    $form = New-Object System.Windows.Forms.Form
    $form.Text = 'Hash Gordon settings'
    $form.Font = [System.Drawing.SystemFonts]::MessageBoxFont
    $form.Icon = Get-AppIcon
    $form.AutoSize = $true
    $form.AutoSizeMode = 'GrowAndShrink'
    $form.FormBorderStyle = 'FixedDialog'
    $form.MaximizeBox = $false
    $form.StartPosition = 'CenterScreen'
    $script:ui = @{ form = $form }
    $script:ui.panel = New-Panel $form 'TopDown'
    $script:ui.panel.Padding = New-Object System.Windows.Forms.Padding(12)
    Add-Folders $script:ui $choices
    Add-Main $script:ui $choices $starts
    Add-Advanced $script:ui $choices
    Add-Ending $script:ui
    return $script:ui
}

function Get-Choices($ui, $choices) {
    $choices.folders = [string[]]@($ui.folders.Items)
    $choices.online = $ui.online.Checked
    $choices.passes = $ui.every.Checked
    $choices.detect = $ui.detect.Checked
    $choices.record = $ui.record.Checked
    $choices.hide = $ui.hide.Checked
    $choices.scan = $ui.scan.Checked
    $key = $ui.key.Text.Trim()
    $choices.key = if ($key) { $key } else { $null }
    return $choices
}

function Edit-Settings {
    $path = $env:HASH_GORDON_SETTINGS
    $starts = Test-Starts
    $ui = New-SettingsWindow (Read-Choices $path) $starts
    if ($ui.form.ShowDialog() -eq 'OK') {
        Save-Choices $path (Get-Choices $ui (Read-Choices $path))
        if (Test-Flip $ui.start.Checked $starts (Test-Starts)) { Say 'autostart' }
    }
    $ui.form.Dispose()
}

function Show-Settings {
    if ($script:showing) { return }
    $script:showing = $true
    try { Edit-Settings }
    catch { $null = [System.Windows.Forms.MessageBox]::Show($_.Exception.Message, 'Hash Gordon') }
    finally { $script:showing = $false }
}

