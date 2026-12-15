# Runs every test group one at a time with live output, timings and a summary.
# Everything shown is also saved to test-results.txt.
Set-Location (Split-Path $PSScriptRoot -Parent)
$log = 'test-results.txt'
function Say([string]$text, [string]$colour = 'Gray') {
    Write-Host $text -ForegroundColor $colour
    Add-Content -Path $log -Value $text -Encoding UTF8
}
function Run([string]$cmd) {
    cmd /c "$cmd 2>&1" | ForEach-Object { Write-Host $_; Add-Content -Path $log -Value $_ -Encoding UTF8 }
    return $LASTEXITCODE
}
"Test run started $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') on $env:COMPUTERNAME" | Set-Content -Path $log -Encoding UTF8
$all = [Diagnostics.Stopwatch]::StartNew()

Say "=== Building the tests (a minute or two after an update, seconds otherwise) ===" Cyan
if ((Run 'cargo build --release --tests --lib') -ne 0) {
    Say "BUILD FAILED: see above." Red
    exit 1
}

# Every test file in tests/, and the library's own tests. (Until 14 Dec this
# was a list of seven groups out of 26, and it said ALL PASSED for those
# seven: the code review.) The descriptions and times below are for the
# ones known; the rest say "see the clock".
$known = @{
    'reference'    = @('locked realistic models', 'about 10 seconds');
    'generator'    = @('planet generator', 'a few seconds');
    'world'        = @('world store, mining and saves', 'a few seconds');
    'sandbox'      = @('falling sand, heat, reactions', 'a few seconds');
    'bodies'       = @('loose rock and wrecks', 'a few seconds');
    'chemistry'    = @('elements and phase changes', 'a few seconds');
    'swarm'        = @('drones, economy, tutorials', 'about a minute');
    'specialists'  = @('sappers, tunnelers, heat sinks, the fuser', 'several minutes');
    'heat'         = @('heat on many threads, lava worlds', 'several minutes');
    'sapper_blast' = @('blasts, craters, books', 'about 4 minutes');
    'saves'        = @('saving and loading', 'about 15 seconds')
}
$groups = @(@{ name = '--lib'; what = "the library's own tests"; est = 'about 15 seconds' })
foreach ($f in (Get-ChildItem tests -Filter *.rs | Sort-Object Name)) {
    $n = $f.BaseName
    if ($known.ContainsKey($n)) {
        $groups += @{ name = $n; what = $known[$n][0]; est = $known[$n][1] }
    } else {
        $groups += @{ name = $n; what = $n; est = 'see the clock' }
    }
}
$results = @()
foreach ($g in $groups) {
    Say ""
    Say ("=== {0}: {1} (expect {2}) ===" -f $g.name, $g.what, $g.est) Cyan
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $target = if ($g.name -eq '--lib') { '--lib' } else { "--test $($g.name)" }
    $code = Run "cargo test --release $target -- --nocapture"
    $secs = $sw.Elapsed.TotalSeconds
    $ok = ($code -eq 0)
    $results += [pscustomobject]@{ Group = $g.name; Result = $(if ($ok) { 'passed' } else { 'FAILED' }); Seconds = [math]::Round($secs) }
    Say ("--- {0} {1} in {2:N0} s" -f $g.name, $(if ($ok) { 'passed' } else { 'FAILED' }), $secs) $(if ($ok) { 'Green' } else { 'Red' })
}

Say ""
Say "=== Summary ===" Cyan
foreach ($r in $results) {
    Say ("  {0,-10} {1,-7} {2,5} s" -f $r.Group, $r.Result, $r.Seconds) $(if ($r.Result -eq 'passed') { 'Green' } else { 'Red' })
}
$failed = @($results | Where-Object { $_.Result -ne 'passed' }).Count
Say ("Total time {0:N0} s. {1}" -f $all.Elapsed.TotalSeconds, $(if ($failed -eq 0) { 'ALL PASSED' } else { "$failed group(s) FAILED" })) $(if ($failed -eq 0) { 'Green' } else { 'Red' })
Say "Results saved to test-results.txt"
exit $failed
