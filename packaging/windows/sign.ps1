# Assina ficheiros com o certificado de assinatura de código, se o CI o tiver.
#
# Segredos do repositório (Settings > Secrets and variables > Actions):
#   WINDOWS_CERT_PFX_BASE64  certificado .pfx codificado em base64
#   WINDOWS_CERT_PASSWORD    palavra-passe do .pfx
# Sem eles, o script avisa e sai sem erro: os pacotes saem por assinar, como até aqui.
param([Parameter(Mandatory = $true)][string[]]$Files)

$ErrorActionPreference = 'Stop'
if (-not $env:WINDOWS_CERT_PFX_BASE64) {
    Write-Host "::warning::Sem certificado (WINDOWS_CERT_PFX_BASE64): ficheiros por assinar."
    exit 0
}

$signtool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" |
    Sort-Object FullName | Select-Object -Last 1
if (-not $signtool) { throw "signtool.exe não encontrado" }

$pfx = Join-Path $env:RUNNER_TEMP 'rustsimu-sign.pfx'
[IO.File]::WriteAllBytes($pfx, [Convert]::FromBase64String($env:WINDOWS_CERT_PFX_BASE64))
try {
    foreach ($f in $Files) {
        & $signtool.FullName sign /f $pfx /p $env:WINDOWS_CERT_PASSWORD `
            /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 `
            /d "RustSimu" $f
        if ($LASTEXITCODE -ne 0) { throw "signtool falhou em $f" }
        & $signtool.FullName verify /pa $f
    }
} finally {
    Remove-Item $pfx -Force -ErrorAction SilentlyContinue
}
