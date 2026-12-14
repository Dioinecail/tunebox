@echo off
setlocal
if exist "%~dp0..\.tools\node_modules\node\bin\node.exe" set "PATH=%~dp0..\.tools\node_modules\node\bin;%PATH%"
node %*
