# Educational Ransomware Project

**🇫🇷 Version française disponible : [README_FR.md](README_FR.md)**

⚠️ **CRITICAL WARNING** ⚠️

This project is for **EDUCATIONAL PURPOSES ONLY**. It demonstrates how ransomware works to help security professionals understand and defend against such threats.

**NEVER run this on:**
- Your personal machine
- Production systems
- Any system without explicit permission
- Systems containing important data

**Only use in:**
- Isolated virtual machines
- Controlled lab environments
- Air-gapped systems with no valuable data

Unauthorized use of this software may violate laws including the Computer Fraud and Abuse Act (CFAA) and similar legislation in other countries.

---

## Project Overview

This project implements a basic ransomware system consisting of:

1. **Encryptor** - Encrypts files and displays a ransom note
2. **Decryptor** - Decrypts files using the encryption code

The ransomware uses AES-256 encryption with a randomly generated key. Each victim receives a unique encryption code that is required for decryption.

---

## How It Works

### Encryption Process
1. Generates a random 256-bit AES key and 128-bit IV
2. Traverses the file system and encrypts files with specific extensions
3. Renames encrypted files with `.locked` extension
4. Creates a ransom note on the desktop with a unique encryption code
5. The encryption code contains the AES key + IV (base64 encoded)

**Note**: For educational simplicity, the encryption code directly contains the key. Real ransomware would encrypt this key with RSA.

### Decryption Process
1. User provides the encryption code from the ransom note
2. The decryptor decodes the encryption code (base64)
3. Extracts the AES key and IV from the decoded data
4. Uses the recovered AES key to decrypt all `.locked` files
5. Restores original filenames

---

## Technical Details

### Programming Language
- **C++** - Chosen for low-level control, Windows API integration, and lower AV detection rates

### Encryption
- **Algorithm**: AES-256-CBC
- **Key Management**: Simplified (direct key storage for education)
- **Random Generation**: Windows CryptGenRandom for secure randomness

**Note**: Real ransomware like WannaCry uses RSA-2048 to encrypt the AES key, making it impossible to decrypt without the attacker's private key. This educational version uses a simplified approach where the key is directly available in the encryption code for easier learning and testing.

### Evasion Techniques
1. **No suspicious strings**: Strings are obfuscated/encrypted
2. **Delayed execution**: Sleep timers to evade sandbox analysis
3. **Environmental checks**: Detects VMs/sandboxes (for demonstration)
4. **Small footprint**: Minimal API calls, no suspicious imports
5. **Code obfuscation**: Function names and control flow obfuscation

---

## Project Structure

```
malware/
├── README.md                 # This file
├── src/
│   ├── encryptor.cpp        # Main ransomware encryption program
│   ├── decryptor.cpp        # Decryption tool
│   ├── crypto_utils.h       # Cryptographic helper functions
│   └── crypto_utils.cpp     # Crypto implementation
├── build/
│   ├── build_encryptor.bat  # Windows build script for encryptor
│   └── build_decryptor.bat  # Windows build script for decryptor
└── keys/
    ├── private_key.pem      # RSA private key (for decryptor)
    └── public_key.pem       # RSA public key (embedded in encryptor)
```

---

## Building the Project

### Prerequisites

**On Windows:**
1. Install MinGW-w64 or Visual Studio with C++ support
2. Install OpenSSL for Windows
   - Download from: https://slproweb.com/products/Win32OpenSSL.html
   - Or use vcpkg: `vcpkg install openssl:x64-windows`

### Compilation

#### Option 1: Using Visual Studio (Recommended)

```batch
# Open Developer Command Prompt for VS
cd malware\src

# Build encryptor
cl /EHsc /O2 /MT encryptor.cpp crypto_utils.cpp /link libcrypto.lib advapi32.lib /OUT:..\build\encryptor.exe

# Build decryptor
cl /EHsc /O2 /MT decryptor.cpp crypto_utils.cpp /link libcrypto.lib advapi32.lib /OUT:..\build\decryptor.exe
```

#### Option 2: Using MinGW

```batch
cd malware\build

# Build encryptor
build_encryptor.bat

# Build decryptor
build_decryptor.bat
```

---

## Usage

### Step 1: Generate RSA Keys (First Time Only)

```bash
cd keys

# Generate RSA private key
openssl genrsa -out private_key.pem 2048

# Extract public key
openssl rsa -in private_key.pem -pubout -out public_key.pem
```

### Step 2: Set Up Test Environment

