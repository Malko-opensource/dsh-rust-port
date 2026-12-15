@echo off
setlocal DisableDelayedExpansion
"%~dp0dsh.exe" %*
exit /b %ERRORLEVEL%
