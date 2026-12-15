@echo off
rem Install edge-switch to startup (no admin needed)
mkdir "C:\edge-switch" 2>nul
copy /y "\\tsclient\Shared\edge-switch.ps1" "C:\edge-switch" >nul
copy /y "\\tsclient\Shared\edge-switch.ini" "C:\edge-switch" >nul
echo powershell -WindowStyle Hidden -ExecutionPolicy Bypass -File C:\edge-switch\edge-switch.ps1 > "%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\edge-switch.cmd"
echo edge-switch installed. Re-login to activate.
pause