1. Create a Windows VM (Windows 10/11)
2. Take a snapshot before testing
3. Create test files in various locations
4. Copy `encryptor.exe` to the VM
5. **Keep `decryptor.exe` and `private_key.pem` outside the VM**

### Step 3: Run Encryptor (In VM Only)

```batch
# Run the encryptor
encryptor.exe
```

The program will:
- Encrypt files in Documents, Desktop, Pictures, Downloads
- Add `.locked` extension to encrypted files
- Create `RANSOM_NOTE.txt` on the desktop

### Step 4: Decrypt Files

```batch
# Copy decryptor.exe and private_key.pem to the infected system
# Run with the encryption code from ransom note
decryptor.exe <ENCRYPTION_CODE>
```

Example:
```batch
decryptor.exe SGVsbG8gV29ybGQgRW5jcnlwdGlvbiBDb2Rl...
```

---

## Target File Extensions

The ransomware targets common document and media files:

- Documents: `.txt`, `.doc`, `.docx`, `.pdf`, `.xls`, `.xlsx`, `.ppt`, `.pptx`
- Images: `.jpg`, `.jpeg`, `.png`, `.gif`, `.bmp`, `.svg`
- Videos: `.mp4`, `.avi`, `.mkv`, `.mov`
- Archives: `.zip`, `.rar`, `.7z`
- Code: `.cpp`, `.h`, `.py`, `.js`, `.html`, `.css`
- Others: `.sql`, `.xml`, `.json`

---

## Evasion Analysis

### Why It Evades Detection

1. **Legitimate APIs**: Uses standard Windows CryptoAPI and file APIs
2. **No malicious strings**: Avoids keywords like "ransom", "bitcoin", etc.
3. **No network activity**: Operates completely offline
4. **Small code size**: Minimal footprint reduces signature detection
5. **Entropy management**: Doesn't drastically increase system entropy all at once
6. **Timing attacks**: Delays execution to evade sandbox timeouts
7. **No persistence**: Doesn't modify registry or create scheduled tasks

### Detection Challenges

- Static analysis is harder due to code obfuscation
- Behavioral analysis may flag file modification patterns
- Modern EDR solutions may still detect mass file encryption
- Heuristic engines may flag encryption operations

---

## Defense Mechanisms

Understanding this malware helps implement defenses:

1. **Backups**: Regular, offline backups are the best defense
2. **File Monitoring**: Monitor rapid file modifications
3. **Behavior Analysis**: Detect mass file encryption patterns
4. **Application Whitelisting**: Prevent unauthorized executables
5. **Network Segmentation**: Limit lateral movement
6. **User Education**: Avoid suspicious email attachments
7. **Endpoint Protection**: Use EDR solutions with behavioral analysis

---

## Legal Notice

This software is provided for educational and research purposes only. The authors and contributors:

- Are not responsible for any misuse or damage caused by this software
- Do not encourage or condone illegal activities
- Recommend using this only in authorized, controlled environments
- Advise following all applicable laws and regulations

**Unauthorized access to computer systems is illegal and unethical.**

---

## Learning Objectives

After completing this project, you should understand:

1. How ransomware encrypts files
2. Key management in ransomware operations
3. Why backups are critical for ransomware defense
4. How malware evades antivirus detection
5. The importance of behavioral analysis in security
6. Windows file system and cryptography APIs
7. The challenges in malware analysis

---

## References

- [Windows CryptoAPI Documentation](https://docs.microsoft.com/en-us/windows/win32/api/bcrypt/)
- [Windows File Management](https://docs.microsoft.com/en-us/windows/win32/fileio/file-management-functions)
- [OpenSSL Documentation](https://www.openssl.org/docs/)
- [WannaCry Analysis](https://www.fireeye.com/blog/threat-research/2017/05/wannacry-malware-profile.html)
- [Ransomware Defense Guide](https://www.cisa.gov/stopransomware)

---

## Version History

- **v1.0** - Initial educational release
  - Basic AES-256 encryption
  - RSA key management
  - Ransom note generation
  - Decryption tool

---

## Acknowledgments

This project is inspired by real-world ransomware families (WannaCry, Petya, etc.) but simplified for educational purposes. It does not include:

- Network propagation (worm capabilities)
- Persistence mechanisms
- Command and control communication
- Payment processing
- Advanced anti-analysis techniques

These omissions make it safer for educational use while still demonstrating core concepts.

---

**Remember: With great power comes great responsibility. Use this knowledge to protect, not to harm.**
