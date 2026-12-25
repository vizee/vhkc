$ErrorActionPreference='Stop'
Push-Location "$PSScriptRoot\.."
try {
 $encoding=[Text.Encoding]::Latin1
 $exe=$encoding.GetString([IO.File]::ReadAllBytes("$pwd\dist\vhkc-test.exe"))
 foreach($ext in 'sys','inf','cat'){
  $data=[IO.File]::ReadAllBytes("$pwd\assets\x86_64\vhkc.$ext")
  if(!$data.Length -or !$exe.Contains($encoding.GetString($data),[StringComparison]::Ordinal)){throw "Missing $ext"}
  "$ext embedded ($($data.Length) bytes)"
 }
} finally {Pop-Location}
