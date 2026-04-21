@echo off
REM Master build script - builds both encryptor and decryptor

echo ================================================
echo Educational Ransomware - Master Build Script
echo ================================================
echo.
echo This will build both the encryptor and decryptor.
echo.
pause

call build_encryptor.bat
echo.
echo.

call build_decryptor.bat
echo.
echo.

echo ================================================
echo All builds complete!
echo ================================================
echo.
echo Executables are in the bin directory:
echo   - bin\encryptor.exe
echo   - bin\decryptor.exe
echo.
echo REMEMBER:
echo - ONLY use these in isolated virtual machines
echo - Keep the decryptor safe outside the test VM
echo - Take VM snapshots before testing
echo.
pause
