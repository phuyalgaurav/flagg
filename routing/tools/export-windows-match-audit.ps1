#Requires -Version 5.1
[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string] $ProcessName,
    [Parameter(Mandatory)] [ipaddress] $DeviceIp,
    [Parameter(Mandatory)] [datetimeoffset] $Start,
    [Parameter(Mandatory)] [datetimeoffset] $End,
    [Parameter(Mandatory)] [string] $Output
)

$ErrorActionPreference = 'Stop'
if ([IO.Path]::GetFileName($ProcessName) -ne $ProcessName -or $ProcessName -notlike '*.exe') {
    throw 'Specify the verified game executable filename.'
}
if ($DeviceIp.AddressFamily -ne [Net.Sockets.AddressFamily]::InterNetwork -or
    $End -le $Start -or ($End - $Start).TotalHours -gt 2 -or $End -gt [datetimeoffset]::UtcNow) {
    throw 'Use an IPv4 QA device address and a completed capture window of at most two hours.'
}
if (Test-Path -LiteralPath $Output) {
    throw 'Choose a new output filename.'
}

$filter = @{
    LogName = 'Security'
    Id = 5156
    StartTime = $Start.LocalDateTime
    EndTime = $End.LocalDateTime
}
$fieldNames = @('Application', 'SourceAddress', 'SourcePort', 'DestAddress', 'DestPort', 'Protocol')
$records = @(Get-WinEvent -FilterHashtable $filter -MaxEvents 25001)
if ($records.Count -gt 25000) {
    throw 'The audit query exceeded 25,000 events. Narrow the capture window and retry.'
}

$document = [xml] '<Events />'
foreach ($record in $records) {
    $eventXml = [xml] $record.ToXml()
    $fields = @{}
    foreach ($item in $eventXml.Event.EventData.Data) {
        if ($item.Name -in $fieldNames) {
            $fields[$item.Name] = $item.InnerText
        }
    }
    if ($fields.Count -ne $fieldNames.Count -or $fields.Protocol -notin @('6', '17')) {
        continue
    }
    $filename = [IO.Path]::GetFileName($fields.Application)
    if ($filename -ine $ProcessName) {
        continue
    }

    $source = $null
    $destination = $null
    if (-not [ipaddress]::TryParse($fields.SourceAddress, [ref] $source) -or
        -not [ipaddress]::TryParse($fields.DestAddress, [ref] $destination)) {
        continue
    }
    if ($source.IsIPv4MappedToIPv6) { $source = $source.MapToIPv4() }
    if ($destination.IsIPv4MappedToIPv6) { $destination = $destination.MapToIPv4() }
    if (-not $source.Equals($DeviceIp) -or $destination.AddressFamily -ne $DeviceIp.AddressFamily) {
        continue
    }

    $fields.Application = $filename
    $fields.SourceAddress = $source.ToString()
    $fields.DestAddress = $destination.ToString()
    $entry = $document.CreateElement('Event')
    $system = $document.CreateElement('System')
    $id = $document.CreateElement('EventID')
    $id.InnerText = '5156'
    $null = $system.AppendChild($id)
    $null = $entry.AppendChild($system)
    $data = $document.CreateElement('EventData')
    foreach ($name in $fieldNames) {
        $element = $document.CreateElement('Data')
        $element.SetAttribute('Name', $name)
        $element.InnerText = $fields[$name]
        $null = $data.AppendChild($element)
    }
    $null = $entry.AppendChild($data)
    $null = $document.DocumentElement.AppendChild($entry)
}
if (-not $document.DocumentElement.HasChildNodes) {
    throw 'No matching game connections in the capture window. Check the filename, IP and WFP audit logs.'
}
if ([Text.Encoding]::UTF8.GetByteCount($document.OuterXml) -gt 16MB) {
    throw 'The match-specific audit export exceeds 16 MiB.'
}

$absoluteOutput = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output)
$stream = [IO.File]::Open($absoluteOutput, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write)
try {
    $document.Save($stream)
} finally {
    $stream.Dispose()
}
