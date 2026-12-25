$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
$root="$PSScriptRoot\..\.tools"
New-Item -Force -ItemType Directory $root | Out-Null
$packages=@{
 'msvc'='fb0eb9097fcac86ae264917fa543aecb6ab88c6656f29d912de56bfde802c541'
 'microsoft.windows.sdk.cpp.x64'='283F33573D4A2208247400DEC0A62B287D7F35777B4CD039AC09500FFC12B020'
 'microsoft.windows.sdk.cpp'='BD4D044D4EBDE9841FCB89572F803ECF617F13740C433A87A5C1BAB6E275FECE'
 'microsoft.windows.wdk.x64'='47BBA11323E1B3A5E2D3B2F1B055FD3BAFFB6D9A8F1055C325B714FB0A744666'
 'zig'='E4F7E089A44D5CE34181853A90CDB8456E63C6640F5D44B844A117055326C375'
}
foreach($pkg in $packages.Keys){
 $zip="$root\$pkg.zip"
 if(!(Test-Path $zip)){
  $v='10.0.28000.3231'
  $url="https://api.nuget.org/v3-flatcontainer/$pkg/$v/$pkg.$v.nupkg"
  if($pkg -eq 'msvc'){$url="https://download.visualstudio.microsoft.com/download/pr/68398668-2749-47a9-a7be-0f777acfa4bf/$($packages[$pkg])/Microsoft.VC.14.44.17.14.Tools.HostX64.TargetX64.base.vsix"}
  if($pkg -eq 'zig'){
   $url=((Invoke-RestMethod https://pypi.org/pypi/ziglang/0.14.1/json).urls | Where-Object filename -Match 'win_amd64').url
  }
  Invoke-WebRequest $url -OutFile $zip
 }
 if((Get-FileHash $zip).Hash -ne $packages[$pkg]){throw "Invalid SHA256 for $pkg"}
 if(!(Test-Path "$root\$pkg")){Expand-Archive $zip "$root\$pkg"}
}

