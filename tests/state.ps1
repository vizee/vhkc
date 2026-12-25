$ErrorActionPreference='Stop'
Push-Location "$PSScriptRoot\.."
try {
$env:ZIG_GLOBAL_CACHE_DIR="$pwd\.tools\cache"
& .tools/zig/ziglang/zig.exe cc -target x86_64-windows-msvc -ffreestanding -nostdlib -O1 -c tests/state.c -o .tools/state.obj
if($LASTEXITCODE){throw 'compile'}
$ld=(Get-ChildItem (rustc --print sysroot) -Recurse -Filter rust-lld.exe | Select-Object -First 1).FullName
& $ld -flavor link /subsystem:console /nodefaultlib /entry:entry /out:.tools/state.exe .tools/state.obj .tools/microsoft.windows.sdk.cpp.x64/c/um/x64/kernel32.lib
if($LASTEXITCODE){throw 'link'}
& .tools/state.exe
if($LASTEXITCODE){throw "failure on line $LASTEXITCODE"}
'state OK'
} finally {Pop-Location}
