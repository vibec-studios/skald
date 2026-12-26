param([string]$Window, [string]$Name, [int]$Seconds = 60, [switch]$Look)
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$ui = [System.Windows.Automation.AutomationElement]
$children = [System.Windows.Automation.TreeScope]::Children
$below = [System.Windows.Automation.TreeScope]::Descendants
$any = [System.Windows.Automation.Condition]::TrueCondition
$invoke = [System.Windows.Automation.InvokePattern]::Pattern
$end = (Get-Date).AddSeconds($Seconds)
$names = @()
while ((Get-Date) -lt $end) {
    foreach ($w in $ui::RootElement.FindAll($children, $any)) {
        if ($w.Current.Name -notlike "*$Window*") { continue }
        $all = @($w.FindAll($below, $any))
        $names = $all | ForEach-Object { $_.Current.Name } | Where-Object { $_ } | Select-Object -Unique
        $hit = $all | Where-Object { $_.Current.Name -like "*$Name*" } | Select-Object -First 1
        if (-not $hit) { continue }
        if ($Look) { "seen: $($hit.Current.Name)"; exit 0 }
        $way = $null
        if ($hit.TryGetCurrentPattern($invoke, [ref]$way)) {
            $way.Invoke()
            "pressed: $($hit.Current.Name)"
            exit 0
        }
    }
    Start-Sleep -Milliseconds 500
}
"not found: $Name. There is: $(($names | Select-Object -First 80) -join ' | ')"
exit 1
