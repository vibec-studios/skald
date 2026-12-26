New-Item -ItemType Directory -Force "$env:RUNNER_TEMP\mesa" | Out-Null
$archive = "$env:RUNNER_TEMP\mesa.7z"
Invoke-WebRequest 'https://github.com/pal1000/mesa-dist-win/releases/download/26.3.3/mesa3d-26.3.3-release-msvc.7z' -OutFile $archive
if ((Get-FileHash $archive).Hash -ne '13E1EAC06EAE95235D9FC539479E76249AAE620073DB2A9F3724C25A4D92F48C') { throw 'mesa' }
7z e $archive "-o$env:RUNNER_TEMP\mesa" 'x64\vulkan_lvp.dll' 'x64\lvp_icd.x86_64.json' -y | Out-Null
New-Item -ItemType Directory -Force "$env:RUNNER_TEMP\runtime" | Out-Null
foreach ($folder in 'System32', 'SysWOW64') {
    foreach ($file in Get-ChildItem "$env:SystemRoot\$folder\*" -Include 'vcruntime140*.dll', 'msvcp140*.dll' -Exclude '*_clr*') {
        takeown /F $file.FullName /A | Out-Null
        icacls $file.FullName /grant '*S-1-5-32-544:F' /Q | Out-Null
        if ($folder -eq 'System32') { Copy-Item $file.FullName "$env:RUNNER_TEMP\runtime" }
        Move-Item $file.FullName "$($file.FullName).away"
        "away: $($file.FullName)"
    }
}
New-Item -Force 'HKLM:\SOFTWARE\Khronos\Vulkan\Drivers' | Out-Null
New-ItemProperty 'HKLM:\SOFTWARE\Khronos\Vulkan\Drivers' -Name "$env:RUNNER_TEMP\mesa\lvp_icd.x86_64.json" -Value 0 -PropertyType DWord | Out-Null
