param([switch]$StageOnly)
# Test only. No changes to system trust.
$ErrorActionPreference='Stop'
$dir="$PSScriptRoot\out"
$tool="$PSScriptRoot\..\.tools\microsoft.windows.sdk.cpp\c\bin\10.0.28000.0\x64\signtool.exe"
$rsa=[Security.Cryptography.RSA]::Create(3072)
$req=[Security.Cryptography.X509Certificates.CertificateRequest]::new('CN=VHKC Isolated Test Only',$rsa,'SHA256',[Security.Cryptography.RSASignaturePadding]::Pkcs1)
$oids=[Security.Cryptography.OidCollection]::new()
[void]$oids.Add([Security.Cryptography.Oid]::new('1.3.6.1.5.5.7.3.3'))
$req.CertificateExtensions.Add([Security.Cryptography.X509Certificates.X509EnhancedKeyUsageExtension]::new($oids,$true))
$cert=$req.CreateSelfSigned([DateTimeOffset]::UtcNow.AddDays(-1),[DateTimeOffset]::UtcNow.AddYears(1))
$password=[guid]::NewGuid().ToString()
$key="$dir\$([guid]::NewGuid()).pfx"
try {
 [IO.File]::WriteAllBytes($key,$cert.Export('Pfx',$password))
 & $tool sign /fd SHA256 /f $key /p $password "$dir\vhkc.sys"
 if($LASTEXITCODE){throw 'sign sys failed'}
 & "$PSScriptRoot\..\.tools\microsoft.windows.wdk.x64\c\bin\10.0.28000.0\x86\Inf2Cat.exe" "/driver:$dir" /os:10_X64
 if($LASTEXITCODE){throw 'inf2cat'}
 & $tool sign /fd SHA256 /f $key /p $password "$dir\vhkc.cat"
 if($LASTEXITCODE){throw 'sign failed'}
 [IO.File]::WriteAllBytes("$dir\test.cer",$cert.Export('Cert'))
} finally {
 if(Test-Path -LiteralPath $key){Remove-Item -LiteralPath $key}
 $cert.Dispose()
 $rsa.Dispose()
}
if ($StageOnly) {return}
Copy-Item "$dir\vhkc.*","$dir\test.cer" "$PSScriptRoot\..\assets\x86_64"


