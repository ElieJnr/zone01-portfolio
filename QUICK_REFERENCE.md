# Quick Reference - Educational Ransomware

## ⚠️ CRITICAL WARNINGS ⚠️

```
🚨 ONLY USE IN ISOLATED VIRTUAL MACHINES
🚨 NEVER RUN ON PRODUCTION SYSTEMS
🚨 KEEP BACKUPS OF EVERYTHING
🚨 UNDERSTAND THE CODE BEFORE RUNNING
🚨 LEGAL USE ONLY - AUTHORIZED ENVIRONMENTS
```

## Quick Start

### 1. Build (on Windows)
```batch
cd malware\build
build_all.bat
```

### 2. Test Setup
```
1. Create Windows VM
2. Disable Windows Defender
3. Create test files
4. Take snapshot
```

### 3. Run Encryptor
```batch
encryptor.exe
# Type "YES" to confirm
# Save encryption code from RANSOM_NOTE.txt
```

### 4. Run Decryptor
```batch
decryptor.exe <ENCRYPTION_CODE>
```

## File Structure

```
malware/
├── README.md                    # Main documentation
├── TESTING_GUIDE.md            # How to test safely
├── TECHNICAL_ANALYSIS.md       # Deep technical details
├── EVASION_TECHNIQUES.md       # AV evasion info
├── src/
│   ├── crypto_utils.h          # Crypto & utility headers
│   ├── crypto_utils.cpp        # Crypto implementation
│   ├── encryptor.cpp           # Main ransomware
│   └── decryptor.cpp           # Recovery tool
└── build/
    ├── build_all.bat           # Build everything
    ├── build_encryptor.bat     # Build encryptor only
    └── build_decryptor.bat     # Build decryptor only
```

## Key Features

### Encryptor
- ✅ AES-256-CBC encryption
- ✅ Random key generation
- ✅ Recursive directory scanning
- ✅ Multiple file type support
- ✅ Ransom note generation
- ✅ Anti-VM detection
- ✅ String obfuscation

### Decryptor
- ✅ Base64 code parsing
- ✅ AES-256-CBC decryption
- ✅ File restoration
- ✅ Ransom note cleanup
- ✅ Error handling

## Target File Types

```
Documents: .txt .doc .docx .pdf .xls .xlsx .ppt .pptx
Images:    .jpg .jpeg .png .gif .bmp .svg
Videos:    .mp4 .avi .mkv .mov
Archives:  .zip .rar .7z
Code:      .cpp .h .py .js .html .css
Data:      .sql .xml .json
```

## Commands Reference

### PowerShell (Test Setup)

```powershell
# Disable Windows Defender (VM only!)
Set-MpPreference -DisableRealtimeMonitoring $true

# Create test files
1..50 | ForEach-Object {
    "Test content $_" | Out-File "C:\TestData\test$_.txt"
}

# Check encrypted files
Get-ChildItem -Recurse -File | Where {$_.Extension -eq ".locked"}

# Count files
(Get-ChildItem -Recurse -File).Count

# Restore VM
# Use hypervisor snapshot feature
```

### Build Commands

```batch
REM Build both programs
cd build
build_all.bat

REM Build individually
build_encryptor.bat
build_decryptor.bat

REM Manual compilation (MinGW)
g++ -O2 -s -static -std=c++11 ^
    ..\src\encryptor.cpp ..\src\crypto_utils.cpp ^
    -o bin\encryptor.exe ^
    -ladvapi32 -lcrypt32 -lshlwapi -lshell32
```

## Encryption Code Format

```
Format: Base64 encoded string
Length: ~64 characters
Content: 32-byte AES key + 16-byte IV
Example: SGVsbG8gV29ybGQgRW5jcnlwdGlvbiBDb2RlTWFnaWNLZXlBbmRJVlZhbHVlcw==
```

## Common Issues

### Issue: Won't Compile
```
Solution:
1. Install MinGW-w64
2. Add to PATH
3. Verify: g++ --version
```

### Issue: Won't Run
```
Solution:
1. Disable Windows Defender
2. Disable UAC
3. Run as Administrator
4. Check file permissions
```

### Issue: Files Not Encrypted
```
Solution:
1. Check target extensions
2. Verify directory paths
3. Look for permission errors
4. Review console output
```

### Issue: Decryption Fails
```
Solution:
1. Verify encryption code is correct
2. Check .locked files exist
3. Ensure code is complete (no truncation)
4. Review error messages
```

