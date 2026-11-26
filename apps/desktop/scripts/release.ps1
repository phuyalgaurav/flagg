#Requires -Version 7.0
[CmdletBinding(SupportsShouldProcess)]
param()

$ErrorActionPreference = 'Stop'
# Handle native exit codes ourselves, including expected nonzero results.
$PSNativeCommandUseErrorActionPreference = $false

$desktop = Split-Path -Parent $PSScriptRoot
$git = (Get-Command git -CommandType Application).Source
$root = & $git -C $desktop rev-parse --show-toplevel
if ($LASTEXITCODE -ne 0) {
    throw 'Run this command from a Git checkout of the Flagg monorepo.'
}

function Invoke-ReleaseGit {
    param([string[]] $GitArguments)

    & $git --no-optional-locks --no-replace-objects -C $root @GitArguments
    if ($LASTEXITCODE -ne 0) {
        throw "git $($GitArguments -join ' ') failed (exit $LASTEXITCODE). See Git's output above."
    }
}

function Assert-CleanWorktree {
    $changes = @(Invoke-ReleaseGit @('status', '--porcelain=v1', '--untracked-files=all', '--ignore-submodules=none'))
    if ($changes.Count -ne 0) {
        throw 'The worktree is not clean. Commit or remove local changes, then try again.'
    }
}

function Get-OriginDefaultTip {
    # Read the branch and tip directly from origin in one advertisement. Unlike
    # a normal git fetch, this does not update local refs or FETCH_HEAD.
    $branch = $null
    $commit = $null
    foreach ($line in (Invoke-ReleaseGit @('ls-remote', '--symref', 'origin', 'HEAD'))) {
        if ($line -cmatch '\Aref: (refs/heads/[^\t]+)\tHEAD\z') {
            $branch = $Matches[1]
        }
        elseif ($line -cmatch '\A([0-9a-f]{40}(?:[0-9a-f]{24})?)\tHEAD\z') {
            $commit = $Matches[1]
        }
    }
    if (-not $branch -or -not $commit) {
        throw 'Could not determine the default branch and tip from origin HEAD. Check that origin has a default branch with a commit.'
    }
    return @{ Branch = $branch; Commit = $commit }
}

Assert-CleanWorktree
$head = Invoke-ReleaseGit @('rev-parse', '--verify', 'HEAD^{commit}')
$fetchUrl = Invoke-ReleaseGit @('remote', 'get-url', 'origin')
$pushUrls = @(Invoke-ReleaseGit @('remote', 'get-url', '--push', '--all', 'origin'))
if ($pushUrls.Count -ne 1 -or $pushUrls[0] -cne $fetchUrl) {
    throw 'Origin must have one push URL matching its fetch URL so the tag goes to the same repository that was validated.'
}

$tip = Get-OriginDefaultTip
if ($head -cne $tip.Commit) {
    throw "HEAD ($head) is not the current origin $($tip.Branch) tip ($($tip.Commit)). Check out that commit and try again."
}

# Cargo parses the manifest; verify that the manifest it reads matches HEAD
# even when an index flag makes Git status ignore worktree changes to it.
$manifest = 'apps/desktop/Cargo.toml'
$committedManifest = Invoke-ReleaseGit @('rev-parse', '--verify', "${head}:$manifest")
$worktreeManifest = Invoke-ReleaseGit @('hash-object', "--path=$manifest", '--', $manifest)
if ($committedManifest -cne $worktreeManifest) {
    throw "$manifest does not match HEAD. Restore the committed manifest before releasing."
}

$cargo = (Get-Command cargo -CommandType Application).Source
Push-Location -LiteralPath $desktop
try {
    $metadataJson = & $cargo +1.95.0 metadata --format-version 1 --no-deps --locked --manifest-path Cargo.toml
    if ($LASTEXITCODE -ne 0) {
        throw "cargo metadata failed (exit $LASTEXITCODE). Check the desktop Rust toolchain and committed Cargo.lock."
    }
    $metadata = ($metadataJson -join "`n") | ConvertFrom-Json
}
finally {
    Pop-Location
}

$packages = @($metadata.packages | Where-Object { $_.name -ceq 'flagg-desktop' })
if ($packages.Count -ne 1) {
    throw 'Expected exactly one flagg-desktop package in apps/desktop/Cargo.toml.'
}
$version = $packages[0].version

# Match the version format accepted by package-release.ps1.
$number = '(?:0|[1-9][0-9]*)'
$identifier = "(?:$number|[0-9A-Za-z-]*[A-Za-z-][0-9A-Za-z-]*)"
if ($version -cnotmatch "\A$number\.$number\.$number(?:-$identifier(?:\.$identifier)*)?\z") {
    throw 'The desktop version must be SemVer without build metadata (for example, 0.1.0-preview.1).'
}
$tag = "desktop-v$version"
$tagRef = "refs/tags/$tag"
$refspec = "${tagRef}:$tagRef"

& $git --no-optional-locks -C $root show-ref --verify --quiet $tagRef
if ($LASTEXITCODE -eq 0) {
    throw "Local tag $tag already exists. Inspect it with 'git show $tag'; this script will not replace it."
}
if ($LASTEXITCODE -ne 1) {
    throw "Could not check for the local tag $tag (git show-ref exit $LASTEXITCODE)."
}

$remoteTags = Invoke-ReleaseGit @('ls-remote', '--refs', '--tags', 'origin', $tagRef)
if ($remoteTags -clike "*`t$tagRef") {
    throw "Tag $tag already exists on origin. This script will not replace it."
}

if (-not $PSCmdlet.ShouldProcess("$tag at $head (origin $($tip.Branch))", 'Create annotated tag and push only that tag to origin')) {
    return
}

# Confirmation may have paused execution; recheck the commit before tagging.
Assert-CleanWorktree
$currentHead = Invoke-ReleaseGit @('rev-parse', '--verify', 'HEAD^{commit}')
$currentTip = Get-OriginDefaultTip
if ($currentHead -cne $head -or $currentTip.Commit -cne $head -or $currentTip.Branch -cne $tip.Branch) {
    throw 'HEAD or the origin default branch changed during validation. No tag was created; rerun from the current tip.'
}

Invoke-ReleaseGit @('tag', '--annotate', '--message', "Flagg Desktop v$version (Windows x64)", $tag, $head)
$pushArguments = @('-c', 'remote.origin.mirror=false', 'push', '--no-follow-tags', '--recurse-submodules=no', 'origin', $refspec)
& $git --no-replace-objects -C $root @pushArguments
if ($LASTEXITCODE -ne 0) {
    throw "Push failed (exit $LASTEXITCODE). Local tag $tag was kept. Check origin with 'git ls-remote --refs origin $tagRef'. If it is absent, reconfirm the tag points to the current default-branch tip and retry with 'git -c remote.origin.mirror=false push --no-follow-tags --recurse-submodules=no origin $refspec'. Do not force-push."
}

Write-Output "Pushed annotated tag $tag at $head to origin. The desktop release workflow will build the app and create a draft release."
