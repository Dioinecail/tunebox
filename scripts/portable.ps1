$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    $version = (Get-Content -Raw src-tauri/tauri.conf.json | ConvertFrom-Json).version
    $target = 'x86_64-pc-windows-msvc'
    $metadata = cargo metadata --manifest-path src-tauri/Cargo.toml --locked --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) { throw 'Unable to locate the Cargo build directory.' }
    $build = Join-Path ($metadata | ConvertFrom-Json).target_directory "$target\release"
    $exe = Join-Path $build 'soulgem.exe'

    # An explicit target keeps the normal installer build in target\release intact.
    npm.cmd run tauri -- build --no-bundle --target $target --config src-tauri/portable.json
    if ($LASTEXITCODE -ne 0 -or !(Test-Path -LiteralPath $exe -PathType Leaf)) {
        throw 'Portable build failed.'
    }

    $out = Join-Path $build 'bundle\portable'
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    $zip = Join-Path $out "Soulgem_${version}_x64-portable.zip"
    $stage = Join-Path $out ([guid]::NewGuid().ToString())
    $folder = Join-Path $stage 'Soulgem'
    try {
        New-Item -ItemType Directory -Path $folder -Force | Out-Null
        # Only ship the executable and instructions, never a used profile.
        Copy-Item -LiteralPath $exe -Destination $folder
        Copy-Item -LiteralPath scripts/portable.txt -Destination "$folder\README.txt"
        Compress-Archive -LiteralPath $folder -DestinationPath "$stage\package.zip" -CompressionLevel Optimal
        Move-Item -LiteralPath "$stage\package.zip" -Destination $zip -Force
        Write-Host "Portable ZIP: $zip"
    } finally {
        if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
    }
} finally {
    Pop-Location
}
