# Installs the latest radio-graden release binary into ~\.local\bin.
$ErrorActionPreference = "Stop"

$Owner = "fireinrain"
$Repo = "radio-garden"
$Bin = "radio-graden"

if (-not [Environment]::Is64BitOperatingSystem) {
    throw "Only 64-bit Windows is supported."
}

$slug = "windows-x86_64"
$archive = "$Bin-$slug.zip"
$url = "https://github.com/$Owner/$Repo/releases/latest/download/$archive"

$dest = Join-Path $HOME ".local\bin"
New-Item -ItemType Directory -Force -Path $dest | Out-Null

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ([System.IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $tmp | Out-Null

try {
    Write-Host "Downloading $url ..."
    Invoke-WebRequest -Uri $url -OutFile (Join-Path $tmp $archive)

    Expand-Archive -Path (Join-Path $tmp $archive) -DestinationPath $tmp -Force

    Copy-Item -Path (Join-Path $tmp "$Bin.exe") -Destination (Join-Path $dest "$Bin.exe") -Force

    Write-Host "Installed $Bin to $dest"
    if ($env:PATH -notlike "*$dest*") {
        Write-Host ""
        Write-Host "NOTE: $dest is not on your PATH. Add it with:"
        Write-Host "  setx PATH `"$env:PATH;$dest`""
    }
}
finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}