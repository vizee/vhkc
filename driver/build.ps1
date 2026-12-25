$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
$t="$PSScriptRoot\..\.tools"
$w="$t\microsoft.windows.wdk.x64\c"
$v="10.0.28000.0"
$s="$t\microsoft.windows.sdk.cpp\c\Include\$v"
$k="$w\Include\$v\km"
$l="$w\Lib\$v\km\x64"
$f="$w\Lib\wdf\kmdf\x64\1.15"
$env:ZIG_GLOBAL_CACHE_DIR="$t\cache"
New-Item -Force -Type Directory out | Out-Null
Copy-Item vhkc.inf out
& "$t\zig\ziglang\zig.exe" cc -target x86_64-windows-msvc -Wno-nonportable-include-path -Wno-ignored-pragma-intrinsic -fms-extensions -ffreestanding -nostdlib -O2 -D_AMD64_ -D_WIN64 -D_KERNEL_MODE -D_WIN32_WINNT=0x0A00 -DNTDDI_VERSION=0x0A000000 -DKMDF_VERSION_MAJOR=1 -DKMDF_VERSION_MINOR=15 -I"$k" -I"$k\crt" -I"$s\shared" -I"$s\ucrt" -I"$w\Include\wdf\kmdf\1.15" -c vhkc.c -o ..\.tools\vhkc.obj
if($LASTEXITCODE){throw "cc"}
$ld="$t\msvc\Contents\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64\link.exe"
& $ld /nologo /kernel /guard:cf /release /osversion:10.0 /manifest:no /incremental:no /map:..\.tools\vhkc.map /driver /filealign:4096 /subsystem:native,10.00 /entry:FxDriverEntry /nodefaultlib /machine:x64 /out:out\vhkc.sys ..\.tools\vhkc.obj /libpath:$l /libpath:$f wdfldr.lib wdfdriverentry.lib ntoskrnl.lib hal.lib vhfkm.lib BufferOverflowFastFailK.lib
if($LASTEXITCODE){throw "link"}
& "$w\bin\$v\x86\Inf2Cat.exe" /driver:out /os:10_X64
if($LASTEXITCODE){throw "inf2cat"}
} finally { Pop-Location }