## Safety Checklist

Before running:
- [ ] Running in VM?
- [ ] VM isolated (no network)?
- [ ] Snapshot taken?
- [ ] Test data only?
- [ ] Decryptor backed up?
- [ ] Ready to save encryption code?
- [ ] Windows Defender disabled?
- [ ] No shared folders?
- [ ] No production systems nearby?

## Emergency Recovery

If something goes wrong:

```
1. DON'T PANIC
2. Restore VM snapshot
3. If no snapshot:
   a. Save encryption code
   b. Run decryptor
   c. If decryptor fails, check code
4. If all else fails:
   - Restore from backup
   - Rebuild VM
```

## Learning Path

### Beginner
1. Read README.md
2. Review source code
3. Understand crypto_utils.cpp
4. Build the programs
5. Test in safe VM

### Intermediate
1. Read TECHNICAL_ANALYSIS.md
2. Analyze encryption flow
3. Test different scenarios
4. Modify target extensions
5. Add logging

### Advanced
1. Read EVASION_TECHNIQUES.md
2. Implement additional evasion
3. Test against AV software
4. Analyze with debugger
5. Study real ransomware

## Best Practices

### Testing
```
✅ Always use snapshots
✅ Test with small file sets first
✅ Verify decryption before large tests
✅ Keep detailed notes
✅ Document everything
```

### Security
```
✅ Never test on real data
✅ Keep VMs isolated
✅ Use air-gapped networks
✅ Secure deletion of executables
✅ No public distribution
```

### Learning
```
✅ Understand each line of code
✅ Compare with real ransomware
✅ Research defense mechanisms
✅ Practice incident response
✅ Share knowledge ethically
```

## Resources

### Documentation
- README.md - Full project overview
- TESTING_GUIDE.md - Step-by-step testing
- TECHNICAL_ANALYSIS.md - Deep dive
- EVASION_TECHNIQUES.md - AV bypass

### External Resources
- [Microsoft CryptoAPI](https://docs.microsoft.com/en-us/windows/win32/api/bcrypt/)
- [Windows File I/O](https://docs.microsoft.com/en-us/windows/win32/fileio/)
- [MITRE ATT&CK](https://attack.mitre.org/)
- [VirusTotal](https://www.virustotal.com/)

### Tools
- MinGW-w64 for compilation
- VirtualBox/VMware for VMs
- Windows Defender for testing
- Process Monitor for analysis

## Troubleshooting Quick Fixes

| Problem | Quick Fix |
|---------|-----------|
| Won't compile | Install MinGW, check PATH |
| Won't run | Disable AV, run as admin |
| No files encrypted | Check permissions, paths |
| Decryption fails | Verify code, check .locked files |
| VM crashes | Restore snapshot |
| High CPU | Normal during encryption |
| Out of disk | Free space or skip large files |

## Getting Help

If you encounter issues:

1. **Check the documentation**
   - README.md for overview
   - TESTING_GUIDE.md for procedures
   - TECHNICAL_ANALYSIS.md for details

2. **Review the code**
   - Look for error messages
   - Check console output
   - Verify file paths

3. **Test systematically**
   - Start with small file set
   - Verify each step
   - Use snapshots liberally

## Legal Disclaimer

```
⚖️ This software is for EDUCATIONAL PURPOSES ONLY.

You must:
- Have explicit authorization
- Use in controlled environments
- Follow all applicable laws
- Not harm any systems
- Not distribute maliciously

Unauthorized use is ILLEGAL and UNETHICAL.
```

## Quick Commands Summary

```batch
REM Build
cd malware\build
build_all.bat

REM Test Setup (PowerShell)
Set-MpPreference -DisableRealtimeMonitoring $true
mkdir C:\TestData
1..50 | % { "Test $_" | Out-File "C:\TestData\test$_.txt" }

REM Run
cd C:\Temp
encryptor.exe
REM Save the encryption code!

REM Decrypt
decryptor.exe <CODE>

REM Cleanup
Get-ChildItem -Recurse *.locked | Remove-Item
```

## Remember

```
🎓 Purpose: EDUCATION
🔒 Location: ISOLATED VMs ONLY
💾 Backup: ALWAYS
⚠️ Caution: EXTREME
🎯 Goal: LEARN TO DEFEND
```

---

**Stay ethical. Stay legal. Stay safe.**
