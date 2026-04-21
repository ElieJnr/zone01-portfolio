@echo off
REM Setup script for generating RSA keys
REM This is optional - the current implementation doesn't use RSA encryption
REM But this shows how proper key management would work

echo ================================================
echo Educational Ransomware - Key Generation Setup
echo ================================================
echo.
echo This script generates RSA key pair for demonstration.
echo.
echo NOTE: The current implementation uses a simplified
echo key management system. This script is provided to
echo show how professional ransomware would handle keys.
echo.
pause

REM Check if OpenSSL is available
where openssl >nul 2>nul
if %ERRORLEVEL% NEQ 0 (
    echo Error: OpenSSL not found in PATH
    echo.
    echo Please install OpenSSL:
    echo 1. Download from: https://slproweb.com/products/Win32OpenSSL.html
    echo 2. Install to default location
    echo 3. Add to PATH: C:\Program Files\OpenSSL-Win64\bin
    echo.
    pause
    exit /b 1
)

REM Create keys directory if it doesn't exist
if not exist "..\keys" mkdir "..\keys"

cd ..\keys

echo.
echo Generating RSA-2048 private key...
openssl genrsa -out private_key.pem 2048

if %ERRORLEVEL% NEQ 0 (
    echo.
    echo Failed to generate private key!
    pause
    exit /b 1
)

echo.
echo Extracting public key...
openssl rsa -in private_key.pem -pubout -out public_key.pem

if %ERRORLEVEL% NEQ 0 (
    echo.
    echo Failed to extract public key!
    pause
    exit /b 1
)

echo.
echo ================================================
echo Key Generation Complete!
echo ================================================
echo.
echo Files created:
echo   - private_key.pem (KEEP SECRET - for decryption)
echo   - public_key.pem (embed in ransomware)
echo.
echo WARNING: In real ransomware:
echo   - Private key stays with operator
echo   - Public key is embedded in malware
echo   - Victims can't decrypt without operator's private key
echo.
echo In this educational version:
echo   - Keys are not actually used (simplified)
echo   - Encryption code contains the AES key directly
echo   - This makes recovery easier for testing
echo.

REM Display key information
echo Private Key Info:
openssl rsa -in private_key.pem -text -noout | findstr "Private-Key"

echo.
echo Public Key Info:
openssl rsa -pubin -in public_key.pem -text -noout | findstr "Public-Key"

echo.
echo ================================================
echo.
pause

cd ..\build
