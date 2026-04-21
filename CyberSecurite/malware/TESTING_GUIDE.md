# Testing Guide - Educational Ransomware

This guide provides step-by-step instructions for safely testing the educational ransomware in a controlled environment.

## Prerequisites

### Hardware Requirements
- Host machine with virtualization support (Intel VT-x or AMD-V)
- Minimum 8GB RAM on host (16GB recommended)
- 50GB free disk space

### Software Requirements
- Hypervisor (VirtualBox, VMware Workstation, or Hyper-V)
- Windows 10/11 ISO for VM
- MinGW-w64 or Visual Studio (for compilation)

## Setup Instructions

### Step 1: Prepare the Host System

1. **Clone or download the project**
   ```bash
   git clone <repository-url>
   cd malware
   ```

2. **Review the code**
   - Read through all source files
   - Understand what each component does
   - Verify no suspicious additions

3. **Compile the programs** (on Windows or in a Windows VM)
   ```batch
   cd build
   build_all.bat
   ```

### Step 2: Create Test Virtual Machine

1. **Create a new VM**
   - OS: Windows 10 or Windows 11
   - RAM: 4GB minimum
   - Disk: 40GB dynamic
   - Network: Host-only or NAT (isolated)

2. **Install Windows**
   - Complete fresh installation
   - **DO NOT activate** (use evaluation/trial)
   - Skip Windows Update (test on vulnerable system)
   - Create test user account

3. **Configure VM for testing**
   ```powershell
   # Disable Windows Defender (for testing only!)
   Set-MpPreference -DisableRealtimeMonitoring $true
   
   # Disable UAC
   reg ADD HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System /v EnableLUA /t REG_DWORD /d 0 /f
   
   # Restart
   Restart-Computer
   ```

4. **Take a clean snapshot**
   - Name: "Clean State"
   - This allows you to quickly restore

### Step 3: Prepare Test Data

1. **Create test files**
   ```powershell
   # Create test directories
   mkdir C:\TestData
   mkdir C:\Users\$env:USERNAME\Documents\TestDocs
   mkdir C:\Users\$env:USERNAME\Desktop\TestFiles
   
   # Create test files
   1..50 | ForEach-Object {
       "Test content $_" | Out-File "C:\TestData\test$_.txt"
       "Document $_" | Out-File "C:\Users\$env:USERNAME\Documents\TestDocs\doc$_.txt"
   }
   
   # Create fake important files
   "Confidential data" | Out-File "C:\Users\$env:USERNAME\Documents\passwords.txt"
   "Important" | Out-File "C:\Users\$env:USERNAME\Desktop\important.docx"
   ```

2. **Verify test data**
   ```powershell
   # Count files
   (Get-ChildItem -Path C:\TestData -Recurse -File).Count
   (Get-ChildItem -Path $HOME\Documents -Recurse -File).Count
   ```

3. **Take snapshot**
   - Name: "With Test Data"

### Step 4: Deploy and Test Encryptor

1. **Transfer encryptor to VM**
   - Use shared folder
   - Or USB passthrough
   - **DO NOT use network shares** (to prevent spread)

2. **Run the encryptor**
   ```batch
   cd C:\Temp
   encryptor.exe
   ```

3. **Monitor the encryption process**
   - Watch console output
   - Observe file changes
   - Check CPU usage
   - Monitor disk I/O

4. **Verify encryption**
   ```powershell
   # Check encrypted files
   Get-ChildItem -Path C:\TestData -Recurse -File | Where-Object {$_.Extension -eq ".locked"}
   
   # Verify ransom note
   Get-Content "$HOME\Desktop\RANSOM_NOTE.txt"
   ```

5. **Save the encryption code**
   - Copy from RANSOM_NOTE.txt
   - Store safely outside VM

### Step 5: Test Decryptor

1. **Transfer decryptor to VM**
   - Copy decryptor.exe to VM
   - Verify encryption code is available

2. **Run the decryptor**
   ```batch
   cd C:\Temp
   decryptor.exe "YOUR_ENCRYPTION_CODE_HERE"
   ```

3. **Verify decryption**
   ```powershell
   # Check restored files
   Get-ChildItem -Path C:\TestData -Recurse -File
   
   # Verify content integrity
   Get-Content C:\TestData\test1.txt
   ```

4. **Validate recovery**
   - All .locked files should be gone
   - Original files should be restored
   - Ransom note should be deleted

### Step 6: Restore and Repeat

1. **Restore to snapshot**
   - Revert to "With Test Data"
   - Test different scenarios

