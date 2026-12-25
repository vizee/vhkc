# Read-only preflight. Run from the extracted test kit.
$ErrorActionPreference='Stop'
foreach($line in Get-Content -LiteralPath "$PSScriptRoot\SHA256SUMS.txt"){
 if($line -notmatch '^([A-Fa-f0-9]{64})  ([a-zA-Z0-9._-]+)$'){throw 'Malformed hash list'}
 $name=$Matches[2]
 $expected=$Matches[1]
 if((Get-FileHash -LiteralPath "$PSScriptRoot\$name").Hash -ne $expected){throw "Mismatch: $name"}
}
'Kit hashes OK'
$c=[Security.Cryptography.X509Certificates.X509Certificate2]::new("$PSScriptRoot\test.cer")
"Signer: $($c.Thumbprint) expires $($c.NotAfter.ToUniversalTime().ToString('u'))"
foreach($store in 'Root','TrustedPublisher'){"$store = $(Test-Path "Cert:\LocalMachine\$store\$($c.Thumbprint)")"}
"Elevated = $([Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator))"
"Session = $env:SESSIONNAME / $((Get-Process -Id $PID).SessionId)"
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,BuildNumber,OSArchitecture | Format-List
Get-CimInstance Win32_Processor | Select-Object -First 1 Architecture | Format-List
bcdedit.exe /enum '{current}' | Select-String 'testsigning'
powercfg.exe /a
& "$PSScriptRoot\vhkc-test.exe"
if($LASTEXITCODE){throw "Driver status failed: $LASTEXITCODE"}
'Preflight collected. Review prerequisites before installation.'
