$ErrorActionPreference = 'Stop'
$user = 'Zoë Müller'
$place = 'C:\Users\Public\fresh'
$mesa = 'https://github.com/pal1000/mesa-dist-win/releases/download/26.3.3/mesa3d-26.3.3-release-msvc.7z'
$sum = '13E1EAC06EAE95235D9FC539479E76249AAE620073DB2A9F3724C25A4D92F48C'

New-Item -ItemType Directory -Force "$place\out", "$place\mesa" | Out-Null
icacls "$place" /grant '*S-1-5-32-545:(OI)(CI)M' /Q | Out-Null
Copy-Item "$PSScriptRoot\*.py", "$PSScriptRoot\picture.ps1", "$PSScriptRoot\press.ps1" $place

$archive = Join-Path $env:RUNNER_TEMP 'mesa.7z'
Invoke-WebRequest $mesa -OutFile $archive
if ((Get-FileHash $archive).Hash -ne $sum) { throw 'the drawn card is not the file it should be' }
7z e $archive "-o$place\mesa" 'x64\vulkan_lvp.dll' 'x64\lvp_icd.x86_64.json' 'x64\opengl32.dll' `
    'x64\libgallium_wgl.dll' -y | Out-Null
Get-ChildItem "$place\mesa" | Format-Table Name, Length

function Find-Setup($name) {
    if ($name -like 'run:*') {
        gh run download $name.Substring(4) --repo skaldengine/hub --name skald-hub-windows --dir "$place\hub"
        $file = Get-ChildItem "$place\hub" -Recurse -Filter '*-setup.exe' | Select-Object -First 1
        $sum = "sha256:$((Get-FileHash $file).Hash.ToLower())"
        return @{ url = ([uri]$file.FullName).AbsoluteUri; sum = $sum }
    }
    $tag = @($name | Where-Object { $_ -ne 'latest' })
    $all = (gh release view @tag --repo skaldengine/hub --json assets | ConvertFrom-Json).assets
    $file = $all | Where-Object name -Like '*-windows-x86_64-setup.exe'
    @{ url = $file.url; sum = $file.digest }
}
$plan = @{ setup = Find-Setup $env:HUB; old = $env:OLD.TrimStart('v'); new = $env:NEW.TrimStart('v') }
if ($env:BEFORE) {
    $plan.over = $plan.setup
    $plan.itself = $env:HUB -eq 'latest'
    $plan.setup = Find-Setup $env:BEFORE
}
$plan | ConvertTo-Json | Set-Content "$place\plan.json" -Encoding utf8

New-Item -ItemType Directory -Force "$place\runtime" | Out-Null
foreach ($folder in 'System32', 'SysWOW64') {
    $found = Get-ChildItem "$env:SystemRoot\$folder\*" -Include 'vcruntime140*.dll', 'msvcp140*.dll' -Exclude '*_clr*'
    foreach ($file in $found) {
        takeown /F $file.FullName /A | Out-Null
        icacls $file.FullName /grant '*S-1-5-32-544:F' /Q | Out-Null
        if ($folder -eq 'System32') { Copy-Item $file.FullName "$place\runtime" }
        Move-Item $file.FullName "$($file.FullName).away"
    }
}
$secret = -join ((48..57) + (65..90) + (97..122) | Get-Random -Count 24 | ForEach-Object { [char]$_ }) + '#7a'
$word = ConvertTo-SecureString $secret -AsPlainText -Force
New-LocalUser $user -Password $word -PasswordNeverExpires | Out-Null
Add-LocalGroupMember -SID 'S-1-5-32-545' -Member $user -ErrorAction Ignore
$who = [pscredential]::new("$env:COMPUTERNAME\$user", $word)
$python = (Get-Command python).Source
$how = @{
    FilePath = $python; ArgumentList = '-I', "$place\own.py"; Credential = $who; LoadUserProfile = $true
    WorkingDirectory = $place; PassThru = $true
    RedirectStandardOutput = "$place\out\story.txt"; RedirectStandardError = "$place\out\errors.txt"
}
$story = Start-Process @how
$story.Handle | Out-Null
$shown = 0
while ($true) {
    $over = $story.WaitForExit(5000)
    $lines = @(Get-Content "$place\out\story.txt" -Encoding utf8)
    $lines | Select-Object -Skip $shown
    $shown = $lines.Count
    if ($over) { break }
}
Get-Content "$place\out\errors.txt" -Encoding utf8
if (Test-Path "$place\out\report.md") { Get-Content "$place\out\report.md" >> $env:GITHUB_STEP_SUMMARY }
foreach ($folder in 'System32', 'SysWOW64') {
    foreach ($file in Get-ChildItem "$env:SystemRoot\$folder\*.dll.away") {
        Move-Item $file.FullName ($file.FullName -replace '\.away$')
    }
}
exit $story.ExitCode
