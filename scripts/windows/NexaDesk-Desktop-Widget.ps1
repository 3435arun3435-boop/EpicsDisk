#Requires -Version 5.0
<#
.SYNOPSIS
    NexaDesk Desktop Control Widget — floating Start / Stop panel.
.DESCRIPTION
    A small always-on-top WinForms window you can place anywhere on the
    desktop. Buttons delegate to the existing Start-NexaDesk-Gaming.ps1 /
    Stop-NexaDesk-Gaming.ps1 scripts that already exist in this repo.

    Double-click "NexaDesk Widget.lnk" on the desktop (created by
    Install-NexaDesk-Shortcuts.ps1) or run this script directly.
#>

Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing

# ── Resolve script directory ───────────────────────────────────────────────────
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path

# ── Color palette ──────────────────────────────────────────────────────────────
$ColorBg      = [System.Drawing.Color]::FromArgb(255, 18, 18, 24)      # near-black
$ColorCard    = [System.Drawing.Color]::FromArgb(255, 30, 30, 40)      # dark card
$ColorBorder  = [System.Drawing.Color]::FromArgb(255, 60, 60, 80)
$ColorStart   = [System.Drawing.Color]::FromArgb(255, 34, 197, 94)     # green
$ColorStop    = [System.Drawing.Color]::FromArgb(255, 239, 68, 68)     # red
$ColorText    = [System.Drawing.Color]::White
$ColorSubText = [System.Drawing.Color]::FromArgb(255, 160, 160, 180)
$ColorRunning = [System.Drawing.Color]::FromArgb(255, 34, 197, 94)
$ColorStopped = [System.Drawing.Color]::FromArgb(255, 239, 68, 68)
$ColorIdle    = [System.Drawing.Color]::FromArgb(255, 100, 100, 130)

# ── State tracking ─────────────────────────────────────────────────────────────
$script:NexaDeskProcess = $null
$script:IsRunning       = $false

function Get-NexaDeskStatus {
    # Check if Sunshine (the host server NexaDesk depends on) is running
    $sunshine = Get-Process -Name "sunshine" -ErrorAction SilentlyContinue
    $host_mgr  = Get-Process -Name "nexadesk-host-manager" -ErrorAction SilentlyContinue
    return ($null -ne $sunshine) -or ($null -ne $host_mgr)
}

function Start-NexaDesk {
    $startScript = Join-Path $ScriptDir "Start-NexaDesk-Gaming.ps1"
    if (Test-Path $startScript) {
        $script:NexaDeskProcess = Start-Process powershell.exe `
            -ArgumentList "-ExecutionPolicy Bypass -WindowStyle Hidden -File `"$startScript`"" `
            -PassThru
        return $true
    }
    # Fallback: just try to start Sunshine if present
    $sunshinePath = "$env:ProgramFiles\Sunshine\sunshine.exe"
    if (Test-Path $sunshinePath) {
        $script:NexaDeskProcess = Start-Process $sunshinePath -PassThru
        return $true
    }
    return $false
}

function Stop-NexaDesk {
    $stopScript = Join-Path $ScriptDir "Stop-NexaDesk-Gaming.ps1"
    if (Test-Path $stopScript) {
        Start-Process powershell.exe `
            -ArgumentList "-ExecutionPolicy Bypass -WindowStyle Hidden -File `"$stopScript`"" `
            -Wait
    } else {
        # Fallback: kill known processes
        @("sunshine","nexadesk-host-manager") | ForEach-Object {
            Stop-Process -Name $_ -Force -ErrorAction SilentlyContinue
        }
    }
    $script:NexaDeskProcess = $null
}

# ── Build the form ─────────────────────────────────────────────────────────────
$Form = New-Object System.Windows.Forms.Form
$Form.Text            = "NexaDesk"
$Form.FormBorderStyle = [System.Windows.Forms.FormBorderStyle]::None
$Form.BackColor       = $ColorBg
$Form.Width           = 220
$Form.Height          = 190
$Form.TopMost         = $true
$Form.StartPosition   = [System.Windows.Forms.FormStartPosition]::Manual
$Form.Location        = New-Object System.Drawing.Point(40, 200)
$Form.ShowInTaskbar   = $true
$Form.MinimizeBox     = $true
$Form.Opacity         = 0.96

