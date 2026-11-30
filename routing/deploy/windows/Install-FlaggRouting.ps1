#Requires -Version 5.1
#Requires -RunAsAdministrator
[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string] $AuthorityPublicKey,
    [Parameter(Mandatory)] [ValidateSet('counter-strike-2','dota-2','apex-legends','destiny-2')] [string] $Game,
    [Parameter(Mandatory)] [string] $GameExecutable,
    [string] $PlayerAccount = [Security.Principal.WindowsIdentity]::GetCurrent().Name,
    [string] $ServiceBinary = (Join-Path $PSScriptRoot 'flagg-windows-routing.exe')
)

$ErrorActionPreference = 'Stop'
$serviceName = 'FlaggRoutingService'
$install = Join-Path $env:ProgramFiles 'FlaggRouting'
$expectedName = @{
    'counter-strike-2' = 'cs2.exe'
    'dota-2' = 'dota2.exe'
    'apex-legends' = 'r5apex.exe'
    'destiny-2' = 'destiny2.exe'
}[$Game]
$authority = [Convert]::FromBase64String($AuthorityPublicKey)
if ($authority.Length -ne 32 -or [Convert]::ToBase64String($authority) -cne $AuthorityPublicKey) {
    throw 'Use the verified Ed25519 public key for the Flagg relay authority.'
}
$gameImage = Get-Item -LiteralPath $GameExecutable
if ($gameImage.PSIsContainer -or $gameImage.Name -ine $expectedName -or $gameImage.FullName.StartsWith('\\')) {
    throw "Select the installed $expectedName on a local drive."
}
$ownerSid = ([Security.Principal.NTAccount] $PlayerAccount).Translate(
    [Security.Principal.SecurityIdentifier]
)
if (-not $ownerSid.Value.StartsWith('S-1-5-21-')) {
    throw 'Select the individual Windows account that runs the game and Flagg Desktop.'
}
if (Get-Service -Name $serviceName -ErrorAction SilentlyContinue) {
    throw 'A Flagg Routing Service is already installed.'
}
if (Test-Path -LiteralPath $install) {
    throw 'A previous Flagg Routing installation exists. Move its protected directory aside before reinstalling.'
}
$serviceSource = Get-Item -LiteralPath $ServiceBinary
if ($serviceSource.PSIsContainer) { throw 'Select the Flagg Routing Service executable.' }

$stage = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
$created = $false
try {
    $null = New-Item -Path $stage -ItemType Directory
    $archive = Join-Path $stage 'WinDivert.zip'
    Invoke-WebRequest -UseBasicParsing -Uri 'https://github.com/basil00/WinDivert/releases/download/v2.2.2/WinDivert-2.2.2-A.zip' -OutFile $archive
    if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ine '63cb41763bb4b20f600b6de04e991a9c2be73279e317d4d82f237b150c5f3f15') {
        throw 'The downloaded WinDivert archive did not match the Flagg driver pin.'
    }
    Expand-Archive -LiteralPath $archive -DestinationPath $stage
    $root = Join-Path $stage 'WinDivert-2.2.2-A'
    $driver = Join-Path $root 'x64\WinDivert64.sys'
    if ((Get-AuthenticodeSignature -LiteralPath $driver).Status -ne 'Valid') {
        throw 'Windows did not accept the WinDivert driver signature.'
    }

    $null = New-Item -Path $install -ItemType Directory
    # Private service state and configuration are controlled by Windows
    # administrators and LocalSystem. The selected player uses the pipe.
    $acl = [Security.AccessControl.DirectorySecurity]::new()
    $acl.SetAccessRuleProtection($true, $false)
    foreach ($sid in @('S-1-5-18', 'S-1-5-32-544')) {
        $identity = [Security.Principal.SecurityIdentifier]::new($sid)
        $rule = [Security.AccessControl.FileSystemAccessRule]::new(
            $identity, 'FullControl', 'ContainerInherit,ObjectInherit', 'None', 'Allow'
        )
        $acl.AddAccessRule($rule)
    }
    Set-Acl -LiteralPath $install -AclObject $acl
    $null = New-Item -Path (Join-Path $install 'state') -ItemType Directory
    Copy-Item -LiteralPath $driver, (Join-Path $root 'x64\WinDivert.dll'), (Join-Path $root 'LICENSE') -Destination $install
    $binary = Join-Path $install 'flagg-windows-routing.exe'
    Copy-Item -LiteralPath $serviceSource.FullName -Destination $binary
    $config = @{
        ownerSid = $ownerSid.Value
        authorityKey = $AuthorityPublicKey
        games = @{ $Game = $gameImage.FullName }
    } | ConvertTo-Json -Depth 4
    [IO.File]::WriteAllText((Join-Path $install 'routing.json'), $config, [Text.UTF8Encoding]::new($false))
    & $binary -check-driver
    if ($LASTEXITCODE -ne 0) { throw 'The installed signed driver did not load.' }

    $null = New-Service -Name $serviceName -BinaryPathName ('"{0}"' -f $binary) -DisplayName 'Flagg Routing Service' -StartupType Automatic
    $created = $true
    Start-Service -Name $serviceName
    (Get-Service -Name $serviceName).WaitForStatus('Running', [TimeSpan]::FromSeconds(15))
    Write-Output 'Flagg Routing Service is running. Sign out and back in to Flagg Desktop to enroll its device key.'
}
catch {
    if ($created) {
        Stop-Service -Name $serviceName -ErrorAction SilentlyContinue
        & sc.exe delete $serviceName | Out-Null
    }
    if (Test-Path -LiteralPath $install) {
        Write-Warning "Install files remain in $install for diagnosis."
    }
    throw
}
finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
}
