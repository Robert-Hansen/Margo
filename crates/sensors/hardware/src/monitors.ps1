# Reads the sensors of LibreHardwareMonitor or OpenHardwareMonitor, whichever runs.
[Console]::OutputEncoding=[Text.Encoding]::UTF8
$ErrorActionPreference='SilentlyContinue'
foreach($ns in 'root/LibreHardwareMonitor','root/OpenHardwareMonitor'){
    $devices=@{}
    Get-CimInstance -Namespace $ns -ClassName Hardware | ForEach-Object {$devices[$_.Identifier]=$_.Name}
    $rows=Get-CimInstance -Namespace $ns -ClassName Sensor | Where-Object {$null -ne $_.Value} | ForEach-Object {
        [pscustomobject]@{key=$_.Identifier; name=$_.Name; device=$devices[$_.Parent]; kind=$_.SensorType; value=$_.Value}
    }
    if($rows){ConvertTo-Json -InputObject @($rows) -Compress;break}
}
