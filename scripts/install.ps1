$ErrorActionPreference = "Stop"

$Repo = "gustavofvs/monzaire"
$Platform = "windows-x64"
$InstallDir = Join-Path $env:LOCALAPPDATA "Monzaire"

Write-Host "Consultando última release de $Repo..."
$Release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = "monzaire-installer" }
$Tag = $Release.tag_name
$AssetUrl = "https://github.com/$Repo/releases/download/$Tag/Monzaire-$Platform.zip"
$TmpZip = Join-Path $env:TEMP "Monzaire-$Platform.zip"

Write-Host "Baixando $AssetUrl..."
Invoke-WebRequest -Uri $AssetUrl -OutFile $TmpZip -UseBasicParsing

if (Test-Path $InstallDir) {
    Remove-Item -Recurse -Force $InstallDir
}
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Expand-Archive -Path $TmpZip -DestinationPath $InstallDir -Force
Remove-Item -Force $TmpZip

@{ version = $Tag; platform = $Platform } | ConvertTo-Json | Set-Content (Join-Path $InstallDir "version.json")

$Exe = Join-Path $InstallDir "monzaire.exe"
if (-not (Test-Path $Exe)) {
    $Nested = Get-ChildItem -Path $InstallDir -Directory | Select-Object -First 1
    if ($Nested -and (Test-Path (Join-Path $Nested.FullName "monzaire.exe"))) {
        Get-ChildItem -Path $Nested.FullName | Move-Item -Destination $InstallDir -Force
        Remove-Item -Recurse -Force $Nested.FullName
    }
}

$Wsh = New-Object -ComObject WScript.Shell
$DesktopLnk = Join-Path $env:USERPROFILE "Desktop\Monzaire.lnk"
$Shortcut = $Wsh.CreateShortcut($DesktopLnk)
$Shortcut.TargetPath = (Join-Path $InstallDir "monzaire.exe")
$Shortcut.WorkingDirectory = $InstallDir
$Shortcut.Save()

Write-Host "Monzaire $Tag instalado em $InstallDir! Atalho criado na Área de Trabalho."
