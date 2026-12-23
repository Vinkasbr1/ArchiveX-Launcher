@echo off
title ArchiveX - Anti-Crash TDR (RX 580)
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo Solicitando permissao de Administrador para configurar TDR 10s...
    powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    exit /b
)
echo Configurando TdrDelay=10 e TdrDdiDelay=15 para evitar erro 0x887A0005 na RX 580...
reg add "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDelay /t REG_DWORD /d 10 /f
reg add "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDdiDelay /t REG_DWORD /d 15 /f
echo.
echo Pronto! Reinicie o PC uma vez para o Windows aplicar a protecao Anti-Crash TDR.
pause
