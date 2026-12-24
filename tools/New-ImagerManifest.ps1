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
if ($info.git_commit -notmatch '^[0-9a-f]{40}$') {
    throw 'Invalid source commit in build-info.json.'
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
$osName = "JellyBox $($info.project_version) - $label (ARM64)"
$imageUri = [System.UriBuilder]::new()
$imageUri.Scheme = 'file'
$imageUri.Host = ''
$imageUri.Port = -1
$imageUri.Path = $image
$manifest = @{
    imager = @{
        default_os = $osName
        devices = @(@{
            name = 'Raspberry Pi 4'
            description = 'Raspberry Pi 4 Model B, 400, and Compute Module 4 / 4S'
            icon = 'https://downloads.raspberrypi.com/imager/icons/RPi_4.png'
            tags = @('pi4-64bit', 'pi4-32bit')
            matching_type = 'inclusive'
            default = $false
            capabilities = @()
        })
    }
    os_list = @(@{
        name = $osName
        description = $description
        icon = "https://raw.githubusercontent.com/know-how-schmiede/JellyBox/$($info.git_commit)/assets/jellybox-logo.png"
        devices = @('pi4-64bit')
        architecture = 'armv8'
        capabilities = @()
        url = $imageUri.Uri.AbsoluteUri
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
Write-Output 'Den JellyBox-Eintrag verwenden; nicht erneut ueber Eigenes Image die .img.xz waehlen.'
if (($info.PSObject.Properties.Name -contains 'image_user') -and $info.image_user.name -eq 'jellybox') {
    Write-Output 'App-Nutzer jellybox ist fest eingerichtet. Ohne Anpassung sind keine Benutzerdaten noetig.'
    Write-Output 'Optionale Imager-Benutzerdaten gelten fuer einen getrennten Wartungsnutzer. Nicht jellybox oder root waehlen.'
} else {
    Write-Output 'Einen normalen Benutzer (z.B. pi) einrichten. root ist kein JellyBox-Anmeldebenutzer.'
}
