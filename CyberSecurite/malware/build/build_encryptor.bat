@echo off
REM Build script for the encryptor
REM This script compiles the ransomware encryptor for Windows

echo ================================================
echo Building Educational Ransomware Encryptor
echo ================================================
echo.

REM Check if we're in the build directory
if not exist "..\src\encryptor.cpp" (
    echo Error: This script must be run from the build directory!
    echo Current directory: %CD%
    pause
    exit /b 1
)

REM Create build directory if it doesn't exist
if not exist "bin" mkdir bin

echo Compiling encryptor...
echo.

REM Using MinGW g++ compiler
REM Options:
REM   -O2           : Optimize for speed
REM   -s            : Strip debug symbols (reduces file size, harder to analyze)
REM   -static       : Static linking (no DLL dependencies)
REM   -mwindows     : Build as Windows GUI app (no console, comment out for testing)
REM   -std=c++11    : Use C++11 standard

g++ -O2 -s -static -std=c++11 ^
    ..\src\encryptor.cpp ..\src\crypto_utils.cpp ^
    -o bin\encryptor.exe ^
    -ladvapi32 -lcrypt32 -lshlwapi -lshell32

if %ERRORLEVEL% NEQ 0 (
    echo.
    echo ================================================
    echo Build FAILED!
    echo ================================================
    echo.
    echo Make sure MinGW is installed and in your PATH.
    echo Download from: https://sourceforge.net/projects/mingw-w64/
    pause
    exit /b 1
)

echo.
echo ================================================
echo Build SUCCESSFUL!
echo ================================================
echo.
echo Output: bin\encryptor.exe
echo Size: 
dir /b bin\encryptor.exe | find /v "" > nul && for %%A in (bin\encryptor.exe) do echo %%~zA bytes
echo.
echo WARNING: This is a real ransomware. Use only in isolated VMs!
echo.
pause
