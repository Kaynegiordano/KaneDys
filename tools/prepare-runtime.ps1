<#
.SYNOPSIS
  Prépare le runtime hors-ligne embarqué dans l'installeur KaneDys :
    - src-tauri/resources/python       (Python 3.12.10 Embeddable amd64)
    - src-tauri/resources/grammalecte  (Grammalecte 2.3.0, SHA-256 vérifié)
#>
$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$ResDir = Join-Path $Root "src-tauri\resources"
$PyDir = Join-Path $ResDir "python"
$GcDir = Join-Path $ResDir "grammalecte"
$Cache = Join-Path $Root "data\raw\runtime"

$PyVersion = "3.12.10"
$PyUrl = "https://www.python.org/ftp/python/$PyVersion/python-$PyVersion-embed-amd64.zip"
$PySha = "4acbed6dd1c744b0376e3b1cf57ce906f9dc9e95e68824584c8099a63025a3c3"
$GcUrl = "https://grammalecte.net/zip/Grammalecte-fr-v2.3.0.zip"
$GcSha = "aaa4219704857778038ecc1db18f6a907994c0125b8e762dcecc69130280684f"

New-Item -ItemType Directory -Force -Path $Cache | Out-Null
New-Item -ItemType Directory -Force -Path $ResDir | Out-Null

$PyZip = Join-Path $Cache "python-$PyVersion-embed-amd64.zip"
$GcZip = Join-Path $Cache "Grammalecte-fr-v2.3.0.zip"

if (-not (Test-Path $PyZip)) {
    Write-Host "Téléchargement de Python $PyVersion Embeddable (x64)..."
    Invoke-WebRequest -UseBasicParsing -Uri $PyUrl -OutFile $PyZip
}
$PyHash = (Get-FileHash -Algorithm SHA256 -Path $PyZip).Hash.ToLower()
if ($PyHash -ne $PySha) {
    Remove-Item -Force $PyZip
    throw "Empreinte SHA-256 Python invalide : attendu $PySha, reçu $PyHash"
}
Write-Host "Python Embeddable SHA-256 vérifié : $PyHash"

if (-not (Test-Path $GcZip)) {
    Write-Host "Téléchargement de Grammalecte 2.3.0..."
    Invoke-WebRequest -UseBasicParsing -Uri $GcUrl -OutFile $GcZip
}
$GcHash = (Get-FileHash -Algorithm SHA256 -Path $GcZip).Hash.ToLower()
if ($GcHash -ne $GcSha) {
    Remove-Item -Force $GcZip
    throw "Empreinte SHA-256 Grammalecte invalide : attendu $GcSha, reçu $GcHash"
}
Write-Host "Grammalecte SHA-256 vérifié : $GcHash"

if (Test-Path $PyDir) { Remove-Item -Recurse -Force $PyDir }
if (Test-Path $GcDir) { Remove-Item -Recurse -Force $GcDir }

New-Item -ItemType Directory -Force -Path $PyDir | Out-Null
New-Item -ItemType Directory -Force -Path $GcDir | Out-Null

Write-Host "Extraction de Python Embeddable dans $PyDir..."
Expand-Archive -Path $PyZip -DestinationPath $PyDir -Force

Write-Host "Extraction de Grammalecte dans $GcDir..."
Expand-Archive -Path $GcZip -DestinationPath $GcDir -Force

# Copie de la passerelle kanedys_gc.py directement dans resources/grammalecte
Copy-Item -Path (Join-Path $Root "src-tauri\src\kanedys_gc.py") -Destination (Join-Path $GcDir "kanedys_gc.py") -Force

# Test rapide du runtime embarqué hors-ligne
$PyExe = Join-Path $PyDir "python.exe"
$GcScript = Join-Path $GcDir "kanedys_gc.py"
Write-Host "Vérification de Grammalecte avec le Python embarqué..."
$testOut = '"Les enfant mange des pomme."' | & $PyExe -I -u $GcScript $GcDir
Write-Host ($testOut -join "`n")
if (-not ($testOut -match '^ready')) {
    throw "Échec du démarrage de Grammalecte embarqué"
}
Write-Host "Runtime autonome KaneDys prêt !"
