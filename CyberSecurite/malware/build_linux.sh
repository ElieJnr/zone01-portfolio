#!/bin/bash
# Cross-compilation script for building Windows executables on Linux
# Requires: mingw-w64

echo "================================================"
echo "Educational Ransomware - Cross-Compilation"
echo "Building Windows executables on Linux"
echo "================================================"
echo ""

# Check if MinGW is installed
if ! command -v x86_64-w64-mingw32-g++ &> /dev/null; then
    echo "❌ Error: MinGW-w64 not found!"
    echo ""
    echo "Install with:"
    echo "  Ubuntu/Debian: sudo apt-get install mingw-w64"
    echo "  Fedora: sudo dnf install mingw64-gcc-c++"
    echo "  Arch: sudo pacman -S mingw-w64-gcc"
    echo ""
    exit 1
fi

echo "✅ MinGW-w64 found"
echo ""

# Create build directory
mkdir -p build/bin

echo "Building encryptor.exe..."
x86_64-w64-mingw32-g++ -O2 -s -static -std=c++11 \
    src/encryptor.cpp src/crypto_utils.cpp \
    -o build/bin/encryptor.exe \
    -ladvapi32 -lcrypt32 -lshlwapi -lshell32

if [ $? -ne 0 ]; then
    echo "❌ Failed to build encryptor!"
    exit 1
fi

echo "✅ encryptor.exe built successfully"
echo ""

echo "Building decryptor.exe..."
x86_64-w64-mingw32-g++ -O2 -s -static -std=c++11 \
    src/decryptor.cpp src/crypto_utils.cpp \
    -o build/bin/decryptor.exe \
    -ladvapi32 -lcrypt32 -lshlwapi -lshell32

if [ $? -ne 0 ]; then
    echo "❌ Failed to build decryptor!"
    exit 1
fi

echo "✅ decryptor.exe built successfully"
echo ""

echo "================================================"
echo "Build Complete!"
echo "================================================"
echo ""
echo "Output files:"
ls -lh build/bin/*.exe
echo ""
echo "Transfer these .exe files to a Windows VM for testing."
echo ""
echo "⚠️  WARNING: Use only in isolated Windows VMs!"
echo ""