2. **Test variations**
   - Different file types
   - Large files (>10MB)
   - Many small files
   - Network drives (if safe)

## Test Scenarios

### Scenario 1: Basic Encryption/Decryption
- **Goal**: Verify basic functionality
- **Files**: 50-100 small text files
- **Expected**: All files encrypted and recovered

### Scenario 2: Mixed File Types
- **Goal**: Test various extensions
- **Files**: .txt, .docx, .pdf, .jpg, .mp4
- **Expected**: All targeted types encrypted

### Scenario 3: Large Files
- **Goal**: Test with big files
- **Files**: Videos, ISOs (>100MB)
- **Expected**: May skip or take time

### Scenario 4: Interrupted Encryption
- **Goal**: Test error handling
- **Action**: Kill process mid-encryption
- **Expected**: Partial encryption, decryptor still works

### Scenario 5: Wrong Decryption Code
- **Goal**: Test error handling
- **Action**: Use invalid code
- **Expected**: Graceful failure, files unchanged

### Scenario 6: No Encrypted Files
- **Goal**: Test decryptor with clean system
- **Action**: Run decryptor on clean VM
- **Expected**: No files found message

## Monitoring and Analysis

### Performance Monitoring

```powershell
# Monitor CPU and memory during encryption
while($true) {
    Get-Process encryptor | Select-Object CPU, WorkingSet
    Start-Sleep -Seconds 5
}
```

### File System Changes

```powershell
# Before encryption
$before = Get-ChildItem -Path C:\TestData -Recurse -File

# After encryption
$after = Get-ChildItem -Path C:\TestData -Recurse -File

# Compare
Compare-Object $before $after -Property Name, Length
```

### Network Activity

```powershell
# Monitor network connections (should be none!)
Get-NetTCPConnection | Where-Object {$_.State -eq "Established"}
```

## Safety Checklist

Before each test:

- [ ] VM is isolated (no network or host-only)
- [ ] Host has backups
- [ ] VM snapshot exists
- [ ] Test data only (no real data)
- [ ] Decryptor is backed up outside VM
- [ ] Encryption code will be saved
- [ ] Windows Defender is disabled (for test)
- [ ] No shared folders with host
- [ ] No production systems nearby

## Troubleshooting

### Encryptor Won't Run
- Check Windows Defender disabled
- Verify UAC is disabled
- Run as Administrator
- Check file permissions

### Encryption Fails
- Verify files are not in use
- Check disk space
- Review console errors
- Check file permissions

### Decryption Fails
- Verify encryption code is correct
- Check .locked files exist
- Ensure sufficient permissions
- Review error messages

### Files Not Encrypted
- Check target extensions
- Verify paths are scanned
- Look for permission errors
- Check if files are too large

## Clean Up

After testing:

1. **Delete VM**
   - Remove VM completely
   - Delete all snapshots
   - Securely wipe disk files

2. **Remove executables**
   ```bash
   # On host
   rm -rf build/bin/*.exe
   ```

3. **Review logs**
   - Check what was learned
   - Document findings
   - Note any issues

## Expected Results

### Successful Test Indicators
- ✅ Files encrypted with .locked extension
- ✅ Original files deleted
- ✅ Ransom note created on desktop
- ✅ Encryption code generated
- ✅ Decryptor restores all files
- ✅ Content integrity maintained
- ✅ No network activity
- ✅ No system crashes

### Failure Indicators
- ❌ Files not encrypted
- ❌ Original files still present
- ❌ Decryption fails
- ❌ File corruption
- ❌ System instability
- ❌ Unexpected network activity

## Advanced Testing

### AV Detection Testing

**WARNING**: Testing against AV requires care!

1. **Initial scan**
   ```powershell
   # With Windows Defender enabled
   Start-MpScan -ScanType QuickScan
   ```

2. **Copy executable**
   ```powershell
   Copy-Item encryptor.exe -Destination $env:TEMP
   ```

3. **Monitor detection**
   ```powershell
   Get-MpThreatDetection
   ```

### Sandbox Analysis

Test in sandboxes:
- Windows Sandbox
- Cuckoo Sandbox
- Any.run (online)
- Joe Sandbox (online)

**Note**: Never upload to public services!

## Documentation

Record everything:
- Screenshots of each step
- Console output
- Error messages
- Timing information
- Detection results

## Conclusion

This testing methodology ensures:
- Safe evaluation
- Complete understanding
- Proper documentation
- No data loss
- No security risks

Remember: **Always test in isolation!**