# ── Rounded-corner effect (Windows 11 DWM) + native drag helper ───────────────
try {
    Add-Type @"
using System;
using System.Runtime.InteropServices;
public class NexaWidgetWin32 {
    [DllImport("dwmapi.dll")]
    public static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int attrValue, int attrSize);
    [DllImport("user32.dll")]
    public static extern bool ReleaseCapture();
    [DllImport("user32.dll")]
    public static extern IntPtr SendMessage(IntPtr hWnd, int Msg, int wParam, int lParam);
}
"@
    $rounded = 2   # DWMWCP_ROUND
    [NexaWidgetWin32]::DwmSetWindowAttribute($Form.Handle, 33, [ref]$rounded, 4) | Out-Null
} catch { }

# Allow dragging by clicking title bar, status panel, or background ───────────
$DragHandler = {
    param($s, $e)
    if ($e.Button -eq [System.Windows.Forms.MouseButtons]::Left) {
        try {
            [NexaWidgetWin32]::ReleaseCapture() | Out-Null
            [NexaWidgetWin32]::SendMessage($Form.Handle, 0x00A1, 0x0002, 0) | Out-Null
        } catch { }
    }
}

$Form.Add_MouseDown($DragHandler)

# ── Title bar ──────────────────────────────────────────────────────────────────
$LblTitle = New-Object System.Windows.Forms.Label
$LblTitle.Text      = "  NexaDesk"
$LblTitle.Font      = New-Object System.Drawing.Font("Segoe UI", 10, [System.Drawing.FontStyle]::Bold)
$LblTitle.ForeColor = $ColorText
$LblTitle.BackColor = $ColorBg
$LblTitle.Cursor    = [System.Windows.Forms.Cursors]::SizeAll
$LblTitle.SetBounds(0, 0, 160, 30)
$LblTitle.Add_MouseDown($DragHandler)

# Minimize (─) button ──────────────────────────────────────────────────────────
$BtnMin = New-Object System.Windows.Forms.Button
$BtnMin.Text      = "─"
$BtnMin.Font      = New-Object System.Drawing.Font("Segoe UI", 10, [System.Drawing.FontStyle]::Regular)
$BtnMin.ForeColor = $ColorSubText
$BtnMin.BackColor = $ColorBg
$BtnMin.FlatStyle = [System.Windows.Forms.FlatStyle]::Flat
$BtnMin.FlatAppearance.BorderSize = 0
$BtnMin.FlatAppearance.MouseOverBackColor = $ColorCard
$BtnMin.Cursor    = [System.Windows.Forms.Cursors]::Hand
$BtnMin.SetBounds(160, 0, 30, 30)
$BtnMin.Add_Click({ $Form.WindowState = [System.Windows.Forms.FormWindowState]::Minimized })

# Close (×) button ─────────────────────────────────────────────────────────────
$BtnClose = New-Object System.Windows.Forms.Button
$BtnClose.Text      = "×"
$BtnClose.Font      = New-Object System.Drawing.Font("Segoe UI", 11, [System.Drawing.FontStyle]::Regular)
$BtnClose.ForeColor = $ColorSubText
$BtnClose.BackColor = $ColorBg
$BtnClose.FlatStyle = [System.Windows.Forms.FlatStyle]::Flat
$BtnClose.FlatAppearance.BorderSize = 0
$BtnClose.FlatAppearance.MouseOverBackColor = $ColorStop
$BtnClose.Cursor    = [System.Windows.Forms.Cursors]::Hand
$BtnClose.SetBounds(190, 0, 30, 30)
$BtnClose.Add_Click({ $Form.Close() })

# ── Status dot + label ─────────────────────────────────────────────────────────
$PnlStatus = New-Object System.Windows.Forms.Panel
$PnlStatus.BackColor = $ColorCard
$PnlStatus.SetBounds(10, 34, 200, 36)
$PnlStatus.Add_MouseDown($DragHandler)

$LblDot = New-Object System.Windows.Forms.Label
$LblDot.Text      = "●"
$LblDot.Font      = New-Object System.Drawing.Font("Segoe UI", 10)
$LblDot.ForeColor = $ColorIdle
$LblDot.SetBounds(8, 8, 20, 20)
$LblDot.Add_MouseDown($DragHandler)

$LblStatus = New-Object System.Windows.Forms.Label
$LblStatus.Text      = "Checking..."
$LblStatus.Font      = New-Object System.Drawing.Font("Segoe UI", 9)
$LblStatus.ForeColor = $ColorSubText
$LblStatus.SetBounds(28, 9, 165, 18)
$LblStatus.Add_MouseDown($DragHandler)

