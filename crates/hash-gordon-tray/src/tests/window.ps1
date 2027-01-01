
$ErrorActionPreference = 'Stop'
$path = $env:HASH_GORDON_SETTINGS
$folder = 'C:\Tom & Jo''s ' + [char]0xE9 + 't' + [char]0xE9
$ui = New-SettingsWindow (Read-Choices $path) $false
$ui.form.Show()
$ui.folders.Items.Add($folder) | Out-Null
$ui.folders.Items.Add('C:\dropped') | Out-Null
$ui.folders.SelectedIndex = 1
$ui.remove.PerformClick()
$ui.online.Checked = $true
$ui.problems.Checked = $true
Save-Choices $path (Get-Choices $ui (Read-Choices $path))
$ui.form.Close()
if (Test-Flip $true $false $true) { 'lost: the menu choice is turned back' }
if (-not (Test-Flip $true $false $false)) { 'lost: the ticked box does nothing' }
$kept = @((Read-Choices $path).folders)
if ($kept.Count -eq 1 -and $kept[0] -ceq $folder) { 'kept' } else { 'lost: ' + ($kept -join ';') }
