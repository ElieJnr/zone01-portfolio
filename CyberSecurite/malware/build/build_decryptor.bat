@echo off
REM Build script for the decryptor
REM This script compiles the ransomware decryptor for Windows

echo ================================================
echo Building Educational Ransomware Decryptor
echo ================================================
echo.

REM Check if we're in the build directory
if not exist "..\src\decryptor.cpp" (
    echo Error: This script must be run from the build directory!
    echo Current directory: %CD%
    pause
    exit /b 1
)

REM Create build directory if it doesn't exist
if not exist "bin" mkdir bin

echo Compiling decryptor...
echo.

REM Using MinGW g++ compiler
REM Options:
REM   -O2           : Optimize for speed
REM   -s            : Strip debug symbols (reduces file size)
REM   -static       : Static linking (no DLL dependencies)
REM   -std=c++11    : Use C++11 standard

g++ -O2 -s -static -std=c++11 ^
    ..\src\decryptor.cpp ..\src\crypto_utils.cpp ^
    -o bin\decryptor.exe ^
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
echo Output: bin\decryptor.exe
echo Size: 
dir /b bin\decryptor.exe | find /v "" > nul && for %%A in (bin\decryptor.exe) do echo %%~zA bytes
echo.
echo Keep this decryptor safe to recover encrypted files!
echo.
pause
