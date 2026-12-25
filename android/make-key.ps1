# Makes the key that signs release builds. Run it once, then back up the folder it prints.
param(
    [string]$Folder = (Join-Path $env:USERPROFILE '.soulgem'),
    [string]$JavaHome = $(if ($env:JAVA_HOME) { $env:JAVA_HOME } else { 'C:\Program Files\Android\Android Studio\jbr' }),
    [securestring]$Password
)
$ErrorActionPreference = 'Stop'

$key = Join-Path $Folder 'release.jks'
$settings = Join-Path $Folder 'signing.properties'
if ((Test-Path $key) -or (Test-Path $settings)) { throw "There is already a key in $Folder. Phones only accept updates signed with the same key, so it was left alone." }
$keytool = Join-Path $JavaHome 'bin\keytool.exe'
if (-not (Test-Path $keytool)) { throw "keytool was not found at $keytool. Pass -JavaHome with the folder of a JDK." }

function ConvertTo-Text([securestring]$secret) { (New-Object System.Net.NetworkCredential('', $secret)).Password }
if ($Password) { $plain = ConvertTo-Text $Password }
else {
    $plain = ConvertTo-Text (Read-Host 'Choose a password for the key' -AsSecureString)
    if ($plain -cne (ConvertTo-Text (Read-Host 'Type it again' -AsSecureString))) { throw 'The passwords differ. Nothing was made.' }
}
if ($plain -cnotmatch '^[!-~]{6,}$') { throw 'Use at least 6 characters: English letters, digits and signs, without spaces.' }

New-Item -ItemType Directory -Force $Folder | Out-Null
$env:SOULGEM_KEY_PASSWORD = $plain
try {
    # keytool reports progress on stderr, which must not count as a failure here.
    $ErrorActionPreference = 'Continue'
    & $keytool -genkeypair -keystore $key -storetype PKCS12 -alias soulgem -keyalg RSA -keysize 4096 -validity 10950 -dname 'CN=Soulgem' -storepass:env SOULGEM_KEY_PASSWORD
    $code = $LASTEXITCODE
} finally {
    $ErrorActionPreference = 'Stop'
    Remove-Item Env:SOULGEM_KEY_PASSWORD
}
if ($code -ne 0 -or -not (Test-Path $key)) { throw 'keytool could not make the key.' }

$lines = "storeFile=release.jks`nkeyAlias=soulgem`npassword=$($plain.Replace('\', '\\'))`n"
[IO.File]::WriteAllText($settings, $lines)
Write-Host "Made the key in $Folder"
Write-Host 'Back up that folder somewhere private. Without it you cannot update an installed Soulgem.'
