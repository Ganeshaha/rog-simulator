# Keeps Windows from going to sleep while the overnight run is going. Changes no setting; it ends when DONE appears.
Add-Type -Namespace W -Name P -MemberDefinition '[DllImport("kernel32.dll")] public static extern uint SetThreadExecutionState(uint f);'
$done = Join-Path $PSScriptRoot 'DONE'
while (-not (Test-Path $done)) { [W.P]::SetThreadExecutionState(0x80000001) | Out-Null; Start-Sleep -Seconds 30 }
[W.P]::SetThreadExecutionState(0x80000000) | Out-Null
