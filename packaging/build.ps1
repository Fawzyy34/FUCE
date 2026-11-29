param(
    [Parameter(Mandatory)][string]$Output,
    [Parameter(Mandatory)][string]$Wix,
    [switch]$SkipRust
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$wixPath = (Resolve-Path -LiteralPath $Wix).Path
$destination = (New-Item -Path $Output -ItemType Directory -Force).FullName
Push-Location $root
try {
    if (-not $SkipRust) { cargo build --locked --release }
    $metadata = cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
    $project = $metadata.packages | Where-Object id -eq $metadata.resolve.root
    $stage = (New-Item -Path (Join-Path $metadata.target_directory 'package-stage') -ItemType Directory -Force).FullName
    Copy-Item -LiteralPath (Join-Path $metadata.target_directory 'release/FUCE.exe') -Destination $stage
    Copy-Item -LiteralPath 'LICENSE','README.md' -Destination $stage

    $runtimePackages = cargo tree --locked --target x86_64-pc-windows-msvc --edges normal --prefix none --format '{p}' |
        ForEach-Object { ($_ -split ' ')[0..1] -join ' ' } | Sort-Object -Unique
    $notices = [System.Collections.Generic.List[string]]::new()
    $notices.Add('FUCE software dependency notices (Windows x64 release)')
    $notices.Add('License expressions are taken from the published dependency manifests.')
    foreach ($dep in ($metadata.packages | Sort-Object name,version)) {
        if ($dep.id -eq $project.id -or "$($dep.name) v$($dep.version)" -notin $runtimePackages) { continue }
        $notices.Add("`n$($dep.name) $($dep.version) · $($dep.license)")
        $notices.Add("https://crates.io/crates/$($dep.name)/$($dep.version)")
        $crateFolder = Split-Path -Parent $dep.manifest_path
        $licenseFiles = @(Get-ChildItem -LiteralPath $crateFolder -File |
            Where-Object Name -Match '^(LICENSE[SC]?|NOTICE|COPYING|COPYRIGHT|UNLICENSE)([._-].*|$)')
        if ($dep.license_file) {
            $individual = Join-Path $crateFolder $dep.license_file
            if ((Test-Path -LiteralPath $individual -PathType Leaf) -and $individual -notin $licenseFiles.FullName) {
                $licenseFiles += Get-Item -LiteralPath $individual
            }
        }
        if (Test-Path -LiteralPath (Join-Path $crateFolder 'LICENSES') -PathType Container) {
            $licenseFiles += Get-ChildItem -LiteralPath (Join-Path $crateFolder 'LICENSES') -File
        }
        foreach ($license in $licenseFiles) {
            $notices.Add("-- $($license.Name) --")
            $notices.Add((Get-Content -LiteralPath $license.FullName -Raw))
        }
    }
    $noticeFile = Join-Path $stage 'THIRD-PARTY.txt'
    $notices | Set-Content -LiteralPath $noticeFile -Encoding utf8
    $version = $project.version
    $portable = Join-Path $destination "FUCE-$version-Windows-x64-portable.zip"
    $installer = Join-Path $destination "FUCE-$version-Windows-x64.msi"
    "" | Set-Content -LiteralPath (Join-Path $stage 'portable.flag')
    Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $portable -Force
    & $wixPath build -arch x64 -pdbtype none -d "Version=$version" -d "Stage=$stage" -o $installer packaging/FUCE.wxs
    Copy-Item -LiteralPath (Join-Path $stage 'FUCE.exe'),$noticeFile -Destination $destination
} finally {
    Pop-Location
}
