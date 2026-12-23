@echo off
title ArchiveX - Otimizador de RAM Windows 10 (Modo Jogo)
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo Solicitando permissao de Administrador para liberar RAM do Windows 10...
    powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    exit /b
)
echo [1/4] Desativando SysMain (Superfetch) para liberar RAM...
sc stop SysMain >nul 2>&1
sc config SysMain start= disabled >nul 2>&1

echo [2/4] Desativando Telemetria do Windows (DiagTrack)...
sc stop DiagTrack >nul 2>&1
sc config DiagTrack start= disabled >nul 2>&1

echo [3/4] Pausando Indexacao de Pesquisa (WSearch)...
sc stop WSearch >nul 2>&1
sc config WSearch start= demand >nul 2>&1

echo [4/4] Garantindo Plano de Energia Alto Desempenho + TDR 10s...
powercfg /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c >nul 2>&1
reg add "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDelay /t REG_DWORD /d 10 /f >nul 2>&1
reg add "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDdiDelay /t REG_DWORD /d 15 /f >nul 2>&1

echo.
echo Pronto! Windows 10 otimizado para consumir menos RAM em jogos.
echo (Dica: feche o navegador e apps em segundo plano antes de clicar em JOGAR.)
pause
