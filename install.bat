@echo off
setlocal EnableExtensions

set "SCRIPT_DIR=%~dp0"
set "PLUGIN_DEST=%USERPROFILE%\.gemini\config\plugins\thinking-orbs"

echo ==> Instalando plugin Thinking Orbs em: %PLUGIN_DEST%
if not exist "%PLUGIN_DEST%\assets" mkdir "%PLUGIN_DEST%\assets"
if not exist "%PLUGIN_DEST%\hooks" mkdir "%PLUGIN_DEST%\hooks"
if not exist "%PLUGIN_DEST%\src" mkdir "%PLUGIN_DEST%\src"

copy /Y "%SCRIPT_DIR%plugin\plugin.json" "%PLUGIN_DEST%\" >nul
copy /Y "%SCRIPT_DIR%plugin\mcp_config.json" "%PLUGIN_DEST%\" >nul
copy /Y "%SCRIPT_DIR%plugin\hooks.json" "%PLUGIN_DEST%\" >nul
copy /Y "%SCRIPT_DIR%plugin\package.json" "%PLUGIN_DEST%\" >nul
copy /Y "%SCRIPT_DIR%plugin\build-ui.mjs" "%PLUGIN_DEST%\" >nul
copy /Y "%SCRIPT_DIR%plugin\server.mjs" "%PLUGIN_DEST%\" >nul
copy /Y "%SCRIPT_DIR%plugin\README.md" "%PLUGIN_DEST%\" >nul
copy /Y "%SCRIPT_DIR%plugin\assets\logo.svg" "%PLUGIN_DEST%\assets\" >nul
copy /Y "%SCRIPT_DIR%plugin\hooks\report-state.mjs" "%PLUGIN_DEST%\hooks\" >nul
copy /Y "%SCRIPT_DIR%plugin\src\app.ts" "%PLUGIN_DEST%\src\" >nul

echo ==> Instalando dependencias e gerando interface (dist\app.html)...
pushd "%PLUGIN_DEST%"
call npm install --legacy-peer-deps
if errorlevel 1 (
  echo ERRO: Falha ao executar npm install. Verifique se o Node.js 18+ esta instalado.
  popd
  exit /b 1
)
call npm run build
if errorlevel 1 (
  echo ERRO: Falha ao gerar dist\app.html.
  popd
  exit /b 1
)
popd

echo.
if exist "%SCRIPT_DIR%thinking-orbs-desktop-windows-x64.exe" (
  echo ==> Executavel desktop encontrado: %SCRIPT_DIR%thinking-orbs-desktop-windows-x64.exe
  echo     Execute-o para abrir o widget flutuante no desktop.
) else (
  echo ==> Para o widget flutuante no desktop Windows (.exe), baixe a release pronta em:
  echo     https://github.com/uzielweb/antigravity-thinking-orbs/releases/latest
)

echo.
echo Instalacao concluida!
echo No Antigravity:
echo   1. Abra o painel lateral (+) -^> Thinking Orbs (ou use a barra lateral esquerda).
echo   2. Se nao aparecer imediatamente, atualize a interface ou reinicie o Antigravity.
endlocal
