[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$ImageDirectory
)
$ErrorActionPreference = 'Stop'
$directory = (Resolve-Path -LiteralPath $ImageDirectory).Path
$info = Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $directory 'build-info.json') | ConvertFrom-Json
if ($info.kind -notin @('bootstrap-only', 'jellybox-client') -or $info.base.init_format -ne 'cloudinit-rpi') {
    throw 'Unsupported image metadata.'
}
if ([IO.Path]::GetFileName($info.image) -ne $info.image -or $info.image -notmatch '^jellybox-[0-9a-z.-]+\.img\.xz$') {
    throw 'Invalid image filename.'
}
$image = (Get-Item -LiteralPath (Join-Path $directory $info.image)).FullName
if ((Get-Item -LiteralPath $image).Length -ne $info.download_size -or
    (Get-FileHash -Algorithm SHA256 -LiteralPath $image).Hash.ToLowerInvariant() -ne $info.download_sha256) {
    throw 'Image size or checksum does not match build-info.json.'
}
$label = 'Grundsystem-Test'
$description = 'Raspberry Pi OS Lite; keine JellyBox-App, noch keine Hardwareabnahme'
if ($info.kind -eq 'jellybox-client') {
    $label = 'SD-Image-Test mit JellyBox'
    $description = 'Raspberry Pi OS Lite mit JellyBox und Autostart; erster Start am zweiten Pi noch zu pruefen'
}
$manifest = @{
    os_list = @(@{
        name = "JellyBox $($info.project_version) - $label (ARM64)"
        description = $description
        url = ([Uri]$image).AbsoluteUri
        release_date = $info.base.release_date
        image_download_size = $info.download_size
        image_download_sha256 = $info.download_sha256
        extract_size = $info.extract_size
        extract_sha256 = $info.extract_sha256
        init_format = 'cloudinit-rpi'
    })
}
$target = Join-Path $directory 'jellybox-local.rpi-imager-manifest'
[IO.File]::WriteAllText($target, ($manifest | ConvertTo-Json -Depth 10) + "`n", [Text.UTF8Encoding]::new($false))
Write-Output "Imager-Manifest erstellt: $target"
Write-Output 'Noch keine Speicherkarte beschrieben. Manifest mit Raspberry Pi Imager 2.x oeffnen.'