$PnlStatus.Controls.AddRange(@($LblDot, $LblStatus))

# ── START button ───────────────────────────────────────────────────────────────
$BtnStart = New-Object System.Windows.Forms.Button
$BtnStart.Text      = "▶  Start NexaDesk"
$BtnStart.Font      = New-Object System.Drawing.Font("Segoe UI", 9, [System.Drawing.FontStyle]::Bold)
$BtnStart.ForeColor = [System.Drawing.Color]::Black
$BtnStart.BackColor = $ColorStart
$BtnStart.FlatStyle = [System.Windows.Forms.FlatStyle]::Flat
$BtnStart.FlatAppearance.BorderSize = 0
$BtnStart.SetBounds(10, 82, 200, 38)
$BtnStart.Cursor    = [System.Windows.Forms.Cursors]::Hand

$BtnStart.Add_Click({
    $BtnStart.Enabled = $false
    $BtnStart.Text    = "Starting..."
    $LblStatus.Text   = "Starting NexaDesk..."
    $LblDot.ForeColor = [System.Drawing.Color]::Orange

    $ok = Start-NexaDesk
    if (-not $ok) {
        [System.Windows.Forms.MessageBox]::Show(
            "Could not find Start-NexaDesk-Gaming.ps1 or Sunshine.exe.`nCheck that NexaDesk is properly installed.",
            "NexaDesk — Start Error",
            [System.Windows.Forms.MessageBoxButtons]::OK,
            [System.Windows.Forms.MessageBoxIcon]::Warning
        )
    }
    Start-Sleep -Milliseconds 1500
    $BtnStart.Enabled = $true
    $BtnStart.Text    = "▶  Start NexaDesk"
    Update-StatusDisplay
})

# ── STOP button ────────────────────────────────────────────────────────────────
$BtnStop = New-Object System.Windows.Forms.Button
$BtnStop.Text      = "■  Stop NexaDesk"
$BtnStop.Font      = New-Object System.Drawing.Font("Segoe UI", 9, [System.Drawing.FontStyle]::Bold)
$BtnStop.ForeColor = $ColorText
$BtnStop.BackColor = $ColorStop
$BtnStop.FlatStyle = [System.Windows.Forms.FlatStyle]::Flat
$BtnStop.FlatAppearance.BorderSize = 0
$BtnStop.SetBounds(10, 128, 200, 38)
$BtnStop.Cursor    = [System.Windows.Forms.Cursors]::Hand

$BtnStop.Add_Click({
    $BtnStop.Enabled = $false
    $BtnStop.Text    = "Stopping..."
    $LblStatus.Text  = "Stopping NexaDesk..."
    $LblDot.ForeColor = [System.Drawing.Color]::Orange

    Stop-NexaDesk
    Start-Sleep -Milliseconds 1000
    $BtnStop.Enabled = $true
    $BtnStop.Text    = "■  Stop NexaDesk"
    Update-StatusDisplay
})

# ── Status refresh ─────────────────────────────────────────────────────────────
function Update-StatusDisplay {
    $running = Get-NexaDeskStatus
    if ($running) {
        $LblDot.ForeColor   = $ColorRunning
        $LblStatus.Text     = "Running"
        $LblStatus.ForeColor = $ColorRunning
    } else {
        $LblDot.ForeColor   = $ColorStopped
        $LblStatus.Text     = "Stopped"
        $LblStatus.ForeColor = $ColorSubText
    }
}

# ── Auto-refresh timer (every 5 s) ────────────────────────────────────────────
$Timer = New-Object System.Windows.Forms.Timer
$Timer.Interval = 5000
$Timer.Add_Tick({ Update-StatusDisplay })
$Timer.Start()

# ── Add controls ──────────────────────────────────────────────────────────────
$Form.Controls.AddRange(@($LblTitle, $BtnMin, $BtnClose, $PnlStatus, $BtnStart, $BtnStop))

# ── Draw border on paint ──────────────────────────────────────────────────────
$Form.Add_Paint({
    param($s,$e)
    $pen = New-Object System.Drawing.Pen($ColorBorder, 1)
    $e.Graphics.DrawRectangle($pen, 0, 0, ($Form.Width-1), ($Form.Height-1))
    $pen.Dispose()
})

# ── Initial status check ──────────────────────────────────────────────────────
Update-StatusDisplay

# ── Show ──────────────────────────────────────────────────────────────────────
[System.Windows.Forms.Application]::Run($Form)
