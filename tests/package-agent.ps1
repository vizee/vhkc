$ErrorActionPreference='Stop'
Push-Location "$PSScriptRoot\.."
try {
 cargo build --locked --release --examples
 if($LASTEXITCODE){throw 'build'}
 $kit=New-Item -ItemType Directory -Path "dist\agent-$([guid]::NewGuid())" -Force
 Copy-Item target/release/examples/probe.exe "$kit\vhkc-test.exe"
 Copy-Item target/release/examples/notepad-check.exe,assets/x86_64/test.cer,tests/preflight.ps1,docs/AGENT_TEST.md,docs/TEST_REPORT.md $kit
 Get-ChildItem $kit -File | ForEach-Object {"$((Get-FileHash $_.FullName).Hash)  $($_.Name)"} | Set-Content "$kit\SHA256SUMS.txt" -Encoding ascii
 Compress-Archive -Path "$kit\*" -DestinationPath dist/vhkc-agent-test.zip -Force
 Get-FileHash dist/vhkc-agent-test.zip
} finally {Pop-Location}
