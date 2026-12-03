param(
    [string]$Configuration = 'Release',
    [ValidateSet('x64')]
    [string]$Platform = 'x64',
    [string]$Version = '',
    [switch]$SkipTests,
    [switch]$SkipNative
)

$ErrorActionPreference = 'Stop'

$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$csproj = Join-Path $repo 'HdrImageViewer.csproj'
$testProject = Join-Path $repo 'tests\HdrImageViewer.Tests\HdrImageViewer.Tests.csproj'
$artifactsDir = Join-Path $repo 'artifacts'
$portableDir = Join-Path $artifactsDir 'portable'
$platformDirName = "win-$Platform"
$currentDir = Join-Path $portableDir $platformDirName
$stageDir = Join-Path $portableDir ".publish-$([Guid]::NewGuid().ToString('N'))"
$publishDir = Join-Path $stageDir $platformDirName
$versionPattern = '[0-9]+\.[0-9]+\.[0-9]+(?:\.[0-9]+)?'

if ([string]::IsNullOrWhiteSpace($Version)) {
    [xml]$project = Get-Content -Raw -Path $csproj
    $Version = $project.SelectSingleNode('//PropertyGroup[Product="HDR Image Viewer+"]/Version').InnerText
}

if ($Version -notmatch "^$versionPattern\z") {
    throw 'Expected a numeric Plus release version, for example 1.0.2.'
}

function Assert-RegularDirectory([string]$Path) {
    $item = Get-Item -LiteralPath $Path -Force
    if (!$item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        $item.FullName -ne [IO.Path]::GetFullPath($Path)) {
        throw "Expected a regular directory at '$Path'."
    }
}

