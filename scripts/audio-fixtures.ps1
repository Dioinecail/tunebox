$ErrorActionPreference = 'Stop'
$out = Join-Path $PSScriptRoot '../src-tauri/target/fixtures'
New-Item -ItemType Directory -Force $out | Out-Null
$formats = @{
    'tone.mp3' = 'libmp3lame'
    'tone.flac' = 'flac'
    'aac.m4a' = 'aac'
    'tone.ogg' = 'libvorbis'
    'tone.wav' = 'pcm_s16le'
    'alac.m4a' = 'alac'
}
foreach ($entry in $formats.GetEnumerator()) {
    $file = Join-Path $out $entry.Key
    ffmpeg -loglevel error -y -f lavfi -i 'sine=frequency=440:sample_rate=44100:duration=1' `
        -f lavfi -i 'sine=frequency=660:sample_rate=44100:duration=2' `
        -filter_complex '[0:a][1:a]concat=n=2:v=0:a=1' -ac 2 -c:a $entry.Value $file
    if ($LASTEXITCODE) { throw "Could not generate $file" }
}
