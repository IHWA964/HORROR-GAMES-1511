# 물 반 컵 - 개발용 자동 점검 도구
# 하는 일: 1) 코드 모양 검사(cargo fmt --check)  2) 실수 검사(cargo clippy)  3) 단위 테스트(cargo test)
# 실행 방법: tools 폴더의 check.ps1을 우클릭 > "PowerShell에서 실행"
#           또는 PowerShell에서: powershell -ExecutionPolicy Bypass -File tools\check.ps1
# 주의: 이 파일은 UTF-8 with BOM으로 저장해야 한글이 깨지지 않습니다. 컴파일 확인 안 됨.

[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Show-Header([string]$text) {
    Write-Host ""
    Write-Host ("=" * 60) -ForegroundColor Cyan
    Write-Host $text -ForegroundColor Cyan
    Write-Host ("=" * 60) -ForegroundColor Cyan
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "[오류] cargo 명령을 찾지 못했습니다. Rust가 설치되어 있는지 확인하세요 (https://rustup.rs)." -ForegroundColor Red
    Read-Host "엔터를 누르면 닫힙니다"
    exit 1
}

$steps = @(
    @{ Name = '1. 코드 모양 검사 (cargo fmt --check)'; Args = @('fmt', '--check') },
    @{ Name = '2. 실수 검사 (cargo clippy)';           Args = @('clippy') },
    @{ Name = '3. 단위 테스트 (cargo test)';           Args = @('test') }
)

$summary = @()
$locations = @()

foreach ($st in $steps) {
    Show-Header $st.Name
    $lines = @(& cargo $st.Args 2>&1 | ForEach-Object { "$_" })
    $code = $LASTEXITCODE
    $lines | ForEach-Object { Write-Host $_ }

    $ok = ($code -eq 0)
    $warnCount = @($lines | Where-Object { $_ -match '^warning:' }).Count
    $state = if ($ok) { '통과' } else { '실패' }
    $summary += [pscustomobject]@{ 단계 = $st.Name; 결과 = $state; 경고 = $warnCount }

    if (-not $ok) {
        $found = $lines | Where-Object { $_ -match '-->\s+\S+:\d+' -or $_ -match 'Diff in .+ at line \d+' }
        foreach ($f in $found) { $locations += ($st.Name + ' : ' + $f.Trim()) }
    }
}

Show-Header '결과 요약'
$summary | Format-Table -AutoSize | Out-String | Write-Host

$allOk = @($summary | Where-Object { $_.결과 -eq '실패' }).Count -eq 0
if ($allOk) {
    Write-Host "모두 통과했습니다. 경고가 있으면 위 '경고' 칸의 숫자만큼 줄을 확인해 보세요." -ForegroundColor Green
} else {
    Write-Host "실패한 곳이 있습니다. 아래 순서로 AI에게 보내세요." -ForegroundColor Yellow
    Write-Host "  1) 이 창에서 '실패'가 난 단계의 빨간 글자와 그 아래 내용을 전부 복사합니다."
    Write-Host "  2) 아래 '파일과 줄 번호' 목록도 함께 복사합니다."
    Write-Host "  3) AI에게 '이 오류를 고쳐 줘' 라고 쓰고 1)과 2)를 붙여 넣습니다."
    Write-Host ""
    Write-Host "파일과 줄 번호:" -ForegroundColor Yellow
    if ($locations.Count -eq 0) {
        Write-Host "  (줄 번호를 찾지 못했습니다. 위 전체 출력을 복사해 주세요.)"
    } else {
        $locations | ForEach-Object { Write-Host "  $_" }
    }
}

Write-Host ""
Read-Host "엔터를 누르면 닫힙니다"