@echo off
rem 安装 edge-switch 到开机自启(无需管理员)
mkdir "C:\edge-switch" 2>nul
copy /y "\\tsclient\Shared\edge-switch.ps1" "C:\edge-switch" >nul
copy /y "\\tsclient\Shared\edge-switch.ini" "C:\edge-switch" >nul
echo powershell -WindowStyle Hidden -ExecutionPolicy Bypass -File C:\edge-switch\edge-switch.ps1 > "%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\edge-switch.cmd"
echo 已安装 edge-switch 到开机自启, 注销重登后生效。
pause
