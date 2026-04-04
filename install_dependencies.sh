#!/bin/bash
# Installation automatique de MinGW pour cross-compilation Windows

echo "=================================================="
echo "  INSTALLATION DE MINGW-W64"
echo "  Pour cross-compiler vers Windows depuis Linux"
echo "=================================================="
echo ""

# Détection de la distribution
if [ -f /etc/os-release ]; then
    . /etc/os-release
    OS=$ID
else
    echo "[-] Impossible de détecter la distribution"
    exit 1
fi

echo "[*] Système détecté : $OS"
echo ""

# Installation selon la distribution
case "$OS" in
    ubuntu|debian|linuxmint|pop)
        echo "[*] Installation via apt..."
        sudo apt-get update
        sudo apt-get install -y mingw-w64 g++ python3
        ;;
    
    fedora|rhel|centos)
        echo "[*] Installation via dnf/yum..."
        sudo dnf install -y mingw64-gcc-c++ gcc-c++ python3 || \
        sudo yum install -y mingw64-gcc-c++ gcc-c++ python3
        ;;
    
    arch|manjaro)
        echo "[*] Installation via pacman..."
        sudo pacman -S --noconfirm mingw-w64-gcc python
        ;;
    
    opensuse*)
        echo "[*] Installation via zypper..."
        sudo zypper install -y mingw64-cross-gcc-c++ gcc-c++ python3
        ;;
    
    *)
        echo "[-] Distribution non supportée : $OS"
        echo "[*] Installez manuellement : mingw-w64, g++, python3"
        exit 1
        ;;
esac

echo ""
echo "=================================================="
echo "  VÉRIFICATION DE L'INSTALLATION"
echo "=================================================="
echo ""

# Vérifier MinGW
if command -v x86_64-w64-mingw32-g++ &> /dev/null; then
    VERSION=$(x86_64-w64-mingw32-g++ --version | head -n1)
    echo "[+] MinGW installé : $VERSION"
else
    echo "[-] MinGW non installé"
    exit 1
fi

# Vérifier Python
if command -v python3 &> /dev/null; then
    VERSION=$(python3 --version)
    echo "[+] Python installé : $VERSION"
else
    echo "[-] Python non installé"
    exit 1
fi

echo ""
echo "=================================================="
echo "  INSTALLATION RÉUSSIE !"
echo "=================================================="
echo ""
echo "Vous pouvez maintenant compiler avec :"
echo "  ./build_polymorphic.py    (recommandé)"
echo "  ./build_linux.sh          (standard)"
echo ""
echo "Pour tester :"
echo "  ./build_polymorphic.py"
echo ""
