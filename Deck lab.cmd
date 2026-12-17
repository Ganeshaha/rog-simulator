@echo off
rem Starts the deck lab and opens it in the browser. Close this window to stop it.
cd /d "%~dp0"
node gui\server.js
pause
