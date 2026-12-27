param([string]$Tools,[string]$Output)
$ErrorActionPreference='Stop'
$PSNativeCommandUseErrorActionPreference=$true
$bin=(Resolve-Path "$Tools/jdk-17*/bin").Path
$bt="$Tools/android-15"
$jar="$Tools/android-35/android.jar"
$w="$Tools/life-build"
New-Item -ItemType Directory -Force "$w/classes","$w/dex" | Out-Null
$env:PATH="$bin;$env:PATH"
& "$bt/aapt2.exe" compile --dir "$PSScriptRoot/res" -o "$w/res.zip"
& "$bt/aapt2.exe" link -o "$w/base.zip" -I $jar --manifest "$PSScriptRoot/AndroidManifest.xml" --java $w "$w/res.zip"
$files=(Get-ChildItem "$PSScriptRoot/*.java").FullName
& "$bin/javac.exe" -encoding UTF-8 --release 8 -classpath $jar -d "$w/classes" "$w/ray/smooth/life/R.java" $files
& "$bin/jar.exe" cf "$w/all.jar" -C "$w/classes" .
& "$bin/java.exe" -cp "$bt/lib/d8.jar" com.android.tools.r8.D8 --min-api 29 --lib $jar --output "$w/dex" "$w/all.jar"
& "$bin/jar.exe" uf "$w/base.zip" -C "$w/dex" classes.dex
& "$bt/zipalign.exe" -f 4 "$w/base.zip" "$w/aligned.apk"
$ks="$Tools/life-signing.p12"
$pw="$Tools/life-signing.pass"
if(!(Test-Path $ks)){
    $env:LIFE_BUILD_PASS=[Convert]::ToBase64String([Security.Cryptography.RandomNumberGenerator]::GetBytes(32))
    [IO.File]::WriteAllText($pw,$env:LIFE_BUILD_PASS)
    & "$bin/keytool.exe" -genkeypair -alias life -keystore $ks -storepass:env LIFE_BUILD_PASS -keyalg RSA -keysize 3072 -validity 9000 -dname 'CN=Smooth Life'
}
$env:LIFE_BUILD_PASS=[IO.File]::ReadAllText($pw)
try {
    & "$bin/java.exe" -jar "$bt/lib/apksigner.jar" sign --ks $ks --ks-pass env:LIFE_BUILD_PASS --v4-signing-enabled false --out $Output "$w/aligned.apk"
    & "$bin/java.exe" -jar "$bt/lib/apksigner.jar" verify --verbose $Output
} finally {Remove-Item Env:LIFE_BUILD_PASS -ErrorAction SilentlyContinue}