function Test-ZipContainsDirectory([string]$ZipPath, [string]$Directory) {
    $archive = [IO.Compression.ZipFile]::OpenRead($ZipPath)
    try {
        $entries = @{}
        foreach ($entry in $archive.Entries) {
            $entries[$entry.FullName.Replace('\', '/')] = $entry
        }
        foreach ($file in Get-ChildItem -LiteralPath $Directory -Recurse -Force -File) {
            $relativePath = $file.FullName.Substring($Directory.Length + 1).Replace('\', '/')
            $entry = $entries[$relativePath]
            if ($null -eq $entry -or $entry.Length -ne $file.Length) { return $false }
            $stream = $entry.Open()
            try {
                if ((Get-FileHash -InputStream $stream).Hash -ne (Get-FileHash -LiteralPath $file.FullName).Hash) {
                    return $false
                }
            }
            finally {
                $stream.Dispose()
            }
        }
        return $true
    }
    finally {
        $archive.Dispose()
    }
}

function New-PortableZip([string]$Directory, [string]$ZipPath) {
    [IO.Compression.ZipFile]::CreateFromDirectory($Directory, $ZipPath)
    $hash = (Get-FileHash -LiteralPath $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $(Split-Path $ZipPath -Leaf)" | Set-Content -LiteralPath "$ZipPath.sha256" -Encoding ascii
}

function Save-PreviousPortableZip([string]$PreviousVersion, [string]$ReplacementZip) {
    $archiveName = "HDRImageViewerPlus-$PreviousVersion-win-$Platform-portable.zip"
    $archivePath = Join-Path $artifactsDir $archiveName
    $zipToCheck = if ($ReplacementZip) { $ReplacementZip } else { $archivePath }
    if (Test-Path -LiteralPath $zipToCheck) {
        try {
            if (Test-ZipContainsDirectory $zipToCheck $currentDir) { return }
        }
        catch {
            Write-Warning "Could not read '$zipToCheck'. Saving a new archive of the existing files."
        }
        $archiveName = "HDRImageViewerPlus-$PreviousVersion-win-$Platform-portable-$(Get-Date -Format 'yyyyMMdd-HHmmssfff').zip"
        $archivePath = Join-Path $artifactsDir $archiveName
    }
    $stagedArchive = Join-Path $stageDir $archiveName
    New-PortableZip $currentDir $stagedArchive
    Move-Item -LiteralPath $stagedArchive -Destination $archivePath
    Move-Item -LiteralPath "$stagedArchive.sha256" -Destination "$archivePath.sha256"
}

Add-Type -AssemblyName System.IO.Compression.FileSystem
New-Item -ItemType Directory -Force -Path $artifactsDir | Out-Null
Assert-RegularDirectory $artifactsDir
New-Item -ItemType Directory -Force -Path $portableDir | Out-Null
Assert-RegularDirectory $portableDir
$publishLock = [IO.File]::Open((Join-Path $portableDir '.publish.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
Push-Location $repo
try {
    New-Item -ItemType Directory -Path $stageDir | Out-Null
    Write-Host "== Restore =="
    dotnet restore $csproj -p:Platform=$Platform -p:PortableBuild=true
    if ($LASTEXITCODE -ne 0) { throw "dotnet restore failed (exit $LASTEXITCODE)" }

    if (-not $SkipTests) {
        Write-Host ''
        Write-Host '== Test =='
        dotnet test $testProject -c $Configuration --nologo
        if ($LASTEXITCODE -ne 0) { throw "dotnet test failed (exit $LASTEXITCODE)" }
    }

    if (-not $SkipNative) {
        Write-Host ''
        Write-Host '== Native bridge =='
        & (Join-Path $PSScriptRoot 'build-native.ps1') -Platforms @($Platform) -Configuration $Configuration
        if ($LASTEXITCODE -ne 0) { throw "native build failed (exit $LASTEXITCODE)" }
    }

    Write-Host ''
    Write-Host '== Publish portable =='
    # Pass the version through so the published exe's assembly/file version
    # matches the zip name even when the tag and csproj <Version> diverge.
    dotnet publish $csproj `
        -c $Configuration `
        -r "win-$Platform" `
        -p:Platform=$Platform `
        -p:PortableBuild=true `
        -p:Version=$Version `
        -p:PublishDir="$publishDir\" `
        --nologo
    if ($LASTEXITCODE -ne 0) { throw "dotnet publish failed (exit $LASTEXITCODE)" }

    $exe = Join-Path $publishDir 'HdrImageViewer.exe'
    if (-not (Test-Path $exe)) {
        throw "Portable publish did not produce HdrImageViewer.exe: $exe"
    }

    $requiredRuntimeFiles = @(
        'App.xbf',
        'MainWindow.xbf',
        'HdrImageViewer.pri',
        'Pages\HomePage.xbf',
        'Pages\SettingsPage.xbf',
        'Assets\AppIcon.ico'
    )
    $missingRuntimeFiles = $requiredRuntimeFiles |
        Where-Object { -not (Test-Path -LiteralPath (Join-Path $publishDir $_)) }
    if ($missingRuntimeFiles) {
        throw "Portable publish is missing WinUI runtime resources: $($missingRuntimeFiles -join ', ')"
    }

    Copy-Item -LiteralPath (Join-Path $repo 'README.md') -Destination (Join-Path $publishDir 'README.md') -Force
    Copy-Item -LiteralPath (Join-Path $repo 'LICENSE') -Destination (Join-Path $publishDir 'LICENSE') -Force
    Copy-Item -LiteralPath (Join-Path $repo 'THIRD_PARTY_NOTICES.md') -Destination (Join-Path $publishDir 'THIRD_PARTY_NOTICES.md') -Force

    $zipName = "HDRImageViewerPlus-$Version-win-$Platform-portable.zip"
    $stagedZip = Join-Path $stageDir $zipName
    New-PortableZip $publishDir $stagedZip

    # Keep the expanded copy available until the new build and the previous ZIP are ready.
    $previousDir = $null
    $replaceCurrent = $true
    Assert-RegularDirectory $stageDir
    Assert-RegularDirectory $publishDir
    if (Test-Path -LiteralPath $currentDir) {
        Assert-RegularDirectory $currentDir
        $dll = Get-Item -LiteralPath (Join-Path $currentDir 'HdrImageViewer.dll')
        if ($dll.VersionInfo.ProductVersion -notmatch "^($versionPattern)(?:\+.+)?\z") {
            throw "Could not identify the installed portable version in '$currentDir'."
        }
        $currentVersion = $Matches[1]
        if ([version]$currentVersion -gt [version]$Version) {
            $replaceCurrent = $false
        }
        else {
            $replacementZip = if ($currentVersion -eq $Version) { $stagedZip }
            Save-PreviousPortableZip $currentVersion $replacementZip
            $previousDir = Join-Path $stageDir 'previous'
            [IO.Directory]::Move($currentDir, $previousDir)
        }
    }
    try {
        if ($replaceCurrent) {
            [IO.Directory]::Move($publishDir, $currentDir)
        }
    }
    catch {
        if ($null -ne $previousDir -and !(Test-Path -LiteralPath $currentDir)) {
            [IO.Directory]::Move($previousDir, $currentDir)
        }
        throw
    }

    $zip = Join-Path $artifactsDir $zipName
    Move-Item -LiteralPath $stagedZip -Destination $zip -Force
    Move-Item -LiteralPath "$stagedZip.sha256" -Destination "$zip.sha256" -Force

    $zipSize = [math]::Round((Get-Item $zip).Length / 1MB, 1)
    Write-Host ''
    Write-Host "Portable zip: $zip"
    Write-Host "Latest portable files: $currentDir"
    Write-Host "Size: $zipSize MB"

    if ($env:GITHUB_OUTPUT) {
        "zip_path=$zip" | Out-File -FilePath $env:GITHUB_OUTPUT -Append -Encoding utf8
        "zip_name=$(Split-Path $zip -Leaf)" | Out-File -FilePath $env:GITHUB_OUTPUT -Append -Encoding utf8
    }
}
finally {
    Pop-Location
    $publishLock.Dispose()
    if (Test-Path -LiteralPath $stageDir) {
        Assert-RegularDirectory $stageDir
        Remove-Item -LiteralPath $stageDir -Recurse -Force
    }
}
